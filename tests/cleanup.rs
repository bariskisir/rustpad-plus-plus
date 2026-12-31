use crate::{
    editor::cleanup::Action,
    foundation::{Settings, catalog},
    state::Pad,
};
use gpui_kit::{Entity, TestAppContext, VisualTestContext};

fn start<'a>(cx: &'a mut TestAppContext, value: &str) -> (Entity<Pad>, &'a mut VisualTestContext) {
    catalog::init().unwrap();
    cx.update(gpui_kit::init);
    let (pad, cx) = cx.add_window_view(|w, cx| {
        Pad::new(Settings { updates: false, tabs: 4, ..Default::default() }, vec![], w, cx)
    });
    pad.update_in(cx, |p, w, cx| {
        p.replace(0..0, value.into(), false, w, cx);
        p.highlight(0..0, cx);
        p.focus(w, cx);
    });
    cx.run_until_parked();
    (pad, cx)
}

#[test]
fn blank_lines_only_accept_spaces_and_horizontal_tabs() {
    for (id, text, expected) in [
        (Action::Empty, "\na\n\n\t\nb\n", "a\n\t\nb"),
        (Action::Blank, "\na\n \t\n\u{a0}\nb\n\t ", "a\n\u{a0}\nb"),
        (Action::Blank, " \n\n\t\n", ""),
        (Action::Duplicates, "x\nX\nx\n\nX\n", "x\nX\n"),
        (Action::Duplicates, "a\n\nb\n", "a\n\nb"),
        (Action::Consecutive, "x\nx\ny\nx\nx", "x\ny\nx"),
        (Action::Consecutive, "\n\nx\n\n\n", "\nx\n\n"),
    ] {
        assert_eq!(id.apply(text, true, true, 4).unwrap().value, expected);
    }
    assert!(Action::Blank.apply(" \nabc\n ", false, false, 4).is_none());
}

#[gpui_kit::test]
fn join_requires_multiple_selected_lines_and_uses_one_undo(cx: &mut TestAppContext) {
    let value = "one \n  two\n\nthree\nfour";
    let (pad, cx) = start(cx, value);
    cx.simulate_keystrokes("ctrl-j");
    pad.update_in(cx, |p, w, cx| {
        assert_eq!(p.input().read(cx).value(), value);
        p.highlight(1..5, cx);
        p.dispatch("EDIT_JOIN_LINES", w, cx);
        assert_eq!(p.input().read(cx).selected_range(), 1..5);
        p.highlight(2..18, cx);
    });
    cx.simulate_keystrokes("ctrl-j");
    cx.run_until_parked();
    pad.update_in(cx, |p, w, cx| {
        assert_eq!(p.input().read(cx).value(), "one   two three\nfour");
        assert_eq!(p.input().read(cx).selected_range(), 0..15);
        p.dispatch("EDIT_UNDO", w, cx);
    });
    cx.run_until_parked();
    pad.update_in(cx, |p, _, cx| assert_eq!(p.input().read(cx).value(), value));
}

#[gpui_kit::test]
fn end_of_line_conversion_honors_exact_selection_and_trailing_newline(cx: &mut TestAppContext) {
    let (pad, cx) = start(cx, "a\nb\nc\n");
    pad.update_in(cx, |p, w, cx| {
        p.highlight(1..2, cx);
        p.dispatch("EDIT_EOL2WS", w, cx);
        assert_eq!(p.input().read(cx).value(), "a b\nc\n");
        p.highlight(2..2, cx);
        p.dispatch("EDIT_EOL2WS", w, cx);
        assert_eq!(p.input().read(cx).value(), "a b c ");
        assert_eq!(p.input().read(cx).cursor(), 2);
    });
}

