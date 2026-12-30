//! Tri-state `KitCheckBox` aligned with shadcn/ui Base Checkbox.
//!
//! Supports `Unchecked`, `Checked` and `Mixed` (indeterminate) states with
//! `Role::CheckBox` and `Toggle::{Off, On, Mixed}`, `Space` keyboard toggling,
//! echo-free programmatic rollback (`set_state` / `set_checked`), strict
//! `controlled: true` mode, and disabled Tab filtering via `navigation.rs`.
use crate::makepad_widgets::{check_box::CheckBoxAction, makepad_draw::nav::NavRole, *};
pub use makepad_kit_model::{CheckBoxMetrics, CheckBoxState};

const CB: CheckBoxMetrics = CheckBoxMetrics::DEFAULT;

script_mod! {
    use mod.prelude.widgets_internal.*
    use mod.widgets.*
    let p = mod.kit.palette

    mod.kit.DrawKitCheckBoxBase = #(DrawKitCheckBox::script_component(vm))
    set_type_default() do #(DrawKitCheckBox::script_shader(vm)){
        ..mod.draw.DrawQuad
    }

    mod.kit.KitCheckBoxBase = #(KitCheckBox::register_widget(vm))
    mod.kit.KitCheckBox = set_type_default() do mod.kit.KitCheckBoxBase{
        width: Fit
        height: Fit
        flow: Right
        spacing: #(CB.label_gap_px as f64)
        align: Align{x: 0.0 y: 0.5}
        clip_x: false
        clip_y: false
        enabled: true
        checked: false
        indeterminate: false
        invalid: false
        required: false
        controlled: false

        draw_text +: {
            color_dither: 0.0
            color: p.foreground
            text_style: mod.kit.medium{
                font_size: #(CB.font_px * 0.75)
                line_spacing: 1.0
            }
        }

        draw_box +: {
            border_radius: #(CB.radius_px as f64)
            unchecked_bg: uniform(p.input_bg)
            unchecked_stroke: uniform(p.input_stroke)
            checked_bg: uniform(p.primary)
            mark_color: uniform(p.primary_ink)
            focus_stroke: uniform(p.ring)
            halo_color: uniform(p.halo)
            invalid_stroke: uniform(p.invalid_stroke)
            invalid_halo: uniform(p.destructive_ring)

            sd_segment: fn(pt: vec2, a: vec2, b: vec2) -> float {
                let pa = pt - a
                let ba = b - a
                let h = clamp(dot(pa, ba) / max(dot(ba, ba), 0.0001), 0.0, 1.0)
                return length(pa - ba * h)
            }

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

                let filled = max(self.checked, self.mixed)
                let fill = mix(self.unchecked_bg, self.checked_bg, filled)
                let off_border_base = mix(self.unchecked_stroke, self.focus_stroke, self.focus)
                let off_border = mix(off_border_base, self.invalid_stroke, self.invalid)
                let border = mix(off_border, self.checked_bg, filled)

                let ring = mix(self.halo_color, self.invalid_halo, self.invalid)
                let show_ring = max(self.focus, self.invalid * (1.0 - self.disabled))

                // Scale indicator geometry to rect_size (16x16 default).
                let s = max(min(self.rect_size.x, self.rect_size.y) / 16.0, 0.001)
                let u = q / s
                let d_check = min(
                    self.sd_segment(u, vec2(3.5, 8.15), vec2(6.5, 11.15)),
                    self.sd_segment(u, vec2(6.5, 11.15), vec2(12.6, 4.75))
                ) - 0.88
                let d_mixed = self.sd_segment(u, vec2(4.1, 8.0), vec2(11.9, 8.0)) - 0.88
                let check_cov = clamp(0.5 - d_check * s * aa, 0.0, 1.0) * self.checked
                let mixed_cov = clamp(0.5 - d_mixed * s * aa, 0.0, 1.0) * self.mixed
                let mark_cov = max(check_cov, mixed_cov) * outside

                let box_layer = Pal.premul(fill) * inside
                    + Pal.premul(border) * (outside - inside)
                    + Pal.premul(ring) * halo * show_ring
                let mark = Pal.premul(self.mark_color) * mark_cov
                let out_col = mark + box_layer * (1.0 - mark.a)
                return out_col * (1.0 - 0.5 * self.disabled)
            }
        }
    }
}

#[derive(Script, ScriptHook)]
#[repr(C)]
pub struct DrawKitCheckBox {
    #[deref]
    draw_super: DrawQuad,
    #[live]
    checked: f32,
    #[live]
    mixed: f32,
    #[live]
    focus: f32,
    #[live]
    disabled: f32,
    #[live]
    invalid: f32,
    #[live(4.0)]
    border_radius: f32,
}

