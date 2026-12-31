use crate::{
    foundation::{
        Settings,
        appearance::{FORMS, PRESETS},
        catalog,
        session::Store,
    },
    state::Pad,
};
use gpui_kit::TestAppContext;
use std::fs;

fn init(cx: &mut TestAppContext) {
    catalog::init().unwrap();
    cx.update(gpui_kit::init)
}

#[test]
fn presets_and_defaults() {
    let s: Settings = serde_json::from_str("{}").unwrap();
    assert_eq!(FORMS.len(), 26);
    assert_eq!(FORMS[16].title, "Backup");
    assert_eq!(FORMS[24].title, "Telemetry");
    assert_eq!(FORMS[25].title, "Style Configurator");
    assert_eq!(PRESETS.keys().count(), 24);
    assert!(s.restore && s.snapshot);
    assert_eq!(s.backup_seconds, 7);
    assert_eq!(s.preset, "Default (stylers.xml)");
    assert_eq!(s.color("background"), Some(0xffffff));
    assert_eq!(s.color("foreground"), Some(0));
    let mut s = s;
    s.choose_preset("VS2019-Dark");
    assert_eq!(s.color("background"), Some(0x1e1e1e));
    assert_eq!(s.color("foreground"), Some(0xf0f0f0));
    assert_eq!(s.color("numbers"), Some(0x2b91af));
    assert_eq!(s.syntax_color("rust", "keyword"), Some(0xe67ddc));
    let s: Settings = serde_json::from_str(r#"{"snapshot":false,"backup_seconds":20}"#).unwrap();
    assert!(!s.snapshot);
    assert_eq!(s.backup_seconds, 20);
}

#[gpui_kit::test]
fn style_preview_and_backup_options(cx: &mut TestAppContext) {
    init(cx);
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(dir.path()).unwrap().unwrap();
    let (pad, cx) =
        cx.add_window_view(|w, cx| Pad::new(Settings { updates: false, ..Default::default() }, vec![], w, cx));
    pad.update_in(cx, |pad, w, cx| {
        pad.recovery.store = Some(store.clone());
        pad.dispatch("LANGSTYLE_CONFIG_DLG", w, cx);
        assert_eq!(pad.dialog, "style");
        pad.pick_choice("SWITCH2THEME_COMBO", "Bespin".into(), 0, w, cx);
        assert_ne!(pad.settings.color("background"), Some(0x1e1e1e));
        assert!(!pad.dark);
    });
    cx.run_until_parked();
    pad.update_in(cx, |pad, w, cx| {
        pad.answer("cancel", w, cx);
        assert_eq!(pad.settings.preset, "Default (stylers.xml)");
        pad.dispatch("LANGSTYLE_CONFIG_DLG", w, cx);
        pad.pick_choice("SWITCH2THEME_COMBO", "Bespin".into(), 0, w, cx);
        pad.answer("ok", w, cx);
    });
    cx.run_until_parked();
    let read =
        || serde_json::from_slice::<Settings>(&fs::read(dir.path().join("preferences.json")).unwrap()).unwrap();
    assert_eq!(read().preset, "Bespin");
    pad.update_in(cx, |pad, w, cx| pad.dispatch("SETTING_PREFERENCE", w, cx));
    pad.update_in(cx, |pad, w, cx| {
        use std::time::Duration;
        assert_eq!(pad.caret_blink().interval(), Some(Duration::from_millis(600)));
        pad.set_slider("CARETBLINKRATE_SLIDER", 1, cx);
        assert_eq!(pad.caret_blink().interval(), Some(Duration::from_millis(50)));
        pad.set_slider("CARETBLINKRATE_SLIDER", 50, cx);
        assert!(pad.caret_blink().is_steady());
        pad.set_slider("CARETBLINKRATE_SLIDER", 12, cx);
        assert!(pad.option_checked("RADIO_CLM_HILITE"));
        pad.toggle_option("RADIO_CLM_FRAME", w, cx);
        assert!(pad.option_checked("RADIO_CLM_FRAME"));
        assert!(!pad.option_checked("RADIO_CLM_HILITE"));
        pad.toggle_option("RADIO_CLM_NONE", w, cx);
        assert!(!pad.option_checked("RADIO_CLM_FRAME"));
        pad.toggle_option("RADIO_CLM_HILITE", w, cx);
    });
    for i in 0..25 {
        pad.update_in(cx, |pad, w, cx| pad.show_page(i, w, cx));
        cx.run_until_parked()
    }
    pad.update_in(cx, |pad, w, cx| {
        pad.show_page(16, w, cx);
        pad.toggle_option("RADIO_BKSIMPLE", w, cx);
        pad.fields[0].update(cx, |field, cx| field.set_value("11", w, cx));
        pad.answer("ok", w, cx)
    });
    cx.run_until_parked();
    assert_eq!(read().backup_seconds, 11);
    assert_eq!(read().backup_mode, 1)
}

#[gpui_kit::test]
fn application_exit_writes_latest_draft(cx: &mut TestAppContext) {
    init(cx);
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(dir.path()).unwrap().unwrap();
    let (pad, cx) =
        cx.add_window_view(|w, cx| Pad::new(Settings { updates: false, ..Default::default() }, vec![], w, cx));
    pad.update_in(cx, |pad, w, cx| {
        pad.recovery.store = Some(store.clone());
        pad.replace(0..0, "partial".into(), false, w, cx);
        pad.checkpoint(w, cx);
        pad.replace(0..7, "complete".into(), false, w, cx);
        pad.dispatch("FILE_EXIT", w, cx);
        assert!(pad.waiting);
        assert!(pad.dialog.is_empty());
    });
    cx.run_until_parked();
    assert_eq!(store.read().unwrap().unwrap().tabs[0].draft.as_deref(), Some("complete"))
}

#[gpui_kit::test]
fn exit_failure_and_disabled_backups_preserve_edits(cx: &mut TestAppContext) {
    init(cx);
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(dir.path()).unwrap().unwrap();
    fs::create_dir(dir.path().join("backup/session.json")).unwrap();
    let (pad, cx) =
        cx.add_window_view(|w, cx| Pad::new(Settings { updates: false, ..Default::default() }, vec![], w, cx));
    pad.update_in(cx, |pad, w, cx| {
        pad.recovery.store = Some(store.clone());
        pad.replace(0..0, "keep".into(), false, w, cx);
        pad.dispatch("FILE_EXIT", w, cx)
    });
    cx.run_until_parked();
    pad.update_in(cx, |pad, w, cx| {
        assert!(!pad.waiting);
        assert_eq!(pad.dialog, "message");
        pad.cancel(w, cx);
        pad.settings.snapshot = false;
        pad.dispatch("FILE_EXIT", w, cx);
        assert_eq!(pad.dialog, "close");
        pad.cancel(w, cx);
        assert_eq!(pad.input().read(cx).value().as_str(), "keep")
    })
}

#[gpui_kit::test]
fn keyboard_selects_a_language_and_cancels_the_dropdown(cx: &mut TestAppContext) {
    init(cx);
    let (pad, cx) =
        cx.add_window_view(|w, cx| Pad::new(Settings { updates: false, ..Default::default() }, vec![], w, cx));
    pad.update_in(cx, |pad, w, cx| {
        pad.open_form(true, w, cx);
        pad.open_combo("LANGUAGES_COMBO", cx);
        let items = pad.choices("LANGUAGES_COMBO", cx);
        assert_eq!(items[..5], ["Global Styles", "ADA", "ASN.1", "ASP", "ActionScript"]);
        pad.pick_choice("SWITCH2THEME_COMBO", "VS2019-Dark".into(), 1, w, cx);
        pad.open_combo("LANGUAGES_COMBO", cx);
        let items = pad.choices("LANGUAGES_COMBO", cx);
        assert_eq!(items[..4], ["Global Styles", "ADA", "ASN.1", "ActionScript"]);
    });
    cx.simulate_keystrokes("down down enter");
    pad.update_in(cx, |pad, _, cx| {
        assert_eq!(pad.dialog, "style");
        assert_eq!(pad.workspace.form.language, "ASN.1");
        pad.open_combo("LANGUAGES_COMBO", cx);
    });
    cx.simulate_keystrokes("home escape");
    pad.update_in(cx, |pad, _, _| {
        assert_eq!(pad.dialog, "style");
        assert_eq!(pad.workspace.form.language, "ASN.1");
        assert!(pad.workspace.form.dropdown.is_empty());
    });
    cx.simulate_keystrokes("escape");
    pad.update_in(cx, |pad, _, _| assert!(pad.dialog.is_empty()));
}

#[gpui_kit::test]
fn page_keys_preview_and_cancel_without_editing_document(cx: &mut TestAppContext) {
    init(cx);
    let (pad, cx) =
        cx.add_window_view(|w, cx| Pad::new(Settings { updates: false, ..Default::default() }, vec![], w, cx));
    pad.update_in(cx, |pad, w, cx| pad.open_form(false, w, cx));
    cx.simulate_keystrokes("end up");
    pad.update_in(cx, |pad, w, cx| {
        assert_eq!(pad.workspace.form.page, 23);
        pad.show_page(18, w, cx);
        pad.toggle_option("DATETIMEFORMAT_REVERSEORDER_CHECK", w, cx);
    });
    cx.simulate_keystrokes("home down");
    pad.update_in(cx, |pad, _, _| {
        assert_eq!(pad.workspace.form.page, 1);
        assert!(pad.settings.enabled("DATETIMEFORMAT_REVERSEORDER_CHECK"));
    });
    cx.simulate_keystrokes("escape");
    pad.update_in(cx, |pad, _, cx| {
        assert!(pad.dialog.is_empty());
        assert!(!pad.settings.enabled("DATETIMEFORMAT_REVERSEORDER_CHECK"));
        assert!(pad.input().read(cx).value().is_empty());
    });
}

#[gpui_kit::test]
fn new_document_code_pages(cx: &mut TestAppContext) {
    init(cx);
    let (pad, cx) =
        cx.add_window_view(|w, cx| Pad::new(Settings { updates: false, ..Default::default() }, vec![], w, cx));
    pad.update_in(cx, |pad, w, cx| {
        pad.open_form(false, w, cx);
        pad.show_page(7, w, cx);
        let choices = pad.choices("COMBO_OTHERCP", cx);
        assert_eq!(choices.len(), 46);
        assert_eq!(choices[4], "Windows-1254");
        pad.toggle_option("RADIO_OTHERCP", w, cx);
        pad.pick_choice("COMBO_OTHERCP", choices[4].clone(), 4, w, cx);
        assert!(!pad.option_checked("RADIO_UTF8_NO_BOM"));
        assert_eq!(pad.control_value("COMBO_OTHERCP"), "Windows-1254");
        pad.answer("ok", w, cx);
        pad.dispatch("FILE_NEW", w, cx);
        assert_eq!(pad.doc().format.encoding, "WIN_1254");
        assert_eq!(pad.doc().format.encode("Ğış").unwrap(), [0xd0, 0xfd, 0xfe]);
        pad.toggle_option("RADIO_UTF8_NO_BOM", w, cx);
        assert_eq!(pad.settings.new_format().encoding, "AS_UTF_8");
        assert_eq!(pad.doc().format.encoding, "WIN_1254");
    });
}

#[gpui_kit::test]
fn open_ansi_setting_only_affects_plain_ascii_without_a_bom(cx: &mut TestAppContext) {
    init(cx);
    let dir = tempfile::tempdir().unwrap();
    let paths = ["plain", "unicode", "bom"].map(|name| dir.path().join(name));
    fs::write(&paths[0], "abc").unwrap();
    fs::write(
        &paths[1], "ç
",
    )
    .unwrap();
    fs::write(&paths[2], "﻿abc").unwrap();
    let (pad, cx) =
        cx.add_window_view(|w, cx| Pad::new(Settings { updates: false, ..Default::default() }, vec![], w, cx));
    pad.update_in(cx, |pad, w, cx| {
        assert!(pad.option_checked("CHECK_OPENANSIASUTF8"));
        pad.toggle_option("CHECK_OPENANSIASUTF8", w, cx);
        pad.toggle_option("RADIO_F_UNIX", w, cx);
        pad.open_paths(paths.to_vec(), w, cx);
    });
    cx.run_until_parked();
    pad.update_in(cx, |pad, _, _| {
        let encodings = pad.docs.iter().map(|doc| doc.format.encoding.as_str()).collect::<Vec<_>>();
        assert_eq!(encodings, ["ANSI", "AS_UTF_8", "UTF_8"]);
        assert!(pad.docs.iter().all(|doc| doc.format.eol
            == "
"));
    });
}
