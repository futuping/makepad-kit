//! Flat shadcn/ui Base Separator recipes derived from upstream `Divider`.
//! Snaps the hairline's cross-axis position and thickness to whole device
//! pixels (>= 1px), preventing gaps or uneven bands at 125% and other scales.
use crate::makepad_widgets::*;
pub use makepad_kit_model::DividerOrientation;

const THICKNESS: f64 = DividerOrientation::THICKNESS_PX as f64;

script_mod! {
    use mod.prelude.widgets_internal.*
    use mod.widgets.*
    let p = mod.kit.palette

    mod.kit.KitDivider = Divider{
        width: Fill
        height: Fit
        padding: 0
        spacing: 8.0
        thickness: #(THICKNESS)
        draw_bg +: {
            color_subtle: p.separator
            color_strong: p.border
            color_brand: p.foreground
            vertex: fn() {
                let dpi = max(self.draw_pass.dpi_factor, 0.001)
                let shift = self.draw_list.view_shift
                let origin = self.rect_pos + shift
                var pos = self.rect_pos
                var size = self.rect_size
                if self.axis > 0.5 {
                    let x0 = floor(origin.x * dpi + 0.5) / dpi - shift.x
                    let w = max(1.0, floor(self.rect_size.x * dpi + 0.5)) / dpi
                    let y0 = floor(origin.y * dpi + 0.5) / dpi - shift.y
                    let y1 = max(
                        y0 + 1.0 / dpi,
                        floor((origin.y + self.rect_size.y) * dpi + 0.5) / dpi - shift.y
                    )
                    pos = vec2(x0, y0)
                    size = vec2(w, y1 - y0)
                } else {
                    let y0 = floor(origin.y * dpi + 0.5) / dpi - shift.y
                    let h = max(1.0, floor(self.rect_size.y * dpi + 0.5)) / dpi
                    let x0 = floor(origin.x * dpi + 0.5) / dpi - shift.x
                    let x1 = max(
                        x0 + 1.0 / dpi,
                        floor((origin.x + self.rect_size.x) * dpi + 0.5) / dpi - shift.x
                    )
                    pos = vec2(x0, y0)
                    size = vec2(x1 - x0, h)
                }
                self.vertex_pos = self.clip_and_transform_vertex(pos, size)
            }
        }
        draw_text +: {
            ink_centered: false
            color: p.muted
            text_style: mod.kit.regular{
                font_size: 9.0
                line_spacing: 1.0
            }
        }
    }

    mod.kit.KitDividerVertical = mod.kit.KitDivider{
        axis: DividerAxis.Vertical
        width: Fit
        height: Fill
        flow: Down
        padding: 0
    }
}
