use super::*;
use crate::{
    editor::search::{self, Hit, Query},
    state::finder::{Finder, History},
};
use std::{
    collections::{BTreeSet, HashMap},
    path::Path,
    sync::Arc,
};

#[derive(Default)]
pub struct ResultTabs {
    pub others: Vec<History>,
    pub current: usize,
    pub query: Query,
    pub entire_files: bool,
}

struct Source {
    path: Arc<Path>,
    document: Option<usize>,
    text: Option<SharedString>,
    rows: BTreeSet<usize>,
    detect: bool,
}

impl Source {
    fn search(self, re: &search::Pattern, only_lines: bool, hits: &mut Vec<Hit>) -> anyhow::Result<bool> {
        let (path, text) = match self.text {
            Some(text) => (self.path, text),
            None if self.path.is_absolute() => {
                let Ok(Some((path, text, _, _, _))) = files::load(
                    self.path.to_path_buf(),
                    &Format::default(),
                    crate::foundation::large_file::Opening::Skip,
                    self.detect,
                ) else {
                    return Ok(false);
                };
                (path.into(), text.into())
            }
            None => return Ok(false),
        };
        let mut matches = Vec::new();
        search::collect(&text, re, &path, self.document, 0..text.len(), &mut matches)?;
        hits.extend(matches.into_iter().filter(|hit| !only_lines || self.rows.contains(&hit.row)));
        Ok(true)
    }
}

impl Pad {
    pub fn switch_results(&mut self, tab: usize, cx: &mut Context<Self>) {
        let ws = &mut self.workspace;
        let tabs = &mut ws.result_tabs;
        if tab > tabs.others.len() || tab == tabs.current {
            return;
        }
        for index in [tabs.current, tab] {
            if index != 0 {
                std::mem::swap(&mut tabs.others[index - 1], &mut ws.history);
            }
        }
        self.search_generation += 1;
        tabs.current = tab;
        self.reset_result_scroll();
        cx.notify();
    }

    pub(super) fn close_results_tab(&mut self, cx: &mut Context<Self>) {
        let current = self.workspace.result_tabs.current;
        if current == 0 {
            return;
        }
        self.switch_results(0, cx);
        self.workspace.result_tabs.others.remove(current - 1);
    }

    fn sources(&self, cx: &App) -> Vec<Source> {
        let disk = self.settings.enabled("CHECK_FIF_IGNOREOPENEDFILES");
        let mut files = Vec::<Source>::new();
        let mut by_path = HashMap::new();
        for batch in &self.workspace.history.entries {
            for hit in &batch.results {
                let id = if hit.path.is_absolute() { None } else { hit.document };
                let index = by_path.entry((&hit.path, id)).or_insert_with(|| {
                    let doc = self
                        .docs
                        .iter()
                        .find(|d| Some(d.id) == hit.document || d.path.as_deref() == Some(&hit.path))
                        .filter(|_| !disk || !hit.path.is_absolute());
                    files.push(Source {
                        path: hit.path.clone(),
                        document: doc.map(|d| d.id),
                        text: doc.map(|d| d.input.read(cx).value()),
                        rows: BTreeSet::new(),
                        detect: self.settings.enabled("CHECK_DETECTENCODING"),
                    });
                    files.len() - 1
                });
                files[*index].rows.insert(hit.row);
            }
        }
        files
    }

    pub(super) fn refine_dialog(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        let previous = self.workspace.result_tabs.query.find.clone();
        self.prompt("refine", &[&previous], w, cx);
    }

    pub fn refine_results(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        self.workspace.result_tabs.query.find = self.field(0, cx);
        let tabs = &self.workspace.result_tabs;
        let query = tabs.query.clone();
        let re = match query.compile() {
            Ok(re) => re,
            Err(error) => return self.feedback(error, cx),
        };
        let only_lines = !tabs.entire_files;
        let files = self.sources(cx);
        self.folder_job.cancel();
        self.folder_job = Default::default();
        let stop = self.folder_job.clone();
        self.search_generation += 1;
        let serial = self.search_generation;
        self.message = self.settings.tr("Searching...").into();
        cx.notify();
        self.work(
            w,
            cx,
            move || {
                let mut hits = Vec::new();
                let mut searched = 0;
                for file in files {
                    if stop.cancelled() {
                        break;
                    }
                    if file.search(&re, only_lines, &mut hits)? {
                        searched += 1;
                    }
                }
                Ok((hits, searched))
            },
            move |pad, (hits, searched), w, cx| {
                if pad.search_generation != serial || pad.dialog != "refine" {
                    return;
                }
                pad.message.clear();
                if pad.field(0, cx) != query.find
                    || query != pad.workspace.result_tabs.query
                    || only_lines == pad.workspace.result_tabs.entire_files
                {
                    return;
                }
                let group = pad.settings.enabled("CHECK_SHOWONCEPERFOUNDLINE");
                let finder = Finder::new(&hits, query.find, searched, group);
                let mut history = History::default();
                history.push(finder, hits, false);
                pad.workspace.result_tabs.others.push(history);
                pad.switch_results(pad.workspace.result_tabs.others.len(), cx);
                pad.cancel(w, cx);
            },
        );
    }
}
