mod target;
use super::*;

fn wheel_distance(event: &ScrollEvent) -> f32 {
    let delta = match event.delta {
        ScrollDelta::Lines(p) => p,
        ScrollDelta::Pixels(p) => point(f32::from(p.x), f32::from(p.y)),
    };
    if event.modifiers.shift && delta.y == 0. { delta.x } else { delta.y }
}

fn wheel_steps(delta: ScrollDelta, distance: f32, remainder: &mut f32) -> usize {
    if matches!(delta, ScrollDelta::Lines(_)) {
        *remainder = 0.;
        return 1;
    }
    if distance.signum() != remainder.signum() {
        *remainder = 0.;
    }
    *remainder += distance;
    let count = (remainder.abs() / 40.).min(10.) as usize;
    *remainder %= 40.;
    count
}

fn editor_buttons(pad: WeakEntity<Pad>, bounds: Bounds<Pixels>, right: bool, w: &mut Window) {
    let down = pad.clone();
    w.on_mouse_event(move |event: &MouseDownEvent, phase, w, cx| {
        if phase != DispatchPhase::Capture || !bounds.contains(&event.position) {
            return;
        }
        let _ = down.update(cx, |pad, cx| {
            pad.workspace.right_down = None;
            if event.button == MouseButton::Left && pad.workspace.right_active == right {
                pad.selection_mut().rectangle = None;
            }
            pad.workspace.additional_selection = None;
            let m = event.modifiers;
            let additional = event.button == MouseButton::Left
                && (m.control || m.platform)
                && !m.shift
                && !m.alt
                && pad.settings.enabled("CHECK_MULTISELECTION");
            if (!additional && event.button != MouseButton::Right)
                || pad.waiting
                || !pad.dialog.is_empty()
                || !pad.menu.levels.is_empty()
            {
                return;
            }
            let Some(doc) = pad.visible_doc(right) else { return };
            let input = doc.editor_in(right);
            let editor = input.read(cx);
            let area = editor.input_bounds();
            if !area.contains(&event.position)
                || event.position.x < area.left() + editor.text_origin_offset().unwrap_or_default()
            {
                return;
            }
            if additional {
                pad.begin_additional_selection(right, cx);
                return;
            }
            pad.workspace.right_down = Some((right, input.entity_id()));
            if pad.settings.enabled("CHECK_RIGHTCLICKKEEPSSELECTION") {
                pad.switch_view(right, w, cx);
                pad.focus(w, cx);
                w.prevent_default();
                cx.stop_propagation();
            }
        });
    });
    w.on_mouse_event(move |event: &MouseUpEvent, phase, w, cx| {
        if phase == DispatchPhase::Capture && event.button == MouseButton::Left {
            let _ = pad.update(cx, Pad::finish_additional_selection);
        }
        if phase != DispatchPhase::Capture || event.button != MouseButton::Right {
            return;
        }
        let _ = pad.update(cx, |pad, cx| {
            if pad.workspace.wheel_switch {
                pad.workspace.right_down = None;
                cx.stop_propagation();
                w.prevent_default();
                pad.finish_switch(!pad.waiting && pad.dialog.is_empty(), w, cx);
                return;
            }
            let Some((origin, id)) = pad.workspace.right_down else { return };
            if origin != right {
                return;
            }
            pad.workspace.right_down = None;
            if pad.settings.enabled("CHECK_RIGHTCLICKKEEPSSELECTION")
                && bounds.contains(&event.position)
                && !pad.waiting
                && pad.dialog.is_empty()
                && pad.menu.levels.is_empty()
                && pad.input().entity_id() == id
            {
                cx.stop_propagation();
                w.prevent_default();
                let menu = editor::context_menu(&pad.settings.context, pad.settings.locale());
                let position = event.position;
                w.defer(cx, move |w, cx| menu.show(position, w, cx));
            }
        });
    });
}

