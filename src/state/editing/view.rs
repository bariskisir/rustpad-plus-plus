use super::*;
use crate::{
    editor::{encoding, lines},
    foundation::catalog,
};

impl Document {
    pub fn set_wrap(&mut self, wrap: bool, w: &mut Window, cx: &mut App) {
        if self.wrap == wrap {
            return;
        }
        self.wrap = wrap;
        for editor in self.editors() {
            editor.update(cx, |input, cx| {
                let height = input.line_height().map(f32::from).map(f64::from).unwrap_or(1.).max(1.);
                let row = -input.scroll_y_f64() / height;
                let line = input.display_map().display_row_to_buffer_line(row as usize);
                input.set_soft_wrap(wrap, w, cx);
                let next = input.display_map().buffer_line_to_display_row(line);
                input.set_scroll_y_f64(-(next as f64 + row.fract()) * height, cx);
            });
        }
    }
}

impl Pad {
    pub fn language(&mut self, id: &str, cx: &mut Context<Self>) {
        self.current().language = id.into();
        for editor in self.doc().editors() {
            editor.update(cx, |i, cx| {
                i.set_tab_size(self.settings.tab_size(id), cx);
                i.set_highlighter(catalog::syntax(id), cx)
            })
        }
    }

    pub fn format(&mut self, id: &str, w: &mut Window, cx: &mut Context<Self>) {
        if self.doc().locked() {
            return;
        }
        match id {
            "TODOS" => self.current().format.eol = "\r\n",
            "TOUNIX" => self.current().format.eol = "\n",
            "TOMAC" => self.current().format.eol = "\r",
            _ if id.starts_with("CONV2_") => self.current().format.encoding = id[6..].into(),
            _ => {
                let text = self.input().read(cx).value();
                match self.doc().format.encode(&text).and_then(|data| encoding::decode(&data, Some(id))) {
                    Ok((next, format)) => {
                        if next != text.as_str() {
                            self.replace(0..text.len(), next, false, w, cx)
                        }
                        self.current().format = format
                    }
                    Err(e) => self.alert(e, cx),
                }
            }
        }
    }
    pub fn apply_editor(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        let s = &self.settings;
        for doc in &self.docs {
            let tabs = s.tab_size(&doc.language);
            for editor in doc.editors() {
                editor.update(cx, |input, cx| {
                    let large = s.large(input.text().len());
                    input.set_smart_indent(
                        !s.enabled("RADIO_AUTOINDENT_NONE") && !s.enabled("RADIO_AUTOINDENT_BASIC"),
                        w,
                        cx,
                    );
                    input.set_folding(!large && !s.enabled("RADIO_FOLDMARGENONE"), w, cx);
                    input.set_wrapping_indent(s.wrap_indent(), w, cx);
                    input.set_indent_guides(s.indent, w, cx);
                    input.set_scroll_beyond_last_line(
                        s.enabled("CHECK_SCROLLBEYONDLASTLINE").then_some(20),
                        w,
                        cx,
                    );
                    input.set_tab_size(tabs, cx)
                })
            }
        }
    }

