use crate::{
    foundation::{Settings, catalog},
    state::Pad,
};
use gpui_kit::{Modifiers, MouseButton, TestAppContext, component::input::FoldRange, point, px};

#[gpui_kit::test]
fn margin_clicks_bookmark_and_select_lines(cx: &mut TestAppContext) {
    catalog::init().unwrap();
    cx.update(gpui_kit::init);
    let (pad, cx) =
        cx.add_window_view(|w, cx| Pad::new(Settings { updates: false, ..Default::default() }, vec![], w, cx));
    pad.update_in(cx, |pad, w, cx| {
        pad.add(None, "one\ntwo\nthree".into(), pad.settings.new_format(), None, w, cx);
        pad.highlight(1..1, cx);
    });
    cx.run_until_parked();
    let (mark, line) = pad.update_in(cx, |pad, _, cx| {
        let input = pad.input();
        let i = input.read(cx);
        let y = i.range_to_bounds(&(4..4)).unwrap().center().y;
        let left = i.input_bounds().left();
        (point(left + i.text_origin_offset().unwrap() - px(19.), y), point(left + px(6.), y))
    });
    for pos in [mark, line] {
        cx.simulate_mouse_down(pos, MouseButton::Left, Modifiers::default());
        cx.simulate_mouse_up(pos, MouseButton::Left, Modifiers::default());
        cx.run_until_parked();
        pad.update_in(cx, |pad, _, cx| {
            assert_eq!(pad.doc().bookmarks.get_ranges(cx)[0].start, 4);
            assert_eq!(pad.input().read(cx).selected_range(), if pos == mark { 1..1 } else { 4..8 });
        });
    }
}

#[gpui_kit::test]
fn fold_modifiers_apply_to_nested_ranges(cx: &mut TestAppContext) {
    catalog::init().unwrap();
    cx.update(gpui_kit::init);
    let (pad, cx) =
        cx.add_window_view(|w, cx| Pad::new(Settings { updates: false, ..Default::default() }, vec![], w, cx));
    pad.update_in(cx, |pad, w, cx| {
        pad.add(None, "outer\n  inner\n    item\n  tail\nend".into(), pad.settings.new_format(), None, w, cx);
        pad.dispatch("LANG_RUST", w, cx);
    });
    cx.run_until_parked();
    pad.update_in(cx, |pad, _, cx| {
        let input = pad.input();
        input.update(cx, |i, cx| {
            i.apply_highlighter_fold_candidates(vec![FoldRange::new(0, 4), FoldRange::new(1, 3)], cx)
        });
        pad.fold_click(0, Modifiers { control: true, ..Default::default() }, cx);
        assert!(input.read(cx).display_map().is_folded_at(0));
        pad.fold_click(0, Modifiers::default(), cx);
        assert!(input.read(cx).display_map().is_folded_at(1));
        pad.fold_click(0, Modifiers { shift: true, ..Default::default() }, cx);
        assert!(input.read(cx).display_map().folded_ranges().is_empty());
    });
}

#[gpui_kit::test]
fn keep_selection_on_right_click_applies_only_to_text(cx: &mut TestAppContext) {
    catalog::init().unwrap();
    cx.update(gpui_kit::init);
    let (pad, cx) =
        cx.add_window_view(|w, cx| Pad::new(Settings { updates: false, ..Default::default() }, vec![], w, cx));
    let option = "CHECK_RIGHTCLICKKEEPSSELECTION";
    pad.update_in(cx, |pad, w, cx| {
        assert!(pad.option_active(option));
        assert!(!pad.option_checked(option));
        pad.add(None, "abc\ndefghij".into(), pad.settings.new_format(), None, w, cx);
        pad.open_form(false, w, cx);
        pad.toggle_option(option, w, cx);
        assert!(pad.option_checked(option));
        pad.cancel(w, cx);
        assert!(!pad.option_checked(option));
        pad.toggle_option(option, w, cx);
        pad.highlight(0..3, cx);
        pad.focus(w, cx);
    });
    cx.run_until_parked();
    let (text, margin) = pad.update_in(cx, |pad, _, cx| {
        let input = pad.input();
        let i = input.read(cx);
        let at = i.range_to_bounds(&(6..7)).unwrap().center();
        (at, point(i.input_bounds().left() + i.text_origin_offset().unwrap() - px(19.), at.y))
    });
    let mods = Modifiers::default();
    cx.simulate_mouse_down(margin, MouseButton::Right, mods);
    cx.simulate_mouse_up(margin, MouseButton::Right, mods);
    pad.update_in(cx, |pad, _, cx| {
        assert_eq!(pad.menu.levels[0].0[0].id, "SEARCH_TOGGLE_BOOKMARK");
        assert_eq!(pad.input().read(cx).selected_range(), 0..3);
    });
    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
    cx.simulate_mouse_down(text, MouseButton::Right, mods);
    pad.update_in(cx, |pad, _, cx| {
        assert!(pad.workspace.right_down.is_some());
        assert_eq!(pad.input().read(cx).selected_range(), 0..3);
    });
    cx.simulate_mouse_up(text, MouseButton::Right, mods);
    cx.run_until_parked();
    pad.update_in(cx, |pad, _, cx| {
        assert!(pad.workspace.right_down.is_none());
        assert_eq!(pad.input().read(cx).selected_range(), 0..3);
    });
}
