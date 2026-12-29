//! Fixed-point decimal number input (`K-015 KitNumberInput`) separating editable
//! `draft: String` from committed `Option<f64>`, with `−`/`+` stepper buttons,
//! `ArrowUp`/`ArrowDown` stepping (`0.1` × 10 = exact `"1"`), partial draft freedom
//! (`""`, `"-"`, `"0."`), min/max/finite validation, wheel-scroll immunity, and
//! controlled rejection rollback.
use crate::{
    components::text_input::{
        DrawKitInputChrome, KitTextInput, KitTextInputRef, KitTextInputStepAction,
        KitTextInputWidgetRefExt,
    },
    makepad_widgets::{text_input::ReplaceRangeError, *},
    navigation,
};
pub use makepad_kit_model::{
    format_fixed_decimal, NumberCommitOutcome, NumberDraftStatus, NumberInputError,
    NumberInputMetrics, NumberInputSpec, NumberInputState,
};

const MD: NumberInputMetrics = NumberInputMetrics::DEFAULT;

#[derive(Clone, Debug, Default, PartialEq)]
pub enum KitNumberInputAction {
    #[default]
    None,
    /// Immediate raw draft text update (does NOT mutate committed value).
    DraftChanged(String),
    /// Emitted once when a valid numeric value (or `None` when `allow_empty: true`) is committed
    /// via stepper, arrow key, `Enter`, or blur (or requested in `controlled: true` mode).
    Committed(Option<f64>),
    /// Emitted when `Enter` or blur attempts to commit an incomplete, non-finite, or out-of-range draft.
    Rejected(NumberInputError),
}

