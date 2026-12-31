use crate::{
    app::{
        arguments::{Arguments, OpenOptions},
        instance::Inbox,
    },
    foundation::{Settings, catalog, session_file::SessionFile, xml},
    state::Pad,
};
use gpui_kit::TestAppContext;
use std::{fs, path::Path, thread, time::Duration};

#[test]
fn primary_window_receives_absolute_paths_and_locations_once() {
    let dir = tempfile::tempdir().unwrap();
    fs::create_dir(dir.path().join("backup")).unwrap();
    let inbox = Inbox::create(dir.path()).unwrap();
    let root = dir.path().to_owned();
    let worker = thread::spawn(move || {
        let options = OpenOptions { readonly: true, line: Some(4), column: Some(5), ..Default::default() };
        Inbox::send(&root, &["example file.rs".into()], &options).unwrap()
    });
    let mut received = vec![];
    for _ in 0..100 {
        received = inbox.receive().unwrap();
        if !received.is_empty() {
            break;
        }
        thread::sleep(Duration::from_millis(10));
    }
    assert!(worker.join().unwrap());
    assert_eq!(received.len(), 1);
    assert_eq!(received[0].paths[0], std::path::absolute("example file.rs").unwrap());
    assert!(received[0].options.readonly);
    assert_eq!(received[0].options.line, Some(4));
    assert_eq!(received[0].options.column, Some(5));
    assert!(inbox.receive().unwrap().is_empty());
    drop(inbox);
    assert!(Inbox::send(dir.path(), &[], &OpenOptions::default()).is_err());
}

#[test]
fn session_links_preserve_external_changes_and_unknown_metadata() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("source.rs");
    fs::write(&file, "code").unwrap();
    let session = dir.path().join("one.xml");
    let body = xml::session(&["source.rs".into()], 0);
    fs::write(&session, &body).unwrap();
    let loaded = SessionFile::load(&session).unwrap();
    assert_eq!(loaded.paths[0], file.canonicalize().unwrap());
    assert!(loaded.writable);
    let enriched = body.replace("<File filename", r#"<File lang="Rust" filename"#);
    fs::write(&session, &enriched).unwrap();
    assert!(loaded.update(&[], &Default::default()).is_err());
    let protected = SessionFile::load(&session).unwrap();
    assert!(!protected.writable);
    protected.update(&[], &Default::default()).unwrap();
    assert_eq!(fs::read_to_string(&session).unwrap(), enriched);
    fs::write(&session, "[\"source.rs\"]").unwrap();
    let list = SessionFile::load(&session).unwrap();
    assert_eq!(list.paths, loaded.paths);
    list.update(&[], &Default::default()).unwrap();
    assert_eq!(fs::read_to_string(&session).unwrap(), "[]");
}

fn init(cx: &mut TestAppContext) -> Settings {
    catalog::init().unwrap();
    cx.update(gpui_kit::init);
    Settings { updates: false, ..Default::default() }
}

#[gpui_kit::test]
fn multi_instance_options_and_panels_respect_isolation(cx: &mut TestAppContext) {
    let settings = init(cx);
    let (pad, cx) = cx.add_window_view(|w, cx| Pad::new(settings, vec![], w, cx));
    pad.update_in(cx, |pad, w, cx| {
        assert!(pad.option_checked("MONOINST_RADIO"));
        pad.open_form(false, w, cx);
        pad.show_page(18, w, cx);
        pad.toggle_option("MULTIINST_RADIO", w, cx);
        assert!(!pad.option_checked("MONOINST_RADIO"));
        pad.toggle_option("SESSIONININST_RADIO", w, cx);
        assert!(!pad.option_checked("MULTIINST_RADIO"));
        pad.answer("ok", w, cx);
        pad.dispatch("VIEW_DOCLIST", w, cx);
        pad.remember_panel();
        pad.workspace.panel.clear();
        pad.restore_panel(true, w, cx);
        assert!(pad.workspace.panel.is_empty());
        pad.restore_panel(false, w, cx);
        assert_eq!(pad.workspace.panel, "VIEW_DOCLIST");
        pad.workspace.panel.clear();
        pad.toggle_option("CHECK_DOCLIST", w, cx);
        pad.restore_panel(true, w, cx);
        assert_eq!(pad.workspace.panel, "VIEW_DOCLIST");
    });
}

