use super::*;
use crate::editor::rectangle;

fn condition(line: &str) -> bool {
    let line = line.trim();
    if line == "else" {
        return true;
    }
    let Some((keyword, expression)) = line.split_once('(') else {
        return false;
    };
    let mut tokens = keyword.split_whitespace();
    expression.trim_end().ends_with(')')
        && matches!(
            (tokens.next(), tokens.next(), tokens.next()),
            (Some("if" | "for" | "while"), None, None) | (Some("else"), Some("if"), None)
        )
}

fn python_block(line: &str) -> bool {
    let mut quote = None;
    let mut escape = false;
    let mut colon = false;
    for c in line.chars() {
        if escape {
            escape = false;
        } else if let Some(q) = quote {
            if c == '\\' {
                escape = true;
            } else if c == q {
                quote = None;
            }
        } else if c == '#' {
            break;
        } else if matches!(c, '\'' | '"') {
            quote = Some(c);
            colon = false;
        } else if !c.is_whitespace() {
            colon = c == ':';
        }
    }
    colon && quote.is_none()
}

fn c_like(language: &str) -> bool {
    matches!(
        language,
        "C" | "CPP"
            | "JAVA"
            | "CS"
            | "OBJC"
            | "PHP"
            | "JS"
            | "JSP"
            | "CSS"
            | "PERL"
            | "RUST"
            | "POWERSHELL"
            | "JSON"
            | "JSON5"
            | "TYPESCRIPT"
            | "GOLANG"
            | "SWIFT"
    )
}

fn whitespace(width: usize, tabs: usize, hard: bool) -> String {
    if hard { format!("{}{}", "\t".repeat(width / tabs), " ".repeat(width % tabs)) } else { " ".repeat(width) }
}

fn leading(line: &str) -> &str {
    &line[..line.len() - line.trim_start_matches([' ', '\t']).len()]
}

impl Pad {
    pub fn indent_key(&mut self, id: &str, w: &mut Window, cx: &mut Context<Self>) -> bool {
        match id {
            "SCI_DELETEBACK" => self.delete_multiple(true, w, cx) || self.backspace_indent(w, cx),
            "SCI_DELETEBACKNOTLINE" => self.backspace_indent(w, cx),
            "SCI_NEWLINE" => self.insert_newline(w, cx),
            _ => false,
        }
    }

    fn insert_newline(&mut self, w: &mut Window, cx: &mut Context<Self>) -> bool {
        let doc = self.doc();
        let editor = self.input();
        let input = editor.read(cx);
        if !input.focus_handle(cx).is_focused(w) || doc.locked() || self.selection().ranges.len() > 1 {
            return false;
        }
        let mut range = input.selected_range();
        let text = input.value();
        let mut lines = text[..range.start].rsplit('\n');
        let line = lines.next().unwrap_or_default();
        if line.is_empty() || self.settings.enabled("RADIO_AUTOINDENT_NONE") {
            self.replace(range, "\n".into(), false, w, cx);
            return true;
        }
        let rest = &text[range.end..];
        let language = doc.language.as_str();
        let tabs = self.settings.tab_size(language);
        let width = tabs.tab_size;
        let base = rectangle::width(leading(line), width);
        let mut amount = base;
        let mut split = false;
        let advanced = !self.settings.enabled("RADIO_AUTOINDENT_BASIC");
        if advanced && c_like(language) {
            if line.ends_with('{') {
                amount += width;
                split = rest.starts_with('}');
            } else if !rest.starts_with('{')
                && !matches!(language, "PERL" | "RUST" | "POWERSHELL" | "JSON" | "JSON5")
            {
                if condition(line) {
                    amount += width;
                } else if lines.next().is_some_and(condition) {
                    amount = amount.saturating_sub(width);
                }
            }
            range.end += leading(rest).len();
        } else {
            if advanced && language == "PYTHON" && python_block(line) {
                amount += width;
            }
            if amount > 0 {
                range.end += leading(rest).len();
            }
        }
        let mut insertion = format!("\n{}", whitespace(amount, width, tabs.hard_tabs));
        let at = range.start + insertion.len();
        if split {
            insertion.push('\n');
            insertion.push_str(&whitespace(base, width, tabs.hard_tabs));
        }
        self.replace(range, insertion, false, w, cx);
        if split {
            self.highlight(at..at, cx);
        }
        true
    }
}
