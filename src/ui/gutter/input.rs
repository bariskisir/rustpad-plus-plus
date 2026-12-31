use super::*;

pub(super) fn listen(
    pad: WeakEntity<Pad>,
    input: Entity<EditorState>,
    right: bool,
    width: Widths,
    area: Bounds<Pixels>,
    rows: Vec<Row>,
    w: &mut Window,
) {
    let rows = std::rc::Rc::new(rows);
    let visible = rows.clone();
    let target = pad.clone();
    let source = input.clone();
    w.on_mouse_event(move |event: &MouseDownEvent, phase, w, cx| {
        if phase != DispatchPhase::Capture || !area.contains(&event.position) {
            return;
        }
        let _ = target.update(cx, |pad, cx| {
            if !pad.dialog.is_empty()
                || !pad.menu.levels.is_empty()
                || pad.waiting
                || pad.visible_doc(right).is_none_or(|d| d.editor_in(right) != &source)
            {
                return;
            }
            let x = event.position.x - area.left();
            let symbol = width.numbers + width.symbols;
            let folder = symbol + width.changes;
            let row = visible.iter().find(|r| r.y <= event.position.y && r.bottom > event.position.y);
            if event.button == MouseButton::Right && x >= width.numbers && x < symbol {
                pad.switch_view(right, w, cx);
                pad.workspace.right_down = None;
                pad.status_menu("Bookmark", event.position, cx);
            } else if event.button == MouseButton::Left {
                pad.switch_view(right, w, cx);
                pad.focus(w, cx);
                if let Some(row) = row {
                    if x < width.numbers {
                        let anchor = if event.modifiers.shift {
                            source.read(cx).cursor_position().line as usize
                        } else {
                            row.line
                        };
                        pad.workspace.line_drag = Some((source.entity_id(), anchor));
                        select_lines(&source, anchor, row.line, cx);
                    } else if x < symbol && event.modifiers == Modifiers::default() {
                        pad.symbol_click(row.line, cx);
                    } else if x >= folder && x < folder + width.folds {
                        pad.fold_click(row.line, event.modifiers, cx);
                    }
                }
            } else {
                return;
            }
            w.prevent_default();
            cx.stop_propagation();
        });
    });
    let target = pad.clone();
    w.on_mouse_event(move |event: &MouseMoveEvent, phase, _, cx| {
        if phase != DispatchPhase::Capture || event.pressed_button != Some(MouseButton::Left) {
            return;
        }
        let _ = target.update(cx, |pad, cx| {
            if let Some((id, anchor)) = pad.workspace.line_drag
                && id == input.entity_id()
                && let Some(row) = rows.iter().find(|r| r.y <= event.position.y && r.bottom > event.position.y)
            {
                select_lines(&input, anchor, row.line, cx);
                cx.stop_propagation();
            }
        });
    });
    w.on_mouse_event(move |event: &MouseUpEvent, phase, _, cx| {
        if phase == DispatchPhase::Capture && event.button == MouseButton::Left {
            let _ = pad.update(cx, |pad, _| pad.workspace.line_drag = None);
        }
    });
}

fn select_lines(input: &Entity<EditorState>, anchor: usize, line: usize, cx: &mut App) {
    input.update(cx, |i, cx| {
        let text = i.text();
        let start = text.line_start_offset(line.min(anchor));
        let last = line.max(anchor) + 1;
        let end = if last >= text.lines_len() { text.len() } else { text.line_start_offset(last) };
        i.set_selected_range_with_direction(start..end, line < anchor, cx);
    })
}

impl Pad {
    pub(crate) fn symbol_click(&mut self, line: usize, cx: &mut Context<Self>) {
        let input = self.input();
        let state = input.read(cx);
        let hidden = self.doc().hidden.iter().copied().find(|fold| {
            (line == fold.start_line || line == fold.end_line) && state.display_map().is_folded_at(fold.start_line)
        });
        if let Some(hidden) = hidden {
            for editor in self.doc().editors() {
                editor.update(cx, |i, cx| {
                    i.set_folded(hidden.start_line, false, cx);
                    let mut ranges = i.fold_candidates().to_vec();
                    ranges.retain(|r| *r != hidden);
                    i.apply_highlighter_fold_candidates(ranges, cx)
                });
            }
            self.current().hidden.retain(|r| *r != hidden);
        } else {
            let text = state.text();
            let mut marks: std::collections::BTreeSet<_> =
                self.doc().bookmarks.get_ranges(cx).iter().map(|r| text.offset_to_point(r.start).row).collect();
            if !marks.insert(line) {
                marks.remove(&line);
            }
            self.set_bookmarks(marks, &state.value(), cx);
        }
        cx.notify();
    }

    pub(crate) fn fold_click(&self, line: usize, mods: Modifiers, cx: &mut Context<Self>) {
        self.input().update(cx, |i, cx| {
            let Some(parent) = i.fold_candidates().iter().find(|r| r.start_line == line).copied() else { return };
            if self.doc().hidden.contains(&parent) {
                return;
            }
            let collapse = !mods.shift && !i.display_map().is_folded_at(line);
            if mods.shift || mods.control || mods.platform {
                let children: Vec<_> = i
                    .fold_candidates()
                    .iter()
                    .filter(|r| {
                        r.start_line > line && r.end_line <= parent.end_line && !self.doc().hidden.contains(r)
                    })
                    .map(|r| r.start_line)
                    .collect();
                for child in children {
                    i.set_folded(child, collapse, cx);
                }
            }
            i.set_folded(line, collapse, cx);
            if collapse && i.display_map().is_buffer_line_hidden(i.cursor_position().line as usize) {
                let offset = i.text().line_end_offset(line);
                i.set_selected_range(offset..offset, cx);
            }
        });
    }
}