impl Pad {
    pub(super) fn wheel_layer(&self, editor: bool, right: bool, cx: &mut Context<Self>) -> impl IntoElement {
        let pad = cx.weak_entity();
        canvas(
            |_, _, _| (),
            move |bounds, (), w, _| {
                if editor {
                    let target = pad.clone();
                    w.on_mouse_event(move |event: &MouseDownEvent, phase, w, cx| {
                        if phase == DispatchPhase::Capture
                            && event.button == MouseButton::Left
                            && event.click_count == 2
                            && event.modifiers == Modifiers::default()
                            && bounds.contains(&event.position)
                        {
                            let _ = target.update(cx, |pad, cx| {
                                if pad.follow_link(right, event.position, w, cx) {
                                    w.prevent_default();
                                    cx.stop_propagation();
                                }
                            });
                        }
                    });
                    let target = pad.clone();
                    w.on_mouse_event(move |event: &PinchEvent, phase, w, cx| {
                        if phase != DispatchPhase::Capture || !bounds.contains(&event.position) {
                            return;
                        }
                        let _ = target.update(cx, |pad, cx| {
                            if pad.waiting
                                || !pad.dialog.is_empty()
                                || !pad.menu.levels.is_empty()
                                || !pad.workspace.switching.is_empty()
                            {
                                return;
                            }
                            let right = pad.wheel_target(right, w, cx);
                            let index = usize::from(right);
                            let change = event.delta * 16.;
                            let residual = &mut pad.pinch[index];
                            if event.phase == TouchPhase::Started || residual.signum() != change.signum() {
                                *residual = 0.;
                            }
                            *residual += change;
                            let count = residual.abs().min(12.) as usize;
                            *residual %= 1.;
                            for _ in 0..count {
                                pad.change_zoom(
                                    if change > 0. { "VIEW_ZOOMIN" } else { "VIEW_ZOOMOUT" },
                                    right,
                                    cx,
                                );
                            }
                            cx.stop_propagation();
                            w.prevent_default();
                        });
                    });
                    editor_buttons(pad.clone(), bounds, right, w);
                }
                w.on_mouse_event(move |event: &ScrollEvent, phase, w, cx| {
                    if phase == DispatchPhase::Capture && bounds.contains(&event.position) {
                        let _ = pad.update(cx, |pad, cx| pad.wheel(event, editor, right, w, cx));
                    }
                });
            },
        )
        .absolute()
        .inset_0()
    }

    pub(super) fn wheel(
        &mut self,
        event: &ScrollEvent,
        editor: bool,
        right: bool,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let m = event.modifiers;
        let ctrl = m.control || m.platform;
        let distance = wheel_distance(event);
        if self.waiting || !self.dialog.is_empty() || !self.menu.levels.is_empty() {
            return;
        }
        let mouse = self.workspace.right_down.is_some();
        if !self.workspace.switching.is_empty() && !mouse {
            return;
        }
        let hovered = right;
        let right = if editor { self.wheel_target(hovered, w, cx) } else { hovered };
        if !mouse && !ctrl && !m.shift && hovered != right {
            self.redirect_scroll(event, w, cx);
            return;
        }
        if distance == 0. {
            return;
        }
        if !mouse && !ctrl && !m.shift {
            if editor
                || self.settings.enabled("CHECK_TAB_MULTILINE")
                || self.settings.enabled("CHECK_TAB_VERTICAL")
            {
                return;
            }
            let scroll = &self.workspace.tab_scroll[usize::from(right)];
            let mut offset = scroll.offset();
            let amount = match event.delta {
                ScrollDelta::Lines(_) => distance.signum() * 113.,
                ScrollDelta::Pixels(_) => distance,
            };
            offset.x = (offset.x + px(amount)).clamp(-scroll.max_offset().x, px(0.));
            scroll.set_offset(offset);
            cx.stop_propagation();
            cx.notify();
            return;
        }
        cx.stop_propagation();
        w.prevent_default();
        if editor && m.shift && !mouse {
            self.horizontal_wheel(event, distance, right, w, cx);
            return;
        }
        let index = if !editor || mouse { 2 } else { usize::from(right) };
        for _ in 0..wheel_steps(event.delta, distance, &mut self.wheel_pixels[index]) {
            if mouse && (self.docs.len() > 1 || self.workspace.second.is_some()) {
                self.workspace.wheel_switch = true;
                self.cycle_tabs(distance < 0., w, cx);
            } else if mouse {
                return;
            } else if editor {
                self.change_zoom(if distance > 0. { "VIEW_ZOOMIN" } else { "VIEW_ZOOMOUT" }, right, cx)
            } else {
                self.switch_view(right, w, cx);
                self.tab_wheel(ctrl, m.shift, distance < 0., w, cx)
            }
        }
    }
    fn tab_wheel(&mut self, ctrl: bool, shift: bool, forward: bool, w: &mut Window, cx: &mut Context<Self>) {
        let command = match (ctrl, shift, forward) {
            (true, true, true) => "VIEW_TAB_END",
            (true, true, false) => "VIEW_TAB_START",
            (false, true, _) if !self.settings.enabled("CHECK_LOCK") => {
                if forward {
                    "VIEW_TAB_MOVEFORWARD"
                } else {
                    "VIEW_TAB_MOVEBACKWARD"
                }
            }
            (false, true, true) if self.view_tabs(self.workspace.right_active).last() == Some(&self.active) => {
                return;
            }
            (false, true, false) if self.view_tabs(self.workspace.right_active).first() == Some(&self.active) => {
                return;
            }
            (_, _, true) => "VIEW_TAB_NEXT",
            (_, _, false) => "VIEW_TAB_PREV",
        };
        self.dispatch(command, w, cx)
    }
}
