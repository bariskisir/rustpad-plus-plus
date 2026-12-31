use super::*;
use crate::editor::cleanup::{Action, Edit};
use gpui_kit::component::input::RopeExt;

impl Pad {
    pub(crate) fn cleanup_command(id: &str) -> bool {
        id.strip_prefix("EDIT_").and_then(Action::parse).is_some()
    }

    pub(super) fn cleanup_lines(&mut self, action: Action, w: &mut Window, cx: &mut Context<Self>) {
        if self.doc().locked() || self.selection().rectangle.is_some() {
            return;
        }
        let input = self.input();
        let editor = input.read(cx);
        let primary = editor.selected_range();
        let text = editor.text();
        let range = if primary.is_empty() {
            if action == Action::Join {
                return;
            }
            0..text.len()
        } else if action.whitespace() {
            let start = text.line_start_offset(text.offset_to_point(primary.start).row);
            let last = text.offset_to_point(primary.end).row;
            let end =
                if primary.end == text.line_start_offset(last) { primary.end } else { text.line_end_offset(last) };
            start..end
        } else if action.whole_lines() {
            let first = text.offset_to_point(primary.start).row;
            let last = text.offset_to_point(primary.end).row;
            let last = last.saturating_sub(usize::from(text.line_start_offset(last) == primary.end));
            if first >= last {
                return;
            }
            text.line_start_offset(first)..text.line_end_offset(last)
        } else if action == Action::Eol
            && primary.start > 0
            && text.char_at(primary.start) == Some('\n')
            && text.chars_at(primary.start).reversed().next() == Some(' ')
        {
            primary.start - 1..primary.end
        } else {
            primary.clone()
        };
        self.workspace.line_request = self.workspace.line_request.wrapping_add(1);
        let request = self.workspace.line_request;
        let starts = text.line_start_offset(text.offset_to_point(range.start).row) == range.start;
        let reaches_end = range.end == text.len();
        let snapshot = text.clone();
        let scope = range.clone();
        let tabs = self.tab_width();
        let run = move || action.apply(&snapshot.slice(scope).to_string(), starts, reaches_end, tabs);
        if range.len() < 65536 {
            if let Some(edit) = run() {
                self.apply_cleanup(action, range, edit, w, cx);
            }
            return;
        }
        let original = text.clone();
        let revision = self.smart.revision;
        let ranges = self.selection().ranges.clone();
        self.work(
            w,
            cx,
            move || Ok(run()),
            move |pad, result, w, cx| {
                if let Some(edit) = result
                    && pad.workspace.line_request == request
                    && !pad.docs.is_empty()
                    && pad.input() == input
                    && !pad.doc().locked()
                    && revision == pad.smart.revision
                    && pad.dialog.is_empty()
                    && input.read(cx).text() == &original
                    && input.read(cx).selected_range() == primary
                    && pad.selection().ranges == ranges
                    && pad.selection().rectangle.is_none()
                    && pad.tab_width() == tabs
                {
                    pad.apply_cleanup(action, range, edit, w, cx);
                }
            },
        );
    }

    fn apply_cleanup(
        &mut self,
        action: Action,
        range: Range<usize>,
        edit: Edit,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let input = self.input();
        let editor = input.read(cx);
        let selection = self.selection();
        let primary = editor.selected_range();
        let reversed = editor.is_selection_reversed();
        let map = documents::EditMap::within(range.start, edit.changes);
        let shift = |r: &Range<usize>| map.shift(r.start)..map.shift(r.end);
        let multiple = selection.ranges.len() > 1
            && selection.ranges.first() == Some(&primary)
            && selection.snapshot.as_ref() == Some(editor.text());
        let mut directed = Vec::new();
        if multiple {
            let mut seen = std::collections::HashSet::new();
            for (i, r) in selection.ranges.iter().enumerate() {
                let next = shift(r);
                if seen.insert(next.clone()) {
                    directed.push((next, if i == 0 { reversed } else { selection.is_reversed(r) }));
                }
            }
        }
        let expand = action == Action::Join || (action.preserves_rows() || edit.trimmed) && !primary.is_empty();
        let selected = if expand { range.start..range.start + edit.value.len() } else { shift(&primary) };
        let offset = editor.scroll_offset();
        let y = editor.scroll_y_f64();
        let folds: Vec<_> = self
            .doc()
            .editors()
            .filter_map(|view| {
                let state = view.read(cx);
                let folded = state.display_map().folded_ranges();
                (action.preserves_rows() && !folded.is_empty())
                    .then(|| (view.clone(), state.fold_candidates().to_vec(), folded.to_vec()))
            })
            .collect();
        self.replace_mapped(range, edit.value, false, Some(&map), w, cx);
        for (view, candidates, folded) in folds {
            view.update(cx, |state, cx| {
                state.apply_highlighter_fold_candidates(candidates, cx);
                for fold in folded {
                    state.set_folded(fold.start_line, true, cx);
                }
            });
        }
        if directed.len() > 1 {
            self.select_directed(directed, cx);
        } else {
            self.selection_mut().clear();
            input.update(cx, |editor, cx| {
                editor.set_selected_range_with_direction(selected, reversed && !expand, cx)
            });
        }
        if action.preserves_rows() {
            input.update(cx, |state, cx| {
                state.set_scroll_offset(offset, cx);
                state.set_scroll_y_f64(y, cx);
            });
        }
    }
}
