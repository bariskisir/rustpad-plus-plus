use crate::state::{Pad, Popup};
use gpui_kit::*;

impl Pad {
    pub fn key(&mut self, e: &KeystrokeEvent, w: &mut Window, cx: &mut Context<Self>) {
        let k = &e.keystroke;
        let key = k.key.as_str();
        let m = k.modifiers;
        let ctrl = m.control || m.platform;
        let stop = |w: &mut Window, cx: &mut Context<Self>| {
            cx.stop_propagation();
            w.prevent_default()
        };
        if self.waiting {
            if key == "escape" && self.dialog == "confirm_folder" {
                self.folder_job.cancel();
            }
            stop(w, cx);
            return;
        }
        if self.dialog.is_empty()
            && self.workspace.udl.docked
            && (self.workspace.udl.inputs.iter().any(|(_, f)| f.read(cx).focus_handle(cx).is_focused(w))
                || !self.workspace.udl.prompt.is_empty()
                || !self.workspace.udl.style.is_empty())
        {
            if self.language_key(k, w, cx) {
                stop(w, cx)
            }
            return;
        }
        if key != "escape" && self.form_input_key(key, w, cx) {
            return;
        }
        if !self.dialog.is_empty() && self.modal_key(k, w, cx) {
            stop(w, cx);
            return;
        }
        if matches!(self.dialog.as_str(), "keys" | "range" | "column" | "run" | "language") {
            return;
        }
        if !self.dialog.is_empty() {
            if matches!(self.dialog.as_str(), "FIND" | "FINDINFILES" | "REPLACE" | "MARK")
                && let Some(tab) = self.key_command(k).and_then(|s| s.strip_prefix("SEARCH_"))
                && matches!(tab, "FIND" | "FINDINFILES" | "REPLACE" | "MARK")
            {
                let choice = tab.to_owned();
                self.answer(&choice, w, cx);
                stop(w, cx)
            } else if key == "tab" && matches!(self.dialog.as_str(), "REPLACE" | "FINDINFILES") && !ctrl && !m.alt
            {
                let order: &[usize] = if self.dialog == "REPLACE" {
                    &[0, 1]
                } else if self.projects.searching {
                    &[0, 1, 3]
                } else {
                    &[0, 1, 3, 2]
                };
                let current = order
                    .iter()
                    .position(|&i| self.fields[i].read(cx).focus_handle(cx).is_focused(w))
                    .unwrap_or(0);
                let offset = if m.shift { order.len() - 1 } else { 1 };
                let index = order[(current + offset) % order.len()];
                self.fields[index].update(cx, |f, cx| {
                    f.focus(w, cx);
                    f.select_all(w, cx)
                });
                stop(w, cx)
            } else if !self.workspace.form.dropdown.is_empty()
                && matches!(self.dialog.as_str(), "settings" | "style")
            {
                self.combo_key(key, w, cx);
                stop(w, cx)
            } else if self.dialog == "settings"
                && matches!(key, "up" | "down" | "home" | "end")
                && !self.fields.iter().any(|f| f.read(cx).focus_handle(cx).is_focused(w))
            {
                let page = self.workspace.form.page;
                let next = match key {
                    "home" => 0,
                    "end" => crate::foundation::appearance::STYLE_PAGE - 1,
                    "up" => page.saturating_sub(1),
                    _ => (page + 1).min(crate::foundation::appearance::STYLE_PAGE - 1),
                };
                self.read_page(cx);
                self.show_page(next, w, cx);
                stop(w, cx)
            } else if self.dialog == "goto" && m.alt && matches!(key, "o" | "l" | "g") {
                self.jump_mode(key, w, cx);
                stop(w, cx)
            } else if key == "escape" {
                self.cancel(w, cx);
                stop(w, cx)
            } else if key == "enter" {
                let choice = match self.dialog.as_str() {
                    "open_link" | "confirm_folder" | "project_remove" => "cancel",
                    "external" => "no",
                    "missing" => "yes",
                    "close" | "project_save" => "save",
                    "FIND" | "REPLACE" if m.shift => "prev",
                    "FIND" | "REPLACE" => "next",
                    "MARK" => "mark",
                    "FINDINFILES" => "files",
                    _ => "ok",
                };
                self.answer(choice, w, cx);
                stop(w, cx)
            } else if matches!(
                self.dialog.as_str(),
                "confirm_folder"
                    | "missing"
                    | "project_remove"
                    | "project_save"
                    | "external"
                    | "close"
                    | "message"
                    | "summary"
                    | "update"
                    | "FILE_RELOAD"
                    | "FILE_DELETE"
                    | "style"
            ) || self.dialog == "settings"
                && !self.fields.iter().any(|f| f.read(cx).focus_handle(cx).is_focused(w))
            {
                stop(w, cx)
            }
            return;
        }
        if self.menu.levels.is_empty() && (self.outline_key(k, w, cx) || self.incremental_key(k, w, cx)) {
            return;
        }
        if self.menu.levels.is_empty() && self.map_key(key, w, cx) {
            stop(w, cx);
            return;
        }
        if self.projects.focus.is_focused(w)
            && self.menu.levels.is_empty()
            && (self.list_key(k, w, cx) || self.browser_key(k, w, cx) || self.project_key(k, w, cx))
        {
            stop(w, cx);
            return;
        }
        if self.result_focus.is_focused(w) && self.menu.levels.is_empty() && self.result_key(k, w, cx) {
            stop(w, cx);
            return;
        }
        if !self.workspace.switching.is_empty() {
            match key {
                "tab" => self.cycle_tabs(!m.shift, w, cx),
                "up" | "left" => self.cycle_tabs(false, w, cx),
                "down" | "right" => self.cycle_tabs(true, w, cx),
                _ => self.finish_switch(key == "enter", w, cx),
            }
            stop(w, cx);
            return;
        }
        if self.completion_key(k, w, cx) {
            stop(w, cx);
            return;
        }
        if key == "f10" && !ctrl && !m.shift {
            if self.menu.root.is_none() {
                self.open_menu(0, cx)
            } else {
                self.menu = Popup::default();
                cx.notify()
            }
            stop(w, cx);
            return;
        }
        if key == "escape" && (!self.menu.levels.is_empty() || self.key_command(k) == Some("SCI_CANCEL")) {
            if !self.menu.levels.is_empty() {
                self.escape_menu(w, cx);
                stop(w, cx);
                return;
            }
            self.menu = Popup::default();
            self.leave_rectangle(key, cx);
            self.collapse_selections(cx);
            self.workspace.distraction = false;
            self.workspace.compact = false;
            if w.is_fullscreen() {
                w.toggle_fullscreen()
            }
            cx.notify();
            stop(w, cx);
            return;
        }
        if !ctrl && !m.alt && self.menu_character(key, w, cx) {
            stop(w, cx);
            return;
        }
        if !self.menu.levels.is_empty()
            && matches!(key, "up" | "down" | "left" | "right" | "enter" | "home" | "end" | "pageup" | "pagedown")
        {
            self.menu_key(key, w, cx);
            stop(w, cx);
            return;
        }
        let command = self.key_command(k).or_else(|| {
            if !ctrl && !m.alt || key.len() != 1 || key.chars().all(char::is_alphanumeric) {
                return None;
            }
            let mapped = cx.keyboard_mapper().map_key_equivalent(k.clone(), false);
            self.key_command(&Keystroke {
                key: mapped.key().into(),
                modifiers: *mapped.modifiers(),
                key_char: None,
            })
        });
        if command.is_none() && self.disabled_key(k) {
            stop(w, cx);
            return;
        }
        let owned = command.map(str::to_owned);
        let command = owned.as_deref();
        if !command.is_some_and(|id| {
            id.starts_with("VIEW_RECT_")
                || id.starts_with("EDIT_SORTLINES_")
                || matches!(id, "EDIT_DUP_SELECTION" | "EDIT_LINE_UP" | "EDIT_LINE_DOWN")
                || Self::cleanup_command(id)
                || matches!(id, "EDIT_COLUMNMODE" | "EDIT_DELETE" | "EDIT_DUP_LINE" | "EDIT_LINE_COPY")
                || id.strip_prefix("EDIT_").is_some_and(Self::selection_transform)
                || id == "SCI_DELETEBACK" && !self.option_checked("CHECK_COLUMN2MULTIEDITING")
        }) {
            self.leave_rectangle(key, cx);
        }
        if let Some(cmd) = command {
            if self.recording && matches!(cmd, "SCI_VCHOMEWRAP" | "SCI_LINEENDWRAP") {
                self.record_key(k)
            }
            if self.indent_key(cmd, w, cx) {
                if self.recording {
                    self.record_key(k);
                }
                stop(w, cx);
                return;
            }
            if !self.settings.shortcuts.contains_key(cmd)
                && crate::state::mapper::editor::native(cmd)
                && !self.multi_arrow(cmd)
            {
                if self.recording {
                    self.record_key(k)
                }
                return;
            }
            if matches!(cmd, "SWITCH_NEXT" | "SWITCH_PREVIOUS") {
                self.cycle_tabs(cmd == "SWITCH_NEXT", w, cx);
                stop(w, cx);
                return;
            }
            let primary = if cfg!(target_os = "macos") { m.platform } else { m.control };
            let native = matches!(key, "c" | "v" | "x" | "a") && primary && !m.alt && !m.shift
                || key == "delete" && !ctrl && !m.alt && !m.shift && self.selection().ranges.len() < 2;
            if matches!(cmd, "EDIT_COPY" | "EDIT_CUT")
                && self.input().read(cx).selected_range().is_empty()
                && !self.settings.enabled("CHECK_LINECUTCOPYWITHOUTSELECTION")
            {
                stop(w, cx);
                return;
            }
            if native
                && (cmd != "EDIT_PASTE" || self.selection().ranges.len() < 2)
                && !self.recording
                && !self.settings.shortcuts.contains_key(cmd)
                && matches!(cmd, "EDIT_DELETE" | "EDIT_SELECTALL" | "EDIT_COPY" | "EDIT_CUT" | "EDIT_PASTE")
            {
                return;
            }
            self.dispatch(cmd, w, cx);
            stop(w, cx);
            return;
        }
        if m.alt
            && !ctrl
            && !m.shift
            && let Some(i) = crate::foundation::catalog::menus()
                .iter()
                .position(|item| item.mnemonic.is_some_and(|c| key.starts_with(c) && key.chars().count() == 1))
        {
            self.open_menu(i, cx);
            stop(w, cx);
            return;
        }
        if !ctrl && !m.alt {
            if let Some(ch) = k.key_char.as_deref()
                && (self.settings.blocks_control_input(ch)
                    || self.insert_pair(ch, w, cx)
                    || self.overtype(ch, w, cx))
            {
                stop(w, cx);
            } else if self.recording {
                self.record_key(k)
            }
        }
    }
}
