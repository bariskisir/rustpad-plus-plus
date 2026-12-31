use super::*;
use crate::assets::fluent::{COLORS, MODES};

const GROUPS: &[&[&str]] = &[
    COLORS,
    &["RADIO_LWALIGN", "RADIO_LWDEF"],
    MODES,
    &["RADIO_ROUNDCORNER_CRLF", "RADIO_PLAINTEXT_CRLF"],
    &["RADIO_NPC_ABBREVIATION", "RADIO_NPC_CODEPOINT"],
    &["NOCLOUD_RADIO", "WITHCLOUD_RADIO"],
    &["MONOINST_RADIO", "MULTIINST_RADIO", "SESSIONININST_RADIO"],
    &["RADIO_NOBG", "RADIO_WYSIWYG", "RADIO_INVERT", "RADIO_BW"],
    &["RADIO_STANDARD", "RADIO_SMALLICON", "RADIO_BIGICON", "RADIO_SMALLICON2", "RADIO_BIGICON2"],
    &["RADIO_CLM_HILITE", "RADIO_CLM_NONE", "RADIO_CLM_FRAME"],
    &[
        "RADIO_DARKMODE_BLACK",
        "RADIO_DARKMODE_RED",
        "RADIO_DARKMODE_GREEN",
        "RADIO_DARKMODE_BLUE",
        "RADIO_DARKMODE_PURPLE",
        "RADIO_DARKMODE_CYAN",
        "RADIO_DARKMODE_OLIVE",
        "RADIO_DARKMODE_CUSTOMIZED",
    ],
    &["RADIO_BOX", "RADIO_SIMPLE", "RADIO_ARROW", "RADIO_CIRCLE", "RADIO_FOLDMARGENONE"],
    &["RADIO_DYNAMIC", "RADIO_CONSTANT"],
    &["RADIO_F_WIN", "RADIO_F_UNIX", "RADIO_F_MAC"],
    &["RADIO_UTF8_NO_BOM", "RADIO_ANSI", "RADIO_UTF8", "RADIO_UTF16BIG", "RADIO_UTF16SMALL", "RADIO_OTHERCP"],
    &["RADIO_FULLFILENAMEPATH", "RADIO_ONLYFILENAME", "RADIO_CUSTOMIZELENTH"],
    &["RADIO_AUTOINDENT_ADVANCED", "RADIO_AUTOINDENT_NONE", "RADIO_AUTOINDENT_BASIC"],
    &["OPENSAVEDIR_FOLLOWCURRENT_RADIO", "OPENSAVEDIR_REMEMBERLAST_RADIO", "OPENSAVEDIR_ALWAYSON_RADIO"],
    &["AUTOC_BOTHRADIO", "AUTOC_FUNCRADIO", "AUTOC_WORDRADIO"],
    &["RADIO_WORDCHAR_DEFAULT", "RADIO_WORDCHAR_CUSTOM"],
    &[
        "SEARCHENGINE_GOOGLE_RADIO",
        "SEARCHENGINE_DUCKDUCKGO_RADIO",
        "SEARCHENGINE_YAHOO_RADIO",
        "SEARCHENGINE_STACKOVERFLOW_RADIO",
        "SEARCHENGINE_CUSTOM_RADIO",
    ],
];

fn group(id: &str) -> Option<&'static [&'static str]> {
    GROUPS.iter().copied().find(|group| group.contains(&id))
}

