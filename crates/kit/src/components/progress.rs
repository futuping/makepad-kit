//! Determinate & indeterminate progress indicator (`K-026 KitProgress`, `features = ["feedback"]`)
//! aligned with `shadcn/ui` Base (`base-nova` `h-1` `4px` rounded track, optional label & tabular value).
//!
//! Enforces out-of-bounds clamping, zero-span (`min == max`) non-`NaN` safety, `Role::ProgressIndicator`
//! `RangeValue` semantics with 5%-bucket live-value throttling, and halts continuous `NextFrame`
//! redraws immediately when hidden, `reduced_motion == true`, or `100%` complete.
use crate::makepad_widgets::*;
pub use makepad_kit_model::{ProgressMetrics, ProgressSpec, ProgressState};

const MD: ProgressMetrics = ProgressMetrics::DEFAULT;

script_mod! {
    use mod.prelude.widgets_internal.*
    use mod.widgets.*
    let p = mod.kit.palette

    mod.kit.DrawKitProgressTrackBase = #(DrawKitProgressTrack::script_component(vm))
    set_type_default() do #(DrawKitProgressTrack::script_shader(vm)){
        ..mod.draw.DrawQuad
    }

    mod.kit.KitProgressBase = #(KitProgress::register_widget(vm))
    mod.kit.KitProgress = set_type_default() do mod.kit.KitProgressBase{
        width: Fill
        height: Fit
        flow: Down
        spacing: #(MD.header_gap_px as f64)
        clip_x: false
        clip_y: false
        visible: true
        min: 0.0
        max: 100.0
        value: 0.0
        indeterminate: false
        reduced_motion: false
        show_value: false
        label: ""
        value_text: ""
        a11y_name: ""

        draw_label +: {
            color: p.foreground
            text_style: mod.kit.medium{
                font_size: #(MD.font_px * 0.75)
                line_spacing: 1.0
            }
        }

        draw_value +: {
            color: p.muted
            text_style: mod.kit.regular{
                font_size: #(MD.font_px * 0.75)
                line_spacing: 1.0
            }
        }

        draw_track +: {
            track_radius: #(MD.track_radius_px as f64)
            track_color: uniform(p.secondary)
            indicator_color: uniform(p.primary)

            pixel: fn() {
                let q = self.pos * self.rect_size
                let dpi = max(self.draw_pass.dpi_factor, 0.001)
                let origin = self.rect_pos + self.draw_list.view_shift
                let lo = floor(origin * dpi + vec2(0.5)) / dpi - origin
                let hi = floor((origin + self.rect_size) * dpi + vec2(0.5)) / dpi - origin
                let size = max(hi - lo, vec2(0.001))
                let r = min(self.track_radius, min(size.x, size.y) * 0.5)
                let d_track = abs(q - (lo + hi) * 0.5) - size * 0.5 + vec2(r)
                let dist_track = length(max(d_track, vec2(0.0))) + min(max(d_track.x, d_track.y), 0.0) - r
                let mask_track = clamp(0.5 - dist_track * dpi, 0.0, 1.0)

                let s0 = clamp(self.seg_start, 0.0, 1.0)
                let s1 = clamp(self.seg_end, 0.0, 1.0)
                let bar_w = (s1 - s0) * size.x
                let fill_mask = if bar_w > 0.25 {
                    let bx0 = lo.x + s0 * size.x
                    let bx1 = lo.x + s1 * size.x
                    let br = min(r, min(bx1 - bx0, size.y) * 0.5)
                    let bd = abs(q - vec2((bx0 + bx1) * 0.5, (lo.y + hi.y) * 0.5))
                        - vec2((bx1 - bx0) * 0.5, size.y * 0.5) + vec2(br)
                    let bdist = length(max(bd, vec2(0.0))) + min(max(bd.x, bd.y), 0.0) - br
                    clamp(0.5 - bdist * dpi, 0.0, 1.0) * mask_track
                } else {
                    0.0
                }

                let bg = Pal.premul(self.track_color) * mask_track
                let fg = Pal.premul(self.indicator_color) * fill_mask
                return fg + bg * (1.0 - fill_mask)
            }
        }
    }
}

