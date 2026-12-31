use super::*;
use crate::editor::lines;
use gpui_kit::component::input::{GutterDecoration, TextDecoration};
use std::{collections::BTreeSet, ops::Range};

impl Pad {
    pub fn search(&mut self, id: &str, w: &mut Window, cx: &mut Context<Self>) {
        if matches!(id, "GOTOMATCHINGBRACE" | "SELECTMATCHINGBRACES") {
            return self.brace_command(id == "SELECTMATCHINGBRACES", w, cx);
        }
        if id == "FINDCHARINRANGE" {
            self.open_range(w, cx);
            return;
        }
        if id == "GOTOLINE" {
            self.prompt("goto", &[""], w, cx);
            return;
        }
        let input = self.input();
        let text = input.read(cx).value();
        let sel = input.read(cx).selected_range();
        let cursor = input.read(cx).cursor();
        let row = lines::number(&text, cursor);
        match id {
            "FIND" | "FINDINFILES" | "REPLACE" | "MARK" => {
                self.projects.searching = false;
                let s = &self.settings;
                if s.enabled("CHECK_FILL_FIND_FIELD_WITH_SELECTED") {
                    let range = if s.enabled("CHECK_FILL_FIND_FIELD_SELECT_CARET") {
                        self.token(&text, sel.clone())
                    } else {
                        sel.clone()
                    };
                    if !range.is_empty()
                        && text[range.clone()].chars().count() <= s.number("FILLFINDWHAT_THRESHOLD_EDIT", 1024)
                    {
                        self.query.prefill(&text[range.clone()]);
                        if sel.is_empty() {
                            self.highlight(range, cx);
                        }
                    }
                }
                if (self.query.directory.is_empty()
                    || self.settings.enabled("CHECK_FILL_DIR_FIELD_FROM_ACTIVE_DOC"))
                    && let Some(dir) = self.doc().path.as_ref().and_then(|p| p.parent())
                {
                    self.query.directory = crate::foundation::platform::display(dir)
                }
                if self.query.directory.is_empty() {
                    self.query.directory = self.settings.values.get("last_directory").cloned().unwrap_or_default();
                }
                self.query.scope = sel.clone();
                self.query.in_selection =
                    !sel.is_empty() && sel.len() >= self.settings.number("INSELECTION_THRESHOLD_EDIT", 1024);
                let q = self.query.clone();
                self.prompt(id, &[&q.find, &q.replace, &q.directory, &q.filter], w, cx)
            }
            "GOTONEXTFOUND" | "GOTOPREVFOUND" => self.next_hit(id == "GOTOPREVFOUND", w, cx),
            "CLEAR_CHANGE_HISTORY" => self.clear_changes(w, cx),
            "CHANGED_NEXT" | "CHANGED_PREV" => {
                if let Some(r) = self.doc().changes.adjacent(row, id.ends_with("PREV")) {
                    self.input().update(cx, |editor, cx| {
                        editor.unfold_at(gpui_kit::component::input::Position::new(r as u32, 0), cx);
                    });
                    self.goto(r, cx)
                }
            }
            _ if id.contains("BOOKMARK") || id.ends_with("MARKEDLINES") || id == "INVERSEMARKS" => {
                self.bookmark(id, &text, row, w, cx)
            }
            _ if id.contains("MARKER")
                || id.contains("STYLE")
                || id.contains("MARKALL")
                || id.contains("MARKONE")
                || id.ends_with("MARKS")
                || id == "MARKEDTOCLIP" =>
            {
                self.styles(id, &text, sel, cx)
            }
            _ if id.ends_with("NEXT") || id.ends_with("PREV") => self.find_shortcut(id, &text, sel, w, cx),
            _ => self.unsupported(id, cx),
        }
    }

    pub fn feedback(&mut self, value: impl ToString, cx: &mut Context<Self>) {
        if self.dialog.is_empty() {
            self.alert(value, cx)
        } else {
            self.message = value.to_string();
            cx.notify()
        }
    }

    fn clear_changes(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        let doc = self.doc();
        let active = self.input();
        let text = active.read(cx).value();
        let bookmarks = doc.bookmarks.get_ranges(cx).into_iter().map(|r| lines::number(&text, r.start)).collect();
        let mut marks = Vec::with_capacity(doc.marks.len());
        for collection in &doc.marks {
            marks.push(collection.get_ranges(cx));
        }
        for editor in doc.editors() {
            let focused = editor == &active;
            editor.update(cx, |state, cx| {
                let offset = state.scroll_offset();
                let cursor = state.cursor();
                let selection = if focused { cursor..cursor } else { state.selected_range() };
                let ranges = state.fold_candidates().to_vec();
                let folded = state.display_map().folded_ranges().to_vec();
                state.set_value(text.clone(), w, cx);
                state.apply_highlighter_fold_candidates(ranges, cx);
                for fold in folded {
                    state.set_folded(fold.start_line, true, cx);
                }
                state.set_selected_range(selection, cx);
                state.set_scroll_offset(offset, cx);
            });
        }
        self.current().selection.clear();
        if let Some(mirror) = self.current().mirror.as_mut() {
            mirror.selection.clear();
        }
        self.current().changes.clear();
        self.set_bookmarks(bookmarks, &text, cx);
        for (index, ranges) in marks.into_iter().enumerate() {
            self.mark(index, ranges, cx)
        }
    }

