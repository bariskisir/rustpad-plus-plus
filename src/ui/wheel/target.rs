use super::*;

impl Pad {
    pub(super) fn wheel_target(&self, hovered: bool, w: &Window, cx: &App) -> bool {
        let active = self.workspace.right_active;
        if hovered != active
            && self.settings.enabled("CHECK_DISABLEADVANCEDSCROLL")
            && self.input().read(cx).focus_handle(cx).is_focused(w)
        {
            active
        } else {
            hovered
        }
    }

    pub(super) fn redirect_scroll(&self, event: &ScrollEvent, w: &mut Window, cx: &mut Context<Self>) {
        self.input().update(cx, |editor, cx| {
            let delta = event.delta.pixel_delta(editor.line_height().unwrap_or_else(|| w.line_height()));
            let dy = f64::from(f32::from(delta.y));
            if delta.x == px(0.) {
                editor.scroll_by_y_f64(dy, cx);
            } else {
                let mut offset = editor.scroll_offset();
                let y = editor.scroll_y_f64() + dy;
                offset.x += delta.x;
                editor.set_scroll_offset(offset, cx);
                editor.set_scroll_y_f64(y, cx);
            }
        });
        cx.stop_propagation();
        w.prevent_default();
    }

    pub(super) fn horizontal_wheel(
        &self,
        event: &ScrollEvent,
        distance: f32,
        right: bool,
        w: &Window,
        cx: &mut Context<Self>,
    ) {
        let Some(doc) = self.visible_doc(right) else { return };
        let amount = match event.delta {
            ScrollDelta::Lines(_) => {
                let (family, size) = self.document_font(doc, right);
                edges::cell_width(family, size, w) * (distance.signum() * 3.)
            }
            ScrollDelta::Pixels(_) => px(distance),
        };
        doc.editor_in(right).update(cx, |editor, cx| {
            let mut offset = editor.scroll_offset();
            let y = editor.scroll_y_f64();
            offset.x = (offset.x + amount).min(px(0.));
            editor.set_scroll_offset(offset, cx);
            editor.set_scroll_y_f64(y, cx);
        });
    }
}
