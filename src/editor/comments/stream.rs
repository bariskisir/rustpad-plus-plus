use super::{Edit, Language, Range, lines};
use std::borrow::Cow;

pub(super) fn wrap(text: &str, mut selection: Range<usize>, lang: &Language) -> Edit {
    if selection.is_empty() {
        selection = lines::block(text, selection);
        selection.start = selection.end - text[selection.clone()].trim_start_matches([' ', '\t']).len();
    }
    let mut edit = Edit::new(selection.clone());
    let start = selection.start;
    let end = selection.end;
    edit.change(text, start..start, &format!("{} ", lang.comment_start), true);
    edit.change(text, end..end, &format!(" {}", lang.comment_end), false);
    edit
}

pub(super) fn unwrap(text: &str, selection: Range<usize>, lang: &Language) -> Option<Edit> {
    let open = lang.comment_start.to_ascii_lowercase();
    let close = lang.comment_end.to_ascii_lowercase();
    let search = if open.bytes().chain(close.bytes()).any(|b| b.is_ascii_alphabetic()) {
        Cow::Owned(text.to_ascii_lowercase())
    } else {
        Cow::Borrowed(text)
    };
    let mut openings = search.match_indices(&open).map(|(at, _)| at).peekable();
    let mut closings = search.match_indices(&close).map(|(at, _)| at).peekable();
    let mut stack = Vec::new();
    let mut removals = Vec::new();
    let mut consumed = 0;
    while let Some(&right) = closings.peek() {
        if let Some(&left) = openings.peek()
            && (left < right || left == right && stack.is_empty())
        {
            openings.next();
            if left >= consumed {
                if left >= selection.end && stack.is_empty() {
                    break;
                }
                stack.push(left);
                consumed = left + open.len();
            }
            continue;
        }
        closings.next();
        if right < consumed {
            continue;
        }
        consumed = right + close.len();
        let Some(left) = stack.pop() else { continue };
        let body = left + open.len()..right;
        let surrounds = |pos| body.start <= pos && pos <= body.end;
        if !surrounds(selection.start)
            && !surrounds(selection.end)
            && !(selection.start <= left && consumed <= selection.end)
        {
            continue;
        }
        let before = body.start + usize::from(text[body.clone()].starts_with(' '));
        let after = right - usize::from(before < right && text[body].ends_with(' '));
        removals.push(left..before);
        removals.push(after..consumed);
    }
    if removals.is_empty() {
        return None;
    }
    removals.sort_unstable_by_key(|r| r.start);
    let mut edit = Edit::new(selection);
    for range in removals {
        edit.change(text, range, "", false);
    }
    Some(edit)
}
