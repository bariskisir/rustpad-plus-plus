use super::*;
use crate::editor::{keywords::Keywords, search::Cancellation};
use crate::{
    editor::udl::{STYLES, highlight},
    foundation::udl::Language,
};
use gpui_kit::component::input::{Rope, TextDecoration};

#[derive(Clone, PartialEq)]
enum Source {
    Language(Box<Language>),
    Words(Keywords),
}

#[derive(PartialEq)]
struct Request {
    editor: EntityId,
    language: Source,
    text: Rope,
    region: std::ops::Range<usize>,
}

#[derive(Default)]
pub(super) struct Preview {
    last: Option<Request>,
    generation: u64,
    stop: Cancellation,
    marks: Option<TextDecorationCollection>,
}

fn style(language: &Language, name: &str) -> HighlightStyle {
    let Some(attrs) = language.styles.get(name) else { return HighlightStyle::default() };
    let number = |key: &str| attrs.get(key).and_then(|s| s.parse::<u32>().ok());
    let colors = number("colorStyle").unwrap_or(3);
    let font = number("fontStyle").unwrap_or(0);
    let color = |bit, key: &str| {
        if colors & bit == 0 {
            return None;
        }
        let value = attrs.get(key)?.trim_start_matches('#');
        (value.len() == 6).then(|| u32::from_str_radix(value, 16).ok()).flatten().map(|n| rgb(n).into())
    };
    HighlightStyle {
        color: color(1, "fgColor"),
        background_color: color(2, "bgColor"),
        font_weight: (font & 1 != 0).then_some(FontWeight::BOLD),
        font_style: (font & 2 != 0).then_some(FontStyle::Italic),
        underline: (font & 4 != 0).then_some(UnderlineStyle { thickness: px(1.), color: None, wavy: false }),
        ..Default::default()
    }
}

impl Pad {
    pub fn document_font(&self, doc: &Document, right: bool) -> (&str, f32) {
        let settings = &self.settings;
        let attrs = self.workspace.languages.get(&doc.language).and_then(|lang| lang.styles.get("DEFAULT"));
        let family = attrs
            .and_then(|s| s.get("fontName"))
            .filter(|name| !name.is_empty() && !settings.enabled("GLOBAL_FONT_CHECK"))
            .map_or_else(|| settings.font_family(), String::as_str);
        let size = attrs
            .and_then(|s| s.get("fontSize"))
            .and_then(|v| v.parse::<i32>().ok())
            .filter(|n| *n > 0 && !settings.enabled("GLOBAL_FONTSIZE_CHECK"))
            .map_or_else(|| i32::from(settings.font_size()), |n| (n.min(72) * 4 + 1) / 3);
        (family, (size + self.zoom(right)).clamp(6, 96) as f32)
    }

    fn language_request(&self, right: bool, cx: &App) -> Option<(Request, TextDecorationCollection)> {
        let doc = self.visible_doc(right)?;
        let lang = if let Some(lang) = self.workspace.languages.get(&doc.language) {
            Source::Language(Box::new(lang.clone()))
        } else {
            Source::Words(Keywords::new(&self.settings, &doc.language)?)
        };
        let editor = doc.editor_in(right);
        let text = editor.read(cx).text();
        if self.settings.large(text.len()) {
            return None;
        }
        let marks =
            if doc.right == right { &doc.decorations.syntax } else { &doc.mirror.as_ref()?.decorations.syntax };
        let region = if doc.language == "SQL" { smart::visible(editor.read(cx)) } else { 0..text.len() };
        Some((Request { editor: editor.entity_id(), language: lang, text: text.clone(), region }, marks.clone()))
    }

    pub(super) fn update_languages(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        if self.docs.is_empty() {
            return;
        }
        for right in [false, true] {
            let next = self.language_request(right, cx);
            let slot = usize::from(right);
            let preview = &mut self.previews[slot];
            if preview.last.as_ref() == next.as_ref().map(|p| &p.0) {
                continue;
            }
            preview.stop.cancel();
            preview.generation += 1;
            let generation = preview.generation;
            if let Some(marks) = preview.marks.take() {
                marks.clear(cx)
            }
            preview.last = None;
            let Some((request, marks)) = next else { continue };
            preview.stop = Cancellation::default();
            let stop = preview.stop.clone();
            let region = request.region.clone();
            let text = request.text.clone();
            let language = request.language.clone();
            preview.last = Some(request);
            preview.marks = Some(marks.clone());
            self.work(
                w,
                cx,
                move || {
                    let language = match language {
                        Source::Language(lang) => lang,
                        Source::Words(words) => {
                            let decorations = words
                                .ranges(&text, region, &stop)
                                .into_iter()
                                .map(|(range, index)| {
                                    let group = &words.groups[index];
                                    let style = HighlightStyle {
                                        color: group.color.map(|v| rgb(v).into()),
                                        background_color: group.background.map(|v| rgb(v).into()),
                                        font_weight: Some(if group.font & 1 != 0 {
                                            FontWeight::BOLD
                                        } else {
                                            FontWeight::NORMAL
                                        }),
                                        font_style: Some(if group.font & 2 != 0 {
                                            FontStyle::Italic
                                        } else {
                                            FontStyle::Normal
                                        }),
                                        underline: (group.font & 4 != 0).then_some(UnderlineStyle {
                                            thickness: px(1.),
                                            color: None,
                                            wavy: false,
                                        }),
                                        ..Default::default()
                                    };
                                    TextDecoration::new(range, style)
                                })
                                .collect();
                            return Ok((decorations, None));
                        }
                    };
                    let result = highlight(&text.to_string(), &language);
                    let styles = STYLES.map(|name| style(&language, name));
                    let decorations = result
                        .spans
                        .into_iter()
                        .filter_map(|(range, index)| {
                            let mut style = styles[index];
                            if index != 0 {
                                style.color = style.color.or(styles[0].color);
                                style.background_color = style.background_color.or(styles[0].background_color);
                            }
                            (style != HighlightStyle::default()).then(|| TextDecoration::new(range, style))
                        })
                        .collect::<Vec<_>>();
                    Ok((decorations, Some(result.folds)))
                },
                move |pad, (decorations, folds), _, cx| {
                    let preview = &pad.previews[slot];
                    if generation != preview.generation
                        || pad.language_request(right, cx).as_ref().map(|p| &p.0) != preview.last.as_ref()
                    {
                        return;
                    }
                    if let Some(doc) = pad.visible_doc(right) {
                        marks.set(decorations, cx);
                        if let Some(folds) = folds {
                            doc.editor_in(right)
                                .update(cx, |input, cx| input.apply_highlighter_fold_candidates(folds, cx));
                        }
                    }
                },
            );
        }
    }
}
