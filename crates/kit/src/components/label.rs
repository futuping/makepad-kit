//! Flat shadcn/ui Base Label recipes derived from upstream `Label`.
//! Disabling `ink_centered` keeps English, CJK fallback, long truncated titles
//! and empty values aligned on the primary Geist font's typographic baseline.
use crate::makepad_widgets::*;
pub use makepad_kit_model::{LabelMetrics, LabelVariant};

const DEFAULT: LabelMetrics = LabelVariant::Default.metrics();
const MUTED: LabelMetrics = LabelVariant::Muted.metrics();
const CAPTION: LabelMetrics = LabelVariant::Caption.metrics();
const TITLE: LabelMetrics = LabelVariant::Title.metrics();

script_mod! {
    use mod.prelude.widgets_internal.*
    use mod.widgets.*
    let p = mod.kit.palette

    mod.kit.KitLabel = Label{
        width: Fit
        height: Fit
        padding: 0
        draw_selection +: {
            color: p.selection
        }
        draw_text +: {
            ink_centered: false
            color_dither: 0.0
            color: p.foreground
            text_style: mod.kit.medium{
                font_size: #(DEFAULT.font_px * 0.75)
                line_spacing: 1.0
            }
        }
    }

    mod.kit.KitLabelMuted = mod.kit.KitLabel{
        draw_text +: {
            color: p.muted
            text_style: mod.kit.regular{
                font_size: #(MUTED.font_px * 0.75)
                line_spacing: 1.0
            }
        }
    }

    mod.kit.KitLabelCaption = mod.kit.KitLabel{
        draw_text +: {
            color: p.muted
            text_style: mod.kit.regular{
                font_size: #(CAPTION.font_px * 0.75)
                line_spacing: 1.0
            }
        }
    }

    mod.kit.KitLabelTitle = mod.kit.KitLabel{
        draw_text +: {
            color: p.foreground
            text_style: mod.kit.semibold{
                font_size: #(TITLE.font_px * 0.75)
                line_spacing: 1.0
            }
        }
    }
}
