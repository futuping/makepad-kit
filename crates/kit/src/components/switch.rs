//! Binary pill `KitSwitch` (`32×18` default and `24×14` `KitSwitchSm`) aligned
//! with shadcn/ui Base Switch.
//!
//! Exposes `Role::Switch` and `Toggle::{Off, On}`, unifies pointer click, thumb
//! drag, `Space`, `Enter` and assistive `TOGGLE`/`PRESS` through one toggle path,
//! supports both echo-free `set_checked` rollback and strict `controlled: true`
//! rejection, and participates in `navigation.rs` disabled Tab filtering.
use crate::makepad_widgets::{check_box::CheckBoxAction, makepad_draw::nav::NavRole, *};
pub use makepad_kit_model::{SwitchMetrics, SwitchSize};

const SM: SwitchMetrics = SwitchSize::Small.metrics();
const MD: SwitchMetrics = SwitchSize::Default.metrics();
const DRAG_SLOP: f64 = 3.0;

script_mod! {
    use mod.prelude.widgets_internal.*
    use mod.widgets.*
    let p = mod.kit.palette

    mod.kit.DrawKitSwitchBase = #(DrawKitSwitch::script_component(vm))
    set_type_default() do #(DrawKitSwitch::script_shader(vm)){
        ..mod.draw.DrawQuad
    }

    mod.kit.KitSwitchBase = #(KitSwitch::register_widget(vm))
    mod.kit.KitSwitch = set_type_default() do mod.kit.KitSwitchBase{
        width: Fit
        height: Fit
        flow: Right
        spacing: #(MD.label_gap_px as f64)
        align: Align{x: 0.0 y: 0.5}
        clip_x: false
        clip_y: false
        enabled: true
        checked: false
        invalid: false
        controlled: false
        label_before: false
        track_width: #(MD.track_width as f64)
        track_height: #(MD.track_height as f64)

        draw_text +: {
            color_dither: 0.0
            color: p.foreground
            text_style: mod.kit.medium{
                font_size: #(MD.font_px * 0.75)
                line_spacing: 1.0
            }
        }

        draw_track +: {
            off_bg: uniform(p.switch_off)
            on_bg: uniform(p.primary)
            thumb_off: uniform(p.switch_thumb_off)
            thumb_on: uniform(p.switch_thumb_on)
            focus_stroke: uniform(p.ring)
            halo_color: uniform(p.halo)
            invalid_stroke: uniform(p.invalid_stroke)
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
                let radius = max((hi.y - lo.y) * 0.5, 1.0)
                let d = abs(q - (lo + hi) * 0.5) - (hi - lo) * 0.5 + vec2(radius)

                let arc = max(d, vec2(0.0))
                let dist = length(arc) + min(max(d.x, d.y), 0.0) - radius
                let derivative = 1.0 / max(length(dFdx(q)), 0.001)
                let aa = if abs(derivative - dpi) < 0.001 { dpi } else { derivative }

                let outside = clamp(0.5 - dist * aa, 0.0, 1.0)
                let inside = clamp(0.5 - (dist + 1.0) * aa, 0.0, 1.0)
                let halo = clamp(0.5 - (dist - 3.0) * aa, 0.0, 1.0) - outside

                let track_fill = mix(self.off_bg, self.on_bg, self.knob_t)
                let border_alpha = max(self.focus, self.invalid)
                let border_col = mix(self.focus_stroke, self.invalid_stroke, self.invalid)
                let ring = mix(self.halo_color, self.invalid_halo, self.invalid)
                let show_ring = max(self.focus, self.invalid * (1.0 - self.disabled))

                let thumb_r = max(radius - 1.0, 1.0)
                let x0 = lo.x + 1.0 + thumb_r
                let x1 = hi.x - 1.0 - thumb_r
                let cx = mix(x0, x1, self.knob_t)
                let cy = (lo.y + hi.y) * 0.5
                let d_thumb = length(q - vec2(cx, cy)) - thumb_r
                let thumb_cov = clamp(0.5 - d_thumb * aa, 0.0, 1.0) * outside
                let thumb_col = mix(self.thumb_off, self.thumb_on, self.knob_t)

                let track_layer = Pal.premul(track_fill) * mix(outside, inside, border_alpha)
                    + Pal.premul(border_col) * (outside - inside) * border_alpha
                    + Pal.premul(ring) * halo * show_ring
                let thumb = Pal.premul(thumb_col) * thumb_cov
                let out_col = thumb + track_layer * (1.0 - thumb.a)
                return out_col * (1.0 - 0.5 * self.disabled)
            }
        }
    }

    mod.kit.KitSwitchSm = mod.kit.KitSwitch{
        track_width: #(SM.track_width as f64)
        track_height: #(SM.track_height as f64)
    }
}

