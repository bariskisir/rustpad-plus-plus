mod whitespace;
use std::{collections::HashSet, ops::Range};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Duplicates,
    Consecutive,
    Empty,
    Blank,
    Join,
    Eol,
    TrimStart,
    TrimEnd,
    TrimBoth,
    TrimJoin,
    Expand,
    Compress,
    Indent,
}

#[derive(Default)]
pub struct Edit {
    pub value: String,
    pub trimmed: bool,
    pub changes: Vec<(Range<usize>, Range<usize>)>,
}

impl Edit {
    fn replace(&mut self, text: &str, range: Range<usize>, replacement: &str) {
        let previous = self.changes.last().map_or(0, |(from, _)| from.end);
        self.value.push_str(&text[previous..range.start]);
        let start = self.value.len();
        self.value.push_str(replacement);
        self.changes.push((range, start..self.value.len()));
    }

    fn finish(mut self, text: &str) -> Option<Self> {
        let end = self.changes.last()?.0.end;
        self.value.push_str(&text[end..]);
        Some(self)
    }
}

impl Action {
    pub fn parse(id: &str) -> Option<Self> {
        Some(match id {
            "REMOVE_ANY_DUP_LINES" => Self::Duplicates,
            "REMOVE_CONSECUTIVE_DUP_LINES" => Self::Consecutive,
            "REMOVEEMPTYLINES" => Self::Empty,
            "REMOVEEMPTYLINESWITHBLANK" => Self::Blank,
            "JOIN_LINES" => Self::Join,
            "EOL2WS" => Self::Eol,
            "TRIMLINEHEAD" => Self::TrimStart,
            "TRIMTRAILING" => Self::TrimEnd,
            "TRIM_BOTH" => Self::TrimBoth,
            "TRIMALL" => Self::TrimJoin,
            "TAB2SW" => Self::Expand,
            "SW2TAB_ALL" => Self::Compress,
            "SW2TAB_LEADING" => Self::Indent,
            _ => return None,
        })
    }

    pub fn whole_lines(self) -> bool {
        matches!(self, Self::Duplicates | Self::Consecutive | Self::Join)
    }

    pub fn whitespace(self) -> bool {
        self.preserves_rows() || self == Self::TrimJoin
    }

    pub fn preserves_rows(self) -> bool {
        matches!(
            self,
            Self::TrimStart | Self::TrimEnd | Self::TrimBoth | Self::Expand | Self::Compress | Self::Indent
        )
    }

    pub fn apply(self, text: &str, starts_line: bool, reaches_end: bool, tabs: usize) -> Option<Edit> {
        match self {
            Self::Join | Self::Eol => join(text),
            Self::Duplicates | Self::Consecutive | Self::Blank | Self::Empty => {
                self.remove_lines(text, starts_line, reaches_end)
            }
            Self::TrimStart | Self::TrimEnd | Self::TrimBoth | Self::TrimJoin => whitespace::trim(text, self),
            Self::Expand | Self::Compress | Self::Indent => whitespace::tabs(text, self, tabs.max(1)),
        }
    }

    fn remove_lines(self, text: &str, starts_line: bool, reaches_end: bool) -> Option<Edit> {
        let mut edit = Edit::default();
        let mut seen = HashSet::new();
        let mut previous = None;
        let mut start = 0;
        let mut pending = None;
        for line in text.split('\n') {
            let end = start + line.len();
            let last = end == text.len();
            let remove = match self {
                Self::Duplicates => !seen.insert(line),
                Self::Consecutive => previous == Some(line) && !(last && line.is_empty() && reaches_end),
                Self::Empty | Self::Blank => {
                    (start != 0 || starts_line)
                        && (!last || reaches_end)
                        && (line.is_empty() || self == Self::Blank && line.trim_matches([' ', '\t']).is_empty())
                }
                _ => false,
            };
            if remove {
                let from = *pending.get_or_insert(start);
                if last {
                    let from = from.saturating_sub(1);
                    if from < end {
                        edit.replace(text, from..end, "");
                    }
                }
            } else if let Some(from) = pending.take() {
                edit.replace(text, from..start, "");
            }
            previous = Some(line);
            start = end + 1;
        }
        edit.finish(text)
    }
}

fn join(text: &str) -> Option<Edit> {
    let mut edit = Edit::default();
    let mut previous = 0;
    for (at, _) in text.match_indices('\n') {
        let space = if previous == at && previous > 0 || text[..at].ends_with(' ') { "" } else { " " };
        edit.replace(text, at..at + 1, space);
        previous = at + 1;
    }
    edit.finish(text)
}
