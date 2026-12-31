use std::ops::Range;

pub fn block(text: &str, selection: Range<usize>) -> Range<usize> {
    let start = text[..selection.start].rfind('\n').map_or(0, |i| i + 1);
    let end = if !selection.is_empty() && text[..selection.end].ends_with('\n') {
        selection.end - 1
    } else {
        text[selection.end..].find('\n').map_or(text.len(), |i| selection.end + i)
    };
    start..end
}

pub fn number(text: &str, offset: usize) -> usize {
    text[..offset].bytes().filter(|b| *b == b'\n').count()
}
pub fn offset(text: &str, row: usize) -> usize {
    if row == 0 { 0 } else { text.match_indices('\n').nth(row - 1).map_or(text.len(), |(i, _)| i + 1) }
}

fn title_case(text: &str, sentence: bool, blend: bool) -> String {
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    let mut previous = '\0';
    let mut before = '\0';
    let mut start = true;
    let mut cr = false;
    let mut lf = false;
    while let Some(ch) = chars.next() {
        if ch.is_alphabetic() {
            let upper = if sentence {
                let pronoun = matches!(ch, 'i' | 'I')
                    && (previous.is_whitespace() || matches!(previous, '(' | '"'))
                    && chars.peek().is_some_and(|c| c.is_whitespace() || *c == '\'');
                let upper = start || pronoun;
                start = false;
                cr = false;
                lf = false;
                upper
            } else {
                let contraction = matches!(previous, '\'' | '‘' | '’') && before.is_alphanumeric();
                !previous.is_alphanumeric() && !contraction
            };
            if upper {
                out.extend(ch.to_uppercase());
            } else if blend {
                out.push(ch);
            } else {
                out.extend(ch.to_lowercase());
            }
        } else {
            if sentence {
                match ch {
                    '.' | '!' | '?' => start = chars.peek().is_some_and(|c| !c.is_alphanumeric()),
                    '\r' => {
                        start |= cr;
                        cr = true;
                    }
                    '\n' => {
                        start |= lf;
                        lf = true;
                    }
                    _ => {}
                }
            }
            out.push(ch);
        }
        before = previous;
        previous = ch;
    }
    out
}

pub fn case(id: &str, text: &str) -> String {
    if id.starts_with("PROPERCASE") || id.starts_with("SENTENCECASE") {
        return title_case(text, id.starts_with("SENTENCE"), id.ends_with("_BLEND"));
    }
    let mut out = String::with_capacity(text.len());
    let mut random = std::hash::RandomState::new();
    for c in text.chars() {
        let upper = match id {
            "UPPERCASE" => true,
            "INVERTCASE" => c.is_lowercase(),
            "RANDOMCASE" => {
                use std::hash::BuildHasher;
                let b = random.hash_one(c) % 2 == 0;
                random = std::hash::RandomState::new();
                b
            }
            _ => false,
        };
        if upper { out.extend(c.to_uppercase()) } else { out.extend(c.to_lowercase()) }
    }
    out
}

pub fn move_block(text: &str, range: Range<usize>, down: bool) -> Option<(Range<usize>, String, Range<usize>)> {
    let chunk = &text[range.clone()];
    if down && range.end < text.len() {
        let next = block(text, range.end + 1..range.end + 1);
        let start = range.start + next.len() + 1;
        Some((range.start..next.end, format!("{}\n{chunk}", &text[next]), start..start + chunk.len()))
    } else if !down && range.start > 0 {
        let prev = block(text, range.start - 1..range.start - 1);
        let start = prev.start;
        Some((start..range.end, format!("{chunk}\n{}", &text[prev]), start..start + chunk.len()))
    } else {
        None
    }
}
pub fn folds(text: &str) -> Vec<gpui_kit::component::input::FoldRange> {
    use gpui_kit::component::input::FoldRange;
    let mut ranges = vec![];
    let mut stack: Vec<(usize, usize)> = vec![];
    let mut previous = None;
    for (row, line) in text.lines().enumerate() {
        let trimmed = line.trim_start();
        if trimmed.is_empty() {
            continue;
        }
        let indent = line.len() - trimmed.len();
        while stack.last().is_some_and(|&(_, level)| level >= indent) {
            if let Some((start, _)) = stack.pop() {
                ranges.push(FoldRange::new(start, row))
            }
        }
        if let Some((prev, depth)) = previous
            && indent > depth
        {
            stack.push((prev, depth))
        }
        previous = Some((row, indent))
    }
    let end = text.lines().count();
    for (start, _) in stack {
        ranges.push(FoldRange::new(start, end))
    }
    ranges.sort_by_key(|r| r.start_line);
    ranges
}

pub fn grouped(value: usize) -> String {
    let mut digits = value.to_string();
    let mut end = digits.len();
    while end > 3 {
        end -= 3;
        digits.insert(end, ',');
    }
    digits
}
