use crate::{foundation::catalog, state::Pad};
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::{prelude::FluentBuilder, *};

use crate::editor::lines::grouped;

impl Pad {
    pub fn checked(&self, id: &str) -> bool {
        match id {
            "" => false,
            id if id.starts_with("tab:") => id[4..].parse::<usize>() == Ok(self.active),
            "DOCLIST_EXTENSION" | "DOCLIST_PATH" | "DOCLIST_GROUP" | "OUTLINE_DEFAULT" | "FINDER_WRAP"
            | "FINDER_PURGE" => self.settings.enabled(id),
            "VIEW_WRAP" => self.doc().wrap,
            "VIEW_INDENT_GUIDE" => self.settings.indent,
            "VIEW_MONITORING" => self.doc().monitoring,
            "VIEW_ALL_CHARACTERS" => self.settings.all_symbols(),
            "VIEW_TAB_SPACE" | "VIEW_EOL" | "VIEW_NPC" | "VIEW_NPC_CCUNIEOL" | "VIEW_WRAP_SYMBOL" => {
                self.settings.enabled(id)
            }
            "VIEW_ZOOM_SYNC" => self.settings.enabled(id),
            "VIEW_SYNSCROLLV" => self.workspace.sync_v,
            "VIEW_SYNSCROLLH" => self.workspace.sync_h,
            "EDIT_TOGGLEREADONLY" => self.doc().readonly,
            "EDIT_TOGGLESYSTEMREADONLY" => self.doc().file_readonly,
            "MACRO_STARTRECORDINGMACRO" => self.recording,
            "FORMAT_TODOS" => self.doc().format.eol == "\r\n",
            "FORMAT_TOUNIX" => self.doc().format.eol == "\n",
            "FORMAT_TOMAC" => self.doc().format.eol == "\r",
            _ => {
                self.workspace.dock.tabs.contains(&id)
                    || id == self.workspace.panel
                    || id.strip_prefix("LANG_") == Some(&self.doc().language)
                    || id.strip_prefix("FORMAT_") == Some(&self.doc().format.encoding)
            }
        }
    }
    pub fn enabled(&self, id: &str, cx: &App) -> bool {
        if self.forbidden(id) {
            return false;
        }
        let doc = self.doc();
        match id {
            _ if id.starts_with("PROJECT_") => self.project_enabled(id),
            "SEARCH_CHANGED_NEXT" | "SEARCH_CHANGED_PREV" | "SEARCH_CLEAR_CHANGE_HISTORY" => {
                self.settings.tracks_changes()
            }
            "SEARCH_GOTOMATCHINGBRACE" | "SEARCH_SELECTMATCHINGBRACES" => self.has_brace_match(cx),
            "FINDER_PURGE" => self.workspace.result_tabs.current == 0,
            "FINDER_REFINE" => !self.workspace.history.entries.is_empty(),
            "FOCUS_ON_FOUND_RESULTS" => {
                self.workspace.results_visible || !self.workspace.history.entries.is_empty()
            }
            "PIN" => self.settings.enabled("CHECK_ENABLETABPIN"),
            "VIEW_TAB_MOVEFORWARD" | "VIEW_TAB_MOVEBACKWARD" | "VIEW_GOTO_START" | "VIEW_GOTO_END" => {
                self.tab_target(id).is_some()
            }
            "VIEW_GOTO_NEW_INSTANCE" | "VIEW_LOAD_IN_NEW_INSTANCE" => doc.path.is_some() && !doc.changed(),
            "FILE_CLOSEALL_BUT_CURRENT" => self.docs.len() > 1 || doc.mirror.is_some(),
            "FILE_CLOSEALL_BUT_PINNED" => {
                self.docs.iter().any(|d| d.pinned) && self.docs.iter().any(|d| !d.pinned)
            }
            "FILE_CLOSEALL_TOLEFT" => self.view_tabs(self.workspace.right_active).first() != Some(&self.active),
            "FILE_CLOSEALL_TORIGHT" => self.view_tabs(self.workspace.right_active).last() != Some(&self.active),
            "FILE_CLOSEALL_UNCHANGED" => {
                self.docs.iter().any(|d| d.in_view(self.workspace.right_active) && !d.changed())
            }
            "EDIT_TOGGLEREADONLY" => !doc.monitoring,
            "FILE_SAVE" => !doc.saving && !doc.locked() && doc.changed(),
            "FILE_SAVEALL" => self.docs.iter().any(super::super::state::Document::changed),
            "FILE_RELOAD"
            | "FILE_DELETE"
            | "FILE_OPEN_DEFAULT_VIEWER"
            | "VIEW_MONITORING"
            | "FILE_OPEN_FOLDER"
            | "FILE_OPEN_CMD"
            | "FILE_OPEN_POWERSHELL"
            | "FILE_CONTAININGFOLDERASWORKSPACE"
            | "EDIT_TOGGLESYSTEMREADONLY" => doc.path.is_some(),
            "EDIT_CUT" | "EDIT_COPY" => !self.input().read(cx).selected_range().is_empty(),
            "EDIT_COLUMNMODE" => !doc.locked(),
            "EDIT_PASTE" | "EDIT_PASTE_AS_HTML" | "EDIT_PASTE_AS_RTF" => !doc.locked(),
            "VIEW_SYNSCROLLV" | "VIEW_SYNSCROLLH" | "VIEW_SWITCHTO_OTHER_VIEW" => self.workspace.second.is_some(),
            "MACRO_RUNMULTIMACRODLG" => {
                !self.recording && (!self.recorded.is_empty() || !self.settings.macros.is_empty())
            }
            "MACRO_STARTRECORDINGMACRO" => !self.recording,
            "MACRO_STOPRECORDINGMACRO" => self.recording,
            _ if id.starts_with("MACRO_") => !self.recording && !self.recorded.is_empty(),
            _ => true,
        }
    }

