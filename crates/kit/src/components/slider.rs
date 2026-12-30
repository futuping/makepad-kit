//! Quantized continuous slider (`K-017 KitSlider`) aligned with `shadcn/ui` `base-nova`
//! (`4px` rounded-full track, `bg-primary` active fill, `12×12` `border-ring` white thumb
//! with `3px` hover / `:focus-visible` / active ring, `thumbAlignment="edge"`), emitting
//! deduplicated `Preview(f64)` updates during drag, at most **one** `Committed(f64)` on
//! release, and restoring the initial value on `Escape` or pointer capture loss.
use crate::{
    makepad_widgets::{makepad_draw::nav::NavRole, *},
    navigation,
};
pub use makepad_kit_model::{
    f64_to_fixed, format_fixed_decimal, SliderMetrics, SliderSpec, SliderTransaction,
};

const SL: SliderMetrics = SliderMetrics::DEFAULT;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum KitSliderAction {
    #[default]
    None,
    /// Emitted during pointer drag when the quantized preview value changes (does NOT commit).
    Preview(f64),
    /// Emitted once on pointer release, keyboard step, or assistive value change.
    Committed(f64),
    /// Emitted when an active drag is aborted via `Escape` or capture loss, returning to `origin`.
    Cancelled(f64),
}

script_mod! {
    use mod.prelude.widgets_internal.*
    use mod.widgets.*
    let p = mod.kit.palette

    mod.kit.DrawKitSliderBase = #(DrawKitSlider::script_component(vm))
    set_type_default() do #(DrawKitSlider::script_shader(vm)){
        ..mod.draw.DrawQuad
    }

    mod.kit.KitSliderBase = #(KitSlider::register_widget(vm))
    mod.kit.KitSlider = set_type_default() do mod.kit.KitSliderBase{
        width: Fill
        height: #(SL.control_height_px as f64)
        clip_x: false
        clip_y: false
        enabled: true
        invalid: false
        controlled: false
        reduced_motion: false
        min: 0.0
        max: 100.0
        step: 1.0
        value: 50.0

        draw_slider +: {
            track_bg: uniform(p.secondary)
            fill_bg: uniform(p.primary)
            thumb_bg: uniform(#FFFF)
            thumb_stroke: uniform(p.ring)
            halo_color: uniform(p.halo)
            invalid_stroke: uniform(p.invalid_stroke)
            invalid_halo: uniform(p.destructive_ring)

            vertex: fn() {
                self.vertex_pos = self.clip_and_transform_vertex(
                    self.rect_pos - vec2(4.0, 4.0),
                    self.rect_size + vec2(8.0, 8.0)
                )
            }

            pixel: fn() {
                let q = self.pos * (self.rect_size + vec2(8.0, 8.0)) - vec2(4.0, 4.0)
                let dpi = max(self.draw_pass.dpi_factor, 0.001)
                let derivative = 1.0 / max(length(dFdx(q)), 0.001)
                let aa = if abs(derivative - dpi) < 0.001 { dpi } else { derivative }

                let w = max(self.rect_size.x, 0.0)
                let h = max(self.rect_size.y, 1.0)
                let cy = h * 0.5
                let track_h = 4.0
                let track_r = 2.0
                let thumb_r = 6.0

                // 1. 4px rounded-full background track [0 .. w]
                let track_half = vec2(max(w * 0.5 - track_r, 0.0), max(track_h * 0.5 - track_r, 0.0))
                let d_track_box = abs(q - vec2(w * 0.5, cy)) - track_half
                let dist_track = length(max(d_track_box, vec2(0.0))) + min(max(d_track_box.x, d_track_box.y), 0.0) - track_r
                let track_cov = clamp(0.5 - dist_track * aa, 0.0, 1.0) * step(0.5, w)

                // 2. Active filled indicator [0 .. cx_thumb], clipped inside the rounded track
                let eff_r = min(thumb_r, w * 0.5)
                let travel = max(w - 2.0 * eff_r, 0.0)
                let cx_thumb = eff_r + clamp(self.ratio, 0.0, 1.0) * travel
                let fill_cov = track_cov * clamp(0.5 - (q.x - cx_thumb) * aa, 0.0, 1.0)
                let track_col = mix(self.track_bg, self.fill_bg, clamp(fill_cov / max(track_cov, 0.0001), 0.0, 1.0))
                let track_layer = Pal.premul(track_col) * track_cov

                // 3. 12x12 white circular thumb with 1px border-ring and 3px outer ring
                let dist_thumb = length(q - vec2(cx_thumb, cy)) - eff_r
                let thumb_out = clamp(0.5 - dist_thumb * aa, 0.0, 1.0) * step(0.5, w)
                let thumb_in = clamp(0.5 - (dist_thumb + 1.0) * aa, 0.0, 1.0) * step(0.5, w)
                let halo_cov = (clamp(0.5 - (dist_thumb - 3.0) * aa, 0.0, 1.0) - thumb_out) * step(0.5, w)

                let border_col = mix(self.thumb_stroke, self.invalid_stroke, self.invalid)
                let ring_col = mix(self.halo_color, self.invalid_halo, self.invalid)
                let show_ring = max(self.ring_active, self.invalid) * (1.0 - self.disabled)

                let halo_layer = Pal.premul(ring_col) * halo_cov * show_ring
                let under_thumb = halo_layer + track_layer * (1.0 - halo_layer.a)
                let thumb_layer = Pal.premul(self.thumb_bg) * thumb_in
                    + Pal.premul(border_col) * (thumb_out - thumb_in)
                let combined = thumb_layer + under_thumb * (1.0 - thumb_layer.a)
                return combined * (1.0 - 0.5 * self.disabled)
            }
        }
    }
}

