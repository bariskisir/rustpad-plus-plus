use crate::editor::{
    encoding::{Format, decode},
    lines,
    search::Query,
    tools,
};
use crate::foundation::{Settings, catalog, platform};
use std::{fs, path::Path};

#[test]
fn menu_assets_and_languages() {
    catalog::init().unwrap();
    for id in catalog::TOOLBAR.lines().filter(|id| !id.is_empty()) {
        assert!(catalog::command(id).is_some(), "{id}");
        for theme in ["light", "dark"] {
            let path = format!("assets/{theme}/{id}.png");
            assert!(fs::read(path).unwrap().starts_with(b"\x89PNG"));
        }
    }
    assert_eq!(catalog::detect(Path::new("app.rs")), "RUST");
    assert_eq!(catalog::detect(Path::new("script.py")), "PYTHON");
}
#[test]
fn text_encoding_roundtrip() {
    for encoding in ["AS_UTF_8", "UTF_8", "UTF_16BE", "UTF_16LE", "WIN_1254", "ISO_8859_9", "DOS_857"] {
        for eol in ["\n", "\r\n", "\r"] {
            let format = Format { encoding: encoding.into(), eol };
            let data = format.encode("Türkçe şĞ\n\ntext\n").unwrap();
            let (text, read) = decode(&data, Some(encoding)).unwrap();
            assert_eq!(text, "Türkçe şĞ\n\ntext\n");
            assert_eq!(format, read);
        }
    }
    assert!(decode(&[0xff, 0xfe, 1], None).is_err());
    assert!(Format { encoding: "ANSI".into(), ..Default::default() }.encode("🦀").is_err());
}
#[test]
fn all_encoding_commands_resolve() {
    catalog::init().unwrap();
    for menu in catalog::menus()[4].all() {
        if let Some(id) = menu.id.strip_prefix("FORMAT_") {
            let id = id.strip_prefix("CONV2_").unwrap_or(id);
            let format = Format { encoding: id.into(), ..Default::default() };
            let bytes = format.encode("Sample").unwrap_or_else(|e| panic!("{id}: {e}"));
            assert_eq!(decode(&bytes, Some(id)).unwrap().0, "Sample");
        }
    }
}
#[test]
fn editing_preserves_line_boundaries() {
    let mut lines = ["12", "2"];
    crate::editor::sorting::sort("SORTLINES_INTEGER_ASCENDING", &mut lines, 0..0, 4).unwrap();
    assert_eq!(lines, ["2", "12"]);
    let edit = |id, s| crate::editor::cleanup::Action::parse(id).unwrap().apply(s, true, true, 4).unwrap().value;
    assert_eq!(edit("REMOVE_ANY_DUP_LINES", "a\nb\na\n"), "a\nb\n");
    assert_eq!(edit("TRIM_BOTH", "  a  \nb "), "a\nb");
    assert_eq!(lines::case("UPPERCASE", "straße"), "STRASSE");
    assert_eq!(lines::block("a\nb\nc", 0..2), 0..1);
    assert_eq!(lines::move_block("a\nb", 2..3, false).unwrap().1, "b\na");
}
#[test]
fn regex_search_handles_unicode_and_wrap() {
    let q = Query { find: "(α)(β)".into(), regex: true, replace: "$2$1".into(), wrap: true, ..Query::default() };
    assert_eq!(q.next("αβ X αβ", 0..4, false).unwrap(), Some(7..11));
    assert_eq!(q.next("αβ X αβ", 0..4, true).unwrap(), Some(7..11));
    assert_eq!(q.replaced("αβ X αβ").unwrap(), "βα X βα");
}
#[test]
fn file_search_filters_extensions() {
    let dir = tempfile::tempdir().unwrap();
    for name in ["a.txt", "b.rs"] {
        platform::write(&dir.path().join(name), b"first\nsecond").unwrap()
    }
    let q = Query {
        find: "SECOND".into(),
        filter: "*.txt".into(),
        directory: dir.path().display().to_string(),
        ..Query::default()
    };
    let hits = q.files().unwrap();
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].row, 1);
}
#[test]
fn settings_and_digests() {
    let s: Settings = serde_json::from_str(r#"{"wrap":true}"#).unwrap();
    assert!(s.wrap && s.numbers);
    assert_eq!(s.tabs, 4);
    assert_eq!(tools::digest("MD5", b"abc"), "900150983cd24fb0d6963f7d28e17f72");
    assert_eq!(tools::digest("SHA256", b"abc"), crate::updates::compute_sha256_hex(b"abc"));
    assert_eq!(tools::functions("fn main() {").len(), 1);
}
