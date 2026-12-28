//! Flat shadcn/ui Base Button recipes. No parallel hit testing or action logic.
use crate::makepad_widgets::*;
pub use makepad_kit_model::{ButtonMetrics, ButtonSize, ButtonVariant};

const XS: ButtonMetrics = ButtonSize::ExtraSmall.metrics();
const SM: ButtonMetrics = ButtonSize::Small.metrics();
const MD: ButtonMetrics = ButtonSize::Default.metrics();
const LG: ButtonMetrics = ButtonSize::Large.metrics();

script_mod! {
    use mod.prelude.widgets_internal.*
    use mod.widgets.*
    let p = mod.kit.palette

    // CSS border-box: each side includes a 1px border even for a transparent stroke.
    mod.kit.KitButton = ButtonFlat{
        width: Fit height: #(MD.height as f64)
        // Allow the focus halo to extend beyond the box, within its parent clip.
        clip_x: false clip_y: false
        margin: 0
        padding: Inset{left: #(MD.padding_x as f64 + 1.) right: #(MD.padding_x as f64 + 1.)}
        spacing: 6
        align: Center
        // Match the CSS one-pixel press transform while preserving hit bounds.
        animator +: {
            hover: {
                default: @off
                off: AnimatorState{
                    from: {all: Forward{duration: 0.15}}
                    apply: {
                        draw_bg: {down: 0.0 hover: 0.0}
                        label_walk: {margin: {top: 0.0}}
                    }
                }
                on: AnimatorState{
                    from: {all: Forward{duration: 0.15}}
                    apply: {
                        draw_bg: {down: 0.0 hover: 1.0}
                        label_walk: {margin: {top: 0.0}}
                    }
                }
                down: AnimatorState{
                    from: {all: Forward{duration: 0.15}}
                    apply: {
                        draw_bg: {down: 1.0 hover: 1.0}
                        label_walk: {margin: {top: 2.0}}
                    }
                }
            }
        }
        draw_text +: {
            text_style: mod.kit.medium{font_size: #(MD.font_px * 0.75)}
            color: p.primary_ink
            surface: uniform(p.surface)
            get_color: fn() {
                // CSS opacity applies to the group. Do not fade the glyph onto
                // an already faded fill a second time.
                let ink = mix(self.color.rgb, self.surface.rgb, 0.5*self.disabled)
                return vec4(ink, self.color.a * (1.0 - self.loading))
            }
        }
        draw_bg +: {
            color: p.primary
            loading_color: p.primary_ink
            color_hover: p.primary_hover
            border_radius: #(MD.radius as f64)
            border_color: #0000
            border_color_focus: p.ring
            ring: uniform(p.halo)
            underline: uniform(0.0)
            link_color: uniform(p.primary)
            // The ring extends outside the hit box, without changing the layout.
            vertex: fn() {
                self.vertex_pos = self.clip_and_transform_vertex(
                    self.rect_pos - vec2(3.0, 3.0) + vec2(0.0, self.down)
                    self.rect_size + vec2(6.0, 6.0)
                )
            }
            pixel: fn() {
                let q = self.pos * (self.rect_size + vec2(6.0, 6.0)) - vec2(3.0, 3.0)
                let h = self.rect_size * 0.5
                // Snap both stroke edges on the target pixel grid without changing
                // the layout, the keyboard hit area or the label's advance.
                let dpi = max(self.draw_pass.dpi_factor, 0.001)
                let origin = self.rect_pos + self.draw_list.view_shift
                let lo = floor(origin * dpi + vec2(0.5)) / dpi - origin
                let hi = floor((origin + self.rect_size) * dpi + vec2(0.5)) / dpi - origin
                let d = abs(q - (lo + hi)*0.5) - (hi - lo)*0.5 + vec2(self.border_radius)
                let dist = length(max(d,vec2(0.0))) + min(max(d.x,d.y),0.0) - self.border_radius
                let aa = 1.0 / max(length(dFdx(q)), 0.001)
                let outside = clamp(0.5 - dist*aa, 0.0, 1.0)
                let inside = clamp(0.5 - (dist + 1.0)*aa, 0.0, 1.0)
                let halo = clamp(0.5 - (dist - 3.0)*aa, 0.0, 1.0) - outside
                let border = mix(self.border_color, self.border_color_focus, self.focus)
                let fill = mix(self.color, self.color_hover, max(self.down,self.hover))
                let x_line = step(11., q.x) * step(q.x, self.rect_size.x - 11.)
                let y_line = step(h.y + 7., q.y) * (1.0 - step(h.y + 8., q.y))
                let ink = self.underline * self.hover * x_line * y_line
                let face = (Pal.premul(fill)*inside + Pal.premul(border)*(outside-inside)
                    + Pal.premul(self.ring)*halo*self.focus + Pal.premul(self.link_color)*ink)
                    * (1.0 - 0.5*self.disabled)
                if self.loading > 0.0 {
                    let sdf = Sdf2d.viewport(q)
                    let angle = self.anim_time * 2.0 * PI
                    sdf.arc_round_caps(h.x, h.y, 6.0, angle, angle + 1.5*PI, 1.5)
                    sdf.fill(self.loading_color)
                    let spin = sdf.result * self.loading
                    return spin + face * (1.0 - spin.a)
                }
                return face
            }
        }
    }
    mod.kit.KitButtonSecondary = mod.kit.KitButton{
        draw_bg +: {color: p.secondary color_hover: p.secondary_hover}
        draw_text.color: p.secondary_ink
    }
    mod.kit.KitButtonOutline = mod.kit.KitButton{
        draw_bg +: {color: p.outline color_hover: p.outline_hover border_color: p.outline_stroke}
        draw_text.color: p.foreground
    }
    mod.kit.KitButtonGhost = mod.kit.KitButton{
        draw_bg +: {color: #0000 color_hover: p.ghost_hover}
        draw_text.color: p.foreground
    }
    mod.kit.KitButtonDestructive = mod.kit.KitButton{
        draw_bg +: {
            color: p.destructive color_hover: p.destructive_hover
            border_color_focus: p.destructive_focus ring: p.destructive_ring
        }
        draw_text.color: p.destructive_ink
    }
    mod.kit.KitButtonLink = mod.kit.KitButton{
        draw_bg +: {color: #0000 color_hover: #0000 underline: 1.0}
        draw_text.color: p.primary
    }
    mod.kit.KitButtonXs = mod.kit.KitButton{
        height: #(XS.height as f64) padding: Inset{left: #(XS.padding_x as f64 + 1.) right: #(XS.padding_x as f64 + 1.)} spacing: 4
        draw_bg.border_radius: #(XS.radius as f64) draw_text.text_style.font_size: #(XS.font_px * 0.75)
    }
    mod.kit.KitButtonSm = mod.kit.KitButton{
        height: #(SM.height as f64) draw_bg.border_radius: #(SM.radius as f64) draw_text.text_style.font_size: #(SM.font_px * 0.75)
    }
    mod.kit.KitButtonLg = mod.kit.KitButton{height: #(LG.height as f64)}
}