#[gpui_kit::test]
fn linked_session_restores_active_file_and_saves_updated_tabs(cx: &mut TestAppContext) {
    let mut settings = init(cx);
    settings.options.insert("SESSIONININST_RADIO".into(), true);
    let dir = tempfile::tempdir().unwrap();
    let session = dir.path().join("project.xml");
    let files = ["first.rs", "second.rs"].map(|name| dir.path().join(name));
    for path in &files {
        fs::write(path, "fn main() {}").unwrap()
    }
    fs::write(&session, xml::session(&files, 0)).unwrap();
    let flags = Arguments::parse(["-openSession".into(), session.clone().into_os_string()]).unwrap();
    let (pad, cx) = cx.add_window_view(|w, cx| Pad::new(settings, vec![], w, cx));
    pad.update_in(cx, |pad, w, cx| pad.open_arguments(flags.paths, flags.docs, w, cx));
    cx.run_until_parked();
    pad.update_in(cx, |pad, w, cx| {
        assert_eq!(pad.docs.len(), 2);
        assert_eq!(pad.doc().name, "first.rs");
        assert!(pad.recovery.linked.is_some());
        pad.dispatch("FILE_CLOSE", w, cx);
        pad.dispatch("FILE_EXIT", w, cx);
    });
    cx.run_until_parked();
    let saved = SessionFile::load(&session).unwrap();
    assert_eq!(saved.paths.len(), 1);
    assert!(saved.paths[0].ends_with(Path::new("second.rs")));
    assert_eq!(saved.active, Some(saved.paths[0].clone()));
}

#[gpui_kit::test]
fn xml_sessions_preserve_both_views_and_crlf_selection_direction(cx: &mut TestAppContext) {
    let settings = init(cx);
    let root = tempfile::tempdir().unwrap();
    let file = root.path().join("session.xml");
    fs::write(root.path().join("shared.txt"), "a\r\nπβ\r\nend").unwrap();
    fs::write(root.path().join("other.rs"), "fn main() {}").unwrap();
    let original = r#"<RustpadPlus><Session activeView="1">
    <mainView activeIndex="1">
    <File filename="shared.txt" startPos="0" endPos="1" lang="Rust" wordWrap="yes" tabColourId="3" tabPinned="yes"><Mark line="1"/></File>
    <File filename="other.rs" userReadOnly="yes"/>
    </mainView>
    <subView activeIndex="0">
    <File filename="shared.txt" startPos="7" endPos="3" lang="Rust" wordWrap="yes" tabColourId="3" tabPinned="yes"><Mark line="1"/></File>
    </subView></Session></RustpadPlus>"#;
    fs::write(&file, original).unwrap();
    let flags = Arguments::parse(["-openSession".into(), file.clone().into_os_string()]).unwrap();
    assert_eq!(flags.paths.len(), 2);
    let (pad, cx) = cx.add_window_view(|w, cx| Pad::new(settings, vec![], w, cx));
    pad.update_in(cx, |pad, w, cx| pad.open_arguments(flags.paths, flags.docs, w, cx));
    cx.run_until_parked();
    let layout = pad.update_in(cx, |pad, _, cx| {
        assert!(pad.workspace.right_active);
        assert_eq!(pad.docs.len(), 2);
        assert_eq!(pad.visible_doc(false).unwrap().name, "other.rs");
        assert!(pad.visible_doc(false).unwrap().readonly);
        assert_eq!(pad.doc().language, "RUST");
        assert_eq!(pad.doc().color, 4);
        assert!(pad.checked("VIEW_WRAP"));
        assert!(!pad.visible_doc(false).unwrap().wrap);
        assert!(pad.doc().pinned);
        assert_eq!(pad.input().read(cx).selected_range(), 2..6);
        assert_eq!(pad.input().read(cx).cursor(), 2);
        assert_eq!(pad.doc().input.read(cx).selected_range(), 0..1);
        pad.session_layout(cx)
    });
    assert_eq!(layout.views[1][0].marks, [1]);
    assert_eq!(layout.views[1][0].wrap, Some(true));
    assert_eq!(layout.views[0][1].wrap, Some(false));
    assert_eq!(layout.views[1][0].anchor, 7);
    assert_eq!(layout.views[1][0].cursor, 3);
    assert_eq!(layout.selected, [1, 0]);
    assert!(layout.right);
    let output = root.path().join("saved.xml");
    fs::write(&output, layout.xml()).unwrap();
    let saved = SessionFile::load(&output).unwrap();
    assert!(saved.writable);
    assert_eq!(saved.paths.len(), 2);
    assert_eq!(saved.layout.as_ref().unwrap().xml(), layout.xml());
    assert_eq!(fs::read_to_string(file).unwrap(), original);
}