    pub fn icon(&self, id: &str, enabled: bool, toolbar: bool, w: &Window) -> impl IntoElement {
        let large = toolbar && (self.settings.enabled("RADIO_BIGICON") || self.settings.enabled("RADIO_BIGICON2"));
        let size = if large {
            24.
        } else if self.settings.fluent() {
            16.
        } else {
            19.
        };
        let (path, dimmed) =
            crate::assets::fluent::path(&self.settings, self.dark, id, !enabled, size * w.scale_factor());
        img(SharedString::from(path))
            .size(px(size))
            .flex_shrink_0()
            .when(toolbar && !enabled && !dimmed, |d| d.opacity(0.34))
    }

    pub fn toolbar(&self, w: &Window, cx: &mut Context<Self>) -> impl IntoElement {
        let large = self.settings.enabled("RADIO_BIGICON") || self.settings.enabled("RADIO_BIGICON2");
        let mut row = div()
            .id("toolbar")
            .flex()
            .items_center()
            .w_full()
            .flex_shrink_0()
            .h(px(if large { 36. } else { 27. }))
            .px(px(3.))
            .overflow_x_scroll()
            .border_b_1()
            .border_color(self.edge());
        let hover = self.hover();
        for id in catalog::TOOLBAR.lines() {
            if id.is_empty() {
                row = row.child(div().flex_shrink_0().h(px(18.)).w(px(1.)).mx(px(3.5)).bg(self.edge()));
                continue;
            }
            let enabled = self.enabled(id, cx);
            let label = catalog::command(id).map(|m| self.caption(m)).unwrap_or_default();
            row = row.child(
                div()
                    .id(id)
                    .size(px(if large { 31. } else { 24. }))
                    .flex()
                    .flex_shrink_0()
                    .items_center()
                    .justify_center()
                    .when(self.checked(id), |d| d.bg(hover).border_1().border_color(rgb(0x64a4d9)))
                    .when(enabled, |d| {
                        d.hover(move |s| s.bg(hover))
                            .on_click(cx.listener(move |pad, _, w, cx| pad.dispatch(id, w, cx)))
                    })
                    .tooltip(move |w, cx| Tooltip::new(label.clone()).build(w, cx))
                    .child(self.icon(id, enabled, true, w)),
            )
        }
        row
    }

