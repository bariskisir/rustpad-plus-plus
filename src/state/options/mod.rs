mod associations;
mod choices;
mod controls;
mod indentation;
mod styles;
use super::*;
use crate::foundation::{
    appearance::{FORMS, GLOBAL, PRESETS, STYLE_PAGE, STYLES},
    catalog, platform,
};

#[derive(Default)]
pub struct Form {
    pub associations: associations::Associations,
    association_request: Option<std::sync::Arc<()>>,
    pub page: usize,
    pub indent_language: String,
    pub indent_index: usize,
    pub keywords: Option<Entity<gpui_kit::component::input::TextareaState>>,
    pub schemes: Option<Entity<gpui_kit::component::input::TextareaState>>,
    pub print_part: Option<usize>,
    pub dropdown: String,
    pub cursor: Option<usize>,
    pub combo_scroll: ScrollHandle,
    pub lists: std::collections::BTreeMap<&'static str, ScrollHandle>,
    pub language: String,
    pub style: usize,
    pub help: bool,
    pub selected: String,
}

impl Pad {
    pub fn open_form(&mut self, style: bool, w: &mut Window, cx: &mut Context<Self>) {
        self.workspace.before_settings = Some(self.settings.clone());
        self.dialog = if style { "style" } else { "settings" }.into();
        self.workspace.form = Form { language: GLOBAL.into(), ..Default::default() };
        self.show_page(if style { STYLE_PAGE } else { 0 }, w, cx);
    }
    pub fn show_page(&mut self, page: usize, w: &mut Window, cx: &mut Context<Self>) {
        self.workspace.form.page = page;
        if page == 10 {
            self.load_associations(None, w, cx);
        }
        self.workspace.form.indent_language.clear();
        self.workspace.form.indent_index = 0;
        self.workspace.form.schemes = None;
        self.workspace.form.print_part = None;
        self.workspace.form.dropdown.clear();
        self.workspace.form.selected.clear();
        self.workspace.form.lists.clear();
        for item in &FORMS[page].items {
            if item.kind == "listbox" {
                self.workspace.form.lists.insert(&item.id, ScrollHandle::default());
            }
            if item.id == "URISCHEMES_EDIT" {
                let value = self.control_value(&item.id);
                self.workspace.form.schemes =
                    Some(cx.new(|cx| gpui_kit::component::input::TextareaState::new(w, cx).default_value(value)));
            }
            if let Some(i) = field_index(&item.id) {
                let value = self.control_value(&item.id);
                self.fields[i].update(cx, |field, cx| field.set_value(value, w, cx))
            }
        }
        cx.notify()
    }
    pub fn read_page(&mut self, cx: &App) {
        if self.workspace.form.page == STYLE_PAGE {
            return self.read_style_fields(cx);
        }
        for item in &FORMS[self.workspace.form.page].items {
            if item.id == "URISCHEMES_EDIT"
                && let Some(input) = &self.workspace.form.schemes
            {
                self.settings.values.insert(
                    item.id.clone(),
                    input.read(cx).value().split_whitespace().collect::<Vec<_>>().join(" "),
                );
            }
            let Some(index) = field_index(&item.id) else { continue };
            let value = self.field(index, cx);
            let s = &mut self.settings;
            match item.id.as_str() {
                "COLUMNPOS_EDIT" => s.set_edge_columns(&value),
                "CUSTOMEXT_EDIT" => {}
                "BACKUPDIR_RESTORESESSION_EDIT" => {
                    s.backup_seconds = value.parse().unwrap_or(s.backup_seconds).clamp(1, 86400)
                }
                id if crate::editor::printing::MARGINS.contains(&id) => {
                    let parsed = value.trim().parse::<usize>().unwrap_or(0).min(999);
                    s.values.insert(id.to_string(), parsed.to_string());
                }
                "EDIT_MAXNBFILEVAL" | "EDIT_CUSTOMIZELENGTHVAL" => {
                    let (min, max, default) =
                        if item.id == "EDIT_MAXNBFILEVAL" { (0, 30, 10) } else { (1, 259, 80) };
                    let n = value.parse::<usize>().unwrap_or_else(|_| s.number(&item.id, default)).clamp(min, max);
                    s.values.insert(item.id.clone(), n.to_string());
                }
                "BACKUPDIR_EDIT" => s.backup_directory = value,
                "EDIT_TABSIZEVAL" => self.read_indent(&value),
                "DATETIMEFORMAT_EDIT" => s.date_format = value,
                "SEARCHENGINE_EDIT" if s.enabled("SEARCHENGINE_CUSTOM_RADIO") && value.starts_with("https://") => {
                    s.search_url = value
                }
                id => {
                    s.values.insert(id.into(), value);
                }
            }
        }
    }
    pub fn accept_form(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        self.read_page(cx);
        if !self.settings.tracks_changes() {
            for doc in &mut self.docs {
                doc.changes.clear();
            }
        }
        self.settings.recent.truncate(self.settings.history_limit());
        let before = self.workspace.before_settings.take();
        self.theme(w, cx);
        self.apply_editor(w, cx);
        self.recovery.changed = true;
        if let Some(store) = self.recovery.store.clone() {
            let settings = self.settings.clone();
            self.recovery.serial += 1;
            let serial = self.recovery.serial;
            let selection = settings.cloud_path().map(std::path::Path::to_owned);
            self.work(
                w,
                cx,
                move || Ok(store.save_settings(serial, &settings)),
                move |pad, result, _, cx| {
                    if let Err(error) = result
                        && !pad.waiting
                        && pad.dialog.is_empty()
                        && pad.settings.cloud_path() == selection.as_deref()
                    {
                        if let Some(before) = before
                            && before.cloud_path() != selection.as_deref()
                        {
                            for key in ["WITHCLOUD_RADIO", "NOCLOUD_RADIO"] {
                                pad.settings.options.insert(key.into(), before.enabled(key));
                            }
                            if let Some(value) = before.values.get("CLOUDPATH_EDIT") {
                                pad.settings.values.insert("CLOUDPATH_EDIT".into(), value.clone());
                            } else {
                                pad.settings.values.remove("CLOUDPATH_EDIT");
                            }
                        }
                        pad.alert(format!("{error:#}"), cx);
                    }
                },
            );
        }
        self.checkpoint(w, cx)
    }

