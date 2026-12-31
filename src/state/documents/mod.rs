mod edits;
pub(super) use edits::EditMap;
mod files;
mod finder;
mod save;
mod tabs;
mod watch;
pub use watch::Disk;
mod panels;
mod recovery;
mod refine;
pub use refine::ResultTabs;
mod results;
pub use recovery::Recovery;
mod layout;
mod save_all;
pub use save_all::SaveAll;
mod scroll;
pub use scroll::ScrollSync;
mod split;
mod views;
mod workspace;
use super::*;
use crate::foundation::catalog;
use gpui_kit::component::input::InputEvent;

impl Pad {
    pub fn add(
        &mut self,
        path: Option<PathBuf>,
        text: String,
        format: Format,
        modified: Option<SystemTime>,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Some(path) = &path {
            self.settings.remove_recent(path);
        }
        let name = path
            .as_ref()
            .and_then(|p| p.file_name())
            .map_or_else(|| format!("new {}", self.untitled), |s| s.to_string_lossy().into_owned());
        let language = path
            .as_deref()
            .map(|p| self.settings.detect_language(&self.workspace.languages, p, self.dark))
            .unwrap_or_else(|| self.settings.new_language());
        let saved: SharedString = text.into();
        let large = self.settings.large(saved.len());
        let wrap = self.settings.document_wrap(saved.len(), None);
        let input = self.make_editor(&language, saved.clone(), wrap, w, cx);
        let (bookmarks, smart, decorations, incremental, marks) = input.update(cx, |input, cx| {
            if !large {
                input.apply_highlighter_fold_candidates(crate::editor::lines::folds(&saved), cx)
            }
            input.set_selected_range(0..0, cx);
            (
                input.create_gutter_decorations_collection(vec![], cx),
                input.create_decorations_collection(vec![], cx),
                links::Decorations::new(input, cx),
                input.create_decorations_collection(vec![], cx),
                (0..6).map(|_| input.create_decorations_collection(vec![], cx)).collect(),
            )
        });
        self.recovery.changed = true;
        self.serial += 1;
        let id = self.serial;
        self.attach_editor(id, &input, w, cx);
        let changes = crate::editor::changes::History::new(input.read(cx).text());
        cx.subscribe(&input, move |pad, editor, event: &gpui_kit::component::input::InputEditsEvent, cx| {
            let enabled = pad.settings.tracks_changes();
            if let Some(doc) = pad.docs.iter_mut().find(|d| d.id == id && d.input == editor) {
                for (edit, after) in event.edits() {
                    doc.changes.update(edit, after, enabled);
                }
                cx.notify();
            }
        })
        .detach();
        let right = self.workspace.right_active;
        if right {
            self.workspace.right_tabs.push(id);
        }
        self.docs.push(Document {
            wrap,
            hidden: vec![],
            right,
            mirror: None,
            id,
            input,
            path,
            name,
            saved,
            original: format.clone(),
            format,
            external: None,
            dirty: false,
            readonly: self.workspace.launch.readonly(),
            file_readonly: false,
            pinned: false,
            renamed: false,
            color: 0,
            language,
            modified,
            bookmarks,
            decorations,
            smart,
            incremental,
            marks,
            anchor: None,
            selection: Default::default(),
            monitoring: false,
            changes,
            saving: false,
        });
        self.active = self.docs.len() - 1;
        self.reveal_tab();
        self.remember_tab();
        self.focus(w, cx);
    }
    pub fn remember_tab(&mut self) {
        let id = self.doc().row_key(self.workspace.right_active);
        self.workspace.recent_tabs.retain(|&tab| tab != id);
        self.workspace.recent_tabs.insert(0, id);
    }
    pub fn select(&mut self, idx: usize, w: &mut Window, cx: &mut Context<Self>) {
        if idx >= self.docs.len() {
            return;
        }
        let right = if self.docs[idx].in_view(self.workspace.right_active) {
            self.workspace.right_active
        } else {
            !self.workspace.right_active
        };
        self.select_view(idx, right, w, cx)
    }

