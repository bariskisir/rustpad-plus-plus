mod browser;
pub mod character_range;
pub mod column;
mod commands;
pub mod dock;
mod document_list;
mod documents;
mod editing;
pub mod finder;
mod incremental;
pub mod language_form;
mod launch;
mod links;
mod macros;
pub mod mapper;
mod matching;
pub mod options;
mod outline;
mod preferences;
pub(crate) mod printing;
pub mod projects;
pub mod run;
mod selection;
mod smart;
pub mod table;
mod telemetry;
mod theme;
mod udl;
mod utilities;
mod windows;
mod workspace;

use crate::editor::{encoding::Format, search::Query};
use crate::foundation::{Appearance, Settings, catalog::Menu};
use crate::updates::ReleaseInfo;
use gpui_kit::{
    component::{
        Theme, ThemeMode,
        input::{EditorState, GutterDecorationCollection, InputState, TextDecorationCollection},
    },
    *,
};
use std::{collections::VecDeque, path::PathBuf, time::SystemTime};
use workspace::Workspace;

pub struct Mirror {
    pub selection: selection::SelectionSet,
    pub incremental: TextDecorationCollection,
    pub id: usize,
    pub input: Entity<EditorState>,
    pub smart: TextDecorationCollection,
    pub decorations: links::Decorations,
    pub marks: Vec<TextDecorationCollection>,
    pub bookmarks: GutterDecorationCollection,
}

pub struct Document {
    pub wrap: bool,
    pub hidden: Vec<gpui_kit::component::input::FoldRange>,
    pub right: bool,
    pub mirror: Option<Mirror>,
    pub id: usize,
    pub input: Entity<EditorState>,
    pub path: Option<PathBuf>,
    pub name: String,
    pub saved: SharedString,
    pub format: Format,
    pub original: Format,
    pub external: Option<documents::Disk>,
    pub dirty: bool,
    pub readonly: bool,
    pub file_readonly: bool,
    pub pinned: bool,
    pub renamed: bool,
    pub color: usize,
    pub language: String,
    pub modified: Option<SystemTime>,
    pub bookmarks: GutterDecorationCollection,
    pub smart: TextDecorationCollection,
    pub decorations: links::Decorations,
    pub incremental: TextDecorationCollection,
    pub marks: Vec<TextDecorationCollection>,
    pub anchor: Option<usize>,
    pub selection: selection::SelectionSet,
    pub monitoring: bool,
    pub changes: crate::editor::changes::History,
    pub saving: bool,
}
impl Document {
    pub fn locked(&self) -> bool {
        self.readonly || self.file_readonly || self.monitoring
    }
    pub fn changed(&self) -> bool {
        self.external.is_some() || self.dirty || self.format != self.original
    }
    pub fn title(&self) -> String {
        self.path.as_ref().map_or_else(|| self.name.clone(), |p| crate::foundation::platform::display(p))
    }
}

#[derive(Default)]
pub struct Popup {
    pub root: Option<usize>,
    pub levels: Vec<(Vec<Menu>, f32, f32)>,
    pub scroll: Vec<ScrollHandle>,
    pub selected: Vec<usize>,
}

pub struct Pad {
    _keys: Subscription,
    pub docs: Vec<Document>,
    pub active: usize,
    pub settings: Settings,
    pub dark: bool,
    pub menu: Popup,
    pub dialog: String,
    pub message: String,
    pub fields: Vec<Entity<InputState>>,
    pub query: Query,
    pub character_range: character_range::CharacterRange,
    pub incremental: incremental::Incremental,
    pub workspace: Workspace,
    pub outline: outline::Outline,
    pub projects: projects::Projects,
    pub recording: bool,
    pub recorded: Vec<String>,
    pub release: Option<ReleaseInfo>,
    pub wheel_pixels: [f32; 3],
    pub pinch: [f32; 2],
    pub save_queue: VecDeque<usize>,
    pub closing: VecDeque<usize>,
    pub exiting: bool,
    pub serial: usize,
    pub untitled: usize,
    pub title: String,
    smart: smart::Smart,
    previews: [udl::Preview; 2],
    pub result_focus: FocusHandle,
    pub search_generation: usize,
    pub folder_job: crate::editor::search::Cancellation,
    pub pending_close: Vec<usize>,
    checking_disk: bool,
    pub waiting: bool,
    pub recovery: documents::Recovery,
}