    pub fn goto(&self, row: usize, cx: &mut Context<Self>) {
        let text = self.input().read(cx).value();
        let offset = lines::offset(&text, row);
        self.highlight(offset..offset, cx)
    }
    pub fn mark(&self, idx: usize, mut ranges: Vec<Range<usize>>, cx: &mut Context<Self>) {
        ranges.retain(|r| !r.is_empty());
        ranges.sort_unstable_by_key(|r| r.start);
        let mut merged: Vec<Range<usize>> = Vec::new();
        for range in ranges {
            if let Some(prev) = merged.last_mut()
                && range.start <= prev.end
            {
                prev.end = prev.end.max(range.end)
            } else {
                merged.push(range)
            }
        }
        let color =
            [self.settings.color("mark").unwrap_or(0xff9292), 0x8ffc9c, 0x7ddaff, 0xffcb80, 0xe09df4, 0xffef59]
                [idx];
        let style = HighlightStyle {
            background_color: Some(rgb(color).into()),
            color: Some(
                rgb(if (color >> 16) + ((color >> 8) & 255) + (color & 255) < 380 { 0xffffff } else { 0x111111 })
                    .into(),
            ),
            ..Default::default()
        };
        let decorations: Vec<_> = merged.into_iter().map(|range| TextDecoration::new(range, style)).collect();
        if let Some(mirror) = &self.doc().mirror {
            mirror.marks[idx].set(decorations.clone(), cx)
        }
        self.doc().marks[idx].set(decorations, cx)
    }
    fn styles(&mut self, id: &str, text: &str, sel: Range<usize>, cx: &mut Context<Self>) {
        let idx = id.chars().find_map(|c| c.to_digit(10)).unwrap_or_default() as usize;
        if id == "CLEARALLMARKS" {
            for i in 1..6 {
                self.mark(i, vec![], cx)
            }
        } else if id.starts_with("UNMARK") {
            self.mark(idx, vec![], cx)
        } else if id.contains("TOCLIP") {
            self.copy_styles(text, if id.starts_with("ALL") { 1..6 } else { idx..idx + 1 }, cx)
        } else if id.starts_with("GO") {
            let ranges = self.doc().marks[idx].get_ranges(cx);
            let positions = ranges.iter().map(|r| r.start).collect();
            if let Some(at) = adjacent(&positions, sel.start, id.contains("PREV"))
                && let Some(r) = ranges.into_iter().find(|r| r.start == at)
            {
                self.highlight(r, cx)
            }
        } else {
            self.style_token(id, text, sel, idx, cx)
        }
    }
    fn bookmark(&mut self, id: &str, text: &str, row: usize, w: &mut Window, cx: &mut Context<Self>) {
        let mut rows: BTreeSet<_> =
            self.doc().bookmarks.get_ranges(cx).into_iter().map(|r| lines::number(text, r.start)).collect();
        let mut list: Vec<_> = text.split('\n').map(String::from).collect();
        match id {
            "TOGGLE_BOOKMARK" => {
                if !rows.insert(row) {
                    rows.remove(&row);
                }
            }
            "NEXT_BOOKMARK" | "PREV_BOOKMARK" => {
                if let Some(r) = adjacent(&rows, row, id.starts_with("PREV")) {
                    self.goto(r, cx)
                }
            }
            "CLEAR_BOOKMARKS" => rows.clear(),
            "INVERSEMARKS" => rows = (0..list.len()).filter(|i| !rows.contains(i)).collect(),
            _ => {
                if matches!(id, "COPYMARKEDLINES" | "CUTMARKEDLINES") {
                    self.copy(
                        rows.iter().filter_map(|&i| list.get(i).cloned()).collect::<Vec<_>>().join("\n"),
                        cx,
                    );
                    if id == "COPYMARKEDLINES" {
                        return;
                    }
                }
                if id == "PASTEMARKEDLINES" {
                    if let Some(value) = cx.read_from_clipboard().and_then(|v| v.text()) {
                        for &r in &rows {
                            if let Some(line) = list.get_mut(r) {
                                line.clone_from(&value)
                            }
                        }
                    }
                } else {
                    list = list
                        .into_iter()
                        .enumerate()
                        .filter(|(i, _)| rows.contains(i) == (id == "DELETEUNMARKEDLINES"))
                        .map(|(_, s)| s)
                        .collect()
                }
                self.replace(0..text.len(), list.join("\n"), false, w, cx);
                rows.clear()
            }
        }
        self.set_bookmarks(rows, text, cx)
    }
    pub fn set_bookmarks(&self, rows: BTreeSet<usize>, text: &str, cx: &mut Context<Self>) {
        let decorations: Vec<_> = rows
            .into_iter()
            .map(|r| {
                let i = lines::offset(text, r);
                GutterDecoration::new(lines::block(text, i..i)).with_color(rgb(0x426be5).into())
            })
            .collect();
        if let Some(mirror) = &self.doc().mirror {
            mirror.bookmarks.set(decorations.clone(), cx)
        }
        self.doc().bookmarks.set(decorations, cx);
    }
}

fn adjacent(rows: &BTreeSet<usize>, row: usize, back: bool) -> Option<usize> {
    if back {
        rows.range(..row).next_back().or_else(|| rows.last())
    } else {
        rows.range(row + 1..).next().or_else(|| rows.first())
    }
    .copied()
}
