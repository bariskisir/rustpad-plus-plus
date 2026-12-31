use crate::{
    editor::column::{self, Base, Content, Leading},
    foundation::{Settings, catalog},
    state::Pad,
};
use gpui_kit::{Entity, Focusable, TestAppContext, VisualTestContext};

fn setup<'a>(cx: &'a mut TestAppContext, value: &str, cursor: usize) -> (Entity<Pad>, &'a mut VisualTestContext) {
    catalog::init().unwrap();
    cx.update(gpui_kit::init);
    let (pad, cx) = cx.add_window_view(|w, cx| {
        Pad::new(Settings { updates: false, tabs: 4, ..Default::default() }, vec![], w, cx)
    });
    pad.update_in(cx, |pad, w, cx| {
        pad.replace(0..0, value.to_owned(), false, w, cx);
        pad.highlight(cursor..cursor, cx);
        pad.focus(w, cx);
    });
    cx.run_until_parked();
    (pad, cx)
}

#[test]
fn number_bases_repeat_padding_and_selection_order() {
    let input = "a b c d e";
    for (base, leading, expected) in [
        (Base::Hex, Leading::Zeros, "0F 0F 10 10 11"),
        (Base::Binary, Leading::Spaces, " 1111  1111 10000 10000 10001"),
        (Base::Octal, Leading::None, "17 17 20 20 21"),
        (Base::Decimal, Leading::None, "15 15 16 16 17"),
    ] {
        let content = Content::Numbers { base, initial: 15, step: 1, repeat: 2, upper: true, leading };
        let edit = column::replace(input, vec![8..9, 4..5, 0..1, 2..3, 6..7], &content).unwrap();
        assert_eq!(edit.value, expected);
        assert_eq!(edit.selected[0].end, expected.len());
        assert_eq!(edit.selected[2].start, 0);
    }
}

#[gpui_kit::test]
fn column_editor_pads_to_visual_column_until_last_line_and_undoes_once(cx: &mut TestAppContext) {
    let original = "keep\n\tabc\nx\n\tλ\n";
    let (pad, cx) = setup(cx, original, 6);
    cx.simulate_keystrokes("alt-c q enter");
    cx.run_until_parked();
    pad.update_in(cx, |pad, w, cx| {
        assert!(pad.dialog.is_empty());
        assert_eq!(pad.input().read(cx).value().as_str(), "keep\n\tqabc\nx   q\n\tqλ\n    q");
        assert!(pad.input().read(cx).focus_handle(cx).is_focused(w));
    });
    cx.simulate_keystrokes("ctrl-z");
    cx.run_until_parked();
    pad.update_in(cx, |pad, _, cx| assert_eq!(pad.input().read(cx).value().as_str(), original));
}

#[gpui_kit::test]
fn column_editor_numbers_rectangle_and_converts_fields(cx: &mut TestAppContext) {
    let (pad, cx) = setup(cx, "aαc\nbβd\ncγe\nlast", 1);
    cx.simulate_keystrokes("alt-shift-down alt-shift-down alt-shift-right alt-c alt-n 1 5 tab 1 tab 1 alt-h");
    pad.update_in(cx, |pad, w, cx| {
        assert_eq!(pad.dialog, "column");
        assert_eq!(pad.field(1, cx), "f");
        assert!(pad.status_metrics(cx).1.ends_with("Sel: 3x1 = 3"));
        assert_eq!(pad.selection().ranges.len(), 3);
        pad.column_option("hex", w, cx)
    });
    cx.simulate_keystrokes("down enter alt-l down enter enter");
    cx.run_until_parked();
    pad.update_in(cx, |pad, _, cx| {
        assert_eq!(pad.input().read(cx).value().as_str(), "a0Fc\nb10d\nc11e\nlast");
        assert_eq!(pad.selection().ranges.len(), 3);
    });
}

