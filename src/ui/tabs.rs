use crate::state::Pad;
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::{prelude::FluentBuilder, *};
#[derive(Clone)]
pub(super) struct DragTab {
    pub(super) right: bool,
    id: usize,
    label: String,
    pinned: bool,
}

impl Render for DragTab {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .px(px(7.))
            .py(px(3.))
            .bg(rgb(0xe4efff))
            .border_1()
            .border_color(rgb(0x4986f0))
            .text_color(rgb(0x111111))
            .child(self.label.clone())
    }
}
fn vertical_label(label: &str, color: Hsla) -> impl IntoElement {
    let text = crate::foundation::xml::escaped(label);
    let height = label.chars().map(|ch| if ch.is_ascii() { 8 } else { 14 }).sum::<usize>().clamp(46, 224);
    let data = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="20" height="{height}"><text transform="translate(15 {height}) rotate(-90)" font-family="Segoe UI, sans-serif" font-size="14" xml:space="preserve">{text}</text></svg>"#
    );
    svg().text_color(color).data(data.as_bytes()).w(px(20.)).h(px(height as f32)).flex_shrink_0()
}

impl Pad {
    pub(crate) fn tab_icon(&self, doc: &crate::state::Document) -> &'static str {
        let alt = self.settings.enabled("CHECK_TAB_ALTICONS");
        if doc.file_readonly && !doc.monitoring {
            return if alt {
                "tabs/readonly_sys_alt.ico"
            } else if self.dark {
                "tabs/readonly_sys.ico"
            } else {
                "tabs/readonly_sys_light.ico"
            };
        }
        let icons = if alt {
            ["tabs/saved_alt.ico", "tabs/unsaved_alt.ico", "tabs/readonly_alt.ico", "monitoring.png"]
        } else if self.dark {
            ["tabs/empty.ico", "tabs/unsaved.ico", "tabs/readonly.ico", "tabs/monitoring.ico"]
        } else {
            ["saved.png", "unsaved.png", "readonly.png", "monitoring.png"]
        };
        icons[if doc.monitoring {
            3
        } else if doc.readonly {
            2
        } else {
            usize::from(doc.changed())
        }]
    }
    pub(super) fn receive_tab(&mut self, entry: &DragTab, right: bool, w: &mut Window, cx: &mut Context<Self>) {
        if self.waiting || !self.dialog.is_empty() || self.settings.enabled("CHECK_LOCK") {
            return;
        }
        let Some(index) = self.docs.iter().position(|d| d.id == entry.id && d.in_view(entry.right)) else {
            return;
        };
        self.select_view(index, entry.right, w, cx);
        if right == entry.right {
            self.tab_drop_menu(w.mouse_position(), cx)
        } else {
            self.transfer_view(w.modifiers().control, w, cx)
        }
    }
    pub(super) fn visible_tabs(&self, full: bool) -> Option<bool> {
        (!full && !self.workspace.hide_tabs && !self.settings.enabled("CHECK_TAB_HIDE"))
            .then(|| self.settings.enabled("CHECK_TAB_VERTICAL"))
    }
    pub(super) fn pane(
        &self,
        right: bool,
        tabs: Option<bool>,
        percent: f32,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let mut pane = div()
            .id(("pane", usize::from(right)))
            .flex()
            .flex_1()
            .flex_grow(percent)
            .min_w_0()
            .min_h_0()
            .overflow_hidden()
            .when(tabs != Some(true), Styled::flex_col);
        if let Some(vertical) = tabs {
            pane = pane.child(self.tabs(vertical, right, cx));
        }
        if let Some(doc) = self.visible_doc(right) {
            pane = pane.child(self.editor(doc, doc.editor_in(right), right, cx));
        }
        pane
    }
    pub(super) fn tabs(&self, vertical: bool, right: bool, cx: &mut Context<Self>) -> impl IntoElement {
        let s = &self.settings;
        let size = if s.enabled("CHECK_REDUCE") { 30. } else { 36. };
        let wrap = s.enabled("CHECK_TAB_MULTILINE");
        let mut row = div()
            .id(("tabs", usize::from(right)))
            .on_drop(cx.listener(move |pad, entry: &DragTab, w, cx| {
                if entry.right != right {
                    cx.stop_propagation();
                    pad.receive_tab(entry, right, w, cx)
                }
            }))
            .track_scroll(&self.workspace.tab_scroll[usize::from(right)])
            .flex()
            .flex_shrink_0()
            .items_end()
            .when(vertical, |d| d.flex_col().h_full().when(!wrap, |d| d.w(px(size)).overflow_y_scroll()))
            .when(!vertical, |d| d.w_full().when(!wrap, |d| d.h(px(size)).overflow_x_scroll()))
            .when(wrap, Styled::flex_wrap)
            .bg(self.color(0xe4e4e4, 0x282828))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |pad, e: &MouseDownEvent, w, cx| {
                    if e.click_count == 2 {
                        pad.switch_view(right, w, cx);
                        pad.blank(w, cx)
                    }
                }),
            );
        let visible = self.visible_doc(right).map(|doc| doc.id);
        for idx in self.view_tabs(right) {
            let d = &self.docs[idx];
            let selected = visible == Some(d.id);
            let hover = self.hover();
            let bg = if d.color != 0 {
                self.tab_color(d.color)
            } else if selected || !s.enabled("CHECK_DRAWINACTIVE") {
                self.paper()
            } else {
                self.color(0xc1c1c1, 0x333333)
            };
            let title = d.title();
            let show = selected || s.enabled("CHECK_INACTTABDRAWBUTTON");
            let pin = s.enabled("CHECK_ENABLETABPIN")
                && (d.pinned || (show && !s.enabled("CHECK_SHOWONLYPINNEDBUTTON")));
            let close = show && s.enabled("CHECK_ENABLETABCLOSE");
            let label = d.name.clone();
            let limit = s.number("EDIT_TABCOMPACTLABELLEN", 0);
            let label = if limit > 0 && label.chars().count() > limit {
                format!("{}…", label.chars().take(limit).collect::<String>())
            } else {
                label
            };

            let disk = img(self.tab_icon(d)).size(px(19.));
            let id = d.id;
            let popup = s.enabled("CHECK_ENABLEDOCPEEKER") && !selected && self.workspace.second != Some(id);
            let map =
                self.workspace.dock.active == crate::state::dock::MAP && s.enabled("CHECK_ENABLEDOCPEEKONMAP");
            let thickness = px(if selected { size } else { size - 2. });
            let stripe = px(if selected { 4. } else { 1. });
            let caption = if vertical {
                vertical_label(&label, if selected { self.ink() } else { self.color(0x797979, 0xbfbfbf) })
                    .into_any_element()
            } else {
                div().max_w(px(224.)).truncate().child(label.clone()).into_any_element()
            };
            let tab = div()
                .id(("tab", id))
                .when(!s.enabled("CHECK_LOCK"), |tab| {
                    let pinned = d.pinned;
                    tab.on_drag(DragTab { right, id, label: label.clone(), pinned }, |entry, _, _, cx| {
                        cx.new(|_| entry.clone())
                    })
                    .drag_over::<DragTab>(move |s, entry, _, _| {
                        if entry.pinned == pinned {
                            s.bg(hover).border_l_2().border_color(rgb(0x0078d7))
                        } else {
                            s
                        }
                    })
                    .on_drop(cx.listener(move |pad, entry: &DragTab, w, cx| {
                        cx.stop_propagation();
                        if entry.right == right {
                            pad.drop_tab(entry.id, id, w, cx)
                        } else {
                            pad.receive_tab(entry, right, w, cx)
                        }
                    }))
                })
                .when(popup || map, |d| {
                    let bounds = std::rc::Rc::new(std::cell::Cell::new(Bounds::default()));
                    let area = bounds.clone();
                    d.relative()
                        .child(canvas(|_, _, _| (), move |b, (), _, _| area.set(b)).absolute().inset_0())
                        .on_hover(cx.listener(move |pad, hover: &bool, w, cx| {
                            pad.tab_hover(id, *hover, bounds.get(), w, cx)
                        }))
                })
                .flex()
                .items_center()
                .when(vertical, |d| {
                    d.flex_col_reverse().w(thickness).min_h(px(113.)).py(px(3.)).border_l(stripe).border_b_1()
                })
                .when(!vertical, |d| d.min_w(px(113.)).h(thickness).px(px(3.)).border_t(stripe).border_r_1())
                .gap(px(5.))
                .flex_shrink_0()
                .bg(bg)
                .border_color(self.edge())
                .when(selected && s.enabled("CHECK_ORANGE"), |d| {
                    d.border_color(self.settings.color("tab").map_or_else(|| rgb(0x4986f0), rgb))
                })
                .when(!selected, |d| d.text_color(self.color(0x797979, 0xbfbfbf)).hover(move |s| s.bg(hover)))
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |pad, e: &MouseDownEvent, w, cx| {
                        cx.stop_propagation();
                        pad.select_view(idx, right, w, cx);
                        if e.click_count == 2 && pad.settings.enabled("CHECK_DBCLICK2CLOSE") {
                            pad.dispatch("FILE_CLOSE", w, cx)
                        }
                    }),
                )
                .on_mouse_down(
                    MouseButton::Right,
                    cx.listener(move |pad, e: &MouseDownEvent, w, cx| {
                        pad.select_view(idx, right, w, cx);
                        pad.tab_menu(e.position, cx)
                    }),
                )
                .on_mouse_down(
                    MouseButton::Middle,
                    cx.listener(move |pad, _, w, cx| {
                        pad.select_view(idx, right, w, cx);
                        pad.dispatch("FILE_CLOSE", w, cx)
                    }),
                )
                .when(!popup, |d| d.tooltip(move |w, cx| Tooltip::new(title.clone()).build(w, cx)))
                .child(disk)
                .child(caption)
                .child(div().flex_1())
                .when(pin, |tab| {
                    tab.child(
                        div()
                            .id(("pin", idx))
                            .size(px(14.))
                            .child(
                                img(match (self.dark, d.pinned) {
                                    (true, true) => "tabs/pinTabButton_pinned.ico",
                                    (true, false) => "tabs/pinTabButton.ico",
                                    (false, true) => "pinTabButton_pinned.png",
                                    (false, false) => "pinTabButton.png",
                                })
                                .size(px(14.)),
                            )
                            .on_click(cx.listener(move |pad, _, w, cx| {
                                cx.stop_propagation();
                                pad.dispatch("PIN", w, cx)
                            })),
                    )
                })
                .when(close, |tab| {
                    tab.child(
                        div()
                            .id(("close", idx))
                            .text_size(px(15.))
                            .w(px(14.))
                            .text_center()
                            .hover(|s| s.bg(rgb(0xe46a63)).text_color(white()))
                            .on_click(cx.listener(move |pad, _, w, cx| {
                                cx.stop_propagation();
                                pad.select_view(idx, right, w, cx);
                                pad.dispatch("FILE_CLOSE", w, cx)
                            }))
                            .child(
                                img(if self.dark { "tabs/closeTabButton.ico" } else { "closeTabButton.png" })
                                    .size(px(13.)),
                            ),
                    )
                });
            row = row.child(tab)
        }
        div()
            .relative()
            .when(vertical, Styled::h_full)
            .when(!vertical, Styled::w_full)
            .flex_shrink_0()
            .child(self.wheel_layer(false, right, cx))
            .child(row)
    }
}
