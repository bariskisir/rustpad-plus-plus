use super::*;
use gpui_kit::component::input::Rope;

fn deletion_ranges(text: &Rope, ranges: &mut [Range<usize>], backwards: bool, rectangle: bool) {
    let selected = ranges.iter().any(|r| !r.is_empty());
    for range in ranges.iter_mut().filter(|r| r.start == r.end) {
        let mut chars = text.chars_at(range.start);
        if backwards {
            if !selected
                && let Some(ch) = chars.reversed().next()
                && !(rectangle && ch == '\n')
            {
                range.start -= ch.len_utf8();
            }
        } else if let Some(ch) = chars.next()
            && ((ch == '\n' && !rectangle) || (ch != '\n' && !selected))
        {
            range.end += ch.len_utf8();
        }
    }
}

fn remaining_carets(ranges: &[Range<usize>]) -> Vec<Range<usize>> {
    let mut order: Vec<_> = (0..ranges.len()).collect();
    order.sort_unstable_by_key(|&i| ranges[i].start);
    let mut removed = 0;
    let mut covered = 0;
    let mut result = vec![0..0; ranges.len()];
    for i in order {
        let start = ranges[i].start.max(covered);
        let at = start - removed;
        result[i] = at..at;
        removed += ranges[i].end.saturating_sub(start);
        covered = covered.max(ranges[i].end);
    }
    let mut seen = std::collections::HashSet::new();
    result.retain(|r| seen.insert(r.start));
    result
}

impl Pad {
    pub(crate) fn delete_multiple(&mut self, backwards: bool, w: &mut Window, cx: &mut Context<Self>) -> bool {
        let doc = self.doc();
        if self.selection().ranges.len() < 2 {
            return false;
        }
        let input = self.input();
        let editor = input.read(cx);
        let text = editor.text();
        if self.selection().ranges.first() != Some(&editor.selected_range())
            || self.selection().snapshot.as_ref() != Some(text)
        {
            return false;
        }
        if doc.locked() {
            return true;
        }
        let rectangular = self.selection().rectangle.as_ref().is_some_and(|r| r.document == doc.id);
        let mut ranges = self.selection().ranges.clone();
        deletion_ranges(text, &mut ranges, backwards, rectangular);
        if ranges.iter().all(Range::is_empty) {
            return true;
        }
        let carets = remaining_carets(&ranges);
        input.update(cx, |editor, cx| {
            editor.set_selected_range(ranges[0].clone(), cx);
            for r in ranges.into_iter().skip(1) {
                editor.add_selection(r, cx);
            }
            editor.replace("", w, cx);
        });
        if let Some(rect) = self.selection_mut().rectangle.as_mut() {
            rect.collapse(backwards);
        }
        self.select_ranges(carets, cx);
        cx.notify();
        true
    }
}