#[derive(Script, ScriptHook)]
#[repr(C)]
pub struct DrawKitSlider {
    #[deref]
    draw_super: DrawQuad,
    #[live]
    ratio: f32,
    #[live]
    ring_active: f32,
    #[live]
    disabled: f32,
    #[live]
    invalid: f32,
}

#[derive(Script, Widget)]
pub struct KitSlider {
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
    draw_slider: DrawKitSlider,

    #[live(true)]
    #[visible]
    pub visible: bool,
    #[live(true)]
    pub enabled: bool,
    #[live(false)]
    pub invalid: bool,
    #[live(false)]
    pub controlled: bool,
    #[live(false)]
    pub reduced_motion: bool,
    #[live(0.0)]
    pub min: f64,
    #[live(100.0)]
    pub max: f64,
    #[live(1.0)]
    pub step: f64,
    #[live(50.0)]
    pub value: f64,
    #[live]
    pub a11y_name: ArcStringMut,

    #[rust]
    seeded: bool,
    #[rust]
    runtime_visible: bool,
    #[rust]
    runtime_enabled: bool,
    #[rust]
    runtime_invalid: bool,
    #[rust]
    runtime_controlled: bool,
    #[rust]
    runtime_reduced_motion: bool,
    #[rust]
    runtime_spec: SliderSpec,
    #[rust]
    tx: Option<SliderTransaction>,
    #[rust]
    hovered: bool,
    #[rust]
    pointer_focus_pending: bool,
    #[rust]
    focus_visible: bool,
}

impl ScriptHook for KitSlider {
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
            self.runtime_visible = self.visible;
            self.runtime_enabled = self.enabled;
            self.runtime_invalid = self.invalid;
            self.runtime_controlled = self.controlled;
            self.runtime_reduced_motion = self.reduced_motion;
            self.runtime_spec = self.dsl_spec();
            self.tx = Some(SliderTransaction::new(self.runtime_spec, self.value));
        } else if is_reload {
            self.visible = self.runtime_visible;
            self.enabled = self.runtime_enabled;
            self.invalid = self.runtime_invalid;
            self.controlled = self.runtime_controlled;
            self.reduced_motion = self.runtime_reduced_motion;
            self.min = self.runtime_spec.min;
            self.max = self.runtime_spec.max;
            self.step = self.runtime_spec.step;
            if let Some(tx) = &self.tx {
                self.value = tx.committed();
            }
        } else {
            self.runtime_visible = self.visible;
            self.runtime_enabled = self.enabled;
            self.runtime_invalid = self.invalid;
            self.runtime_controlled = self.controlled;
            self.runtime_reduced_motion = self.reduced_motion;
            self.runtime_spec = self.dsl_spec();
            self.tx = Some(SliderTransaction::new(self.runtime_spec, self.value));
        }
        self.seeded = true;
    }
}

impl KitSlider {
    fn dsl_spec(&self) -> SliderSpec {
        SliderSpec {
            min: self.min,
            max: self.max,
            step: self.step,
        }
    }

