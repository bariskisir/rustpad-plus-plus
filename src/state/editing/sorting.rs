use super::*;
use crate::editor::{rectangle::Rectangle, sorting};
use gpui_kit::component::input::{Rope, RopeExt};

struct Sort {
    id: String,
    range: Range<usize>,
    first: usize,
    selected: bool,
    reversed: bool,
    caret: Option<usize>,
    include_eol: bool,
    rectangle: Option<Rectangle>,
    tabs: usize,
}

impl Sort {
    fn run(&mut self, text: &Rope) -> Result<Option<String>, usize> {
        let original = text.slice(self.range.clone()).to_string();
        let mut lines: Vec<_> = original.split('\n').collect();
        let original_caret = self.caret.and_then(|at| {
            let row = text.offset_to_point(at).row;
            Some((*lines.get(row)?, at - text.line_start_offset(row)))
        });
        let columns = self.rectangle.as_ref().map_or(0..0, Rectangle::columns);
        sorting::sort(&self.id, &mut lines, columns, self.tabs).map_err(|index| self.first + index + 1)?;
        if let Some((original_line, column)) = original_caret {
            let mut at = 0;
            for line in &lines {
                if std::ptr::eq(*line, original_line) {
                    self.caret = Some(at + column);
                    break;
                }
                at += line.len() + 1;
            }
        }
        if lines.iter().copied().eq(original.split('\n')) {
            return Ok(None);
        }
        Ok(Some(lines.join("\n")))
    }

    fn apply(self, pad: &mut Pad, result: Result<Option<String>, usize>, w: &mut Window, cx: &mut Context<Pad>) {
        let replacement = match result {
            Err(line) => {
                let message = pad.settings.tr("Unable to perform numeric sorting due to line {line}.");
                pad.alert(message.replace("{line}", &line.to_string()), cx);
                return;
            }
            Ok(value) => value,
        };
        if let Some(value) = replacement {
            pad.replace(self.range.clone(), value, false, w, cx);
        }
        if let Some(mut rectangle) = self.rectangle {
            let value = pad.input().read(cx).value();
            let ranges = rectangle.extend(&value, "", 0, self.tabs);
            pad.selection_mut().rectangle = Some(rectangle);
            pad.select_ranges(ranges, cx);
        } else if self.selected {
            let end = self.range.end + usize::from(self.include_eol);
            pad.input().update(cx, |editor, cx| {
                editor.set_selected_range_with_direction(self.range.start..end, self.reversed, cx);
            });
        } else if let Some(caret) = self.caret {
            pad.highlight(caret..caret, cx);
        }
    }
}

impl Pad {
    pub(super) fn sort_lines(&mut self, id: &str, w: &mut Window, cx: &mut Context<Self>) {
        if self.doc().locked() {
            return;
        }
        self.workspace.line_request = self.workspace.line_request.wrapping_add(1);
        let request = self.workspace.line_request;
        let input = self.input();
        let editor = input.read(cx);
        let text = editor.text();
        let primary = editor.selected_range();
        let selection = self.selection();
        let locale = id.contains("LOCALE");
        let mut rectangle = None;
        let (first, last) = if selection.ranges.len() > 1
            && selection.ranges.first() == Some(&primary)
            && selection.snapshot.as_ref() == Some(text)
        {
            let Some(rect) = &selection.rectangle else {
                if locale {
                    self.alert(self.settings.tr("Sorting multiple selections is not supported."), cx);
                }
                return;
            };
            rectangle = Some(rect.clone());
            let mut rows = selection.ranges.iter().map(|range| text.offset_to_point(range.start).row);
            let a = rows.next().unwrap_or_default();
            let b = rows.next_back().unwrap_or(a);
            (a.min(b), a.max(b))
        } else if primary.is_empty() {
            let last = text.lines_len().saturating_sub(1);
            (0, last.saturating_sub(usize::from(locale && text.line_start_offset(last) == text.len())))
        } else {
            let first = text.offset_to_point(primary.start).row;
            let last = text.offset_to_point(primary.end).row;
            (first, last.saturating_sub(usize::from(primary.end == text.line_start_offset(last))))
        };
        if first >= last {
            return;
        }
        let mut sort = Sort {
            id: id.to_owned(),
            range: text.line_start_offset(first)..text.line_end_offset(last),
            first,
            selected: !primary.is_empty(),
            reversed: locale && editor.is_selection_reversed(),
            caret: (locale && primary.is_empty() && rectangle.is_none()).then_some(primary.start),
            include_eol: locale && last + 1 < text.lines_len(),
            rectangle,
            tabs: self.tab_width().max(1),
        };
        if sort.range.len() < 65536 && last - first < 2048 {
            let result = sort.run(text);
            sort.apply(self, result, w, cx);
            return;
        }
        let snapshot = text.clone();
        let revision = self.smart.revision;
        let ranges = selection.ranges.clone();
        self.work(
            w,
            cx,
            move || {
                let result = sort.run(&snapshot);
                Ok((sort, result, snapshot))
            },
            move |pad, (sort, result, snapshot), w, cx| {
                if pad.workspace.line_request != request
                    || pad.docs.is_empty()
                    || pad.input() != input
                    || pad.doc().locked()
                    || pad.smart.revision != revision
                    || !pad.dialog.is_empty()
                    || input.read(cx).text() != &snapshot
                    || input.read(cx).selected_range() != primary
                    || pad.selection().ranges != ranges
                    || pad.tab_width().max(1) != sort.tabs
                {
                    return;
                }
                sort.apply(pad, result, w, cx);
            },
        );
    }
}
