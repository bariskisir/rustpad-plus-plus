mod stream;
use super::lines;
use crate::foundation::catalog::Language;
use std::ops::Range;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Toggle,
    Add,
    Remove,
    Wrap,
    Unwrap,
}

impl Action {
    pub fn parse(id: &str) -> Option<Self> {
        Some(match id {
            "BLOCK_COMMENT" => Self::Toggle,
            "BLOCK_COMMENT_SET" => Self::Add,
            "BLOCK_UNCOMMENT" => Self::Remove,
            "STREAM_COMMENT" => Self::Wrap,
            "STREAM_UNCOMMENT" => Self::Unwrap,
            _ => return None,
        })
    }

    pub fn searches_document(self, lang: &Language) -> bool {
        matches!(self, Self::Remove | Self::Unwrap) && paired(lang)
    }

    pub fn apply(self, text: &str, selection: Range<usize>, lang: &Language) -> Option<Edit> {
        let paired = paired(lang);
        let single = !lang.comment_line.is_empty();
        match self {
            Self::Wrap if paired => Some(stream::wrap(text, selection, lang)),
            Self::Unwrap if paired => stream::unwrap(text, selection, lang),
            Self::Remove if !single && paired => stream::unwrap(text, selection, lang),
            _ if single || paired => {
                let action = match self {
                    Self::Wrap => Self::Add,
                    Self::Unwrap => Self::Remove,
                    other => other,
                };
                let edit = action.by_line(text, selection.clone(), lang);
                if action == Self::Remove && edit.is_none() && paired {
                    stream::unwrap(text, selection, lang)
                } else {
                    edit
                }
            }
            _ => None,
        }
    }

    fn by_line(self, text: &str, selection: Range<usize>, lang: &Language) -> Option<Edit> {
        let baan = lang.name == "baanc";
        let fixed = baan || lang.name == "fortran77";
        let paired = lang.comment_line.is_empty();
        let (open, close) = if paired {
            (lang.comment_start.as_str(), lang.comment_end.as_str())
        } else {
            (lang.comment_line.as_str(), "")
        };
        let prefix = if baan { open.to_owned() } else { format!("{open} ") };
        let suffix = format!(" {close}");
        let block = lines::block(text, selection.clone());
        let first = block.start;
        let last = block.end;
        let selected_end = selection.end;
        let mut start = first;
        let mut edit = Edit::new(selection);
        for line in text[block].split('\n') {
            let end = start + line.len();
            let trimmed = line.trim_start_matches([' ', '\t']);
            if !trimmed.is_empty() || baan {
                let body = if fixed { line } else { trimmed };
                let at = end - body.len();
                if self != Self::Add
                    && let Some((left, right)) = markers(body, open, close, baan)
                {
                    edit.change(text, at..at + left, "", false);
                    if start != first
                        && end == last
                        && at == start
                        && selected_end > at
                        && selected_end <= at + left
                        && let Some(ch) = body[left..body.len() - right].chars().next()
                    {
                        edit.selected.end += ch.len_utf8();
                    }
                    if right != 0 {
                        edit.change(text, end - right..end, "", false);
                    }
                } else if self != Self::Remove {
                    edit.change(text, at..at, &prefix, true);
                    if paired {
                        edit.change(text, end..end, &suffix, false);
                    }
                }
            }
            start = end + 1;
        }
        (!edit.changes.is_empty()).then_some(edit)
    }
}

fn paired(lang: &Language) -> bool {
    !lang.comment_start.is_empty() && !lang.comment_end.is_empty()
}

fn markers(body: &str, open: &str, close: &str, baan: bool) -> Option<(usize, usize)> {
    let end = body.len().checked_sub(close.len())?;
    if end < open.len()
        || !body.get(..open.len())?.eq_ignore_ascii_case(open)
        || !body.get(end..)?.eq_ignore_ascii_case(close)
    {
        return None;
    }
    let inside = &body[open.len()..end];
    let left = usize::from(!baan && inside.starts_with(' '));
    let right = usize::from(!close.is_empty() && inside.len() > left && inside.ends_with(' '));
    Some((open.len() + left, close.len() + right))
}

pub struct Edit {
    pub range: Range<usize>,
    pub value: String,
    pub selected: Range<usize>,
    pub changes: Vec<(Range<usize>, Range<usize>)>,
}

impl Edit {
    fn new(selected: Range<usize>) -> Self {
        Self { range: 0..0, value: String::new(), selected, changes: Vec::new() }
    }

    fn change(&mut self, text: &str, range: Range<usize>, replacement: &str, prefix: bool) {
        if self.changes.is_empty() {
            self.range.start = range.start;
        } else {
            self.value.push_str(&text[self.range.end..range.start]);
        }
        self.range.end = range.end;
        let start = self.range.start + self.value.len();
        let end = start + replacement.len();
        for pos in [&mut self.selected.start, &mut self.selected.end] {
            if *pos > start || prefix && *pos == start {
                *pos = end + pos.saturating_sub(start + range.len());
            }
        }
        self.value.push_str(replacement);
        self.changes.push((range, start..end));
    }
}
