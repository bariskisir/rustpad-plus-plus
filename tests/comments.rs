use crate::{
    editor::comments::Action,
    foundation::{Settings, catalog, udl},
    state::Pad,
};
use gpui_kit::{Entity, TestAppContext, VisualTestContext};

fn start<'a>(cx: &'a mut TestAppContext, lang: &str, value: &str) -> (Entity<Pad>, &'a mut VisualTestContext) {
    catalog::init().unwrap();
    cx.update(gpui_kit::init);
    let (pad, cx) =
        cx.add_window_view(|w, cx| Pad::new(Settings { updates: false, ..Default::default() }, vec![], w, cx));
    pad.update_in(cx, |p, w, cx| {
        p.current().language = lang.into();
        p.replace(0..0, value.into(), false, w, cx);
        p.highlight(0..0, cx);
        p.focus(w, cx);
    });
    cx.run_until_parked();
    (pad, cx)
}

#[test]
fn language_specific_line_comments() {
    catalog::init().unwrap();
    for (lang, action, text, expected) in [
        ("RUST", Action::Toggle, "// a\n  b\n\t\n//c", "a\n  // b\n\t\nc"),
        ("BATCH", Action::Remove, "  rem test\nREMx", "  test\nx"),
        ("BAANC", Action::Add, " a\n\n  \nx", "| a\n|\n|  \n|x"),
        ("BAANC", Action::Remove, "| a\n|", " a\n"),
        ("FORTRAN_77", Action::Toggle, "  x\nC text", "C   x\ntext"),
        ("HTML", Action::Toggle, "  x\n<!--y-->\n ", "  <!-- x -->\ny\n "),
        ("CSS", Action::Toggle, "/* */\nx", "\n/* x */"),
        ("PYTHON", Action::Wrap, "a\n  b", "# a\n  # b"),
        ("PYTHON", Action::Unwrap, "# a\n  # b", "a\n  b"),
        ("SMALLTALK", Action::Unwrap, "\" x \" + \"y\"", "x + y"),
        ("RUST", Action::Unwrap, "/* a /* b */ c */", "a b c"),
    ] {
        let edit = action.apply(text, 0..text.len(), catalog::language(lang)).unwrap();
        let mut output = text.to_owned();
        output.replace_range(edit.range, &edit.value);
        assert_eq!(output, expected, "{lang} {text:?}");
        assert!(output.get(edit.selected).is_some());
    }
    for action in [Action::Toggle, Action::Add, Action::Remove, Action::Wrap, Action::Unwrap] {
        assert!(action.apply("x", 0..1, catalog::language("TEXT")).is_none());
    }
}

#[gpui_kit::test]
fn toggling_mixed_lines_keeps_the_original_selection_direction(cx: &mut TestAppContext) {
    let original = "  α\n// b\n\nlast";
    let (pad, cx) = start(cx, "RUST", original);
    pad.update_in(cx, |p, _, cx| {
        p.input().update(cx, |i, cx| i.set_selected_range_with_direction(2..11, true, cx));
    });
    cx.simulate_keystrokes("ctrl-q");
    pad.update_in(cx, |p, _, cx| {
        assert_eq!(p.input().read(cx).value(), "  // α\nb\n\nlast");
        assert_eq!(p.input().read(cx).selected_range(), 5..11);
        assert_eq!(p.input().read(cx).cursor(), 5);
    });
    cx.simulate_keystrokes("ctrl-z");
    pad.update_in(cx, |p, _, cx| assert_eq!(p.input().read(cx).value(), original));
}

#[gpui_kit::test]
fn line_shortcuts_force_and_remove_one_level_at_a_time(cx: &mut TestAppContext) {
    let (pad, cx) = start(cx, "RUST", "x\n  // 猫");
    pad.update_in(cx, |p, _, cx| p.highlight(7..7, cx));
    cx.simulate_keystrokes("ctrl-k");
    pad.update_in(cx, |p, _, cx| {
        assert_eq!(p.input().read(cx).value(), "x\n  // // 猫");
        assert_eq!(p.input().read(cx).selected_range(), 10..10);
    });
    cx.simulate_keystrokes("ctrl-shift-k");
    pad.update_in(cx, |p, _, cx| {
        assert_eq!(p.input().read(cx).value(), "x\n  // 猫");
        assert_eq!(p.input().read(cx).cursor(), 7);
    });
}