impl Pad {
    pub fn new(settings: Settings, paths: Vec<PathBuf>, w: &mut Window, cx: &mut Context<Self>) -> Self {
        let fields: Vec<_> = (0..10).map(|_| cx.new(|cx| InputState::new(w, cx))).collect();
        for (index, field) in fields.iter().take(crate::editor::printing::PARTS.len()).enumerate() {
            let focus = field.read(cx).focus_handle(cx);
            cx.on_focus(&focus, w, move |pad, _, cx| {
                if pad.dialog == "settings" && pad.workspace.form.page == 14 {
                    pad.workspace.form.print_part = Some(index);
                    cx.notify()
                }
            })
            .detach();
            cx.subscribe(field, move |pad, _, event: &gpui_kit::component::input::InputEvent, cx| {
                if pad.dialog == "settings"
                    && pad.workspace.form.page == 14
                    && matches!(event, gpui_kit::component::input::InputEvent::Change)
                {
                    pad.workspace.form.print_part = Some(index);
                    cx.notify()
                }
            })
            .detach();
        }
        cx.subscribe(&fields[0], |pad, _, event: &gpui_kit::component::input::InputEvent, cx| {
            if !matches!(event, gpui_kit::component::input::InputEvent::Change) {
                return;
            }
            if pad.dialog == "settings" && pad.workspace.form.page == 6 {
                pad.settings.set_edge_columns(&pad.field(0, cx));
            }
            if pad.dialog == "keys" {
                pad.mapper_filter(cx)
            }
            if matches!(pad.dialog.as_str(), "style" | "settings") {
                cx.notify();
            }
        })
        .detach();
        let primary = w.window_handle();
        let entity = cx.weak_entity();
        let keys = cx.intercept_keystrokes(move |event, w, cx| {
            if w.window_handle() == primary {
                let _ = entity.update(cx, |pad, cx| pad.key(event, w, cx));
            }
        });
        let mut pad = Self {
            _keys: keys,
            outline: outline::Outline::new(w, cx),
            projects: projects::Projects::new(cx),
            docs: vec![],
            active: 0,
            settings,
            dark: false,
            menu: Popup::default(),
            dialog: String::new(),
            message: String::new(),
            fields,
            character_range: character_range::CharacterRange::new(w, cx),
            incremental: incremental::Incremental::new(w, cx),
            query: Query { wrap: true, recursive: true, filter: "*".into(), ..Default::default() },
            workspace: Workspace::default(),
            recording: false,
            recorded: vec![],
            release: None,
            wheel_pixels: [0.; 3],
            pinch: [0.; 2],
            save_queue: VecDeque::new(),
            closing: VecDeque::new(),
            exiting: false,
            serial: 0,
            untitled: 0,
            title: String::new(),
            smart: Default::default(),
            previews: Default::default(),
            result_focus: cx.focus_handle(),
            search_generation: 0,
            folder_job: Default::default(),
            pending_close: vec![],
            checking_disk: false,
            waiting: false,
            recovery: documents::Recovery::default(),
        };
        pad.theme(w, cx);
        pad.blank(w, cx);
        cx.observe_in(&cx.entity(), w, |pad, _, w, cx| {
            pad.update_incremental(w, cx);
            pad.update_languages(w, cx);
            pad.update_links(w, cx);
            pad.update_matches(w, cx);
            pad.update_smart(w, cx)
        })
        .detach();
        let weak = cx.weak_entity();
        w.on_window_should_close(cx, move |w, cx| {
            let _ = weak.update(cx, |pad, cx| pad.dispatch("FILE_EXIT", w, cx));
            false
        });
        cx.observe_window_appearance(w, |pad, w, cx| {
            if pad.settings.theme == Appearance::System {
                pad.theme(w, cx)
            }
        })
        .detach();
        if !paths.is_empty() {
            pad.open_paths(paths, w, cx)
        }
        if pad.settings.updates {
            pad.updates(false, w, cx)
        }
        if pad.settings.telemetry_enabled && !cfg!(any(test, feature = "test-support")) {
            pad.track_startup_telemetry(cx);
        }
        pad.watch(w, cx);
        pad
    }

    pub fn doc(&self) -> &Document {
        &self.docs[self.active]
    }
    pub fn current(&mut self) -> &mut Document {
        &mut self.docs[self.active]
    }
    pub fn input(&self) -> Entity<EditorState> {
        self.doc().editor_in(self.workspace.right_active).clone()
    }
    pub fn focus(&self, w: &mut Window, cx: &mut Context<Self>) {
        self.input().update(cx, |input, cx| input.focus(w, cx));
        cx.notify()
    }
    pub fn alert(&mut self, message: impl ToString, cx: &mut Context<Self>) {
        self.message = message.to_string();
        self.dialog = "message".into();
        cx.notify()
    }
}
