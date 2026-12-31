//! Feedback visual primitives aligned with `shadcn/ui Base`:
//! - `KitSpinner` (`KitSpinner`, `KitSpinnerSm`, `KitSpinnerLg`): GPU SDF `270°` rotating loading
//!   arc exposing `Role::ProgressIndicator` + `States::BUSY`, halting continuous `NextFrame` ticks
//!   when `reduced_motion` is active.
//! - `KitAvatar` (`KitAvatar`, `KitAvatarSm`, `KitAvatarLg`, `KitAvatarSquare`, `KitAvatarGroup`):
//!   Circular / rounded-square user representation with UTF-8 / CJK safe `avatar_initials` fallback
//!   and optional online/busy/offline status badge dot with `2px` surface cutout ring.

use crate::makepad_widgets::{makepad_draw::DrawQuad, makepad_platform::a11y as platform_a11y, *};
pub use makepad_kit_model::avatar_initials;

#[derive(Script, ScriptHook, Debug)]
#[repr(C)]
pub struct DrawKitSpinnerArc {
    #[deref]
    pub draw_super: DrawQuad,
    #[live]
    pub color: Vec4,
    #[live]
    pub track_color: Vec4,
    #[live(0.0)]
    pub phase: f32,
    #[live(2.0)]
    pub stroke_width: f32,
}

#[derive(Script, ScriptHook, Debug)]
#[repr(C)]
pub struct DrawKitAvatarDisc {
    #[deref]
    pub draw_super: DrawQuad,
    #[live]
    pub bg_color: Vec4,
    #[live]
    pub subtle_border: Vec4,
    #[live]
    pub border_color: Vec4,
    #[live]
    pub surface_cutout: Vec4,
    #[live]
    pub status_color: Vec4,
    #[live(0.0)]
    pub show_status: f32,
    #[live(0.0)]
    pub square_mode: f32,
    #[live(0.0)]
    pub ring_border: f32,
}

