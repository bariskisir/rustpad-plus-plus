use super::*;
impl Pad {
    pub fn resize_split(&mut self, value: usize, cx: &mut Context<Self>) {
        let percent = value.clamp(1, 99);
        if self.settings.number("split_percent", 50) != percent {
            self.settings.values.insert("split_percent".into(), percent.to_string());
            cx.notify();
        }
    }
    pub fn rotate_split(&mut self, clockwise: bool, cx: &mut Context<Self>) {
        let rotation = (self.settings.number("split_rotation", 0) % 4 + if clockwise { 1 } else { 3 }) % 4;
        self.settings.values.insert("split_rotation".into(), rotation.to_string());
        cx.notify();
    }

    pub(super) fn make_editor(
        &self,
        language: &str,
        saved: SharedString,
        wrap: bool,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) -> Entity<EditorState> {
        let s = &self.settings;
        let large = s.large(saved.len());
        cx.new(|cx| {
            EditorState::new(w, cx)
                .language(if large { "plain".into() } else { catalog::syntax(language) })
                .line_number(false)
                .show_whitespaces(s.enabled("VIEW_TAB_SPACE"))
                .folding(!large && !s.enabled("RADIO_FOLDMARGENONE"))
                .indent_guides(s.indent)
                .smart_indent(!s.enabled("RADIO_AUTOINDENT_NONE") && !s.enabled("RADIO_AUTOINDENT_BASIC"))
                .auto_close(false)
                .scroll_beyond_last_line(s.enabled("CHECK_SCROLLBEYONDLASTLINE").then_some(20))
                .soft_wrap(wrap)
                .wrapping_indent(s.wrap_indent())
                .gutter_decorations_width(px(0.))
                .tab_size(s.tab_size(language))
                .searchable(false)
                .default_value(saved)
        })
    }
    pub(super) fn attach_editor(
        &self,
        id: usize,
        input: &Entity<EditorState>,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        cx.subscribe_in(
            input,
            w,
            move |pad, editor, event: &gpui_kit::component::input::InputEditsEvent, w, cx| {
                pad.track_edits(id, editor, event, w, cx);
            },
        )
        .detach();
        cx.subscribe_in(input, w, move |this, editor, event: &InputEvent, w, cx| {
            if let Some(idx) = this.docs.iter().position(|d| d.id == id) {
                if matches!(event, InputEvent::Change) {
                    this.mirror_change(id, editor, None, w, cx);
                    this.update_draft_name(idx, cx);
                    this.smart.revision += 1;
                    this.recovery.changed = true;
                    let doc = &mut this.docs[idx];
                    let state = editor.read(cx);
                    if let Some(selection) = doc.selection_for_mut(editor)
                        && selection.snapshot.as_ref().is_some_and(|snapshot| snapshot != state.text())
                    {
                        selection.clear();
                    }
                    doc.dirty = state.value() != doc.saved;
                    if this.active == idx && this.input() == *editor {
                        this.autocomplete(w, cx)
                    }
                }
                if matches!(event, InputEvent::Focus) && editor.read(cx).focus_handle(cx).is_focused(w) {
                    let d = &this.docs[idx];
                    let right = if d.input == *editor { d.right } else { !d.right };
                    if this.active != idx || this.workspace.right_active != right {
                        this.activate_view(idx, right)
                    }
                }
                cx.notify();
            }
        })
        .detach();
        cx.observe(input, move |pad, editor, cx| {
            if let Some(doc) = pad.docs.iter_mut().find(|d| d.id == id)
                && let Some(selection) = doc.selection_for_mut(&editor)
                && selection.snapshot.as_ref() == Some(editor.read(cx).text())
                && selection.ranges.first().is_some_and(|r| *r != editor.read(cx).selected_range())
            {
                selection.clear();
            }
            cx.notify()
        })
        .detach();
    }
    pub(super) fn create_mirror(&mut self, idx: usize, w: &mut Window, cx: &mut Context<Self>) {
        let d = &self.docs[idx];
        let source = d.input.read(cx);
        let active = source.selected_range();
        let reversed = source.is_selection_reversed();
        let selection = d.selection.clone();
        let offset = source.scroll_offset();
        let input = self.make_editor(&d.language, source.value(), d.wrap, w, cx);
        self.attach_editor(d.id, &input, w, cx);
        let (smart, decorations, incremental, marks, bookmarks) = input.update(cx, |i, cx| {
            i.set_selected_range_with_direction(active, reversed, cx);
            selection.restore(i, cx);
            i.set_scroll_offset(offset, cx);
            (
                i.create_decorations_collection(vec![], cx),
                links::Decorations::new(i, cx),
                i.create_decorations_collection(vec![], cx),
                (0..6).map(|_| i.create_decorations_collection(vec![], cx)).collect(),
                i.create_gutter_decorations_collection(vec![], cx),
            )
        });
        self.serial += 1;
        self.docs[idx].mirror =
            Some(Mirror { id: self.serial, selection, input, smart, decorations, incremental, marks, bookmarks });
        for (index, collection) in self.docs[idx].marks.iter().enumerate() {
            self.mark(index, collection.get_ranges(cx), cx);
        }
        let doc = &self.docs[idx];
        let value = doc.input.read(cx).value();
        let rows = doc
            .bookmarks
            .get_ranges(cx)
            .into_iter()
            .map(|r| crate::editor::lines::number(&value, r.start))
            .collect();
        self.set_bookmarks(rows, &value, cx);
    }
    pub(in crate::state) fn mirror_change(
        &mut self,
        id: usize,
        source: &Entity<EditorState>,
        edits: Option<&edits::EditMap>,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(document) = self.docs.iter_mut().find(|d| d.id == id) else { return };
        let Some(mirror) = document.mirror.as_ref().map(|m| &m.input) else { return };
        if source != mirror && source != &document.input {
            return;
        }
        let target = if source == mirror { &document.input } else { mirror }.clone();
        let value = source.read(cx).value();
        let old = target.read(cx).value();
        if value != old {
            self.recovery.changed = true;
            document.dirty = document.saved != value;
            let extra = document.format.eol.len().saturating_sub(1);
            let Some(set) = document.selection_for_mut(&target) else { return };
            target.update(cx, |input, cx| {
                let prefix = old.bytes().zip(value.bytes()).take_while(|(a, b)| a == b).count();
                let start = old.floor_char_boundary(prefix);
                let suffix = old[start..]
                    .bytes()
                    .rev()
                    .zip(value[start..].bytes().rev())
                    .take_while(|(a, b)| a == b)
                    .count();
                let end = old.ceil_char_boundary(old.len() - suffix);
                let next = value.len() - (old.len() - end);
                let exact = edits.filter(|map| map.matches(&old, &value));
                let shift = |pos: usize| {
                    if let Some(map) = exact {
                        return map.shift(pos);
                    }
                    if pos <= start {
                        pos
                    } else if pos >= end {
                        next + (pos - end)
                    } else {
                        next
                    }
                };
                let selection = input.selected_range();
                let reversed = input.cursor() == selection.start;
                let offset = input.scroll_offset();
                input.set_selected_range(start..end, cx);
                input.replace(value[start..next].to_owned(), w, cx);
                input.set_selected_range_with_direction(
                    shift(selection.start)..shift(selection.end),
                    reversed,
                    cx,
                );
                set.shift(input, shift, extra, cx);
                input.set_scroll_offset(offset, cx)
            })
        }
    }
}
