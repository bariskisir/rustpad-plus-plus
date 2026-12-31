use super::*;
use crate::editor::word;
use gpui_kit::component::input::{BufferPoint, DisplayPoint, RopeExt};

pub(super) fn offset(editor: &EditorState, row: usize, col: usize) -> usize {
    let map = editor.display_map();
    let pos =
        map.display_pos_to_buffer_pos(DisplayPoint::new(row.min(map.display_row_count().saturating_sub(1)), 0));
    let text = editor.text();
    let line = pos.line.min(text.lines_len().saturating_sub(1));
    let start = text.line_start_offset(line);
    let end = text.line_end_offset(line);
    let mut at = (start + pos.col + col).min(end);
    if row + 1 < map.display_row_count() {
        let next = map.display_pos_to_buffer_pos(DisplayPoint::new(row + 1, 0));
        if next.line == line {
            at = at.min(start + next.col)
        }
    }
    while !text.is_char_boundary(at) {
        at -= 1
    }
    at
}

fn line_edge(editor: &EditorState, action: &str, row: usize, cursor: usize) -> usize {
    let text = editor.text();
    let line = text.offset_to_point(cursor).row;
    let home = action.contains("HOME");
    let physical = if home { text.line_start_offset(line) } else { text.line_end_offset(line) };
    let mut target = if action.ends_with("DISPLAY") || action.ends_with("WRAP") {
        let edge = if home { offset(editor, row, 0) } else { offset(editor, row, text.len()) };
        if action.ends_with("WRAP") && cursor == edge { physical } else { edge }
    } else {
        physical
    };
    if action.starts_with("VC") {
        target = target.clamp(text.line_start_offset(line), text.line_end_offset(line));
        let indent =
            text.slice(target..text.line_end_offset(line)).chars().take_while(|c| matches!(c, ' ' | '\t')).count();
        if cursor != target + indent {
            target += indent
        }
    }
    target
}

fn merge_ranges(mut moves: Vec<(usize, Range<usize>, bool)>) -> Vec<(Range<usize>, bool)> {
    moves.sort_unstable_by_key(|(_, range, _)| range.start);
    let mut merged: Vec<(usize, Range<usize>, bool)> = Vec::with_capacity(moves.len());
    for (index, range, reversed) in moves {
        if let Some((order, last, direction)) = merged.last_mut()
            && range.start <= last.end
        {
            last.end = last.end.max(range.end);
            if index < *order {
                *order = index;
                *direction = reversed;
            }
        } else {
            merged.push((index, range, reversed));
        }
    }
    merged.sort_unstable_by_key(|m| m.0);
    merged.into_iter().map(|(_, range, reversed)| (range, reversed)).collect()
}

fn horizontal_target(editor: &EditorState, action: &str, cursor: usize, extra: &str) -> usize {
    let text = editor.text();
    match action {
        "CHARLEFT" => text.chars_at(cursor).reversed().next().map_or(cursor, |ch| cursor - ch.len_utf8()),
        "CHARRIGHT" => text.chars_at(cursor).next().map_or(cursor, |ch| cursor + ch.len_utf8()),
        _ if action.starts_with("WORD") => word::navigate(text, cursor, action, extra),
        _ => {
            let point = text.offset_to_point(cursor);
            let pos = editor.display_map().buffer_pos_to_display_pos(BufferPoint::new(point.row, point.column));
            line_edge(editor, action, pos.row, cursor)
        }
    }
}

impl Pad {
    pub(crate) fn multi_arrow(&self, command: &str) -> bool {
        self.selection().ranges.len() > 1
            && matches!(
                command.strip_suffix("EXTEND").unwrap_or(command),
                "SCI_CHARLEFT" | "SCI_CHARRIGHT" | "SCI_LINEUP" | "SCI_LINEDOWN"
            )
    }

