use super::*;
use crate::editor::column;

impl Pad {
    pub(crate) fn selection_transform(command: &str) -> bool {
        matches!(
            command,
            "UPPERCASE"
                | "LOWERCASE"
                | "PROPERCASE_FORCE"
                | "PROPERCASE_BLEND"
                | "SENTENCECASE_FORCE"
                | "SENTENCECASE_BLEND"
                | "INVERTCASE"
                | "RANDOMCASE"
                | "REDACT_SELECTION"
        )
    }

    pub(super) fn transform_selection(
        &mut self,
        command: &str,
        text: &str,
        primary: Range<usize>,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.doc().locked() {
            return;
        }
        let unicode = matches!(
            self.doc().format.encoding.as_str(),
            "AS_UTF_8" | "UTF_8" | "UTF_16LE" | "UTF_16BE" | "UTF_16LE_NOBOM"
        );
        let mask = match (unicode, w.modifiers().shift) {
            (true, false) => '█',
            (true, true) => '●',
            (false, false) => '#',
            (false, true) => '.',
        };
        let convert = |part: &str| {
            if command == "REDACT_SELECTION" {
                part.chars().map(|ch| if matches!(ch, '\n' | '\r') { ch } else { mask }).collect()
            } else {
                lines::case(command, part)
            }
        };
        let selection = self.selection();
        let input = self.input();
        let editor = input.read(cx);
        if selection.ranges.len() < 2
            || selection.ranges.first() != Some(&primary)
            || selection.snapshot.as_ref() != Some(editor.text())
        {
            if !primary.is_empty() {
                let value = convert(&text[primary.clone()]);
                if value != text[primary.clone()] {
                    self.replace(primary, value, true, w, cx);
                }
            }
            return;
        }
        if selection.ranges.iter().all(Range::is_empty) {
            return;
        }
        let Some(edit) = column::transform(text, selection.ranges.clone(), |_, part, out| {
            out.push_str(&convert(part));
        }) else {
            return;
        };
        if text[edit.range.clone()] == edit.value {
            return;
        }
        let map = self
            .doc()
            .mirror
            .as_ref()
            .map(|_| documents::EditMap::replacements(&selection.ranges, &edit.selected));
        let directions = selection.ranges.iter().enumerate().map(|(index, range)| {
            if index == 0 { editor.is_selection_reversed() } else { selection.is_reversed(range) }
        });
        let ranges = edit.selected.into_iter().zip(directions).collect();
        self.replace_mapped(edit.range, edit.value, false, map.as_ref(), w, cx);
        self.select_directed(ranges, cx);
        self.reveal_caret(cx);
    }
}
