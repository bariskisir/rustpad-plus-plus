use crate::{
    foundation::{Settings, catalog},
    state::Pad,
};
use gpui_kit::{Entity, TestAppContext, VisualTestContext};

fn start<'a>(cx: &'a mut TestAppContext, value: &str) -> (Entity<Pad>, &'a mut VisualTestContext) {
    catalog::init().unwrap();
    cx.update(gpui_kit::init);
    let (pad, cx) =
        cx.add_window_view(|w, cx| Pad::new(Settings { updates: false, ..Default::default() }, vec![], w, cx));
    pad.update_in(cx, |p, w, cx| {
        p.replace(0..0, value.into(), false, w, cx);
        p.highlight(0..0, cx);
        p.focus(w, cx);
    });
    cx.run_until_parked();
    (pad, cx)
}

#[gpui_kit::test]
fn line_copy_and_cut_include_the_row_starting_at_the_selection_end(cx: &mut TestAppContext) {
    let (pad, cx) = start(cx, "ab\ncd\nef");
    pad.update_in(cx, |p, _, cx| p.highlight(1..3, cx));
    cx.simulate_keystrokes("ctrl-shift-x");
    pad.update_in(cx, |p, _, cx| {
        assert_eq!(p.workspace.clipboard[0], "ab\ncd\n");
        assert_eq!(p.input().read(cx).selected_range(), 1..3);
    });
    cx.simulate_keystrokes("ctrl-l");
    pad.update_in(cx, |p, _, cx| {
        assert_eq!(p.input().read(cx).value(), "ef");
        assert_eq!(p.input().read(cx).cursor(), 0);
    });
}

#[gpui_kit::test]
fn duplicate_keeps_the_original_caret_and_reversed_selection(cx: &mut TestAppContext) {
    let (pad, cx) = start(cx, "a猫\nb");
    pad.update_in(cx, |p, _, cx| p.highlight(1..1, cx));
    cx.simulate_keystrokes("ctrl-d");
    pad.update_in(cx, |p, _, cx| {
        assert_eq!(p.input().read(cx).value(), "a猫\na猫\nb");
        assert_eq!(p.input().read(cx).cursor(), 1);
        p.input().update(cx, |i, cx| i.set_selected_range_with_direction(1..4, true, cx));
    });
    cx.simulate_keystrokes("ctrl-d");
    pad.update_in(cx, |p, _, cx| {
        assert_eq!(p.input().read(cx).value(), "a猫猫\na猫\nb");
        assert_eq!(p.input().read(cx).selected_range(), 1..4);
        assert_eq!(p.input().read(cx).cursor(), 1);
    });
}

#[gpui_kit::test]
fn duplicate_uses_each_selection_in_one_undo_step(cx: &mut TestAppContext) {
    let (pad, cx) = start(cx, "abc\ndef");
    pad.update_in(cx, |p, _, cx| p.select_directed(vec![(4..6, true), (0..1, false), (2..2, false)], cx));
    cx.simulate_keystrokes("ctrl-d");
    pad.update_in(cx, |p, _, cx| {
        assert_eq!(p.input().read(cx).value(), "aabc\ndedef");
        assert_eq!(p.selection().ranges, [5..7, 0..1, 3..3]);
        assert_eq!(p.input().read(cx).cursor(), 5);
    });
    cx.simulate_keystrokes("ctrl-z");
    pad.update_in(cx, |p, _, cx| assert_eq!(p.input().read(cx).value(), "abc\ndef"));
}

#[gpui_kit::test]
fn deleting_to_line_edges_merges_overlaps_and_preserves_direction(cx: &mut TestAppContext) {
    let (pad, cx) = start(cx, "abcd\nxyz");
    pad.update_in(cx, |p, _, cx| p.select_directed(vec![(2..4, true), (1..1, false), (6..6, false)], cx));
    cx.simulate_keystrokes("ctrl-shift-backspace");
    pad.update_in(cx, |p, _, cx| {
        assert_eq!(p.input().read(cx).value(), "cd\nyz");
        assert_eq!(p.input().read(cx).cursor(), 0);
        assert_eq!(p.input().read(cx).selected_range(), 0..2);
    });
    cx.simulate_keystrokes("ctrl-shift-delete");
    pad.update_in(cx, |p, _, cx| {
        assert_eq!(p.input().read(cx).value(), "\n");
        assert_eq!(p.selection().ranges, [0..0, 1..1]);
    });
}