#[gpui_kit::test]
fn invalid_number_cancel_and_readonly_leave_buffer_untouched(cx: &mut TestAppContext) {
    let (pad, cx) = setup(cx, "before", 0);
    cx.simulate_keystrokes("alt-c alt-n alt-b 2 enter");
    pad.update_in(cx, |pad, _, _| {
        assert_eq!(pad.dialog, "column");
        assert!(!pad.message.is_empty());
    });
    cx.simulate_keystrokes("escape");
    pad.update_in(cx, |pad, w, cx| {
        pad.current().readonly = true;
        pad.dispatch("EDIT_COLUMNMODE", w, cx);
        assert!(pad.dialog.is_empty());
        assert_eq!(pad.input().read(cx).value().as_str(), "before");
    });
}

#[gpui_kit::test]
fn selection_skip_undo_wrap_and_column_order(cx: &mut TestAppContext) {
    let (pad, cx) = setup(cx, "cat CAT cat\ncat", 1);
    pad.update_in(cx, |pad, w, cx| {
        pad.dispatch("EDIT_MULTISELECTNEXTMATCHCASE", w, cx);
        assert_eq!(pad.input().read(cx).selected_range(), 0..3);
        for (id, expected) in [
            ("MULTISELECTNEXTMATCHCASE", vec![8..11, 0..3]),
            ("MULTISELECTSSKIP", vec![12..15, 0..3]),
            ("MULTISELECTNEXTMATCHCASE", vec![8..11, 12..15, 0..3]),
            ("MULTISELECTUNDO", vec![12..15, 0..3]),
        ] {
            pad.dispatch(&format!("EDIT_{id}"), w, cx);
            assert_eq!(pad.selection().ranges, expected, "{id}");
        }
        assert!(pad.status_metrics(cx).1.ends_with("Sel 2 : 6 | 2"));
        pad.dispatch("EDIT_COLUMNMODE", w, cx);
    });
    cx.simulate_keystrokes("alt-n 8 tab 1 enter");
    cx.run_until_parked();
    pad.update_in(cx, |pad, _, cx| {
        assert_eq!(pad.input().read(cx).value().as_str(), "8 CAT cat\n9");
        assert_eq!(pad.selection().ranges, [10..11, 0..1]);
    });
}

#[gpui_kit::test]
fn select_all_from_caret_and_cancel_pending_column_edit(cx: &mut TestAppContext) {
    let (pad, cx) = setup(cx, "aaa aaa\nAAA aaa", 5);
    pad.update_in(cx, |pad, w, cx| {
        pad.dispatch("EDIT_MULTISELECTALL", w, cx);
        assert_eq!(pad.selection().ranges.len(), 4);
        assert!(pad.status_metrics(cx).1.ends_with("Sel 4 : 12 | 2"));
        pad.open_column(w, cx);
        pad.fields[0].update(cx, |i, cx| i.set_value("replacement", w, cx));
        pad.apply_column(w, cx);
        pad.cancel(w, cx);
    });
    cx.run_until_parked();
    pad.update_in(cx, |pad, _, cx| assert_eq!(pad.input().read(cx).value().as_str(), "aaa aaa\nAAA aaa"));
}

#[gpui_kit::test]
fn escape_collapses_extra_selections_before_typing(cx: &mut TestAppContext) {
    let (pad, cx) = setup(cx, "aaa aaa", 0);
    pad.update_in(cx, |pad, w, cx| pad.dispatch("EDIT_MULTISELECTALL", w, cx));
    cx.simulate_keystrokes("escape k");
    cx.run_until_parked();
    pad.update_in(cx, |pad, _, cx| {
        assert!(pad.selection().ranges.is_empty());
        assert_eq!(pad.input().read(cx).value().as_str(), "aaa k");
    });
}

