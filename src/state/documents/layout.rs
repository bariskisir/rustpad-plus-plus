use super::*;
use crate::foundation::session_layout::{Entry, Layout};
use gpui_kit::component::input::RopeExt;
use std::collections::{HashMap, HashSet};

fn language_id(name: &str) -> Option<&'static str> {
    if name.is_empty() {
        return None;
    }
    catalog::menus().iter().flat_map(catalog::Menu::all).find_map(|m| {
        let id = m.id.strip_prefix("LANG_")?;
        (m.label.eq_ignore_ascii_case(name) || id.eq_ignore_ascii_case(name)).then_some(id)
    })
}

impl Pad {
    fn row_height(&self, doc: &Document, right: bool) -> f32 {
        (self.document_font(doc, right).1 * 1.15).round()
    }

    pub fn session_layout(&self, cx: &App) -> Layout {
        let mut layout = Layout { right: self.workspace.right_active, ..Default::default() };
        for (side, view) in layout.views.iter_mut().enumerate() {
            let right = side == 1;
            let selected = self.visible_doc(right).map(|d| d.id);
            for idx in self.view_tabs(right) {
                let d = &self.docs[idx];
                let Some(path) = d.path.clone() else { continue };
                if Some(d.id) == selected {
                    layout.selected[side] = view.len()
                }
                let state = d.editor_in(right).read(cx);
                let text = state.text();
                let extra = d.format.eol.len().saturating_sub(1);
                let position = |offset| offset + text.offset_to_point(offset).row * extra;
                let selection = state.selected_range();
                let anchor = if state.cursor() == selection.start { selection.end } else { selection.start };
                let height = state.line_height().map(f32::from).unwrap_or_else(|| self.row_height(d, right));
                let language = catalog::command(&format!("LANG_{}", d.language))
                    .map_or_else(|| d.language.trim_start_matches("UDL:").to_owned(), |m| m.label.clone());
                view.push(Entry {
                    path,
                    anchor: position(anchor),
                    cursor: position(state.cursor()),
                    first: (-state.scroll_y_f64() / f64::from(height.max(1.))).floor() as usize,
                    x: (-f32::from(state.scroll_offset().x)).round() as usize,
                    language,
                    readonly: d.readonly && !d.monitoring,
                    color: d.color,
                    pinned: d.pinned,
                    wrap: Some(d.wrap),
                    marks: d
                        .bookmarks
                        .get_ranges(cx)
                        .into_iter()
                        .map(|r| text.offset_to_point(r.start).row)
                        .collect(),
                    folds: state.display_map().folded_ranges().iter().map(|r| r.start_line).collect(),
                });
            }
        }
        if layout.views[usize::from(layout.right)].is_empty() {
            layout.right = !layout.views[1].is_empty()
        }
        layout
    }

    fn apply_entry(&mut self, idx: usize, item: &Entry, right: bool, w: &mut Window, cx: &mut Context<Self>) {
        self.active = idx;
        if self.doc().right != right && self.doc().mirror.is_none() {
            self.create_mirror(idx, w, cx);
        }
        let height = self.row_height(&self.docs[idx], right);
        let d = &mut self.docs[idx];
        d.readonly |= item.readonly;
        d.pinned = item.pinned;
        d.color = item.color;
        if let Some(wrap) = item.wrap {
            let wrap = self.settings.document_wrap(d.input.read(cx).text().len(), Some(wrap));
            d.set_wrap(wrap, w, cx);
        }
        if self.workspace.languages.languages.iter().any(|lang| lang.name == item.language) {
            d.language = format!("UDL:{}", item.language);
        } else if let Some(id) = language_id(&item.language) {
            d.language = id.to_owned();
        }
        let input = d.editor_in(right);
        let extra = d.format.eol.len().saturating_sub(1);
        let large = self.settings.large(input.read(cx).text().len());
        let syntax = catalog::syntax(&d.language);
        input.update(cx, |i, cx| {
            i.set_tab_size(self.settings.tab_size(&d.language), cx);
            let anchor = editing::byte_target(i.text(), item.anchor, extra);
            let cursor = editing::byte_target(i.text(), item.cursor, extra);
            if !large {
                i.set_highlighter(syntax, cx);
                if !item.folds.is_empty() {
                    i.apply_highlighter_fold_candidates(crate::editor::lines::folds(&i.value()), cx);
                    for &row in &item.folds {
                        if row < i.text().lines_len() {
                            i.set_folded(row, true, cx);
                        }
                    }
                }
            }
            i.set_selected_range_with_direction(anchor.min(cursor)..anchor.max(cursor), cursor < anchor, cx);
            let y = item.first.min(i.text().lines_len()) as f32 * height;
            i.set_scroll_offset(point(px(-(item.x.min(i32::MAX as usize) as f32)), px(-y)), cx);
        });
        if !item.marks.is_empty() {
            let value = input.read(cx).value();
            let count = input.read(cx).text().lines_len();
            self.set_bookmarks(item.marks.iter().copied().filter(|&row| row < count).collect(), &value, cx);
        }
    }

    pub(super) fn apply_session_layout(
        &mut self,
        layout: &Layout,
        created: &HashSet<usize>,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let by_path: HashMap<_, _> =
            self.docs.iter().enumerate().filter_map(|(idx, d)| Some((d.path.clone()?, idx))).collect();
        let main: HashSet<_> = layout.views[0].iter().map(|e| &e.path).collect();
        let mut selected = [None, None];
        let current = self.doc().id;
        self.workspace.right_tabs.retain(|id| !created.contains(id));
        for (side, view) in layout.views.iter().enumerate() {
            let right = side == 1;
            for (slot, item) in view.iter().enumerate() {
                let Some(&idx) = by_path.get(&item.path) else { continue };
                let id = self.docs[idx].id;
                if created.contains(&id) {
                    self.docs[idx].right = right && !main.contains(&item.path);
                    if right && !self.workspace.right_tabs.contains(&id) {
                        self.workspace.right_tabs.push(id)
                    }
                    self.apply_entry(idx, item, right, w, cx);
                }
                if slot == layout.selected[side] && self.docs[idx].in_view(right) {
                    selected[side] = Some(id)
                }
            }
        }
        self.docs.sort_by_key(|d| !d.pinned);
        let pinned: HashSet<_> = self.docs.iter().filter(|d| d.pinned).map(|d| d.id).collect();
        self.workspace.right_tabs.sort_by_key(|id| !pinned.contains(id));
        let active = selected[usize::from(layout.right)].unwrap_or(current);
        self.restore_views(active, layout.right, selected, w, cx);
    }
}
