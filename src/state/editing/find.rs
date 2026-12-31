use super::*;
use crate::editor::{lines, search};
use anyhow::ensure;

impl Pad {
    pub fn regex_backward(&self) -> bool {
        self.settings.enabled("regexBackward4PowerUser")
    }

    pub(super) fn backward_warning(&self) -> &'static str {
        self.settings.tr("Backward search is disabled for regular expressions.")
    }

    fn replace_open_files(&mut self, w: &mut Window, cx: &mut Context<Self>) -> anyhow::Result<()> {
        let selected = self.active;
        let re = self.query.compile()?;
        let mut count = 0;
        let mut files = 0;
        let mut locked = 0;
        for i in 0..self.docs.len() {
            let doc = &self.docs[i];
            if doc.locked() || doc.saving {
                locked += 1;
                continue;
            }
            let text = doc.input.read(cx).value();
            let (found, next) = self.query.replace_matches(&re, &text)?;
            if found == 0 {
                continue;
            }
            self.active = i;
            self.replace(0..text.len(), next, false, w, cx);
            self.active = selected;
            count += found;
            files += 1;
        }
        self.message = format!("{count} occurrences replaced in {files} documents.");
        if locked > 0 {
            self.message.push_str(&format!(" {locked} documents skipped."))
        }
        Ok(())
    }

    fn find_directory(&mut self, choose: bool, w: &mut Window, cx: &mut Context<Self>) {
        let dir = self.doc().path.as_ref().and_then(|p| p.parent()).map(std::path::Path::to_owned);
        self.work(
            w,
            cx,
            move || {
                if !choose {
                    return Ok(dir);
                }
                let mut dialog = rfd::FileDialog::new();
                if let Some(p) = dir {
                    dialog = dialog.set_directory(p)
                }
                Ok(dialog.pick_folder())
            },
            |pad, dir, w, cx| {
                if pad.dialog == "FINDINFILES"
                    && let Some(path) = dir
                {
                    pad.fields[2]
                        .update(cx, |f, cx| f.set_value(crate::foundation::platform::display(&path), w, cx));
                }
            },
        )
    }

    pub fn find_action(&mut self, choice: &str, w: &mut Window, cx: &mut Context<Self>) -> anyhow::Result<()> {
        self.folder_job.cancel();
        self.query.find = self.field(0, cx);
        self.query.replace = self.field(1, cx);
        self.query.directory = self.field(2, cx);
        self.query.filter = self.field(3, cx);
        self.message.clear();
        cx.notify();
        match choice {
            "FIND" | "FINDINFILES" | "FINDINPROJECTS" | "REPLACE" | "MARK" => {
                self.search_generation += 1;
                self.projects.searching = choice == "FINDINPROJECTS";
                self.dialog = if self.projects.searching { "FINDINFILES" } else { choice }.into();
                if self.projects.searching && !self.projects.search.contains(&true) {
                    let index = self.project_index().unwrap_or_default();
                    self.projects.search[index] = true;
                }
                self.fields[0].update(cx, |input, cx| input.focus(w, cx));
                return Ok(());
            }
            "clear" => {
                self.mark(0, vec![], cx);
                if self.query.bookmark {
                    self.set_bookmarks(Default::default(), &self.input().read(cx).value(), cx)
                }
                return Ok(());
            }
            "copy_marks" => {
                let text = self.input().read(cx).value();
                self.copy_styles(&text, 0..1, cx);
                return Ok(());
            }
            "directory" | "parent" => {
                self.find_directory(choice == "directory", w, cx);
                return Ok(());
            }
            "swap" => {
                let a = self.query.find.clone();
                self.fields[0].update(cx, |f, cx| f.set_value(self.query.replace.clone(), w, cx));
                self.fields[1].update(cx, |f, cx| f.set_value(a, w, cx));
                return Ok(());
            }
            "replace_open" => return self.replace_open_files(w, cx),
            _ => {}
        }
        let re = self.query.compile()?;
        let input = self.input();
        let text = input.read(cx).value();
        let sel = input.read(cx).selected_range();
        let limited = self.query.in_selection && self.dialog != "FINDINFILES";
        let range = if limited {
            let r = self.query.scope.clone();
            ensure!(
                text.get(r.clone()).is_some() && !r.is_empty(),
                "Select text before searching in a selection."
            );
            r
        } else {
            0..text.len()
        };
        let source = &text[range.clone()];
        let backward = (choice == "prev") ^ self.query.backward;
        match choice {
            "next" | "prev" | "replace" => {
                ensure!(!backward || !self.query.regex || self.regex_backward(), self.backward_warning());
                let local = sel.start.saturating_sub(range.start).min(source.len())
                    ..sel.end.saturating_sub(range.start).min(source.len());
                if choice == "replace"
                    && sel.start >= range.start
                    && sel.end <= range.end
                    && let Some(value) = self.query.replacement_at(&re, source, &local)?
                {
                    ensure!(!self.doc().locked(), "Read-only document");
                    let length = value.len();
                    self.replace(sel, value, false, w, cx);
                    if limited {
                        self.query.scope.end = range.end - local.len() + length
                    }
                    let new_text = self.input().read(cx).value();
                    let end = if limited { self.query.scope.end } else { new_text.len() };
                    let at = if backward { local.start } else { local.start + length };
                    if let Some(found) =
                        self.query.next_match(&re, &new_text[range.start..end], at..at, backward)?
                    {
                        self.highlight(found.start + range.start..found.end + range.start, cx)
                    }
                } else if let Some(found) = self.query.next_match(&re, source, local, backward)? {
                    self.highlight(found.start + range.start..found.end + range.start, cx)
                } else {
                    self.message = "No matches found".into()
                }
            }
            "replace_all" => {
                ensure!(!self.doc().locked(), "Read-only document");
                let (count, next) = self.query.replace_matches(&re, source)?;
                if count > 0 {
                    if limited {
                        self.query.scope = range.start..range.start + next.len()
                    }
                    self.replace(range, next, limited, w, cx);
                }
                self.message = format!("{count} occurrences replaced.")
            }
            "count" => self.message = format!("{} matches", re.count(source)?),
            "mark" | "bookmark" => {
                let mut matches = re.ranges(source, range.start)?;
                self.message = format!("{} matches", matches.len());
                if !self.query.purge {
                    matches.extend(self.doc().marks[0].get_ranges(cx));
                    matches.sort_by_key(|r| r.start);
                    matches.dedup()
                }
                if choice == "bookmark" || self.query.bookmark {
                    let mut rows: std::collections::BTreeSet<_> =
                        matches.iter().map(|m| lines::number(&text, m.start)).collect();
                    if !self.query.purge {
                        rows.extend(
                            self.doc().bookmarks.get_ranges(cx).into_iter().map(|r| lines::number(&text, r.start)),
                        )
                    }
                    self.set_bookmarks(rows, &text, cx)
                }
                self.mark(0, matches, cx)
            }
            "replace_files" => self.confirm_folder(cx),
            "files" => {
                self.folder_job = Default::default();
                let stop = self.folder_job.clone();
                let open = if self.settings.enabled("CHECK_FIF_IGNOREOPENEDFILES") {
                    Default::default()
                } else {
                    self.open_search_files(cx)
                };
                let query = self.query.clone();
                let projects = self.project_sources();
                self.search_generation += 1;
                let serial = self.search_generation;
                self.message = self.settings.tr("Searching...").into();
                let detect = self.settings.enabled("CHECK_DETECTENCODING");
                self.work(
                    w,
                    cx,
                    move || Ok((query.files_with(&open, &stop, projects, detect), query)),
                    move |pad, (result, query), w, cx| {
                        if serial == pad.search_generation && pad.dialog == "FINDINFILES" {
                            if pad.folder_job.cancelled()
                                || query != pad.query
                                || [query.find, query.replace, query.directory, query.filter]
                                    .iter()
                                    .enumerate()
                                    .any(|(i, v)| pad.field(i, cx) != *v)
                            {
                                pad.message.clear();
                                return;
                            }
                            match result {
                                Ok((hits, searched)) => pad.show_hits(hits, searched, w, cx),
                                Err(error) => pad.feedback(pad.settings.tr(&error.to_string()).to_owned(), cx),
                            }
                        }
                    },
                )
            }
            _ => {
                let mut hits = vec![];
                for d in &self.docs {
                    if choice == "all" || d.id == self.doc().id {
                        let path = d.path.clone().unwrap_or_else(|| PathBuf::from(d.title()));
                        let value = d.input.read(cx).value();
                        let scope = if limited && choice != "all" { range.clone() } else { 0..value.len() };
                        search::collect(&value, &re, &path, Some(d.id), scope, &mut hits)?;
                    }
                }
                let searched = if choice == "all" { self.docs.len() } else { 1 };
                self.show_hits(hits, searched, w, cx);
            }
        }
        Ok(())
    }
}
