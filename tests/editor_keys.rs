use crate::{
    editor::word,
    foundation::{Settings, catalog},
    state::{Pad, mapper::editor::COMMANDS},
};
use gpui_kit::{Entity, TestAppContext, VisualTestContext, component::input::Rope};

fn start<'a>(cx: &'a mut TestAppContext, text: &str) -> (Entity<Pad>, &'a mut VisualTestContext) {
    catalog::init().unwrap();
    cx.update(gpui_kit::init);
    let (pad, cx) =
        cx.add_window_view(|w, cx| Pad::new(Settings { updates: false, ..Default::default() }, vec![], w, cx));
    pad.update_in(cx, |pad, w, cx| {
        pad.replace(0..0, text.into(), false, w, cx);
        pad.highlight(0..0, cx)
    });
    cx.run_until_parked();
    (pad, cx)
}

#[test]
fn word_part_navigation_separates_acronyms_numbers_and_identifiers() {
    let text = Rope::from("HTTPServer42_abc+ışık");
    let mut index = 0;
    for expected in [4, 10, 12, 16, 17, 23, text.len()] {
        index = word::navigate(&text, index, "WORDPARTRIGHT", "");
        assert_eq!(index, expected);
    }
    for expected in [23, 17, 16, 13, 10, 4, 0] {
        index = word::navigate(&text, index, "WORDPARTLEFT", "");
        assert_eq!(index, expected);
    }
    assert_eq!(word::navigate(&text, 0, "WORDRIGHT", "+"), text.len());
}

#[gpui_kit::test]
fn mapper_exposes_editor_definitions_and_rebinds_native_arrows(cx: &mut TestAppContext) {
    let (pad, cx) = start(cx, "aβc");
    pad.update_in(cx, |pad, w, cx| {
        pad.open_mapper(4, w, cx);
        let m = &pad.workspace.mapper;
        assert_eq!(m.visible.len(), 96);
        for (&index, &(name, _, _)) in m.visible.iter().zip(COMMANDS) {
            assert_eq!(m.rows[index].name, name)
        }
        pad.mapper_select("SCI_CHARRIGHT");
        pad.mapper_action("modify", w, cx);
    });
    cx.simulate_keystrokes("ctrl-alt-k enter escape right");
    pad.update_in(cx, |pad, _, cx| assert_eq!(pad.input().read(cx).cursor(), 0));
    cx.simulate_keystrokes("ctrl-alt-k ctrl-alt-k");
    pad.update_in(cx, |pad, w, cx| {
        assert_eq!(pad.input().read(cx).cursor(), 3);
        pad.open_mapper(4, w, cx);
        pad.mapper_select("EDIT_UNDO");
        let m = &pad.workspace.mapper;
        let row = m.current().unwrap();
        assert_eq!(row.name, "SCI_UNDO");
        assert!(row.keys.iter().any(|s| s == "Alt+Backspace"));
        assert!(m.conflicts(&row.keys).is_empty());
    });
}

#[gpui_kit::test]
fn home_end_word_and_direction_follow_the_active_caret(cx: &mut TestAppContext) {
    let (pad, cx) = start(cx, "  foo bar\n  βeta");
    for (key, expected) in [
        ("home", 2),
        ("home", 0),
        ("end", 9),
        ("ctrl-left", 6),
        ("ctrl-left", 2),
        ("ctrl-right", 6),
        ("ctrl-end", 17),
        ("home", 12),
    ] {
        cx.simulate_keystrokes(key);
        pad.update_in(cx, |pad, _, cx| assert_eq!(pad.input().read(cx).cursor(), expected, "{key}"));
    }
    cx.simulate_keystrokes("ctrl-shift-right");
    pad.update_in(cx, |pad, w, cx| {
        assert_eq!(pad.input().read(cx).selected_range(), 12..17);
        pad.dispatch("SCI_SWAPMAINANCHORCARET", w, cx);
        assert_eq!(pad.input().read(cx).cursor(), 12);
    });
    cx.simulate_keystrokes("shift-home");
    pad.update_in(cx, |pad, _, cx| assert_eq!(pad.input().read(cx).selected_range(), 10..17));
}