    fn tx_mut(&mut self) -> &mut SliderTransaction {
        let spec = self.runtime_spec;
        let val = self.value;
        self.tx
            .get_or_insert_with(|| SliderTransaction::new(spec, val))
    }

    pub fn spec(&self) -> SliderSpec {
        self.runtime_spec
    }

    pub fn committed_value(&self) -> f64 {
        self.tx
            .map_or_else(|| self.runtime_spec.quantize(self.value), |t| t.committed())
    }

    pub fn display_value(&self) -> f64 {
        self.tx.map_or_else(
            || self.runtime_spec.quantize(self.value),
            |t| t.display_value(),
        )
    }

    pub fn ratio(&self) -> f64 {
        self.runtime_spec.ratio_for(self.display_value())
    }

    pub fn is_dragging(&self) -> bool {
        self.tx.is_some_and(|t| t.is_dragging())
    }

    pub fn formatted_display_value(&self) -> String {
        let spec = self.runtime_spec;
        let scale = spec.scale();
        let val = self.display_value();
        match f64_to_fixed(val, scale) {
            Some(s) => format_fixed_decimal(s, scale),
            None => format!("{val}"),
        }
    }

    /// Echo-free programmatic value update.
    pub fn set_value(&mut self, cx: &mut Cx, value: f64) {
        self.seeded = true;
        let spec = self.runtime_spec;
        self.tx_mut().set_committed_programmatic(spec, value);
        self.value = self.committed_value();
        self.area.redraw(cx);
    }

    pub fn set_range(&mut self, cx: &mut Cx, min: f64, max: f64, step: f64) {
        self.seeded = true;
        self.min = min;
        self.max = max;
        self.step = step;
        self.runtime_spec = self.dsl_spec();
        let spec = self.runtime_spec;
        self.tx_mut().clamp_to_spec(spec);
        self.value = self.committed_value();
        self.area.redraw(cx);
    }

    pub fn enabled(&self) -> bool {
        self.enabled
    }

    pub fn set_enabled(&mut self, cx: &mut Cx, enabled: bool) {
        self.runtime_enabled = enabled;
        if self.enabled != enabled {
            self.enabled = enabled;
            if !enabled {
                let _ = self.abort_drag_internal(cx);
                if self.hovered {
                    self.hovered = false;
                    cx.set_cursor(MouseCursor::Default);
                }
                if !self.area.is_empty() && cx.has_key_focus(self.area) {
                    cx.set_key_focus(Area::Empty);
                }
            }
            self.area.redraw(cx);
        }
    }

    pub fn invalid(&self) -> bool {
        self.invalid
    }

    pub fn set_invalid(&mut self, cx: &mut Cx, invalid: bool) {
        self.runtime_invalid = invalid;
        if self.invalid != invalid {
            self.invalid = invalid;
            self.area.redraw(cx);
        }
    }

    pub fn set_controlled(&mut self, controlled: bool) {
        self.runtime_controlled = controlled;
        self.controlled = controlled;
    }

    pub fn set_reduced_motion(&mut self, reduced_motion: bool) {
        self.runtime_reduced_motion = reduced_motion;
        self.reduced_motion = reduced_motion;
    }

    pub fn focus(&self, cx: &mut Cx) {
        if self.enabled && !self.area.is_empty() {
            cx.set_key_focus_from_user(self.area);
            self.area.redraw(cx);
        }
    }

    pub fn focused(&self, cx: &Cx) -> bool {
        !self.area.is_empty() && cx.has_key_focus(self.area)
    }

    pub fn cancel_active_drag(&mut self, cx: &mut Cx) -> bool {
        self.abort_drag_internal(cx)
    }

    fn abort_drag_internal(&mut self, cx: &mut Cx) -> bool {
        if let Some(origin) = self.tx_mut().cancel_drag() {
            self.value = origin;
            self.area.redraw(cx);
            cx.widget_action(self.uid, KitSliderAction::Cancelled(origin));
            true
        } else {
            false
        }
    }

    fn pointer_value_at(&self, cx: &Cx, abs_x: f64) -> f64 {
        let rect = self.area.rect(cx);
        let local_x = abs_x - rect.pos.x;
        self.runtime_spec
            .value_from_track_x(local_x, rect.size.x, SL.thumb_side_px as f64)
    }

    fn commit_discrete_target(&mut self, cx: &mut Cx, target: f64) {
        let spec = self.runtime_spec;
        let controlled = self.controlled;
        if let Some(q) = self.tx_mut().apply_discrete(spec, target, controlled) {
            if !controlled {
                self.value = q;
            }
            self.area.redraw(cx);
            cx.widget_action(self.uid, KitSliderAction::Committed(q));
        }
    }
}

