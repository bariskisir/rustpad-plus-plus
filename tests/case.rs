use crate::{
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
        p.focus(w, cx);
    });
    cx.run_until_parked();
    (pad, cx)
}

#[gpui_kit::test]
fn uppercase_adjusts_selection_offsets_and_preserves_the_other_view(cx: &mut TestAppContext) {
    let (pad, cx) = start(cx, "ı gap abc");
    pad.update_in(cx, |p, w, cx| {
        p.select_ranges(vec![3..6, 9..9], cx);
        p.dispatch("VIEW_CLONE_TO_ANOTHER_VIEW", w, cx);
        p.select_ranges(vec![7..10, 0..2], cx);
        p.dispatch("SCI_SWAPMAINANCHORCARET", w, cx);
    });
    cx.run_until_parked();
    cx.simulate_keystrokes("ctrl-shift-u");
    cx.run_until_parked();
    pad.update_in(cx, |p, w, cx| {
        assert_eq!(p.input().read(cx).value(), "I gap ABC");
        assert_eq!(p.input().read(cx).cursor(), 6);
        assert_eq!(p.selection().ranges, [6..9, 0..1]);
        assert_eq!(p.doc().selection_in(false).ranges[0], 2..5);
        p.dispatch("EDIT_UNDO", w, cx);
    });
    cx.run_until_parked();
    pad.update_in(cx, |p, _, cx| assert_eq!(p.input().read(cx).value(), "ı gap abc"));
}

#[gpui_kit::test]
fn case_commands_process_each_selection_independently_and_keep_empty_carets(cx: &mut TestAppContext) {
    let (pad, cx) = start(cx, "aBc ! dEf");
    pad.update_in(cx, |p, _, cx| p.select_ranges(vec![4..4, 0..3, 6..9], cx));
    for (id, expected) in [
        ("EDIT_INVERTCASE", "AbC ! DeF"),
        ("EDIT_LOWERCASE", "abc ! def"),
        ("EDIT_SENTENCECASE_FORCE", "Abc ! Def"),
        ("EDIT_UPPERCASE", "ABC ! DEF"),
        ("EDIT_PROPERCASE_FORCE", "Abc ! Def"),
    ] {
        pad.update_in(cx, |p, w, cx| p.dispatch(id, w, cx));
        cx.run_until_parked();
        pad.update_in(cx, |p, _, cx| {
            assert_eq!(p.input().read(cx).value().as_str(), expected);
            assert_eq!(p.selection().ranges, [4..4, 0..3, 6..9]);
        });
    }
    pad.update_in(cx, |p, w, cx| {
        p.current().readonly = true;
        p.dispatch("EDIT_LOWERCASE", w, cx);
        assert_eq!(p.input().read(cx).value(), "Abc ! Def");
    });
}

#[gpui_kit::test]
fn rectangular_case_conversion_preserves_short_lines_and_column_mode(cx: &mut TestAppContext) {
    let (pad, cx) = start(cx, "abc\nx\ndef");
    pad.update_in(cx, |p, _, cx| p.highlight(1..1, cx));
    cx.simulate_keystrokes("alt-shift-down alt-shift-down alt-shift-right ctrl-shift-u");
    cx.run_until_parked();
    pad.update_in(cx, |p, _, cx| {
        assert_eq!(p.input().read(cx).value(), "aBc\nx\ndEf");
        assert_eq!(p.selection().ranges, [1..2, 5..5, 7..8]);
        assert!(p.selection().rectangle.is_some());
    });
}

#[gpui_kit::test]
fn insensitive_sort_preserves_letter_case_and_sorts_the_whole_buffer(cx: &mut TestAppContext) {
    let (pad, cx) = start(cx, "b\nZ\na");
    pad.update_in(cx, |p, w, cx| {
        p.dispatch("EDIT_SORTLINES_LEXICO_CASE_INSENS_ASCENDING", w, cx);
        assert_eq!(p.input().read(cx).value(), "a\nb\nZ");
        p.dispatch("EDIT_SORTLINES_LEXICO_CASE_INSENS_DESCENDING", w, cx);
        assert_eq!(p.input().read(cx).value(), "Z\nb\na");
    });
}

#[gpui_kit::test]
fn redaction_masks_spaces_and_tabs_but_preserves_line_breaks_and_gaps(cx: &mut TestAppContext) {
    let (pad, cx) = start(cx, "猫 \n\t gap 😀");
    pad.update_in(cx, |p, w, cx| {
        p.select_ranges(vec![0..6, 11..15], cx);
        p.dispatch("EDIT_REDACT_SELECTION", w, cx);
        assert_eq!(p.input().read(cx).value(), "██\n█ gap █");
        assert_eq!(p.selection().ranges, [0..10, 15..18]);
    });
    cx.simulate_modifiers_change(gpui_kit::Modifiers { shift: true, ..Default::default() });
    pad.update_in(cx, |p, w, cx| {
        p.dispatch("EDIT_REDACT_SELECTION", w, cx);
        assert_eq!(p.input().read(cx).value(), "●●\n● gap ●");
        p.current().format.encoding = "ANSI".into();
        p.dispatch("EDIT_REDACT_SELECTION", w, cx);
        assert_eq!(p.input().read(cx).value(), "..\n. gap .");
    });
    cx.simulate_modifiers_change(gpui_kit::Modifiers::default());
    pad.update_in(cx, |p, w, cx| {
        p.dispatch("EDIT_REDACT_SELECTION", w, cx);
        assert_eq!(p.input().read(cx).value(), "##\n# gap #");
    });
}

#[test]
fn proper_case_recognizes_contractions_and_quoted_words() {
    use crate::editor::lines::case;
    let text = "don't stop ‘hello’ hE’S d‘ART 4'x x-ray";
    assert_eq!(case("PROPERCASE_FORCE", text), "Don't Stop ‘Hello’ He’s D‘art 4'x X-Ray");
    assert_eq!(case("PROPERCASE_BLEND", text), "Don't Stop ‘Hello’ HE’S D‘ART 4'x X-Ray");
}

#[test]
fn sentence_case_handles_soft_breaks_paragraphs_domains_and_pronouns() {
    use crate::editor::lines::case;
    let text = "hI\nTHERE. rustPAD.dev! i think i can. i'm here\r\nstill here\r\n\r\nnext";
    assert_eq!(
        case("SENTENCECASE_FORCE", text),
        "Hi\nthere. Rustpad.dev! I think I can. I'm here\r\nstill here\r\n\r\nNext"
    );
    assert_eq!(
        case("SENTENCECASE_BLEND", text),
        "HI\nTHERE. RustPAD.dev! I think I can. I'm here\r\nstill here\r\n\r\nNext"
    );
    assert_eq!(
        case("SENTENCECASE_FORCE", "ok?yes (i am) and \"i am\"\n\nnew"),
        "Ok?yes (I am) and \"I am\"\n\nNew"
    );
}
