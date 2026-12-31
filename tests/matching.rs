use crate::{
    editor::{braces::Brace, search::Cancellation, tags::Markup},
    foundation::{Settings, catalog},
    state::Pad,
};
use gpui_kit::{TestAppContext, component::input::Rope};

#[test]
fn matching_respects_lexer_context_unicode_and_left_priority() {
    catalog::init().unwrap();
    let lookup = |value: &str, caret, lang: &str| {
        let text = Rope::from(value);
        let brace = Brace::near(&text, caret)?;
        let other = brace.opposite(&text, lang, true, &Cancellation::default())?;
        Some((other, brace.range(other)))
    };
    assert_eq!(lookup("λ(a[b])", 2, "TEXT"), Some((7, 2..8)));
    assert_eq!(lookup("()[]", 2, "TEXT"), Some((0, 0..2)));
    assert_eq!(lookup("<a>", 1, "HTML"), None);
    assert_eq!(lookup("λ[()]", 2, "TEXT"), Some((5, 2..6)));
    let code = "fn main() { /* } */ let s = \"}\"; // }\n if x { y(); } }";
    let left = code.find('{').unwrap();
    let right = code.len() - 1;
    assert_eq!(lookup(code, left, "RUST"), Some((right, left..code.len())));
    assert_eq!(lookup(code, code.len(), "RUST"), Some((left, left..code.len())));
    assert_eq!(lookup(code, left, "TEXT").unwrap().0, code.find('}').unwrap());
    assert_eq!(lookup("[(]", 2, "TEXT"), None);
}

#[test]
fn closing_and_opening_tags_resolve_nested_elements_and_attributes() {
    let markup = Markup { case_sensitive: true, attributes: true, embedded: false };
    let sample = r#"<x:node name="λ > 1" b = 'two' c=3><x:node/><x:node></x:node><!-- </x:node> --><![CDATA[</x:node>]]></x:node>"#;
    let text = Rope::from(sample);
    for caret in [1, sample.find("1\"").unwrap(), sample.len() - 1] {
        let result = markup.find(&text, caret, &Cancellation::default()).unwrap();
        let values =
            |ranges: Vec<std::ops::Range<usize>>| ranges.into_iter().map(|r| &sample[r]).collect::<Vec<_>>();
        assert_eq!(values(result.tags), ["<x:node", ">", "</x:node>"]);
        assert_eq!(values(result.attributes), ["name=\"λ > 1\"", "b = 'two'", "c=3"]);
    }
    let found = markup.find(&text, sample.find("/>").unwrap(), &Cancellation::default()).unwrap();
    assert_eq!(&sample[found.tags[1].clone()], "/>");
    for caret in [0, sample.len(), sample.find("<!--").unwrap() + 8, sample.find("CDATA").unwrap() + 10] {
        assert!(markup.find(&text, caret, &Cancellation::default()).is_none());
    }
}

#[test]
fn tag_case_and_embedded_code_follow_preferences() {
    let html = Markup { case_sensitive: false, attributes: false, embedded: false };
    let stop = Cancellation::default();
    let text = Rope::from("<Div hidden id=hi></div>");
    assert!(html.find(&text, 2, &stop).unwrap().attributes.is_empty());
    assert!(Markup { case_sensitive: true, ..html }.find(&text, 2, &stop).is_none());
    for sample in
        ["<!-- <b></b> -->", "<?php echo '<b></b>'; ?>", "<% '<b></b>' %>", "<script>let s='<b></b>';</script>"]
    {
        let text = Rope::from(sample);
        let caret = sample.find("<b>").unwrap() + 1;
        assert!(html.find(&text, caret, &stop).is_none());
        assert!(Markup { embedded: true, ..html }.find(&text, caret, &stop).is_some());
    }
}