    pub fn view(&mut self, id: &str, w: &mut Window, cx: &mut Context<Self>) {
        let active = self.doc().id;
        match id {
            "VIEW_ZOOMIN" | "VIEW_ZOOMOUT" | "VIEW_ZOOMRESTORE" | "VIEW_ZOOM_SYNC" => {
                let right = self.workspace.right_active;
                self.change_zoom(id, right, cx);
            }
            "VIEW_FULLSCREENTOGGLE" => w.toggle_fullscreen(),
            "VIEW_POSTIT" => self.workspace.compact = !self.workspace.compact,
            "VIEW_DISTRACTIONFREE" => self.workspace.distraction = !self.workspace.distraction,
            "VIEW_TAB_START" | "VIEW_TAB_END" | "VIEW_TAB_NEXT" | "VIEW_TAB_PREV" => self.select_tab(id, w, cx),
            "VIEW_TAB_MOVEFORWARD" | "VIEW_TAB_MOVEBACKWARD" | "VIEW_GOTO_START" | "VIEW_GOTO_END" => {
                self.move_tab(id, w, cx)
            }
            _ if let Some(direction) = id.strip_prefix("VIEW_RECT_") => self.column_select(direction, cx),
            "VIEW_SCROLL_UP" | "VIEW_SCROLL_DOWN" => self.scroll_line(id.ends_with("DOWN"), cx),
            _ if id.starts_with("VIEW_PARAGRAPH_") => {
                self.paragraph(id.ends_with("DOWN"), id.contains("SELECT"), cx)
            }
            "VIEW_MONITORING" => self.current().monitoring = !self.doc().monitoring,
            "VIEW_SYNSCROLLV" | "VIEW_SYNSCROLLH" => self.toggle_scroll_sync(id.ends_with('V'), cx),
            "VIEW_CLONE_TO_ANOTHER_VIEW" => self.transfer_view(true, w, cx),
            "VIEW_GOTO_ANOTHER_VIEW" => self.transfer_view(false, w, cx),
            "VIEW_SWITCHTO_OTHER_VIEW" => self.switch_view(!self.workspace.right_active, w, cx),
            "VIEW_WRAP" => {
                let wrap = !self.doc().wrap;
                self.current().set_wrap(wrap, w, cx);
                self.recovery.changed = true;
                cx.notify();
            }
            "VIEW_INDENT_GUIDE" => {
                self.settings.indent = !self.settings.indent;
                self.apply_editor(w, cx)
            }
            "VIEW_ALL_CHARACTERS"
            | "VIEW_TAB_SPACE"
            | "VIEW_EOL"
            | "VIEW_NPC"
            | "VIEW_NPC_CCUNIEOL"
            | "VIEW_WRAP_SYMBOL" => {
                self.settings.toggle_symbol(id);
                let spaces = self.settings.enabled("VIEW_TAB_SPACE");
                for editor in self.docs.iter().flat_map(Document::editors) {
                    editor.update(cx, |i, cx| i.set_show_whitespaces(spaces, w, cx))
                }
            }
            "VIEW_SUMMARY" => self.show_summary(w, cx),
            _ if id.starts_with("VIEW_TAB_COLOUR_") => self.current().color = id[16..].parse().unwrap_or_default(),
            _ if id.strip_prefix("VIEW_TAB").is_some_and(|s| s.parse::<usize>().is_ok()) => {
                self.select_tab(id, w, cx)
            }
            "VIEW_HIDELINES" => self.hide_lines(cx),
            _ if id.contains("FOLD") => self.fold(id, cx),
            _ if let Some(sort) = table::Sort::from_command(id) => self.sort_documents(sort, active, w, cx),
            _ => self.unsupported(id, cx),
        }
    }

    fn fold(&self, id: &str, cx: &mut Context<Self>) {
        use gpui_kit::component::input::RopeExt;
        self.input().update(cx, |i, cx| {
            let custom = self.workspace.languages.get(&self.doc().language).is_some();
            let mut ranges = if custom { i.fold_candidates().to_vec() } else { lines::folds(&i.value()) };
            let mut sections = self.doc().hidden.clone();
            sections.retain(|r| i.display_map().folded_ranges().contains(r));
            if custom {
                ranges.retain(|r| !self.doc().hidden.contains(r));
            }
            super::hide::combine(&mut ranges, &sections);
            i.apply_highlighter_fold_candidates(ranges, cx);
            let level = id.rsplit('_').next().and_then(|s| s.parse::<usize>().ok());
            let collapse = !id.starts_with("VIEW_UNFOLD");
            let normal = |r: &&gpui_kit::component::input::FoldRange| !sections.contains(r);
            match id {
                "VIEW_FOLDALL" => i.fold_all(cx),
                "VIEW_UNFOLDALL" => {
                    i.unfold_all(cx);
                    for section in sections {
                        i.set_folded(section.start_line, true, cx);
                    }
                }
                _ if let Some(level) = level => {
                    let mut ancestors = vec![];
                    let candidates = i.fold_candidates().to_vec();
                    for range in candidates.iter().filter(normal) {
                        ancestors.retain(|&end| end >= range.end_line && end > range.start_line);
                        if ancestors.len() + 1 == level
                            && i.display_map().is_folded_at(range.start_line) != collapse
                        {
                            i.set_folded(range.start_line, collapse, cx);
                        }
                        ancestors.push(range.end_line);
                    }
                }
                _ => {
                    let row = i.text().offset_to_point(i.cursor()).row;
                    let header = i
                        .fold_candidates()
                        .iter()
                        .rev()
                        .filter(normal)
                        .find(|r| r.start_line <= row && row < r.end_line)
                        .map(|r| r.start_line);
                    if let Some(line) = header {
                        let toggle = self.settings.enabled("CHECK_FOLDINGTOGGLE");
                        let folded = if toggle { !i.display_map().is_folded_at(line) } else { collapse };
                        i.set_folded(line, folded, cx);
                        if folded && row != line {
                            let offset = i.text().line_end_offset(line);
                            i.set_selected_range(offset..offset, cx);
                        }
                    }
                }
            }
        })
    }
}
