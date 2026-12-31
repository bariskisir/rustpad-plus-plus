use super::*;
pub(super) fn show(screen: &str, pad: &mut Pad, w: &mut Window, cx: &mut Context<Pad>) {
    match screen {
        "changes-saved" => {
            pad.add(None, EXAMPLE.to_owned(), pad.settings.new_format(), None, w, cx);
            pad.replace(3..7, "example".into(), false, w, cx);
        }
        "changes-edited" => {
            let snapshot = pad.input().read(cx).text().clone();
            let epoch = pad.current().changes.begin_save(&snapshot);
            pad.current().changes.saved(epoch);
            pad.toggle_option("CHECK_CHANGHISTORYINDICATOR", w, cx);
            pad.replace(15..19, "  ".into(), false, w, cx);
            pad.replace(48..55, "print".into(), false, w, cx);
        }
        "changes-text" => pad.toggle_option("CHECK_CHANGHISTORYMARGIN", w, cx),
        "changes-options" => {
            pad.open_form(false, w, cx);
            pad.show_page(6, w, cx);
        }
        "edges" => {
            pad.replace(0..0, EXAMPLE.to_owned(), false, w, cx);
            pad.settings.set_edge_columns("8 20 35");
        }
        "edges-bg" => {
            pad.settings.set_edge_columns("12");
            pad.toggle_option("CHECK_EDGEBGMODE", w, cx);
        }
        "edges-options" => {
            pad.open_form(false, w, cx);
            pad.show_page(6, w, cx);
        }
        "hide" => {
            pad.replace(0..0, "first\nsecond\nthird\nfourth\nfifth".into(), false, w, cx);
            pad.highlight(6..16, cx);
            pad.dispatch("VIEW_HIDELINES", w, cx);
        }
        "summary" => {
            pad.replace(0..0, EXAMPLE.to_owned(), false, w, cx);
            pad.highlight(0..10, cx);
            pad.dispatch("VIEW_SUMMARY", w, cx);
        }
        "associations" => {
            pad.open_form(false, w, cx);
            pad.show_page(10, w, cx);
            pad.pick_choice("REGEXT_LANG_LIST", "web script".into(), 4, w, cx);
            pad.pick_choice("REGEXT_LANGEXT_LIST", ".html".into(), 0, w, cx);
        }
        "associations-custom" => {
            pad.pick_choice("REGEXT_LANG_LIST", "customize".into(), 9, w, cx);
            pad.fields[0].update(cx, |f, cx| f.set_value(".toml", w, cx));
        }
        "toolbar-regular" => pad.toggle_option("RADIO_SMALLICON", w, cx),
        "toolbar-filled" => pad.toggle_option("RADIO_BIGICON2", w, cx),
        "toolbar-tint" => pad.toggle_option("RADIO_RED", w, cx),
        "toolbar-custom" => {
            pad.open_form(false, w, cx);
            pad.show_page(1, w, cx);
            pad.toggle_option("RADIO_COMPLETE", w, cx);
            pad.toggle_option("RADIO_CUSTOMCOLOR", w, cx);
            pad.pick_color("toolbar".into(), 0x0088aa, w, cx);
        }
        "brace-pair" => {
            pad.dispatch("LANG_RUST", w, cx);
            pad.replace(0..0, "fn main() {\n    println!(\"hello\");\n}".into(), false, w, cx);
            pad.highlight(11..11, cx);
        }
        "tag-pair" => {
            pad.dispatch("FILE_NEW", w, cx);
            pad.dispatch("LANG_HTML", w, cx);
            pad.replace(
                0..0,
                "<section id=\"main\" class=\"wide\">\n    <p>hello</p>\n</section>".into(),
                false,
                w,
                cx,
            );
            pad.highlight(4..4, cx);
        }
        "tag-option" => {
            pad.open_form(false, w, cx);
            pad.show_page(13, w, cx);
        }

        "symbols-all" => {
            pad.replace(
                0..0,
                "first line\n\twith spaces\tand tabs\n\nnon\u{a0}breaking\u{200b} space\nzero\u{1} control\nlast"
                    .into(),
                false,
                w,
                cx,
            );
            pad.dispatch("VIEW_ALL_CHARACTERS", w, cx);
        }
        "symbols-plain" => {
            pad.toggle_option("RADIO_PLAINTEXT_CRLF", w, cx);
            pad.toggle_option("RADIO_NPC_CODEPOINT", w, cx);
            pad.toggle_option("CHECK_NPC_INCLUDECCUNIEOL", w, cx);
            pad.dispatch("FORMAT_TOUNIX", w, cx);
        }
        "symbols-wrap" => {
            pad.dispatch("VIEW_WRAP_SYMBOL", w, cx);
            if !pad.doc().wrap {
                pad.dispatch("VIEW_WRAP", w, cx);
            }
            pad.replace(0..0, format!("{}\n", "A long wrapped line. ".repeat(18)), false, w, cx);
        }
        "symbols-options" => {
            pad.open_form(false, w, cx);
            pad.show_page(4, w, cx);
        }
        _ => {}
    }
}