    pub fn status_metrics(&self, cx: &App) -> (String, String) {
        use gpui_kit::component::input::RopeExt;
        let doc = self.doc();
        let state = doc.editor_in(self.workspace.right_active).read(cx);
        let text = state.text();
        let lines = text.lines_len();
        let extra = doc.format.eol.len().saturating_sub(1);
        let length = text.len() + lines.saturating_sub(1) * extra;
        let size = format!("length: {}    lines: {}", grouped(length), grouped(lines));
        let cursor = state.cursor();
        let (row, column) = self.caret_coordinates(cx);
        let range = state.selected_range();
        let detail = if !self.selection().summary.is_empty() && self.selection().ranges.first() == Some(&range) {
            self.selection().summary.clone()
        } else if range.is_empty() {
            format!("Pos: {}", grouped(cursor + row * extra + 1))
        } else {
            let first = text.offset_to_point(range.start).row;
            let last = text.offset_to_point(range.end).row;
            let touched = last - first + usize::from(text.line_start_offset(last) != range.end);
            let chars = text.slice(range).chars().count() + (last - first) * extra;
            format!("Sel: {} | {}", grouped(chars), grouped(touched))
        };
        (size, format!("Ln: {}    Col: {}    {detail}", grouped(row + 1), grouped(column + 1)))
    }

    pub fn status(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let doc = self.doc();
        let (size, position) = self.status_metrics(cx);
        let lang = if doc.language == "TEXT" {
            "Normal text file".into()
        } else if let Some(name) = doc.language.strip_prefix("UDL:") {
            format!("{name} file")
        } else {
            format!(
                "{} file",
                catalog::command(&format!("LANG_{}", doc.language)).map_or(&doc.language, |m| &m.label)
            )
        };
        let mut row = div()
            .flex()
            .w_full()
            .h(px(23.))
            .flex_shrink_0()
            .items_center()
            .text_size(px(13.5))
            .border_t_1()
            .border_color(self.edge());
        for (i, (label, width, cmd)) in [
            (lang, 0., "Language"),
            (size, 220., "VIEW_SUMMARY"),
            (position, 260., "SEARCH_GOTOLINE"),
            (doc.format.ending().into(), 128., "EOL Conversion"),
            (doc.format.label(), 120., "Encoding"),
            (if self.workspace.overtype { "OVR" } else { "INS" }.into(), 45., "EDIT_OVERTYPE"),
        ]
        .into_iter()
        .enumerate()
        {
            let menu = matches!(cmd, "Language" | "EOL Conversion" | "Encoding");
            row = row.child(
                div()
                    .id(("status", i))
                    .truncate()
                    .px(px(6.))
                    .border_r_1()
                    .border_color(self.edge())
                    .when(width == 0., gpui::Styled::flex_1)
                    .when(width != 0., |d| d.w(px(width)))
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |pad, e: &MouseDownEvent, w, cx| {
                            if menu && e.click_count == 2 {
                                pad.status_menu(cmd, e.position, cx)
                            } else if !menu && e.click_count == if cmd == "EDIT_OVERTYPE" { 1 } else { 2 } {
                                pad.dispatch(cmd, w, cx)
                            }
                        }),
                    )
                    .when(menu, |item| {
                        item.on_mouse_down(
                            MouseButton::Right,
                            cx.listener(move |pad, e: &MouseDownEvent, _, cx| {
                                pad.status_menu(cmd, e.position, cx)
                            }),
                        )
                    })
                    .child(label),
            )
        }
        row
    }
}
