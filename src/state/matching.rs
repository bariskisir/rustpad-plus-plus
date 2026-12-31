use super::*;
use crate::editor::{
    braces::Brace,
    search::Cancellation,
    tags::{Highlights, Markup},
};
use crate::foundation::appearance::PRESETS;
use gpui_kit::component::input::TextDecoration;
use std::ops::Range;

#[derive(Clone, PartialEq)]
struct Request {
    editor: EntityId,
    revision: u64,
    caret: usize,
    language: String,
    sql_escapes: bool,
    brace: Option<Brace>,
    markup: Option<Markup>,
}

#[derive(Default)]
pub struct Matching {
    last: Option<Request>,
    marks: Option<TextDecorationCollection>,
    stop: Cancellation,
    opposite: Option<usize>,
    pending: Option<bool>,
    ready: bool,
}

impl Matching {
    pub fn reset(&mut self, cx: &mut App) {
        self.stop.cancel();
        if let Some(marks) = self.marks.take() {
            marks.clear(cx)
        }
        *self = Self::default();
    }
    fn target(&self, select: bool) -> Option<Range<usize>> {
        let to = self.opposite?;
        let brace = self.last.as_ref()?.brace?;
        Some(if select { brace.range(to) } else { to..to })
    }
}

fn style(s: &Settings, name: &str, fallback: u32, tag: bool) -> HighlightStyle {
    let row = PRESETS.get(&s.preset).and_then(|p| p.widgets.iter().find(|r| r.0 == name));
    let fg = row.and_then(|r| s.color(&r.1));
    let bg = row.and_then(|r| s.color(&r.2));
    if tag {
        let mut color = Hsla::from(rgb(bg.unwrap_or(fallback)));
        color.a = 0.32;
        HighlightStyle { background_color: Some(color), ..Default::default() }
    } else {
        HighlightStyle {
            color: Some(rgb(fg.unwrap_or(fallback)).into()),
            background_color: bg.map(|n| rgb(n).into()),
            font_weight: (name == "Brace highlight style").then_some(FontWeight::BOLD),
            ..Default::default()
        }
    }
}

impl Pad {
    fn match_request(&self, cx: &App) -> Option<Request> {
        if self.docs.is_empty() {
            return None;
        }
        let doc = self.doc();
        let input = self.input();
        let editor = input.read(cx);
        let text = editor.text();
        let s = &self.settings;
        let caret = editor.cursor();
        let brace = if s.allows_brace_match(text.len()) { Brace::near(text, caret) } else { None };
        let lang = doc.language.as_str();
        let markup = (caret > 0
            && matches!(lang, "HTML" | "XML" | "PHP" | "ASP" | "JSP")
            && s.enabled("CHECK_ENABLTAGSMATCHHILITE"))
        .then(|| Markup {
            case_sensitive: lang == "XML"
                || lang == "HTML"
                    && doc
                        .path
                        .as_ref()
                        .and_then(|p| p.extension())
                        .is_some_and(|x| x.eq_ignore_ascii_case("xhtml")),
            attributes: s.enabled("CHECK_ENABLTAGATTRHILITE"),
            embedded: s.enabled("CHECK_HIGHLITENONEHTMLZONE"),
        });
        if brace.is_none() && markup.is_none() {
            return None;
        }
        Some(Request {
            editor: input.entity_id(),
            revision: self.smart.revision,
            caret,
            language: lang.to_owned(),
            sql_escapes: lang == "SQL" && s.enabled("CHECK_BACKSLASHISESCAPECHARACTERFORSQL"),
            brace,
            markup,
        })
    }

    pub fn has_brace_match(&self, cx: &App) -> bool {
        self.workspace.matching.opposite.is_some() && self.workspace.matching.last == self.match_request(cx)
    }

    pub(super) fn brace_command(&mut self, select: bool, w: &mut Window, cx: &mut Context<Self>) {
        self.update_matches(w, cx);
        let state = &mut self.workspace.matching;
        if !state.ready && state.last.as_ref().is_some_and(|r| r.brace.is_some()) {
            state.pending = Some(select);
        } else if let Some(range) = state.target(select) {
            self.highlight(range, cx)
        }
    }

    pub(super) fn update_matches(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        let request = self.match_request(cx);
        if self.workspace.matching.last == request {
            return;
        }
        self.workspace.matching.reset(cx);
        let Some(request) = request else { return };
        let doc = self.doc();
        let marks = if doc.right == self.workspace.right_active {
            &doc.decorations.matching
        } else if let Some(mirror) = &doc.mirror {
            &mirror.decorations.matching
        } else {
            return;
        };
        let marks = marks.clone();
        let text = self.input().read(cx).text().clone();
        let state = &mut self.workspace.matching;
        state.last = Some(request.clone());
        state.marks = Some(marks);
        let stop = state.stop.clone();
        let worker = stop.clone();
        let scan = request.clone();
        self.work(
            w,
            cx,
            move || {
                let opposite =
                    scan.brace.and_then(|b| b.opposite(&text, &scan.language, scan.sql_escapes, &worker));
                let tags = scan.markup.and_then(|m| m.find(&text, scan.caret, &worker));
                Ok((opposite, tags))
            },
            move |pad, (opposite, tags), _, cx| {
                if stop.cancelled() || pad.match_request(cx).as_ref() != Some(&request) {
                    return;
                }
                pad.show_matches(opposite, tags, cx)
            },
        );
    }

    fn show_matches(&mut self, opposite: Option<usize>, tags: Option<Highlights>, cx: &mut Context<Self>) {
        let state = &mut self.workspace.matching;
        let mut spans = Vec::new();
        let s = &self.settings;
        if let Some(brace) = state.last.as_ref().and_then(|r| r.brace) {
            let color = if let Some(other) = opposite {
                let good = style(s, "Brace highlight style", 0xff0000, false);
                spans.push(TextDecoration::new(other..other + 1, good));
                good
            } else {
                style(s, "Bad brace colour", 0x800000, false)
            };
            spans.push(TextDecoration::new(brace.at..brace.at + 1, color));
        }
        if let Some(found) = tags {
            let tag = style(s, "Tags match highlighting", 0x8000ff, true);
            let attr = style(s, "Tags attribute", 0xffff00, true);
            spans.extend(found.tags.into_iter().map(|r| TextDecoration::new(r, tag)));
            spans.extend(found.attributes.into_iter().map(|r| TextDecoration::new(r, attr)));
        }
        state.opposite = opposite;
        state.ready = true;
        if let Some(marks) = &state.marks {
            marks.set(spans, cx)
        }
        if let Some(select) = state.pending.take()
            && let Some(range) = state.target(select)
        {
            self.highlight(range, cx);
        }
    }
}
