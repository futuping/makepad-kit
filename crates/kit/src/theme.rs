//! The host owns the Makepad theme. Read it once per script registration pass.
use crate::makepad_widgets::*;

pub(crate) fn install(vm: &mut ScriptVm) {
    if base_theme(vm.cx_mut()) == BaseTheme::Light {
        vm.eval(script! {
            mod.kit = {
                palette: {
                    surface: #xffffff
                    foreground: #x000000
                    muted: #x737373
                    border: #xe5e5e5
                    ring: #xa1a1a1
                    halo: #xa1a1a180
                    ghost_hover: #xf5f5f5
                    destructive_focus: #xe7000b66
                    primary: #x000000
                    primary_hover: #x000000cc
                    primary_ink: #xfafafa
                    secondary: #xf5f5f5
                    secondary_hover: #xe5e5e5
                    secondary_ink: #x171717
                    outline: #xffffff
                    outline_hover: #xf5f5f5
                    outline_stroke: #xe5e5e5
                    // Match the reference's composited sRGB tint on a white surface.
                    destructive: #xf4000017
                    destructive_hover: #xe7000b33
                    destructive_ink: #xe7000b
                    destructive_ring: #xe7000b33
                }
            }
        });
    } else {
        vm.eval(script! {
            mod.kit = {
                palette: {
                    surface: #x0a0a0a
                    foreground: #xfafafa
                    muted: #xa1a1a1
                    border: #x292929
                    ring: #x737373
                    halo: #x73737380
                    ghost_hover: #x26262680
                    destructive_focus: #xff646766
                    primary: #xe5e5e5
                    primary_hover: #xe5e5e5cc
                    primary_ink: #x171717
                    secondary: #x262626
                    secondary_hover: #x2f2f2f
                    secondary_ink: #xfafafa
                    outline: #xffffff0b
                    outline_hover: #xffffff13
                    outline_stroke: #xffffff26
                    destructive: #xff646734
                    destructive_hover: #xff64674d
                    destructive_ink: #xff6467
                    destructive_ring: #xff646766
                }
            }
        });
    }
    fonts::script_mod(vm);
}

mod fonts {
    use crate::makepad_widgets::*;
    script_mod! {
        use mod.prelude.widgets.*
        use mod.text.*
        use mod.res.*
        mod.kit.regular = theme.font_regular{
            font_family: FontFamily{
                latin := FontMember{res: crate_resource("self:resources/fonts/Geist-Regular.ttf")}
            }
        }
        mod.kit.medium = theme.font_regular{
            font_family: FontFamily{
                latin := FontMember{res: crate_resource("self:resources/fonts/Geist-Medium.ttf")}
            }
        }
        mod.kit.semibold = theme.font_regular{
            font_family: FontFamily{
                latin := FontMember{res: crate_resource("self:resources/fonts/Geist-SemiBold.ttf")}
            }
        }
    }
}
