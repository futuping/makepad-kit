//! The host owns the Makepad theme. Read it once per script registration pass.
//! Preserve fractional CSS Lab ink values in Display P3 until the coverage
//! blend. Rounding them to 8-bit hex first changes anti-aliased text edges.
//! See tests/visual/README.md for the source colors and measurement profile.
use crate::makepad_widgets::*;

pub(crate) fn install(vm: &mut ScriptVm) {
    if base_theme(vm.cx_mut()) == BaseTheme::Light {
        vm.eval(script! {
            use mod.pod.*
            mod.kit = {
                palette: {
                    surface: #xffffff
                    foreground: #x000000
                    muted: #x737373
                    border: #xe5e5e5
                    separator: #xe5e5e5
                    ring: #xa1a1a1
                    halo: #xa1a1a180
                    ghost_hover: #xf5f5f5
                    destructive_focus: #xe7000b66
                    primary: #x000000
                    primary_hover: #x000000cc
                    primary_ink: vec4(0.980254,0.980263,0.980195,1.0)
                    secondary: #xf5f5f5
                    secondary_hover: #xe5e5e5
                    secondary_ink: vec4(0.090527,0.0905283,0.0905187,1.0)
                    outline: #xffffff
                    outline_hover: #xf5f5f5
                    outline_stroke: #xe5e5e5
                    input_bg: #x00000000
                    input_disabled_bg: #xf5f5f5
                    input_stroke: #xe5e5e5
                    selection: #x0000001f
                    selection_unfocused: #x00000012
                    invalid_stroke: #xe7000b
                    switch_off: #xe5e5e5
                    switch_thumb_off: #xffffff
                    switch_thumb_on: #xffffff
                    popover: #xffffff
                    popover_stroke: #xe5e5e5
                    popover_hover: #xf5f5f5
                    tooltip_bg: #x000000
                    tooltip_ink: #xffffff
                    scrim: vec4(0.0,0.0,0.0,0.36)
                    destructive: vec4(231. / 255.,0.,11. / 255.,0.1)
                    destructive_hover: vec4(231. / 255.,0.,11. / 255.,0.2)
                    destructive_ink: #xe7000b
                    ink_p3: vec3(0.830311,0.140499,0.133175)
                    destructive_ring: #xe7000b33
                    card: #xffffff
                    card_stroke: #xe5e5e5
                    info_ink: #x0284c7
                    info_bg: vec4(2. / 255.,132. / 255.,199. / 255.,0.08)
                    info_stroke: vec4(2. / 255.,132. / 255.,199. / 255.,0.30)
                    success_ink: #x15803d
                    success_bg: vec4(21. / 255.,128. / 255.,61. / 255.,0.08)
                    success_stroke: vec4(21. / 255.,128. / 255.,61. / 255.,0.30)
                    warning_ink: #xb45309
                    warning_bg: vec4(180. / 255.,83. / 255.,9. / 255.,0.08)
                    warning_stroke: vec4(180. / 255.,83. / 255.,9. / 255.,0.32)
                    code_bg: #xfafafa
                    code_fg: #x24292e
                    code_lineno: #xa3a3a3
                    chart_1: #x2563eb
                    chart_2: #x0d9488
                    chart_3: #xea580c
                    chart_4: #x7c3aed
                    chart_5: #xdb2777
                }
            }
        });
    } else {
        vm.eval(script! {
            use mod.pod.*
            mod.kit = {
                palette: {
                    surface: #x0a0a0a
                    foreground: vec4(0.980254,0.980263,0.980195,1.0)
                    muted: #xa1a1a1
                    border: #x292929
                    separator: vec4(1.0,1.0,1.0,0.10)
                    ring: #x737373
                    halo: #x73737380
                    ghost_hover: #x26262680
                    destructive_focus: #xff646766
                    primary: #xe5e5e5
                    primary_hover: #xe5e5e5cc
                    primary_ink: vec4(0.090527,0.0905283,0.0905187,1.0)
                    secondary: #x262626
                    secondary_hover: #x2f2f2f
                    secondary_ink: vec4(0.980254,0.980263,0.980195,1.0)
                    outline: #xffffff0b
                    outline_hover: #xffffff13
                    outline_stroke: vec4(1.0,1.0,1.0,0.15)
                    input_bg: #xffffff0b
                    input_disabled_bg: #xffffff14
                    input_stroke: vec4(1.0,1.0,1.0,0.15)
                    selection: #xffffff2e
                    selection_unfocused: #xffffff1a
                    invalid_stroke: vec4(1.0,100. / 255.,103. / 255.,0.5)
                    switch_off: vec4(1.0,1.0,1.0,0.12)
                    switch_thumb_off: vec4(0.980254,0.980263,0.980195,1.0)
                    switch_thumb_on: vec4(0.090527,0.0905283,0.0905187,1.0)
                    popover: #x171717
                    popover_stroke: vec4(1.0,1.0,1.0,0.12)
                    popover_hover: #x262626
                    tooltip_bg: vec4(0.980254,0.980263,0.980195,1.0)
                    tooltip_ink: #x0a0a0a
                    scrim: vec4(0.0,0.0,0.0,0.58)
                    destructive: vec4(1.,100. / 255.,103. / 255.,0.2)
                    destructive_hover: vec4(1.,100. / 255.,103. / 255.,0.3)
                    destructive_ink: #xff6467
                    ink_p3: vec3(0.933523,0.431714,0.42346)
                    destructive_ring: #xff646766
                    card: #x121212
                    card_stroke: vec4(1.0,1.0,1.0,0.12)
                    info_ink: #x38bdf8
                    info_bg: vec4(56. / 255.,189. / 255.,248. / 255.,0.14)
                    info_stroke: vec4(56. / 255.,189. / 255.,248. / 255.,0.36)
                    success_ink: #x4ade80
                    success_bg: vec4(74. / 255.,222. / 255.,128. / 255.,0.14)
                    success_stroke: vec4(74. / 255.,222. / 255.,128. / 255.,0.36)
                    warning_ink: #xfbbf24
                    warning_bg: vec4(251. / 255.,191. / 255.,36. / 255.,0.14)
                    warning_stroke: vec4(251. / 255.,191. / 255.,36. / 255.,0.38)
                    code_bg: #x141414
                    code_fg: #xe5e5e5
                    code_lineno: #x666666
                    chart_1: #x60a5fa
                    chart_2: #x2dd4bf
                    chart_3: #xfb923c
                    chart_4: #xa78bfa
                    chart_5: #xf472b6
                }
            }
        });
    }
    fonts::script_mod(vm);
}

