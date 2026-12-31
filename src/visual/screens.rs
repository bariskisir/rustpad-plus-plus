pub(super) fn selected() -> Vec<String> {
    let mut screens = [
        "editor",
        "status-eol",
        "goto",
        "range",
        "column",
        "numbers",
        "zoom",
        "turkish",
        "switch",
        "style",
        "bespin",
        "languages",
    ]
    .map(String::from)
    .to_vec();
    screens.extend((0..crate::foundation::appearance::STYLE_PAGE).map(|i| format!("page-{i}")));
    screens.extend([
        "smart".to_owned(),
        "incremental".to_owned(),
        "incremental-top".to_owned(),
        "search".to_owned(),
        "results".to_owned(),
        "refine".to_owned(),
        "refined".to_owned(),
        "result-menu".to_owned(),
        "find-files".to_owned(),
        "reload".to_owned(),
        "file".to_owned(),
    ]);
    if std::env::var_os("RUSTPAD_CAPTURE_SEARCH").is_some() {
        screens.retain(|screen| {
            matches!(
                screen.as_str(),
                "editor"
                    | "status-eol"
                    | "goto"
                    | "range"
                    | "column"
                    | "numbers"
                    | "smart"
                    | "incremental"
                    | "incremental-top"
                    | "search"
                    | "results"
                    | "refine"
                    | "refined"
                    | "result-menu"
            )
        });
    }
    if std::env::var_os("RUSTPAD_CAPTURE_PROJECTS").is_some() {
        screens = [
            "editor",
            "outline",
            "outline-sort",
            "folders",
            "folder-menu",
            "projects",
            "project-menu",
            "project-search",
        ]
        .map(String::from)
        .to_vec();
    }
    if std::env::var_os("RUSTPAD_CAPTURE_MAP").is_some() {
        screens = ["editor", "map", "map-scroll", "map-folders", "map-outline", "map-tabs", "map-preview"]
            .map(String::from)
            .to_vec();
    }
    if std::env::var_os("RUSTPAD_CAPTURE_TABS").is_some() {
        screens = ["editor", "tab-context", "tab-colors", "tab-vertical", "tab-rename"].map(String::from).to_vec();
    }
    if std::env::var_os("RUSTPAD_CAPTURE_UDL").is_some() {
        screens = ["udl", "udl-keys", "udl-comments", "udl-delimiters", "udl-style", "udl-docked"]
            .map(String::from)
            .to_vec();
    }
    if std::env::var_os("RUSTPAD_CAPTURE_REGEX").is_some() {
        screens = [
            "search",
            "regex",
            "regex-replace",
            "links",
            "link-frame",
            "cloud-links",
            "window-tabs",
            "window-menu",
            "save-all",
            "completion",
            "signature",
            "page-12",
            "indent-rust",
        ]
        .map(String::from)
        .to_vec();
    }
    if std::env::var_os("RUSTPAD_CAPTURE_VIEWS").is_some() {
        screens = ["editor", "move-view", "clone-view", "second-view", "rotate-view", "stacked-view"]
            .map(String::from)
            .to_vec();
    }
    if std::env::var_os("RUSTPAD_CAPTURE_RUN").is_some() {
        screens = ["editor", "run", "run-variables", "save-command"].map(String::from).to_vec();
    }
    if std::env::var_os("RUSTPAD_CAPTURE_MACRO").is_some() {
        screens = ["editor", "repeat"].map(String::from).to_vec();
    }
    if std::env::var_os("RUSTPAD_CAPTURE_MAPPER").is_some() {
        screens = ["editor", "mapper", "mapper-edit", "editor-keys"].map(String::from).to_vec();
    }
    if std::env::var_os("RUSTPAD_CAPTURE_WINDOWS").is_some() {
        screens = ["editor", "document-list", "document-options", "windows", "windows-sorted"]
            .map(String::from)
            .to_vec();
    }
    if std::env::var_os("RUSTPAD_CAPTURE_PREFERENCES").is_some() {
        screens = [
            "style",
            "bespin",
            "languages",
            "page-12",
            "indent-rust",
            "page-14",
            "page-18",
            "page-24",
            "lexer-fields",
            "history-menu",
            "current-line",
            "new-encoding",
        ]
        .map(String::from)
        .to_vec();
    }
    if std::env::var_os("RUSTPAD_CAPTURE_MATCHING").is_some() {
        screens = ["brace-pair", "tag-pair", "tag-option"].map(String::from).to_vec();
    }
    if std::env::var_os("RUSTPAD_CAPTURE_TOOLBAR").is_some() {
        screens =
            ["toolbar-regular", "toolbar-filled", "toolbar-tint", "toolbar-custom"].map(String::from).to_vec();
    }
    if std::env::var_os("RUSTPAD_CAPTURE_SYMBOLS").is_some() {
        screens = ["symbols-all", "symbols-plain", "symbols-wrap", "symbols-options"].map(String::from).to_vec();
    }
    if std::env::var_os("RUSTPAD_CAPTURE_ASSOCIATIONS").is_some() {
        screens = ["associations", "associations-custom"].map(String::from).to_vec();
    }
    if std::env::var_os("RUSTPAD_CAPTURE_SUMMARY").is_some() {
        screens = vec!["summary".into()];
    }
    if std::env::var_os("RUSTPAD_CAPTURE_HIDE").is_some() {
        screens = vec!["hide".into()];
    }
    if std::env::var_os("RUSTPAD_CAPTURE_EDGES").is_some() {
        screens = ["edges", "edges-bg", "edges-options"].map(String::from).to_vec();
    }
    if std::env::var_os("RUSTPAD_CAPTURE_CHANGES").is_some() {
        screens =
            ["changes-saved", "changes-edited", "changes-text", "changes-options"].map(String::from).to_vec();
    }
    screens
}
