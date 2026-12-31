pub mod appearance;
pub mod associations;
pub mod catalog;
pub mod clipboard;
pub mod cloud;
pub mod history;
pub mod large_file;
pub mod lexer;
pub mod library;
pub mod locale;
pub mod platform;
pub mod projects;
pub mod session;
pub mod session_file;
pub mod session_layout;
pub mod udl;
pub mod xml;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::PathBuf;

pub const APP_NAME: &str = "Rustpad++";
pub const APP_VERSION: &str = env!("CARGO_PKG_VERSION");
pub const DEFAULT_REPO_NAME: &str = env!("CARGO_PKG_NAME");
pub const DEFAULT_REPO_OWNER: &str = "bariskisir";

#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize, JsonSchema, PartialEq, Eq)]
pub enum Appearance {
    System,
    #[default]
    Light,
    Dark,
}

#[derive(Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(default)]
pub struct Settings {
    pub theme: Appearance,
    pub font: String,
    pub size: u16,
    pub wrap: bool,
    pub indent: bool,
    pub numbers: bool,
    pub toolbar: bool,
    pub status: bool,
    pub tabs: usize,
    pub hard_tabs: bool,
    pub restore: bool,
    pub snapshot: bool,
    pub backup_seconds: u32,
    pub backup_mode: u8,
    pub backup_directory: String,
    pub updates: bool,
    #[schemars(description = "Share anonymous startup telemetry with Microsoft Application Insights.")]
    pub telemetry_enabled: bool,
    pub recent: Vec<PathBuf>,
    pub session: Vec<PathBuf>,
    pub shortcuts: BTreeMap<String, String>,
    pub macros: BTreeMap<String, Vec<String>>,
    pub date_format: String,
    pub search_url: String,
    pub proxy: String,
    pub context: Vec<String>,
    pub preset: String,
    pub override_font: String,
    pub override_size: u16,
    pub options: BTreeMap<String, bool>,
    pub values: BTreeMap<String, String>,
    pub theme_colors: BTreeMap<String, u32>,
    pub colors: BTreeMap<String, u32>,
    pub plugins: BTreeMap<String, Vec<String>>,
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            theme: Appearance::default(),
            font: if cfg!(windows) {
                "Courier New"
            } else if cfg!(target_os = "macos") {
                "Menlo"
            } else {
                "DejaVu Sans Mono"
            }
            .into(),
            size: 13,
            wrap: false,
            indent: true,
            numbers: true,
            toolbar: true,
            status: true,
            tabs: 4,
            hard_tabs: true,
            restore: true,
            snapshot: true,
            backup_seconds: 7,
            backup_mode: 0,
            backup_directory: String::new(),
            updates: true,
            telemetry_enabled: true,
            recent: vec![],
            session: vec![],
            macros: BTreeMap::new(),
            shortcuts: BTreeMap::new(),
            date_format: "yyyy-MM-dd HH:mm:ss".into(),
            proxy: String::new(),
            preset: appearance::DEFAULT.into(),
            override_font: String::new(),
            override_size: 10,
            options: BTreeMap::new(),
            theme_colors: BTreeMap::new(),
            values: BTreeMap::new(),
            colors: appearance::PRESETS.get(appearance::DEFAULT).map(|p| p.colors.clone()).unwrap_or_default(),
            plugins: BTreeMap::new(),
            context: [
                "EDIT_CUT",
                "EDIT_COPY",
                "EDIT_PASTE",
                "EDIT_DELETE",
                "",
                "EDIT_SELECTALL",
                "",
                "EDIT_UPPERCASE",
                "EDIT_LOWERCASE",
                "",
                "EDIT_BLOCK_COMMENT",
                "EDIT_BLOCK_UNCOMMENT",
                "EDIT_STREAM_COMMENT",
                "",
                "EDIT_TOGGLEREADONLY",
            ]
            .iter()
            .map(|s| (*s).into())
            .collect(),
            search_url: "https://www.google.com/search?q=".into(),
        }
    }
}
impl Settings {
    pub fn load() -> anyhow::Result<Self> {
        let path = platform::config().join("preferences.json");
        let mut s: Self = match std::fs::read(path) {
            Ok(data) => serde_json::from_slice(&data)?,
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => Self::default(),
            Err(err) => return Err(err.into()),
        };
        if let Ok(bytes) = std::fs::read(platform::config().join("contextMenu.json"))
            && let Ok(items) = serde_json::from_slice::<Vec<String>>(&bytes)
        {
            s.context = items
        }
        s.normalize();
        Ok(s)
    }

    fn normalize(&mut self) {
        if self.colors.is_empty() {
            self.choose_preset(appearance::DEFAULT)
        }
        self.backup_seconds = self.backup_seconds.clamp(1, 86400);
        self.size = self.size.clamp(8, 72);
        self.tabs = self.tabs.clamp(1, 16);
    }
}
