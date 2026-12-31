use super::search::Cancellation;
use gpui_kit::component::input::Rope;
use std::ops::Range;

#[derive(Default, PartialEq, Eq, Clone, Copy, Debug)]
pub enum Kind {
    #[default]
    Space,
    Word,
    Number,
    Operator,
    Single,
    Double,
    Alternative,
    Line,
    Block,
}

impl Kind {
    pub const COUNT: usize = Self::Block as usize + 1;

    pub fn slot(self) -> &'static str {
        match self {
            Self::Word | Self::Space => "foreground",
            Self::Number => "number",
            Self::Operator => "operator",
            Self::Single | Self::Double | Self::Alternative => "string",
            Self::Line | Self::Block => "comment",
        }
    }

    pub fn kinds() -> [Self; Self::COUNT] {
        use Kind::*;
        [Space, Word, Number, Operator, Single, Double, Alternative, Line, Block]
    }
}

#[derive(Default)]
pub struct Scanner {
    kind: Kind,
    previous: char,
    closing: Option<char>,
    skip: Option<Kind>,
    escapes: bool,
}

impl Scanner {
    pub fn new(escapes: bool) -> Self {
        Self { escapes, ..Self::default() }
    }

    pub fn advance(&mut self, ch: char, next: Option<char>) -> Kind {
        let previous = std::mem::replace(&mut self.previous, ch);
        let kind = self.kind;
        if let Some(skipped) = self.skip.take() {
            return skipped;
        }
        match kind {
            Kind::Single | Kind::Double => {
                let quote = if kind == Kind::Single { '\'' } else { '"' };
                if ch == quote && next != Some(quote) {
                    self.kind = Kind::Space;
                } else {
                    self.skip = (ch == quote || self.escapes && ch == '\\').then_some(kind);
                }
                return kind;
            }
            Kind::Alternative => {
                if self.closing.is_none() {
                    self.closing = Some(match ch {
                        '(' => ')',
                        '[' => ']',
                        '{' => '}',
                        '<' => '>',
                        _ => ch,
                    });
                } else if self.closing == Some(ch) && next == Some('\'') {
                    self.closing = None;
                    self.kind = Kind::Space;
                    self.skip = Some(kind);
                }
                return kind;
            }
            Kind::Block => {
                if ch == '*' && next == Some('/') {
                    self.kind = Kind::Space;
                    self.skip = Some(kind);
                }
                return kind;
            }
            Kind::Line if !matches!(ch, '\n' | '\r') => return kind,
            Kind::Word if ch.is_alphanumeric() || ch == '_' => return kind,
            Kind::Number
                if ch.is_ascii_digit()
                    || matches!(ch, '.' | 'e' | 'E')
                    || matches!(ch, '-' | '+') && matches!(previous, 'e' | 'E') =>
            {
                return kind;
            }
            _ => {}
        }
        self.kind = match ch {
            '-' if next == Some('-') => Kind::Line,
            '/' if next == Some('*') => {
                self.skip = Some(Kind::Block);
                Kind::Block
            }
            'q' | 'Q' if next == Some('\'') => {
                self.skip = Some(Kind::Alternative);
                Kind::Alternative
            }
            '\'' => Kind::Single,
            '"' => Kind::Double,
            '0'..='9' => Kind::Number,
            '.' | '-' | '+'
                if next.is_some_and(|c| c.is_ascii_digit()) && (ch == '.' || !previous.is_ascii_digit()) =>
            {
                Kind::Number
            }
            _ if ch.is_alphabetic() || ch == '_' => Kind::Word,
            _ if ch.is_whitespace() => Kind::Space,
            _ => Kind::Operator,
        };
        self.kind
    }
}

pub fn scan(
    text: &Rope,
    region: Range<usize>,
    escapes: bool,
    stop: &Cancellation,
    mut emit: impl FnMut(Range<usize>, Kind),
) {
    let mut scanner = Scanner::new(escapes);
    let mut chars = text.char_indices().peekable();
    let mut previous = Kind::Space;
    let mut start = 0;
    while let Some((pos, ch)) = chars.next() {
        if stop.cancelled() {
            return;
        }
        if pos >= region.end {
            break;
        }
        let kind = scanner.advance(ch, chars.peek().map(|&(_, next)| next));
        if kind != previous {
            if previous != Kind::Space && pos > region.start {
                emit(start.max(region.start)..pos, previous);
            }
            start = pos;
            previous = kind;
        }
    }
    if previous != Kind::Space && !region.is_empty() {
        emit(start.max(region.start)..region.end, previous);
    }
}
