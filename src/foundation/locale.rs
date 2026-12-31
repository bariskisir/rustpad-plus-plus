use super::Settings;
use std::{collections::HashMap, sync::OnceLock};

pub const NAMES: [&str; 8] =
    ["English", "Deutsch", "Español", "Français", "日本語", "Türkçe", "简体中文", "Українська"];
const CODES: [&str; NAMES.len()] = ["en", "de", "es", "fr", "ja", "tr", "zh-CN", "uk"];
pub(crate) const SOURCES: [&str; NAMES.len()] = [
    include_str!("../../locales/en.json"),
    include_str!("../../locales/de.json"),
    include_str!("../../locales/es.json"),
    include_str!("../../locales/fr.json"),
    include_str!("../../locales/ja.json"),
    include_str!("../../locales/tr.json"),
    include_str!("../../locales/zh-CN.json"),
    include_str!("../../locales/uk.json"),
];

type Dictionary = HashMap<String, String>;
static TRANSLATIONS: [OnceLock<Dictionary>; NAMES.len()] = [const { OnceLock::new() }; NAMES.len()];

#[derive(Clone, Copy, Default)]
pub struct Locale(usize);

impl Locale {
    fn parse(value: &str) -> Self {
        let value = value.trim();
        if let Some(i) = NAMES.iter().position(|name| name.eq_ignore_ascii_case(value)) {
            return Self(i);
        }
        let code = value.split(['-', '_']).next().unwrap_or_default();
        let index = CODES.iter().position(|c| {
            c.eq_ignore_ascii_case(code)
                || *c == "zh-CN"
                    && ["zh", "zh-CN", "zh_CN", "zh-Hans"].iter().any(|name| name.eq_ignore_ascii_case(value))
        });
        Self(index.unwrap_or_default())
    }

    pub fn name(self) -> &'static str {
        NAMES[self.0]
    }

    pub fn code(self) -> &'static str {
        CODES[self.0]
    }

    fn lookup(self, key: &str) -> Option<&'static str> {
        TRANSLATIONS[self.0]
            .get_or_init(|| serde_json::from_str(SOURCES[self.0]).unwrap_or_default())
            .get(key)
            .map(String::as_str)
            .filter(|text| !text.is_empty())
    }

    pub fn translate(self, key: &str) -> &str {
        self.lookup(key).or_else(|| Self::default().lookup(key)).unwrap_or(key)
    }
}

impl Settings {
    pub fn locale(&self) -> Locale {
        self.values.get("COMBO_LOCALIZATION").map_or_else(Locale::default, |name| Locale::parse(name))
    }

    pub fn tr<'a>(&self, key: &'a str) -> &'a str {
        self.locale().translate(key)
    }
}
