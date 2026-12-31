use super::*;

#[derive(Default)]
pub struct Workspace {
    pub additional_selection: Option<editing::multiple::AdditionalSelection>,
    pub line_drag: Option<(EntityId, usize)>,
    pub summary_request: u64,
    pub line_request: u64,
    pub paste_request: u64,
    pub matching: matching::Matching,
    pub pending_completion: Option<Task<()>>,
    pub completion: Option<editing::completion::Completion>,
    pub pairs: editing::pairs::Pairs,
    pub links: [links::Preview; 2],
    pub save_choice: usize,
    pub save_all: Option<documents::SaveAll>,
    pub link_target: Option<String>,
    pub launch: crate::app::arguments::Launch,
    pub udl: language_form::Form,
    pub languages: crate::foundation::udl::Library,
    pub column: column::Column,
    pub multi_match: editing::multiple::MatchOptions,
    pub syntax: String,
    pub form: options::Form,
    pub document_list: document_list::DocumentList,
    pub run: run::Run,
    pub repeat: macros::Repeat,
    pub mapper: mapper::Mapper,
    pub windows: windows::Windows,
    pub dock: dock::Dock,
    pub panel: String,
    pub browser: browser::Browser,
    pub clipboard: Vec<String>,
    pub history: finder::History,
    pub result_tabs: documents::ResultTabs,
    pub result_scroll: UniformListScrollHandle,
    pub wrapped_results: Option<ListState>,
    pub results_visible: bool,
    pub second: Option<usize>,
    pub right_tabs: Vec<usize>,
    pub closing_copies: Vec<(usize, bool)>,
    pub right_active: bool,
    pub signature: Option<editing::signature::Signature>,
    pub scroll_sync: documents::ScrollSync,
    pub before_settings: Option<Settings>,
    pub distraction: bool,
    pub compact: bool,
    pub hide_tabs: bool,
    pub sync_v: bool,
    pub sync_h: bool,
    pub recent_tabs: Vec<usize>,
    pub switching: Vec<usize>,
    pub switch_index: usize,
    pub right_down: Option<(bool, EntityId)>,
    pub wheel_switch: bool,
    pub overtype: bool,
    pub goto_offset: bool,
    pub rename_tab: usize,
    pub tab_scroll: [ScrollHandle; 2],
}

impl Pad {
    pub fn work<T: Send + 'static>(
        &self,
        w: &mut Window,
        cx: &mut Context<Self>,
        job: impl FnOnce() -> anyhow::Result<T> + Send + 'static,
        done: impl FnOnce(&mut Self, T, &mut Window, &mut Context<Self>) + 'static,
    ) {
        let weak = cx.weak_entity();
        let task = cx.background_executor().spawn(async move { job() });
        w.spawn(cx, async move |cx| {
            let result = task.await;
            let _ = cx.update(|w, cx| {
                weak.update(cx, |pad, cx| {
                    match result {
                        Ok(value) => done(pad, value, w, cx),
                        Err(error) => pad.alert(format!("{error:#}"), cx),
                    }
                    cx.notify()
                })
            });
        })
        .detach()
    }
}
