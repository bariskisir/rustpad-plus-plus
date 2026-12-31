use super::*;
use crate::editor::search::Hit;

impl Pad {
    pub fn show_hits(&mut self, hits: Vec<Hit>, searched: usize, w: &mut Window, cx: &mut Context<Self>) {
        self.search_generation += 1;
        let group = self.settings.enabled("CHECK_SHOWONCEPERFOUNDLINE");
        if self.settings.enabled("CHECK_FINDDLG_ALWAYS_VISIBLE") {
            self.message.clear();
        } else {
            self.cancel(w, cx);
        }
        self.switch_results(0, cx);
        let ws = &mut self.workspace;
        let finder = crate::state::finder::Finder::new(&hits, self.query.find.clone(), searched, group);
        ws.history.push(finder, hits, self.settings.enabled("FINDER_PURGE"));
        ws.results_visible = true;
        self.reset_result_scroll();
        cx.notify()
    }

    pub fn next_hit(&mut self, back: bool, w: &mut Window, cx: &mut Context<Self>) {
        let Some(batch) = self.workspace.history.active() else { return };
        let n = batch.results.len();
        if n == 0 {
            return;
        }
        let index = match (batch.hit, back) {
            (None, true) => n - 1,
            (None, false) => 0,
            (Some(i), true) => (i + n - 1) % n,
            (Some(i), false) => (i + 1) % n,
        };
        self.go_hit(index, w, cx)
    }

    fn focus_hit(&self, hit: &Hit, cx: &mut Context<Self>) {
        let value = self.input().read(cx).value();
        if let Some(range) = hit.locate(&value) { self.highlight(range, cx) } else { self.goto(hit.row, cx) }
    }

    pub fn go_hit(&mut self, index: usize, w: &mut Window, cx: &mut Context<Self>) {
        let Some(hit) = self.workspace.history.active().and_then(|b| b.results.get(index)).cloned() else {
            return;
        };
        let ws = &mut self.workspace;
        ws.results_visible = true;
        let row = ws.history.reveal(index);
        self.search_generation += 1;
        self.reveal_result();
        cx.notify();
        if let Some(idx) = self
            .docs
            .iter()
            .position(|d| Some(d.id) == hit.document)
            .or_else(|| self.docs.iter().position(|d| d.path.as_deref() == Some(hit.path.as_ref())))
        {
            self.select(idx, w, cx);
            self.focus_hit(&hit, cx);
            return;
        }
        if hit.document.is_some() && !hit.path.is_absolute() {
            return;
        }
        let path = hit.path.to_path_buf();
        let serial = self.search_generation;
        let original = self.doc().id;
        let defaults = self.settings.open_format();
        let detect = self.settings.enabled("CHECK_DETECTENCODING");
        let opening = self.settings.large_file_opening();
        self.work(
            w,
            cx,
            move || Ok(super::files::load(path, &defaults, opening, detect)),
            move |pad, result, w, cx| {
                if serial != pad.search_generation
                    || pad.workspace.history.cursor != row
                    || pad.workspace.history.active().and_then(|b| b.hit) != Some(index)
                    || original != pad.doc().id
                    || !pad.dialog.is_empty()
                {
                    return;
                }
                match result {
                    Ok(None) => (),
                    Ok(Some((path, text, format, time, readonly))) => {
                        if let Some(i) = pad.docs.iter().position(|d| d.path.as_ref() == Some(&path)) {
                            pad.select(i, w, cx)
                        } else {
                            pad.opened_path(&path);
                            pad.add(Some(path), text, format, time, w, cx);
                        }
                        pad.current().file_readonly = readonly;
                        pad.focus_hit(&hit, cx);
                    }
                    Err(error) => pad.alert(error, cx),
                }
            },
        )
    }
}
