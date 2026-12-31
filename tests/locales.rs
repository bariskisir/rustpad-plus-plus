use crate::foundation::{
    Settings,
    locale::{NAMES, SOURCES},
};
use std::collections::BTreeMap;

#[test]
fn every_language_matches_the_english_catalog() {
    let catalogs = SOURCES.map(|source| serde_json::from_str::<BTreeMap<String, String>>(source).unwrap());
    let english = &catalogs[0];
    assert_eq!(english["File"], "File");
    let token = regex::Regex::new(r"\{[a-z_]*\}").unwrap();
    let placeholders = |text: &str| {
        let mut matches = token.find_iter(text).map(|v| v.as_str().to_owned()).collect::<Vec<_>>();
        matches.sort();
        matches
    };
    for (language, catalog) in NAMES.iter().zip(&catalogs) {
        assert!(catalog.keys().eq(english.keys()), "{language}");
        for (key, value) in catalog {
            assert!(!value.trim().is_empty(), "{language} {key}");
            assert_eq!(placeholders(value), placeholders(&english[key]), "{language} {key}");
        }
    }
}

#[test]
fn language_codes_and_saved_names_select_the_same_catalog() {
    let mut settings = Settings::default();
    for (value, name) in [
        ("tr-TR", "Türkçe"),
        ("en", "English"),
        ("en_GB", "English"),
        ("de", "Deutsch"),
        ("zh-Hans", "简体中文"),
        ("uk", "Українська"),
        ("uk-UA", "Українська"),
        ("uk_UA", "Українська"),
        ("Українська", "Українська"),
        ("English", "English"),
        ("unknown", "English"),
    ] {
        settings.values.insert("COMBO_LOCALIZATION".into(), value.into());
        assert_eq!(settings.locale().name(), name);
    }
    assert_eq!(settings.tr("File"), "File");
}

#[test]
fn ukrainian_locale_returns_translated_interface_text() {
    let mut settings = Settings::default();
    settings.values.insert("COMBO_LOCALIZATION".into(), "uk-UA".into());
    assert_eq!(settings.locale().name(), "Українська");
    assert_eq!(settings.tr("File"), "Файл");
    assert_eq!(settings.tr("Window"), "Вікно");
}

#[test]
fn english_covers_menu_and_preference_labels() {
    use crate::foundation::{appearance::FORMS, catalog};
    catalog::init().unwrap();
    let english = serde_json::from_str::<BTreeMap<String, String>>(SOURCES[0]).unwrap();
    let check = |label: &str| assert!(label.is_empty() || english.contains_key(label), "{label}");
    for item in catalog::menus().iter().flat_map(catalog::Menu::all) {
        check(&item.label);
    }
    let pages = &crate::state::language_form::PAGES;
    assert_eq!(pages.len(), 6);
    for page in pages.iter() {
        for &(_, key, label, ..) in page {
            check(label);
            if let Some(style) = key.strip_prefix("style:") {
                assert!(crate::editor::udl::STYLES.contains(&style), "{style}");
            }
        }
    }
    assert!(!FORMS.is_empty());
    for page in FORMS.iter() {
        check(&page.title);
        for item in &page.items {
            check(&item.label);
        }
    }
}