#[derive(Script, ScriptHook)]
#[repr(C)]
pub struct DrawKitProgressTrack {
    #[deref]
    draw_super: DrawQuad,
    #[live(2.0)]
    pub track_radius: f32,
    #[live(0.0)]
    pub seg_start: f32,
    #[live(0.0)]
    pub seg_end: f32,
}

#[derive(Script, Widget)]
pub struct KitProgress {
    #[uid]
    uid: WidgetUid,
    #[source]
    source: ScriptObjectRef,
    #[walk]
    walk: Walk,
    #[layout]
    layout: Layout,
    #[redraw]
    #[area]
    area: Area,
    #[live]
    draw_label: DrawText,
    #[live]
    draw_value: DrawText,
    #[live]
    draw_track: DrawKitProgressTrack,

    #[live(true)]
    #[visible]
    pub visible: bool,
    #[live(0.0)]
    pub min: f64,
    #[live(100.0)]
    pub max: f64,
    #[live(0.0)]
    pub value: f64,
    #[live(false)]
    pub indeterminate: bool,
    #[live(false)]
    pub reduced_motion: bool,
    #[live(false)]
    pub show_value: bool,
    #[live]
    pub label: String,
    #[live]
    pub value_text: String,
    #[live]
    pub a11y_name: ArcStringMut,

    #[rust]
    seeded: bool,
    #[rust]
    runtime_visible: bool,
    #[rust]
    runtime_min: f64,
    #[rust]
    runtime_max: f64,
    #[rust]
    runtime_value: f64,
    #[rust]
    runtime_indeterminate: bool,
    #[rust]
    runtime_reduced_motion: bool,
    #[rust]
    runtime_show_value: bool,
    #[rust]
    phase: f64,
    #[rust]
    last_frame_time: Option<f64>,
    #[rust]
    next_frame: NextFrame,
}

impl ScriptHook for KitProgress {
    fn on_before_apply(
        &mut self,
        _vm: &mut ScriptVm,
        apply: &Apply,
        _scope: &mut Scope,
        _value: ScriptValue,
    ) {
        if apply.is_reload() && self.seeded {
            self.runtime_visible = self.visible;
        }
    }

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
        let is_reload = apply.is_reload();
        if !self.seeded && !is_reload {
            self.seeded = true;
            self.runtime_visible = self.visible;
            self.runtime_min = self.min;
            self.runtime_max = self.max;
            self.runtime_value = self.value;
            self.runtime_indeterminate = self.indeterminate;
            self.runtime_reduced_motion = self.reduced_motion;
            self.runtime_show_value = self.show_value;
        } else if is_reload {
            self.visible = self.runtime_visible;
            self.min = self.runtime_min;
            self.max = self.runtime_max;
            self.value = self.runtime_value;
            self.indeterminate = self.runtime_indeterminate;
            self.reduced_motion = self.runtime_reduced_motion;
            self.show_value = self.runtime_show_value;
        } else {
            self.runtime_visible = self.visible;
            self.runtime_min = self.min;
            self.runtime_max = self.max;
            self.runtime_value = self.value;
            self.runtime_indeterminate = self.indeterminate;
            self.runtime_reduced_motion = self.reduced_motion;
            self.runtime_show_value = self.show_value;
        }
    }
}

impl KitProgress {
    pub fn state(&self) -> ProgressState {
        ProgressState {
            spec: ProgressSpec {
                min: self.min,
                max: self.max,
            },
            value: self.value,
            indeterminate: self.indeterminate,
            reduced_motion: self.reduced_motion,
            phase: self.phase,
        }
    }

    pub fn value(&self) -> Option<f64> {
        self.state().clamped_value()
    }

    pub fn ratio(&self) -> Option<f64> {
        self.state().ratio()
    }

