//! Flat shadcn/ui Base Button recipes. No parallel hit testing or action logic.
use crate::{makepad_widgets::*, navigation};
pub use makepad_kit_model::{ButtonMetrics, ButtonSize, ButtonVariant};

const XS: ButtonMetrics = ButtonSize::ExtraSmall.metrics();
const SM: ButtonMetrics = ButtonSize::Small.metrics();
const MD: ButtonMetrics = ButtonSize::Default.metrics();
const LG: ButtonMetrics = ButtonSize::Large.metrics();

pub fn script_mod(vm: &mut ScriptVm) -> ScriptValue {
    let val = button_recipes::script_mod(vm);
    navigation::record_button_template(vm);
    val
}

mod button_recipes {
    use super::*;
    script_mod! {
    use mod.prelude.widgets_internal.*
    use mod.widgets.*
    let p = mod.kit.palette

    // One conversion for text and fill. Only the saturated accent needs it.
    let KitPaint = {
        ink_p3: uniform(vec3(-1.0))
        surface: uniform(p.surface)
        accent: uniform(p.destructive_ink)
        tint: uniform(0.0)
        tint_hover: uniform(0.0)

        // Linear P3 → sRGB via the Display P3 ICC D50 colorants. Both
        // spaces use the same transfer curve. Quantize after compositing.
        p3_to_srgb: fn(p3: vec3) -> vec3 {
            let linear = mix(p3/12.92, pow((p3+0.055)/1.055,vec3(2.4)), step(vec3(0.04045),p3))
            let rgb = vec3(
                1.2249163264*linear.r - 0.2249715415*linear.g - 0.0000403273*linear.b,
                -0.0420615631*linear.r + 1.0420464900*linear.g + 0.0000077024*linear.b,
                -0.0196398300*linear.r - 0.0786252483*linear.g + 1.0987029704*linear.b
            )
            let v = clamp(rgb,vec3(0.),vec3(1.))
            return mix(v*12.92, 1.055*pow(v,vec3(1.0/2.4))-0.055, step(vec3(0.0031308),v))
        }

        quantize: fn(rgb: vec3) -> vec3 {
            return floor(rgb*255.0+0.5)/255.0
        }

        // Composite the CSS tint as a premultiplied 8-bit layer, before
        // converting it to the native sRGB target.
        tint_layer: fn(alpha: float) -> vec4 {
            let premul = self.quantize(self.ink_p3 * alpha)
            let opacity = floor(alpha*255.0+0.5)/255.0
            let face = self.quantize(premul+self.surface.rgb*(1.0-opacity))
            return vec4(face,opacity)
        }

        // Keep as much background as possible while staying premultiplied
        // after gamut conversion, including on partially covered edges.
        over: fn(color: vec3, base: vec3, alpha: float) -> vec4 {
            let keep = min((color+0.000001)/(base+0.000001),
                           (1.000001-color)/(1.000001-base))
            let k = min(1.0-alpha,min(keep.r,min(keep.g,keep.b)))
            return vec4(color-base*k,1.0-k)
        }
    }

    // CSS border-box: each side includes a 1px border even for a transparent stroke.
    mod.kit.KitButton = ButtonFlat{
        width: Fit height: #(MD.height as f64)
        // Allow the focus halo to extend beyond the box, within its parent clip.
        clip_x: false clip_y: false
        margin: 0
        padding: Inset{left: #(MD.padding_x as f64 + 1.) right: #(MD.padding_x as f64 + 1.)}
        spacing: 6
        align: Center
        draw_icon +: {
            color: p.primary_ink
        }
        // Match the CSS one-pixel press transform while preserving hit bounds.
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
                    }
                }
                on: AnimatorState{
                    from: {all: Forward{duration: 0.15}}
                    apply: {
                        draw_bg: {down: 0.0 hover: 1.0}
                        draw_text: {down: 0.0 hover: 1.0}
                        label_walk: {margin: {top: 0.0}}
                    }
                }
                down: AnimatorState{
                    from: {all: Forward{duration: 0.15}}
                    apply: {
                        draw_bg: {down: 1.0 hover: 1.0}
                        draw_text: {down: 1.0 hover: 1.0}
                        label_walk: {margin: {top: 2.0}}
                    }
                }
            }
        }
        draw_text +: {
            ..KitPaint,
            text_style: mod.kit.button_text{font_size: #(MD.font_px * 0.75)}
            color: p.primary_ink
            stem_darken: 0.0
            backdrop: uniform(p.primary)
            render_mask: fn(coverage: float) -> vec4 {
                let c = self.get_color()
                if coverage <= 0.0 {return vec4(0.)}
                if coverage >= 1.0 && self.disabled < 0.001 { return Pal.premul(c) }
                if self.ink_p3.r >= 0.0 && self.disabled < 0.001 && length(self.color.rgb-self.accent.rgb)<0.001 {
                    let face = self.tint_layer(mix(self.tint, self.tint_hover, self.hover))
                    let ink = self.quantize(mix(face.rgb,self.ink_p3,coverage))
                    let color = self.quantize(self.p3_to_srgb(ink))
                    let base = self.quantize(self.p3_to_srgb(face.rgb))
                    return self.over(color,base,coverage)*c.a
                }
                if self.disabled > 0.999 && self.backdrop.a > 0.999 {
                    // Round the opaque foreground layer before fading it.
                    let text = self.quantize(mix(self.backdrop.rgb,self.color.rgb,coverage))
                    let dim = (text+self.surface.rgb)*0.5
                    return vec4(dim,1.0)*c.a
                }
                return Pal.premul(c)*coverage
            }
            pixel: fn() {
                if self.texture_index > 0.5 && self.texture_index < 1.5 {
                    let tex = self.color_texture.size()
                    // Only decode KitText's tagged strikes. Emoji and other
                    // color fonts use Makepad's ordinary sampling path.
                    let tag = self.color_texture.sample((self.atlas_min + vec2(2.5))/tex)
                    if length(tag - vec4(97.0, 103.0, 205.0, 0.0)/255.0) > 0.001 {
                        return self.sample_text_pixel()
                    }
                    // The pinned Makepad color atlas adds two pixels per side.
                    // The second marker holds the pen origin and nominal ppem.
                    let meta = floor(self.color_texture.sample((self.atlas_min + vec2(3.5, 2.5))/tex).rgb*255.0+0.5)
                    let pen = vec2(meta.r-128.,meta.g)+2.0
                    let ppem = meta.b/5.
                    let dpi = self.draw_pass.dpi_factor
                    let scale = self.rect_size.x*dpi/(self.atlas_max.x-self.atlas_min.x)
                    if abs(scale*ceil(ppem-0.01)-ppem) > 0.01 {
                        // Fractional transforms can land between strikes.
                        let st = clamp(self.t*tex, self.atlas_min+vec2(3.5),self.atlas_max-vec2(3.5))
                        return self.render_mask(self.color_texture.sample(st/tex).r)
                    }
                    // Four subpixel phases share a texel. Rounding past
                    // phase 3 selects phase 0 in the next physical pixel.
                    let origin = (self.rect_pos.x + self.draw_list.view_shift.x)*dpi + pen.x*scale
                    let frac = fract(origin)
                    let phase = floor(frac * 4.0 + 0.5)
                    let delta = frac - step(4.0,phase)
                    let local = (self.t*tex-self.atlas_min-pen)*scale+pen
                    let texel = self.atlas_min + floor(local+vec2(delta,0.0)) + vec2(0.5)
                    let clipped = clamp(texel, self.atlas_min + vec2(3.5), self.atlas_max - vec2(3.5))
                    let data = self.color_texture.sample(clipped/tex)
                    let coverage = if phase < 0.5 {data.r}
                        else if phase < 1.5 {data.g}
                        else if phase < 2.5 {data.b}
                        else if phase < 3.5 {data.a}
                        else {data.r}
                    return self.render_mask(coverage)
                }
                return self.sample_text_pixel()
            }
            get_color: fn() {
                // CSS opacity applies to the group. Do not fade the glyph onto
                // an already faded fill a second time.
                let ink = mix(self.color.rgb, self.surface.rgb, 0.5*self.disabled)
                return vec4(ink, self.color.a * (1.0 - self.loading))
            }
        }
        draw_bg +: {
            ..KitPaint,
            color: p.primary
            loading_color: p.primary_ink
            color_hover: p.primary_hover
            border_radius: #(MD.radius as f64)
            border_color: #0000
            border_color_focus: p.ring
            ring: uniform(p.halo)
            underline: uniform(0.0)
            link_color: uniform(p.primary)
            // A translucent outline is a separate path over the clipped face.
            // Fold the quadrant along its diagonal. Four support planes then
            // describe eight chords of the unit rational quadratic
            // (1,0) -> (1,1) -> (0,1), weight sqrt(1/2), t = i/8.
            // Each dot product is normalized to 1 at both chord ends.
            in_arc: fn(v: vec2, radius: float) -> float {
                let uv = max(v, vec2(0.))
                let d = vec2(max(uv.x,uv.y),min(uv.x,uv.y))
                let s = max(
                    max(dot(d, vec2(1.0,0.09174737)), dot(d, vec2(0.96560154,0.27763231))),
                    max(dot(d, vec2(0.89247117,0.46235586)), dot(d, vec2(0.78033009,0.63388348)))
                )
                return step(s, radius)
            }
            inner_clip: fn(v: vec2, radius: float, axis: vec2) -> float {
                // Four rotated device-space samples, oriented in screen space.
                let a = vec2(0.125, 0.375) * axis
                let b = vec2(0.375,-0.125) * axis
                return 0.25 * (self.in_arc(v+a,radius) + self.in_arc(v-a,radius)
                          + self.in_arc(v+b,radius) + self.in_arc(v-b,radius))
            }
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
                // Evaluate the implicit circle with its local gradient, as in
                // Skia's analytic rounded-rectangle coverage. The inner edge
                // and outer edge are concentric but have different curvature.
                let arc = max(d,vec2(0.0))
                let dist = length(arc) + min(max(d.x,d.y),0.0) - self.border_radius
                let inv = 0.5 / max(length(arc), 0.0001)
                let round_part = step(0.0001,min(d.x,d.y))
                let out_dist = dist - dist*dist*inv*round_part
                let in_dist = dist+1.0 - (dist+1.0)*(dist+1.0)*inv*round_part
                let derivative = 1.0 / max(length(dFdx(q)), 0.001)
                // The pass DPI is exact at 1:1. Use the derivative only if
                // a parent applied a scale, avoiding jitter at sample boundaries.
                let aa = if abs(derivative-dpi)<0.001 { dpi } else { derivative }
                let outside = clamp(0.5 - out_dist*aa, 0.0, 1.0)
                let inside = clamp(0.5 - in_dist*aa, 0.0, 1.0)
                let halo = clamp(0.5 - (dist - 3.0)*aa, 0.0, 1.0) - outside
                let border = mix(self.border_color, self.border_color_focus, self.focus)
                let fill = mix(self.color, self.color_hover, max(self.down,self.hover))
                let x_line = step(11., q.x) * step(q.x, self.rect_size.x - 11.)
                let y_line = step(h.y + 7., q.y) * (1.0 - step(h.y + 8., q.y))
                let ink = self.underline * self.hover * x_line * y_line
                let fill_alpha = mix(inside, floor(inside*255.0+0.5)/255., max(self.disabled,1.0-round_part))
                var paint = Pal.premul(fill)*fill_alpha
                if self.ink_p3.r >= 0.0 && length(fill.rgb-self.accent.rgb)<0.001 {
                    let tint = self.tint_layer(fill.a*fill_alpha)
                    let color = self.quantize(self.p3_to_srgb(tint.rgb))
                    paint = self.over(color,self.surface.rgb,tint.a)
                }
                var layers = paint + Pal.premul(border)*(outside-inside)
                if self.border_color.a > 0.0 && self.border_color.a < 1.0 && round_part > 0.0 && abs((dist+1.0)*aa) <= 1.0 {
                    let center = self.border_radius*aa
                    let rel = d*aa-center
                    let offset = if aa == dpi && self.down < 0.001 { floor(rel) + 0.5 + center } else { d*aa }
                    let clip = self.inner_clip(offset, (self.border_radius-1.0)*aa, sign(q-h))
                    let band = floor(Pal.premul(border)*max(0.0,outside-clip)*255.0+0.5)/255.0
                    let layer = floor(paint*255.0+0.5)/255.0
                    layers = band + layer*(1.0-band.a)
                }
                let face = (layers + Pal.premul(self.ring)*halo*self.focus + Pal.premul(self.link_color)*ink)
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
        draw_text +: {color: p.secondary_ink backdrop: p.secondary}
        draw_icon +: {color: p.secondary_ink}
    }
    mod.kit.KitButtonOutline = mod.kit.KitButton{
        draw_bg +: {color: p.outline color_hover: p.outline_hover border_color: p.outline_stroke}
        draw_text +: {color: p.foreground backdrop: #0000}
        draw_icon +: {color: p.foreground}
    }
    mod.kit.KitButtonGhost = mod.kit.KitButton{
        draw_bg +: {color: #0000 color_hover: p.ghost_hover}
        draw_text +: {color: p.foreground backdrop: #0000}
        draw_icon +: {color: p.foreground}
    }
    mod.kit.KitButtonDestructive = mod.kit.KitButton{
        draw_bg +: {
            color: p.destructive color_hover: p.destructive_hover
            ink_p3: p.ink_p3
            border_color_focus: p.destructive_focus ring: p.destructive_ring
        }
        draw_text +: {
            color: p.destructive_ink
            ink_p3: p.ink_p3
            tint: p.destructive.a
            tint_hover: p.destructive_hover.a
            backdrop: #0000
        }
        draw_icon +: {color: p.destructive_ink}
    }
    mod.kit.KitButtonLink = mod.kit.KitButton{
        draw_bg +: {color: #0000 color_hover: #0000 underline: 1.0}
        draw_text +: {color: p.primary backdrop: #0000}
        draw_icon +: {color: p.primary}
    }
    mod.kit.KitButtonXs = mod.kit.KitButton{
        height: #(XS.height as f64) padding: Inset{left: #(XS.padding_x as f64 + 1.) right: #(XS.padding_x as f64 + 1.)} spacing: 4
        draw_bg.border_radius: #(XS.radius as f64) draw_text.text_style.font_size: #(XS.font_px * 0.75)
        // Center the XS line box on the browser baseline (8px below the center at 2x).
        draw_text.temp_y_shift: -0.02
    }
    mod.kit.KitButtonSm = mod.kit.KitButton{
        height: #(SM.height as f64) draw_bg.border_radius: #(SM.radius as f64)
        // Request a separate 13 ppem strike, then scale the run to the
        // specified 12.8px. Without this, XS and SM share a 12px mask at 1x.
        draw_text.text_style.font_size: #(SM.font_px.ceil() * 0.75)
        draw_text.font_scale: #(SM.font_px / SM.font_px.ceil())
    }
    mod.kit.KitButtonLg = mod.kit.KitButton{height: #(LG.height as f64)}
    }
}