#[gpui_kit::test]
fn wrapping_without_selection_skips_indentation_and_selects_the_body(cx: &mut TestAppContext) {
    let (pad, cx) = start(cx, "HTML", "x\n  猫\ny");
    pad.update_in(cx, |p, _, cx| p.highlight(3..3, cx));
    cx.simulate_keystrokes("ctrl-shift-q");
    pad.update_in(cx, |p, w, cx| {
        assert_eq!(p.input().read(cx).value(), "x\n  <!-- 猫 -->\ny");
        assert_eq!(p.input().read(cx).selected_range(), 9..12);
        p.dispatch("EDIT_BLOCK_UNCOMMENT", w, cx);
        assert_eq!(p.input().read(cx).value(), "x\n  猫\ny");
        assert_eq!(p.input().read(cx).selected_range(), 4..7);
    });
}

#[gpui_kit::test]
fn unwrapping_around_a_caret_leaves_neighbouring_comments_untouched(cx: &mut TestAppContext) {
    let (pad, cx) = start(cx, "CPP", "/*a*/ /* b /* c */ d */ /*e*/");
    pad.update_in(cx, |p, w, cx| {
        p.highlight(14..14, cx);
        p.dispatch("EDIT_BLOCK_UNCOMMENT", w, cx);
        assert_eq!(p.input().read(cx).value(), "/*a*/ b c d /*e*/");
        assert_eq!(p.input().read(cx).selected_range(), 8..8);
    });
}

#[gpui_kit::test]
fn user_language_comments_keep_reversed_selection_and_respect_read_only(cx: &mut TestAppContext) {
    let (pad, cx) = start(cx, "UDL:Logic", "λ test");
    pad.update_in(cx, |p, w, cx| {
        let mut lang = udl::Language { name: "Logic".into(), ..Default::default() };
        lang.lists.insert("Comments".into(), "00# 03{{ 04}}".into());
        p.workspace.languages.languages.push(lang);
        p.input().update(cx, |i, cx| i.set_selected_range_with_direction(0..2, true, cx));
        p.dispatch("EDIT_STREAM_COMMENT", w, cx);
        assert_eq!(p.input().read(cx).value(), "{{ λ }} test");
        assert_eq!(p.input().read(cx).cursor(), 3);
        p.current().readonly = true;
        p.dispatch("EDIT_STREAM_UNCOMMENT", w, cx);
        assert_eq!(p.input().read(cx).value(), "{{ λ }} test");
        p.current().readonly = false;
        p.dispatch("EDIT_STREAM_UNCOMMENT", w, cx);
        assert_eq!(p.input().read(cx).selected_range(), 0..2);
        assert_eq!(p.input().read(cx).cursor(), 0);
    });
}

#[gpui_kit::test]
fn pending_uncomment_is_discarded_when_the_language_changes(cx: &mut TestAppContext) {
    let value = format!("/* {} */", "x".repeat(66000));
    let (pad, cx) = start(cx, "CPP", &value);
    pad.update_in(cx, |p, w, cx| {
        p.highlight(5..5, cx);
        p.dispatch("EDIT_STREAM_UNCOMMENT", w, cx);
        p.current().language = "TEXT".into();
    });
    cx.run_until_parked();
    pad.update_in(cx, |p, _, cx| assert_eq!(p.input().read(cx).value().as_str(), value));
}

#[gpui_kit::test]
fn removing_a_partial_last_marker_keeps_the_last_row_selected(cx: &mut TestAppContext) {
    let (pad, cx) = start(cx, "RUST", "// a\n// 猫");
    pad.update_in(cx, |p, w, cx| {
        p.highlight(0..6, cx);
        p.dispatch("EDIT_BLOCK_UNCOMMENT", w, cx);
        assert_eq!(p.input().read(cx).value(), "a\n猫");
        assert_eq!(p.input().read(cx).selected_range(), 0..5);
        p.dispatch("EDIT_BLOCK_COMMENT_SET", w, cx);
        assert_eq!(p.input().read(cx).value(), "// a\n// 猫");
    });
}
