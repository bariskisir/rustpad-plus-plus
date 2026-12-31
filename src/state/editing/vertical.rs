use super::*;
use crate::editor::rectangle;
use gpui_kit::component::input::{BufferPoint, RopeExt};
use movement::offset;

#[derive(Clone, Copy)]
pub struct Goal {
    x: Option<Pixels>,
    column: usize,
}

fn x_at(editor: &EditorState, index: usize) -> Option<Pixels> {
    Some(editor.range_to_bounds(&(index..index))?.left() - editor.text_bounds()?.left())
}

fn nearest(editor: &EditorState, row: Range<usize>, x: Pixels) -> Option<usize> {
    let text = editor.text();
    let mut left = row.start;
    let mut right = row.end;
    let mut low = x_at(editor, left)?;
    let mut high = x_at(editor, right)?;
    if high < low {
        return None;
    }
    while left < right {
        let mut middle = left + (right - left) / 2;
        while !text.is_char_boundary(middle) {
            middle -= 1;
        }
        if middle == left {
            break;
        }
        let at = x_at(editor, middle)?;
        if at <= x {
            left = middle;
            low = at;
        } else {
            right = middle;
            high = at;
        }
    }
    Some(if x - low < high - x { left } else { right })
}

fn at_column(editor: &EditorState, row: Range<usize>, column: usize, tabs: usize) -> usize {
    let mut at = row.start;
    let mut current = 0;
    for ch in editor.text().slice(row).chars() {
        let next = rectangle::next(current, ch, tabs);
        if next > column {
            if column - current >= next - column {
                at += ch.len_utf8();
            }
            break;
        }
        current = next;
        at += ch.len_utf8();
    }
    at
}

pub(super) fn step(
    editor: &EditorState,
    cursor: usize,
    down: bool,
    tabs: usize,
    preferred: Option<Goal>,
) -> (usize, Goal) {
    let text = editor.text();
    let point = text.offset_to_point(cursor);
    let map = editor.display_map();
    let row = map.buffer_pos_to_display_pos(BufferPoint::new(point.row, point.column)).row;
    let goal = preferred.unwrap_or_else(|| measure(editor, row, cursor, tabs));
    if !down && row == 0 {
        return (0, goal);
    }
    if down && row + 1 >= map.display_row_count() {
        return (text.len(), goal);
    }
    let target = if down { row + 1 } else { row - 1 };
    (at_row(editor, target, goal, tabs), goal)
}

fn measure(editor: &EditorState, row: usize, cursor: usize, tabs: usize) -> Goal {
    let start = offset(editor, row, 0).min(cursor);
    let column = editor.text().slice(start..cursor).chars().fold(0, |col, ch| rectangle::next(col, ch, tabs));
    Goal { x: x_at(editor, cursor), column }
}

fn at_row(editor: &EditorState, target: usize, goal: Goal, tabs: usize) -> usize {
    let text = editor.text();
    let map = editor.display_map();
    if target >= map.display_row_count() {
        return text.len();
    }
    let start = offset(editor, target, 0);
    let mut end = offset(editor, target, text.len());
    if end > start && target + 1 < map.display_row_count() && end == offset(editor, target + 1, 0) {
        end -= 1;
        while !text.is_char_boundary(end) {
            end -= 1;
        }
    }
    goal.x
        .and_then(|x| nearest(editor, start..end, x))
        .unwrap_or_else(|| at_column(editor, start..end, goal.column, tabs))
}

fn row_height(editor: &EditorState) -> f64 {
    f64::from(f32::from(editor.line_height().unwrap_or(px(18.))).max(1.))
}

fn viewport(editor: &EditorState) -> Range<usize> {
    let height = row_height(editor);
    let first = (-editor.scroll_y_f64() / height).round() as usize;
    let count = (f64::from(f32::from(editor.input_bounds().size.height)) / height).floor() as usize;
    first..first + count.max(1)
}

pub(super) fn page_size(editor: &EditorState) -> usize {
    viewport(editor).len().saturating_sub(1).max(1)
}

pub(super) fn page_target(editor: &EditorState, action: &str, row: usize, tabs: usize) -> Option<(usize, f64)> {
    let visible = viewport(editor);
    let top = visible.start;
    let bottom = visible.end - 1;
    let page = page_size(editor);
    let mut scroll = editor.scroll_y_f64();
    let target = if action == "MOVECARETINSIDEVIEW" {
        if visible.contains(&row) {
            return None;
        }
        row.clamp(top, bottom)
    } else {
        let down = action.ends_with("DOWN");
        let edge = if down { bottom } else { top };
        if action.starts_with("STUTTERED") && (if down { row < edge } else { row > edge }) {
            edge
        } else {
            let delta = page as f64 * row_height(editor);
            if down {
                scroll -= delta;
                row + page
            } else {
                scroll = (scroll + delta).min(0.);
                if row < page {
                    return Some((0, scroll));
                }
                row - page
            }
        }
    };
    let goal = measure(editor, row, editor.cursor(), tabs);
    Some((at_row(editor, target, goal, tabs), scroll))
}
