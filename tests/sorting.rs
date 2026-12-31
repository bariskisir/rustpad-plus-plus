use crate::{
    editor::sorting,
    foundation::{Settings, catalog},
    state::Pad,
};
use gpui_kit::{Entity, TestAppContext, VisualTestContext};

fn start<'a>(cx: &'a mut TestAppContext, text: &str) -> (Entity<Pad>, &'a mut VisualTestContext) {
    catalog::init().unwrap();
    cx.update(gpui_kit::init);
    let (pad, cx) =
        cx.add_window_view(|w, cx| Pad::new(Settings { updates: false, ..Default::default() }, vec![], w, cx));
    pad.update_in(cx, |p, w, cx| {
        p.replace(0..0, text.into(), false, w, cx);
        p.highlight(0..0, cx);
        p.focus(w, cx);
    });
    cx.run_until_parked();
    (pad, cx)
}

#[test]
fn integer_sort_compares_signed_runs_leading_zeroes_and_arbitrary_precision() {
    let huge = "item999999999999999999999999999999999999999999";
    let mut lines = ["item10", "item2", "item002", "item-2", "item-10", huge, "item2a10", "item2a9"];
    sorting::sort("SORTLINES_INTEGER_ASCENDING", &mut lines, 0..0, 4).unwrap();
    assert_eq!(lines, ["item-10", "item-2", "item002", "item2", "item2a9", "item2a10", "item10", huge]);
    let mut lines = ["9007199254740992", "9007199254740993", "0", "-0"];
    sorting::sort("SORTLINES_INTEGER_DESCENDING", &mut lines, 0..0, 4).unwrap();
    assert_eq!(lines, ["9007199254740993", "9007199254740992", "0", "-0"]);
}

#[test]
fn decimal_sort_uses_a_numeric_prefix_and_stable_empty_keys() {
    let mut lines = ["  1,5kg", "none", "-2,5", "1,50", "another", ",2", "-0", "0"];
    sorting::sort("SORTLINES_DECIMALCOMMA_ASCENDING", &mut lines, 0..0, 4).unwrap();
    assert_eq!(lines, ["none", "another", "-2,5", "-0", "0", ",2", "  1,5kg", "1,50"]);
    let mut lines = ["label", "2.5x", "2.05", " -.1 ", "3.1.2", "+5"];
    sorting::sort("SORTLINES_DECIMALDOT_DESCENDING", &mut lines, 0..0, 4).unwrap();
    assert_eq!(lines, ["3.1.2", "2.5x", "2.05", " -.1 ", "label", "+5"]);
}

#[gpui_kit::test]
fn invalid_numeric_input_reports_the_absolute_line_and_preserves_the_buffer(cx: &mut TestAppContext) {
    let (pad, cx) = start(cx, "head\n3\n-\n1\ntail");
    pad.update_in(cx, |p, w, cx| {
        p.highlight(5..11, cx);
        p.dispatch("EDIT_SORTLINES_DECIMALDOT_ASCENDING", w, cx);
        assert_eq!(p.dialog, "message");
        assert!(p.message.contains("line 3"));
        assert_eq!(p.input().read(cx).value(), "head\n3\n-\n1\ntail");
        assert_eq!(p.input().read(cx).selected_range(), 5..11);
    });
}

#[gpui_kit::test]
fn column_sort_reorders_whole_rows_and_restores_the_rectangle(cx: &mut TestAppContext) {
    let (pad, cx) = start(cx, "top\nb2a\na1b\nc1c\nend");
    pad.update_in(cx, |p, _, cx| p.highlight(5..5, cx));
    cx.simulate_keystrokes("alt-shift-down alt-shift-down alt-shift-right");
    pad.update_in(cx, |p, w, cx| p.dispatch("EDIT_SORTLINES_INTEGER_ASCENDING", w, cx));
    cx.run_until_parked();
    pad.update_in(cx, |p, w, cx| {
        assert_eq!(p.input().read(cx).value(), "top\na1b\nc1c\nb2a\nend");
        assert_eq!(p.selection().ranges, [5..6, 9..10, 13..14]);
        assert!(p.selection().rectangle.is_some());
        p.dispatch("EDIT_UNDO", w, cx);
    });
    cx.run_until_parked();
    pad.update_in(cx, |p, _, cx| assert_eq!(p.input().read(cx).value(), "top\nb2a\na1b\nc1c\nend"));
}

#[gpui_kit::test]
fn thin_reverse_selection_sorts_suffixes_and_skips_unrelated_streams(cx: &mut TestAppContext) {
    let (pad, cx) = start(cx, "a20\nb3\nc11");
    pad.update_in(cx, |p, _, cx| p.highlight(8..8, cx));
    cx.simulate_keystrokes("alt-shift-up alt-shift-up");
    pad.update_in(cx, |p, w, cx| {
        p.dispatch("EDIT_SORTLINES_INTEGER_ASCENDING", w, cx);
        assert_eq!(p.input().read(cx).value(), "b3\nc11\na20");
        assert_eq!(p.selection().ranges, [8..8, 4..4, 1..1]);
        p.collapse_selections(cx);
        p.select_ranges(vec![0..1, 3..4], cx);
        p.dispatch("EDIT_SORTLINES_REVERSE_ORDER", w, cx);
        assert_eq!(p.input().read(cx).value(), "b3\nc11\na20");
        assert_eq!(p.selection().ranges, [0..1, 3..4]);
    });
}

