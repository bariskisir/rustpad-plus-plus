use super::*;
use crate::foundation::appearance::PRESETS;
use gpui_kit::component::input::{EditorState, RopeExt};

pub(super) fn cell_width(family: &str, size: f32, w: &Window) -> Pixels {
    let system = w.text_system();
    let id = system.resolve_font(&font(family.to_owned()));
    system.advance(id, px(size), ' ').map_or(px(size * 0.6), |s| s.width).max(px(1.))
}

impl Pad {
    pub(crate) fn split_width(&self, w: &Window, cx: &App) -> usize {
        if let Some(edge) = self.settings.edge_columns().next_back() {
            return edge + 1;
        }
        let (family, size) = self.document_font(self.doc(), self.workspace.right_active);
        let editor = self.input();
        let state = editor.read(cx);
        let width = state.input_bounds().size.width - state.text_origin_offset().unwrap_or_default();
        if width <= px(0.) {
            return 80;
        }
        ((width / cell_width(family, size, w)) as usize).max(1)
    }

    pub(super) fn edges(&self, input: Entity<EditorState>, family: String, font_size: f32) -> impl IntoElement {
        let settings = &self.settings;
        let columns = settings.edge_columns().collect::<Vec<_>>();
        let background = columns.len() == 1 && settings.enabled("CHECK_EDGEBGMODE");
        let value = PRESETS
            .get(&settings.preset)
            .and_then(|p| p.widgets.iter().find(|r| r.0 == "Edge colour"))
            .and_then(|r| settings.color(&r.1))
            .unwrap_or(0xc0c0c0);
        let mut color = Hsla::from(rgb(value));
        if background {
            color.a = 0.35;
        }
        canvas(
            |_, _, _| (),
            move |_, _, w, cx| {
                let state = input.read(cx);
                let mut area = state.input_bounds();
                let gutter = state.text_origin_offset().unwrap_or_default().min(area.size.width);
                area.origin.x += gutter;
                area.size.width -= gutter;
                let start = area.left() + state.scroll_offset().x;
                let width = cell_width(&family, font_size, w);
                w.with_content_mask(Some(ContentMask { bounds: area }), |w| {
                    for &column in &columns {
                        let x = start + width * column as f32;
                        if x > area.right() {
                            continue;
                        }
                        if background {
                            let Some(rows) = state.visible_row_range() else { return };
                            let Some(height) = state.line_height() else { return };
                            let text = state.text();
                            for row in rows.take_while(|r| *r < text.lines_len()) {
                                let end = text.line_end_offset(row);
                                if let Some(bounds) = state.range_to_bounds(&(end..end))
                                    && bounds.left() > x
                                {
                                    w.paint_quad(fill(
                                        Bounds::new(point(x, bounds.top()), size(bounds.left() - x, height)),
                                        color,
                                    ));
                                }
                            }
                        } else if x >= area.left() {
                            w.paint_quad(fill(
                                Bounds::new(point(x, area.top()), size(px(1.), area.size.height)),
                                color,
                            ));
                        }
                    }
                });
            },
        )
        .absolute()
        .inset_0()
    }
}
