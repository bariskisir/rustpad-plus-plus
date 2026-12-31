use crate::{
    foundation::{Settings, catalog},
    state::Pad,
};
use gpui_kit::{
    Entity, Modifiers, PinchEvent, Pixels, Point, ScrollDelta, ScrollEvent, TestAppContext, VisualTestContext,
    point, px,
};

fn split(cx: &mut TestAppContext) -> (Entity<Pad>, &mut VisualTestContext, Point<Pixels>) {
    catalog::init().unwrap();
    cx.update(gpui_kit::init);
    let (pad, cx) = cx.add_window_view(|w, cx| {
        Pad::new(Settings { updates: false, wrap: false, ..Default::default() }, vec![], w, cx)
    });
    pad.update_in(cx, |pad, w, cx| {
        pad.replace(0..0, format!("{}\n{}", "abcdef".repeat(80), "line\n".repeat(300)), false, w, cx);
        pad.highlight(0..0, cx);
        pad.dispatch("VIEW_CLONE_TO_ANOTHER_VIEW", w, cx);
        pad.focus(w, cx);
    });
    cx.run_until_parked();
    let position = pad.update_in(cx, |pad, _, cx| {
        assert!(pad.workspace.right_active);
        assert!(pad.option_active("CHECK_DISABLEADVANCEDSCROLL"));
        assert!(!pad.option_checked("CHECK_DISABLEADVANCEDSCROLL"));
        pad.doc().editor_in(false).read(cx).input_bounds().center()
    });
    (pad, cx, position)
}

#[gpui_kit::test]
fn compatibility_routes_wheel_zoom_and_pinch_to_the_focused_view(cx: &mut TestAppContext) {
    let (pad, cx, position) = split(cx);
    let zoom = ScrollEvent {
        position,
        delta: ScrollDelta::Lines(point(0., 3.)),
        modifiers: Modifiers { control: true, ..Default::default() },
        ..Default::default()
    };
    cx.simulate_event(zoom.clone());
    pad.update_in(cx, |pad, w, cx| {
        assert_eq!((pad.zoom(false), pad.zoom(true)), (1, 0));
        pad.toggle_option("CHECK_DISABLEADVANCEDSCROLL", w, cx);
        assert!(pad.option_checked("CHECK_DISABLEADVANCEDSCROLL"));
    });
    cx.run_until_parked();
    cx.simulate_event(zoom.clone());
    cx.simulate_event(PinchEvent { position, delta: 0.07, ..Default::default() });
    pad.update_in(cx, |pad, w, cx| {
        assert_eq!((pad.zoom(false), pad.zoom(true)), (1, 2));
        assert!(pad.workspace.right_active);
        pad.toggle_option("CHECK_DISABLEADVANCEDSCROLL", w, cx);
    });
    cx.run_until_parked();
    cx.simulate_event(zoom);
    pad.update_in(cx, |pad, _, _| assert_eq!((pad.zoom(false), pad.zoom(true)), (2, 2)));
}

#[gpui_kit::test]
fn compatibility_keeps_pixel_and_shift_scrolling_in_the_active_editor(cx: &mut TestAppContext) {
    let (pad, cx, position) = split(cx);
    pad.update_in(cx, |pad, w, cx| pad.toggle_option("CHECK_DISABLEADVANCEDSCROLL", w, cx));
    cx.run_until_parked();
    cx.simulate_event(ScrollEvent {
        position,
        delta: ScrollDelta::Pixels(point(px(0.), px(-37.5))),
        ..Default::default()
    });
    cx.run_until_parked();
    cx.simulate_event(ScrollEvent {
        position,
        delta: ScrollDelta::Lines(point(-3., 0.)),
        modifiers: Modifiers { shift: true, ..Default::default() },
        ..Default::default()
    });
    cx.run_until_parked();
    pad.update_in(cx, |pad, _, cx| {
        let other = pad.doc().editor_in(false).read(cx);
        let active = pad.input();
        let editor = active.read(cx);
        assert_eq!(other.scroll_offset(), point(px(0.), px(0.)));
        assert!((editor.scroll_y_f64() + 37.5).abs() < 0.1);
        assert!(editor.scroll_offset().x < px(0.));
        assert_eq!(editor.cursor(), 0);
    });
}