    pub fn close(&mut self, cmd: &str, w: &mut Window, cx: &mut Context<Self>) {
        if self.waiting || self.docs.iter().any(|d| d.saving) {
            return;
        }
        if !self.closing.is_empty() {
            return;
        }
        if cmd == "FILE_CLOSE" && self.doc().mirror.is_some() {
            return self.close_copy(w, cx);
        }
        self.exiting = cmd == "FILE_EXIT";
        if self.exiting && self.snapshots_enabled() {
            self.finish_exit(w, cx);
            return;
        }
        self.pending_close.clear();
        self.workspace.closing_copies.clear();
        let right = self.workspace.right_active;
        self.closing = self
            .docs
            .iter()
            .enumerate()
            .filter(|(idx, d)| match cmd {
                "FILE_CLOSE" => *idx == self.active,
                "FILE_CLOSEALL_BUT_CURRENT" => *idx != self.active,
                "FILE_CLOSEALL_BUT_PINNED" => !d.pinned,
                "FILE_CLOSEALL_TOLEFT" => self.side_of_tab(*idx) == Some(std::cmp::Ordering::Less),
                "FILE_CLOSEALL_TORIGHT" => self.side_of_tab(*idx) == Some(std::cmp::Ordering::Greater),
                "FILE_CLOSEALL_UNCHANGED" => d.in_view(right) && !d.changed(),
                _ => true,
            })
            .map(|(_, d)| d.id)
            .collect();
        if matches!(cmd, "FILE_CLOSEALL_TOLEFT" | "FILE_CLOSEALL_TORIGHT" | "FILE_CLOSEALL_UNCHANGED") {
            let copies: std::collections::HashSet<_> =
                self.docs.iter().filter(|d| d.mirror.is_some()).map(|d| d.id).collect();
            self.closing.retain(|id| {
                if copies.contains(id) {
                    self.workspace.closing_copies.push((*id, !right));
                    false
                } else {
                    true
                }
            });
        } else if cmd == "FILE_CLOSEALL_BUT_CURRENT" && self.doc().mirror.is_some() {
            self.workspace.closing_copies.push((self.doc().id, right));
        }
        self.advance(false, w, cx)
    }

    pub fn advance(&mut self, mut discard: bool, w: &mut Window, cx: &mut Context<Self>) {
        while let Some(id) = self.closing.front().copied() {
            if let Some(idx) = self.docs.iter().position(|d| d.id == id) {
                if !discard && self.docs[idx].changed() {
                    self.activate_view(
                        idx,
                        if self.docs[idx].in_view(self.workspace.right_active) {
                            self.workspace.right_active
                        } else {
                            !self.workspace.right_active
                        },
                    );
                    self.dialog = "close".into();
                    cx.notify();
                    return;
                }
                self.pending_close.push(id)
            }
            discard = false;
            self.closing.pop_front();
        }
        if self.exiting {
            self.finish_exit(w, cx)
        } else {
            self.recovery.changed = true;
            let active = self.doc().id;
            for (id, keep) in std::mem::take(&mut self.workspace.closing_copies) {
                if let Some(idx) = self.docs.iter().position(|d| d.id == id) {
                    self.remove_copy(idx, keep, cx);
                }
            }
            for id in std::mem::take(&mut self.pending_close) {
                if let Some(idx) = self.docs.iter().position(|d| d.id == id) {
                    let d = self.docs.remove(idx);
                    self.workspace.recent_tabs.retain(|&id| d.row_side(id).is_none());
                    if let Some(path) = d.path {
                        self.settings.remember_closed(path)
                    }
                }
            }
            self.after_close(active);
            if self.docs.is_empty() {
                self.blank(w, cx);
                if self.settings.enabled("CHECK_TAB_LAST_EXIT") {
                    self.finish_exit(w, cx);
                    return;
                }
            }
            self.focus(w, cx);
            self.checkpoint(w, cx);
            self.resume_windows(w, cx);
        }
    }
    pub fn cancel(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        if self.dialog.starts_with("project_") {
            return self.project_cancel(w, cx);
        }
        self.workspace.link_target = None;
        if self.dialog == "column" {
            self.workspace.column.reset();
        }
        if self.dialog == "range" {
            self.character_range.cancel();
        }
        if self.dialog == "refine" {
            self.folder_job.cancel();
            self.search_generation += 1;
            self.dialog.clear();
            self.message.clear();
            self.result_focus.focus(w, cx);
            cx.notify();
            return;
        }
        if matches!(self.dialog.as_str(), "FINDINFILES" | "confirm_folder") {
            self.folder_job.cancel();
        }
        if self.dialog == "confirm_folder" {
            if !self.waiting {
                self.return_to_folder(w, cx);
            }
            return;
        }
        if self.dialog == "FINDINFILES" {
            self.search_generation += 1;
        }
        if matches!(self.dialog.as_str(), "settings" | "style")
            && let Some(previous) = self.workspace.before_settings.take()
        {
            self.settings = previous;
            self.theme(w, cx);
            self.apply_editor(w, cx)
        }
        self.dialog.clear();
        self.pending_close.clear();
        self.workspace.closing_copies.clear();
        self.message.clear();
        self.save_queue.clear();
        self.finish_save_all(w, cx);
        self.closing.clear();
        self.exiting = false;
        self.menu = Popup::default();
        self.focus(w, cx);
        self.resume_windows(w, cx);
    }
}
