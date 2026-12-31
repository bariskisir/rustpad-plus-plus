mod cleanup;
mod comments;
mod complete;
pub(super) mod completion;
mod deletion;
mod editor_keys;
mod find;
mod folder;
mod hide;
mod indent;
mod jump;
pub(super) use jump::byte_target;
mod line_action;
mod movement;
pub(crate) mod multiple;
mod navigation;
pub(super) mod pairs;
mod paste;
mod search;
pub(super) mod signature;
mod sorting;
mod summary;
mod tokens;
mod transform;
pub(super) mod vertical;
mod view;
mod zoom;
use super::*;
use crate::{
    editor::{lines, search::Query, tools},
    foundation::catalog,
};
use gpui_kit::component::input;
use std::ops::Range;

impl Pad {
    pub fn replace(
        &mut self,
        range: Range<usize>,
        text: String,
        select: bool,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.replace_mapped(range, text, select, None, w, cx)
    }

    fn replace_mapped(
        &mut self,
        range: Range<usize>,
        text: String,
        select: bool,
        edits: Option<&documents::EditMap>,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.doc().locked() {
            return;
        }
        let new = range.start..range.start + text.len();
        self.input().update(cx, |input, cx| {
            input.set_selected_range(range, cx);
            input.replace(text, w, cx);
            if select {
                input.set_selected_range(new, cx)
            }
        });
        self.smart.revision += 1;
        self.recovery.changed = true;
        self.current().dirty = self.input().read(cx).value() != self.doc().saved;
        self.mirror_change(self.doc().id, &self.input(), edits, w, cx);
        cx.notify()
    }
    pub fn highlight(&self, range: Range<usize>, cx: &mut Context<Self>) {
        self.input().update(cx, |input, cx| input.set_selected_range(range, cx))
    }
    pub fn copy(&mut self, text: String, cx: &mut Context<Self>) {
        self.workspace.clipboard.retain(|s| s != &text);
        self.workspace.clipboard.insert(0, text.clone());
        self.workspace.clipboard.truncate(30);
        cx.write_to_clipboard(ClipboardItem::new_string(text))
    }
    pub fn edit(&mut self, id: &str, w: &mut Window, cx: &mut Context<Self>) {
        if id == "COLUMNMODE" {
            self.open_column(w, cx);
            return;
        }
        self.focus(w, cx);
        let editor = self.input();
        if let Some(action) = crate::editor::cleanup::Action::parse(id) {
            self.cleanup_lines(action, w, cx);
            return;
        }
        if let Some(action) = crate::editor::comments::Action::parse(id) {
            self.comment(action, w, cx);
            return;
        }
        if id.starts_with("SORTLINES_") {
            self.sort_lines(id, w, cx);
            return;
        }
        if let Some(format) = crate::foundation::clipboard::Format::parse(id) {
            self.paste_formatted(move || format.read(), w, cx);
            return;
        }
        if id == "PASTE" && self.selection().ranges.len() > 1 {
            if !self.doc().locked()
                && let Some(text) = cx.read_from_clipboard().and_then(|item| item.text())
                && !text.is_empty()
            {
                let text = text.replace("\r\n", "\n").replace('\r', "\n");
                editor.update(cx, |input, cx| input.replace(text, w, cx));
            }
            return;
        }
        if id == "DELETE" && self.delete_multiple(false, w, cx) {
            return;
        }
        if matches!(id, "UNDO" | "REDO") {
            if !self.doc().locked() {
                let action: Box<dyn Action> =
                    if id == "UNDO" { Box::new(input::Undo) } else { Box::new(input::Redo) };
                w.dispatch_action(action, cx);
            }
            return;
        }
        let input = editor.read(cx);
        let text = input.value();
        let sel = input.selected_range();
        let cursor = input.cursor();
        let chunk = &text[sel.clone()];
        let lines = lines::block(&text, sel.clone());
        let path = self.doc().path.clone().unwrap_or_default();
        let action: Option<Box<dyn Action>> = match id {
            "CUT" | "CUT_BINARY" => Some(Box::new(input::Cut)),
            "COPY" | "COPY_BINARY" => Some(Box::new(input::Copy)),
            "PASTE" | "PASTE_BINARY" => Some(Box::new(input::Paste)),
            "DELETE" => Some(Box::new(input::Delete)),
            "SELECTALL" => Some(Box::new(input::SelectAll)),
            "INS_TAB" => Some(Box::new(input::Indent)),
            "RMV_TAB" => Some(Box::new(input::Outdent)),

            _ => None,
        };
        if let Some(action) = action {
            if self.doc().locked() && !matches!(id, "COPY" | "COPY_BINARY" | "SELECTALL") {
                return;
            }
            if matches!(id, "COPY" | "CUT") && !chunk.is_empty() {
                self.copy(chunk.into(), cx)
            }
            w.dispatch_action(action, cx);
            return;
        }
        match id {
            _ if id.starts_with("AUTOCOMPLETE") || id.starts_with("FUNCCALLTIP") => self.complete(id, w, cx),
            "SPLIT_LINES" => {
                if self.selection().ranges.len() > 1 && self.selection().ranges.first() == Some(&sel) {
                    return;
                }
                let width = self.split_width(w, cx);
                let result = crate::editor::edges::split(&text[lines.clone()], width, self.tab_width());
                if result == text[lines.clone()] {
                    self.highlight(lines, cx)
                } else {
                    self.replace(lines, result, true, w, cx)
                }
            }
            "OVERTYPE" => self.workspace.overtype = !self.workspace.overtype,
            "TOGGLEREADONLY" => self.current().readonly = !self.doc().readonly,
            "SETREADONLYFORALLDOCS" | "CLEARREADONLYFORALLDOCS" => {
                for d in &mut self.docs {
                    d.readonly = id.starts_with("SET")
                }
            }
            "TOGGLESYSTEMREADONLY" => self.system_readonly(path, w, cx),
            "FULLPATHTOCLIP" => self.copy(self.doc().title(), cx),
            "FILENAMETOCLIP" => self.copy(self.doc().name.clone(), cx),
            "CURRENTDIRTOCLIP" => {
                if let Some(dir) = path.parent() {
                    self.copy(dir.display().to_string(), cx)
                }
            }
            "COPY_ALL_NAMES" | "COPY_ALL_PATHS" => self.copy(
                self.docs
                    .iter()
                    .map(|d| if id.ends_with("NAMES") { d.name.clone() } else { d.title() })
                    .collect::<Vec<_>>()
                    .join("\n"),
                cx,
            ),
            "BEGINENDSELECT" | "BEGINENDSELECT_COLUMNMODE" => {
                if let Some(start) = self.current().anchor.take() {
                    let start = text.floor_char_boundary(start.min(text.len()));
                    if id.ends_with("_COLUMNMODE") {
                        self.column_selection(&text, start, cursor, cx)
                    } else {
                        self.highlight(start.min(cursor)..start.max(cursor), cx)
                    }
                } else {
                    self.current().anchor = Some(cursor)
                }
            }
            "OPENSELECTEDFILETOEDIT" | "OPENSELECTEDFILEFOLDERINEXPLORER" => {
                let p = path.parent().unwrap_or(std::path::Path::new(".")).join(chunk.trim());
                if id.ends_with("TOEDIT") {
                    self.open_paths(vec![p], w, cx)
                } else if let Some(parent) = p.parent() {
                    cx.open_with_system(parent)
                }
            }
            "SEARCHONINTERNET" => cx.open_url(&format!(
                "{}{}",
                self.settings.search_url,
                url::form_urlencoded::byte_serialize(chunk.as_bytes()).collect::<String>()
            )),
            "CHANGESEARCHENGINE" => self.prompt("engine", &[&self.settings.search_url.clone()], w, cx),
            "COLUMNMODETIP" => self.alert(
                self.settings.tr(
                    "Hold Alt+Shift and use the arrow keys to select a rectangle. Press Alt+C to edit the column.",
                ),
                cx,
            ),
            "LINE_CUT" | "LINE_COPY" | "LINE_DELETE" | "LINE_TRANSPOSE" | "DELETE_LEFT" | "DELETE_RIGHT"
            | "DUP_LINE" | "DUP_SELECTION" => self.line_action(id, &text, cursor, w, cx),
            "LINE_UP" | "LINE_DOWN" | "BLANKLINEABOVECURRENT" | "BLANKLINEBELOWCURRENT" => {
                self.arrange_lines(id, &text, cursor, w, cx)
            }
            _ if id.starts_with("MULTISELECT") => self.multiple(id, &text, sel, cx),
            _ if Self::selection_transform(id) => self.transform_selection(id, &text, sel, w, cx),
            _ if id.starts_with("INSERT_DATETIME") => self.replace(
                sel,
                crate::editor::datetime::insert(
                    id,
                    &self.settings.date_format,
                    self.settings.enabled("DATETIMEFORMAT_REVERSEORDER_CHECK"),
                ),
                false,
                w,
                cx,
            ),
            _ => self.unsupported(id, cx),
        }
    }
}
