use super::*;

impl Document {
    pub fn row_key(&self, right: bool) -> usize {
        if right != self.right
            && let Some(mirror) = &self.mirror
        {
            mirror.id
        } else {
            self.id
        }
    }
    pub fn row_side(&self, key: usize) -> Option<bool> {
        if self.id == key {
            Some(self.right)
        } else {
            self.mirror.as_ref().filter(|m| m.id == key).map(|_| !self.right)
        }
    }

    pub fn in_view(&self, right: bool) -> bool {
        self.right == right || self.mirror.is_some()
    }
    pub fn editor_in(&self, right: bool) -> &Entity<EditorState> {
        if self.right != right
            && let Some(mirror) = &self.mirror
        {
            &mirror.input
        } else {
            &self.input
        }
    }
    pub fn editors(&self) -> impl Iterator<Item = &Entity<EditorState>> {
        std::iter::once(&self.input).chain(self.mirror.iter().map(|mirror| &mirror.input))
    }
}

impl Pad {
    pub fn view_tabs(&self, right: bool) -> Vec<usize> {
        if right {
            let positions: std::collections::HashMap<_, _> =
                self.docs.iter().enumerate().filter(|(_, d)| d.in_view(true)).map(|(i, d)| (d.id, i)).collect();
            self.workspace.right_tabs.iter().filter_map(|id| positions.get(id).copied()).collect()
        } else {
            self.docs.iter().enumerate().filter_map(|(i, d)| d.in_view(false).then_some(i)).collect()
        }
    }

    pub fn visible_doc(&self, right: bool) -> Option<&Document> {
        if right == self.workspace.right_active {
            Some(self.doc())
        } else {
            let id = self.workspace.second?;
            self.docs.iter().find(|doc| doc.id == id)
        }
    }