#[gpui_kit::test]
fn duplicate_commands_preserve_unselected_rows_and_selection_direction(cx: &mut TestAppContext) {
    let (pad, cx) = start(cx, "a\na\na\nb\na\na\nz");
    pad.update_in(cx, |p, w, cx| {
        p.input().update(cx, |editor, cx| editor.set_selected_range_with_direction(2..10, true, cx));
        p.dispatch("EDIT_REMOVE_CONSECUTIVE_DUP_LINES", w, cx);
        assert_eq!(p.input().read(cx).value(), "a\na\nb\na\na\nz");
        assert_eq!(p.input().read(cx).selected_range(), 2..8);
        assert_eq!(p.input().read(cx).cursor(), 2);
        p.dispatch("EDIT_REMOVE_ANY_DUP_LINES", w, cx);
        assert_eq!(p.input().read(cx).value(), "a\na\nb\na\nz");
        assert_eq!(p.input().read(cx).selected_range(), 2..6);
        p.current().readonly = true;
        p.highlight(0..0, cx);
        p.dispatch("EDIT_REMOVE_ANY_DUP_LINES", w, cx);
        assert_eq!(p.input().read(cx).value(), "a\na\nb\na\nz");
    });
}

#[gpui_kit::test]
fn empty_line_cleanup_shifts_carets_in_both_views(cx: &mut TestAppContext) {
    let (pad, cx) = start(cx, "a\n\nb\n\nc\n");
    pad.update_in(cx, |p, w, cx| {
        p.select_ranges(vec![3..3, 6..6], cx);
        p.dispatch("VIEW_CLONE_TO_ANOTHER_VIEW", w, cx);
        p.dispatch("EDIT_REMOVEEMPTYLINES", w, cx);
    });
    cx.run_until_parked();
    pad.update_in(cx, |p, w, cx| {
        assert_eq!(p.input().read(cx).value(), "a\nb\nc");
        assert_eq!(p.selection().ranges, [2..2, 4..4]);
        p.dispatch("VIEW_SWITCHTO_OTHER_VIEW", w, cx);
        assert_eq!(p.selection().ranges, [2..2, 4..4]);
    });
}

#[gpui_kit::test]
fn cleanup_does_not_delete_partially_selected_blank_rows(cx: &mut TestAppContext) {
    let (pad, cx) = start(cx, "  \na\n \nb\n  ");
    pad.update_in(cx, |p, w, cx| {
        p.highlight(1..10, cx);
        p.dispatch("EDIT_REMOVEEMPTYLINESWITHBLANK", w, cx);
        assert_eq!(p.input().read(cx).value(), "  \na\nb\n  ");
        assert_eq!(p.input().read(cx).selected_range(), 1..8);
    });
}

#[gpui_kit::test]
fn large_cleanup_discards_results_after_new_input(cx: &mut TestAppContext) {
    let value = "line\n\n".repeat(12000);
    let (pad, cx) = start(cx, &value);
    pad.update_in(cx, |p, w, cx| {
        p.dispatch("EDIT_REMOVEEMPTYLINES", w, cx);
        p.replace(0..0, "!".into(), false, w, cx);
    });
    cx.run_until_parked();
    pad.update_in(cx, |p, _, cx| assert_eq!(p.input().read(cx).value().as_str(), format!("!{value}")));
}

#[gpui_kit::test]
fn selected_line_break_after_a_space_does_not_double_the_separator(cx: &mut TestAppContext) {
    let (pad, cx) = start(cx, "猫 \nword\n");
    pad.update_in(cx, |p, w, cx| {
        p.highlight(4..5, cx);
        p.dispatch("EDIT_EOL2WS", w, cx);
        assert_eq!(p.input().read(cx).value(), "猫 word\n");
        assert_eq!(p.input().read(cx).selected_range(), 4..4);
    });
}

#[test]
fn tab_conversion_tracks_unicode_columns_and_existing_tab_stops() {
    for (action, text, expected) in [
        (Action::Expand, "ab\t猫\t\n\tλ\t", "ab  猫   \n    λ   "),
        (Action::Compress, "ab  c   d", "ab\tc\td"),
        (Action::Compress, "abc def  \nabc  def", "abc def\t \nabc\t def"),
        (Action::Compress, "  \txyz\nabc \t", "\txyz\nabc\t\t"),
        (Action::Indent, "     abc    def\n  \txyz", "\t abc    def\n\txyz"),
        (Action::TrimStart, " \t x   \n\u{a0} x", "x   \n\u{a0} x"),
        (Action::TrimEnd, "  x   \n x\u{a0}", "  x\n x\u{a0}"),
        (Action::TrimJoin, "  x   \n \t\n   y  \n", "x y "),
    ] {
        assert_eq!(action.apply(text, true, true, 4).unwrap().value, expected, "{text:?}");
    }
    assert!(Action::Compress.apply("abc d", true, true, 4).is_none());
    assert_eq!(Action::Expand.apply("λ\t", true, true, 8).unwrap().value, "λ       ");
}

