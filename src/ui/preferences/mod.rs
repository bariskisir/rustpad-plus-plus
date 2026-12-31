mod adjustments;
mod button;
mod controls;
mod lists;
use super::*;
use crate::{
    foundation::appearance::{Control, FORMS, GLOBAL, STYLE_PAGE},
    state::options::field_index,
};
use gpui_kit::component::input::Input;

fn place(x: f32, y: f32, width: f32, height: f32) -> Div {
    div().absolute().left(px(x * 1.8)).top(px(y * 1.9)).w(px(width * 1.8)).h(px(height * 1.9))
}

impl Pad {
    fn face(&self) -> Hsla {
        self.surface("CUSTOMIZED_COLOR4_STATIC", 0xf9f9f9, 0x303030)
    }
    pub fn preferences_view(&self, w: &Window, cx: &mut Context<Self>) -> impl IntoElement {
        let style = self.dialog == "style";
        let f = &self.workspace.form;
        let page = &FORMS[f.page];
        let (width, height) = if style { (900., 502.) } else { (1044., 481.) };
        let mut layout = div().relative().w(px(width)).h(px(height - 35.)).flex_shrink_0();
        if !style {
            let mut tabs = div()
                .id("preference-pages")
                .size_full()
                .overflow_y_scroll()
                .border_1()
                .border_color(self.color(0x7f8794, 0x555555))
                .bg(self.paper())
                .p(px(0.6));
            for (index, section) in FORMS.iter().take(STYLE_PAGE).enumerate() {
                tabs = tabs.child(
                    div()
                        .id(("page", index))
                        .absolute()
                        .left(px(1.))
                        .right(px(1.))
                        .top(px(1. + index as f32 * 15.2))
                        .h(px(15.2))
                        .line_height(px(15.2))
                        .px(px(2.))
                        .when(index == f.page, |d| d.bg(rgb(0x0078d7)).text_color(white()))
                        .truncate()
                        .child(self.settings.tr(&section.title))
                        .on_click(cx.listener(move |pad, _, w, cx| {
                            pad.read_page(cx);
                            pad.show_page(index, w, cx)
                        })),
                )
            }
            layout = layout.child(place(10.3, 10., 100., 215.).child(tabs)).child(
                place(320.3, 215., 49.5, 13.).child(
                    div()
                        .id("ok")
                        .flex()
                        .items_center()
                        .justify_center()
                        .size_full()
                        .rounded(px(3.))
                        .bg(self.paper())
                        .border_1()
                        .border_color(self.edge())
                        .hover(|s| s.border_color(rgb(0x0078d7)))
                        .child(self.settings.tr("Close"))
                        .on_click(cx.listener(|pad, _, w, cx| pad.answer("ok", w, cx))),
                ),
            )
        }
        let mut panel = if style { place(0., 0., 500., 246.) } else { place(115.3, 10., 460., 205.) };
        for (index, c) in page.items.iter().enumerate() {
            if self.visible_control(&c.id) {
                panel = panel.child(self.control(index, c, cx));
                if c.id == "RADIO_CUSTOMCOLOR" {
                    panel = panel.child(place(369., 105., 17., 16.).child(self.tone_picker("toolbar", cx)));
                }
                if c.id.starts_with("CUSTOMIZED_COLOR") {
                    let [x, y, _, _] = c.rect;
                    panel = panel.child(place(x - 21., y - 4., 17., 16.).child(self.tone_picker(&c.id, cx)))
                }
            }
        }
        if f.page == 10 && !f.associations.error.is_empty() {
            panel = panel.child(
                place(70., 164., 310., 38.)
                    .text_color(self.color(0xad2516, 0xffaa88))
                    .child(f.associations.error.clone()),
            );
        }
        if style {
            panel = panel.child(self.swatches(cx));
            if f.help {
                panel = panel.child(
                    place(188., 188., 134., 22.)
                        .bg(self.face())
                        .child("Checked overrides apply to every language."),
                )
            }
        }
        if !f.dropdown.is_empty() {
            panel = panel.child(div().absolute().inset_0().occlude().on_mouse_down(
                MouseButton::Left,
                cx.listener(|pad, _, _, cx| {
                    pad.workspace.form.dropdown.clear();
                    cx.notify()
                }),
            ));
            if let Some(item) = page.items.iter().find(|c| c.id == f.dropdown) {
                let [x, y, width, _] = item.rect;
                let choices = self.choices(&item.id, cx);
                let h =
                    (choices.len() as f32 * 9. + 2.).min(if item.id == "LANGUAGES_COMBO" { 190. } else { 115. });
                panel = panel.child(
                    place(
                        x,
                        if y + h > 216. && item.id != "LANGUAGES_COMBO" { (y - h).max(0.) } else { y + 11.4 },
                        width.max(55.),
                        h,
                    )
                    .shadow_lg()
                    .occlude()
                    .child(self.list(&item.id, choices, cx)),
                )
            } else {
                panel = panel.child(self.palette(cx))
            }
        }
        layout = layout.child(panel);
        let title = self.settings.tr(if style { &page.title } else { "Preferences" });
        let frame = div()
            .id("options-frame")
            .relative()
            .flex()
            .flex_col()
            .w(px(width).min(w.viewport_size().width))
            .h(px(height).min(w.viewport_size().height))
            .rounded(px(8.))
            .bg(self.face())
            .shadow_2xl()
            .overflow_hidden()
            .when(style && self.settings.enabled("SC_TRANSPARENT_CHECK"), |d| {
                d.opacity(self.slider_value("SC_PERCENTAGE_SLIDER") as f32 / 100.)
            })
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .pl(px(9.))
                    .h(px(35.))
                    .flex_shrink_0()
                    .bg(self.color(0xf3f3f3, 0x303030))
                    .font_family(".SystemUIFont")
                    .text_size(px(14.))
                    .child(div().mt(px(-2.)).child(title))
                    .child(
                        div()
                            .id("close-preferences")
                            .h_full()
                            .w(px(43.))
                            .flex()
                            .items_center()
                            .justify_center()
                            .text_size(px(23.))
                            .hover(|s| s.bg(rgb(0xc42b1c)).text_color(white()))
                            .child(div().mt(px(-2.)).child("×"))
                            .on_click(cx.listener(move |pad, _, w, cx| {
                                pad.answer(if style { "cancel" } else { "ok" }, w, cx)
                            })),
                    ),
            )
            .child(div().id("preference-scroll").flex_1().min_h_0().w_full().overflow_scroll().child(layout));
        div()
            .absolute()
            .inset_0()
            .occlude()
            .flex()
            .justify_center()
            .items_center()
            .font_family(self.settings.dialog_font().to_owned())
            .text_size(px(self.settings.number("COMBO_DIALOG_FONT_SIZE", 8).clamp(6, 20) as f32 * 1.60))
            .line_height(px(15.2))
            .text_color(if self.dark { self.ink() } else { black() })
            .child(frame)
    }
    fn visible_control(&self, id: &str) -> bool {
        if matches!(id, "CHECK_DEFAULTTABVALUE" | "GR_TABVALUE_STATIC") {
            return self.workspace.form.indent_index > 0;
        }
        if id == "STATIC_BLABLA2NDLINE" {
            return self.settings.enabled("SEVERALLINEMODEON_CHECK");
        }
        let form = &self.workspace.form;
        if self.dialog != "style" {
            return match id {
                "CUSTOMEXT_EDIT" => form.associations.custom(),
                "REGEXT_LANGEXT_LIST" => !form.associations.custom(),
                _ => true,
            };
        }
        let global = form.language == GLOBAL;
        if id.contains("KEYWORDS") || id == "PLUSSYMBOL_STATIC" {
            return self.keyword_class().is_some();
        }
        if id == "GLOBAL_GOTOSETTINGS_LINK" {
            return false;
        }
        if id.starts_with("GLOBAL_") {
            return global && form.style == 0;
        }
        if id.contains("_EXT_") || id == "PLUSSYMBOL2_STATIC" {
            return !global;
        }
        true
    }
}
