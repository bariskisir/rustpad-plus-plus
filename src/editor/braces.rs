use super::sql;
use crate::{editor::search::Cancellation, foundation::catalog};
use gpui_kit::component::input::{Rope, RopeExt};
use std::ops::Range;

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Brace {
    pub at: usize,
    open: char,
    close: char,
    forward: bool,
}

impl Brace {
    pub fn near(text: &Rope, caret: usize) -> Option<Self> {
        let make = |at, ch| {
            let (open, close) = match ch {
                '(' | ')' => ('(', ')'),
                '[' | ']' => ('[', ']'),
                '{' | '}' => ('{', '}'),
                _ => return None,
            };
            Some(Self { at, open, close, forward: ch == open })
        };
        let before = text.chars_at(caret).reversed().next();
        before.and_then(|ch| make(caret - ch.len_utf8(), ch)).or_else(|| make(caret, text.char_at(caret)?))
    }

    pub fn range(self, opposite: usize) -> Range<usize> {
        self.at.min(opposite)..self.at.max(opposite) + 1
    }

    pub fn opposite(self, text: &Rope, language: &str, sql_escapes: bool, stop: &Cancellation) -> Option<usize> {
        if matches!(language, "TEXT" | "ASCII" | "USER") || language.starts_with("UDL:") {
            let mut depth = 1;
            let chars = if self.forward {
                text.char_indices_at(self.at + 1)
            } else {
                text.char_indices_at(self.at).reversed()
            };
            for (pos, ch) in chars {
                if stop.cancelled() {
                    return None;
                }
                if ch == self.open || ch == self.close {
                    if (ch == self.open) == self.forward {
                        depth += 1;
                    } else {
                        depth -= 1;
                        if depth == 0 {
                            return Some(pos);
                        }
                    }
                }
            }
            return None;
        }
        self.styled(text, catalog::language(language), sql_escapes, stop)
    }

    fn styled(
        self,
        text: &Rope,
        lang: &catalog::Language,
        sql_escapes: bool,
        stop: &Cancellation,
    ) -> Option<usize> {
        let mut stacks: [Vec<usize>; sql::Kind::COUNT] = Default::default();
        let mut sql = (lang.name == "sql").then(|| sql::Scanner::new(sql_escapes));
        let mut zone = Zone::default();
        let mut target = None;
        let mut depth = 0;
        let mut chars = text.char_indices().peekable();
        while let Some((pos, ch)) = chars.next() {
            if stop.cancelled() {
                return None;
            }
            let style = if let Some(scanner) = &mut sql {
                scanner.advance(ch, chars.peek().map(|&(_, next)| next)) as usize
            } else {
                zone.advance(lang, text, pos, ch)
            };
            if ch != self.open && ch != self.close {
                continue;
            }
            if self.forward {
                if pos == self.at {
                    target = Some(style)
                }
                if target == Some(style) {
                    if ch == self.open {
                        depth += 1
                    } else {
                        depth -= 1;
                        if depth == 0 {
                            return Some(pos);
                        }
                    }
                }
            } else if ch == self.open {
                stacks[style].push(pos);
            } else {
                let paired = stacks[style].pop();
                if pos == self.at {
                    return paired;
                }
            }
        }
        None
    }
}

#[derive(Default)]
struct Zone {
    style: usize,
    skip_to: usize,
    escaped: bool,
}

impl Zone {
    fn advance(&mut self, lang: &catalog::Language, text: &Rope, pos: usize, ch: char) -> usize {
        if pos < self.skip_to {
            return self.style;
        }
        let starts = |marker: &str| {
            marker.starts_with(ch) && text.chars_at(pos).take(marker.chars().count()).eq(marker.chars())
        };
        match self.style {
            1 if ch == '\n' => self.style = 0,
            2 if starts(&lang.comment_end) => {
                self.skip_to = pos + lang.comment_end.len();
                self.style = 0;
            }
            3..=5 => {
                if !self.escaped
                    && (ch == ['"', '\'', '\u{60}'][self.style - 3] || (ch == '\n' && self.style != 5))
                {
                    self.style = 0;
                }
                self.escaped = !self.escaped && ch == '\\';
            }
            0 if starts(&lang.comment_line) => self.style = 1,
            0 if !lang.comment_end.is_empty() && starts(&lang.comment_start) => {
                self.style = 2;
                self.skip_to = pos + lang.comment_start.len();
            }
            0 if ch == '"' => self.style = 3,
            0 if ch == '\''
                && (!lang.name.eq_ignore_ascii_case("rust") || text.chars_at(pos).nth(2) == Some('\'')) =>
            {
                self.style = 4
            }
            0 if ch == '\u{60}' => self.style = 5,
            _ => {}
        }
        self.style
    }
}
