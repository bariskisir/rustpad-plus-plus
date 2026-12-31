use crate::{
    foundation::{Settings, catalog},
    state::Pad,
};
use gpui_kit::{Entity, TestAppContext, VisualTestContext, component::input::DisplayPoint};

fn start<'a>(cx: &'a mut TestAppContext, value: &str) -> (Entity<Pad>, &'a mut VisualTestContext) {
    catalog::init().unwrap();
    cx.update(gpui_kit::init);
    let (pad, cx) = cx.add_window_view(|w, cx| {
        Pad::new(Settings { updates: false, wrap: true, tabs: 4, ..Default::default() }, vec![], w, cx)
    });
    pad.update_in(cx, |p, w, cx| {
        p.replace(0..0, value.into(), false, w, cx);
        p.highlight(0..0, cx);
        p.focus(w, cx);
    });
    cx.run_until_parked();
    (pad, cx)
}

#[gpui_kit::test]
fn only_the_main_caret_remembers_its_column_across_short_rows(cx: &mut TestAppContext) {
    let (pad, cx) = start(cx, "abcdef\nx\nabcdef\nabcdef\nx\nabcdef");
    pad.update_in(cx, |p, _, cx| p.select_ranges(vec![4..4, 20..20], cx));
    for (key, expected) in [
        ("down", [8..8, 24..24]),
        ("down", [13..13, 26..26]),
        ("shift-up", [8..13, 24..26]),
        ("shift-up", [4..13, 17..26]),
        ("shift-down", [8..13, 24..26]),
        ("shift-down", [13..13, 26..26]),
    ] {
        cx.simulate_keystrokes(key);
        cx.run_until_parked();
        pad.update_in(cx, |p, _, _| assert_eq!(p.selection().ranges, expected, "{key}"));
    }
    cx.simulate_keystrokes("q");
    cx.run_until_parked();
    pad.update_in(cx, |p, _, cx| {
        assert_eq!(p.input().read(cx).value(), "abcdef\nx\nabcdqef\nabcdef\nx\naqbcdef");
    });
}

#[gpui_kit::test]
fn vertical_arrows_skip_hidden_rows_and_keep_unicode_boundaries(cx: &mut TestAppContext) {
    let (pad, cx) = start(cx, "abc\nhidden\nabc\nβcd\nβcd");
    pad.update_in(cx, |p, w, cx| {
        p.highlight(4..4, cx);
        p.dispatch("VIEW_HIDELINES", w, cx);
        p.select_ranges(vec![2..2, 17..17], cx);
    });
    cx.run_until_parked();
    cx.simulate_keystrokes("down");
    pad.update_in(cx, |p, _, _| assert_eq!(p.selection().ranges, [13..13, 22..22]));
    cx.simulate_keystrokes("up");
    pad.update_in(cx, |p, _, _| assert_eq!(p.selection().ranges, [2..2, 17..17]));
}

#[gpui_kit::test]
fn vertical_movement_uses_display_rows_inside_wrapped_lines(cx: &mut TestAppContext) {
    let (pad, cx) = start(cx, &format!("{}\nabc\nabc", "a".repeat(1000)));
    let next = pad.update_in(cx, |p, _, cx| {
        let next = p.input().read(cx).display_map().display_pos_to_buffer_pos(DisplayPoint::new(1, 0));
        assert_eq!(next.line, 0);
        assert!(next.col > 1);
        p.select_ranges(vec![1..1, 1002..1002], cx);
        next.col + 1
    });
    cx.run_until_parked();
    cx.simulate_keystrokes("down");
    pad.update_in(cx, |p, _, _| assert_eq!(p.selection().ranges, [next..next, 1006..1006]));
}

#[gpui_kit::test]
fn paging_keeps_a_row_of_context_and_preserves_column_and_anchor(cx: &mut TestAppContext) {
    let (pad, cx) = start(cx, &"abcd\n".repeat(500));
    let (page, height) = pad.update_in(cx, |p, _, cx| {
        let input = p.input();
        let editor = input.read(cx);
        let height = editor.line_height().unwrap();
        let count = (editor.input_bounds().size.height / height).floor() as usize;
        p.highlight(12..12, cx);
        (count - 1, f64::from(f32::from(height)))
    });
    cx.run_until_parked();
    cx.simulate_keystrokes("pagedown");
    cx.run_until_parked();
    pad.update_in(cx, |p, _, cx| {
        let input = p.input();
        let editor = input.read(cx);
        assert_eq!(editor.cursor(), 12 + page * 5);
        assert!((editor.scroll_y_f64() / height + page as f64).abs() < 0.1);
    });
    cx.simulate_keystrokes("shift-pageup");
    cx.run_until_parked();
    pad.update_in(cx, |p, w, cx| {
        assert_eq!(p.input().read(cx).selected_range(), 12..12 + page * 5);
        assert_eq!(p.input().read(cx).cursor(), 12);
        p.dispatch("SCI_MOVECARETINSIDEVIEW", w, cx);
        assert_eq!(p.input().read(cx).selected_range(), 12..12 + page * 5);
        p.dispatch("SCI_STUTTEREDPAGEDOWN", w, cx);
        assert_eq!(p.input().read(cx).cursor(), 2 + page * 5);
    });
}

#[gpui_kit::test]
fn offscreen_carets_follow_tab_stops_instead_of_byte_offsets(cx: &mut TestAppContext) {
    let text = format!("\tx\n12345\n{}ab\nab", "f\n".repeat(500));
    let (pad, cx) = start(cx, &text);
    pad.update_in(cx, |p, _, cx| {
        p.select_ranges(vec![1..1, 1010..1010], cx);
        p.input().update(cx, |editor, cx| editor.set_scroll_y_f64(-2000., cx));
    });
    cx.run_until_parked();
    cx.simulate_keystrokes("down");
    pad.update_in(cx, |p, _, _| assert_eq!(p.selection().ranges, [7..7, 1013..1013]));
}