impl Pad {
    pub fn option_checked(&self, id: &str) -> bool {
        if let Some((_, font, bit)) = self.word_font(id) {
            return font & bit != 0;
        }
        let s = &self.settings;
        match id {
            "CHECK_OPENANSIASUTF8" => self.option_checked("RADIO_UTF8_NO_BOM") && s.enabled(id),
            "CHECK_HIDE" => !s.toolbar,
            "CHECK_HIDESTATUSBAR" => !s.status,
            "CHECK_LINENUMBERMARGE" => s.numbers,
            "CHECK_REMEMBERSESSION" => s.restore,
            "BACKUPDIR_RESTORESESSION_CHECK" => s.snapshot,
            "RADIO_BKNONE" => s.backup_mode == 0,
            "RADIO_BKSIMPLE" => s.backup_mode == 1,
            "RADIO_BKVERBOSE" => s.backup_mode == 2,
            "RADIO_DARKMODE_LIGHTMODE" => s.theme == Appearance::Light,
            "RADIO_DARKMODE_DARKMODE" => s.theme == Appearance::Dark,
            "RADIO_DARKMODE_FOLLOWWINDOWS" => s.theme == Appearance::System,
            "RADIO_USINGTAB" => self.chosen_indent().tabs.hard_tabs,
            "RADIO_REPLACEBYSPACE" => !self.chosen_indent().tabs.hard_tabs,
            "CHECK_DEFAULTTABVALUE" => self.chosen_indent().inherited,
            "CHECK_BACKSPACEUNINDENT" => self.chosen_indent().unindent,
            "CHECK_WORDWRAPBYDEFAULT" => s.wrap,
            "CHECK_TELEMETRY_ENABLED" => s.telemetry_enabled,
            "CHECK_COLUMN2MULTIEDITING" => s.enabled("CHECK_MULTISELECTION") && s.enabled(id),
            _ if group(id).is_some_and(|g| g[0] == id) => {
                !group(id).is_some_and(|g| g[1..].iter().any(|v| s.enabled(v)))
            }
            _ => s.enabled(id),
        }
    }
    pub fn option_active(&self, id: &str) -> bool {
        let s = &self.settings;
        match id {
            "CHECK_OPENANSIASUTF8" => self.option_checked("RADIO_UTF8_NO_BOM"),
            "RADIO_DYNAMIC" | "RADIO_CONSTANT" => s.numbers,
            "CHECK_BOOKMARKMARGE" | "CHECK_MULTISELECTION" => true,
            "CHECK_COLUMN2MULTIEDITING" => s.enabled("CHECK_MULTISELECTION"),
            "CHECK_EDGEBGMODE" => s.edge_columns().count() == 1,
            "CHECK_DEFAULTTABVALUE" => self.workspace.form.indent_index > 0,
            "EDIT_TABSIZEVAL" | "RADIO_USINGTAB" | "RADIO_REPLACEBYSPACE" | "CHECK_BACKSPACEUNINDENT" => {
                !self.chosen_indent().inherited
            }
            "AUTOC_FUNCRADIO"
            | "AUTOC_BOTHRADIO"
            | "AUTOC_WORDRADIO"
            | "AUTOC_BRIEF_CHECK"
            | "AUTOC_USETAB"
            | "AUTOC_USEENTER"
            | "AUTOC_IGNORENUMBERS" => s.enabled("AUTOC_ENABLECHECK"),
            "CHECK_UPDATESILENTLY" | "CHECK_UPDATEGOTOEOF" => {
                self.control_value("COMBO_FILEUPDATECHOICE") != "Disable"
            }
            "CHECK_SMARTHILITECASESENSITIVE" | "CHECK_SMARTHILITEWHOLEWORDONLY" => {
                s.enabled("CHECK_ENABLSMARTHILITE") && !s.enabled("CHECK_SMARTHILITEUSEFINDSETTINGS")
            }
            "CHECK_SMARTHILITEANOTHERRVIEW" | "CHECK_SMARTHILITEUSEFINDSETTINGS" => {
                s.enabled("CHECK_ENABLSMARTHILITE")
            }
            "CLOUDPATH_EDIT" | "CLOUDPATH_BROWSE_BUTTON" => s.enabled("WITHCLOUD_RADIO"),
            "CHECK_CLICKABLELINK_ENABLE" => true,
            "CHECK_CLICKABLELINK_NOUNDERLINE" | "CHECK_CLICKABLELINK_FULLBOXMODE" | "URISCHEMES_EDIT" => {
                s.enabled("CHECK_CLICKABLELINK_ENABLE")
            }
            _ if COLORS.contains(&id) || MODES.contains(&id) => s.fluent(),
            "CHECK_WITHCUSTOMCOLOR_CRLF"
            | "CHECK_NPC_COLOR"
            | "CHECK_NPC_INCLUDECCUNIEOL"
            | "CHECK_NPC_NOINPUTC0" => true,
            "CHECK_ENABLTAGSMATCHHILITE" => true,
            "CHECK_ENABLTAGATTRHILITE" | "CHECK_HIGHLITENONEHTMLZONE" => s.enabled("CHECK_ENABLTAGSMATCHHILITE"),
            "CHECK_PERFORMANCE_ALLOWBRACEMATCH"
            | "CHECK_PERFORMANCE_ALLOWCLICKABLELINK"
            | "CHECK_PERFORMANCE_ALLOWSMARTHILITE" => s.enabled("CHECK_PERFORMANCE_ENABLE"),
            "CHECK_ENABLSMARTHILITE" => true,
            "CHECK_STYLEMRU" => s.enabled("CHECK_ENABLEDOCSWITCHER"),
            "BACKUPDIR_RESTORESESSION_CHECK" | "CHECK_KEEPABSENTFILESINSESSION" => s.restore,
            "BACKUPDIR_RESTORESESSION_EDIT" => s.restore && s.snapshot,
            "BACKUPDIR_CHECK" => s.backup_mode != 0,
            "BACKUPDIR_EDIT" | "BACKUPDIR_BROWSE_BUTTON" => s.backup_mode != 0 && s.enabled("BACKUPDIR_CHECK"),
            "OPENSAVEDIR_ALWAYSON_EDIT" | "OPENSAVEDIR_ALWAYSON_BROWSE_BUTTON" => {
                s.enabled("OPENSAVEDIR_ALWAYSON_RADIO")
            }
            "SEARCHENGINE_EDIT" => s.enabled("SEARCHENGINE_CUSTOM_RADIO"),
            "EDIT_CUSTOMIZELENGTHVAL" => s.enabled("RADIO_CUSTOMIZELENTH"),
            "WORDCHAR_CUSTOM_EDIT" => s.enabled("RADIO_WORDCHAR_CUSTOM"),
            "CHECK_CLIPBOARDHISTORY"
            | "CHECK_DOCLIST"
            | "CHECK_CHARPANEL"
            | "CHECK_FILEBROWSER"
            | "CHECK_PROJECTPANEL"
            | "CHECK_DOCMAP"
            | "CHECK_FUNCLIST"
            | "CHECK_PRINTLINENUM"
            | "CHECK_PRINTFORMFEED"
            | "CHECK_HBOLD"
            | "CHECK_HITALIC"
            | "CHECK_FBOLD"
            | "CHECK_FITALIC"
            | "DATETIMEFORMAT_REVERSEORDER_CHECK"
            | "CHECK_SCROLLBEYONDLASTLINE"
            | "CHECK_BACKSLASHISESCAPECHARACTERFORSQL"
            | "CHECK_DETECTENCODING"
            | "CHECK_DISABLEADVANCEDSCROLL"
            | "CHECK_RIGHTCLICKKEEPSSELECTION"
            | "CHECK_LINECUTCOPYWITHOUTSELECTION"
            | "SEVERALLINEMODEON_CHECK"
            | "CHECK_HIDE"
            | "CHECK_HIDESTATUSBAR"
            | "CHECK_HIDEMENUBAR"
            | "CHECK_HIDERIGHTSHORTCUTSOFMENUBAR"
            | "CHECK_TAB_HIDE"
            | "CHECK_TAB_MULTILINE"
            | "CHECK_TAB_VERTICAL"
            | "CHECK_TAB_ALTICONS"
            | "CHECK_DBCLICK2CLOSE"
            | "CHECK_TAB_LAST_EXIT"
            | "CHECK_REDUCE"
            | "CHECK_DRAWINACTIVE"
            | "CHECK_ORANGE"
            | "CHECK_ENABLETABCLOSE"
            | "CHECK_ENABLETABPIN"
            | "CHECK_SHOWONLYPINNEDBUTTON"
            | "CHECK_INACTTABDRAWBUTTON"
            | "CHECK_LINENUMBERMARGE"
            | "CHECK_NOEDGE"
            | "CHECK_REMEMBERSESSION"
            | "RADIO_BKNONE"
            | "RADIO_BKSIMPLE"
            | "RADIO_BKVERBOSE"
            | "RADIO_DARKMODE_LIGHTMODE"
            | "RADIO_DARKMODE_DARKMODE"
            | "RADIO_DARKMODE_FOLLOWWINDOWS"
            | "CHECK_WORDWRAPBYDEFAULT"
            | "CHECK_TELEMETRY_ENABLED"
            | "CHECK_ADDNEWDOCONSTARTUP"
            | "CHECK_USECONTENTASTABNAME"
            | "OPENSAVEDIR_CHECK_DROPFOLDEROPENFILES"
            | "CHECK_DONTCHECKHISTORY"
            | "CHECK_INSUBMENU"
            | "CHECK_LANGMENUCOMPACT"
            | "CHECK_FILL_FIND_FIELD_WITH_SELECTED"
            | "CHECK_FILL_DIR_FIELD_FROM_ACTIVE_DOC"
            | "CHECK_FILL_FIND_FIELD_SELECT_CARET"
            | "CHECK_MONOSPACEDFONT_FINDDLG"
            | "CHECK_FIF_IGNOREOPENEDFILES"
            | "CHECK_FINDDLG_ALWAYS_VISIBLE"
            | "CHECK_SHOWONCEPERFOUNDLINE"
            | "CHECK_MARKALLCASESENSITIVE"
            | "CHECK_MARKALLWHOLEWORDONLY"
            | "CHECK_CHANGHISTORYMARGIN"
            | "CHECK_CHANGHISTORYINDICATOR"
            | "CHECK_FOLDINGTOGGLE"
            | "CHECK_PERFORMANCE_SUPPRESS2GBWARNING"
            | "CHECK_PERFORMANCE_ENABLE"
            | "CHECK_PERFORMANCE_DEACTIVATEWORDWRAP"
            | "CHECK_PERFORMANCE_ALLOWAUTOCOMPLETION"
            | "CHECK_SAVEALLCONFIRM"
            | "CHECK_SHORTTITLE"
            | "CHECK_ENABLEDOCSWITCHER"
            | "CHECK_LOCK"
            | "FUNC_CHECK"
            | "AUTOC_ENABLECHECK"
            | "AUTOCTAG_CHECK"
            | "AUTOCPARENTHESES_CHECK"
            | "AUTOCBRACKET_CHECK"
            | "AUTOCCURLYBRACKET_CHECK"
            | "AUTOC_DOUBLEQUOTESCHECK"
            | "AUTOC_QUOTESCHECK"
            | "SC_TRANSPARENT_CHECK"
            | "BOLD_CHECK"
            | "ITALIC_CHECK"
            | "UNDERLINE_CHECK"
            | "GLOBAL_FG_CHECK"
            | "GLOBAL_BG_CHECK"
            | "GLOBAL_FONT_CHECK"
            | "GLOBAL_FONTSIZE_CHECK"
            | "GLOBAL_BOLD_CHECK"
            | "GLOBAL_ITALIC_CHECK"
            | "GLOBAL_UNDERLINE_CHECK" => true,
            _ if id.starts_with("RADIO_DARKMODE_") => self.dark,
            _ => group(id).is_some() || field_index(id).is_some(),
        }
    }
    pub fn toggle_option(&mut self, id: &str, w: &mut Window, cx: &mut Context<Self>) {
        if let Some((key, font, bit)) = self.word_font(id) {
            self.settings.values.insert(key, (font ^ bit).to_string());
            cx.notify();
            return;
        }
        let on = !self.option_checked(id);
        let s = &mut self.settings;
        match id {
            "CHECK_MULTISELECTION" if !on => {
                s.options.insert(id.into(), false);
                s.options.insert("CHECK_COLUMN2MULTIEDITING".into(), false);
            }
            "CHECK_COLUMN2MULTIEDITING" if !s.enabled("CHECK_MULTISELECTION") => return,
            "CHECK_HIDE" => s.toolbar = !on,
            "CHECK_HIDESTATUSBAR" => s.status = !on,
            "CHECK_LINENUMBERMARGE" => s.numbers = on,
            "CHECK_REMEMBERSESSION" => s.restore = on,
            "BACKUPDIR_RESTORESESSION_CHECK" => s.snapshot = on,
            "RADIO_BKNONE" => s.backup_mode = 0,
            "RADIO_BKSIMPLE" => s.backup_mode = 1,
            "RADIO_BKVERBOSE" => s.backup_mode = 2,
            "RADIO_DARKMODE_LIGHTMODE" => s.theme = Appearance::Light,
            "RADIO_DARKMODE_DARKMODE" => s.theme = Appearance::Dark,
            "RADIO_DARKMODE_FOLLOWWINDOWS" => s.theme = Appearance::System,
            "CHECK_DEFAULTTABVALUE" | "RADIO_USINGTAB" | "RADIO_REPLACEBYSPACE" | "CHECK_BACKSPACEUNINDENT" => {
                return self.toggle_indent(id, w, cx);
            }
            "CHECK_WORDWRAPBYDEFAULT" => {
                s.wrap = on;
                cx.notify();
                return;
            }
            "CHECK_TELEMETRY_ENABLED" => {
                s.telemetry_enabled = on;
                cx.notify();
                return;
            }
            _ if let Some(g) = group(id) => {
                for key in g {
                    s.options.insert((*key).into(), *key == id);
                }
                if g[0] == "RADIO_UTF8_NO_BOM" && id != g[0] {
                    s.options.insert("CHECK_OPENANSIASUTF8".into(), false);
                }
                if id.starts_with("SEARCHENGINE_") {
                    s.search_url = match id {
                        "SEARCHENGINE_DUCKDUCKGO_RADIO" => "https://duckduckgo.com/?q=",
                        "SEARCHENGINE_YAHOO_RADIO" => "https://search.yahoo.com/search?p=",
                        "SEARCHENGINE_STACKOVERFLOW_RADIO" => "https://stackoverflow.com/search?q=",
                        _ => "https://www.google.com/search?q=",
                    }
                    .into()
                }
            }
            _ => {
                s.options.insert(id.into(), on);
            }
        }
        self.theme(w, cx);
        self.apply_editor(w, cx)
    }
}