#[gpui_kit::test]
fn partial_trim_expands_changed_lines_but_leaves_unchanged_selections_alone(cx: &mut TestAppContext) {
    let (pad, cx) = start(cx, "  a  \n  b  \n  c  ");
    pad.update_in(cx, |p, w, cx| {
        p.highlight(2..12, cx);
        p.dispatch("EDIT_TRIM_BOTH", w, cx);
        assert_eq!(p.input().read(cx).value(), "a\nb\n  c  ");
        assert_eq!(p.input().read(cx).selected_range(), 0..4);
        p.input().update(cx, |i, cx| i.set_selected_range_with_direction(1..3, true, cx));
        p.dispatch("EDIT_TRIM_BOTH", w, cx);
        assert_eq!(p.input().read(cx).selected_range(), 1..3);
        assert_eq!(p.input().read(cx).cursor(), 1);
        p.highlight(7..7, cx);
        p.dispatch("EDIT_TRIMALL", w, cx);
        assert_eq!(p.input().read(cx).value(), "a b c");
        p.dispatch("EDIT_UNDO", w, cx);
    });
    cx.run_until_parked();
    pad.update_in(cx, |p, _, cx| assert_eq!(p.input().read(cx).value(), "a\nb\n  c  "));
}

#[gpui_kit::test]
fn converting_indentation_preserves_folds_and_the_caret_column(cx: &mut TestAppContext) {
    let (pad, cx) = start(cx, "a\n    b\nc\tend");
    pad.update_in(cx, |p, w, cx| {
        p.highlight(0..0, cx);
        p.dispatch("VIEW_FOLD_CURRENT", w, cx);
        assert!(p.input().read(cx).display_map().is_folded_at(0));
        p.highlight(10..10, cx);
        p.dispatch("EDIT_TAB2SW", w, cx);
        assert_eq!(p.input().read(cx).value(), "a\n    b\nc   end");
        assert_eq!(p.input().read(cx).cursor(), 12);
        assert!(p.input().read(cx).display_map().is_folded_at(0));
        p.dispatch("EDIT_SW2TAB_ALL", w, cx);
        assert_eq!(p.input().read(cx).value(), "a\n\tb\nc\tend");
        assert_eq!(p.input().read(cx).cursor(), 7);
        assert!(p.input().read(cx).display_map().is_folded_at(0));
    });
}

#[gpui_kit::test]
fn whitespace_actions_ignore_rectangles(cx: &mut TestAppContext) {
    let value = "  abc  \n  def  ";
    let (pad, cx) = start(cx, value);
    cx.simulate_keystrokes("alt-shift-down alt-shift-right");
    pad.update_in(cx, |p, w, cx| {
        for id in ["EDIT_TRIMALL", "EDIT_TRIM_BOTH", "EDIT_EOL2WS", "EDIT_SW2TAB_ALL"] {
            p.dispatch(id, w, cx);
            assert_eq!(p.input().read(cx).value(), value);
            assert!(p.selection().rectangle.is_some());
        }
    });
}

#[gpui_kit::test]
fn trim_join_retains_partial_selection_when_only_line_breaks_change(cx: &mut TestAppContext) {
    let (pad, cx) = start(cx, "abc\ndef\nghi");
    pad.update_in(cx, |p, w, cx| {
        p.input().update(cx, |i, cx| i.set_selected_range_with_direction(1..6, true, cx));
        p.dispatch("EDIT_TRIMALL", w, cx);
        assert_eq!(p.input().read(cx).value(), "abc def\nghi");
        assert_eq!(p.input().read(cx).selected_range(), 1..6);
        assert_eq!(p.input().read(cx).cursor(), 1);
    });
}