mod fonts {
    use crate::makepad_widgets::*;

    // Progressive 3-tier disjoint Google `Noto Sans SC` (SIL OFL 1.1) fallback chain:
    // - `NotoSansSC-Tier0.ttf` (~280 KiB gzipped): Top ~1,800 high-frequency Simplified &
    //   Traditional Chinese characters + full CJK punctuation, prefetched concurrently with Wasm.
    // - `NotoSansSC-Core.ttf` (~1.5 MiB gzipped): Remaining GB2312 L1+L2 + Big5 L1 + Kana/Bopomofo.
    // - `NotoSansSC-Ext.ttf` (~4.3 MiB gzipped): All remaining `Noto Sans SC` glyphs (30,795 total).
    // Vertical metrics (`hhea` 1005/-295 @ 1000 upem) match `Geist` 1:1 (`0.0px` baseline shift);
    // `mod.kit.mono` applies `asc`/`desc` offsets to match `LiberationMono` (`0.83252 / -0.30029`).
    script_mod! {
        use mod.prelude.widgets.*
        use mod.text.*
        use mod.res.*
        mod.kit.regular = theme.font_regular{
            font_family: FontFamily{
                latin := FontMember{res: crate_resource("self:resources/fonts/Geist-Regular.ttf")}
                symbols := FontMember{res: crate_resource("makepad_widgets:resources/jetbrains_mono_variable.ttf") asc: 0.0 desc: 0.0 weight: 400.0}
                cjk_tier0 := FontMember{res: crate_resource("self:resources/fonts/NotoSansSC-Tier0.ttf") lazy: 1.0}
                cjk_core := FontMember{res: crate_resource("self:resources/fonts/NotoSansSC-Core.ttf") lazy: 1.0}
                cjk_ext := FontMember{res: crate_resource("self:resources/fonts/NotoSansSC-Ext.ttf") lazy: 1.0}
            }
        }
        mod.kit.medium = theme.font_regular{
            font_family: FontFamily{
                latin := FontMember{res: crate_resource("self:resources/fonts/Geist-Medium.ttf")}
                symbols := FontMember{res: crate_resource("makepad_widgets:resources/jetbrains_mono_variable.ttf") asc: 0.0 desc: 0.0 weight: 500.0}
                cjk_tier0 := FontMember{res: crate_resource("self:resources/fonts/NotoSansSC-Tier0.ttf") lazy: 1.0}
                cjk_core := FontMember{res: crate_resource("self:resources/fonts/NotoSansSC-Core.ttf") lazy: 1.0}
                cjk_ext := FontMember{res: crate_resource("self:resources/fonts/NotoSansSC-Ext.ttf") lazy: 1.0}
            }
        }
        // Four horizontal phases per coverage texel. Used only by KitButton's mask shader.
        mod.kit.button_text = theme.font_regular{
            font_family: FontFamily{
                latin := FontMember{res: crate_resource("self:resources/fonts/KitText-Medium.ttf")}
                cjk_tier0 := FontMember{res: crate_resource("self:resources/fonts/NotoSansSC-Tier0.ttf") lazy: 1.0}
                cjk_core := FontMember{res: crate_resource("self:resources/fonts/NotoSansSC-Core.ttf") lazy: 1.0}
                cjk_ext := FontMember{res: crate_resource("self:resources/fonts/NotoSansSC-Ext.ttf") lazy: 1.0}
            }
        }
        mod.kit.semibold = theme.font_regular{
            font_family: FontFamily{
                latin := FontMember{res: crate_resource("self:resources/fonts/Geist-SemiBold.ttf")}
                symbols := FontMember{res: crate_resource("makepad_widgets:resources/jetbrains_mono_variable.ttf") asc: 0.0 desc: 0.0 weight: 600.0}
                cjk_tier0 := FontMember{res: crate_resource("self:resources/fonts/NotoSansSC-Tier0.ttf") lazy: 1.0}
                cjk_core := FontMember{res: crate_resource("self:resources/fonts/NotoSansSC-Core.ttf") lazy: 1.0}
                cjk_ext := FontMember{res: crate_resource("self:resources/fonts/NotoSansSC-Ext.ttf") lazy: 1.0}
            }
        }
        mod.kit.mono = theme.font_code{
            font_family: FontFamily{
                mono_latin := FontMember{res: crate_resource("makepad_widgets:resources/LiberationMono-Regular.ttf") asc: 0.0 desc: 0.0}
                mono_symbols := FontMember{res: crate_resource("makepad_widgets:resources/jetbrains_mono_variable.ttf") asc: 0.0 desc: 0.0 weight: 400.0}
                mono_cjk_tier0 := FontMember{res: crate_resource("self:resources/fonts/NotoSansSC-Tier0.ttf") asc: -0.17248047 desc: -0.00529297 lazy: 1.0}
                mono_cjk_core := FontMember{res: crate_resource("self:resources/fonts/NotoSansSC-Core.ttf") asc: -0.17248047 desc: -0.00529297 lazy: 1.0}
                mono_cjk_ext := FontMember{res: crate_resource("self:resources/fonts/NotoSansSC-Ext.ttf") asc: -0.17248047 desc: -0.00529297 lazy: 1.0}
            }
        }
    }
}
