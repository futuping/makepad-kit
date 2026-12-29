//! CSS-style centering for M0 Button reference samples in a fixed-width cell.
//! Round the text run outwards to layout units before centering it.
//! Keeping the same 1/64-device-pixel grid avoids platform-dependent rounding
//! when a centered bounding box starts exactly halfway between device pixels.
use crate::makepad_widgets::*;

script_mod! {
    use mod.prelude.widgets_internal.*
    mod.specimens = {}
    mod.specimens.CellBase = #(SpecimenCell::register_widget(vm))
    mod.specimens.Cell = set_type_default() do mod.specimens.CellBase{
        width: 112 height: Fill
        align: Align{x: 0.0 y: 0.5}
    }
}

#[derive(Script, ScriptHook, Widget)]
pub struct SpecimenCell {
    #[deref]
    view: View,
}

fn center_offset(parent: f64, child: f64, dpi: f64) -> f64 {
    let grid = 64. * dpi.max(0.001);
    let outer = (child * grid).ceil();
    let left = ((parent * grid - outer) * 0.5).floor();
    ((left + (outer - child * grid) * 0.5) / grid).max(0.)
}

impl Widget for SpecimenCell {
    fn handle_event(&mut self, cx: &mut Cx, event: &Event, scope: &mut Scope) {
        self.view.handle_event(cx, event, scope);
    }
    fn draw_walk(&mut self, cx: &mut Cx2d, scope: &mut Scope, walk: Walk) -> DrawStep {
        let mut width = None;
        self.view
            .children(&mut |_, child| width = child.measure_width(cx, None));
        if let Some(child) = width {
            self.view.layout.padding.left = center_offset(
                cx.peek_walk_turtle(walk).size.x,
                child,
                cx.current_dpi_factor(),
            );
        }
        self.view.draw_walk(cx, scope, walk)
    }
}

#[cfg(test)]
mod tests {
    use super::center_offset;

    #[test]
    fn centering_stays_within_one_layout_unit_and_never_goes_negative() {
        for dpi in [1.0, 1.25, 1.5, 2.0, 3.0] {
            for width in [0.0, 55.0625, 80.1024, 112.0, 140.0] {
                let offset = center_offset(112.0, width, dpi);
                assert!(offset >= 0.);
                assert!((offset - ((112.0 - width) * 0.5).max(0.)).abs() <= 1. / (64. * dpi));
            }
        }
    }
}
