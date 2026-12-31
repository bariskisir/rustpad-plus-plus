use super::*;
use crate::editor::column::{self, Base, Content, Leading};
use std::ops::Range;

#[derive(Default)]
pub struct Column {
    pub numbers: bool,
    pub base: Base,
    pub upper: bool,
    pub leading: Leading,
    pub dropdown: &'static str,
    pub choice: usize,
    pub pending: bool,
    generation: usize,
    values: [String; 4],
}

impl Column {
    pub fn choices(&self) -> &'static [&'static str] {
        if self.dropdown == "hex" { &["a-f", "A-F"] } else { &["None", "Zeros", "Spaces"] }
    }

    fn content(&self, fields: &[String; 4]) -> Result<Content, usize> {
        if !self.numbers {
            return if fields[0].is_empty() { Err(0) } else { Ok(Content::Text(fields[0].clone())) };
        }
        let read = |i: usize| self.base.parse(&fields[i]).ok_or(i);
        Ok(Content::Numbers {
            base: self.base,
            upper: self.upper,
            leading: self.leading,
            initial: read(1)?,
            step: read(2)?,
            repeat: read(3)?,
        })
    }

    pub fn reset(&mut self) {
        self.generation += 1;
        self.pending = false;
        self.dropdown = "";
    }
}

impl Pad {
    pub fn select_ranges(&mut self, ranges: Vec<Range<usize>>, cx: &mut Context<Self>) {
        let Some(first) = ranges.first() else {
            return;
        };
        self.input().update(cx, |input, cx| {
            input.set_selected_range(first.clone(), cx);
            for range in ranges.iter().skip(1) {
                input.add_selection(range.clone(), cx);
            }
        });
        let input = self.input();
        let text = input.read(cx).text();
        let extra = self.doc().format.eol.len().saturating_sub(1);
        let selection = self.selection_mut();
        selection.replace_ranges(ranges);
        selection.refresh(text, extra);
    }

    pub fn collapse_selections(&mut self, cx: &mut Context<Self>) {
        if !self.selection().ranges.is_empty() {
            let selection = self.input().read(cx).selected_range();
            self.selection_mut().clear();
            self.highlight(selection, cx);
        }
    }

    pub fn open_column(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        if self.doc().locked() {
            return;
        }
        self.workspace.column.reset();
        let values = self.workspace.column.values.clone();
        self.prompt("column", &values.each_ref().map(String::as_str), w, cx);
        self.column_focus(usize::from(self.workspace.column.numbers), w, cx)
    }

    fn column_focus(&self, index: usize, w: &mut Window, cx: &mut Context<Self>) {
        self.fields[index].update(cx, |i, cx| {
            i.focus(w, cx);
            i.select_all(w, cx);
        })
    }

    pub fn column_option(&mut self, key: &'static str, w: &mut Window, cx: &mut Context<Self>) {
        let state = &mut self.workspace.column;
        if state.pending {
            return;
        }
        self.message.clear();
        let previous = state.base;
        let menu = state.dropdown;
        state.dropdown = "";
        match key {
            "t" | "n" => state.numbers = key == "n",
            "d" => state.base = Base::Decimal,
            "h" => state.base = Base::Hex,
            "o" => state.base = Base::Octal,
            "b" => state.base = Base::Binary,
            "l" | "hex" if key != menu => {
                state.dropdown = key;
                state.choice = if key == "hex" { usize::from(state.upper) } else { state.leading as usize };
            }
            "a-f" | "A-F" => state.upper = key == "A-F",
            "None" => state.leading = Leading::None,
            "Zeros" => state.leading = Leading::Zeros,
            "Spaces" => state.leading = Leading::Spaces,
            _ => {}
        }
        if previous != state.base || matches!(key, "a-f" | "A-F") {
            for field in &self.fields[1..4] {
                let value = field.read(cx).value();
                if !value.is_empty()
                    && let Some(n) = previous.parse(&value)
                {
                    let rendered = state.base.render(u64::from(n), state.upper);
                    field.update(cx, |input, cx| input.set_value(rendered, w, cx));
                }
            }
        }
        let index = match key {
            "y" => 2,
            "r" => 3,
            _ => usize::from(state.numbers),
        };
        self.column_focus(index, w, cx);
        cx.notify()
    }