script_mod! {
    use mod.prelude.widgets_internal.*
    use mod.widgets.*
    let p = mod.kit.palette

    mod.kit.DrawKitSpinnerArcBase = #(DrawKitSpinnerArc::script_component(vm))
    set_type_default() do #(DrawKitSpinnerArc::script_shader(vm)){
        ..mod.draw.DrawQuad
        pixel: fn() {
            let sz = self.rect_size
            let dpi = max(self.draw_pass.dpi_factor, 1.0)
            let c = sz * 0.5
            let q = self.pos * sz - c
            let r_outer = min(c.x, c.y) - 0.75
            let sw = max(1.5, self.stroke_width)
            let r_mid = max(1.0, r_outer - sw * 0.5)
            let dist = abs(length(q) - r_mid) - sw * 0.5
            let ring_cov = clamp(0.5 - dist * dpi, 0.0, 1.0)
            if ring_cov <= 0.001 {
                return vec4(0.0)
            }
            let ang = atan2(q.y, q.x)
            let rot = mod(ang - self.phase * 6.2831853 + 12.5663706, 6.2831853)
            let arc_len = 4.55
            let head_aa = clamp(rot * r_mid * 0.7, 0.0, 1.0)
            let tail_aa = clamp((arc_len - rot) * r_mid * 0.7, 0.0, 1.0)
            let arc_cov = head_aa * tail_aa
            let col = mix(self.track_color, self.color, arc_cov)
            return Pal.premul(vec4(col.rgb, col.a * ring_cov))
        }
    }

    mod.kit.KitSpinnerBase = #(KitSpinner::register_widget(vm))
    mod.kit.KitSpinner = set_type_default() do mod.kit.KitSpinnerBase{
        width: 16.0
        height: 16.0
        clip_x: false
        clip_y: false
        size_px: 16.0
        reduced_motion: false
        a11y_label: "Loading"
        draw_arc +: {
            color: p.foreground
            track_color: p.secondary
            stroke_width: 2.0
            phase: 0.0
        }
    }

    mod.kit.KitSpinnerSm = mod.kit.KitSpinner{
        width: 12.0
        height: 12.0
        size_px: 12.0
        draw_arc +: { stroke_width: 1.6 }
    }

    mod.kit.KitSpinnerLg = mod.kit.KitSpinner{
        width: 24.0
        height: 24.0
        size_px: 24.0
        draw_arc +: { stroke_width: 2.4 }
    }

    mod.kit.DrawKitAvatarDiscBase = #(DrawKitAvatarDisc::script_component(vm))
    set_type_default() do #(DrawKitAvatarDisc::script_shader(vm)){
        ..mod.draw.DrawQuad
        vertex: fn() {
            self.vertex_pos = self.clip_and_transform_vertex(
                self.rect_pos - vec2(2.5, 2.5),
                self.rect_size + vec2(5.0, 5.0)
            )
        }
        pixel: fn() {
            let q = self.pos * (self.rect_size + vec2(5.0, 5.0)) - vec2(2.5, 2.5)
            let dpi = max(self.draw_pass.dpi_factor, 1.0)
            let origin = self.rect_pos + self.draw_list.view_shift
            let lo = floor(origin * dpi + vec2(0.5)) / dpi - origin
            let hi = floor((origin + self.rect_size) * dpi + vec2(0.5)) / dpi - origin
            let half = max((hi - lo) * 0.5, vec2(1.0, 1.0))
            let center = (lo + hi) * 0.5
            let rad = if self.square_mode >= 0.5 {
                min(8.0, min(half.x, half.y))
            } else {
                min(half.x, half.y)
            }
            let d = abs(q - center) - half + vec2(rad, rad)
            let dist = length(max(d, vec2(0.0))) + min(max(d.x, d.y), 0.0) - rad

            let rb = max(0.0, self.ring_border)
            let ring_cov = if rb > 0.01 {
                clamp(0.5 - (dist - rb) * dpi, 0.0, 1.0)
            } else {
                0.0
            }
            let outer_cov = clamp(0.5 - dist * dpi, 0.0, 1.0)
            let inner_cov = clamp(0.5 - (dist + 1.0) * dpi, 0.0, 1.0)

            let mut res = Pal.premul(self.border_color) * max(0.0, ring_cov - outer_cov)
                + Pal.premul(self.bg_color) * outer_cov
            let hair = max(0.0, outer_cov - inner_cov) * self.subtle_border.a
            res = res * (1.0 - hair) + vec4(self.subtle_border.rgb * hair, hair)

            if self.show_status >= 0.5 {
                let min_s = min(hi.x - lo.x, hi.y - lo.y)
                let dot_r = clamp(min_s * 0.135, 3.5, 5.75)
                let inset = if self.square_mode >= 0.5 {
                    dot_r * 0.45
                } else {
                    dot_r * 0.72
                }
                let dot_c = hi - vec2(inset, inset)
                let dq = length(q - dot_c)
                let cut_cov = clamp(0.5 - (dq - (dot_r + 1.75)) * dpi, 0.0, 1.0)
                let dot_cov = clamp(0.5 - (dq - dot_r) * dpi, 0.0, 1.0)
                res = res * (1.0 - cut_cov)
                    + Pal.premul(self.surface_cutout) * max(0.0, cut_cov - dot_cov)
                    + Pal.premul(self.status_color) * dot_cov
            }
            return res
        }
    }

    mod.kit.KitAvatarBase = #(KitAvatar::register_widget(vm))
    mod.kit.KitAvatar = set_type_default() do mod.kit.KitAvatarBase{
        width: 36.0
        height: 36.0
        clip_x: false
        clip_y: false
        size_px: 36.0
        name: "Makepad Kit"
        initials_override: ""
        status: ""
        square: false
        ring: false
        status_online: p.success_ink
        status_busy: p.destructive_ink
        status_away: p.warning_ink
        status_offline: p.muted
        draw_disc +: {
            bg_color: p.secondary
            subtle_border: p.outline_stroke
            border_color: p.surface
            surface_cutout: p.surface
            status_color: p.success_ink
            show_status: 0.0
            square_mode: 0.0
            ring_border: 0.0
        }
        draw_text +: {
            color: p.foreground
            text_style: mod.kit.medium{
                font_size: 10.0
                line_spacing: 1.0
            }
        }
    }

    mod.kit.KitAvatarSm = mod.kit.KitAvatar{
        width: 28.0
        height: 28.0
        size_px: 28.0
        draw_text +: { text_style: mod.kit.medium{ font_size: 8.5, line_spacing: 1.0 } }
    }

    mod.kit.KitAvatarLg = mod.kit.KitAvatar{
        width: 44.0
        height: 44.0
        size_px: 44.0
        draw_text +: { text_style: mod.kit.medium{ font_size: 11.75, line_spacing: 1.0 } }
    }

    mod.kit.KitAvatarSquare = mod.kit.KitAvatar{
        square: true
    }

    mod.kit.KitAvatarGroup = View{
        width: Fit
        height: Fit
        clip_x: false
        clip_y: false
        flow: Right
        align: Align{ y: 0.5 }
        spacing: -8.0
    }
}