#[derive(Script, ScriptHook)]
#[repr(C)]
pub struct DrawKitSwitch {
    #[deref]
    draw_super: DrawQuad,
    #[live]
    knob_t: f32,
    #[live]
    focus: f32,
    #[live]
    disabled: f32,
    #[live]
    invalid: f32,
}

#[derive(Clone, Copy, Debug)]
struct ThumbDrag {
    start_x: f64,
    start_t: f32,
    pos_t: f32,
    moved: bool,
}

#[derive(Script, Widget)]
pub struct KitSwitch {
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
    draw_track: DrawKitSwitch,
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
    pub invalid: bool,
    #[live(false)]
    pub controlled: bool,
    #[live(false)]
    pub label_before: bool,
    #[live(32.0)]
    pub track_width: f64,
    #[live(18.0)]
    pub track_height: f64,
    #[live]
    pub text: ArcStringMut,
    #[live]
    pub a11y_name: ArcStringMut,

    #[rust]
    seeded: bool,
    #[rust]
    active_value: bool,
    #[rust]
    runtime_enabled: bool,
    #[rust]
    runtime_invalid: bool,
    #[rust]
    runtime_controlled: bool,
    #[rust]
    hovered: bool,
    #[rust]
    pointer_focus_pending: bool,
    #[rust]
    focus_visible: bool,
    #[rust]
    anim_next_frame: NextFrame,
    #[rust]
    anim_start: Option<f64>,
    #[rust]
    anim_from: f32,
    #[rust]
    anim_t: Option<f32>,
    #[rust]
    drag: Option<ThumbDrag>,
    #[rust]
    base_label_color: Option<Vec4f>,
    #[rust]
    runtime_visible: bool,
}