    pub(super) fn move_multiple(&mut self, command: &str, cx: &mut Context<Self>) -> bool {
        let selection = self.selection();
        if selection.ranges.len() < 2 || !self.settings.enabled("CHECK_MULTISELECTION") {
            return false;
        }
        let extend = command.ends_with("EXTEND");
        let action = command.strip_suffix("EXTEND").unwrap_or(command);
        let vertical = matches!(action, "LINEUP" | "LINEDOWN");
        if command == "HOMERECTEXTEND"
            || !(vertical
                || action.starts_with("WORD")
                || action.starts_with("CHAR")
                || action.contains("HOME")
                || action.starts_with("LINEEND"))
        {
            return false;
        }
        let input = self.input();
        let editor = input.read(cx);
        if selection.ranges.first() != Some(&editor.selected_range())
            || selection.snapshot.as_ref() != Some(editor.text())
        {
            return false;
        }
        let extra = self.word_characters();
        let mut preferred = None;
        let tabs = self.tab_width().max(1);
        let mut moves = Vec::with_capacity(selection.ranges.len());
        for (index, range) in selection.ranges.iter().enumerate() {
            let reversed = if index == 0 { editor.is_selection_reversed() } else { selection.is_reversed(range) };
            let (anchor, cursor) = if reversed { (range.end, range.start) } else { (range.start, range.end) };
            let target = if vertical {
                let goal = if index == 0 { selection.vertical } else { None };
                let (target, goal) = vertical::step(editor, cursor, action == "LINEDOWN", tabs, goal);
                if index == 0 {
                    preferred = Some(goal);
                }
                target
            } else if !extend && !range.is_empty() && action.starts_with("CHAR") {
                if action == "CHARLEFT" { range.start } else { range.end }
            } else {
                horizontal_target(editor, action, cursor, extra)
            };
            let anchor = if extend { anchor } else { target };
            moves.push((index, anchor.min(target)..anchor.max(target), target < anchor));
        }
        self.selection_mut().rectangle = None;
        self.select_directed(merge_ranges(moves), cx);
        self.selection_mut().vertical = preferred;
        self.reveal_caret(cx);
        true
    }

    fn word_characters(&self) -> &str {
        self.settings
            .values
            .get("WORDCHAR_CUSTOM_EDIT")
            .filter(|_| self.settings.enabled("RADIO_WORDCHAR_CUSTOM"))
            .map_or("", String::as_str)
    }

    pub(super) fn reveal_caret(&self, cx: &mut Context<Self>) {
        self.input().update(cx, |editor, cx| {
            let (Some(bounds), Some(height)) = (editor.text_bounds(), editor.line_height()) else { return };
            let cursor = editor.cursor();
            let point = editor.text().offset_to_point(cursor);
            let pos = editor.display_map().buffer_pos_to_display_pos(BufferPoint::new(point.row, point.column));
            let height = f64::from(f32::from(height));
            let page = f64::from(f32::from(bounds.size.height)).max(height);
            let top = pos.row as f64 * height;
            let y = editor.scroll_y_f64().clamp(-top, page - height - top);
            if let Some(caret) = editor.range_to_bounds(&(cursor..cursor)) {
                let mut offset = editor.scroll_offset();
                let x = caret.left() - bounds.left();
                let width = (bounds.size.width - px(2.)).max(px(0.));
                offset.x = offset.x.clamp(-x, width - x).min(px(0.));
                editor.set_scroll_offset(offset, cx);
            }
            editor.set_scroll_y_f64(y, cx);
        });
    }

    pub(super) fn editor_move(&self, action: &str, cx: &mut Context<Self>) {
        let extend = action.ends_with("EXTEND");
        let action = action.strip_suffix("EXTEND").unwrap_or(action);
        let extra = self.word_characters();
        let tabs = self.tab_width().max(1);
        self.input().update(cx, |editor, cx| {
            let text = editor.text();
            let cursor = editor.cursor();
            let selection = editor.selected_range();
            let point = text.offset_to_point(cursor);
            let pos = editor.display_map().buffer_pos_to_display_pos(BufferPoint::new(point.row, point.column));
            let mut scroll = None;
            let target = match action {
                "DOCUMENTSTART" => 0,
                "DOCUMENTEND" => text.len(),
                _ if action == "MOVECARETINSIDEVIEW" || action.contains("PAGE") => {
                    let Some((at, y)) = vertical::page_target(editor, action, pos.row, tabs) else { return };
                    scroll = Some(y);
                    at
                }
                _ if action.starts_with("WORD") => word::navigate(text, cursor, action, extra),
                _ if action.contains("HOME") || action.starts_with("LINEEND") => {
                    line_edge(editor, action, pos.row, cursor)
                }
                _ => return,
            };
            let anchor = if !extend {
                target
            } else if selection.start == cursor {
                selection.end
            } else {
                selection.start
            };
            editor.set_selected_range_with_direction(anchor.min(target)..anchor.max(target), target < anchor, cx);
            if let Some(y) = scroll {
                editor.set_scroll_y_f64(y, cx);
            }
        });
    }
}
