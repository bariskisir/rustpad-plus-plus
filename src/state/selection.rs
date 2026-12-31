use super::*;
use crate::editor::rectangle::Rectangle;
use gpui_kit::component::input::{Rope, RopeExt};
use std::{collections::HashSet, ops::Range};

#[derive(Clone, Default)]
pub struct SelectionSet {
    pub ranges: Vec<Range<usize>>,
    reversed: HashSet<Range<usize>>,
    pub summary: String,
    pub snapshot: Option<Rope>,
    pub rectangle: Option<Rectangle>,
    pub vertical: Option<editing::vertical::Goal>,
}

impl SelectionSet {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn replace_ranges(&mut self, ranges: Vec<Range<usize>>) {
        self.vertical = None;
        self.reversed.clear();
        self.ranges = ranges;
    }

    pub fn is_reversed(&self, range: &Range<usize>) -> bool {
        self.reversed.contains(range)
    }

    fn set_directed(&mut self, ranges: Vec<(Range<usize>, bool)>) -> bool {
        self.vertical = None;
        self.reversed.clear();
        self.ranges.clear();
        let mut primary = false;
        for (range, reversed) in ranges {
            if self.ranges.is_empty() {
                primary = reversed;
            } else if reversed && !range.is_empty() {
                self.reversed.insert(range.clone());
            }
            self.ranges.push(range);
        }
        primary
    }

    fn rotate(&mut self, reversed: bool) -> bool {
        let first = &self.ranges[0];
        if reversed && !first.is_empty() {
            self.reversed.insert(first.clone());
        } else {
            self.reversed.remove(first);
        }
        self.ranges.rotate_left(1);
        self.reversed.remove(&self.ranges[0])
    }

    pub fn refresh(&mut self, text: &Rope, extra: usize) {
        self.summary = editing::multiple::summary(text, &self.ranges, self.rectangle.is_some(), extra);
        self.snapshot = Some(text.clone());
    }

    pub fn restore(&self, editor: &mut EditorState, cx: &mut Context<EditorState>) {
        for range in self.ranges.iter().skip(1) {
            editor.add_selection(range.clone(), cx);
        }
    }

    pub fn shift(
        &mut self,
        editor: &mut EditorState,
        shift: impl Fn(usize) -> usize,
        extra: usize,
        cx: &mut Context<EditorState>,
    ) {
        if self.ranges.is_empty() {
            return;
        }
        self.vertical = None;
        self.reversed =
            self.reversed.drain().map(|r| shift(r.start)..shift(r.end)).filter(|r| !r.is_empty()).collect();
        let mut unique = HashSet::new();
        self.ranges.retain_mut(|range| {
            *range = shift(range.start)..shift(range.end);
            unique.insert(range.clone())
        });
        if self.ranges.first() != Some(&editor.selected_range()) {
            self.clear();
            return;
        }
        if let Some(rect) = &mut self.rectangle
            && let (Some(first), Some(last)) = (self.ranges.first(), self.ranges.last())
        {
            let text = editor.text();
            rect.relocate(text.offset_to_point(first.start).row, text.offset_to_point(last.start).row);
        }
        self.refresh(editor.text(), extra);
        self.restore(editor, cx);
    }
}

impl Document {
    pub fn selection_in(&self, right: bool) -> &SelectionSet {
        match &self.mirror {
            Some(mirror) if right != self.right => &mirror.selection,
            _ => &self.selection,
        }
    }

    pub fn selection_in_mut(&mut self, right: bool) -> &mut SelectionSet {
        match &mut self.mirror {
            Some(mirror) if right != self.right => &mut mirror.selection,
            _ => &mut self.selection,
        }
    }

    pub fn selection_for_mut(&mut self, editor: &Entity<EditorState>) -> Option<&mut SelectionSet> {
        if self.input == *editor {
            return Some(&mut self.selection);
        }
        self.mirror.as_mut().filter(|m| m.input == *editor).map(|m| &mut m.selection)
    }
}

impl Pad {
    pub fn select_directed(&mut self, ranges: Vec<(Range<usize>, bool)>, cx: &mut Context<Self>) {
        if ranges.is_empty() {
            return;
        }
        let input = self.input();
        let extra = self.doc().format.eol.len().saturating_sub(1);
        let selection = self.selection_mut();
        let reversed = selection.set_directed(ranges);
        selection.refresh(input.read(cx).text(), extra);
        input.update(cx, |editor, cx| {
            editor.set_selected_range_with_direction(selection.ranges[0].clone(), reversed, cx);
            selection.restore(editor, cx);
        });
    }

    pub fn change_main_selection(&mut self, rotate: bool, cx: &mut Context<Self>) {
        let input = self.input();
        let editor = input.read(cx);
        let mut range = editor.selected_range();
        let mut reversed = editor.is_selection_reversed();
        let selection = self.selection_mut();
        let multiple = selection.ranges.len() > 1
            && selection.ranges.first() == Some(&range)
            && selection.snapshot.as_ref() == Some(editor.text());
        if rotate {
            if !multiple {
                return;
            }
            reversed = selection.rotate(reversed);
            range = selection.ranges[0].clone();
        } else if range.is_empty() {
            return;
        } else {
            reversed = !reversed;
        }
        selection.vertical = None;
        input.update(cx, |editor, cx| {
            let offset = editor.scroll_offset();
            let y = editor.scroll_y_f64();
            editor.set_selected_range_with_direction(range, reversed, cx);
            if multiple {
                selection.restore(editor, cx);
            }
            editor.set_scroll_offset(offset, cx);
            editor.set_scroll_y_f64(y, cx);
        });
    }

    pub fn selection(&self) -> &SelectionSet {
        self.doc().selection_in(self.workspace.right_active)
    }

    pub fn selection_mut(&mut self) -> &mut SelectionSet {
        let right = self.workspace.right_active;
        self.current().selection_in_mut(right)
    }
}
