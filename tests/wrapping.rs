use crate::{
    foundation::{Settings, appearance::FORMS, catalog},
    state::Pad,
};
use gpui_kit::{TestAppContext, component::input::WrappingIndent};

#[gpui_kit::test]
fn defaults_only_affect_new_documents_and_restored_drafts_keep_their_choice(cx: &mut TestAppContext) {
    catalog::init().unwrap();
    cx.update(gpui_kit::init);
    let (pad, cx) =
        cx.add_window_view(|w, cx| Pad::new(Settings { updates: false, ..Default::default() }, vec![], w, cx));
    pad.update_in(cx, |p, w, cx| {
        p.replace(0..0, "first".into(), false, w, cx);
        p.dispatch("SETTING_PREFERENCE", w, cx);
        p.show_page(FORMS.iter().position(|page| page.title == "Editing 1").unwrap(), w, cx);
        assert!(p.option_checked("RADIO_LWALIGN"));
        assert!(p.option_active("RADIO_LWDEF"));
        p.toggle_option("RADIO_LWDEF", w, cx);
        p.toggle_option("CHECK_WORDWRAPBYDEFAULT", w, cx);
        p.answer("ok", w, cx);
        assert!(p.settings.wrap);
        assert!(!p.checked("VIEW_WRAP"));
        let saved: Settings = serde_json::from_slice(&serde_json::to_vec(&p.settings).unwrap()).unwrap();
        assert_eq!(saved.wrap_indent(), WrappingIndent::None);
        p.dispatch("FILE_NEW", w, cx);
        assert!(p.checked("VIEW_WRAP"));
        p.replace(0..0, "second".into(), false, w, cx);
        let session = p.snapshot(cx);
        let tabs = session.tabs.into_iter().map(|tab| tab.recover().unwrap().unwrap()).collect();
        p.restore_tabs(tabs, session.active, w, cx);
        assert!(p.checked("VIEW_WRAP"));
        p.dispatch("VIEW_TAB_PREV", w, cx);
        assert!(!p.checked("VIEW_WRAP"));
        p.toggle_option("RADIO_LWALIGN", w, cx);
        assert_eq!(p.settings.wrap_indent(), WrappingIndent::Same);
        assert!(!p.option_checked("RADIO_LWDEF"));
    });
}

#[gpui_kit::test]
fn cloned_editors_reflow_together_without_editing_text(cx: &mut TestAppContext) {
    catalog::init().unwrap();
    cx.update(gpui_kit::init);
    let (pad, cx) =
        cx.add_window_view(|w, cx| Pad::new(Settings { updates: false, ..Default::default() }, vec![], w, cx));
    let value = "    long line ".repeat(90);
    pad.update_in(cx, |p, w, cx| {
        p.replace(0..0, value.clone(), false, w, cx);
        p.dispatch("VIEW_CLONE_TO_ANOTHER_VIEW", w, cx);
        p.highlight(4..8, cx);
    });
    for wrap in [true, false] {
        cx.run_until_parked();
        pad.update_in(cx, |p, w, cx| p.dispatch("VIEW_WRAP", w, cx));
        cx.run_until_parked();
        pad.update_in(cx, |p, _, cx| {
            assert_eq!(p.checked("VIEW_WRAP"), wrap);
            assert_eq!(p.input().read(cx).selected_range(), 4..8);
            assert_eq!(p.doc().editors().count(), 2);
            for editor in p.doc().editors() {
                let state = editor.read(cx);
                assert_eq!(state.value().as_str(), value);
                assert_eq!(state.display_map().display_row_count() > 1, wrap);
            }
        });
    }
}

#[test]
fn large_file_policy_overrides_saved_and_default_wrap_on_open() {
    let mut settings = Settings { wrap: true, ..Default::default() };
    settings.options.insert("CHECK_PERFORMANCE_ENABLE".into(), true);
    settings.values.insert("EDIT_PERFORMANCE_FILESIZE".into(), "1".into());
    assert!(settings.document_wrap(12, None));
    assert!(!settings.document_wrap(12, Some(false)));
    assert!(!settings.document_wrap(1 << 20, None));
    assert!(!settings.document_wrap(1 << 20, Some(true)));
    settings.options.insert("CHECK_PERFORMANCE_DEACTIVATEWORDWRAP".into(), false);
    assert!(settings.document_wrap(1 << 20, Some(true)));
}
