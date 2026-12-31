use crate::{
    editor::{
        encoding::{Format, decode, read},
        search::{Cancellation, OpenFiles, Query},
    },
    foundation::{Settings, catalog},
    state::Pad,
};
use gpui_kit::TestAppContext;
use std::fs;

const RUSSIAN: &str = "Съешь ещё этих мягких французских булок, да выпей чаю. Привет, мир!";
const TURKISH: &str = "İstanbul'da bugün güneşli bir gün. Öğrenciler öğleden sonra kütüphaneye gidecek.";
const JAPANESE: &str = "日本語の文章を正しく読み込むために文字コードを確認します。東京は晴れです。";

fn encoded(text: &str, encoding: &str) -> Vec<u8> {
    Format { encoding: encoding.into(), eol: "\r\n" }.encode(text).unwrap()
}

#[test]
fn legacy_detection_preserves_the_text_and_original_bytes() {
    for (language, page) in [(RUSSIAN, "WIN_1251"), (TURKISH, "WIN_1254"), (JAPANESE, "SHIFT_JIS")] {
        let text = format!("{language}\n{language}\n");
        let bytes = encoded(&text, page);
        let (value, format) = read(&bytes, true).unwrap();
        assert_eq!(value, text, "{page} decoded as {}", format.encoding);
        assert_eq!(format.encode(&value).unwrap(), bytes);
        assert_eq!(read(&bytes, false).unwrap().1.encoding, "ANSI");
        assert_eq!(decode(&bytes, Some(page)).unwrap().0, text);
    }
}

#[test]
fn unicode_detection_is_independent_of_code_page_guessing() {
    for page in ["UTF_8", "AS_UTF_8", "UTF_16BE", "UTF_16LE", "UTF_16LE_NOBOM"] {
        let text = "title\n猫 λ\n";
        let bytes = encoded(text, page);
        for detect in [false, true] {
            let (value, format) = read(&bytes, detect).unwrap();
            assert_eq!(value, text);
            assert_eq!(format.encoding, page);
            assert_eq!(format.encode(&value).unwrap(), bytes);
        }
    }
    assert!(read(&[0xff, 0xfe, 0], true).is_err());
    assert!(read(&[0xef, 0xbb, 0xbf, 0xff], true).is_err());
    assert!(read(b"X\0\0\0\0\0\0\0", true).unwrap().0.contains('\0'));
}

#[gpui_kit::test]
fn autodetection_preference_applies_to_subsequent_opens_without_reinterpreting_tabs(cx: &mut TestAppContext) {
    catalog::init().unwrap();
    cx.update(gpui_kit::init);
    let root = tempfile::tempdir().unwrap();
    let paths = ["one.txt", "two.txt"].map(|name| root.path().join(name));
    let bytes = encoded(RUSSIAN, "WIN_1251");
    for path in &paths {
        fs::write(path, &bytes).unwrap();
    }
    let (pad, cx) =
        cx.add_window_view(|w, cx| Pad::new(Settings { updates: false, ..Default::default() }, vec![], w, cx));
    pad.update_in(cx, |p, w, cx| {
        assert!(p.option_active("CHECK_DETECTENCODING"));
        assert!(p.option_checked("CHECK_DETECTENCODING"));
        p.open_paths(vec![paths[0].clone()], w, cx);
    });
    cx.run_until_parked();
    pad.update_in(cx, |p, w, cx| {
        assert_eq!(p.input().read(cx).value(), RUSSIAN);
        assert_eq!(p.doc().format.encoding, "WIN_1251");
        p.toggle_option("CHECK_DETECTENCODING", w, cx);
        assert!(!p.option_checked("CHECK_DETECTENCODING"));
        p.open_paths(vec![paths[1].clone()], w, cx);
    });
    cx.run_until_parked();
    pad.update_in(cx, |p, _, cx| {
        assert_eq!(p.doc().format.encoding, "ANSI");
        assert_ne!(p.input().read(cx).value(), RUSSIAN);
        assert_eq!(p.docs[0].input.read(cx).value(), RUSSIAN);
        assert_eq!(p.docs.len(), 2);
    });
}

#[test]
fn folder_search_and_replacement_share_detection_and_preserve_code_pages() {
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("example.txt");
    let original = format!("{RUSSIAN}\n");
    let data = encoded(&original, "WIN_1251");
    fs::write(&path, &data).unwrap();
    let query = Query {
        directory: root.path().display().to_string(),
        filter: "*.txt".into(),
        find: "Привет".into(),
        replace: "Здравствуй".into(),
        ..Default::default()
    };
    let open = OpenFiles::new();
    let stop = Cancellation::default();
    let mut settings = Settings::default();
    settings.options.insert("CHECK_DETECTENCODING".into(), false);
    assert!(query.files_with(&open, &stop, None, false).unwrap().0.is_empty());
    assert_eq!(query.replace_files(&open, &settings, &stop, None).unwrap().count, 0);
    assert_eq!(fs::read(&path).unwrap(), data);
    settings.options.insert("CHECK_DETECTENCODING".into(), true);
    assert_eq!(query.files_with(&open, &stop, None, true).unwrap().0.len(), 1);
    assert_eq!(query.replace_files(&open, &settings, &stop, None).unwrap().count, 1);
    let expected = original.replace(&query.find, &query.replace);
    assert_eq!(fs::read(&path).unwrap(), encoded(&expected, "WIN_1251"));
}

#[test]
fn mixed_endings_preserve_logical_lines_and_first_ending() {
    for (raw, expected, eol) in [
        ("α\r\nβ\rγ\n\n", "α\nβ\nγ\n\n", "\r\n"),
        ("猫\r\r\n🐈", "猫\n\n🐈", "\r"),
        ("a\nb\rc\r\n", "a\nb\nc\n", "\n"),
    ] {
        let (text, format) = read(raw.as_bytes(), true).unwrap();
        assert_eq!(text, expected);
        assert_eq!(format.eol, eol);
    }
}