#[gpui_kit::test]
fn thin_rectangle_duplicates_rows_and_remains_extendable(cx: &mut TestAppContext) {
    let (pad, cx) = start(cx, "ab\ncd");
    cx.simulate_keystrokes("alt-shift-down ctrl-d alt-shift-right");
    pad.update_in(cx, |p, _, cx| {
        assert_eq!(p.input().read(cx).value(), "ab\nab\ncd\ncd");
        assert_eq!(p.selection().ranges, [0..1, 3..4, 6..7, 9..10]);
    });
}

#[gpui_kit::test]
fn menu_duplicates_the_caret_line_even_when_text_is_selected(cx: &mut TestAppContext) {
    let (pad, cx) = start(cx, "abc\ndef");
    pad.update_in(cx, |p, w, cx| {
        p.input().update(cx, |i, cx| i.set_selected_range_with_direction(1..5, true, cx));
        p.dispatch("EDIT_DUP_LINE", w, cx);
        assert_eq!(p.input().read(cx).value(), "abc\nabc\ndef");
        assert_eq!(p.input().read(cx).selected_range(), 1..9);
        assert_eq!(p.input().read(cx).cursor(), 1);
        p.current().readonly = true;
        p.dispatch("SCI_SELECTIONDUPLICATE", w, cx);
        p.dispatch("SCI_LINEDUPLICATE", w, cx);
        assert_eq!(p.input().read(cx).value(), "abc\nabc\ndef");
    });
}

#[gpui_kit::test]
fn moving_lines_keeps_complete_rows_selected_with_the_caret_at_the_start(cx: &mut TestAppContext) {
    let (pad, cx) = start(cx, "a\nbb\nc");
    pad.update_in(cx, |p, _, cx| p.highlight(3..3, cx));
    cx.simulate_keystrokes("ctrl-shift-up");
    pad.update_in(cx, |p, _, cx| {
        assert_eq!(p.input().read(cx).value(), "bb\na\nc");
        assert_eq!(p.input().read(cx).selected_range(), 0..3);
        assert_eq!(p.input().read(cx).cursor(), 0);
    });
    cx.simulate_keystrokes("ctrl-shift-down ctrl-shift-down");
    pad.update_in(cx, |p, _, cx| {
        assert_eq!(p.input().read(cx).value(), "a\nc\nbb");
        assert_eq!(p.input().read(cx).selected_range(), 4..6);
        assert_eq!(p.input().read(cx).cursor(), 4);
    });
}

#[gpui_kit::test]
fn blank_lines_follow_the_active_end_of_the_selection(cx: &mut TestAppContext) {
    let (pad, cx) = start(cx, "a\nb\nc");
    pad.update_in(cx, |p, _, cx| p.highlight(0..3, cx));
    cx.simulate_keystrokes("ctrl-alt-enter");
    pad.update_in(cx, |p, _, cx| {
        assert_eq!(p.input().read(cx).value(), "a\n\nb\nc");
        assert_eq!(p.input().read(cx).cursor(), 2);
        p.input().update(cx, |i, cx| i.set_selected_range_with_direction(3..6, true, cx));
    });
    cx.simulate_keystrokes("ctrl-alt-shift-enter");
    pad.update_in(cx, |p, _, cx| {
        assert_eq!(p.input().read(cx).value(), "a\n\nb\n\nc");
        assert_eq!(p.input().read(cx).cursor(), 5);
    });
}

#[gpui_kit::test]
fn moving_a_rectangle_includes_its_last_row_and_returns_to_stream_selection(cx: &mut TestAppContext) {
    let (pad, cx) = start(cx, "a\nb\nc");
    cx.simulate_keystrokes("alt-shift-down alt-shift-right ctrl-shift-down");
    pad.update_in(cx, |p, _, cx| {
        assert_eq!(p.input().read(cx).value(), "c\na\nb");
        assert_eq!(p.input().read(cx).selected_range(), 2..5);
        assert!(p.selection().rectangle.is_none());
    });
}

#[gpui_kit::test]
fn moving_a_thin_rectangle_ending_at_column_zero_excludes_the_last_line(cx: &mut TestAppContext) {
    let (pad, cx) = start(cx, "a\nb\nc");
    cx.simulate_keystrokes("alt-shift-down ctrl-shift-down");
    pad.update_in(cx, |p, _, cx| {
        assert_eq!(p.input().read(cx).value(), "b\na\nc");
        assert_eq!(p.input().read(cx).selected_range(), 2..4);
        assert!(p.selection().rectangle.is_none());
    });
}
