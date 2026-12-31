use super::*;
impl Pad {
    pub(super) fn control(&self, index: usize, c: &'static Control, cx: &mut Context<Self>) -> Div {
        let [x, y, width, h] = c.rect;
        let id = c.id.as_str();
        let label = self.settings.tr(&c.label);
        let hover = self.hover();
        let body = place(x, y, width, h);
        match c.kind.as_str() {
            "groupbox" => place(x, y + 4., width, h - 4.)
                .child(div().absolute().inset_0().border_1().border_color(self.color(0xdcdcdc, 0x606060)))
                .flex()
                .justify_center()
                .when(!label.is_empty(), |d| {
                    d.child(div().mt(px(-8.)).px(px(4.)).h(px(16.)).bg(self.face()).child(label))
                }),

            "radio" | "check" => {
                let radio = c.kind == "radio";
                let checked = self.option_checked(id);
                let enabled = self.option_active(id);
                let mark = div()
                    .size(px(16.))
                    .border_1()
                    .border_color(self.color(0x606060, 0x999999))
                    .bg(self.bg())
                    .rounded(px(if radio { 8. } else { 3. }))
                    .flex()
                    .items_center()
                    .justify_center()
                    .flex_shrink_0()
                    .when(checked, |d| {
                        d.bg(rgb(0x0067c0))
                            .border_color(rgb(0x0067c0))
                            .text_color(white())
                            .when(radio, |d| d.child(div().rounded_full().size(px(7.)).bg(white())))
                            .when(!radio, |d| d.child(div().text_size(px(11.)).child("✓")))
                    });
                place(x, y, width, if label.contains("\\n") || id == "CHECK_BACKSPACEUNINDENT" { h } else { 8. })
                    .child(
                        div()
                            .id(("choice", index))
                            .flex()
                            .size_full()
                            .items_center()
                            .gap(px(3.))
                            .when(!enabled, |d| d.opacity(0.57))
                            .child(mark)
                            .child(
                                div()
                                    .bg(self.face())
                                    .when(id == "CHECK_BACKSPACEUNINDENT", |d| {
                                        d.min_w_0().w_full().whitespace_normal()
                                    })
                                    .child(label.replace("\\n", "\n")),
                            )
                            .when(enabled, |d| {
                                d.on_click(cx.listener(move |pad, _, w, cx| pad.toggle_option(id, w, cx)))
                            }),
                    )
            }
            "combobox" => {
                let available = (id == "COMBO_OTHERCP" && self.settings.enabled("RADIO_OTHERCP"))
                    || matches!(
                        id,
                        "SWITCH2THEME_COMBO"
                            | "LANGUAGES_COMBO"
                            | "FONT_COMBO"
                            | "FONTSIZE_COMBO"
                            | "COMBO_LOCALIZATION"
                            | "COMBO_DIALOG_FONT_NAME"
                            | "COMBO_DIALOG_FONT_SIZE"
                            | "COMBO_FILEUPDATECHOICE"
                            | "COMBO_AUTOUPDATE"
                            | "COMBO_VARLIST"
                            | "COMBO_HFONTNAME"
                            | "COMBO_HFONTSIZE"
                            | "COMBO_FFONTNAME"
                            | "COMBO_FFONTSIZE"
                            | "COMBO_DEFAULTLANG"
                    );
                place(x, y, width, 11.5).child(
                    div()
                        .id(("combo", index))
                        .flex()
                        .items_center()
                        .justify_between()
                        .size_full()
                        .bg(self.paper())
                        .border_1()
                        .border_color(self.edge())
                        .px(px(4.))
                        .rounded(px(2.))
                        .when(self.workspace.form.dropdown == id, |d| {
                            d.bg(self.hover()).border_color(rgb(0x0078d7))
                        })
                        .child(div().flex_1().truncate().child(if id == "COMBO_FILEUPDATECHOICE" {
                            self.settings.tr(&self.control_value(id)).to_owned()
                        } else {
                            self.control_value(id)
                        }))
                        .child(div().mt(px(-4.)).text_size(px(15.)).child("⌄"))
                        .when(available, |d| {
                            d.hover(move |s| s.bg(hover))
                                .on_click(cx.listener(move |pad, _, _, cx| pad.open_combo(id, cx)))
                        }),
                )
            }
            "edittext" if id == "BACKUPDIR_RESTORESESSION_PATH_EDIT" => {
                let location = self.control_value(id);
                let display = if location.chars().count() > 49 {
                    format!("…{}", location.chars().skip(location.chars().count() - 48).collect::<String>())
                } else {
                    location.clone()
                };
                body.child(
                    div()
                        .id("backup-location")
                        .flex()
                        .items_center()
                        .size_full()
                        .bg(self.paper())
                        .border_1()
                        .border_color(self.edge())
                        .px(px(3.))
                        .truncate()
                        .child(display)
                        .tooltip(move |w, cx| {
                            gpui_kit::component::tooltip::Tooltip::new(location.clone()).build(w, cx)
                        })
                        .on_click(cx.listener(|_, _, _, cx| {
                            cx.open_with_system(&crate::foundation::platform::config().join("backup"))
                        })),
                )
            }
            _ if id == "WHICHPART_STATIC" => {
                let title = self.workspace.form.print_part.map_or(label, |i| crate::editor::printing::PARTS[i].1);
                body.text_center().child(title)
            }
            _ if id == "EDIT_VIEWPANEL" => body
                .bg(self.face())
                .border_1()
                .border_color(self.edge())
                .px(px(4.))
                .overflow_hidden()
                .child(self.workspace.form.print_part.map(|i| self.field(i, cx)).unwrap_or_default()),
            "edittext" if matches!(id, "USER_EXT_EDIT" | "USER_KEYWORDS_EDIT" | "DEF_KEYWORDS_EDIT") => {
                self.lexer_field(id, body)
            }
            "edittext" => {
                let enabled = self.option_active(id);
                if enabled
                    && id == "URISCHEMES_EDIT"
                    && let Some(input) = &self.workspace.form.schemes
                {
                    return body
                        .border_1()
                        .border_color(self.edge())
                        .bg(self.paper())
                        .overflow_hidden()
                        .child(gpui_kit::base::input::Textarea::new(input));
                }
                if enabled && let Some(i) = field_index(id) {
                    return body
                        .when(self.workspace.form.page == 14 && i < 6, |d| {
                            d.on_mouse_down(
                                MouseButton::Left,
                                cx.listener(move |pad, _, _, cx| {
                                    pad.workspace.form.print_part = Some(i);
                                    cx.notify()
                                }),
                            )
                        })
                        .bg(self.paper())
                        .child(
                            Input::new(&self.fields[i])
                                .xsmall()
                                .size_full()
                                .p_0()
                                .px(px(if id == "BACKUPDIR_RESTORESESSION_EDIT" { 10. } else { 4. }))
                                .rounded(px(1.)),
                        );
                }
                body.bg(if enabled { self.paper() } else { self.face() })
                    .border_1()
                    .border_color(self.edge())
                    .px(px(3.))
                    .flex()
                    .items_center()
                    .overflow_hidden()
                    .when(!enabled, |d| d.opacity(0.56))
                    .child(self.control_value(id))
            }
            "listbox" => body.child(self.list(id, self.choices(id, cx), cx)),
            "slider" => body.child(self.slider(id, cx)),
            _ if id == "CUSTOMIZED_RESET_BUTTON" => body.child(
                div()
                    .id("reset-tones")
                    .size_full()
                    .border_1()
                    .border_color(self.edge())
                    .flex()
                    .items_center()
                    .justify_center()
                    .child("Reset    ⌄")
                    .on_click(cx.listener(|pad, _, _, cx| {
                        pad.settings.theme_colors.clear();
                        cx.notify()
                    })),
            ),
            _ if id == "SETTINGSONCLOUD_WARNING_STATIC" => {
                let before = self.workspace.before_settings.as_ref().and_then(|s| s.cloud_path());
                let selected = self.settings.enabled("WITHCLOUD_RADIO").then(|| self.field(0, cx));
                if selected.as_deref().is_some_and(|v| !std::path::Path::new(v).is_absolute()) {
                    body.text_color(self.color(0xa64500, 0xffbc75))
                        .child(self.settings.tr("Choose an existing settings folder."))
                } else if before != selected.as_deref().map(std::path::Path::new) {
                    body.text_color(self.color(0xa64500, 0xffbc75))
                        .child(self.settings.tr("Restart Rustpad++ to apply the settings folder."))
                } else {
                    body
                }
            }
            _ if id == "CARETLINEFRAME_WIDTH_DISPLAY" => {
                body.child(self.slider_value("CARETLINEFRAME_WIDTH_SLIDER").to_string())
            }
            _ if id == "AUTOC_STATIC_N" => body.child(self.slider_value("AUTOC_CHAR_SLIDER").to_string()),
            _ if id.ends_with("VAL_STATIC") && id != "STATIC" => {
                body.child(self.slider_value(&id.replace("VAL_STATIC", "_SLIDER")).to_string())
            }
            _ if id == "DATETIMEFORMAT_RESULT_STATIC" => {
                body.child(crate::editor::datetime::preview(&self.field(0, cx)))
            }
            "pushbutton" => self.preference_button(body, id, index, label.to_owned(), cx),
            _ if id == "GLOBAL_WHATISGLOBALOVERRIDE_LINK" => {
                body.child(div().id("override-help").text_color(rgb(0x0051e5)).underline().child(label).on_click(
                    cx.listener(|pad, _, _, cx| {
                        pad.workspace.form.help = !pad.workspace.form.help;
                        cx.notify()
                    }),
                ))
            }
            _ if id == "TELEMETRY_DESCRIPTION_STATIC" => body
                .text_color(self.color(0x555555, 0xbbbbbb))
                .whitespace_normal()
                .child(label.replace("\\n", "\n")),
            _ if id == "STYLEDESCRIPTION_STATIC" => body.text_color(rgb(0x0078d7)).child(self.control_value(id)),
            _ => body
                .when(c.kind == "rtext", Styled::text_right)
                .when(c.kind == "ctext", Styled::text_center)
                .child(label.replace("\\n", "\n")),
        }
    }
}