#[gpui_kit::test]
fn control_click_adds_and_removes_carets_and_respects_preferences(cx: &mut TestAppContext) {
    use gpui_kit::{Modifiers, MouseButton};
    let (pad, cx) = setup(cx, "first\nsecond\nthird", 0);
    let at = pad.update_in(cx, |pad, _, cx| pad.input().read(cx).range_to_bounds(&(6..6)).unwrap().center());
    let mods = Modifiers { control: true, ..Default::default() };
    let click = |cx: &mut VisualTestContext| {
        cx.simulate_mouse_down(at, MouseButton::Left, mods);
        cx.simulate_mouse_up(at, MouseButton::Left, mods);
        cx.run_until_parked();
    };
    click(cx);
    pad.update_in(cx, |pad, _, _| assert_eq!(pad.selection().ranges, [6..6, 0..0]));
    click(cx);
    pad.update_in(cx, |pad, w, cx| {
        assert_eq!(pad.selection().ranges.len(), 1);
        assert_eq!(pad.input().read(cx).cursor(), 0);
        pad.toggle_option("CHECK_MULTISELECTION", w, cx);
        assert!(!pad.option_active("CHECK_COLUMN2MULTIEDITING"));
        assert!(!pad.option_checked("CHECK_COLUMN2MULTIEDITING"));
    });
    click(cx);
    cx.simulate_keystrokes("x");
    pad.update_in(cx, |pad, w, cx| {
        assert_eq!(pad.input().read(cx).value(), "first\nxsecond\nthird");
        pad.toggle_option("CHECK_MULTISELECTION", w, cx);
        assert!(pad.option_active("CHECK_COLUMN2MULTIEDITING"));
        assert!(!pad.option_checked("CHECK_COLUMN2MULTIEDITING"));
    });
}

#[gpui_kit::test]
fn rectangle_navigation_obeys_convert_to_multiple_editing(cx: &mut TestAppContext) {
    let (pad, cx) = setup(cx, "abc\ndef", 0);
    cx.simulate_keystrokes("alt-shift-down right x");
    cx.run_until_parked();
    pad.update_in(cx, |pad, w, cx| {
        assert_eq!(pad.input().read(cx).value(), "axbc\ndxef");
        pad.toggle_option("CHECK_COLUMN2MULTIEDITING", w, cx);
        pad.highlight(0..0, cx);
    });
    cx.simulate_keystrokes("alt-shift-down right y");
    cx.run_until_parked();
    pad.update_in(cx, |pad, _, cx| assert_eq!(pad.input().read(cx).value(), "ayxbc\ndxef"));
}

#[gpui_kit::test]
fn multiline_paste_repeats_the_whole_clipboard_at_every_selection(cx: &mut TestAppContext) {
    let (pad, cx) = setup(cx, "abc\ndef", 0);
    pad.update_in(cx, |pad, _, cx| {
        pad.select_ranges(vec![5..6, 1..2], cx);
        pad.copy("猫\r\nz".into(), cx);
    });
    cx.simulate_keystrokes("ctrl-v");
    cx.run_until_parked();
    pad.update_in(cx, |pad, w, cx| {
        assert_eq!(pad.input().read(cx).value(), "a猫\nzc\nd猫\nzf");
        assert_eq!(pad.selection().ranges, [14..14, 6..6]);
        pad.dispatch("EDIT_UNDO", w, cx);
    });
    cx.run_until_parked();
    pad.update_in(cx, |pad, w, cx| {
        assert_eq!(pad.input().read(cx).value(), "abc\ndef");
        pad.select_ranges(vec![0..0, 4..4], cx);
        pad.copy("x\ry".into(), cx);
        pad.dispatch("EDIT_PASTE", w, cx);
    });
    cx.run_until_parked();
    pad.update_in(cx, |pad, w, cx| {
        assert_eq!(pad.input().read(cx).value(), "x\nyabc\nx\nydef");
        pad.current().readonly = true;
        pad.dispatch("EDIT_PASTE", w, cx);
    });
    cx.simulate_keystrokes("ctrl-v");
    cx.run_until_parked();
    pad.update_in(cx, |pad, _, cx| assert_eq!(pad.input().read(cx).value(), "x\nyabc\nx\nydef"));
}
