use super::*;
use std::io::ErrorKind;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Disk {
    Missing,
    Present(SystemTime),
}

impl Disk {
    fn read(path: &std::path::Path) -> Option<(Self, bool)> {
        match path.metadata() {
            Ok(info) if info.is_file() => {
                Some((Self::Present(info.modified().ok()?), info.permissions().readonly()))
            }
            Err(error) if error.kind() == ErrorKind::NotFound => Some((Self::Missing, false)),
            _ => None,
        }
    }
}

impl Pad {
    fn can_check_disk(&self) -> bool {
        !self.waiting
            && !self.exiting
            && self.closing.is_empty()
            && self.dialog.is_empty()
            && self.menu.levels.is_empty()
            && self.workspace.switching.is_empty()
    }

    fn watches(&self, doc: &Document) -> bool {
        if doc.saving || doc.path.is_none() {
            return false;
        }
        if doc.monitoring {
            return true;
        }
        match self.settings.values.get("COMBO_FILEUPDATECHOICE").map(String::as_str) {
            Some("Disable") => false,
            Some("Enable for all opened files") => true,
            _ => doc.id == self.doc().id || self.workspace.second == Some(doc.id),
        }
    }

    pub fn check_disk(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        if self.checking_disk || !self.can_check_disk() {
            return;
        }
        let files: Vec<_> = self
            .docs
            .iter()
            .filter(|d| self.watches(d))
            .filter_map(|d| Some((d.id, d.path.clone()?, d.modified, d.external, d.file_readonly)))
            .collect();
        if files.is_empty() {
            return;
        }
        self.checking_disk = true;
        self.work(
            w,
            cx,
            move || {
                Ok(files.into_iter().find_map(|(id, path, time, external, before)| {
                    let (actual, readonly) = Disk::read(&path)?;
                    let previous = external.or(time.map(Disk::Present));
                    let change = (Some(actual) != previous).then_some(actual);
                    (change.is_some() || readonly != before)
                        .then_some((id, path, time, external, before, readonly, change))
                }))
            },
            |pad, result, w, cx| {
                pad.checking_disk = false;
                let Some((id, path, time, external, before, readonly, change)) = result else { return };
                if !pad.can_check_disk() {
                    return;
                }
                if let Some(index) = pad.docs.iter().position(|d| {
                    d.id == id
                        && d.path.as_ref() == Some(&path)
                        && d.modified == time
                        && d.external == external
                        && d.file_readonly == before
                        && pad.watches(d)
                }) {
                    pad.docs[index].file_readonly = readonly;
                    if let Some(actual) = change {
                        pad.disk_changed(index, actual, w, cx);
                    }
                    cx.notify();
                }
            },
        )
    }

    fn disk_changed(&mut self, index: usize, actual: Disk, w: &mut Window, cx: &mut Context<Self>) {
        let doc = &self.docs[index];
        let dirty = doc.changed();
        if actual != Disk::Missing && !dirty && (doc.monitoring || self.settings.enabled("CHECK_UPDATESILENTLY")) {
            self.reload_document(index, Some(actual), w, cx);
            return;
        }
        let (dialog, question) = match actual {
            Disk::Missing => ("missing", "This file no longer exists. Keep it in the editor?"),
            _ if dirty => {
                ("external", "Another program modified this file. Reload it and discard your unsaved changes?")
            }
            _ => ("external", "Another program modified this file. Reload it?"),
        };
        self.select(index, w, cx);
        if actual == Disk::Missing {
            let d = self.current();
            d.dirty |= dirty;
            d.modified = None;
        }
        self.current().external = Some(actual);
        self.current().monitoring = false;
        self.recovery.changed = true;
        self.dialog = dialog.into();
        self.message = format!("{}\n\n{}", self.doc().title(), self.settings.tr(question));
        cx.notify();
    }

    pub fn reload(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        self.reload_document(self.active, None, w, cx);
    }

    fn reload_document(&mut self, index: usize, detected: Option<Disk>, w: &mut Window, cx: &mut Context<Self>) {
        let doc = &self.docs[index];
        let Some(path) = doc.path.clone() else { return };
        let id = doc.id;
        let old = doc.input.read(cx).value();
        let time = doc.modified;
        let before = doc.format.clone();
        let external = doc.external;
        self.checking_disk = true;
        let source = path.clone();
        let defaults = self.settings.open_format();
        let detect = self.settings.enabled("CHECK_DETECTENCODING");
        let opening = self.settings.large_file_opening();
        self.work(
            w,
            cx,
            move || Ok(files::load(source, &defaults, opening, detect)),
            move |pad, result, w, cx| {
                pad.checking_disk = false;
                let Some(index) = pad.docs.iter().position(|d| {
                    d.id == id
                        && d.path.as_ref() == Some(&path)
                        && d.modified == time
                        && d.external == external
                        && d.format == before
                        && !d.saving
                        && d.input.read(cx).value() == old
                        && (detected.is_none()
                            || (!d.changed()
                                && pad.watches(d)
                                && (d.monitoring || pad.settings.enabled("CHECK_UPDATESILENTLY"))))
                }) else {
                    return;
                };
                let (_, text, format, stamp, readonly) = match result {
                    Ok(Some(value)) => value,
                    Ok(None) => {
                        let doc = &mut pad.docs[index];
                        doc.monitoring = false;
                        if detected.is_some() {
                            doc.external = detected;
                        }
                        return;
                    }
                    Err(error) => {
                        if pad.dialog.is_empty() {
                            pad.alert(format!("{error:#}"), cx);
                        }
                        return;
                    }
                };
                let d = &mut pad.docs[index];
                let end = d.monitoring || pad.settings.enabled("CHECK_UPDATEGOTOEOF");
                d.saved = text.into();
                d.modified = stamp;
                d.file_readonly = readonly;
                d.external = None;
                d.format = format.clone();
                d.original = format;
                d.dirty = false;
                for editor in d.editors() {
                    editor.update(cx, |input, cx| {
                        let range = input.selected_range();
                        let scroll = input.scroll_y_f64();
                        input.set_value(d.saved.clone(), w, cx);
                        let clamp = |p| if end { d.saved.len() } else { d.saved.floor_char_boundary(p) };
                        input.set_selected_range(clamp(range.start)..clamp(range.end), cx);
                        if !end {
                            input.set_scroll_y_f64(scroll, cx);
                        }
                    });
                }
                d.changes = crate::editor::changes::History::new(d.input.read(cx).text());
                pad.recovery.changed = true;
                pad.checkpoint(w, cx);
            },
        );
    }
}
