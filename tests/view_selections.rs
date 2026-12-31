use crate::{
    foundation::{Settings, catalog},
    state::Pad,
};
use gpui_kit::{Entity, TestAppContext, VisualTestContext};

fn start(cx: &mut TestAppContext) -> (Entity<Pad>, &mut VisualTestContext) {
    catalog::init().unwrap();
    cx.update(gpui_kit::init);
    let (pad, cx) =
        cx.add_window_view(|w, cx| Pad::new(Settings { updates: false, ..Default::default() }, vec![], w, cx));
    pad.update_in(cx, |p, w, cx| {
        p.replace(0..0, "abc\ndef\nghi".into(), false, w, cx);
        p.highlight(1..1, cx);
        p.focus(w, cx);
    });
    cx.run_until_parked();
    (pad, cx)
}

#[gpui_kit::test]
fn clone_keeps_separate_selection_modes_and_status(cx: &mut TestAppContext) {
    let (pad, cx) = start(cx);
    cx.simulate_keystrokes("alt-shift-down alt-shift-right");
    pad.update_in(cx, |p, w, cx| {
        assert_eq!(p.selection().ranges, [1..2, 5..6]);
        p.dispatch("VIEW_CLONE_TO_ANOTHER_VIEW", w, cx);
        assert_eq!(p.selection().ranges, [1..2, 5..6]);
        p.collapse_selections(cx);
        p.select_ranges(vec![2..3, 10..11], cx);
    });
    cx.run_until_parked();
    pad.update_in(cx, |p, w, cx| {
        assert!(p.status_metrics(cx).1.ends_with("Sel 2 : 2 | 2"));
        p.dispatch("VIEW_SWITCHTO_OTHER_VIEW", w, cx);
        assert!(p.status_metrics(cx).1.ends_with("Sel: 2x1 = 2"));
        assert_eq!(p.selection().ranges, [1..2, 5..6]);
        p.dispatch("VIEW_RECT_DOWN", w, cx);
        assert_eq!(p.selection().ranges, [1..2, 5..6, 9..10]);
        p.dispatch("VIEW_SWITCHTO_OTHER_VIEW", w, cx);
        assert_eq!(p.selection().ranges, [2..3, 10..11]);
        assert!(p.selection().rectangle.is_none());
    });
}

#[gpui_kit::test]
fn inactive_carets_follow_edits_and_survive_closing_the_original(cx: &mut TestAppContext) {
    let (pad, cx) = start(cx);
    pad.update_in(cx, |p, w, cx| {
        p.dispatch("VIEW_CLONE_TO_ANOTHER_VIEW", w, cx);
        p.select_ranges(vec![5..5, 9..9], cx);
        p.dispatch("VIEW_SWITCHTO_OTHER_VIEW", w, cx);
        p.replace(0..0, "猫".into(), false, w, cx);
    });
    cx.run_until_parked();
    pad.update_in(cx, |p, w, cx| {
        assert!(p.selection().ranges.is_empty());
        assert_eq!(p.doc().selection_in(true).ranges, [8..8, 12..12]);
        p.dispatch("FILE_CLOSE", w, cx);
        assert!(p.doc().mirror.is_none());
        assert_eq!(p.selection().ranges, [8..8, 12..12]);
    });
    cx.run_until_parked();
    cx.simulate_keystrokes("q");
    cx.run_until_parked();
    pad.update_in(cx, |p, _, cx| assert_eq!(p.input().read(cx).value(), "猫abc\ndqef\ngqhi"));
}

