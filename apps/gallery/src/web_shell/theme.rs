//! `ui.shadcn.com` measured Light/Dark documentation shell palette and card primitives.
use makepad_kit::prelude::*;

pub fn register_web_palette(vm: &mut ScriptVm) {
    if base_theme(vm.cx_mut()) == BaseTheme::Light {
        vm.eval(script! {
            use mod.pod.*
            mod.web_palette = {
                surface: #xffffff
                foreground: #x0a0a0a
                muted: #x737373
                border: #xe5e5e5
                subtle_border: #xf0f0f0
                pill_bg: #xf5f5f5
                pill_hover: #xf5f5f5
                search_bg: #xf5f5f5
                search_border: #x00000000
                code_bg: #xfafafa
                muted_surface: #xfafafa
                code_fg: #x24292e
                code_lineno: #xa3a3a3
                callout_bg: #xf5f5f5
                keycap_bg: #xffffff
                top_nav_muted: vec4(0.039,0.039,0.039,0.72)
                scroller: vec4(0.04,0.04,0.04,0.24)
                scroller_hover: vec4(0.04,0.04,0.04,0.44)
                scroller_drag: vec4(0.04,0.04,0.04,0.60)
            }
        });
    } else {
        vm.eval(script! {
            use mod.pod.*
            mod.web_palette = {
                surface: #x0a0a0a
                foreground: vec4(0.980254,0.980263,0.980195,1.0)
                muted: #xa1a1a1
                border: vec4(1.0,1.0,1.0,0.10)
                subtle_border: vec4(1.0,1.0,1.0,0.08)
                pill_bg: #x27272a
                pill_hover: #x1c1c1f
                search_bg: #x141414
                search_border: vec4(1.0,1.0,1.0,0.14)
                code_bg: #x141414
                muted_surface: #x141414
                code_fg: #xe5e5e5
                code_lineno: #x666666
                callout_bg: #x161616
                keycap_bg: #x222222
                top_nav_muted: vec4(0.980,0.980,0.980,0.76)
                scroller: vec4(1.0,1.0,1.0,0.26)
                scroller_hover: vec4(1.0,1.0,1.0,0.48)
                scroller_drag: vec4(1.0,1.0,1.0,0.66)
            }
        });
    }
}

