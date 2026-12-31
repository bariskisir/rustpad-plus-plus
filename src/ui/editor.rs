use super::*;
use crate::foundation::locale::Locale;
use gpui_kit::component::native_menu::NativeMenu;

pub(super) fn context_menu(commands: &[String], locale: Locale) -> NativeMenu {
    let mut menu = NativeMenu::new();
    for command in commands {
        if command.is_empty() {
            menu = menu.separator()
        } else if let Some(item) = crate::foundation::catalog::command(command) {
            menu = menu.menu(locale.translate(&item.label).to_owned(), Box::new(EditorCommand(command.clone())))
        }
    }
    menu
}

impl Pad {
    pub(super) fn editor(
        &self,
        doc: &Document,
        input: &Entity<gpui_kit::component::input::EditorState>,
        right: bool,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let commands = self.settings.context.clone();
        let locale = self.settings.locale();
        let (family, size) = self.document_font(doc, right);
        let widths = self.gutter_widths(doc, right, cx);
        let gutter = GutterStyle::default().with_gap(widths.gap());
        div()
            .relative()
            .flex_1()
            .h_full()
            .min_w_0()
            .overflow_hidden()
            .on_drop(cx.listener(move |pad, entry: &tabs::DragTab, w, cx| {
                cx.stop_propagation();
                pad.receive_tab(entry, right, w, cx)
            }))
            .child(self.wheel_layer(true, right, cx))
            .when(!self.settings.enabled("CHECK_NOEDGE"), |d| {
                d.border(px(self.settings.number("BORDERWIDTH_SLIDER", 2).min(30) as f32 * 0.5))
            })
            .pl(px(self.settings.number("PADDINGLEFT_SLIDER", 0).min(30) as f32))
            .pr(px(self.settings.number("PADDINGRIGHT_SLIDER", 0).min(30) as f32))
            .border_color(self.edge())
            .bg(self.settings.color("background").map_or(self.paper(), |n| rgb(n).into()))
            .child(
                Editor::new(input)
                    .context_menu(move |_, _, _| context_menu(&commands, locale))
                    .xsmall()
                    .appearance(false)
                    .bordered(false)
                    .gutter_style(gutter)
                    .readonly(doc.locked() || self.waiting)
                    .font_family(family.to_owned())
                    .text_color(self.settings.color("foreground").map_or(self.ink(), |n| rgb(n).into()))
                    .when(self.settings.enabled("BOLD_CHECK"), |d| d.font_weight(FontWeight::BOLD))
                    .when(self.settings.enabled("ITALIC_CHECK"), Styled::italic)
                    .when(self.settings.enabled("UNDERLINE_CHECK"), Styled::underline)
                    .text_size(px(size))
                    .line_height(px((size * 1.15).round()))
                    .p_0()
                    .size_full()
                    .h(relative(1.)),
            )
            .child(self.gutter_layer(doc, right, widths, cx))
            .when(self.settings.tracks_changes(), |d| d.child(self.change_layer(doc, input.clone(), widths.folds)))
            .when(self.settings.edge_columns().next().is_some(), |d| {
                d.child(self.edges(input.clone(), family.to_owned(), size))
            })
            .when(self.settings.symbol_overlay(), |d| d.child(self.symbol_layer(input.clone(), doc.format.eol)))
            .when(self.settings.enabled("RADIO_CLM_FRAME"), |d| d.child(self.line_frame(input.clone())))
    }
    fn line_frame(&self, input: Entity<gpui_kit::component::input::EditorState>) -> impl IntoElement {
        let color = self.settings.color("line").map_or(self.edge(), |n| rgb(n).into());
        let width = self.settings.number("CARETLINEFRAME_WIDTH_SLIDER", 1).clamp(1, 6);
        canvas(
            |_, _, _| (),
            move |_, _, w, cx| {
                let editor = input.read(cx);
                let Some(geometry) = editor.prepaint_caret_geometry() else { return };
                let caret = geometry.cursor_bounds();
                let height = geometry.line_height();
                let area = geometry.input_bounds();
                let top = caret.top() - (height - caret.size.height) / 2.;
                let gutter = editor.text_origin_offset().unwrap_or_default().min(area.size.width);
                let bounds = Bounds::new(point(area.left() + gutter, top), size(area.size.width - gutter, height));
                let mut frame = gpui_kit::outline(bounds, color, BorderStyle::Solid);
                frame.border_widths = px(width as f32).into();
                w.with_content_mask(Some(ContentMask { bounds: area }), |w| w.paint_quad(frame));
            },
        )
        .absolute()
        .inset_0()
    }
}