#[derive(Script, Widget)]
pub struct KitCheckBox {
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
    draw_box: DrawKitCheckBox,
    #[live]
    draw_text: DrawText,

    #[live(true)]
    #[visible]
    pub visible: bool,
    #[live(true)]
    pub enabled: bool,
    #[live(false)]
    pub checked: bool,
    #[live(false)]
    pub indeterminate: bool,
    #[live(false)]
    pub invalid: bool,
    #[live(false)]
    pub required: bool,
    #[live(false)]
    pub controlled: bool,
    #[live]
    pub text: ArcStringMut,
    #[live]
    pub a11y_name: ArcStringMut,

    #[rust]
    seeded: bool,
    #[rust]
    runtime_visible: bool,
    #[rust]
    state: CheckBoxState,
    #[rust]
    runtime_enabled: bool,
    #[rust]
    runtime_invalid: bool,
    #[rust]
    runtime_required: bool,
    #[rust]
    runtime_controlled: bool,
    #[rust]
    pressed: bool,
    #[rust]
    hovered: bool,
    #[rust]
    pointer_focus_pending: bool,
    #[rust]
    focus_visible: bool,
    #[rust]
    base_label_color: Option<Vec4f>,
}

impl ScriptHook for KitCheckBox {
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
        vm: &mut ScriptVm,
        apply: &Apply,
        _scope: &mut Scope,
        _value: ScriptValue,
    ) {
        if apply.is_animate() {
            return;
        }
        self.base_label_color = Some(self.draw_text.color);
        if !self.seeded && !apply.is_reload() {
            self.seeded = true;
            self.runtime_visible = self.visible;
            self.state = if self.indeterminate {
                CheckBoxState::Mixed
            } else if self.checked {
                CheckBoxState::Checked
            } else {
                CheckBoxState::Unchecked
            };
            self.runtime_enabled = self.enabled;
            self.runtime_invalid = self.invalid;
            self.runtime_required = self.required;
            self.runtime_controlled = self.controlled;
        } else if apply.is_reload() {
            self.visible = self.runtime_visible;
            self.checked = self.state.is_checked();
            self.indeterminate = self.state.is_mixed();
            self.enabled = self.runtime_enabled;
            self.invalid = self.runtime_invalid;
            self.required = self.runtime_required;
            self.controlled = self.runtime_controlled;
        } else {
            self.runtime_visible = self.visible;
            self.checked = self.state.is_checked();
            self.indeterminate = self.state.is_mixed();
            self.runtime_enabled = self.enabled;
            self.runtime_invalid = self.invalid;
            self.runtime_required = self.required;
            self.runtime_controlled = self.controlled;
        }
        if !self.enabled {
            vm.with_cx_mut(|cx| {
                if !self.area.is_empty() && cx.has_key_focus(self.area) {
                    cx.set_key_focus(Area::Empty);
                }
            });
        }
    }
}

impl KitCheckBox {
    pub fn enabled(&self) -> bool {
        self.enabled
    }

