use crate::{
    foundation::{
        Settings, catalog,
        clipboard::{Format, content},
    },
    state::Pad,
};
use gpui_kit::{Entity, TestAppContext, VisualTestContext};

fn start(cx: &mut TestAppContext) -> (Entity<Pad>, &mut VisualTestContext) {
    catalog::init().unwrap();
    cx.update(gpui_kit::init);
    let (pad, cx) =
        cx.add_window_view(|w, cx| Pad::new(Settings { updates: false, ..Default::default() }, vec![], w, cx));
    pad.update_in(cx, |p, w, cx| {
        p.replace(0..0, "a-b".into(), false, w, cx);
        p.highlight(1..2, cx);
        p.focus(w, cx);
    });
    cx.run_until_parked();
    (pad, cx)
}

#[test]
fn formatted_paste_keeps_source_markup_and_stops_at_the_terminator() {
    assert!(Format::parse("PASTE_AS_HTML") == Some(Format::Html));
    assert!(Format::parse("PASTE_AS_RTF") == Some(Format::Rtf));
    assert!(Format::parse("PASTE").is_none());
    assert_eq!(content(b"Version:1.0\r\n<html>x</html>\0tail").unwrap(), "Version:1.0\n<html>x</html>");
    assert_eq!(content(br"{\rtf1\ansi \b Bold}").unwrap(), r"{\rtf1\ansi \b Bold}");
    assert!(content(b"\0unused").is_none());
    assert!(content(b"").is_none());
}

#[gpui_kit::test]
fn paste_replaces_the_selection_and_undo_restores_it(cx: &mut TestAppContext) {
    let (pad, cx) = start(cx);
    pad.update_in(cx, |p, w, cx| {
        p.paste_formatted(|| Some("<b>猫</b>\r\n".as_bytes().to_vec()), w, cx);
    });
    cx.run_until_parked();
    pad.update_in(cx, |p, w, cx| {
        assert_eq!(p.input().read(cx).value(), "a<b>猫</b>\nb");
        assert_eq!(p.input().read(cx).cursor(), 12);
        p.dispatch("EDIT_UNDO", w, cx);
    });
    cx.run_until_parked();
    pad.update_in(cx, |p, _, cx| assert_eq!(p.input().read(cx).value(), "a-b"));
}

#[gpui_kit::test]
fn absent_format_and_read_only_paste_do_not_touch_the_selection(cx: &mut TestAppContext) {
    let (pad, cx) = start(cx);
    pad.update_in(cx, |p, w, cx| p.paste_formatted(|| None, w, cx));
    cx.run_until_parked();
    pad.update_in(cx, |p, w, cx| {
        p.current().readonly = true;
        p.dispatch("EDIT_PASTE_AS_HTML", w, cx);
        p.dispatch("EDIT_PASTE_AS_RTF", w, cx);
        assert!(p.dialog.is_empty());
        assert_eq!(p.input().read(cx).value(), "a-b");
        assert_eq!(p.input().read(cx).selected_range(), 1..2);
    });
}

#[gpui_kit::test]
fn stale_paste_cannot_overwrite_new_input_or_a_later_request(cx: &mut TestAppContext) {
    let (pad, cx) = start(cx);
    pad.update_in(cx, |p, w, cx| {
        p.paste_formatted(|| Some(b"old".to_vec()), w, cx);
        p.replace(1..2, "!".into(), true, w, cx);
    });
    cx.run_until_parked();
    pad.update_in(cx, |p, w, cx| {
        assert_eq!(p.input().read(cx).value(), "a!b");
        p.paste_formatted(|| Some(b"old".to_vec()), w, cx);
        p.paste_formatted(|| Some(b"new".to_vec()), w, cx);
    });
    cx.run_until_parked();
    pad.update_in(cx, |p, _, cx| assert_eq!(p.input().read(cx).value(), "anewb"));
}

#[gpui_kit::test]
fn switching_selections_or_tabs_cancels_formatted_paste(cx: &mut TestAppContext) {
    let (pad, cx) = start(cx);
    pad.update_in(cx, |p, w, cx| {
        p.paste_formatted(|| Some(b"old".to_vec()), w, cx);
        p.highlight(0..0, cx);
    });
    cx.run_until_parked();
    pad.update_in(cx, |p, w, cx| {
        assert_eq!(p.input().read(cx).value(), "a-b");
        p.paste_formatted(|| Some(b"old".to_vec()), w, cx);
        p.blank(w, cx);
    });
    cx.run_until_parked();
    pad.update_in(cx, |p, _, cx| {
        assert!(p.input().read(cx).value().is_empty());
        assert_eq!(p.docs[0].input.read(cx).value(), "a-b");
    });
}