#[gpui_kit::test]
fn brace_shortcuts_and_unmatched_decorations(cx: &mut TestAppContext) {
    catalog::init().unwrap();
    cx.update(gpui_kit::init);
    let (pad, cx) =
        cx.add_window_view(|w, cx| Pad::new(Settings { updates: false, ..Default::default() }, vec![], w, cx));
    pad.update_in(cx, |pad, w, cx| {
        pad.replace(0..0, "λ(a[b]) }".into(), false, w, cx);
        pad.highlight(2..2, cx);
        pad.focus(w, cx);
    });
    cx.run_until_parked();
    pad.update_in(cx, |pad, _, cx| {
        assert!(pad.enabled("SEARCH_GOTOMATCHINGBRACE", cx));
        let mut ranges = pad.doc().decorations.matching.get_ranges(cx);
        ranges.sort_by_key(|r| r.start);
        assert_eq!(ranges, [2..3, 7..8]);
    });
    cx.simulate_keystrokes("ctrl-b");
    cx.run_until_parked();
    pad.update_in(cx, |pad, _, cx| assert_eq!(pad.input().read(cx).cursor(), 7));
    cx.simulate_keystrokes("ctrl-alt-b");
    cx.run_until_parked();
    pad.update_in(cx, |pad, _, cx| {
        assert_eq!(pad.input().read(cx).selected_range(), 4..7);
        pad.highlight(8..8, cx);
    });
    cx.simulate_keystrokes("ctrl-alt-b");
    cx.run_until_parked();
    pad.update_in(cx, |pad, _, cx| {
        assert_eq!(pad.input().read(cx).selected_range(), 2..8);
        pad.highlight(10..10, cx);
    });
    cx.run_until_parked();
    pad.update_in(cx, |pad, _, cx| {
        assert!(!pad.enabled("SEARCH_SELECTMATCHINGBRACES", cx));
        assert_eq!(pad.doc().decorations.matching.get_ranges(cx).first(), Some(&(9..10)));
    });
}

#[gpui_kit::test]
fn tag_preferences_update_open_editors_and_clear_stale_results(cx: &mut TestAppContext) {
    catalog::init().unwrap();
    cx.update(gpui_kit::init);
    let (pad, cx) =
        cx.add_window_view(|w, cx| Pad::new(Settings { updates: false, ..Default::default() }, vec![], w, cx));
    pad.update_in(cx, |pad, w, cx| {
        pad.dispatch("LANG_HTML", w, cx);
        pad.replace(0..0, "<h1 id='x'>hello</h1>".into(), false, w, cx);
        pad.highlight(2..2, cx);
    });
    cx.run_until_parked();
    pad.update_in(cx, |pad, w, cx| {
        assert_eq!(pad.doc().decorations.matching.get_ranges(cx).len(), 4);
        pad.toggle_option("CHECK_ENABLTAGATTRHILITE", w, cx);
    });
    cx.run_until_parked();
    pad.update_in(cx, |pad, w, cx| {
        assert_eq!(pad.doc().decorations.matching.get_ranges(cx).len(), 3);
        pad.toggle_option("CHECK_ENABLTAGSMATCHHILITE", w, cx);
        assert!(!pad.option_active("CHECK_ENABLTAGATTRHILITE"));
        assert!(!pad.option_active("CHECK_HIGHLITENONEHTMLZONE"));
    });
    cx.run_until_parked();
    pad.update_in(cx, |pad, _, cx| assert!(pad.doc().decorations.matching.get_ranges(cx).is_empty()));
}

#[test]
fn large_file_brace_restrictions_follow_the_threshold() {
    let mut settings = Settings::default();
    settings.values.insert("EDIT_PERFORMANCE_FILESIZE".into(), "1".into());
    let threshold = 1024 * 1024;
    assert!(settings.allows_brace_match(threshold - 1));
    assert!(!settings.allows_brace_match(threshold));
    settings.options.insert("CHECK_PERFORMANCE_ALLOWBRACEMATCH".into(), true);
    assert!(settings.allows_brace_match(threshold));
    settings.options.insert("CHECK_PERFORMANCE_ALLOWBRACEMATCH".into(), false);
    settings.options.insert("CHECK_PERFORMANCE_ENABLE".into(), false);
    assert!(settings.allows_brace_match(threshold));
}

#[gpui_kit::test]
fn pending_brace_jump_cannot_move_another_editor(cx: &mut TestAppContext) {
    catalog::init().unwrap();
    cx.update(gpui_kit::init);
    let (pad, cx) =
        cx.add_window_view(|w, cx| Pad::new(Settings { updates: false, ..Default::default() }, vec![], w, cx));
    pad.update_in(cx, |pad, w, cx| {
        pad.replace(0..0, "(testing)".into(), false, w, cx);
        pad.highlight(1..1, cx);
        pad.dispatch("SEARCH_GOTOMATCHINGBRACE", w, cx);
        pad.dispatch("FILE_NEW", w, cx);
        pad.replace(0..0, "something else".into(), false, w, cx);
        pad.highlight(1..1, cx);
    });
    cx.run_until_parked();
    pad.update_in(cx, |pad, _, cx| {
        assert_eq!(pad.input().read(cx).cursor(), 1);
        assert!(!pad.enabled("SEARCH_GOTOMATCHINGBRACE", cx));
        assert!(pad.doc().decorations.matching.get_ranges(cx).is_empty());
    });
}