    pub fn is_indeterminate(&self) -> bool {
        self.indeterminate
    }

    pub fn is_reduced_motion(&self) -> bool {
        self.reduced_motion
    }

    pub fn is_complete(&self) -> bool {
        self.state().is_complete()
    }

    pub fn set_value(&mut self, cx: &mut Cx, value: f64) {
        self.indeterminate = false;
        self.runtime_indeterminate = false;
        self.value = value;
        self.runtime_value = value;
        self.next_frame = NextFrame::default();
        self.last_frame_time = None;
        self.area.redraw(cx);
    }

    pub fn set_bounds(&mut self, cx: &mut Cx, min: f64, max: f64) {
        self.min = min;
        self.max = max;
        self.runtime_min = min;
        self.runtime_max = max;
        self.area.redraw(cx);
    }

    pub fn set_indeterminate(&mut self, cx: &mut Cx, indeterminate: bool) {
        self.indeterminate = indeterminate;
        self.runtime_indeterminate = indeterminate;
        if !indeterminate {
            self.next_frame = NextFrame::default();
            self.last_frame_time = None;
        }
        self.area.redraw(cx);
    }

    pub fn set_reduced_motion(&mut self, cx: &mut Cx, reduced_motion: bool) {
        self.reduced_motion = reduced_motion;
        self.runtime_reduced_motion = reduced_motion;
        if reduced_motion {
            self.next_frame = NextFrame::default();
            self.last_frame_time = None;
        }
        self.area.redraw(cx);
    }
}

impl Widget for KitProgress {
    fn semantics(&self, _cx: &Cx, node: &mut a11y_tree::Node) {
        node.role = a11y_tree::Role::Progress;
        node.states.set(a11y_tree::States::HIDDEN, !self.visible);
        let name_ref = self.a11y_name.as_ref();
        let name = if !name_ref.is_empty() {
            name_ref
        } else if !self.label.is_empty() {
            self.label.as_str()
        } else {
            "Progress"
        };
        makepad_platform::a11y::set_string(&mut node.name, name);

        let st = self.state();
        if st.indeterminate {
            node.range = None;
            node.states.set(a11y_tree::States::BUSY, true);
            let v = if !self.value_text.is_empty() {
                self.value_text.as_str()
            } else {
                "In progress"
            };
            makepad_platform::a11y::set_string(&mut node.value, v);
        } else {
            node.states.set(a11y_tree::States::BUSY, false);
            let (lo, hi) = st.spec.normalized_bounds();
            let clamped = st.spec.clamp(st.value);
            node.range = Some(a11y_tree::RangeValue {
                now: clamped,
                min: lo,
                max: hi,
                step: 0.0,
            });
            let bucket = st.announced_percent_bucket().unwrap_or(0);
            let v = if !self.value_text.is_empty() {
                self.value_text.clone()
            } else {
                format!("{bucket}%")
            };
            makepad_platform::a11y::set_string(&mut node.value, &v);
        }
    }

    fn is_interactive(&self) -> bool {
        false
    }

    fn handle_event(&mut self, cx: &mut Cx, event: &Event, _scope: &mut Scope) {
        if let Some(ne) = self.next_frame.is_event(event) {
            let st = self.state();
            if !st.needs_continuous_redraw(self.visible) {
                self.next_frame = NextFrame::default();
                self.last_frame_time = None;
                return;
            }
            let dt = match self.last_frame_time {
                Some(prev) if ne.time > prev => (ne.time - prev).clamp(0.001, 0.05),
                _ => 1.0 / 60.0,
            };
            self.last_frame_time = Some(ne.time);
            let mut next = st;
            next.advance_phase(dt);
            self.phase = next.phase;
            self.area.redraw(cx);
            self.next_frame = cx.new_next_frame();
        }
    }