    pub fn style_language(&self) -> &str {
        let lang = &self.workspace.form.language;
        PRESETS.get(&self.settings.preset).and_then(|p| p.labels.get(lang)).map_or(lang, String::as_str)
    }
    pub fn style_rows(&self) -> Vec<(String, String, String)> {
        let f = &self.workspace.form;
        if f.language == GLOBAL {
            if let Some(preset) = PRESETS.get(&self.settings.preset) {
                return preset.widgets.clone();
            }
            return STYLES.iter().map(|(name, fg, bg)| ((*name).into(), (*fg).into(), (*bg).into())).collect();
        }
        let lang = self.style_language();
        crate::foundation::lexer::get(lang)
            .map(|lex| {
                lex.rows
                    .iter()
                    .map(|row| {
                        let key = row.key(lang);
                        (row.0.clone(), key.clone(), format!("{key}.background"))
                    })
                    .collect()
            })
            .unwrap_or_default()
    }
    pub fn style_row(&self) -> (String, String, String) {
        self.style_rows().into_iter().nth(self.workspace.form.style).unwrap_or_default()
    }
    pub fn pick_color(&mut self, key: String, value: u32, w: &mut Window, cx: &mut Context<Self>) {
        if key == "toolbar" || key.starts_with("CUSTOMIZED_COLOR") {
            self.settings.theme_colors.insert(key, value);
        } else {
            self.settings.colors.insert(key, value);
        }
        self.workspace.form.dropdown.clear();
        self.theme(w, cx)
    }
    pub fn browse_folder(&mut self, id: &str, w: &mut Window, cx: &mut Context<Self>) {
        let page = self.workspace.form.page;
        let index = usize::from(id == "BACKUPDIR_BROWSE_BUTTON");
        self.work(
            w,
            cx,
            || Ok(rfd::FileDialog::new().pick_folder()),
            move |pad, result, w, cx| {
                if pad.dialog == "settings"
                    && pad.workspace.form.page == page
                    && let Some(path) = result
                {
                    pad.fields[index].update(cx, |field, cx| field.set_value(platform::display(&path), w, cx));
                }
            },
        )
    }
}

pub fn field_index(id: &str) -> Option<usize> {
    if let Some(i) = crate::editor::printing::PARTS.iter().position(|(key, _)| *key == id) {
        return Some(i);
    }
    if let Some(i) = crate::editor::printing::MARGINS.iter().position(|key| *key == id) {
        return Some(6 + i);
    }
    Some(match id {
        "COLUMNPOS_EDIT"
        | "CUSTOMEXT_EDIT"
        | "CLOUDPATH_EDIT"
        | "EDIT_SESSIONFILEEXT"
        | "EDIT_TABCOMPACTLABELLEN"
        | "BACKUPDIR_RESTORESESSION_EDIT"
        | "EDIT_TABSIZEVAL"
        | "DATETIMEFORMAT_EDIT"
        | "EDIT_MAXNBFILEVAL"
        | "OPENSAVEDIR_ALWAYSON_EDIT"
        | "SEARCHENGINE_EDIT"
        | "EDIT_PERFORMANCE_FILESIZE"
        | "FILLFINDWHAT_THRESHOLD_EDIT"
        | "EDIT_OPENDELIMITER"
        | "MACHEDPAIROPEN_EDIT1" => 0,
        "EDIT_WORKSPACEFILEEXT"
        | "BACKUPDIR_EDIT"
        | "EDIT_CUSTOMIZELENGTHVAL"
        | "EDIT_CLOSEDELIMITER"
        | "MACHEDPAIRCLOSE_EDIT1" => 1,
        "WORDCHAR_CUSTOM_EDIT" | "MACHEDPAIROPEN_EDIT2" => 2,
        "MACHEDPAIRCLOSE_EDIT2" => 3,
        "MACHEDPAIROPEN_EDIT3" => 4,
        "MACHEDPAIRCLOSE_EDIT3" => 5,
        _ => return None,
    })
}
