use super::*;
use crate::{
    foundation::catalog,
    state::dock::{MAP, STEP},
};

impl Pad {
    fn dock_label(&self, id: &str) -> String {
        self.settings.tr(catalog::command(id).map_or(id, |item| item.label.as_str())).to_owned()
    }

    pub(super) fn right_dock(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let dock = &self.workspace.dock;
        let active = dock.active;
        let both = dock.tabs.len() > 1;
        let width = if active == MAP && !both { 165. } else { 222. };
        let header = div()
            .flex()
            .items_center()
            .justify_between()
            .bg(self.bg())
            .h(px(24.))
            .px(px(6.))
            .child(div().truncate().child(self.dock_label(active)))
            .child(
                div()
                    .id("close-right")
                    .px(px(6.))
                    .hover(|s| s.bg(rgb(0xeb7165)))
                    .child("×")
                    .on_click(cx.listener(move |pad, _, w, cx| pad.dock_panel(active, w, cx))),
            );
        div()
            .flex()
            .flex_col()
            .flex_shrink_0()
            .w(px(width))
            .h_full()
            .border_l_1()
            .border_color(self.edge())
            .bg(self.paper())
            .child(header)
            .child(if active == MAP {
                self.document_map(cx).into_any_element()
            } else {
                self.outline_panel(cx).into_any_element()
            })
            .when(both, |parent| {
                let mut tabs = div().flex().w_full().h(px(25.)).bg(self.bg());
                for (index, &id) in dock.tabs.iter().enumerate() {
                    let hover = self.hover();
                    tabs = tabs.child(
                        div()
                            .id(("dock-tab", index))
                            .px(px(5.))
                            .flex_1()
                            .truncate()
                            .text_size(px(12.))
                            .when(id == active, |d| d.bg(self.paper()))
                            .when(id != active, |d| d.hover(move |s| s.bg(hover)))
                            .child(self.dock_label(id))
                            .on_click(cx.listener(move |pad, _, w, cx| {
                                if pad.workspace.dock.active != id {
                                    pad.dock_panel(id, w, cx)
                                }
                            })),
                    );
                }
                parent.child(tabs)
            })
    }

    fn miniature_view(
        &self,
        field: &Entity<gpui_kit::component::input::EditorState>,
        width: Pixels,
    ) -> impl IntoElement {
        div().absolute().top_0().left_0().w(width).bottom(px(-12.)).child(
            Editor::new(field)
                .xsmall()
                .appearance(false)
                .bordered(false)
                .readonly(true)
                .font_family(self.settings.font_family().to_owned())
                .text_color(self.settings.color("foreground").map_or(self.ink(), |v| rgb(v).into()))
                .text_size(px(4.))
                .line_height(px(STEP))
                .p_0()
                .size_full(),
        )
    }

    pub(super) fn tab_snapshot(&self) -> Option<AnyElement> {
        let snapshot = self.workspace.dock.snapshot.as_ref()?;
        let area = snapshot.area;
        Some(
            div()
                .absolute()
                .left(area.left())
                .top(area.top())
                .w(area.size.width)
                .h(area.size.height)
                .overflow_hidden()
                .border_1()
                .border_color(self.edge())
                .shadow_md()
                .bg(self.settings.color("background").map_or(self.paper(), |v| rgb(v).into()))
                .child(self.miniature_view(&snapshot.field, area.size.width + px(18.)))
                .child(div().absolute().inset_0().occlude())
                .into_any_element(),
        )
    }

    fn document_map(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let map = &self.workspace.dock.map;
        let bounds = map.bounds.clone();
        let mut body = div()
            .relative()
            .flex_1()
            .min_h_0()
            .w_full()
            .overflow_hidden()
            .bg(self.settings.color("background").map_or(self.paper(), |v| rgb(v).into()));
        if let Some(field) = &map.field {
            body = body.child(self.miniature_view(field, px(420.)));
        }
        let marker = self.settings.color("widget_49_fgColor").map_or(rgb(0xff8000), rgb);
        let frost = self.settings.color("widget_49_bgColor").map_or(self.paper(), |v| rgb(v).into());
        let mut layer = div()
            .id("map-scroll")
            .absolute()
            .inset_0()
            .occlude()
            .bg(frost.opacity(0.18))
            .child(
                div().absolute().top(px(map.top)).h(px(map.height)).w_full().bg(Hsla::from(marker).opacity(0.38)),
            )
            .child(
                canvas(
                    |_, _, _| (),
                    move |area, (), w, _| {
                        if bounds.replace(area) != area {
                            w.on_next_frame(|w, _| w.refresh());
                        }
                    },
                )
                .absolute()
                .inset_0(),
            )
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|pad, event: &MouseDownEvent, w, cx| {
                    pad.map_point(event.position.y, w, cx);
                    cx.stop_propagation();
                }),
            )
            .on_mouse_move(cx.listener(|pad, event: &MouseMoveEvent, w, cx| {
                if event.pressed_button == Some(MouseButton::Left) {
                    pad.map_point(event.position.y, w, cx);
                    cx.stop_propagation();
                }
            }))
            .on_scroll(cx.listener(|pad, event: &ScrollEvent, w, cx| {
                let map = &pad.workspace.dock.map;
                if event.modifiers.control || event.modifiers.platform || event.modifiers.shift {
                    if let Some(source) = map.source.clone() {
                        let right = pad.workspace.right_active || source != pad.input();
                        pad.wheel(event, true, right, w, cx);
                    }
                    return;
                }
                let delta = match event.delta {
                    ScrollDelta::Lines(p) => f64::from(p.y) * map.line,
                    ScrollDelta::Pixels(p) => f64::from(f32::from(p.y)),
                };
                pad.map_scroll(-delta, cx);
                cx.stop_propagation();
                w.prevent_default();
            }));
        if let Some(focus) = &map.focus {
            layer = layer.track_focus(focus);
        }
        body.child(layer)
    }
}