impl Widget for KitSlider {
    fn semantics(&self, _cx: &Cx, node: &mut a11y_tree::Node) {
        let spec = self.runtime_spec;
        let (lo, hi) = spec.normalized_bounds();
        let now = self.display_value();
        node.role = a11y_tree::Role::Slider;
        node.name.clear();
        let explicit = self.a11y_name.as_ref();
        node.name.push_str(if explicit.is_empty() {
            "Slider"
        } else {
            explicit
        });
        node.value = self.formatted_display_value();
        node.range = Some(a11y_tree::RangeValue {
            min: lo,
            max: hi,
            now,
            step: spec.normalized_step(),
        });
        node.states = a11y_tree::States::empty();
        node.states.set(a11y_tree::States::FOCUSABLE, self.enabled);
        node.states.set(a11y_tree::States::DISABLED, !self.enabled);
        node.states.set(a11y_tree::States::INVALID, self.invalid);
        node.states.insert(a11y_tree::States::HORIZONTAL);
        node.actions = if self.enabled {
            a11y_tree::Actions::FOCUS
                | a11y_tree::Actions::INCREMENT
                | a11y_tree::Actions::DECREMENT
                | a11y_tree::Actions::SET_VALUE
        } else {
            a11y_tree::Actions::empty()
        };
    }

    fn handle_action(
        &mut self,
        cx: &mut Cx,
        action: &a11y_tree::ActionRequest,
        _scope: &mut Scope,
    ) -> a11y_tree::ActionResult {
        use a11y_tree::{ActionArg, ActionResult, Actions as A};
        if !self.enabled {
            return ActionResult::Disabled;
        }
        match action.action {
            A::FOCUS => {
                navigation::set_keyboard_modality(cx, true);
                self.pointer_focus_pending = false;
                self.focus_visible = true;
                self.focus(cx);
                ActionResult::Handled
            }
            A::INCREMENT => {
                let target = self.runtime_spec.step_value(self.committed_value(), 1);
                self.commit_discrete_target(cx, target);
                ActionResult::Handled
            }
            A::DECREMENT => {
                let target = self.runtime_spec.step_value(self.committed_value(), -1);
                self.commit_discrete_target(cx, target);
                ActionResult::Handled
            }
            A::SET_VALUE => {
                let num = match &action.arg {
                    ActionArg::Number(v) if v.is_finite() => Some(*v),
                    ActionArg::Text(s) => s.trim().parse::<f64>().ok().filter(|v| v.is_finite()),
                    _ => None,
                };
                if let Some(v) = num {
                    self.commit_discrete_target(cx, v);
                    ActionResult::Handled
                } else {
                    ActionResult::Unhandled
                }
            }
            _ => ActionResult::Unhandled,
        }
    }

