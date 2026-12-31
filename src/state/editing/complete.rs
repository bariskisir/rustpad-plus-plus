use super::*;
use crate::foundation::library::{Entry, Library};
use std::collections::{BTreeMap, BTreeSet};
type Words = BTreeMap<String, Vec<String>>;
static API: std::sync::LazyLock<Library<Words>> = include!(concat!(env!("OUT_DIR"), "/completion.rs"));

pub(super) fn dictionary(language: &str) -> Option<&'static Words> {
    API.get(&catalog::language(language).name.to_lowercase())
}
pub(super) fn identifier(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

fn collect_words(text: &str, at: usize, prefix: &str, words: &mut BTreeSet<String>) {
    let rest = text[at..].split(|c| !identifier(c)).next().unwrap_or_default();
    let current = &text[at - prefix.len()..at + rest.len()];
    words.extend(
        text.split(|c| !identifier(c))
            .filter(|s| *s != current && s.starts_with(prefix) && s.len() > prefix.len())
            .map(String::from),
    );
}

impl Pad {
    pub fn autocomplete(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        self.workspace.pending_completion = None;
        let s = &self.settings;
        let editor = self.input();
        let input = editor.read(cx);
        if !input.selected_range().is_empty()
            || self.waiting
            || !self.dialog.is_empty()
            || !input.focus_handle(cx).is_focused(w)
            || s.large(input.text().len()) && !s.enabled("CHECK_PERFORMANCE_ALLOWAUTOCOMPLETION")
        {
            self.workspace.completion = None;
            return;
        }
        if (self.workspace.signature.is_some() || input.value()[..input.cursor()].ends_with(['(', ',', ')']))
            && self.signature("AUTO", cx)
        {
            w.on_next_frame(|w, _| w.refresh());
            return;
        }
        if self.settings.enabled("AUTOC_ENABLECHECK") {
            self.complete("AUTO", w, cx)
        }
    }

    pub(super) fn complete(&mut self, id: &str, w: &mut Window, cx: &mut Context<Self>) {
        let input = self.input();
        let text = input.read(cx).value();
        let at = input.read(cx).cursor();
        let head = &text[..at];
        let language = self.doc().language.clone();
        if id.starts_with("FUNCCALLTIP") {
            if !self.signature(id, cx) && id == "FUNCCALLTIP" {
                self.alert("No matching function signature.", cx);
            }
            return;
        }
        if id == "AUTOCOMPLETE_PATH" {
            let token = head.rsplit(['\n', '\t', '"', '\'', ' ']).next().unwrap_or_default();
            let (dir, prefix) = token.rfind(['\\', '/']).map_or(("", token), |i| token.split_at(i + 1));
            let folder =
                self.doc().path.as_ref().and_then(|p| p.parent()).unwrap_or(std::path::Path::new(".")).join(dir);
            let prefix = prefix.to_owned();
            let source = self.doc().id;
            self.work(
                w,
                cx,
                move || {
                    let mut items = BTreeSet::new();
                    for entry in std::fs::read_dir(folder)?.flatten() {
                        let mut label = entry.file_name().to_string_lossy().into_owned();
                        if label.starts_with(&prefix) {
                            if entry.file_type()?.is_dir() {
                                label.push(std::path::MAIN_SEPARATOR)
                            }
                            items.insert(label);
                        }
                    }
                    Ok((items, prefix))
                },
                move |pad, (items, prefix), w, cx| {
                    if source == pad.doc().id
                        && at == pad.input().read(cx).cursor()
                        && text == pad.input().read(cx).value()
                    {
                        pad.suggest(items, &prefix, false, w, cx)
                    }
                },
            );
            return;
        }
        let prefix = head.rsplit(|c| !identifier(c)).next().unwrap_or_default();
        let auto = id == "AUTO";
        if auto
            && (prefix.chars().count() < self.settings.number("AUTOC_CHAR_SLIDER", 1).clamp(1, 9)
                || self.settings.enabled("AUTOC_IGNORENUMBERS") && prefix.chars().all(|c| c.is_ascii_digit()))
        {
            self.workspace.completion = None;
            return;
        }
        if auto && self.reuse_completions(prefix, cx) {
            return;
        }
        let scan = !auto || !self.settings.enabled("AUTOC_FUNCRADIO");
        let mut words = BTreeSet::new();
        if (id == "AUTOCOMPLETE" || auto && !self.settings.enabled("AUTOC_WORDRADIO"))
            && let Some(api) = dictionary(&language)
        {
            let full =
                auto && self.settings.enabled("AUTOC_FUNCRADIO") && !self.settings.enabled("AUTOC_BRIEF_CHECK");
            if full && api.range(prefix.to_owned()..).next().is_some_and(|(s, _)| s.starts_with(prefix)) {
                words.extend(api.keys().cloned());
            } else {
                words.extend(
                    api.range(prefix.to_owned()..)
                        .take_while(|(s, _)| s.starts_with(prefix))
                        .filter(|(s, _)| s.len() > prefix.len())
                        .map(|(s, _)| s.clone()),
                );
            }
        }
        if (id == "AUTOCOMPLETE" || auto && !self.settings.enabled("AUTOC_WORDRADIO"))
            && let Some(lang) = self.workspace.languages.get(&language)
        {
            for n in 1..=8 {
                words.extend(
                    lang.list(&format!("Keywords{n}"))
                        .split_whitespace()
                        .filter(|s| s.starts_with(prefix) && s.len() > prefix.len())
                        .map(String::from),
                )
            }
        }
        if id == "AUTOCOMPLETE" || auto && !self.settings.enabled("AUTOC_WORDRADIO") {
            let name = catalog::language(&language).name.to_lowercase();
            let key = self.settings.lexer_key(&name, "");
            for (id, value) in self.settings.values.range(key.clone()..).take_while(|(k, _)| k.starts_with(&key)) {
                if !id.ends_with(".extensions") && !id[key.len()..].contains('.') {
                    words.extend(
                        value
                            .split_whitespace()
                            .filter(|s| s.starts_with(prefix) && s.len() > prefix.len())
                            .map(str::to_owned),
                    );
                }
            }
        }
        if scan && text.len() > 65536 {
            let weak = cx.weak_entity();
            let prefix = prefix.to_owned();
            let revision = self.smart.revision;
            let executor = cx.background_executor().clone();
            self.workspace.pending_completion = Some(w.spawn(cx, async move |cx| {
                if auto {
                    executor.timer(std::time::Duration::from_millis(90)).await;
                }
                let (words, prefix) = executor
                    .spawn(async move {
                        collect_words(&text, at, &prefix, &mut words);
                        (words, prefix)
                    })
                    .await;
                let _ = cx.update(|w, cx| {
                    weak.update(cx, |pad, cx| {
                        pad.workspace.pending_completion = None;
                        if pad.smart.revision == revision
                            && pad.input() == input
                            && input.read(cx).cursor() == at
                            && input.read(cx).focus_handle(cx).is_focused(w)
                            && pad.dialog.is_empty()
                            && pad.menu.levels.is_empty()
                            && !pad.waiting
                        {
                            pad.suggest(words, &prefix, auto, w, cx);
                        }
                    })
                });
            }));
            return;
        }
        if scan {
            collect_words(&text, at, prefix, &mut words);
        }
        self.suggest(words, prefix, auto, w, cx)
    }

    pub(super) fn column_selection(&mut self, text: &str, a: usize, b: usize, cx: &mut Context<Self>) {
        let tabs = self.tab_width().max(1);
        let mut rectangle = crate::editor::rectangle::Rectangle::between(self.doc().id, text, a, b, tabs);
        let ranges = rectangle.extend(text, "", 0, tabs);
        self.selection_mut().rectangle = Some(rectangle);
        self.select_ranges(ranges, cx);
    }
}