    pub fn activate_view(&mut self, idx: usize, right: bool) {
        if !self.docs.get(idx).is_some_and(|doc| doc.in_view(right)) {
            return;
        }
        if self.workspace.right_active != right {
            self.workspace.second = Some(self.doc().id);
            self.workspace.right_active = right;
        }
        self.active = idx;
        self.workspace.dock.map.peek = None;
        self.workspace.dock.snapshot = None;
        self.recovery.changed = true;
        self.reveal_tab();
        self.remember_tab();
    }
    pub fn reveal_tab(&self) {
        let right = self.workspace.right_active;
        if let Some(position) = self.view_tabs(right).iter().position(|i| *i == self.active) {
            self.workspace.tab_scroll[usize::from(right)].scroll_to_item(position);
        }
    }
    pub fn select_view(&mut self, idx: usize, right: bool, w: &mut Window, cx: &mut Context<Self>) {
        self.activate_view(idx, right);
        self.focus(w, cx)
    }
    pub fn switch_view(&mut self, right: bool, w: &mut Window, cx: &mut Context<Self>) {
        if right != self.workspace.right_active
            && let Some(i) = self.docs.iter().position(|d| Some(d.id) == self.workspace.second)
        {
            self.select_view(i, right, w, cx)
        }
    }
    pub fn select_tab(&mut self, cmd: &str, w: &mut Window, cx: &mut Context<Self>) {
        let tabs = self.view_tabs(self.workspace.right_active);
        let Some(position) = tabs.iter().position(|i| *i == self.active) else { return };
        let n = tabs.len();
        let index = match cmd {
            "VIEW_TAB_START" => 0,
            "VIEW_TAB_END" => n - 1,
            "VIEW_TAB_NEXT" => (position + 1) % n,
            "VIEW_TAB_PREV" => (position + n - 1) % n,
            _ => cmd
                .strip_prefix("VIEW_TAB")
                .and_then(|s| s.parse::<usize>().ok())
                .unwrap_or_default()
                .saturating_sub(1),
        };
        if let Some(&idx) = tabs.get(index) {
            self.select(idx, w, cx)
        }
    }
    fn neighbor(&self, right: bool) -> Option<usize> {
        let tabs = self.view_tabs(right);
        let i = tabs.iter().position(|&idx| idx == self.active)?;
        tabs.get(i + 1).or_else(|| i.checked_sub(1).and_then(|p| tabs.get(p))).map(|&idx| self.docs[idx].id)
    }
    pub(super) fn restore_views(
        &mut self,
        active: usize,
        prefer_right: bool,
        selected: [Option<usize>; 2],
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.normalize_views();
        self.active = self.docs.iter().position(|d| d.id == active).unwrap_or_default();
        let right = if self.doc().in_view(prefer_right) { prefer_right } else { !prefer_right };
        self.workspace.right_active = right;
        let opposite = self.view_tabs(!right);
        self.workspace.second = opposite
            .iter()
            .find(|&&i| Some(self.docs[i].id) == selected[usize::from(!right)])
            .or_else(|| opposite.first())
            .map(|&i| self.docs[i].id);
        self.select(self.active, w, cx)
    }
    pub(super) fn normalize_views(&mut self) {
        let ids: std::collections::HashSet<_> =
            self.docs.iter().filter(|d| d.in_view(true)).map(|d| d.id).collect();
        self.workspace.right_tabs.retain(|id| ids.contains(id));
        if !self.docs.iter().any(|d| d.in_view(false)) {
            let order = &self.workspace.right_tabs;
            self.docs.sort_by_key(|d| order.iter().position(|id| *id == d.id));
            for doc in &mut self.docs {
                doc.right = false
            }
            self.workspace.right_tabs.clear();
        }
        if self.workspace.right_tabs.is_empty() {
            self.workspace.right_active = false;
            self.workspace.second = None;
            self.workspace.sync_h = false;
            self.workspace.sync_v = false;
        }
    }
    pub(super) fn after_close(&mut self, active: usize) {
        let right = self.workspace.right_active;
        let tabs = self.view_tabs(right);
        let target = tabs
            .iter()
            .copied()
            .find(|&idx| self.docs[idx].id == active)
            .or_else(|| tabs.iter().copied().find(|&idx| idx >= self.active))
            .or_else(|| tabs.last().copied())
            .map(|idx| self.docs[idx].id)
            .or(self.workspace.second);
        self.normalize_views();
        if self.docs.is_empty() {
            return;
        }
        self.active = self.docs.iter().position(|d| Some(d.id) == target).unwrap_or_default();
        let right = self.workspace.right_active;
        if self.workspace.second.is_some()
            && !self.docs.iter().any(|d| Some(d.id) == self.workspace.second && d.in_view(!right))
        {
            self.workspace.second = self.view_tabs(!right).first().map(|&idx| self.docs[idx].id);
        }
        self.reveal_tab();
        self.remember_tab();
    }
    pub(super) fn remove_copy(&mut self, idx: usize, keep_right: bool, cx: &mut Context<Self>) {
        let d = &mut self.docs[idx];
        if let Some(mirror) = d.mirror.take() {
            self.workspace.recent_tabs.retain(|&id| id != mirror.id);
            if d.right != keep_right {
                let selection = mirror.input.read(cx).selected_range();
                let reversed = mirror.input.read(cx).is_selection_reversed();
                d.selection = mirror.selection;
                let offset = mirror.input.read(cx).scroll_offset();
                d.input.update(cx, |i, cx| {
                    i.set_selected_range_with_direction(selection, reversed, cx);
                    d.selection.restore(i, cx);
                    i.set_scroll_offset(offset, cx)
                });
            }
        }
        d.right = keep_right;
    }
    pub(super) fn close_copy(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        let right = self.workspace.right_active;
        let next = self.neighbor(right);
        let other = self.workspace.second;
        self.remove_copy(self.active, !right, cx);
        self.normalize_views();
        let id = next.or(other);
        if let Some(i) = self.docs.iter().position(|d| Some(d.id) == id) {
            self.active = i;
        }
        self.reveal_tab();
        self.remember_tab();
        self.recovery.changed = true;
        self.focus(w, cx);
        self.checkpoint(w, cx);
    }
    pub fn transfer_view(&mut self, clone: bool, w: &mut Window, cx: &mut Context<Self>) {
        let right = self.workspace.right_active;
        let id = self.doc().id;
        let next = if clone { Some(id) } else { self.neighbor(right) };
        if next.is_none() && self.workspace.second.is_none() {
            return;
        }
        if self.doc().mirror.is_some() {
            if !clone {
                self.remove_copy(self.active, !right, cx)
            }
        } else {
            if clone {
                self.create_mirror(self.active, w, cx)
            } else {
                self.current().right = !right;
            }
            if !right {
                let at = if self.doc().pinned {
                    self.workspace
                        .right_tabs
                        .iter()
                        .take_while(|id| self.docs.iter().any(|d| d.id == **id && d.pinned))
                        .count()
                } else {
                    self.workspace.right_tabs.len()
                };
                self.workspace.right_tabs.insert(at, id);
            } else {
                let doc = self.docs.remove(self.active);
                self.active = if doc.pinned { self.docs.partition_point(|d| d.pinned) } else { self.docs.len() };
                self.docs.insert(self.active, doc);
            }
        }
        self.workspace.right_active = !right;
        self.workspace.second = next;
        self.normalize_views();
        self.active = self.docs.iter().position(|d| d.id == id).unwrap_or_default();
        self.reveal_tab();
        self.remember_tab();
        self.recovery.changed = true;
        self.focus(w, cx);
    }
}