#[derive(Script, Widget)]
pub struct KitSpinner {
    #[uid]
    uid: WidgetUid,
    #[source]
    source: ScriptObjectRef,
    #[walk]
    walk: Walk,
    #[layout]
    layout: Layout,
    #[live(true)]
    #[visible]
    visible: bool,
    #[live(16.0)]
    size_px: f64,
    #[live(false)]
    reduced_motion: bool,
    #[live]
    a11y_label: String,
    #[live]
    #[redraw]
    draw_arc: DrawKitSpinnerArc,

    #[rust]
    seeded: bool,
    #[rust]
    runtime_visible: bool,
    #[rust]
    runtime_reduced_motion: bool,
    #[rust]
    phase: f32,
    #[rust]
    last_time: Option<f64>,
    #[rust]
    next_frame: NextFrame,
}

impl ScriptHook for KitSpinner {
    fn on_after_apply(
        &mut self,
        _vm: &mut ScriptVm,
        apply: &Apply,
        _scope: &mut Scope,
        _value: ScriptValue,
    ) {
        if apply.is_animate() {
            return;
        }
        if !self.seeded && !apply.is_reload() {
            self.seeded = true;
            self.runtime_visible = self.visible;
            self.runtime_reduced_motion = self.reduced_motion;
        } else if apply.is_reload() {
            self.visible = self.runtime_visible;
            self.reduced_motion = self.runtime_reduced_motion;
        } else {
            self.runtime_visible = self.visible;
            self.runtime_reduced_motion = self.reduced_motion;
        }
    }
}

impl KitSpinner {
    pub fn set_reduced_motion(&mut self, cx: &mut Cx, reduced: bool) {
        self.runtime_reduced_motion = reduced;
        self.reduced_motion = reduced;
        if reduced {
            self.next_frame = NextFrame::default();
            self.last_time = None;
        }
        self.draw_arc.redraw(cx);
    }

    pub fn reduced_motion(&self) -> bool {
        self.reduced_motion
    }
}

impl Widget for KitSpinner {
    fn is_interactive(&self) -> bool {
        false
    }

    fn semantics(&self, _cx: &Cx, node: &mut a11y_tree::Node) {
        node.role = a11y_tree::Role::Progress;
        node.states.set(a11y_tree::States::BUSY, self.visible);
        node.states.set(a11y_tree::States::HIDDEN, !self.visible);
        let lbl = if self.a11y_label.trim().is_empty() {
            "Loading"
        } else {
            self.a11y_label.as_str()
        };
        platform_a11y::set_string(&mut node.name, lbl);
    }

    fn handle_event(&mut self, cx: &mut Cx, event: &Event, _scope: &mut Scope) {
        if !self.visible || self.reduced_motion {
            return;
        }
        if let Some(nf) = self.next_frame.is_event(event) {
            let dt = match self.last_time {
                Some(t0) if nf.time > t0 => (nf.time - t0).min(0.1),
                _ => 1.0 / 60.0,
            };
            self.last_time = Some(nf.time);
            self.phase = (self.phase + (dt as f32) * 1.15).fract();
            self.draw_arc.redraw(cx);
            self.next_frame = cx.new_next_frame();
        }
    }

    fn draw_walk(&mut self, cx: &mut Cx2d, _scope: &mut Scope, _walk: Walk) -> DrawStep {
        if !self.visible {
            return DrawStep::done();
        }
        let s = self.size_px.max(8.0);
        self.draw_arc.phase = if self.reduced_motion {
            0.125
        } else {
            self.phase
        };
        self.draw_arc.draw_walk(cx, Walk::fixed(s, s));
        if !self.reduced_motion {
            self.next_frame = cx.cx.cx.new_next_frame();
        }
        DrawStep::done()
    }
}

impl KitSpinnerRef {
    pub fn set_reduced_motion(&self, cx: &mut Cx, reduced: bool) {
        if let Some(mut inner) = self.borrow_mut() {
            inner.set_reduced_motion(cx, reduced);
        }
    }
}

#[derive(Script, Widget)]
pub struct KitAvatar {
    #[uid]
    uid: WidgetUid,
    #[source]
    source: ScriptObjectRef,
    #[walk]
    walk: Walk,
    #[layout]
    layout: Layout,
    #[live(true)]
    #[visible]
    visible: bool,
    #[live(36.0)]
    size_px: f64,
    #[live]
    name: String,
    #[live]
    initials_override: String,
    #[live]
    status: String,
    #[live(false)]
    square: bool,
    #[live(false)]
    ring: bool,
    #[live]
    status_online: Vec4,
    #[live]
    status_busy: Vec4,
    #[live]
    status_away: Vec4,
    #[live]
    status_offline: Vec4,
    #[live]
    #[redraw]
    draw_disc: DrawKitAvatarDisc,
    #[live]
    draw_text: DrawText,