#[gpui_kit::test]
fn unbound_editor_actions_operate_on_the_target_line_and_respect_read_only(cx: &mut TestAppContext) {
    let (pad, cx) = start(cx, "first\nabc");
    pad.update_in(cx, |pad, w, cx| {
        pad.highlight(6..6, cx);
        pad.dispatch("SCI_DELETEBACKNOTLINE", w, cx);
        pad.dispatch("SCI_LINEDUPLICATE", w, cx);
        assert_eq!(pad.input().read(cx).value().as_str(), "first\nabc\nabc");
        assert_eq!(pad.input().read(cx).cursor(), 6);
        pad.select_ranges(vec![0..5, 6..9, 10..13], cx);
        pad.dispatch("SCI_ROTATESELECTION", w, cx);
        assert_eq!(pad.input().read(cx).selected_range(), 6..9);
        pad.current().readonly = true;
        pad.dispatch("SCI_CLEARALL", w, cx);
        assert_eq!(pad.input().read(cx).value().as_str(), "first\nabc\nabc");
    });
}

#[gpui_kit::test]
fn key_picker_cancel_and_accept_do_not_dispatch_a_command(cx: &mut TestAppContext) {
    let (pad, cx) = start(cx, "");
    pad.update_in(cx, |pad, w, cx| {
        pad.open_mapper(0, w, cx);
        pad.mapper_select("FILE_NEW");
        pad.answer("modify", w, cx);
    });
    cx.simulate_keystrokes("f4 down escape");
    pad.update_in(cx, |pad, _, _| assert_eq!(pad.workspace.mapper.edit.as_ref().unwrap().label(), "Ctrl+N"));
    cx.simulate_keystrokes("f4 k enter");
    pad.update_in(cx, |pad, _, _| {
        assert_eq!(pad.workspace.mapper.edit.as_ref().unwrap().label(), "Ctrl+K");
        assert!(pad.settings.shortcuts.is_empty());
        assert_eq!(pad.docs.len(), 1);
    });
    cx.simulate_keystrokes("enter escape ctrl-k");
    pad.update_in(cx, |pad, _, _| assert_eq!(pad.docs.len(), 2));
}

#[gpui_kit::test]
fn undo_redo_shortcuts_share_history_with_menu_commands(cx: &mut TestAppContext) {
    let (pad, cx) = start(cx, "");
    cx.simulate_keystrokes("a b c");
    for (undo, redo) in [("ctrl-z", "ctrl-y"), ("alt-backspace", "ctrl-shift-z")] {
        cx.simulate_keystrokes(undo);
        cx.run_until_parked();
        pad.update_in(cx, |pad, _, cx| assert_eq!(pad.input().read(cx).value(), ""));
        cx.simulate_keystrokes(redo);
        cx.run_until_parked();
        pad.update_in(cx, |pad, _, cx| assert_eq!(pad.input().read(cx).value(), "abc"));
    }
    pad.update_in(cx, |pad, w, cx| pad.dispatch("EDIT_UNDO", w, cx));
    cx.run_until_parked();
    pad.update_in(cx, |pad, _, cx| assert_eq!(pad.input().read(cx).value(), ""));
    cx.simulate_keystrokes("ctrl-y");
    cx.run_until_parked();
    pad.update_in(cx, |pad, _, cx| assert_eq!(pad.input().read(cx).value(), "abc"));
}

#[gpui_kit::test]
fn rotating_main_selection_remembers_each_direction_and_keeps_all_carets(cx: &mut TestAppContext) {
    let (pad, cx) = start(cx, "ab 猫 cd");
    pad.update_in(cx, |pad, w, cx| {
        pad.select_ranges(vec![0..2, 3..6, 7..9], cx);
        for (command, expected) in [
            ("SCI_SWAPMAINANCHORCARET", 0),
            ("SCI_ROTATESELECTION", 6),
            ("SCI_ROTATESELECTION", 9),
            ("SCI_SWAPMAINANCHORCARET", 7),
            ("SCI_ROTATESELECTION", 0),
            ("SCI_ROTATESELECTION", 6),
            ("SCI_ROTATESELECTION", 7),
            ("SCI_SWAPMAINANCHORCARET", 9),
        ] {
            pad.dispatch(command, w, cx);
            assert_eq!(pad.input().read(cx).cursor(), expected);
        }
    });
    cx.simulate_keystrokes("z");
    cx.run_until_parked();
    pad.update_in(cx, |pad, _, cx| {
        assert_eq!(pad.input().read(cx).value(), "z z z");
        assert_eq!(pad.selection().ranges, [5..5, 1..1, 3..3]);
    });
}