#[gpui_kit::test]
fn late_sort_results_never_replace_new_edits(cx: &mut TestAppContext) {
    let text = "b\na\n".repeat(3000);
    let (pad, cx) = start(cx, &text);
    pad.update_in(cx, |p, w, cx| {
        p.dispatch("EDIT_SORTLINES_LEXICOGRAPHIC_ASCENDING", w, cx);
        p.replace(0..0, "new".into(), false, w, cx);
    });
    cx.run_until_parked();
    pad.update_in(cx, |p, _, cx| assert_eq!(p.input().read(cx).value().as_str(), format!("new{text}")));
}

#[gpui_kit::test]
fn sorting_expands_partial_lines_and_excludes_the_next_line_start(cx: &mut TestAppContext) {
    let (pad, cx) = start(cx, "head\nc3\na1\nb2\ntail");
    pad.update_in(cx, |p, w, cx| {
        p.highlight(6..14, cx);
        p.dispatch("EDIT_SORTLINES_LEXICOGRAPHIC_ASCENDING", w, cx);
        assert_eq!(p.input().read(cx).value(), "head\na1\nb2\nc3\ntail");
        assert_eq!(p.input().read(cx).selected_range(), 5..13);
        p.highlight(6..7, cx);
        p.dispatch("EDIT_SORTLINES_REVERSE_ORDER", w, cx);
        assert_eq!(p.input().read(cx).selected_range(), 6..7);
        p.current().readonly = true;
        p.highlight(0..0, cx);
        p.dispatch("EDIT_SORTLINES_REVERSE_ORDER", w, cx);
        assert_eq!(p.input().read(cx).value(), "head\na1\nb2\nc3\ntail");
    });
}

#[gpui_kit::test]
fn only_the_latest_large_sort_applies(cx: &mut TestAppContext) {
    let text = "b\na\n".repeat(1500) + "c";
    let (pad, cx) = start(cx, &text);
    pad.update_in(cx, |p, w, cx| {
        p.dispatch("EDIT_SORTLINES_LEXICOGRAPHIC_ASCENDING", w, cx);
        p.dispatch("EDIT_SORTLINES_LEXICOGRAPHIC_DESCENDING", w, cx);
    });
    cx.run_until_parked();
    pad.update_in(cx, |p, _, cx| {
        let expected = "c".to_owned() + &"\nb".repeat(1500) + &"\na".repeat(1500);
        assert_eq!(p.input().read(cx).value().as_str(), expected);
    });
}

#[test]
fn decimal_overflow_cannot_partially_sort_and_lengths_use_utf16_units() {
    let huge = "9".repeat(500);
    let mut lines = ["2", "1", huge.as_str()];
    assert_eq!(sorting::sort("SORTLINES_DECIMALDOT_ASCENDING", &mut lines, 0..0, 4), Err(2));
    assert_eq!(lines, ["2", "1", huge.as_str()]);
    let mut lines = ["aa", "😀", "猫", "β"];
    sorting::sort("SORTLINES_LENGTH_ASCENDING", &mut lines, 0..0, 4).unwrap();
    assert_eq!(lines, ["猫", "β", "aa", "😀"]);
}

#[test]
fn locale_comparison_uses_numeric_runs_and_language_specific_case_pairs() {
    use std::cmp::Ordering;
    let tr = sorting::collator("tr-TR").unwrap();
    assert_eq!(tr.compare("I", "ı"), Ordering::Equal);
    assert_eq!(tr.compare("İ", "i"), Ordering::Equal);
    assert_eq!(tr.compare("ı", "i"), Ordering::Less);
    let sv = sorting::collator("sv-SE").unwrap();
    assert_eq!(sv.compare("z", "å"), Ordering::Less);
    assert_eq!(sv.compare("ä", "ö"), Ordering::Less);
    assert_eq!(sv.compare("file2", "File10"), Ordering::Less);
}

#[gpui_kit::test]
fn locale_sort_tracks_the_exact_duplicate_line_and_keeps_final_newline(cx: &mut TestAppContext) {
    let (pad, cx) = start(cx, "x10\nx2\nx2\n");
    pad.update_in(cx, |p, w, cx| {
        p.highlight(8..8, cx);
        p.dispatch("EDIT_SORTLINES_LOCALE_ASCENDING", w, cx);
        assert_eq!(p.input().read(cx).value(), "x2\nx2\nx10\n");
        assert_eq!(p.input().read(cx).cursor(), 4);
        p.dispatch("EDIT_SORTLINES_LOCALE_DESCENDING", w, cx);
        assert_eq!(p.input().read(cx).value(), "x10\nx2\nx2\n");
        assert_eq!(p.input().read(cx).cursor(), 8);
    });
}

#[gpui_kit::test]
fn locale_sort_keeps_backward_line_selection_and_rejects_multiple_streams(cx: &mut TestAppContext) {
    let (pad, cx) = start(cx, "top\nx10\nx2\nend");
    pad.update_in(cx, |p, w, cx| {
        p.input().update(cx, |editor, cx| editor.set_selected_range_with_direction(5..10, true, cx));
        p.dispatch("EDIT_SORTLINES_LOCALE_ASCENDING", w, cx);
        assert_eq!(p.input().read(cx).value(), "top\nx2\nx10\nend");
        assert_eq!(p.input().read(cx).selected_range(), 4..11);
        assert_eq!(p.input().read(cx).cursor(), 4);
        p.select_ranges(vec![4..6, 7..10], cx);
        p.dispatch("EDIT_SORTLINES_LOCALE_DESCENDING", w, cx);
        assert_eq!(p.dialog, "message");
        assert_eq!(p.input().read(cx).value(), "top\nx2\nx10\nend");
    });
}