#[gpui_kit::test]
fn repeated_delete_in_clone_preserves_short_lines_and_original_selection(cx: &mut TestAppContext) {
    let (pad, cx) = start(cx);
    pad.update_in(cx, |p, w, cx| {
        p.highlight(0..1, cx);
        p.dispatch("VIEW_CLONE_TO_ANOTHER_VIEW", w, cx);
        p.highlight(2..2, cx);
    });
    cx.run_until_parked();
    cx.simulate_keystrokes("alt-shift-down alt-shift-down delete delete");
    cx.run_until_parked();
    pad.update_in(cx, |p, w, cx| {
        assert_eq!(p.selection().ranges, [2..2, 5..5, 8..8]);
        assert_eq!(p.input().read(cx).value(), "ab\nde\ngh");
        p.dispatch("VIEW_SWITCHTO_OTHER_VIEW", w, cx);
        assert_eq!(p.input().read(cx).value(), "ab\nde\ngh");
        assert_eq!(p.input().read(cx).selected_range(), 0..1);
        assert!(p.selection().ranges.is_empty());
    });
}

#[gpui_kit::test]
fn rectangle_tracks_rows_inserted_in_the_other_view(cx: &mut TestAppContext) {
    let (pad, cx) = start(cx);
    cx.simulate_keystrokes("alt-shift-down alt-shift-right");
    pad.update_in(cx, |p, w, cx| {
        p.dispatch("VIEW_CLONE_TO_ANOTHER_VIEW", w, cx);
        p.replace(0..0, "xyz\n".into(), false, w, cx);
    });
    cx.run_until_parked();
    pad.update_in(cx, |p, w, cx| {
        p.dispatch("VIEW_SWITCHTO_OTHER_VIEW", w, cx);
        assert_eq!(p.selection().ranges, [5..6, 9..10]);
        p.dispatch("VIEW_RECT_DOWN", w, cx);
        assert_eq!(p.selection().ranges, [5..6, 9..10, 13..14]);
    });
}

#[gpui_kit::test]
fn typing_and_deleting_at_multiple_carets_preserves_the_text_between_them(cx: &mut TestAppContext) {
    let (pad, cx) = start(cx);
    pad.update_in(cx, |p, w, cx| {
        p.select_ranges(vec![4..7, 9..9], cx);
        p.dispatch("VIEW_CLONE_TO_ANOTHER_VIEW", w, cx);
        p.select_ranges(vec![10..10, 1..1], cx);
    });
    cx.run_until_parked();
    cx.simulate_keystrokes("q z");
    cx.run_until_parked();
    pad.update_in(cx, |p, _, cx| {
        assert_eq!(p.input().read(cx).value(), "aqzbc\ndef\nghqzi");
        assert_eq!(p.selection().ranges, [14..14, 3..3]);
        assert_eq!(p.doc().selection_in(false).ranges, [6..9, 11..11]);
    });
    cx.simulate_keystrokes("backspace");
    cx.run_until_parked();
    pad.update_in(cx, |p, w, cx| {
        assert_eq!(p.selection().ranges, [12..12, 2..2]);
        p.dispatch("VIEW_SWITCHTO_OTHER_VIEW", w, cx);
        assert_eq!(p.input().read(cx).value(), "aqbc\ndef\nghqi");
        assert_eq!(p.selection().ranges, [5..8, 10..10]);
    });
}

#[gpui_kit::test]
fn replacing_unicode_selections_preserves_order_until_escape(cx: &mut TestAppContext) {
    let (pad, cx) = start(cx);
    pad.update_in(cx, |p, w, cx| {
        p.replace(0..11, "猫ç-abc-😀".into(), false, w, cx);
        p.select_ranges(vec![10..14, 0..5], cx);
    });
    cx.run_until_parked();
    cx.simulate_keystrokes("z");
    cx.run_until_parked();
    pad.update_in(cx, |p, _, cx| {
        assert_eq!(p.input().read(cx).value(), "z-abc-z");
        assert_eq!(p.selection().ranges, [7..7, 1..1]);
    });
    cx.simulate_keystrokes("escape q");
    cx.run_until_parked();
    pad.update_in(cx, |p, _, cx| {
        assert_eq!(p.input().read(cx).value(), "z-abc-zq");
        assert!(p.selection().ranges.is_empty());
    });
}