impl ScriptHook for KitSwitch {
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
            self.active_value = self.checked;
            self.runtime_enabled = self.enabled;
            self.runtime_invalid = self.invalid;
            self.runtime_controlled = self.controlled;
            self.anim_t = Some(if self.active_value { 1.0 } else { 0.0 });
        } else if apply.is_reload() {
            self.visible = self.runtime_visible;
            self.checked = self.active_value;
            self.enabled = self.runtime_enabled;
            self.invalid = self.runtime_invalid;
            self.controlled = self.runtime_controlled;
            self.anim_t = Some(if self.active_value { 1.0 } else { 0.0 });
        } else {
            self.runtime_visible = self.visible;
            self.checked = self.active_value;
            self.runtime_enabled = self.enabled;
            self.runtime_invalid = self.invalid;
            self.runtime_controlled = self.controlled;
            self.anim_t = Some(if self.active_value { 1.0 } else { 0.0 });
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

impl KitSwitch {
    pub fn enabled(&self) -> bool {
        self.enabled
    }

    pub fn set_enabled(&mut self, cx: &mut Cx, enabled: bool) {
        self.runtime_enabled = enabled;
        if self.enabled != enabled {
            self.enabled = enabled;
            self.drag = None;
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

    pub fn checked(&self) -> bool {
        self.checked
    }

    #[cfg(test)]
    pub(crate) fn track_rect(&self, cx: &Cx) -> Rect {
        self.draw_track.area().rect(cx)
    }

    /// Programmatically set `checked` without emitting a `Change` action.
    pub fn set_checked(&mut self, cx: &mut Cx, checked: bool) {
        self.seeded = true;
        let prev = self.active_value;
        self.active_value = checked;
        self.checked = checked;
        self.drag = None;
        if prev != checked {
            self.start_thumb_anim(cx, if prev { 1.0 } else { 0.0 });
        } else {
            self.anim_t = Some(if checked { 1.0 } else { 0.0 });
        }
        self.area.redraw(cx);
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

    pub fn focus(&self, cx: &mut Cx) {
        if self.enabled && !self.area.is_empty() {
            cx.set_key_focus_from_user(self.area);
            self.area.redraw(cx);
        }
    }

    fn thumb_travel(&self) -> f64 {
        (self.track_width - self.track_height).max(1.0)
    }

    fn start_thumb_anim(&mut self, cx: &mut Cx, from_t: f32) {
        let target = if self.active_value { 1.0 } else { 0.0 };
        if (from_t - target).abs() < 0.01 {
            self.anim_t = Some(target);
            self.anim_start = None;
            return;
        }
        // Step 35% toward target immediately on frame 0 (`cubic-bezier(0.4, 0, 0.2, 1)` feel)
        // and finish over 0.14s (`duration-150`).
        self.anim_from = from_t;
        self.anim_t = Some(from_t + (target - from_t) * 0.35);
        self.anim_start = None;
        self.anim_next_frame = cx.new_next_frame();
    }

    fn request_checked(&mut self, cx: &mut Cx, next: bool) {
        let from_t = self
            .drag
            .take()
            .filter(|d| d.moved)
            .map(|d| d.pos_t)
            .or(self.anim_t)
            .unwrap_or(if self.active_value { 1.0 } else { 0.0 });
        if !self.controlled {
            self.active_value = next;
            self.checked = next;
            self.start_thumb_anim(cx, from_t);
        }
        self.area.redraw(cx);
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

impl Widget for KitSwitch {
    fn semantics(&self, _cx: &Cx, node: &mut a11y_tree::Node) {
        node.role = a11y_tree::Role::Switch;
        node.name.clear();
        node.name.push_str(self.accessible_label());
        node.toggle = if self.active_value {
            a11y_tree::Toggle::On
        } else {
            a11y_tree::Toggle::Off
        };
        node.states = a11y_tree::States::empty();
        node.states.set(a11y_tree::States::FOCUSABLE, self.enabled);
        node.states.set(a11y_tree::States::DISABLED, !self.enabled);
        node.states.set(a11y_tree::States::INVALID, self.invalid);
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
                let next = !self.active_value;
                self.request_checked(cx, next);
                ActionResult::Handled
            }
            _ => ActionResult::Unhandled,
        }
    }

    fn handle_event(&mut self, cx: &mut Cx, event: &Event, _scope: &mut Scope) {
        if !self.visible {
            return;
        }
        if let Some(nf) = self.anim_next_frame.is_event(event) {
            let target = if self.active_value { 1.0 } else { 0.0 };
            let cur = self.anim_t.unwrap_or(target);
            if (cur - target).abs() > 0.001 {
                let next_t = match self.anim_start {
                    None => {
                        self.anim_start = Some(nf.time);
                        self.anim_from + (target - self.anim_from) * 0.58
                    }
                    Some(t0) => {
                        let dt = nf.time - t0;
                        if dt <= 0.0001 || dt >= 0.14 {
                            target
                        } else {
                            let p = (dt / 0.14).clamp(0.0, 1.0) as f32;
                            let ease = 1.0 - (1.0 - p) * (1.0 - p) * (1.0 - p);
                            self.anim_from + (target - self.anim_from) * (0.35 + 0.65 * ease)
                        }
                    }
                };
                self.anim_t = Some(next_t);
                self.area.redraw(cx);
                if (next_t - target).abs() > 0.001 {
                    self.anim_next_frame = cx.new_next_frame();
                } else {
                    self.anim_t = Some(target);
                    self.anim_start = None;
                }
            }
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
            self.drag = None;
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
                let start_t = if self.active_value { 1.0 } else { 0.0 };
                self.drag = Some(ThumbDrag {
                    start_x: fe.abs.x,
                    start_t,
                    pos_t: start_t,
                    moved: false,
                });
            }
            Hit::FingerMove(fe) => {
                if let Some(mut drag) = self.drag {
                    let dx = fe.abs.x - drag.start_x;
                    if !drag.moved && dx.abs() >= DRAG_SLOP {
                        drag.moved = true;
                    }
                    if drag.moved {
                        drag.pos_t =
                            (drag.start_t as f64 + dx / self.thumb_travel()).clamp(0.0, 1.0) as f32;
                        self.drag = Some(drag);
                        self.area.redraw(cx);
                    }
                }
            }
            Hit::FingerUp(fe) if fe.is_primary_hit() => {
                let Some(drag) = self.drag.take() else {
                    return;
                };
                if fe.cancelled {
                    self.area.redraw(cx);
                    return;
                }
                if fe.is_over || drag.moved {
                    self.pointer_focus_pending = !cx.has_key_focus(self.area);
                    self.focus_visible = false;
                    cx.set_key_focus_from_user(self.area);
                }
                if drag.moved {
                    let next = drag.pos_t >= 0.5;
                    if next != self.active_value {
                        self.request_checked(cx, next);
                    } else {
                        self.area.redraw(cx);
                    }
                } else if fe.is_over {
                    let next = !self.active_value;
                    self.request_checked(cx, next);
                }
            }
            Hit::KeyDown(ke)
                if !ke.is_repeat
                    && matches!(
                        ke.key_code,
                        KeyCode::Space | KeyCode::ReturnKey | KeyCode::NumpadEnter
                    )
                    && !ke.modifiers.control
                    && !ke.modifiers.alt
                    && !ke.modifiers.logo =>
            {
                let next = !self.active_value;
                self.request_checked(cx, next);
            }
            _ => {}
        }
    }

    fn draw_walk(&mut self, cx: &mut Cx2d, _scope: &mut Scope, walk: Walk) -> DrawStep {
        if !self.visible {
            return DrawStep::done();
        }
        self.seeded = true;
        self.draw_track.knob_t = match self.drag {
            Some(drag) if drag.moved => drag.pos_t,
            _ => self
                .anim_t
                .unwrap_or(if self.active_value { 1.0 } else { 0.0 }),
        };
        self.draw_track.focus = if self.focus_visible && self.focused(cx.cx.cx) && self.enabled {
            1.0
        } else {
            0.0
        };
        self.draw_track.disabled = if self.enabled { 0.0 } else { 1.0 };
        self.draw_track.invalid = if self.invalid { 1.0 } else { 0.0 };

        let row_layout = Layout {
            flow: Flow::right(),
            clip_x: false,
            clip_y: false,
            ..self.layout
        };
        cx.begin_turtle(walk, row_layout);

        let pill_walk = Walk::fixed(self.track_width, self.track_height);
        let has_label = !self.text.as_ref().is_empty();
        let draw_label = |this: &mut Self, cx: &mut Cx2d, wrap: bool| {
            let base = this.base_label_color.unwrap_or(this.draw_text.color);
            this.draw_text.color = if this.enabled {
                base
            } else {
                Vec4f {
                    w: base.w * 0.5,
                    ..base
                }
            };
            if wrap {
                this.draw_text.draw_walk_with_wrap(
                    cx,
                    Walk::fill_fit(),
                    Align { x: 0.0, y: 0.5 },
                    true,
                    this.text.as_ref(),
                );
            } else {
                this.draw_text.draw_walk(
                    cx,
                    Walk::fit(),
                    Align { x: 0.0, y: 0.5 },
                    this.text.as_ref(),
                );
            }
            this.draw_text.color = base;
        };

        let bounded_width = matches!(walk.width, Size::Fill { .. } | Size::Fixed(_));
        if has_label && self.label_before {
            if bounded_width {
                let deferred = cx.defer_walk_turtle(Walk::fill_fit());
                self.draw_track.draw_walk(cx, pill_walk);
                let label_box = deferred.map_or(Walk::fit(), |mut dw| dw.resolve(cx));
                cx.begin_turtle(
                    label_box,
                    Layout {
                        flow: Flow::right_wrap(),
                        align: Align { x: 0.0, y: 0.5 },
                        ..Layout::default()
                    },
                );
                draw_label(self, cx, true);
                cx.end_turtle();
            } else {
                draw_label(self, cx, false);
                self.draw_track.draw_walk(cx, pill_walk);
            }
        } else {
            self.draw_track.draw_walk(cx, pill_walk);
            if has_label {
                if bounded_width {
                    cx.begin_turtle(
                        Walk::fill_fit(),
                        Layout {
                            flow: Flow::right_wrap(),
                            align: Align { x: 0.0, y: 0.5 },
                            ..Layout::default()
                        },
                    );
                    draw_label(self, cx, true);
                    cx.end_turtle();
                } else {
                    draw_label(self, cx, false);
                }
            }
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

impl KitSwitchRef {
    pub fn changed(&self, actions: &Actions) -> Option<bool> {
        let uid = self.widget_uid();
        for action in actions.filter_widget_actions_cast::<CheckBoxAction>(uid) {
            if let CheckBoxAction::Change(checked) = action {
                return Some(checked);
            }
        }
        None
    }

    pub fn checked(&self) -> bool {
        self.borrow().is_some_and(|inner| inner.checked())
    }

    pub fn set_checked(&self, cx: &mut Cx, checked: bool) {
        if let Some(mut inner) = self.borrow_mut() {
            inner.set_checked(cx, checked);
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