    fn handle_event(&mut self, cx: &mut Cx, event: &Event, _scope: &mut Scope) {
        if !self.visible {
            let _ = self.abort_drag_internal(cx);
            return;
        }
        if let Event::KeyFocus(kf) = event {
            if !self.area.is_empty() && kf.focus == self.area {
                let from_pointer = std::mem::take(&mut self.pointer_focus_pending);
                self.focus_visible = !from_pointer && navigation::is_keyboard_modality(cx);
                self.area.redraw(cx);
            } else if !self.area.is_empty() && kf.prev == self.area {
                self.pointer_focus_pending = false;
                self.focus_visible = false;
                if self.is_dragging() {
                    let _ = self.abort_drag_internal(cx);
                }
                self.area.redraw(cx);
            }
        }
        if !self.enabled {
            let _ = self.abort_drag_internal(cx);
            return;
        }

        if matches!(event, Event::FingerCancel(_)) && self.is_dragging() {
            let _ = self.abort_drag_internal(cx);
            return;
        }

        // Escape cancels an active drag immediately (even if pointer moved elsewhere).
        if self.is_dragging() {
            if let Event::KeyDown(KeyEvent {
                key_code: KeyCode::Escape,
                is_repeat: false,
                ..
            }) = event
            {
                let _ = self.abort_drag_internal(cx);
                return;
            }
        }

        if self.focused(cx) && !self.is_dragging() {
            if let Event::KeyDown(ke) = event {
                let spec = self.runtime_spec;
                let (lo, hi) = spec.normalized_bounds();
                let cur = self.committed_value();
                let target = match ke.key_code {
                    KeyCode::ArrowRight | KeyCode::ArrowUp => Some(spec.step_value(cur, 1)),
                    KeyCode::ArrowLeft | KeyCode::ArrowDown => Some(spec.step_value(cur, -1)),
                    KeyCode::PageUp => Some(spec.step_value(cur, 10)),
                    KeyCode::PageDown => Some(spec.step_value(cur, -10)),
                    KeyCode::Home => Some(lo),
                    KeyCode::End => Some(hi),
                    _ => None,
                };
                if let Some(next_v) = target {
                    navigation::set_keyboard_modality(cx, true);
                    self.focus_visible = true;
                    self.commit_discrete_target(cx, next_v);
                    return;
                }
            }
        }

        match event.hits(cx, self.area) {
            Hit::FingerHoverIn(_) | Hit::FingerHoverOver(_) => {
                if !self.hovered {
                    self.hovered = true;
                    cx.set_cursor(MouseCursor::Hand);
                    self.area.redraw(cx);
                }
            }
            Hit::FingerHoverOut(_) => {
                if self.hovered {
                    self.hovered = false;
                    cx.set_cursor(MouseCursor::Default);
                    self.area.redraw(cx);
                }
            }
            Hit::FingerDown(fe) if fe.is_primary_hit() => {
                cx.claim_finger_drag(fe.digit_id);
                navigation::set_keyboard_modality(cx, false);
                self.pointer_focus_pending = true;
                self.focus_visible = false;
                cx.set_key_focus_from_user(self.area);
                let pval = self.pointer_value_at(cx, fe.abs.x);
                let spec = self.runtime_spec;
                let preview = self.tx_mut().begin_drag(spec, pval);
                self.area.redraw(cx);
                if let Some(v) = preview {
                    cx.widget_action(self.uid, KitSliderAction::Preview(v));
                }
            }
            Hit::FingerMove(fe) if self.is_dragging() => {
                let pval = self.pointer_value_at(cx, fe.abs.x);
                let spec = self.runtime_spec;
                if let Some(v) = self.tx_mut().update_drag(spec, pval) {
                    self.area.redraw(cx);
                    cx.widget_action(self.uid, KitSliderAction::Preview(v));
                }
                return;
            }
            Hit::FingerUp(fe) if fe.is_primary_hit() && self.is_dragging() => {
                if fe.cancelled {
                    let _ = self.abort_drag_internal(cx);
                } else {
                    let pval = self.pointer_value_at(cx, fe.abs.x);
                    let spec = self.runtime_spec;
                    let _ = self.tx_mut().update_drag(spec, pval);
                    let controlled = self.controlled;
                    let committed = self.tx_mut().end_drag(controlled);
                    if let Some(v) = committed {
                        if !controlled {
                            self.value = v;
                        }
                        self.area.redraw(cx);
                        cx.widget_action(self.uid, KitSliderAction::Committed(v));
                    } else {
                        self.area.redraw(cx);
                    }
                }
                return;
            }
            _ => {}
        }

        // Headless test fallback when `root.handle_event` is invoked directly without `Cx::call_event_handler`.
        if self.is_dragging() && cx.fingers.is_area_captured(self.area) {
            match event {
                Event::MouseMove(mm) => {
                    let pval = self.pointer_value_at(cx, mm.abs.x);
                    let spec = self.runtime_spec;
                    if let Some(v) = self.tx_mut().update_drag(spec, pval) {
                        self.area.redraw(cx);
                        cx.widget_action(self.uid, KitSliderAction::Preview(v));
                    }
                }
                Event::MouseUp(mu) if mu.button.is_primary() => {
                    let pval = self.pointer_value_at(cx, mu.abs.x);
                    let spec = self.runtime_spec;
                    let _ = self.tx_mut().update_drag(spec, pval);
                    let controlled = self.controlled;
                    let committed = self.tx_mut().end_drag(controlled);
                    if let Some(v) = committed {
                        if !controlled {
                            self.value = v;
                        }
                        self.area.redraw(cx);
                        cx.widget_action(self.uid, KitSliderAction::Committed(v));
                    } else {
                        self.area.redraw(cx);
                    }
                }
                _ => {}
            }
        }
    }