#[gpui_kit::test]
fn scroll_caret_reveals_only_the_main_selection_without_losing_the_others(cx: &mut TestAppContext) {
    let (pad, cx) = start(cx, &"abc\n".repeat(600));
    pad.update_in(cx, |pad, _, cx| {
        pad.select_ranges(vec![0..1, 2000..2001], cx);
        pad.input().update(cx, |editor, cx| editor.set_scroll_y_f64(-1000., cx));
    });
    cx.run_until_parked();
    pad.update_in(cx, |pad, w, cx| {
        assert!(pad.input().read(cx).scroll_y_f64() < -100.);
        pad.dispatch("SCI_SCROLLCARET", w, cx);
    });
    cx.run_until_parked();
    pad.update_in(cx, |pad, w, cx| {
        assert_eq!(pad.input().read(cx).scroll_y_f64(), 0.);
        pad.dispatch("SCI_ROTATESELECTION", w, cx);
    });
    cx.run_until_parked();
    pad.update_in(cx, |pad, w, cx| {
        assert_eq!(pad.input().read(cx).scroll_y_f64(), 0.);
        pad.dispatch("SCI_SCROLLCARET", w, cx);
    });
    cx.run_until_parked();
    pad.update_in(cx, |pad, _, cx| assert!(pad.input().read(cx).visible_row_range().unwrap().contains(&500)));
    cx.simulate_keystrokes("z");
    cx.run_until_parked();
    pad.update_in(cx, |pad, _, cx| {
        let text = pad.input().read(cx).value();
        assert!(text.starts_with("zbc"));
        assert!(text[2000..].starts_with("zbc"));
    });
}

#[gpui_kit::test]
fn horizontal_keys_move_and_extend_each_caret_with_its_own_anchor(cx: &mut TestAppContext) {
    let (pad, cx) = start(cx, "  abc def\n  xyz uvw");
    pad.update_in(cx, |pad, _, cx| pad.select_ranges(vec![13..13, 3..3], cx));
    for (key, expected) in [
        ("home", [12..12, 2..2]),
        ("end", [19..19, 9..9]),
        ("ctrl-left", [16..16, 6..6]),
        ("shift-home", [12..16, 2..6]),
        ("shift-right", [13..16, 3..6]),
        ("ctrl-shift-right", [15..16, 5..6]),
        ("right", [16..16, 6..6]),
        ("shift-end", [16..19, 6..9]),
    ] {
        cx.simulate_keystrokes(key);
        cx.run_until_parked();
        pad.update_in(cx, |pad, _, _| assert_eq!(pad.selection().ranges, expected, "{key}"));
    }
    cx.simulate_keystrokes("q");
    cx.run_until_parked();
    pad.update_in(cx, |pad, _, cx| assert_eq!(pad.input().read(cx).value(), "  abc q\n  xyz q"));
}

#[gpui_kit::test]
fn unicode_arrow_moves_merge_coincident_carets_before_typing(cx: &mut TestAppContext) {
    let (pad, cx) = start(cx, "猫a😀\nβc");
    pad.update_in(cx, |pad, _, cx| pad.select_ranges(vec![8..8, 3..3, 11..11], cx));
    cx.simulate_keystrokes("shift-left");
    pad.update_in(cx, |pad, _, _| assert_eq!(pad.selection().ranges, [4..8, 0..3, 9..11]));
    cx.simulate_keystrokes("end");
    pad.update_in(cx, |pad, _, _| assert_eq!(pad.selection().ranges, [8..8, 12..12]));
    cx.simulate_keystrokes("x");
    cx.run_until_parked();
    pad.update_in(cx, |pad, _, cx| assert_eq!(pad.input().read(cx).value(), "猫a😀x\nβcx"));
}