    pub fn set_enabled(&mut self, cx: &mut Cx, enabled: bool) {
        self.runtime_enabled = enabled;
        if self.enabled != enabled {
            self.enabled = enabled;
            self.pressed = false;
            if !enabled {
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

    pub fn state(&self) -> CheckBoxState {
        self.state
    }

    pub fn checked(&self) -> bool {
        self.state.is_checked()
    }

    pub fn indeterminate(&self) -> bool {
        self.state.is_mixed()
    }

    /// Programmatically set the tri-state without emitting a `Change` action.
    pub fn set_state(&mut self, cx: &mut Cx, state: CheckBoxState) {
        self.seeded = true;
        self.state = state;
        self.checked = state.is_checked();
        self.indeterminate = state.is_mixed();
        self.area.redraw(cx);
    }

    /// Programmatically set `Checked` / `Unchecked` without emitting a `Change` action.
    pub fn set_checked(&mut self, cx: &mut Cx, checked: bool) {
        self.set_state(cx, CheckBoxState::from_bool(checked));
    }

    pub fn set_indeterminate(&mut self, cx: &mut Cx, indeterminate: bool) {
        if indeterminate {
            self.set_state(cx, CheckBoxState::Mixed);
        } else if self.state.is_mixed() {
            self.set_state(cx, CheckBoxState::Unchecked);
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

    pub fn focused(&self, cx: &Cx) -> bool {
        !self.area.is_empty() && cx.has_key_focus(self.area)
    }

    #[cfg(test)]
    pub(crate) fn is_focus_visible(&self) -> bool {
        self.focus_visible
    }

    pub fn focus(&self, cx: &mut Cx) {
        if self.enabled && !self.area.is_empty() {
            cx.set_key_focus_from_user(self.area);
            self.area.redraw(cx);
        }
    }

    fn trigger_toggle(&mut self, cx: &mut Cx) {
        let next = self.state.next_bool();
        if !self.controlled {
            self.set_state(cx, CheckBoxState::from_bool(next));
        } else {
            self.area.redraw(cx);
        }
        cx.widget_action(self.uid, CheckBoxAction::Change(next));
    }

    fn accessible_label(&self) -> &str {
        let explicit = self.a11y_name.as_ref();
        if !explicit.is_empty() {
            explicit
        } else {
            self.text.as_ref()
        }
    }
}

impl Widget for KitCheckBox {
    fn semantics(&self, _cx: &Cx, node: &mut a11y_tree::Node) {
        node.role = a11y_tree::Role::CheckBox;
        node.name.clear();
        node.name.push_str(self.accessible_label());
        node.toggle = match self.state {
            CheckBoxState::Unchecked => a11y_tree::Toggle::Off,
            CheckBoxState::Checked => a11y_tree::Toggle::On,
            CheckBoxState::Mixed => a11y_tree::Toggle::Mixed,
        };
        node.states = a11y_tree::States::empty();
        node.states.set(a11y_tree::States::FOCUSABLE, self.enabled);
        node.states.set(a11y_tree::States::DISABLED, !self.enabled);
        node.states.set(a11y_tree::States::INVALID, self.invalid);
        node.states.set(a11y_tree::States::REQUIRED, self.required);
        node.actions = if self.enabled {
            a11y_tree::Actions::FOCUS | a11y_tree::Actions::TOGGLE | a11y_tree::Actions::PRESS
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
        use a11y_tree::{ActionResult, Actions as A};
        if !self.enabled {
            return ActionResult::Disabled;
        }
        match action.action {
            A::FOCUS => {
                crate::navigation::set_keyboard_modality(cx, true);
                self.pointer_focus_pending = false;
                self.focus_visible = true;
                self.focus(cx);
                ActionResult::Handled
            }
            A::TOGGLE | A::PRESS => {
                self.trigger_toggle(cx);
                ActionResult::Handled
            }
            _ => ActionResult::Unhandled,
        }
    }

    fn handle_event(&mut self, cx: &mut Cx, event: &Event, _scope: &mut Scope) {
        if !self.visible {
            return;
        }
        if let Event::KeyFocus(kf) = event {
            if !self.area.is_empty() && kf.focus == self.area {
                let from_pointer = std::mem::take(&mut self.pointer_focus_pending);
                self.focus_visible = !from_pointer && crate::navigation::is_keyboard_modality(cx);
                self.area.redraw(cx);
            } else if !self.area.is_empty() && kf.prev == self.area {
                self.pointer_focus_pending = false;
                self.focus_visible = false;
                self.area.redraw(cx);
            }
        }
        if !self.enabled {
            self.pressed = false;
            if !self.area.is_empty() && cx.has_key_focus(self.area) {
                cx.set_key_focus(Area::Empty);
            }
            return;
        }

        match event.hits(cx, self.area) {
            Hit::FingerHoverIn(_) | Hit::FingerHoverOver(_) => {
                self.hovered = true;
                cx.set_cursor(MouseCursor::Hand);
            }
            Hit::FingerHoverOut(_) => {
                self.hovered = false;
            }
            Hit::FingerDown(fe) if fe.is_primary_hit() => {
                self.pressed = true;
            }
            Hit::FingerUp(fe) if fe.is_primary_hit() => {
                let was_pressed = self.pressed;
                self.pressed = false;
                if was_pressed && !fe.cancelled && fe.is_over {
                    self.pointer_focus_pending = !cx.has_key_focus(self.area);
                    self.focus_visible = false;
                    cx.set_key_focus_from_user(self.area);
                    self.trigger_toggle(cx);
                }
            }
            Hit::KeyDown(ke)
                if !ke.is_repeat
                    && ke.key_code == KeyCode::Space
                    && !ke.modifiers.control
                    && !ke.modifiers.alt
                    && !ke.modifiers.logo =>
            {
                self.trigger_toggle(cx);
            }
            _ => {}
        }
    }

    fn draw_walk(&mut self, cx: &mut Cx2d, _scope: &mut Scope, walk: Walk) -> DrawStep {
        if !self.visible {
            return DrawStep::done();
        }
        self.seeded = true;
        self.draw_box.checked = if self.state.is_checked() { 1.0 } else { 0.0 };
        self.draw_box.mixed = if self.state.is_mixed() { 1.0 } else { 0.0 };
        self.draw_box.focus = if self.focus_visible && self.focused(cx.cx.cx) && self.enabled {
            1.0
        } else {
            0.0
        };
        self.draw_box.disabled = if self.enabled { 0.0 } else { 1.0 };
        self.draw_box.invalid = if self.invalid { 1.0 } else { 0.0 };

        let row_layout = Layout {
            flow: Flow::right(),
            clip_x: false,
            clip_y: false,
            ..self.layout
        };
        cx.begin_turtle(walk, row_layout);
        let side = CB.box_px as f64;
        self.draw_box.draw_walk(cx, Walk::fixed(side, side));

        let label = self.text.as_ref();
        if !label.is_empty() {
            let base = self.base_label_color.unwrap_or(self.draw_text.color);
            self.draw_text.color = if self.enabled {
                base
            } else {
                Vec4f {
                    w: base.w * 0.5,
                    ..base
                }
            };
            if matches!(walk.width, Size::Fill { .. } | Size::Fixed(_)) {
                cx.begin_turtle(
                    Walk::fill_fit(),
                    Layout {
                        flow: Flow::right_wrap(),
                        align: Align { x: 0.0, y: 0.5 },
                        ..Layout::default()
                    },
                );
                self.draw_text.draw_walk_with_wrap(
                    cx,
                    Walk::fill_fit(),
                    Align { x: 0.0, y: 0.5 },
                    true,
                    label,
                );
                cx.end_turtle();
            } else {
                self.draw_text
                    .draw_walk(cx, Walk::fit(), Align { x: 0.0, y: 0.5 }, label);
            }
            self.draw_text.color = base;
        }
        cx.end_turtle_with_area(&mut self.area);
        if self.enabled {
            cx.add_nav_stop(self.area, NavRole::TextInput, Inset::default());
        }
        DrawStep::done()
    }

    fn text(&self) -> String {
        self.text.as_ref().to_owned()
    }

    fn set_text(&mut self, cx: &mut Cx, v: &str) {
        if self.text.as_ref() != v {
            self.text.as_mut_empty().push_str(v);
            self.area.redraw(cx);
        }
    }

    fn set_disabled(&mut self, cx: &mut Cx, disabled: bool) {
        self.set_enabled(cx, !disabled);
    }

    fn disabled(&self, _cx: &Cx) -> bool {
        !self.enabled
    }
}

impl KitCheckBoxRef {
    pub fn changed(&self, actions: &Actions) -> Option<bool> {
        let uid = self.widget_uid();
        for action in actions.filter_widget_actions_cast::<CheckBoxAction>(uid) {
            if let CheckBoxAction::Change(checked) = action {
                return Some(checked);
            }
        }
        None
    }

    pub fn state(&self) -> CheckBoxState {
        self.borrow()
            .map(|inner| inner.state())
            .unwrap_or(CheckBoxState::Unchecked)
    }

    pub fn checked(&self) -> bool {
        self.borrow().is_some_and(|inner| inner.checked())
    }

    pub fn indeterminate(&self) -> bool {
        self.borrow().is_some_and(|inner| inner.indeterminate())
    }

    pub fn set_state(&self, cx: &mut Cx, state: CheckBoxState) {
        if let Some(mut inner) = self.borrow_mut() {
            inner.set_state(cx, state);
        }
    }

    pub fn set_checked(&self, cx: &mut Cx, checked: bool) {
        if let Some(mut inner) = self.borrow_mut() {
            inner.set_checked(cx, checked);
        }
    }

    pub fn set_indeterminate(&self, cx: &mut Cx, indeterminate: bool) {
        if let Some(mut inner) = self.borrow_mut() {
            inner.set_indeterminate(cx, indeterminate);
        }
    }

    pub fn set_enabled(&self, cx: &mut Cx, enabled: bool) {
        if let Some(mut inner) = self.borrow_mut() {
            inner.set_enabled(cx, enabled);
        }
    }

    pub fn enabled(&self) -> bool {
        self.borrow().is_some_and(|inner| inner.enabled())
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

    pub fn focus(&self, cx: &mut Cx) {
        if let Some(inner) = self.borrow() {
            inner.focus(cx);
        }
    }
}
