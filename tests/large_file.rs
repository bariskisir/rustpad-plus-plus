use crate::{
    foundation::{Settings, catalog, large_file::Opening},
    state::Pad,
};
use gpui_kit::TestAppContext;

#[test]
fn warning_accounts_for_editor_reserve_and_user_choice() {
    let mut settings = Settings::default();
    let opening = settings.large_file_opening();
    let limit = i32::MAX as u64 - (1 << 20);
    assert!(opening.decide(limit, |_, _| panic!()));
    assert!(!opening.decide(limit + 1, |_, _| false));
    assert_eq!(opening.decide(limit + 1, |_, _| true), usize::BITS > 32);
    assert!(!Opening::Skip.decide(u64::MAX, |_, _| panic!()));
    settings.options.insert("CHECK_PERFORMANCE_SUPPRESS2GBWARNING".into(), true);
    assert_eq!(settings.large_file_opening().decide(u64::MAX, |_, _| panic!()), usize::BITS > 32);
}

#[gpui_kit::test]
fn declining_disk_read_preserves_unsaved_session_content(cx: &mut TestAppContext) {
    catalog::init().unwrap();
    cx.update(gpui_kit::init);
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("draft.txt");
    std::fs::write(&path, "disk").unwrap();
    let (pad, cx) =
        cx.add_window_view(|w, cx| Pad::new(Settings { updates: false, ..Default::default() }, vec![], w, cx));
    pad.update_in(cx, |pad, w, cx| {
        let option = "CHECK_PERFORMANCE_SUPPRESS2GBWARNING";
        pad.open_form(false, w, cx);
        pad.show_page(20, w, cx);
        assert!(pad.option_active(option));
        pad.toggle_option(option, w, cx);
        assert!(matches!(pad.settings.large_file_opening(), Opening::Allow));
        pad.cancel(w, cx);
        assert!(matches!(pad.settings.large_file_opening(), Opening::Prompt(_)));
        pad.current().path = Some(path.clone());
        pad.replace(0..0, "draft".into(), false, w, cx);
        let mut tab = pad.snapshot(cx).tabs.remove(0);
        let draft = tab
            .clone()
            .recover_with(true, |p, size| {
                assert_eq!(p, path);
                assert_eq!(size, 4);
                false
            })
            .unwrap()
            .unwrap();
        assert_eq!(draft.content, "draft");
        assert!(draft.changed && draft.saved.is_empty());
        tab.draft = None;
        assert!(tab.recover_with(true, |_, _| false).unwrap().is_none());
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "disk");
    });
}
