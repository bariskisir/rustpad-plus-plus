use super::*;
use gpui_kit::component::input::{TabSize, WrappingIndent};

#[derive(Clone, Copy)]
pub(super) struct Indentation {
    pub tabs: TabSize,
    pub unindent: bool,
    pub inherited: bool,
}

impl Settings {
    pub fn wrap_indent(&self) -> WrappingIndent {
        if self.enabled("RADIO_LWDEF") { WrappingIndent::None } else { WrappingIndent::Same }
    }

    pub fn document_wrap(&self, bytes: usize, saved: Option<bool>) -> bool {
        saved.unwrap_or(self.wrap) && !(self.enabled("CHECK_PERFORMANCE_DEACTIVATEWORDWRAP") && self.large(bytes))
    }

    fn indentation(&self, language: &str) -> Indentation {
        let default = Indentation {
            tabs: TabSize { tab_size: self.tabs.clamp(1, 16), hard_tabs: self.hard_tabs },
            unindent: self.enabled("CHECK_BACKSPACEUNINDENT"),
            inherited: !language.is_empty(),
        };
        if language.is_empty() {
            return default;
        }
        let Some(value) = self.values.get(&format!("indent.{language}")) else {
            return if matches!(language, "PYTHON" | "YAML") {
                Indentation { tabs: TabSize { tab_size: 4, hard_tabs: false }, unindent: false, inherited: false }
            } else {
                default
            };
        };
        let mut parts = value.split(',');
        let Some(size) = parts.next().and_then(|s| s.parse::<usize>().ok()) else { return default };
        Indentation {
            tabs: TabSize { tab_size: size.clamp(1, 16), hard_tabs: parts.next() == Some("tab") },
            unindent: parts.next() == Some("unindent"),
            inherited: false,
        }
    }

    pub fn tab_size(&self, language: &str) -> TabSize {
        self.indentation(language).tabs
    }
}

impl Pad {
    pub fn tab_width(&self) -> usize {
        self.settings.tab_size(&self.doc().language).tab_size
    }

    pub(super) fn chosen_indent(&self) -> Indentation {
        self.settings.indentation(&self.workspace.form.indent_language)
    }

    fn store_indent(&mut self, indent: Indentation) {
        let language = &self.workspace.form.indent_language;
        let tabs = indent.tabs;
        if language.is_empty() {
            self.settings.tabs = tabs.tab_size;
            self.settings.hard_tabs = tabs.hard_tabs;
            if self.settings.enabled("CHECK_BACKSPACEUNINDENT") != indent.unindent {
                self.settings.options.insert("CHECK_BACKSPACEUNINDENT".into(), indent.unindent);
            }
            return;
        }
        let value = if indent.inherited {
            "default".to_owned()
        } else {
            let mode = if tabs.hard_tabs { "tab" } else { "space" };
            let back = if indent.unindent { "unindent" } else { "delete" };
            format!("{},{mode},{back}", tabs.tab_size)
        };
        self.settings.values.insert(format!("indent.{language}"), value);
    }

    pub(super) fn read_indent(&mut self, value: &str) {
        let mut indent = self.chosen_indent();
        if !indent.inherited
            && let Ok(size) = value.trim().parse::<usize>()
        {
            indent.tabs.tab_size = size.clamp(1, 16);
            self.store_indent(indent);
        }
    }

    fn refresh_indent(&self, w: &mut Window, cx: &mut Context<Self>) {
        let value = self.control_value("EDIT_TABSIZEVAL");
        self.fields[0].update(cx, |field, cx| field.set_value(value, w, cx));
        cx.notify();
    }

    pub(super) fn pick_indent(&mut self, value: &str, index: usize, w: &mut Window, cx: &mut Context<Self>) {
        self.read_indent(&self.field(0, cx));
        let language = match index {
            0 => "",
            1 => "TEXT",
            _ => {
                let Some(language) = catalog::menus()
                    .iter()
                    .flat_map(catalog::Menu::all)
                    .find(|m| m.label == value && m.id.starts_with("LANG_"))
                    .and_then(|m| m.id.strip_prefix("LANG_"))
                else {
                    return;
                };
                language
            }
        };
        self.workspace.form.indent_language = language.into();
        self.workspace.form.indent_index = index;
        if let Some(scroll) = self.workspace.form.lists.get("LIST_TABSETTNG") {
            scroll.scroll_to_item(index);
        }
        self.refresh_indent(w, cx);
    }

    pub(super) fn toggle_indent(&mut self, id: &str, w: &mut Window, cx: &mut Context<Self>) {
        if !self.option_active(id) {
            return;
        }
        self.read_indent(&self.field(0, cx));
        let mut indent = self.chosen_indent();
        match id {
            "CHECK_DEFAULTTABVALUE" => indent.inherited = !indent.inherited,
            "RADIO_USINGTAB" => indent.tabs.hard_tabs = true,
            "RADIO_REPLACEBYSPACE" => indent.tabs.hard_tabs = false,
            "CHECK_BACKSPACEUNINDENT" => indent.unindent = !indent.unindent,
            _ => return,
        }
        self.store_indent(indent);
        self.refresh_indent(w, cx);
        self.apply_editor(w, cx);
    }

    pub fn backspace_indent(&mut self, w: &mut Window, cx: &mut Context<Self>) -> bool {
        let doc = self.doc();
        let indent = self.settings.indentation(&doc.language);
        if !indent.unindent || doc.locked() || self.selection().ranges.len() > 1 {
            return false;
        }
        let editor = self.input();
        let input = editor.read(cx);
        if !input.selected_range().is_empty() || !input.focus_handle(cx).is_focused(w) {
            return false;
        }
        let cursor = input.cursor();
        let text = input.value();
        let start = text[..cursor].rfind('\n').map_or(0, |at| at + 1);
        let count = text[start..].bytes().take_while(|b| matches!(b, b'\t' | b' ')).count();
        if cursor == start || cursor > start + count {
            return false;
        }
        let width = indent.tabs.tab_size;
        let column = crate::editor::rectangle::width(&text[start..start + count], width);
        let stops = (column - 1) / width;
        let replacement = if indent.tabs.hard_tabs { "\t".repeat(stops) } else { " ".repeat(stops * width) };
        self.replace(start..start + count, replacement, false, w, cx);
        true
    }
}