script_mod! {
    use mod.prelude.widgets.*
    use mod.widgets.*
    use mod.kit.*
    let wp = mod.web_palette

    mod.web_ui = {}

    mod.web_ui.H1 = Label{
        padding: 0
        draw_text +: {
            color: wp.foreground
            text_style: mod.kit.semibold{
                font_size: 22.5
                line_spacing: 1.15
            }
        }
    }

    mod.web_ui.Lead = Label{
        width: Fill
        padding: 0
        draw_text +: {
            color: wp.muted
            text_style: mod.kit.regular{
                font_size: 12.0
                line_spacing: 1.35
            }
        }
    }

    mod.web_ui.H2 = Label{
        padding: 0
        draw_text +: {
            color: wp.foreground
            text_style: mod.kit.semibold{
                font_size: 14.0
                line_spacing: 1.2
            }
        }
    }

    mod.web_ui.H3 = Label{
        padding: 0
        draw_text +: {
            color: wp.foreground
            text_style: mod.kit.semibold{
                font_size: 12.0
                line_spacing: 1.2
            }
        }
    }

    mod.web_ui.BodyCopy = Label{
        width: Fill
        padding: 0
        draw_text +: {
            color: wp.muted
            text_style: mod.kit.regular{
                font_size: 10.5
                line_spacing: 1.35
            }
        }
    }

    mod.web_ui.SidebarSectionLabel = Label{
        padding: Inset{left: 10 right: 8 top: 6 bottom: 2}
        draw_text +: {
            color: wp.muted
            text_style: mod.kit.medium{
                font_size: 9.0
                line_spacing: 1.0
            }
        }
    }

    let code_font_family = FontFamily{
        latin := FontMember{res: crate_resource("makepad_widgets:resources/LiberationMono-Regular.ttf") asc: 0.0 desc: 0.0}
        symbols := FontMember{res: crate_resource("makepad_widgets:resources/jetbrains_mono_variable.ttf") asc: 0.0 desc: 0.0 weight: 400.0}
    }

    mod.web_ui.CodeNums = Label{
        width: Fit
        padding: 0
        draw_text +: {
            color: wp.code_lineno
            text_style: theme.font_code{
                font_size: 10.25
                line_spacing: 1.55
                font_family: code_font_family
            }
        }
    }

    mod.web_ui.CodeBody = Label{
        width: Fill
        padding: 0
        draw_text +: {
            color: wp.code_fg
            text_style: theme.font_code{
                font_size: 10.25
                line_spacing: 1.55
                font_family: code_font_family
            }
        }
    }

    mod.web_ui.FlowView = View{
        clip_x: false
        clip_y: false
    }

    // Apple HIG macOS overlay capsule scrollbar (`UIScrollViewDecelerationRateNormal = 0.998`).
    mod.web_ui.PortalScrollBar = mod.widgets.ScrollBar{
        bar_size: 10.0
        bar_side_margin: 2.0
        min_handle_size: 32.0
        fling_decel: 0.998
        auto_hide: true
        hide_delay: 0.85
        drag_scrolling: true
        draw_bg +: {
            size: uniform(6.0)
            border_size: uniform(0.0)
            border_radius: uniform(3.0)
            color: wp.scroller
            color_hover: wp.scroller_hover
            color_drag: wp.scroller_drag
        }
    }

    mod.web_ui.PortalScrollYView = mod.widgets.ViewBase{
        scroll_bars: mod.widgets.ScrollBars{
            show_scroll_x: false
            show_scroll_y: true
            scroll_bar_y: mod.web_ui.PortalScrollBar{}
        }
    }

    // Layered `ui.shadcn.com` showcase figure: crisp `16px`-rounded `surface` preview box
    // nested over a `16px`-rounded `code_bg` (`#fafafa` / `#141414`) snippet tray.
    mod.web_ui.ShowcaseFigure = RoundedView{
        width: Fill
        height: Fit
        clip_x: false
        clip_y: false
        flow: Down
        draw_bg +: {
            color_dither: 0.0
            color: wp.code_bg
            border_color: wp.border
            border_size: 1.0
            border_radius: 16.0
        }
    }

    mod.web_ui.PreviewStage = RoundedView{
        width: Fill
        height: Fit
        clip_x: false
        clip_y: false
        flow: Right
        align: Center
        padding: Inset{top: 64 bottom: 64 left: 32 right: 32}
        spacing: 12
        draw_bg +: {
            color_dither: 0.0
            color: wp.surface
            border_color: wp.border
            border_size: 1.0
            border_radius: 16.0
            pixel: fn() {
                let q = self.pos * self.rect_size
                let dpi = max(self.draw_pass.dpi_factor, 0.001)
                let origin = self.rect_pos + self.draw_list.view_shift
                let lo = floor(origin * dpi + vec2(0.5)) / dpi - origin
                let hi = floor((origin + self.rect_size) * dpi + vec2(0.5)) / dpi - origin
                let c = (lo + hi) * 0.5
                let b = max((hi - lo) * 0.5, vec2(0.5))
                let p = q - c
                let r = if p.y < 0.0 {
                    min(self.border_radius, min(b.x, b.y))
                } else {
                    0.0
                }
                let d = abs(p) - b + vec2(r, r)
                let dist = length(max(d, vec2(0.0))) + min(max(d.x, d.y), 0.0) - r
                let outside = clamp(0.5 - dist * dpi, 0.0, 1.0)
                let inside = clamp(0.5 - (dist + self.border_size) * dpi, 0.0, 1.0)
                return Pal.premul(self.color) * inside
                    + Pal.premul(self.border_color) * max(0.0, outside - inside)
            }
        }
    }

    mod.web_ui.CodeTray = View{
        width: Fill
        height: Fit
        clip_x: false
        clip_y: false
        flow: Right
        align: Align{x: 0.0 y: 0.0}
        padding: Inset{top: 16 bottom: 16 left: 18 right: 16}
        spacing: 14
    }

    mod.web_ui.CodeBox = RoundedView{
        width: Fill
        height: Fit
        clip_x: false
        clip_y: false
        flow: Right
        align: Align{x: 0.0 y: 0.0}
        padding: Inset{top: 16 bottom: 16 left: 18 right: 16}
        spacing: 14
        draw_bg +: {
            color_dither: 0.0
            color: wp.code_bg
            border_color: wp.border
            border_size: 1.0
            border_radius: 14.0
        }
    }

    mod.web_ui.SecondaryPill = RoundedView{
        width: Fit
        height: 28
        clip_x: false
        clip_y: false
        flow: Right
        align: Align{x: 0.5 y: 0.5}
        padding: Inset{left: 10 right: 10 top: 0 bottom: 0}
        spacing: 6
        draw_bg +: {
            color_dither: 0.0
            color: wp.pill_bg
            border_color: wp.pill_bg
            border_size: 0.0
            border_radius: 8.0
        }
    }
}
