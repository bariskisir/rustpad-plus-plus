use super::*;
use gpui_kit::component::input::InputEditsEvent;
use std::ops::Range;

pub(in crate::state) struct EditMap(Vec<(Range<usize>, Range<usize>)>);

impl EditMap {
    pub(in crate::state) fn within(offset: usize, mut changes: Vec<(Range<usize>, Range<usize>)>) -> Self {
        if offset != 0 {
            for (before, after) in &mut changes {
                for range in [before, after] {
                    range.start += offset;
                    range.end += offset;
                }
            }
        }
        Self(changes)
    }

    pub(in crate::state) fn replacements(before: &[Range<usize>], after: &[Range<usize>]) -> Self {
        let mut changes: Vec<_> = before.iter().cloned().zip(after.iter().cloned()).collect();
        changes.sort_unstable_by_key(|(range, _)| range.start);
        Self(changes)
    }

    fn from_event(event: &InputEditsEvent, editor: &EditorState) -> Option<Self> {
        let edits = event.edits();
        if edits.len() < 2 || &edits.last()?.1 != editor.text() {
            return None;
        }
        let mut changes = Vec::with_capacity(edits.len());
        let mut before = 0;
        let mut after = 0;
        for (edit, _) in edits.iter().rev() {
            let start = after + edit.start_byte.checked_sub(before)?;
            after = start + edit.new_end_byte.checked_sub(edit.start_byte)?;
            before = edit.old_end_byte;
            changes.push((edit.start_byte..before, start..after));
        }
        Some(Self(changes))
    }

    pub(super) fn matches(&self, old: &str, new: &str) -> bool {
        let mut before = 0;
        let mut after = 0;
        for (from, to) in &self.0 {
            if old.get(before..from.start).is_none_or(|gap| Some(gap) != new.get(after..to.start)) {
                return false;
            }
            before = from.end;
            after = to.end;
        }
        old.get(before..).is_some_and(|tail| Some(tail) == new.get(after..))
    }

    pub(in crate::state) fn shift(&self, pos: usize) -> usize {
        let count = self.0.partition_point(|(r, _)| r.start < pos);
        if count == 0 {
            return pos;
        }
        let (from, to) = &self.0[count - 1];
        to.end + pos.saturating_sub(from.end)
    }

    fn carets(&self, ranges: &[Range<usize>]) -> Option<Vec<Range<usize>>> {
        if ranges.len() != self.0.len() {
            return None;
        }
        ranges
            .iter()
            .map(|range| {
                let index = self.0.binary_search_by_key(&range.start, |(old, _)| old.start).ok()?;
                let (old, new) = &self.0[index];
                (range == old).then_some(new.end..new.end)
            })
            .collect()
    }
}

impl Pad {
    pub(super) fn track_edits(
        &mut self,
        id: usize,
        source: &Entity<EditorState>,
        event: &InputEditsEvent,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(doc) = self.docs.iter_mut().find(|doc| doc.id == id) else { return };
        let cloned = doc.mirror.is_some();
        let extra = doc.format.eol.len().saturating_sub(1);
        let Some(selection) = doc.selection_for_mut(source) else { return };
        if !cloned && selection.ranges.len() < 2 {
            return;
        }
        let editor = source.read(cx);
        let Some(map) = EditMap::from_event(event, editor) else { return };
        if selection.snapshot.as_ref().is_some_and(|old| old != editor.text())
            && let Some(carets) = map.carets(&selection.ranges)
            && carets.first() == Some(&editor.selected_range())
        {
            selection.replace_ranges(carets);
            selection.rectangle = None;
            selection.refresh(editor.text(), extra);
        }
        if cloned {
            self.mirror_change(id, source, Some(&map), w, cx);
        }
    }
}
