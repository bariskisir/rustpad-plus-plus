use super::*;
use crate::editor::lines::grouped;
use gpui_kit::component::input::{Rope, RopeExt};

#[derive(Default)]
pub struct MatchOptions {
    pub case: bool,
    pub word: bool,
}

pub struct AdditionalSelection {
    editor: EntityId,
    revision: u64,
    ranges: Vec<Range<usize>>,
}

impl Pad {
    pub(crate) fn begin_additional_selection(&mut self, right: bool, cx: &App) {
        let Some(doc) = self.visible_doc(right) else { return };
        let editor = doc.editor_in(right);
        let state = editor.read(cx);
        let active = state.selected_range();
        let previous = &doc.selection_in(right).ranges;
        let ranges = if previous.first() == Some(&active) { previous.clone() } else { vec![active] };
        self.workspace.additional_selection =
            Some(AdditionalSelection { editor: editor.entity_id(), revision: self.smart.revision, ranges });
    }

    pub(crate) fn finish_additional_selection(&mut self, cx: &mut Context<Self>) {
        let Some(mut previous) = self.workspace.additional_selection.take() else { return };
        if self.input().entity_id() != previous.editor
            || self.smart.revision != previous.revision
            || self.waiting
            || !self.dialog.is_empty()
            || !self.menu.levels.is_empty()
        {
            return;
        }
        let mut current = self.input().read(cx).selected_range();
        if current.is_empty() && previous.ranges.len() > 1 && previous.ranges.contains(&current) {
            previous.ranges.retain(|r| *r != current);
        } else {
            previous.ranges.retain(|r| {
                if r.end < current.start || r.start > current.end {
                    return true;
                }
                current.start = current.start.min(r.start);
                current.end = current.end.max(r.end);
                false
            });
            previous.ranges.insert(0, current);
        }
        self.select_ranges(previous.ranges, cx);
    }

    pub(crate) fn leave_rectangle(&mut self, key: &str, cx: &mut Context<Self>) {
        let Some(rectangle) = self.selection_mut().rectangle.take() else { return };
        if rectangle.document != self.doc().id || self.selection().ranges.len() < 2 {
            return;
        }
        if key == "escape" {
            let cursor = self.input().read(cx).cursor();
            self.selection_mut().clear();
            self.highlight(cursor..cursor, cx);
        } else if matches!(key, "left" | "right" | "up" | "down" | "home" | "end" | "enter" | "backspace")
            && !self.option_checked("CHECK_COLUMN2MULTIEDITING")
        {
            self.collapse_selections(cx);
        }
    }

    pub(super) fn multiple(&mut self, id: &str, text: &str, sel: Range<usize>, cx: &mut Context<Self>) {
        let all = id.starts_with("MULTISELECTALL");
        let skip = id == "MULTISELECTSSKIP";
        let mut ranges = self.selection().ranges.clone();
        if ranges.first() != Some(&sel) {
            ranges.clear();
        }
        if id == "MULTISELECTUNDO" {
            if ranges.len() > 1 {
                ranges.remove(0);
                self.select_ranges(ranges, cx);
            }
            return;
        }
        if !skip {
            self.workspace.multi_match =
                MatchOptions { case: id.contains("MATCHCASE"), word: id.ends_with("WHOLEWORD") };
        }
        let selected = self.token(text, sel.clone());
        if selected.is_empty() {
            return;
        }
        if sel.is_empty() && !all {
            self.select_ranges(vec![selected], cx);
            return;
        }
        let options = &self.workspace.multi_match;
        let query = Query {
            find: text[selected.clone()].into(),
            case: options.case,
            word: options.word,
            ..Default::default()
        };
        let Ok(pattern) = query.literal() else {
            return;
        };
        if ranges.is_empty() || all {
            ranges = vec![selected.clone()];
        }
        let after = pattern.find_iter(text).filter(|m| m.start() >= selected.end);
        let before = pattern.find_iter(text).take_while(|m| m.end() <= selected.start);
        let mut matches = after.chain(before).map(|m| m.range());
        if all {
            ranges.extend(matches);
            ranges.reverse();
        } else if let Some(next) = matches.find(|r| !ranges.iter().any(|s| s.start < r.end && r.start < s.end)) {
            if skip {
                ranges.remove(0);
            }
            ranges.insert(0, next);
        } else if skip && ranges.len() > 1 {
            ranges.remove(1);
        }
        self.selection_mut().rectangle = None;
        self.select_ranges(ranges, cx);
    }
}

pub fn summary(text: &Rope, ranges: &[Range<usize>], rectangle: bool, extra: usize) -> String {
    if ranges.len() < 2 {
        return String::new();
    }
    let mut lines = Vec::new();
    let mut total = 0;
    let mut max = 0;
    let mut min = usize::MAX;
    for range in ranges {
        let first = text.offset_to_point(range.start).row;
        let last = text.offset_to_point(range.end).row;
        let chars = text.slice(range.clone()).chars().count() + (last - first) * extra;
        total += chars;
        max = max.max(chars);
        min = min.min(chars);
        if !rectangle && ranges.len() <= 99 {
            let end = last + usize::from(first == last || text.line_start_offset(last) != range.end);
            lines.push(first..end);
        }
    }
    if rectangle {
        let op = if max == min { "=" } else { "->" };
        return format!("Sel: {}x{} {op} {}", grouped(ranges.len()), grouped(max), grouped(total));
    }
    let touched = if ranges.len() > 99 {
        "...".into()
    } else {
        lines.sort_unstable_by_key(|r| r.start);
        let mut end = 0;
        let mut touched = 0;
        for line in lines {
            touched += line.end.saturating_sub(end.max(line.start));
            end = end.max(line.end);
        }
        grouped(touched)
    };
    format!("Sel {} : {} | {touched}", grouped(ranges.len()), grouped(total))
}
