use crate::{
    editor::changes::Kind,
    foundation::{Settings, catalog},
    state::Pad,
};
use gpui_kit::{Entity, TestAppContext, VisualTestContext};

fn start(cx: &mut TestAppContext) -> (Entity<Pad>, &mut VisualTestContext) {
    catalog::init().unwrap();
    cx.update(gpui_kit::init);
    cx.add_window_view(|w, cx| Pad::new(Settings { updates: false, ..Default::default() }, vec![], w, cx))
}

#[gpui_kit::test]
fn change_navigation_skips_whole_blocks_and_wraps(cx: &mut TestAppContext) {
    let (pad, cx) = start(cx);
    pad.update_in(cx, |pad, w, cx| {
        pad.add(None, "a\nb\nc\nd\ne\nf".into(), pad.settings.new_format(), None, w, cx);
        pad.replace(8..9, "文".into(), false, w, cx);
        pad.replace(2..3, "β\nλ".into(), false, w, cx);
        pad.replace(12..15, "".into(), false, w, cx);
    });
    cx.run_until_parked();
    pad.update_in(cx, |pad, w, cx| {
        let marks = pad.doc().changes.marks();
        assert_eq!(marks[0].range, 2..7);
        assert_eq!(marks[1].range, 12..12);
        assert_eq!(pad.doc().changes.adjacent(0, false), Some(1));
        assert_eq!(pad.doc().changes.adjacent(1, false), Some(5));
        assert_eq!(pad.doc().changes.adjacent(5, true), Some(2));
        assert_eq!(pad.doc().changes.adjacent(2, true), Some(5));
        pad.highlight(2..2, cx);
        pad.dispatch("SEARCH_CHANGED_NEXT", w, cx);
        assert_eq!(pad.input().read(cx).cursor(), 12);
        pad.dispatch("SEARCH_CHANGED_PREV", w, cx);
        assert_eq!(pad.input().read(cx).cursor(), 5);
        pad.dispatch("SEARCH_CLEAR_CHANGE_HISTORY", w, cx);
        assert!(pad.doc().changes.marks().is_empty());
        assert!(pad.doc().changed());
    });
}

#[gpui_kit::test]
fn saved_undo_redo_and_reload_use_document_history(cx: &mut TestAppContext) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("example.txt");
    std::fs::write(&path, "abc").unwrap();
    let (pad, cx) = start(cx);
    pad.update_in(cx, |pad, w, cx| pad.open_paths(vec![path.clone()], w, cx));
    cx.run_until_parked();
    pad.update_in(cx, |pad, w, cx| pad.replace(1..2, "猫".into(), false, w, cx));
    cx.run_until_parked();
    pad.update_in(cx, |pad, w, cx| {
        assert_eq!(pad.doc().changes.marks()[0].kind, Kind::Modified);
        pad.dispatch("FILE_SAVE", w, cx);
    });
    cx.run_until_parked();
    pad.update_in(cx, |pad, _, _| assert_eq!(pad.doc().changes.marks()[0].kind, Kind::Saved));
    for (undo, redo) in [("ctrl-z", "ctrl-y"), ("cmd-z", "cmd-shift-z")] {
        cx.simulate_keystrokes(undo);
        cx.run_until_parked();
        pad.update_in(cx, |pad, _, cx| {
            assert_eq!(pad.input().read(cx).value(), "abc", "{undo}");
            assert_eq!(pad.doc().changes.marks()[0].kind, Kind::Origin);
        });
        cx.simulate_keystrokes(redo);
        cx.run_until_parked();
        pad.update_in(cx, |pad, _, cx| {
            assert_eq!(pad.input().read(cx).value(), "a猫c", "{redo}");
            assert_eq!(pad.doc().changes.marks()[0].kind, Kind::Saved);
        });
    }
    pad.update_in(cx, Pad::reload);
    cx.run_until_parked();
    pad.update_in(cx, |pad, _, _| assert!(pad.doc().changes.marks().is_empty()));
}

#[gpui_kit::test]
fn both_history_options_and_cancel_keep_the_same_editor(cx: &mut TestAppContext) {
    let (pad, cx) = start(cx);
    cx.simulate_keystrokes("a b c");
    pad.update_in(cx, |pad, w, cx| {
        assert_eq!(pad.doc().changes.marks()[0].range, 0..3);
        pad.open_form(false, w, cx);
        pad.show_page(6, w, cx);
        for key in ["CHECK_CHANGHISTORYMARGIN", "CHECK_CHANGHISTORYINDICATOR"] {
            assert!(pad.option_active(key));
            pad.toggle_option(key, w, cx);
        }
        assert!(pad.enabled("SEARCH_CHANGED_NEXT", cx));
        pad.toggle_option("CHECK_CHANGHISTORYINDICATOR", w, cx);
        assert!(!pad.enabled("SEARCH_CHANGED_NEXT", cx));
        pad.cancel(w, cx);
        assert!(pad.enabled("SEARCH_CHANGED_NEXT", cx));
        assert_eq!(pad.doc().changes.marks()[0].range, 0..3);
    });
}

#[gpui_kit::test]
fn saving_keeps_later_changes_pending(cx: &mut TestAppContext) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("edit.txt");
    std::fs::write(&path, "abc").unwrap();
    let (pad, cx) = start(cx);
    pad.update_in(cx, |pad, w, cx| pad.open_paths(vec![path.clone()], w, cx));
    cx.run_until_parked();
    pad.update_in(cx, |pad, w, cx| {
        pad.replace(0..1, "x".into(), false, w, cx);
        pad.dispatch("FILE_SAVE", w, cx);
        pad.replace(2..3, "z".into(), false, w, cx);
    });
    cx.run_until_parked();
    pad.update_in(cx, |pad, _, cx| {
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "xbc");
        assert_eq!(pad.input().read(cx).value(), "xbz");
        let marks = pad.doc().changes.marks();
        assert_eq!(marks[0].kind, Kind::Saved);
        assert_eq!(marks[1].kind, Kind::Modified);
    });
}

#[gpui_kit::test]
fn clearing_shared_changes_clears_undo_and_keeps_bookmarks(cx: &mut TestAppContext) {
    let (pad, cx) = start(cx);
    pad.update_in(cx, |pad, w, cx| {
        pad.add(None, "one\ntwo".into(), pad.settings.new_format(), None, w, cx);
        pad.dispatch("VIEW_CLONE_TO_ANOTHER_VIEW", w, cx);
        pad.replace(0..3, "abc".into(), false, w, cx);
    });
    cx.run_until_parked();
    pad.update_in(cx, |pad, w, cx| {
        assert_eq!(pad.doc().changes.marks().len(), 1);
        pad.set_bookmarks([1].into(), "abc\ntwo", cx);
        pad.mark(1, std::iter::once(0..2).collect::<Vec<_>>(), cx);
        pad.highlight(1..2, cx);
        pad.dispatch("SEARCH_CLEAR_CHANGE_HISTORY", w, cx);
        assert_eq!(pad.input().read(cx).selected_range(), 2..2);
    });
    cx.simulate_keystrokes("ctrl-z");
    cx.run_until_parked();
    pad.update_in(cx, |pad, _, cx| {
        assert!(pad.doc().changes.marks().is_empty());
        assert_eq!(pad.doc().bookmarks.get_ranges(cx), std::iter::once(4..7).collect::<Vec<_>>());
        assert_eq!(pad.doc().marks[1].get_ranges(cx), std::iter::once(0..2).collect::<Vec<_>>());
        for editor in pad.doc().editors() {
            assert_eq!(editor.read(cx).value(), "abc\ntwo");
        }
    });
}
