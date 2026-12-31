use std::ops::Range;

#[derive(Clone)]
pub struct Rectangle {
    pub document: usize,
    origin: usize,
    anchor: usize,
    row: usize,
    column: usize,
}

pub(crate) fn next(column: usize, ch: char, tabs: usize) -> usize {
    column + if ch == '\t' { tabs - column % tabs } else { 1 }
}

pub(crate) fn width(line: &str, tabs: usize) -> usize {
    line.chars().fold(0, |col, ch| next(col, ch, tabs))
}

pub(super) fn offset(line: &str, column: usize, tabs: usize) -> usize {
    let mut col = 0;
    for (i, ch) in line.char_indices() {
        if col >= column {
            return i;
        }
        col = next(col, ch, tabs);
    }
    line.len()
}

impl Rectangle {
    pub fn new(document: usize, text: &str, cursor: usize, tabs: usize) -> Self {
        let origin = super::lines::number(text, cursor);
        let start = text[..cursor].rfind('\n').map_or(0, |i| i + 1);
        let anchor = width(&text[start..cursor], tabs);
        Self { document, origin, anchor, row: origin, column: anchor }
    }

    pub fn between(document: usize, text: &str, a: usize, b: usize, tabs: usize) -> Self {
        let start = Self::new(document, text, a, tabs);
        let end = Self::new(document, text, b, tabs);
        Self { row: end.row, column: end.column, ..start }
    }

    pub fn stream(&self, ranges: &[Range<usize>]) -> Option<Range<usize>> {
        let first = ranges.first()?;
        let last = ranges.last()?;
        let (anchor, caret) =
            if self.anchor > self.column { (first.end, last.start) } else { (first.start, last.end) };
        Some(anchor.min(caret)..anchor.max(caret))
    }

    pub fn columns(&self) -> Range<usize> {
        self.anchor.min(self.column)..self.anchor.max(self.column)
    }

    pub fn relocate(&mut self, origin: usize, row: usize) {
        self.origin = origin;
        self.row = row;
    }

    pub fn collapse(&mut self, backwards: bool) {
        let left = self.anchor.min(self.column);
        self.column = if backwards && self.anchor == self.column { left.saturating_sub(1) } else { left };
        self.anchor = self.column;
    }

    pub fn extend(&mut self, text: &str, direction: &str, page: usize, tabs: usize) -> Vec<Range<usize>> {
        let last = super::lines::number(text, text.len());
        self.origin = self.origin.min(last);
        self.row = self.row.min(last);
        match direction {
            "UP" => self.row = self.row.saturating_sub(1),
            "DOWN" => self.row = (self.row + 1).min(last),
            "PAGEUP" => self.row = self.row.saturating_sub(page),
            "PAGEDOWN" => self.row = (self.row + page).min(last),
            "LEFT" => self.column = self.column.saturating_sub(1),
            "RIGHT" => self.column += 1,
            "HOME" => self.column = 0,
            "END" => self.column = width(text.split('\n').nth(self.row).unwrap_or_default(), tabs),
            _ => {}
        }
        let mut start = super::lines::offset(text, self.origin.min(self.row));
        let mut selections = Vec::new();
        for line in text[start..].split('\n').take(self.row.abs_diff(self.origin) + 1) {
            let left = offset(line, self.anchor.min(self.column), tabs);
            let right = offset(line, self.anchor.max(self.column), tabs);
            selections.push(start + left..start + right);
            start += line.len() + 1;
        }
        if self.row < self.origin {
            selections.reverse();
        }
        selections
    }
}
