//! Square shadcn/ui Base icon-only button recipes derived from `KitButton`.
//! Preserves `ButtonRef`, `ButtonAction`, disabled Tab filtering and `a11y_name`.
use crate::makepad_widgets::*;
pub use makepad_kit_model::{IconButtonMetrics, IconButtonSize, IconButtonVariant};

const XS: IconButtonMetrics = IconButtonSize::ExtraSmall.metrics();
const SM: IconButtonMetrics = IconButtonSize::Small.metrics();
const MD: IconButtonMetrics = IconButtonSize::Default.metrics();
const LG: IconButtonMetrics = IconButtonSize::Large.metrics();

script_mod! {
    use mod.prelude.widgets_internal.*
    use mod.widgets.*
    let p = mod.kit.palette

    mod.kit.KitIconButton = mod.kit.KitButton{
        width: #(MD.side as f64)
        height: #(MD.side as f64)
        padding: 0
        spacing: 0
        text: ""
        icon_walk: Walk{
            width: #(MD.icon_px as f64)
            height: #(MD.icon_px as f64)
        }
        draw_icon +: {
            color: p.primary_ink
        }
        animator +: {
            disabled: {
                default: @off
                off: AnimatorState{
                    from: {all: Forward{duration: 0.0}}
                    apply: {
                        draw_bg: {disabled: 0.0}
                        draw_text: {disabled: 0.0}
                        draw_icon: {opacity: 1.0}
                        draw_icon_end: {opacity: 1.0}
                    }
                }
                on: AnimatorState{
                    from: {all: Forward{duration: 0.2}}
                    apply: {
                        draw_bg: {disabled: 1.0}
                        draw_text: {disabled: 1.0}
                        draw_icon: {opacity: 0.5}
                        draw_icon_end: {opacity: 0.5}
                    }
                }
            }
            hover: {
                default: @off
                off: AnimatorState{
                    from: {all: Forward{duration: 0.15}}
                    apply: {
                        draw_bg: {down: 0.0 hover: 0.0}
                        draw_text: {down: 0.0 hover: 0.0}
                        label_walk: {margin: {top: 0.0}}
                        icon_walk: {margin: {top: 0.0}}
                    }
                }
                on: AnimatorState{
                    from: {all: Forward{duration: 0.15}}
                    apply: {
                        draw_bg: {down: 0.0 hover: 1.0}
                        draw_text: {down: 0.0 hover: 1.0}
                        label_walk: {margin: {top: 0.0}}
                        icon_walk: {margin: {top: 0.0}}
                    }
                }
                down: AnimatorState{
                    from: {all: Forward{duration: 0.15}}
                    apply: {
                        draw_bg: {down: 1.0 hover: 1.0}
                        draw_text: {down: 1.0 hover: 1.0}
                        label_walk: {margin: {top: 2.0}}
                        icon_walk: {margin: {top: 2.0}}
                    }
                }
            }
        }
    }

    mod.kit.KitIconButtonSecondary = mod.kit.KitIconButton{
        draw_bg +: {color: p.secondary color_hover: p.secondary_hover}
        draw_icon +: {color: p.secondary_ink}
    }

    mod.kit.KitIconButtonOutline = mod.kit.KitIconButton{
        draw_bg +: {color: p.outline color_hover: p.outline_hover border_color: p.outline_stroke}
        draw_icon +: {color: p.foreground}
    }

    mod.kit.KitIconButtonGhost = mod.kit.KitIconButton{
        draw_bg +: {color: #0000 color_hover: p.ghost_hover}
        draw_icon +: {color: p.foreground}
    }

    mod.kit.KitIconButtonDestructive = mod.kit.KitIconButton{
        draw_bg +: {
            color: p.destructive color_hover: p.destructive_hover
            ink_p3: p.ink_p3
            border_color_focus: p.destructive_focus ring: p.destructive_ring
        }
        draw_icon +: {color: p.destructive_ink}
    }

    mod.kit.KitIconButtonXs = mod.kit.KitIconButton{
        width: #(XS.side as f64)
        height: #(XS.side as f64)
        draw_bg.border_radius: #(XS.radius as f64)
        icon_walk: Walk{
            width: #(XS.icon_px as f64)
            height: #(XS.icon_px as f64)
        }
    }

    mod.kit.KitIconButtonSm = mod.kit.KitIconButton{
        width: #(SM.side as f64)
        height: #(SM.side as f64)
        draw_bg.border_radius: #(SM.radius as f64)
        icon_walk: Walk{
            width: #(SM.icon_px as f64)
            height: #(SM.icon_px as f64)
        }
    }

    mod.kit.KitIconButtonLg = mod.kit.KitIconButton{
        width: #(LG.side as f64)
        height: #(LG.side as f64)
        draw_bg.border_radius: #(LG.radius as f64)
        icon_walk: Walk{
            width: #(LG.icon_px as f64)
            height: #(LG.icon_px as f64)
        }
    }
}
