use super::*;
use crate::foundation::clipboard;

impl Pad {
    pub(crate) fn paste_formatted(
        &mut self,
        read: impl FnOnce() -> Option<Vec<u8>> + Send + 'static,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.doc().locked() {
            return;
        }
        let input = self.input();
        let editor = input.read(cx);
        let primary = editor.selected_range();
        let snapshot = editor.text().clone();
        let reversed = editor.is_selection_reversed();
        let ranges = self.selection().ranges.clone();
        let revision = self.smart.revision;
        self.workspace.paste_request = self.workspace.paste_request.wrapping_add(1);
        let request = self.workspace.paste_request;
        self.work(
            w,
            cx,
            move || Ok(read().and_then(|data| clipboard::content(&data))),
            move |pad, result, w, cx| {
                if let Some(value) = result
                    && pad.workspace.paste_request == request
                    && !pad.docs.is_empty()
                    && pad.input() == input
                    && !pad.doc().locked()
                    && pad.dialog.is_empty()
                    && pad.smart.revision == revision
                    && input.read(cx).text() == &snapshot
                    && input.read(cx).selected_range() == primary
                    && input.read(cx).is_selection_reversed() == reversed
                    && pad.selection().ranges == ranges
                {
                    pad.selection_mut().clear();
                    pad.replace(primary, value, false, w, cx);
                    pad.reveal_caret(cx);
                }
            },
        );
    }
}