    fn draw_walk(&mut self, cx: &mut Cx2d, _scope: &mut Scope, walk: Walk) -> DrawStep {
        if !self.visible {
            return DrawStep::done();
        }
        self.seeded = true;
        let focused = self.focused(cx.cx.cx);
        let ring_on =
            self.enabled && (self.hovered || self.is_dragging() || (focused && self.focus_visible));
        self.draw_slider.ratio = self.ratio() as f32;
        self.draw_slider.ring_active = if ring_on { 1.0 } else { 0.0 };
        self.draw_slider.disabled = if self.enabled { 0.0 } else { 1.0 };
        self.draw_slider.invalid = if self.invalid { 1.0 } else { 0.0 };

        self.draw_slider.draw_walk(cx, walk);
        self.area = self.draw_slider.area();
        if self.enabled {
            cx.add_nav_stop(self.area, NavRole::Slider, Inset::default());
        }
        DrawStep::done()
    }

    fn set_disabled(&mut self, cx: &mut Cx, disabled: bool) {
        self.set_enabled(cx, !disabled);
    }

    fn disabled(&self, _cx: &Cx) -> bool {
        !self.enabled
    }
}

impl KitSliderRef {
    pub fn preview(&self, actions: &Actions) -> Option<f64> {
        let uid = self.widget_uid();
        let mut last = None;
        for action in actions.filter_widget_actions_cast::<KitSliderAction>(uid) {
            if let KitSliderAction::Preview(v) = action {
                last = Some(v);
            }
        }
        last
    }

    pub fn committed(&self, actions: &Actions) -> Option<f64> {
        let uid = self.widget_uid();
        for action in actions.filter_widget_actions_cast::<KitSliderAction>(uid) {
            if let KitSliderAction::Committed(v) = action {
                return Some(v);
            }
        }
        None
    }

    pub fn cancelled(&self, actions: &Actions) -> Option<f64> {
        let uid = self.widget_uid();
        for action in actions.filter_widget_actions_cast::<KitSliderAction>(uid) {
            if let KitSliderAction::Cancelled(v) = action {
                return Some(v);
            }
        }
        None
    }

    pub fn value(&self) -> f64 {
        self.borrow()
            .map(|inner| inner.committed_value())
            .unwrap_or(0.0)
    }

    pub fn display_value(&self) -> f64 {
        self.borrow()
            .map(|inner| inner.display_value())
            .unwrap_or(0.0)
    }

    pub fn ratio(&self) -> f64 {
        self.borrow().map(|inner| inner.ratio()).unwrap_or(0.0)
    }

    pub fn is_dragging(&self) -> bool {
        self.borrow().is_some_and(|inner| inner.is_dragging())
    }

    pub fn set_value(&self, cx: &mut Cx, value: f64) {
        if let Some(mut inner) = self.borrow_mut() {
            inner.set_value(cx, value);
        }
    }

    pub fn set_range(&self, cx: &mut Cx, min: f64, max: f64, step: f64) {
        if let Some(mut inner) = self.borrow_mut() {
            inner.set_range(cx, min, max, step);
        }
    }

    pub fn cancel_active_drag(&self, cx: &mut Cx) -> bool {
        self.borrow_mut()
            .is_some_and(|mut inner| inner.cancel_active_drag(cx))
    }

    pub fn enabled(&self) -> bool {
        self.borrow().is_some_and(|inner| inner.enabled())
    }

    pub fn set_enabled(&self, cx: &mut Cx, enabled: bool) {
        if let Some(mut inner) = self.borrow_mut() {
            inner.set_enabled(cx, enabled);
        }
    }

    pub fn invalid(&self) -> bool {
        self.borrow().is_some_and(|inner| inner.invalid())
    }

    pub fn set_invalid(&self, cx: &mut Cx, invalid: bool) {
        if let Some(mut inner) = self.borrow_mut() {
            inner.set_invalid(cx, invalid);
        }
    }

    pub fn set_controlled(&self, controlled: bool) {
        if let Some(mut inner) = self.borrow_mut() {
            inner.set_controlled(controlled);
        }
    }

    pub fn set_reduced_motion(&self, reduced_motion: bool) {
        if let Some(mut inner) = self.borrow_mut() {
            inner.set_reduced_motion(reduced_motion);
        }
    }

    pub fn focus(&self, cx: &mut Cx) {
        if let Some(inner) = self.borrow() {
            inner.focus(cx);
        }
    }

    pub fn focused(&self, cx: &Cx) -> bool {
        self.borrow().is_some_and(|inner| inner.focused(cx))
    }
}