script_mod! {
    use mod.prelude.widgets_internal.*
    use mod.widgets.*
    let p = mod.kit.palette

    mod.kit.KitNumberInputBase = #(KitNumberInput::register_widget(vm))
    mod.kit.KitNumberInput = set_type_default() do mod.kit.KitNumberInputBase{
        width: Fill
        height: #(MD.height_px as f64)
        flow: Right
        align: Align{ x: 0.0, y: 0.5 }
        padding: Inset{
            left: 0.0
            right: #(MD.padding_right_px as f64)
            top: 0.0
            bottom: 0.0
        }
        spacing: #(MD.stepper_gap_px as f64)
        clip_x: false
        clip_y: false
        enabled: true
        invalid: false
        required: false
        is_read_only: false
        controlled: false
        allow_empty: false
        has_min: false
        min: 0.0
        has_max: false
        max: 100.0
        step: 1.0
        value: 0.0
        empty_text: "0"

        input: mod.kit.KitTextInput{
            width: Fill
            height: Fill
            inner +: {
                padding: Inset{
                    left: #(MD.padding_left_px as f64 + 1.0)
                    right: 4.0
                    top: 0.0
                    bottom: 0.0
                }
            }
            draw_chrome +: {
                fill_color: uniform(#0000)
                fill_disabled: uniform(#0000)
                stroke_color: uniform(#0000)
                stroke_focus: uniform(#0000)
                halo_color: uniform(#0000)
                invalid_stroke: uniform(#0000)
                invalid_focus: uniform(#0000)
                invalid_halo: uniform(#0000)
            }
        }

        dec_btn: mod.kit.KitIconButtonGhost{
            width: #(MD.stepper_side_px as f64)
            height: #(MD.stepper_side_px as f64)
            a11y_name: "Decrease value"
            icon_walk: Walk{
                width: #(MD.stepper_icon_px as f64)
                height: #(MD.stepper_icon_px as f64)
            }
            draw_bg +: {
                border_radius: #(MD.stepper_radius_px as f64)
            }
            draw_icon +: {
                svg: mod.kit.icons.minus
                color: p.muted
                color_hover: p.foreground
                color_down: p.foreground
                color_focus: p.foreground
            }
        }

        inc_btn: mod.kit.KitIconButtonGhost{
            width: #(MD.stepper_side_px as f64)
            height: #(MD.stepper_side_px as f64)
            a11y_name: "Increase value"
            icon_walk: Walk{
                width: #(MD.stepper_icon_px as f64)
                height: #(MD.stepper_icon_px as f64)
            }
            draw_bg +: {
                border_radius: #(MD.stepper_radius_px as f64)
            }
            draw_icon +: {
                svg: mod.kit.icons.plus
                color: p.muted
                color_hover: p.foreground
                color_down: p.foreground
                color_focus: p.foreground
            }
        }

        draw_chrome +: {
            border_radius: #(MD.radius_px as f64)
            fill_color: uniform(p.input_bg)
            fill_disabled: uniform(p.input_disabled_bg)
            stroke_color: uniform(p.input_stroke)
            stroke_focus: uniform(p.ring)
            halo_color: uniform(p.halo)
            invalid_stroke: uniform(p.invalid_stroke)
            invalid_focus: uniform(p.destructive_ink)
            invalid_halo: uniform(p.destructive_ring)

            vertex: fn() {
                self.vertex_pos = self.clip_and_transform_vertex(
                    self.rect_pos - vec2(3.0, 3.0),
                    self.rect_size + vec2(6.0, 6.0)
                )
            }

            pixel: fn() {
                let q = self.pos * (self.rect_size + vec2(6.0, 6.0)) - vec2(3.0, 3.0)
                let dpi = max(self.draw_pass.dpi_factor, 0.001)
                let origin = self.rect_pos + self.draw_list.view_shift
                let lo = floor(origin * dpi + vec2(0.5)) / dpi - origin
                let hi = floor((origin + self.rect_size) * dpi + vec2(0.5)) / dpi - origin
                let d = abs(q - (lo + hi) * 0.5) - (hi - lo) * 0.5 + vec2(self.border_radius)

                let arc = max(d, vec2(0.0))
                let dist = length(arc) + min(max(d.x, d.y), 0.0) - self.border_radius
                let inv = 0.5 / max(length(arc), 0.0001)
                let round_part = step(0.0001, min(d.x, d.y))
                let out_dist = dist - dist * dist * inv * round_part
                let in_dist = dist + 1.0 - (dist + 1.0) * (dist + 1.0) * inv * round_part
                let derivative = 1.0 / max(length(dFdx(q)), 0.001)
                let aa = if abs(derivative - dpi) < 0.001 { dpi } else { derivative }

                let outside = clamp(0.5 - out_dist * aa, 0.0, 1.0)
                let inside = clamp(0.5 - in_dist * aa, 0.0, 1.0)
                let halo = clamp(0.5 - (dist - 3.0) * aa, 0.0, 1.0) - outside

                let base_fill = mix(self.fill_color, self.fill_disabled, self.disabled)
                let normal_border = mix(self.stroke_color, self.stroke_focus, self.focus)
                let err_border = mix(self.invalid_stroke, self.invalid_focus, self.focus)
                let border = mix(normal_border, err_border, self.invalid)
                let ring = mix(self.halo_color, self.invalid_halo, self.invalid)
                let show_ring = max(self.focus, self.invalid * (1.0 - self.disabled))

                let layers = Pal.premul(base_fill) * inside
                    + Pal.premul(border) * (outside - inside)
                    + Pal.premul(ring) * halo * show_ring
                return layers * (1.0 - 0.5 * self.disabled)
            }
        }
    }
}

#[derive(Script, WidgetRef, WidgetSet, WidgetRegister)]
pub struct KitNumberInput {
    #[uid]
    uid: WidgetUid,
    #[source]
    source: ScriptObjectRef,
    #[walk]
    walk: Walk,
    #[layout]
    layout: Layout,
    #[live]
    draw_chrome: DrawKitInputChrome,

    #[live(true)]
    pub visible: bool,
    #[live(true)]
    pub enabled: bool,
    #[live(false)]
    pub invalid: bool,
    #[live(false)]
    pub required: bool,
    #[live(false)]
    pub is_read_only: bool,
    #[live(false)]
    pub controlled: bool,
    #[live(false)]
    pub allow_empty: bool,
    #[live(false)]
    pub has_min: bool,
    #[live(0.0)]
    pub min: f64,
    #[live(false)]
    pub has_max: bool,
    #[live(100.0)]
    pub max: f64,
    #[live(1.0)]
    pub step: f64,
    #[live(0.0)]
    pub value: f64,
    #[live(false)]
    pub start_empty: bool,
    #[live]
    pub empty_text: String,
    #[live]
    pub a11y_name: ArcStringMut,

    #[live]
    pub input: WidgetRef,
    #[live]
    pub dec_btn: WidgetRef,
    #[live]
    pub inc_btn: WidgetRef,

    #[rust]
    seeded: bool,
    #[rust]
    runtime_visible: bool,
    #[rust]
    runtime_enabled: bool,
    #[rust]
    runtime_invalid: bool,
    #[rust]
    runtime_required: bool,
    #[rust]
    runtime_read_only: bool,
    #[rust]
    runtime_controlled: bool,
    #[rust]
    runtime_allow_empty: bool,
    #[rust]
    runtime_spec: NumberInputSpec,
    #[rust]
    state: Option<NumberInputState>,
}

impl WidgetNode for KitNumberInput {
    fn widget_uid(&self) -> WidgetUid {
        self.uid
    }

    fn walk(&mut self, _cx: &mut Cx) -> Walk {
        self.walk
    }

    fn area(&self) -> Area {
        self.draw_chrome.area()
    }

    fn visible(&self) -> bool {
        self.visible
    }

    fn set_visible(&mut self, cx: &mut Cx, visible: bool) {
        self.runtime_visible = visible;
        if self.visible != visible {
            self.visible = visible;
            self.redraw(cx);
        }
    }

    fn redraw(&mut self, cx: &mut Cx) {
        self.draw_chrome.redraw(cx);
        for (_, child) in self.named_slots() {
            child.redraw(cx);
        }
    }

    fn children(&self, visit: &mut dyn FnMut(LiveId, WidgetRef)) {
        for (id, child) in self.named_slots() {
            visit(id, child.clone());
        }
    }

    fn cancel_children_impl(&self, visit: &mut dyn FnMut(LiveId, WidgetRef)) -> bool {
        if !self.visible {
            return false;
        }
        for (id, child) in self.named_slots() {
            visit(id, child.clone());
        }
        true
    }

    fn find_widgets_from_point(&self, cx: &Cx, point: DVec2, found: &mut dyn FnMut(&WidgetRef)) {
        for (_, child) in self.named_slots() {
            child.find_widgets_from_point(cx, point, found);
        }
    }
}

impl ScriptHook for KitNumberInput {
    fn on_after_apply(
        &mut self,
        vm: &mut ScriptVm,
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
            self.runtime_required = self.required;
            self.runtime_read_only = self.is_read_only;
            self.runtime_controlled = self.controlled;
            self.runtime_allow_empty = self.allow_empty;
            self.runtime_spec = self.dsl_spec();
            let initial = if self.start_empty && self.allow_empty {
                None
            } else {
                Some(self.value)
            };
            self.state = Some(NumberInputState::new(self.runtime_spec, initial));
        } else if is_reload {
            self.visible = self.runtime_visible;
            self.enabled = self.runtime_enabled;
            self.invalid = self.runtime_invalid;
            self.required = self.runtime_required;
            self.is_read_only = self.runtime_read_only;
            self.controlled = self.runtime_controlled;
            self.allow_empty = self.runtime_allow_empty;
            if let Some(st) = &mut self.state {
                st.spec = self.runtime_spec;
            }
        } else {
            self.runtime_visible = self.visible;
            self.runtime_enabled = self.enabled;
            self.runtime_invalid = self.invalid;
            self.runtime_required = self.required;
            self.runtime_read_only = self.is_read_only;
            self.runtime_controlled = self.controlled;
            self.runtime_allow_empty = self.allow_empty;
            self.runtime_spec = self.dsl_spec();
            let initial = if self.start_empty && self.allow_empty {
                None
            } else {
                Some(self.value)
            };
            self.state = Some(NumberInputState::new(self.runtime_spec, initial));
        }
        vm.with_cx_mut(|cx| {
            self.sync_slots(cx, !self.seeded && !is_reload);
            self.seeded = true;
        });
    }
}

impl KitNumberInput {
    fn dsl_spec(&self) -> NumberInputSpec {
        NumberInputSpec {
            min: self.has_min.then_some(self.min),
            max: self.has_max.then_some(self.max),
            step: if self.step.is_finite() && self.step > 0.0 {
                self.step
            } else {
                1.0
            },
            precision: None,
            allow_empty: self.allow_empty,
        }
    }

    fn named_slots(&self) -> [(LiveId, &WidgetRef); 3] {
        [
            (live_id!(input), &self.input),
            (live_id!(dec_btn), &self.dec_btn),
            (live_id!(inc_btn), &self.inc_btn),
        ]
    }

    fn state_mut(&mut self) -> &mut NumberInputState {
        let spec = self.runtime_spec;
        let initial = if self.start_empty && self.allow_empty {
            None
        } else {
            Some(self.value)
        };
        self.state
            .get_or_insert_with(|| NumberInputState::new(spec, initial))
    }

    fn state_ref(&self) -> Option<&NumberInputState> {
        self.state.as_ref()
    }

    pub fn effective_invalid(&self) -> bool {
        self.invalid || self.state_ref().and_then(|s| s.last_error()).is_some()
    }

    fn range_for_semantics(&self) -> a11y_tree::RangeValue {
        let spec = self.runtime_spec;
        let (lo, hi) = spec.effective_bounds();
        let now = self.state_ref().and_then(|s| s.committed()).unwrap_or(0.0);
        a11y_tree::RangeValue {
            min: lo.unwrap_or(f64::NEG_INFINITY),
            max: hi.unwrap_or(f64::INFINITY),
            now,
            step: if spec.step.is_finite() && spec.step > 0.0 {
                spec.step
            } else {
                1.0
            },
        }
    }

    fn sync_slots(&mut self, cx: &mut Cx, reset_input_text: bool) {
        let draft = self
            .state_ref()
            .map(|s| s.draft().to_owned())
            .unwrap_or_default();
        let eff_invalid = self.effective_invalid();
        let range = self.range_for_semantics();
        if let Some(mut inp) = self.input.borrow_mut::<KitTextInput>() {
            inp.set_role_override(Some(a11y_tree::Role::SpinButton));
            inp.set_range_override(Some(range));
            inp.empty_text = self.empty_text.clone();
            inp.inner.set_empty_text(cx, self.empty_text.clone());
            let name = if !self.a11y_name.as_ref().is_empty() {
                self.a11y_name.as_ref()
            } else {
                "Number"
            };
            inp.a11y_name.set(name);
            if reset_input_text {
                inp.set_text_reset(cx, &draft);
            } else if inp.text() != draft {
                match inp.sync_external_text(cx, &draft) {
                    Ok(()) => {}
                    Err(_) => inp.set_text_reset(cx, &draft),
                }
            }
            inp.set_read_only(cx, self.is_read_only);
            inp.set_required(cx, self.required);
            inp.set_invalid(cx, eff_invalid);
            inp.set_enabled(cx, self.enabled);
        }
        let can_dec = self.enabled
            && !self.is_read_only
            && self.state_ref().is_none_or(|s| s.can_step_down());
        let can_inc =
            self.enabled && !self.is_read_only && self.state_ref().is_none_or(|s| s.can_step_up());
        self.dec_btn.set_disabled(cx, !can_dec);
        self.inc_btn.set_disabled(cx, !can_inc);
    }

    pub fn input(&self) -> KitTextInputRef {
        self.input.as_kit_text_input()
    }

    pub fn value(&self) -> Option<f64> {
        self.state_ref().and_then(|s| s.committed())
    }

    pub fn draft(&self) -> String {
        self.state_ref()
            .map(|s| s.draft().to_owned())
            .unwrap_or_else(|| self.input.text())
    }

    pub fn last_error(&self) -> Option<NumberInputError> {
        self.state_ref().and_then(|s| s.last_error())
    }

    /// Echo-free programmatic write or controlled host update.
    pub fn set_value(&mut self, cx: &mut Cx, value: Option<f64>) {
        self.seeded = true;
        if let Some(v) = value {
            self.value = v;
        }
        self.state_mut().set_value_programmatic(value);
        self.sync_slots(cx, false);
        self.redraw(cx);
    }

    /// Echo-free rollback restoring `draft` to the last committed value (e.g. host rejection or form cancel).
    pub fn revert_draft(&mut self, cx: &mut Cx) {
        self.seeded = true;
        self.state_mut().revert_draft_to_committed();
        self.sync_slots(cx, false);
        self.redraw(cx);
    }

    pub fn set_bounds(&mut self, cx: &mut Cx, min: Option<f64>, max: Option<f64>, step: f64) {
        self.has_min = min.is_some();
        self.min = min.unwrap_or(0.0);
        self.has_max = max.is_some();
        self.max = max.unwrap_or(100.0);
        self.step = if step.is_finite() && step > 0.0 {
            step
        } else {
            1.0
        };
        self.runtime_spec = self.dsl_spec();
        self.state_mut().spec = self.runtime_spec;
        self.sync_slots(cx, false);
        self.redraw(cx);
    }

    pub fn enabled(&self) -> bool {
        self.enabled
    }

    pub fn set_enabled(&mut self, cx: &mut Cx, enabled: bool) {
        self.runtime_enabled = enabled;
        if self.enabled != enabled {
            self.enabled = enabled;
            self.sync_slots(cx, false);
            self.redraw(cx);
        }
    }

    pub fn invalid(&self) -> bool {
        self.effective_invalid()
    }

    pub fn set_invalid(&mut self, cx: &mut Cx, invalid: bool) {
        self.runtime_invalid = invalid;
        if self.invalid != invalid {
            self.invalid = invalid;
            self.sync_slots(cx, false);
            self.redraw(cx);
        }
    }

    pub fn is_read_only(&self) -> bool {
        self.is_read_only
    }

    pub fn set_read_only(&mut self, cx: &mut Cx, read_only: bool) {
        self.runtime_read_only = read_only;
        if self.is_read_only != read_only {
            self.is_read_only = read_only;
            self.sync_slots(cx, false);
            self.redraw(cx);
        }
    }

    pub fn set_controlled(&mut self, controlled: bool) {
        self.runtime_controlled = controlled;
        self.controlled = controlled;
    }

    pub fn focus(&self, cx: &mut Cx) {
        if self.enabled {
            self.input().focus(cx);
        }
    }

    pub fn focused(&self, cx: &Cx) -> bool {
        self.input().focused(cx) || self.has_stepper_focus(cx)
    }

    fn has_stepper_focus(&self, cx: &Cx) -> bool {
        let da = self.dec_btn.area();
        let ia = self.inc_btn.area();
        (!da.is_empty() && cx.has_key_focus(da)) || (!ia.is_empty() && cx.has_key_focus(ia))
    }

    pub fn step_by(&mut self, cx: &mut Cx, delta_steps: i64) -> Option<f64> {
        if !self.enabled || self.is_read_only || delta_steps == 0 {
            return None;
        }
        let controlled = self.controlled;
        let next = self.state_mut().step_by(delta_steps, controlled);
        if let Some(v) = next {
            if !controlled {
                self.value = v;
            }
            self.sync_slots(cx, false);
            self.redraw(cx);
            cx.widget_action(self.uid, KitNumberInputAction::Committed(Some(v)));
        } else {
            self.sync_slots(cx, false);
            self.redraw(cx);
        }
        next
    }

    pub fn commit_draft(&mut self, cx: &mut Cx) -> Result<Option<f64>, NumberInputError> {
        if !self.enabled || self.is_read_only {
            return Ok(self.value());
        }
        let controlled = self.controlled;
        let outcome = self.state_mut().commit_draft(controlled);
        match outcome {
            Ok(NumberCommitOutcome::Committed(val)) => {
                if let Some(v) = val {
                    self.value = v;
                }
                self.sync_slots(cx, false);
                self.redraw(cx);
                cx.widget_action(self.uid, KitNumberInputAction::Committed(val));
                Ok(val)
            }
            Ok(NumberCommitOutcome::ControlledIntent(val)) => {
                self.sync_slots(cx, false);
                self.redraw(cx);
                cx.widget_action(self.uid, KitNumberInputAction::Committed(val));
                Ok(val)
            }
            Ok(NumberCommitOutcome::Unchanged(val)) => {
                self.sync_slots(cx, false);
                self.redraw(cx);
                Ok(val)
            }
            Err(err) => {
                self.sync_slots(cx, false);
                self.redraw(cx);
                cx.widget_action(self.uid, KitNumberInputAction::Rejected(err));
                Err(err)
            }
        }
    }
}

impl Widget for KitNumberInput {
    fn is_interactive(&self) -> bool {
        false
    }

    fn handle_event(&mut self, cx: &mut Cx, event: &Event, scope: &mut Scope) {
        if !self.visible || !self.enabled {
            return;
        }

        // Scroll-wheel immunity: never mutate numeric value on mouse wheel / trackpad scroll.
        if matches!(event, Event::Scroll(_)) {
            return;
        }

        if let Event::Actions(actions) = event {
            let input_uid = self.input.widget_uid();
            if let Some(step_act) = actions
                .filter_widget_actions_cast::<KitTextInputStepAction>(input_uid)
                .next()
            {
                let _ = self.step_by(cx, step_act.0);
                return;
            }
        }

        // Keyboard ArrowUp / ArrowDown stepping and Escape draft rollback when focused.
        if self.input().focused(cx) && !self.input().is_composing() {
            if let Event::KeyDown(ke) = event {
                match ke.key_code {
                    KeyCode::ArrowUp
                        if !ke.modifiers.control && !ke.modifiers.logo && !ke.modifiers.alt =>
                    {
                        let mult = if ke.modifiers.shift { 10 } else { 1 };
                        let _ = self.step_by(cx, mult);
                        return;
                    }
                    KeyCode::ArrowDown
                        if !ke.modifiers.control && !ke.modifiers.logo && !ke.modifiers.alt =>
                    {
                        let mult = if ke.modifiers.shift { -10 } else { -1 };
                        let _ = self.step_by(cx, mult);
                        return;
                    }
                    KeyCode::ReturnKey | KeyCode::NumpadEnter if !ke.is_repeat => {
                        let _ = self.commit_draft(cx);
                        return;
                    }
                    KeyCode::Escape if !ke.is_repeat && !cx.has_cancel_owner() => {
                        let dirty_or_err = self.state_ref().is_some_and(|s| {
                            s.last_error().is_some()
                                || s.committed().map(|v| v.to_string()).as_deref()
                                    != Some(s.draft())
                        });
                        if dirty_or_err {
                            self.revert_draft(cx);
                            return;
                        }
                    }
                    _ => {}
                }
            }
        }

        let is_pointer = matches!(
            event,
            Event::MouseDown(_) | Event::MouseUp(_) | Event::TouchUpdate(_)
        );
        let dec_actions = cx.capture_actions(|cx| {
            self.dec_btn.handle_event(cx, event, scope);
        });
        if self.dec_btn.as_button().clicked(&dec_actions) {
            if is_pointer || !navigation::is_keyboard_modality(cx) {
                navigation::set_keyboard_modality(cx, false);
                self.input().focus(cx);
            }
            let _ = self.step_by(cx, -1);
            return;
        }
        let inc_actions = cx.capture_actions(|cx| {
            self.inc_btn.handle_event(cx, event, scope);
        });
        if self.inc_btn.as_button().clicked(&inc_actions) {
            if is_pointer || !navigation::is_keyboard_modality(cx) {
                navigation::set_keyboard_modality(cx, false);
                self.input().focus(cx);
            }
            let _ = self.step_by(cx, 1);
            return;
        }

        let before_draft = self.input.text();
        let was_focused = self.input().focused(cx);
        self.input.handle_event(cx, event, scope);

        let now_draft = self.input.text();
        if now_draft != before_draft {
            let _ = self.state_mut().set_draft(&now_draft);
            self.sync_slots(cx, false);
            self.draw_chrome.redraw(cx);
            cx.widget_action(self.uid, KitNumberInputAction::DraftChanged(now_draft));
        }

        if let Event::KeyFocus(kf) = event {
            let in_area = self
                .input
                .borrow::<KitTextInput>()
                .map(|i| i.inner.area())
                .unwrap_or(Area::Empty);
            let da = self.dec_btn.area();
            let ia = self.inc_btn.area();
            let group_has_focus =
                !kf.focus.is_empty() && (kf.focus == in_area || kf.focus == da || kf.focus == ia);
            let group_had_focus =
                !kf.prev.is_empty() && (kf.prev == in_area || kf.prev == da || kf.prev == ia);
            if group_had_focus && !group_has_focus && !self.is_read_only {
                let _ = self.commit_draft(cx);
            }
            self.draw_chrome.redraw(cx);
        } else if self.input().focused(cx) != was_focused {
            self.draw_chrome.redraw(cx);
        }
    }

    fn draw_walk(&mut self, cx: &mut Cx2d, scope: &mut Scope, walk: Walk) -> DrawStep {
        self.runtime_visible = self.visible;
        if !self.visible {
            return DrawStep::done();
        }
        self.seeded = true;
        self.draw_chrome.focus = if self.input().focused(cx.cx.cx) && self.enabled {
            1.0
        } else {
            0.0
        };
        self.draw_chrome.disabled = if self.enabled { 0.0 } else { 1.0 };
        self.draw_chrome.invalid = if self.effective_invalid() { 1.0 } else { 0.0 };

        let layout = Layout {
            clip_x: false,
            clip_y: false,
            ..self.layout
        };
        self.draw_chrome.begin(cx, walk, layout);
        let mut in_walk = self.input.walk(cx.cx.cx);
        let inner_w = cx.turtle().inner_width();
        if inner_w.is_finite() {
            let reserved = 2.0 * (MD.stepper_side_px as f64 + self.layout.spacing);
            in_walk.width = Size::Fixed((inner_w - reserved).max(24.0));
        }
        let _ = self.input.draw_walk(cx, scope, in_walk);
        let dw = self.dec_btn.walk(cx.cx.cx);
        let _ = self.dec_btn.draw_walk(cx, scope, dw);
        let iw = self.inc_btn.walk(cx.cx.cx);
        let _ = self.inc_btn.draw_walk(cx, scope, iw);
        self.draw_chrome.end(cx);
        DrawStep::done()
    }

    fn text(&self) -> String {
        self.draft()
    }

    fn set_text(&mut self, cx: &mut Cx, v: &str) {
        let _ = self.state_mut().set_draft(v);
        match self.input().sync_external_text(cx, v) {
            Ok(()) => {}
            Err(ReplaceRangeError::Composing | ReplaceRangeError::Rejected) => {}
            Err(_) => self.input().set_text_reset(cx, v),
        }
        self.sync_slots(cx, false);
        self.redraw(cx);
    }

    fn set_disabled(&mut self, cx: &mut Cx, disabled: bool) {
        self.set_enabled(cx, !disabled);
    }

    fn disabled(&self, _cx: &Cx) -> bool {
        !self.enabled
    }
}

impl KitNumberInputRef {
    pub fn input(&self) -> KitTextInputRef {
        self.borrow().map(|inner| inner.input()).unwrap_or_default()
    }

    pub fn draft_changed(&self, actions: &Actions) -> Option<String> {
        let uid = self.borrow()?.uid;
        for action in actions.filter_widget_actions_cast::<KitNumberInputAction>(uid) {
            if let KitNumberInputAction::DraftChanged(draft) = action {
                return Some(draft);
            }
        }
        None
    }

    pub fn committed(&self, actions: &Actions) -> Option<Option<f64>> {
        let uid = self.borrow()?.uid;
        for action in actions.filter_widget_actions_cast::<KitNumberInputAction>(uid) {
            if let KitNumberInputAction::Committed(val) = action {
                return Some(val);
            }
        }
        None
    }

    pub fn rejected(&self, actions: &Actions) -> Option<NumberInputError> {
        let uid = self.borrow()?.uid;
        for action in actions.filter_widget_actions_cast::<KitNumberInputAction>(uid) {
            if let KitNumberInputAction::Rejected(err) = action {
                return Some(err);
            }
        }
        None
    }

    pub fn value(&self) -> Option<f64> {
        self.borrow().and_then(|inner| inner.value())
    }

    pub fn draft(&self) -> String {
        self.borrow().map(|inner| inner.draft()).unwrap_or_default()
    }

    pub fn last_error(&self) -> Option<NumberInputError> {
        self.borrow().and_then(|inner| inner.last_error())
    }

    pub fn set_value(&self, cx: &mut Cx, value: Option<f64>) {
        if let Some(mut inner) = self.borrow_mut() {
            inner.set_value(cx, value);
        }
    }

    pub fn revert_draft(&self, cx: &mut Cx) {
        if let Some(mut inner) = self.borrow_mut() {
            inner.revert_draft(cx);
        }
    }

    pub fn commit_draft(&self, cx: &mut Cx) -> Result<Option<f64>, NumberInputError> {
        if let Some(mut inner) = self.borrow_mut() {
            inner.commit_draft(cx)
        } else {
            Ok(None)
        }
    }

    pub fn step_by(&self, cx: &mut Cx, delta_steps: i64) -> Option<f64> {
        self.borrow_mut()
            .and_then(|mut inner| inner.step_by(cx, delta_steps))
    }

    pub fn set_bounds(&self, cx: &mut Cx, min: Option<f64>, max: Option<f64>, step: f64) {
        if let Some(mut inner) = self.borrow_mut() {
            inner.set_bounds(cx, min, max, step);
        }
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

    pub fn set_read_only(&self, cx: &mut Cx, read_only: bool) {
        if let Some(mut inner) = self.borrow_mut() {
            inner.set_read_only(cx, read_only);
        }
    }

    pub fn set_controlled(&self, controlled: bool) {
        if let Some(mut inner) = self.borrow_mut() {
            inner.set_controlled(controlled);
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
