use crate::{
    editor::{
        braces::Brace,
        keywords::Keywords,
        search::Cancellation,
        sql::{self, Kind},
    },
    foundation::{Settings, catalog},
    state::Pad,
};
use gpui_kit::{TestAppContext, component::input::Rope};

const OPTION: &str = "CHECK_BACKSLASHISESCAPECHARACTERFORSQL";
const EXAMPLE: &str = r"( 'a\' ) FROM ' )";

#[test]
fn quoted_literals_and_comments_keep_their_boundaries() {
    let text = r#"SELECT 'it''s λ' "a""b" q'[x ' ) ]' Q'!x!' -1.25e+4 /* ' */ -- )
'open\"#;
    for escapes in [false, true] {
        let mut tokens = Vec::new();
        sql::scan(&Rope::from(text), 0..text.len(), escapes, &Cancellation::default(), |range, kind| {
            tokens.push((&text[range], kind))
        });
        assert_eq!(
            tokens,
            vec![
                ("SELECT", Kind::Word),
                ("'it''s λ'", Kind::Single),
                (r#""a""b""#, Kind::Double),
                ("q'[x ' ) ]'", Kind::Alternative),
                ("Q'!x!'", Kind::Alternative),
                ("-1.25e+4", Kind::Number),
                ("/* ' */", Kind::Block),
                ("-- )", Kind::Line),
                (r"'open\", Kind::Single)
            ]
        );
    }
}

#[test]
fn sql_braces_skip_escaped_quotes_in_both_directions() {
    catalog::init().unwrap();
    for value in [EXAMPLE.to_owned(), EXAMPLE.replace('\'', "\"")] {
        let text = Rope::from(value.as_str());
        for (escapes, end) in [(true, 16), (false, 7)] {
            let lookup = |caret| {
                Brace::near(&text, caret).unwrap().opposite(&text, "SQL", escapes, &Cancellation::default())
            };
            assert_eq!(lookup(0), Some(end));
            assert_eq!(lookup(end + 1), Some(0));
        }
    }
}

#[test]
fn sql_keywords_ignore_case_and_skip_quoted_names() {
    catalog::init().unwrap();
    let mut settings = Settings::default();
    settings.values.insert(settings.lexer_key("sql", "instre1"), "Custom_Name".into());
    let keywords = Keywords::new(&settings, "SQL").unwrap();
    let text = "SeLeCt CUSTOM_NAME 'select' -- select";
    let names: Vec<_> = keywords
        .ranges(&Rope::from(text), 0..text.len(), &Cancellation::default())
        .into_iter()
        .filter(|(_, i)| *i == 0)
        .map(|(r, _)| &text[r])
        .collect();
    assert_eq!(names, ["SeLeCt", "CUSTOM_NAME"]);
}

#[test]
fn viewport_keeps_prior_sql_context_and_stops_at_the_next_row() {
    let text = "SELECT /* λ\nFROM */ SELECT\nWHERE";
    let rope = Rope::from(text);
    let region = text.find("FROM").unwrap()..text.find("WHERE").unwrap();
    let stop = Cancellation::default();
    let mut tokens = Vec::new();
    sql::scan(&rope, region.clone(), true, &stop, |r, k| tokens.push((&text[r], k)));
    assert_eq!(tokens, [("FROM */", Kind::Block), ("SELECT", Kind::Word)]);
    stop.cancel();
    sql::scan(&rope, region, true, &stop, |_, _| panic!());
}

#[gpui_kit::test]
fn sql_preference_recolors_both_views(cx: &mut TestAppContext) {
    catalog::init().unwrap();
    cx.update(gpui_kit::init);
    let (pad, cx) =
        cx.add_window_view(|w, cx| Pad::new(Settings { updates: false, ..Default::default() }, vec![], w, cx));
    pad.update_in(cx, |p, w, cx| {
        p.dispatch("LANG_SQL", w, cx);
        p.replace(0..0, EXAMPLE.into(), false, w, cx);
        p.highlight(0..0, cx);
        p.dispatch("VIEW_CLONE_TO_ANOTHER_VIEW", w, cx);
        p.focus(w, cx);
        assert!(p.option_active(OPTION));
        assert!(p.option_checked(OPTION));
    });
    for escapes in [true, false] {
        cx.run_until_parked();
        pad.update_in(cx, |p, w, cx| {
            assert_eq!(p.option_checked(OPTION), escapes);
            for view in [&p.doc().decorations, &p.doc().mirror.as_ref().unwrap().decorations] {
                let ranges = view.syntax.get_ranges(cx);
                assert!(ranges.contains(&(2..if escapes { 15 } else { 6 })), "{ranges:?}");
                assert_eq!(ranges.contains(&(9..13)), !escapes);
            }
            if escapes {
                p.toggle_option(OPTION, w, cx);
            } else {
                p.dispatch("LANG_TEXT", w, cx);
            }
        });
    }
    cx.run_until_parked();
    pad.update_in(cx, |p, _, cx| assert!(p.doc().decorations.syntax.get_ranges(cx).is_empty()));
}