    #[rust]
    seeded: bool,
    #[rust]
    runtime_visible: bool,
    #[rust]
    runtime_name: String,
    #[rust]
    runtime_status: String,
}

impl ScriptHook for KitAvatar {
    fn on_after_apply(
        &mut self,
        _vm: &mut ScriptVm,
        apply: &Apply,
        _scope: &mut Scope,
        _value: ScriptValue,
    ) {
        if apply.is_animate() {
            return;
        }
        if !self.seeded && !apply.is_reload() {
            self.seeded = true;
            self.runtime_visible = self.visible;
            self.runtime_name = self.name.clone();
            self.runtime_status = self.status.clone();
        } else if apply.is_reload() {
            self.visible = self.runtime_visible;
            self.name = self.runtime_name.clone();
            self.status = self.runtime_status.clone();
        } else {
            self.runtime_visible = self.visible;
            self.runtime_name = self.name.clone();
            self.runtime_status = self.status.clone();
        }
    }
}

impl KitAvatar {
    pub fn set_name(&mut self, cx: &mut Cx, name: impl Into<String>) {
        self.name = name.into();
        self.runtime_name = self.name.clone();
        self.draw_disc.redraw(cx);
    }

    pub fn set_status(&mut self, cx: &mut Cx, status: impl Into<String>) {
        self.status = status.into();
        self.runtime_status = self.status.clone();
        self.draw_disc.redraw(cx);
    }

    pub fn shown_initials(&self) -> String {
        if !self.initials_override.trim().is_empty() {
            self.initials_override.trim().to_owned()
        } else {
            avatar_initials(&self.name)
        }
    }
}

impl Widget for KitAvatar {
    fn is_interactive(&self) -> bool {
        false
    }

    fn semantics(&self, _cx: &Cx, node: &mut a11y_tree::Node) {
        node.role = a11y_tree::Role::Image;
        node.states.set(a11y_tree::States::HIDDEN, !self.visible);
        let label = if self.status.trim().is_empty() {
            self.name.clone()
        } else {
            format!("{} ({})", self.name, self.status)
        };
        platform_a11y::set_string(&mut node.name, &label);
    }

    fn handle_event(&mut self, _cx: &mut Cx, _event: &Event, _scope: &mut Scope) {}

    fn draw_walk(&mut self, cx: &mut Cx2d, _scope: &mut Scope, mut walk: Walk) -> DrawStep {
        if !self.visible {
            return DrawStep::done();
        }
        let s = self.size_px.max(18.0);
        walk.width = Size::Fixed(s);
        walk.height = Size::Fixed(s);
        self.draw_disc.square_mode = if self.square { 1.0 } else { 0.0 };
        self.draw_disc.ring_border = if self.ring { 2.0 } else { 0.0 };
        let st = self.status.trim().to_ascii_lowercase();
        if st.is_empty() {
            self.draw_disc.show_status = 0.0;
        } else {
            self.draw_disc.show_status = 1.0;
            self.draw_disc.status_color = match st.as_str() {
                "online" | "active" => self.status_online,
                "busy" | "dnd" => self.status_busy,
                "away" | "idle" => self.status_away,
                _ => self.status_offline,
            };
        }
        self.draw_disc.begin(
            cx,
            walk,
            Layout {
                clip_x: false,
                clip_y: false,
                ..Layout::default()
            },
        );
        let initials = self.shown_initials();
        if !initials.is_empty() {
            let origin = cx.turtle().pos();
            let laid =
                self.draw_text
                    .layout(cx, 0.0, 0.0, None, false, Align::default(), &initials);
            let tw = (laid.size_in_lpxs.width * self.draw_text.font_scale) as f64;
            let th = (laid.size_in_lpxs.height * self.draw_text.font_scale) as f64;
            self.draw_text.draw_walk_laidout(
                cx,
                Walk {
                    abs_pos: Some(dvec2(origin.x + (s - tw) * 0.5, origin.y + (s - th) * 0.5)),
                    ..Walk::fit()
                },
                &laid,
            );
        }
        self.draw_disc.end(cx);
        DrawStep::done()
    }
}

impl KitAvatarRef {
    pub fn set_name(&self, cx: &mut Cx, name: impl Into<String>) {
        if let Some(mut inner) = self.borrow_mut() {
            inner.set_name(cx, name);
        }
    }

    pub fn set_status(&self, cx: &mut Cx, status: impl Into<String>) {
        if let Some(mut inner) = self.borrow_mut() {
            inner.set_status(cx, status);
        }
    }
}
