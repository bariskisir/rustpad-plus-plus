use super::*;
use crate::{editor::lines::grouped, foundation::locale::Locale};
use chrono::{DateTime, Local};
use gpui_kit::component::input::{Rope, RopeExt};
use std::path::Path;

const SEPARATORS: &str = " \t\\.,;:!?()+\r\n-*/=][{}&~\"'\x60|@$%<>^";

#[derive(Default)]
struct Counts {
    characters: usize,
    words: usize,
    bytes: usize,
}

fn count(text: &Rope, range: Range<usize>, extra: usize, unicode: bool) -> Counts {
    let mut totals = Counts::default();
    let mut in_word = false;
    for ch in text.slice(range).chars() {
        totals.bytes += ch.len_utf8() + usize::from(ch == '\n') * extra;
        if !matches!(ch, '\r' | '\n') {
            totals.characters += if unicode { 1 } else { ch.len_utf8() };
        }
        let word = !SEPARATORS.contains(ch);
        totals.words += usize::from(word && !in_word);
        in_word = word;
    }
    totals
}

fn file_details(path: &Path, locale: Locale) -> Vec<String> {
    let Ok(metadata) = path.metadata() else { return Vec::new() };
    let timestamp = |value: std::io::Result<SystemTime>| {
        value.map(|time| DateTime::<Local>::from(time).format("%x %X").to_string()).unwrap_or_default()
    };
    vec![
        format!("{} {}", locale.translate("Full file path:"), path.display()),
        format!("{} {}", locale.translate("Created:"), timestamp(metadata.created())),
        format!("{} {}", locale.translate("Modified:"), timestamp(metadata.modified())),
    ]
}

struct Snapshot {
    text: Rope,
    path: Option<PathBuf>,
    format: Format,
    selections: Vec<Range<usize>>,
    rectangle: bool,
    locale: Locale,
}

impl Snapshot {
    fn render(self) -> String {
        let mut rows = self.path.as_deref().map(|p| file_details(p, self.locale)).unwrap_or_default();
        let extra = self.format.eol.len().saturating_sub(1);
        let unicode = matches!(self.format.encoding.as_str(), "AS_UTF_8" | "UTF_8");
        let totals = count(&self.text, 0..self.text.len(), extra, unicode);
        for (label, value) in [
            ("Characters (without line endings):", totals.characters),
            ("Words:", totals.words),
            ("Lines:", self.text.lines_len()),
            ("Document length:", totals.bytes),
        ] {
            rows.push(format!("{} {}", self.locale.translate(label), grouped(value)));
        }
        let mut characters = 0;
        let mut bytes = 0;
        for range in &self.selections {
            let selected = count(&self.text, range.clone(), extra, unicode);
            characters += selected.characters;
            bytes += selected.bytes;
        }
        if self.format.encoding.starts_with("UTF_16") {
            characters *= 2;
        }
        let areas = if self.selections.len() == 1 {
            usize::from(bytes != 0)
        } else if self.rectangle {
            1
        } else {
            self.selections.len()
        };
        rows.push(
            self.locale
                .translate("{characters} selected characters ({bytes} bytes) in {ranges} ranges")
                .replace("{characters}", &grouped(characters))
                .replace("{bytes}", &grouped(bytes))
                .replace("{ranges}", &grouped(areas)),
        );
        rows.join("\n")
    }
}

impl Pad {
    pub(super) fn show_summary(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        let input = self.input();
        let editor = input.read(cx);
        let doc = self.doc();
        let range = editor.selected_range();
        let snapshot = Snapshot {
            text: editor.text().clone(),
            path: doc.path.clone(),
            format: doc.format.clone(),
            selections: if self.selection().ranges.first() == Some(&range) {
                self.selection().ranges.clone()
            } else {
                vec![range]
            },
            rectangle: self.selection().rectangle.as_ref().is_some_and(|r| r.document == doc.id),
            locale: self.settings.locale(),
        };
        let revision = self.smart.revision;
        let original = snapshot.text.clone();
        self.workspace.summary_request = self.workspace.summary_request.wrapping_add(1);
        let request = self.workspace.summary_request;
        self.dialog = "summary".into();
        self.message = "…".into();
        cx.notify();
        self.work(
            w,
            cx,
            move || Ok(snapshot.render()),
            move |pad, message, w, cx| {
                if pad.dialog != "summary" || pad.workspace.summary_request != request {
                    return;
                }
                if pad.docs.is_empty()
                    || pad.input() != input
                    || (pad.smart.revision != revision && input.read(cx).text() != &original)
                {
                    pad.dialog.clear();
                    pad.message.clear();
                    if !pad.docs.is_empty() {
                        pad.focus(w, cx)
                    }
                    return;
                }
                pad.message = message;
            },
        );
    }
}
