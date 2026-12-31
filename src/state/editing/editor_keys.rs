use super::*;
use gpui_kit::{
    base::actions,
    component::input::{self, RopeExt},
};

impl Pad {
    pub fn editor_key(&mut self, id: &str, w: &mut Window, cx: &mut Context<Self>) {
        if let Some((_, link, _)) = crate::state::mapper::editor::COMMANDS.iter().find(|(name, _, _)| *name == id)
            && !link.is_empty()
        {
            return self.dispatch(link, w, cx);
        }
        let action = id.trim_start_matches("SCI_");
        if self.indent_key(id, w, cx) || self.move_multiple(action, cx) {
            return;
        }
        let input = self.input();
        let state = input.read(cx);
        let range = state.selected_range();
        let cursor = state.cursor();
        let text = state.text();
        if self.doc().locked()
            && matches!(
                action,
                "NEWLINE"
                    | "TAB"
                    | "BACKTAB"
                    | "DELETEBACK"
                    | "DELETEBACKNOTLINE"
                    | "DELWORDLEFT"
                    | "DELWORDRIGHT"
            )
        {
            return;
        }
        let native: Option<Box<dyn Action>> = match action {
            "LINEDOWN" => Some(Box::new(input::MoveDown)),
            "LINEUP" => Some(Box::new(input::MoveUp)),
            "CHARLEFT" => Some(Box::new(input::MoveLeft)),
            "CHARRIGHT" => Some(Box::new(input::MoveRight)),
            "LINEDOWNEXTEND" => Some(Box::new(actions::SelectDown)),
            "LINEUPEXTEND" => Some(Box::new(actions::SelectUp)),
            "CHARLEFTEXTEND" => Some(Box::new(actions::SelectLeft)),
            "CHARRIGHTEXTEND" => Some(Box::new(actions::SelectRight)),
            "NEWLINE" => Some(Box::new(input::Enter { secondary: false, shift: false })),
            "TAB" => Some(Box::new(input::IndentInline)),
            "BACKTAB" => Some(Box::new(input::OutdentInline)),
            "DELETEBACK" => Some(Box::new(input::Backspace)),
            "DELETEBACKNOTLINE"
                if !range.is_empty() || cursor != text.line_start_offset(text.offset_to_point(cursor).row) =>
            {
                Some(Box::new(input::Backspace))
            }
            "DELWORDLEFT" => Some(Box::new(input::DeleteToPreviousWordStart)),
            "DELWORDRIGHT" => Some(Box::new(input::DeleteToNextWordEnd)),
            _ => None,
        };
        if let Some(native) = native {
            self.focus(w, cx);
            w.dispatch_action(native, cx);
            return;
        }
        match action {
            "CLEARALL" => self.replace(0..text.len(), String::new(), false, w, cx),
            "FORMFEED" => self.replace(range, "\x0c".into(), false, w, cx),
            "LINESJOIN" => self.edit("JOIN_LINES", w, cx),
            "HOMERECTEXTEND" => self.column_select("HOME", cx),
            "CANCEL" => {
                self.collapse_selections(cx);
                w.dispatch_action(Box::new(input::Escape), cx)
            }
            "SCROLLCARET" => self.reveal_caret(cx),
            "SWAPMAINANCHORCARET" => self.change_main_selection(false, cx),
            "ROTATESELECTION" => self.change_main_selection(true, cx),
            _ => self.editor_move(action, cx),
        }
    }
}
