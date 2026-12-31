use super::*;
use crate::editor::column;
use std::collections::HashSet;

type Directed = (Range<usize>, bool);

fn caret((range, reversed): &Directed) -> usize {
    if *reversed { range.start } else { range.end }
}

fn deletion(text: &str, selections: &[Directed], left: bool) -> Vec<Range<usize>> {
    let mut ranges = Vec::<Range<usize>>::new();
    let mut positions: Vec<_> = selections.iter().map(caret).collect();
    positions.sort_unstable();
    for at in positions {
        let line = lines::block(text, at..at);
        let range = if left { line.start..at } else { at..line.end };
        if range.is_empty() {
            continue;
        }
        if let Some(previous) = ranges.last_mut()
            && previous.end >= range.start
        {
            previous.end = previous.end.max(range.end);
        } else {
            ranges.push(range);
        }
    }
    ranges
}

impl Pad {
    fn line_selections(&self, cx: &Context<Self>) -> Vec<Directed> {
        let input = self.input();
        let editor = input.read(cx);
        let primary = editor.selected_range();
        let selection = self.selection();
        let mut selections = vec![(primary.clone(), editor.is_selection_reversed())];
        if selection.ranges.first() == Some(&primary) && selection.snapshot.as_ref() == Some(editor.text()) {
            selections.extend(selection.ranges.iter().skip(1).map(|r| (r.clone(), selection.is_reversed(r))));
        }
        selections
    }

    pub(super) fn arrange_lines(
        &mut self,
        id: &str,
        text: &str,
        cursor: usize,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.doc().locked() {
            return;
        }
        if id.starts_with("BLANKLINE") {
            let line = lines::block(text, cursor..cursor);
            let (insert, caret) = if id == "BLANKLINEABOVECURRENT" {
                (line.start.saturating_sub(1), line.start)
            } else {
                ((line.end + 1).min(text.len()), line.end + 1)
            };
            self.selection_mut().clear();
            self.replace(insert..insert, "\n".into(), false, w, cx);
            self.highlight(caret..caret, cx);
        } else {
            let primary = self.input().read(cx).selected_range();
            let selection = self.selection();
            let range = selection
                .rectangle
                .as_ref()
                .filter(|_| selection.ranges.first() == Some(&primary))
                .and_then(|rect| rect.stream(&selection.ranges))
                .unwrap_or(primary);
            let block = lines::block(text, range);
            let Some((range, value, mut moved)) = lines::move_block(text, block, id == "LINE_DOWN") else {
                return;
            };
            moved.end = (moved.end + 1).min(text.len());
            self.selection_mut().clear();
            self.replace(range, value, false, w, cx);
            self.input().update(cx, |i, cx| i.set_selected_range_with_direction(moved, true, cx));
        }
        self.reveal_caret(cx);
    }

    pub(super) fn line_action(
        &mut self,
        id: &str,
        text: &str,
        cursor: usize,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if id != "LINE_COPY" && self.doc().locked() {
            return;
        }
        let selections = self.line_selections(cx);
        let line = lines::block(text, cursor..cursor);
        let ranges = match id {
            "DUP_LINE" | "DUP_SELECTION" => return self.duplicate(text, selections, id == "DUP_LINE", w, cx),
            "LINE_TRANSPOSE" => {
                if let Some((range, replacement, _)) = lines::move_block(text, line, false) {
                    let at = range.start + replacement.find('\n').unwrap_or_default() + 1;
                    self.selection_mut().clear();
                    self.replace(range, replacement, false, w, cx);
                    self.highlight(at..at, cx)
                }
                return;
            }
            "LINE_COPY" | "LINE_CUT" => {
                let primary = &selections[0].0;
                let start = lines::block(text, primary.start..primary.start).start;
                let end = lines::block(text, primary.end..primary.end).end;
                let range = start..(end + 1).min(text.len());
                if !range.is_empty() {
                    self.copy(text[range.clone()].to_owned(), cx);
                    if id == "LINE_CUT" {
                        self.selection_mut().clear();
                        self.replace(range, String::new(), false, w, cx);
                    }
                }
                return;
            }
            "DELETE_LEFT" | "DELETE_RIGHT" => deletion(text, &selections, id == "DELETE_LEFT"),
            _ => std::iter::once(line.start..(line.end + 1).min(text.len())).collect(),
        };
        let Some(edit) = column::transform(text, ranges.clone(), |_, _, _| {}) else { return };
        let map = documents::EditMap::replacements(&ranges, &edit.selected);
        let mut seen = HashSet::new();
        let next = selections
            .into_iter()
            .filter_map(|(range, reversed)| {
                let end = map.shift(if id == "DELETE_RIGHT" && reversed { range.start } else { range.end });
                let start = if id == "DELETE_RIGHT" { end } else { map.shift(range.start) };
                let shifted = start..end;
                seen.insert(shifted.clone()).then_some((shifted, reversed))
            })
            .collect();
        if !edit.range.is_empty() {
            self.replace_mapped(edit.range, edit.value, false, Some(&map), w, cx);
        }
        self.selection_mut().clear();
        self.select_directed(next, cx);
    }

    fn duplicate(
        &mut self,
        text: &str,
        selections: Vec<Directed>,
        force_line: bool,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let thin = selections.iter().all(|(range, _)| range.is_empty());
        let whole = force_line || thin;
        let mut sources: Vec<_> = selections
            .iter()
            .map(|selection| {
                let at = caret(selection);
                if whole { lines::block(text, at..at) } else { selection.0.clone() }
            })
            .collect();
        sources.sort_unstable_by_key(|r| r.end);
        let insertions: Vec<_> = sources.iter().map(|r| r.end..r.end).collect();
        let Some(edit) = column::transform(text, insertions.clone(), |i, _, out| {
            if whole {
                out.push('\n');
            }
            out.push_str(&text[sources[i].clone()]);
        }) else {
            return;
        };
        let map = documents::EditMap::replacements(&insertions, &edit.selected);
        let mut next: Vec<_> = selections
            .into_iter()
            .map(|(range, reversed)| {
                let end = map.shift(range.end);
                let start = if whole { map.shift(range.start) } else { end - range.len() };
                (start..end, reversed)
            })
            .collect();
        self.replace_mapped(edit.range, edit.value, false, Some(&map), w, cx);
        if thin && let Some(rect) = self.selection_mut().rectangle.as_mut() {
            let descending = next.first().map(caret) > next.last().map(caret);
            next.sort_unstable_by_key(caret);
            let mut expanded = Vec::with_capacity(next.len() * 2);
            for (selection, source) in next.into_iter().zip(sources) {
                let duplicate = caret(&selection) + source.len() + 1;
                expanded.push(selection);
                expanded.push((duplicate..duplicate, false));
            }
            if descending {
                expanded.reverse();
            }
            let top = lines::number(text, caret(&expanded[if descending { expanded.len() - 1 } else { 0 }]));
            let bottom = top + expanded.len() - 1;
            if descending {
                rect.relocate(bottom, top);
            } else {
                rect.relocate(top, bottom);
            }
            next = expanded;
        }
        self.select_directed(next, cx);
    }
}