    pub fn column_key(&mut self, k: &Keystroke, w: &mut Window, cx: &mut Context<Self>) -> bool {
        let state = &mut self.workspace.column;
        let key = k.key.as_str();
        if !state.dropdown.is_empty() {
            let items = state.choices();
            match key {
                "down" => state.choice = (state.choice + 1) % items.len(),
                "up" => state.choice = (state.choice + items.len() - 1) % items.len(),
                "enter" => {
                    let item = items[state.choice];
                    self.column_option(item, w, cx);
                }
                "escape" => state.dropdown = "",
                _ => {}
            }
            cx.notify();
            return true;
        }
        if key == "escape" {
            self.cancel(w, cx);
        } else if state.pending {
            return true;
        } else if key == "enter" {
            self.apply_column(w, cx);
        } else if key == "tab" && state.numbers {
            let current = self.fields[1..4]
                .iter()
                .position(|field| field.read(cx).focus_handle(cx).is_focused(w))
                .unwrap_or(0);
            self.column_focus(1 + (current + if k.modifiers.shift { 2 } else { 1 }) % 3, w, cx);
        } else if k.modifiers.alt {
            let options = ["t", "n", "d", "h", "o", "b", "i", "y", "r", "l"];
            if let Some(option) = options.into_iter().find(|item| *item == key)
                && (state.numbers || matches!(option, "t" | "n"))
            {
                self.column_option(option, w, cx);
            }
        } else {
            return key == "tab";
        }
        true
    }

    pub fn apply_column(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        if self.workspace.column.pending || self.doc().locked() {
            return;
        }
        let fields = std::array::from_fn(|i| self.field(i, cx));
        let content = match self.workspace.column.content(&fields) {
            Ok(content) => content,
            Err(index) => {
                self.message = self
                    .settings
                    .tr(if index == 0 { "Enter text to insert." } else { "Invalid number for this format." })
                    .into();
                self.column_focus(index, w, cx);
                cx.notify();
                return;
            }
        };
        self.workspace.column.values = fields;
        self.workspace.column.pending = true;
        let generation = self.workspace.column.generation;
        let doc = self.doc();
        let id = doc.row_key(self.workspace.right_active);
        let revision = self.smart.revision;
        let input = doc.editor_in(self.workspace.right_active).read(cx);
        let cursor = input.cursor();
        let selection = input.selected_range();
        let ranges = self.selection().ranges.clone();
        let multiple =
            ranges.first() == Some(&selection) && (ranges.len() > 1 || self.selection().rectangle.is_some());
        let text = input.text().clone();
        let tabs = self.tab_width().max(1);
        self.work(
            w,
            cx,
            move || {
                let text = text.to_string();
                Ok(if multiple {
                    column::replace(&text, ranges, &content)
                } else {
                    Some(column::insert(&text, cursor, tabs, &content))
                })
            },
            move |pad, result, w, cx| {
                if pad.dialog != "column" || pad.workspace.column.generation != generation {
                    return;
                }
                pad.workspace.column.pending = false;
                if pad.docs.is_empty()
                    || pad.doc().row_key(pad.workspace.right_active) != id
                    || pad.doc().locked()
                    || pad.smart.revision != revision
                    || pad.input().read(cx).selected_range() != selection
                {
                    pad.cancel(w, cx);
                    return;
                }
                let Some(edit) = result else {
                    pad.cancel(w, cx);
                    return;
                };
                pad.dialog.clear();
                pad.message.clear();
                pad.selection_mut().clear();
                pad.replace(edit.range, edit.value, false, w, cx);
                if edit.selected.is_empty() {
                    pad.highlight(cursor..cursor, cx);
                } else {
                    pad.select_ranges(edit.selected, cx);
                }
                pad.focus(w, cx);
            },
        );
        cx.notify();
    }
}
