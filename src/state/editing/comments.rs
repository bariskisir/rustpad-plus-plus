use super::*;
use crate::editor::comments::{Action, Edit};
use gpui_kit::component::input::RopeExt;

impl Pad {
    fn comment_language(&self) -> catalog::Language {
        let id = &self.doc().language;
        self.workspace
            .languages
            .get(id)
            .map_or_else(|| catalog::language(id).clone(), crate::foundation::udl::Language::comments)
    }

    pub(super) fn comment(&mut self, action: Action, w: &mut Window, cx: &mut Context<Self>) {
        if self.doc().locked() {
            return;
        }
        let lang = self.comment_language();
        let input = self.input();
        let editor = input.read(cx);
        let primary = editor.selected_range();
        let reversed = editor.is_selection_reversed();
        let text = editor.text();
        let scope = if action.searches_document(&lang) {
            0..text.len()
        } else {
            let start = text.line_start_offset(text.offset_to_point(primary.start).row);
            let end = text.line_end_offset(text.offset_to_point(primary.end).row);
            start..end
        };
        let offset = scope.start;
        let selection = primary.start - offset..primary.end - offset;
        self.workspace.line_request = self.workspace.line_request.wrapping_add(1);
        if scope.len() < 65536 {
            if let Some(edit) = action.apply(&text.slice(scope).to_string(), selection, &lang) {
                self.apply_comment(edit, offset, reversed, w, cx);
            }
            return;
        }
        let request = self.workspace.line_request;
        let revision = self.smart.revision;
        let snapshot = text.clone();
        let ranges = self.selection().ranges.clone();
        self.work(
            w,
            cx,
            move || {
                let edit = action.apply(&snapshot.slice(scope).to_string(), selection, &lang);
                Ok((edit, snapshot, lang))
            },
            move |pad, (edit, snapshot, lang), w, cx| {
                if let Some(edit) = edit
                    && pad.workspace.line_request == request
                    && !pad.docs.is_empty()
                    && pad.input() == input
                    && !pad.doc().locked()
                    && pad.dialog.is_empty()
                    && pad.smart.revision == revision
                    && input.read(cx).text() == &snapshot
                    && input.read(cx).selected_range() == primary
                    && input.read(cx).is_selection_reversed() == reversed
                    && pad.selection().ranges == ranges
                    && pad.comment_language() == lang
                {
                    pad.apply_comment(edit, offset, reversed, w, cx);
                }
            },
        );
    }

    fn apply_comment(
        &mut self,
        edit: Edit,
        offset: usize,
        reversed: bool,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let map = documents::EditMap::within(offset, edit.changes);
        let range = offset + edit.range.start..offset + edit.range.end;
        let selected = offset + edit.selected.start..offset + edit.selected.end;
        self.selection_mut().clear();
        self.replace_mapped(range, edit.value, false, Some(&map), w, cx);
        self.input().update(cx, |editor, cx| {
            editor.set_selected_range_with_direction(selected, reversed, cx);
        });
        self.reveal_caret(cx);
    }
}
