use super::search::Cancellation;
use super::sql::{self, Kind};
use crate::foundation::{Settings, catalog, lexer};
use gpui_kit::component::input::Rope;
use std::{collections::HashMap, ops::Range};

#[derive(Clone, PartialEq)]
pub struct Group {
    pub color: Option<u32>,
    pub background: Option<u32>,
    pub font: u8,
    words: String,
    defaults: &'static str,
}

#[derive(Clone, PartialEq)]
pub struct Keywords {
    language: String,
    sql_escapes: Option<bool>,
    pub groups: Vec<Group>,
}

impl Keywords {
    pub fn new(settings: &Settings, language: &str) -> Option<Self> {
        let name = catalog::language(language).name.to_lowercase();
        let sql = name == "sql";
        let prefix = settings.lexer_key(&name, "");
        let colors = format!("{name}.words.");
        if !sql
            && !settings.values.range(prefix.clone()..).next().is_some_and(|(key, _)| key.starts_with(&prefix))
            && !settings.colors.range(colors.clone()..).next().is_some_and(|(key, _)| key.starts_with(&colors))
        {
            return None;
        }
        let lexer = lexer::get(&name)?;
        let mut groups = Vec::new();
        for row in lexer.rows.iter().filter(|row| !row.1.is_empty()) {
            let words = settings.lexer_value(&name, &row.1);
            let key = row.key(&name);
            let color = settings.colors.get(&key).copied();
            let background = settings.colors.get(&format!("{key}.background")).copied();
            let font = settings.lexer_value(&name, &format!("font.{}", row.1)).parse().ok();
            let custom = color.is_some() || background.is_some() || font.is_some();
            if !sql && words.is_empty() && !custom {
                continue;
            }
            groups.push(Group {
                color: color
                    .filter(|_| !settings.enabled("GLOBAL_FG_CHECK"))
                    .or_else(|| settings.syntax_color(&name, row.slot())),
                background,
                font: font.unwrap_or(row.2),
                words: if sql { words.to_ascii_lowercase() } else { words.to_owned() },
                defaults: if sql || custom { lexer.keywords(&row.1) } else { "" },
            });
        }
        let sql_escapes = sql.then(|| {
            for kind in Kind::kinds() {
                let slot = kind.slot();
                groups.push(Group {
                    color: settings.syntax_color("sql", slot),
                    background: settings.colors.get(&format!("sql.{slot}.background")).copied(),
                    font: u8::from(kind == Kind::Operator),
                    words: String::new(),
                    defaults: "",
                });
            }
            settings.enabled("CHECK_BACKSLASHISESCAPECHARACTERFORSQL")
        });
        (!groups.is_empty()).then(|| Self { language: language.into(), groups, sql_escapes })
    }

    pub fn ranges(&self, text: &Rope, region: Range<usize>, stop: &Cancellation) -> Vec<(Range<usize>, usize)> {
        let mut words = HashMap::new();
        for (i, group) in self.groups.iter().enumerate() {
            for word in group.defaults.split_whitespace().chain(group.words.split_whitespace()) {
                if self.sql_escapes.is_some() {
                    words.entry(word).or_insert(i);
                } else {
                    words.insert(word, i);
                }
            }
        }
        let mut ranges = Vec::new();
        if let Some(escapes) = self.sql_escapes {
            let offset = self.groups.len() - Kind::COUNT;
            let mut key = String::new();
            sql::scan(text, region, escapes, stop, |range, kind| {
                let mut group = offset + kind as usize;
                if kind == Kind::Word {
                    key.clear();
                    key.extend(text.slice(range.clone()).chars());
                    key.make_ascii_lowercase();
                    if let Some(&index) = words.get(key.as_str()) {
                        group = index;
                    }
                }
                ranges.push((range, group));
            });
            return ranges;
        }
        let text = text.to_string();
        let lang = catalog::language(&self.language);
        let mut pos = 0;
        while let Some(ch) = text[pos..].chars().next() {
            if stop.cancelled() {
                return vec![];
            }
            let rest = &text[pos..];
            if !lang.comment_line.is_empty() && rest.starts_with(&lang.comment_line) {
                pos += rest.find('\n').unwrap_or(rest.len());
            } else if !lang.comment_start.is_empty()
                && !lang.comment_end.is_empty()
                && rest.starts_with(&lang.comment_start)
            {
                pos += lang.comment_start.len();
                pos = text[pos..].find(&lang.comment_end).map_or(text.len(), |n| pos + n + lang.comment_end.len());
            } else if matches!(ch, '"' | '\'' | '\u{60}') {
                pos += ch.len_utf8();
                let mut escape = false;
                for c in text[pos..].chars() {
                    pos += c.len_utf8();
                    if !escape && (c == ch || c == '\n') {
                        break;
                    }
                    escape = !escape && c == '\\';
                }
            } else if ch.is_alphanumeric() || ch == '_' {
                let start = pos;
                pos += rest.find(|c: char| !c.is_alphanumeric() && c != '_').unwrap_or(rest.len());
                if let Some(&group) = words.get(&text[start..pos]) {
                    ranges.push((start..pos, group));
                }
            } else {
                pos += ch.len_utf8();
            }
        }
        ranges
    }
}
