use std::ops::Range;

#[derive(Clone, Copy, Default, PartialEq)]
pub enum Leading {
    #[default]
    None,
    Zeros,
    Spaces,
}

impl Leading {
    pub fn label(self) -> &'static str {
        match self {
            Self::None => "None",
            Self::Zeros => "Zeros",
            Self::Spaces => "Spaces",
        }
    }
}

#[derive(Clone, Copy, Default, PartialEq)]
pub enum Base {
    #[default]
    Decimal,
    Hex,
    Octal,
    Binary,
}

impl Base {
    pub fn parse(self, value: &str) -> Option<u32> {
        let radix = match self {
            Self::Decimal => 10,
            Self::Hex => 16,
            Self::Octal => 8,
            Self::Binary => 2,
        };
        if value.is_empty() {
            return Some(0);
        }
        let value = if self == Self::Hex {
            value.strip_prefix("0x").or_else(|| value.strip_prefix("0X")).unwrap_or(value)
        } else {
            value
        };
        u32::from_str_radix(value, radix).ok().filter(|n| *n <= i32::MAX as u32)
    }

    pub fn render(self, number: u64, upper: bool) -> String {
        match self {
            Self::Decimal => number.to_string(),
            Self::Hex if upper => format!("{number:X}"),
            Self::Hex => format!("{number:x}"),
            Self::Octal => format!("{number:o}"),
            Self::Binary => format!("{number:b}"),
        }
    }
}

pub enum Content {
    Text(String),
    Numbers { base: Base, upper: bool, leading: Leading, initial: u32, step: u32, repeat: u32 },
}

impl Content {
    fn number(&self, index: usize) -> String {
        match self {
            Self::Text(_) => String::new(),
            Self::Numbers { base, upper, initial, step, repeat, .. } => {
                let group = index as u64 / u64::from((*repeat).max(1));
                base.render(u64::from(*initial) + group * u64::from(*step), *upper)
            }
        }
    }

    fn append(&self, index: usize, width: usize, out: &mut String) {
        match self {
            Self::Text(value) => out.push_str(value),
            Self::Numbers { leading, .. } => {
                let number = self.number(index);
                if *leading != Leading::None {
                    let pad = if *leading == Leading::Zeros { '0' } else { ' ' };
                    out.extend(std::iter::repeat_n(pad, width.saturating_sub(number.len())));
                }
                out.push_str(&number);
            }
        }
    }
}

pub struct Edit {
    pub range: Range<usize>,
    pub value: String,
    pub selected: Vec<Range<usize>>,
}

fn position(line: &str, column: usize, tabs: usize) -> (usize, usize) {
    let mut col = 0;
    for (index, ch) in line.char_indices() {
        let next = super::rectangle::next(col, ch, tabs);
        if next > column {
            return (index, 0);
        }
        col = next;
    }
    (line.len(), column.saturating_sub(col))
}

pub fn insert(text: &str, cursor: usize, tabs: usize, content: &Content) -> Edit {
    let start = text[..cursor].rfind('\n').map_or(0, |i| i + 1);
    let column = super::rectangle::width(&text[start..cursor], tabs);
    let lines = text[start..].split('\n');
    let width = content.number(lines.clone().count() - 1).len();
    let mut value = String::with_capacity(text.len() - start);
    for (index, line) in lines.enumerate() {
        if index != 0 {
            value.push('\n');
        }
        let (offset, spaces) = position(line, column, tabs);
        value.push_str(&line[..offset]);
        value.extend(std::iter::repeat_n(' ', spaces));
        content.append(index, width, &mut value);
        value.push_str(&line[offset..]);
    }
    Edit { range: start..text.len(), value, selected: vec![] }
}

pub fn replace(text: &str, ranges: Vec<Range<usize>>, content: &Content) -> Option<Edit> {
    let width = content.number(ranges.len().saturating_sub(1)).len();
    transform(text, ranges, |index, _, out| content.append(index, width, out))
}

pub fn transform(
    text: &str,
    mut ranges: Vec<Range<usize>>,
    append: impl Fn(usize, &str, &mut String),
) -> Option<Edit> {
    let mut order: Vec<_> = (0..ranges.len()).collect();
    order.sort_unstable_by_key(|i| ranges[*i].start);
    let start = ranges[*order.first()?].start;
    let mut end = start;
    let mut value = String::new();
    for (index, slot) in order.into_iter().enumerate() {
        let range = &mut ranges[slot];
        value.push_str(text.get(end..range.start)?);
        let selected = text.get(range.clone())?;
        end = range.end;
        let first = start + value.len();
        append(index, selected, &mut value);
        *range = first..start + value.len();
    }
    Some(Edit { range: start..end, value, selected: ranges })
}