    fn draw_walk(&mut self, cx: &mut Cx2d, _scope: &mut Scope, walk: Walk) -> DrawStep {
        if !self.visible {
            self.next_frame = NextFrame::default();
            self.last_frame_time = None;
            return DrawStep::done();
        }

        let st = self.state();
        let (s0, s1) = st.bar_segment();
        self.draw_track.seg_start = s0 as f32;
        self.draw_track.seg_end = s1 as f32;

        cx.begin_turtle(walk, self.layout);

        let show_header = !self.label.is_empty() || self.show_value || !self.value_text.is_empty();
        if show_header {
            cx.begin_turtle(
                Walk::fill_fit(),
                Layout {
                    flow: Flow::right(),
                    align: Align { x: 0.0, y: 0.5 },
                    spacing: 8.0,
                    clip_x: false,
                    clip_y: false,
                    ..Default::default()
                },
            );
            let display_val = if !self.value_text.is_empty() {
                Some(self.value_text.clone())
            } else if self.show_value {
                Some(match st.percent_rounded() {
                    Some(pct) => format!("{pct}%"),
                    None => "Loading…".to_owned(),
                })
            } else {
                None
            };
            let deferred = cx.defer_walk_turtle(Walk::fill_fit());
            if let Some(vt) = display_val {
                self.draw_value
                    .draw_walk(cx, Walk::fit(), Align::default(), &vt);
            }
            let label_box = deferred.map_or(Walk::fit(), |mut dw| dw.resolve(cx));
            cx.begin_turtle(
                Walk {
                    height: Size::fit(),
                    ..label_box
                },
                Layout {
                    flow: Flow::right(),
                    align: Align { x: 0.0, y: 0.5 },
                    clip_x: false,
                    clip_y: false,
                    ..Default::default()
                },
            );
            if !self.label.is_empty() {
                self.draw_label
                    .draw_walk(cx, Walk::fit(), Align::default(), &self.label);
            }
            cx.end_turtle();
            cx.end_turtle();
        }

        self.draw_track.draw_walk(
            cx,
            Walk {
                width: Size::fill(),
                height: Size::Fixed(MD.track_height_px as f64),
                ..Default::default()
            },
        );

        cx.end_turtle_with_area(&mut self.area);

        if st.needs_continuous_redraw(self.visible) {
            self.next_frame = cx.new_next_frame();
        } else {
            self.next_frame = NextFrame::default();
            self.last_frame_time = None;
        }
        DrawStep::done()
    }
}

impl KitProgressRef {
    pub fn state(&self) -> Option<ProgressState> {
        self.borrow().map(|p| p.state())
    }

    pub fn value(&self) -> Option<f64> {
        self.borrow().and_then(|p| p.value())
    }

    pub fn ratio(&self) -> Option<f64> {
        self.borrow().and_then(|p| p.ratio())
    }

    pub fn is_indeterminate(&self) -> bool {
        self.borrow().is_some_and(|p| p.is_indeterminate())
    }

    pub fn is_reduced_motion(&self) -> bool {
        self.borrow().is_some_and(|p| p.is_reduced_motion())
    }

    pub fn is_complete(&self) -> bool {
        self.borrow().is_some_and(|p| p.is_complete())
    }

    pub fn set_value(&self, cx: &mut Cx, value: f64) {
        if let Some(mut p) = self.borrow_mut() {
            p.set_value(cx, value);
        }
    }

    pub fn set_bounds(&self, cx: &mut Cx, min: f64, max: f64) {
        if let Some(mut p) = self.borrow_mut() {
            p.set_bounds(cx, min, max);
        }
    }

    pub fn set_indeterminate(&self, cx: &mut Cx, indeterminate: bool) {
        if let Some(mut p) = self.borrow_mut() {
            p.set_indeterminate(cx, indeterminate);
        }
    }

    pub fn set_reduced_motion(&self, cx: &mut Cx, reduced_motion: bool) {
        if let Some(mut p) = self.borrow_mut() {
            p.set_reduced_motion(cx, reduced_motion);
        }
    }
}
