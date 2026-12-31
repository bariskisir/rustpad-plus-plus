use super::{Action, Edit};
use crate::editor::rectangle;

pub(super) fn trim(text: &str, action: Action) -> Option<Edit> {
    let mut edit = Edit::default();
    let mut start = 0;
    for line in text.split('\n') {
        let end = start + line.len();
        let body = if action == Action::TrimEnd { line } else { line.trim_start_matches([' ', '\t']) };
        let left = end - body.len();
        if start < left {
            edit.replace(text, start..left, "");
        }
        let body = if action == Action::TrimStart { body } else { body.trim_end_matches([' ', '\t']) };
        let right = left + body.len();
        edit.trimmed |= start < left || right < end;
        if right < end {
            edit.replace(text, right..end, "");
        }
        if action == Action::TrimJoin && end < text.len() {
            let space = if start == 0 || !body.is_empty() { " " } else { "" };
            edit.replace(text, end..end + 1, space);
        }
        start = end + 1;
    }
    edit.finish(text)
}

pub(super) fn tabs(text: &str, action: Action, width: usize) -> Option<Edit> {
    let mut edit = Edit::default();
    let mut column = 0;
    let mut leading = true;
    let mut chars = text.char_indices().peekable();
    let spaces = " ".repeat(width);
    while let Some((at, ch)) = chars.next() {
        if ch == '\n' {
            column = 0;
            leading = true;
            continue;
        }
        let next = rectangle::next(column, ch, width);
        if action == Action::Expand && ch == '\t' {
            edit.replace(text, at..at + 1, &spaces[..next - column]);
        } else if ch == ' ' && (action == Action::Compress || action == Action::Indent && leading) {
            let stop = width - column % width;
            let mut count = 1;
            while count < stop && chars.next_if(|(_, c)| *c == ' ').is_some() {
                count += 1;
            }
            if count == stop {
                if count > 1 || chars.peek().is_some_and(|(_, c)| matches!(c, ' ' | '\t')) {
                    edit.replace(text, at..at + count, "\t");
                }
            } else if chars.next_if(|(_, c)| *c == '\t').is_some() {
                edit.replace(text, at..at + count + 1, "\t");
                count = stop;
            }
            column += count;
            continue;
        }
        if ch != ' ' && ch != '\t' {
            leading = false;
        }
        column = next;
    }
    edit.finish(text)
}
