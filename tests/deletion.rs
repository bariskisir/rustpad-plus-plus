use crate::{
    foundation::{Settings, catalog},
    state::Pad,
};
use gpui_kit::{Entity, TestAppContext, VisualTestContext};

fn start<'a>(cx: &'a mut TestAppContext, text: &str, cursor: usize) -> (Entity<Pad>, &'a mut VisualTestContext) {
    catalog::init().unwrap();
    cx.update(gpui_kit::init);
    let (pad, cx) =
        cx.add_window_view(|w, cx| Pad::new(Settings { updates: false, ..Default::default() }, vec![], w, cx));
    pad.update_in(cx, |p, w, cx| {
        p.add(None, text.into(), p.settings.new_format(), None, w, cx);
        p.highlight(cursor..cursor, cx);
        p.focus(w, cx);
    });
    cx.run_until_parked();
    (pad, cx)
}

#[gpui_kit::test]
fn thin_column_delete_stops_at_line_ends_and_repeats(cx: &mut TestAppContext) {
    let (pad, cx) = start(cx, "a猫x\nb\ncβy", 1);
    cx.simulate_keystrokes("alt-shift-down alt-shift-down delete");
    cx.run_until_parked();
    pad.update_in(cx, |p, _, cx| {
        assert_eq!(p.input().read(cx).value(), "ax\nb\ncy");
        assert_eq!(p.selection().ranges, [1..1, 4..4, 6..6]);
    });
    cx.simulate_keystrokes("delete delete");
    cx.run_until_parked();
    pad.update_in(cx, |p, _, cx| assert_eq!(p.input().read(cx).value(), "a\nb\nc"));
    cx.simulate_keystrokes("ctrl-z");
    cx.run_until_parked();
    pad.update_in(cx, |p, _, cx| assert_eq!(p.input().read(cx).value(), "ax\nb\ncy"));
}

#[gpui_kit::test]
fn selected_columns_leave_empty_and_short_rows_intact(cx: &mut TestAppContext) {
    let (pad, cx) = start(cx, "abc\n\nx\nz😍t", 1);
    cx.simulate_keystrokes("alt-shift-down alt-shift-down alt-shift-down alt-shift-right");
    pad.update_in(cx, |p, w, cx| p.dispatch("EDIT_DELETE", w, cx));
    cx.run_until_parked();
    pad.update_in(cx, |p, _, cx| assert_eq!(p.input().read(cx).value(), "ac\n\nx\nzt"));
    cx.simulate_keystrokes("q");
    cx.run_until_parked();
    pad.update_in(cx, |p, _, cx| assert_eq!(p.input().read(cx).value(), "aqc\nq\nxq\nzqt"));
}

#[gpui_kit::test]
fn ordinary_delete_joins_lines_and_keeps_caret_order(cx: &mut TestAppContext) {
    let (pad, cx) = start(cx, "a\nb\nc", 0);
    pad.update_in(cx, |p, _, cx| p.select_ranges(vec![3..3, 1..1], cx));
    cx.simulate_keystrokes("delete");
    cx.run_until_parked();
    pad.update_in(cx, |p, _, cx| {
        assert_eq!(p.input().read(cx).value(), "abc");
        assert_eq!(p.selection().ranges, [2..2, 1..1]);
    });
    cx.simulate_keystrokes("ctrl-z");
    cx.run_until_parked();
    pad.update_in(cx, |p, _, cx| assert_eq!(p.input().read(cx).value(), "a\nb\nc"));
}

#[gpui_kit::test]
fn backspace_preserves_line_starts_in_column_mode(cx: &mut TestAppContext) {
    let (pad, cx) = start(cx, "a\nb\nc", 0);
    pad.update_in(cx, |p, w, cx| p.toggle_option("CHECK_COLUMN2MULTIEDITING", w, cx));
    cx.simulate_keystrokes("alt-shift-down alt-shift-down backspace");
    cx.run_until_parked();
    pad.update_in(cx, |p, _, cx| assert_eq!(p.input().read(cx).value(), "a\nb\nc"));
}

#[gpui_kit::test]
fn mixed_ranges_skip_unselected_characters_but_remove_stream_line_breaks(cx: &mut TestAppContext) {
    let (pad, cx) = start(cx, "a猫\nbc\ndef", 0);
    pad.update_in(cx, |p, _, cx| p.select_ranges(vec![1..4, 6..6, 7..7], cx));
    cx.simulate_keystrokes("delete");
    cx.run_until_parked();
    pad.update_in(cx, |p, _, cx| assert_eq!(p.input().read(cx).value(), "a\nbcdef"));
}

#[gpui_kit::test]
fn locked_column_rejects_keyboard_and_menu_deletion(cx: &mut TestAppContext) {
    let (pad, cx) = start(cx, "abc\ndef", 1);
    cx.simulate_keystrokes("alt-shift-down");
    pad.update_in(cx, |p, w, cx| {
        p.current().readonly = true;
        p.dispatch("EDIT_DELETE", w, cx);
    });
    cx.simulate_keystrokes("delete backspace");
    cx.run_until_parked();
    pad.update_in(cx, |p, _, cx| assert_eq!(p.input().read(cx).value(), "abc\ndef"));
}
