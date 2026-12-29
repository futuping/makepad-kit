//! Masked password input (`K-014 KitPasswordInput`) with an accessible reveal/hide
//! icon button, selection & focus preservation across toggles, automatic re-masking
//! on group blur / reset, and zero plaintext leakage in actions or status helpers.
use crate::{
    components::text_input::{
        DrawKitInputChrome, KitTextInput, KitTextInputRef, KitTextInputWidgetRefExt,
    },
    makepad_widgets::{makepad_draw::text::selection::Selection, text_input::ReplaceRangeError, *},
    navigation,
};
pub use makepad_kit_model::{redact_secret_preview, PasswordInputMetrics};

const MD: PasswordInputMetrics = PasswordInputMetrics::DEFAULT;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum KitPasswordInputAction {
    #[default]
    None,
    /// Emitted when the user toggles masked (`false`) vs revealed (`true`). Never carries plaintext.
    VisibilityChanged(bool),
}

script_mod! {
    use mod.prelude.widgets_internal.*
    use mod.widgets.*
    let p = mod.kit.palette

    mod.kit.KitPasswordInputBase = #(KitPasswordInput::register_widget(vm))
    mod.kit.KitPasswordInput = set_type_default() do mod.kit.KitPasswordInputBase{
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
        spacing: 2.0
        clip_x: false
        clip_y: false
        enabled: true
        invalid: false
        required: false
        is_read_only: false
        revealed: false
        mask_on_blur: true
        empty_text: ""
        text: ""

        input: mod.kit.KitTextInput{
            width: Fill
            height: Fill
            is_password: true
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

        show_btn: mod.kit.KitIconButtonGhost{
            width: #(MD.toggle_side_px as f64)
            height: #(MD.toggle_side_px as f64)
            a11y_name: "Show password"
            icon_walk: Walk{
                width: #(MD.toggle_icon_px as f64)
                height: #(MD.toggle_icon_px as f64)
            }
            draw_bg +: {
                border_radius: #(MD.toggle_radius_px as f64)
            }
            draw_icon +: {
                svg: mod.kit.icons.eye
                color: p.muted
                color_hover: p.foreground
                color_down: p.foreground
                color_focus: p.foreground
            }
        }

        hide_btn: mod.kit.KitIconButtonGhost{
            visible: false
            width: #(MD.toggle_side_px as f64)
            height: #(MD.toggle_side_px as f64)
            a11y_name: "Hide password"
            icon_walk: Walk{
                width: #(MD.toggle_icon_px as f64)
                height: #(MD.toggle_icon_px as f64)
            }
            draw_bg +: {
                border_radius: #(MD.toggle_radius_px as f64)
            }
            draw_icon +: {
                svg: mod.kit.icons.eye_off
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
pub struct KitPasswordInput {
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
    pub revealed: bool,
    #[live(true)]
    pub mask_on_blur: bool,
    #[live]
    pub empty_text: String,
    #[live]
    pub text: String,
    #[live]
    pub a11y_name: ArcStringMut,

    #[live]
    pub input: WidgetRef,
    #[live]
    pub show_btn: WidgetRef,
    #[live]
    pub hide_btn: WidgetRef,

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
    runtime_revealed: bool,
    #[rust]
    runtime_mask_on_blur: bool,
    #[rust]
    pending_focus_active_toggle: bool,
    #[rust]
    had_group_focus: bool,
    #[rust]
    pre_toggle_selection: Option<Selection>,
}

impl WidgetNode for KitPasswordInput {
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
            if !visible && self.revealed {
                self.set_revealed(cx, false);
            }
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

impl ScriptHook for KitPasswordInput {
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
            self.runtime_revealed = self.revealed;
            self.runtime_mask_on_blur = self.mask_on_blur;
        } else if is_reload {
            self.visible = self.runtime_visible;
            self.enabled = self.runtime_enabled;
            self.invalid = self.runtime_invalid;
            self.required = self.runtime_required;
            self.is_read_only = self.runtime_read_only;
            self.revealed = self.runtime_revealed;
            self.mask_on_blur = self.runtime_mask_on_blur;
        } else {
            self.runtime_visible = self.visible;
            self.runtime_enabled = self.enabled;
            self.runtime_invalid = self.invalid;
            self.runtime_required = self.required;
            self.runtime_read_only = self.is_read_only;
            self.runtime_revealed = self.revealed;
            self.runtime_mask_on_blur = self.mask_on_blur;
        }
        vm.with_cx_mut(|cx| {
            self.sync_slots(cx, !self.seeded && !is_reload, is_reload);
            self.seeded = true;
        });
    }
}

impl KitPasswordInput {
    fn named_slots(&self) -> [(LiveId, &WidgetRef); 3] {
        [
            (live_id!(input), &self.input),
            (live_id!(show_btn), &self.show_btn),
            (live_id!(hide_btn), &self.hide_btn),
        ]
    }

    fn sync_slots(&mut self, cx: &mut Cx, seed_text: bool, is_reload: bool) {
        if let Some(mut inp) = self.input.borrow_mut::<KitTextInput>() {
            inp.empty_text = self.empty_text.clone();
            inp.inner.set_empty_text(cx, self.empty_text.clone());
            if !self.a11y_name.as_ref().is_empty() {
                inp.a11y_name.set(self.a11y_name.as_ref());
            }
            if seed_text && !self.text.is_empty() {
                inp.set_text_reset(cx, &self.text);
            } else if is_reload {
                self.text = inp.text();
            }
            inp.set_is_password(cx, !self.revealed);
            inp.set_read_only(cx, self.is_read_only);
            inp.set_required(cx, self.required);
            inp.set_invalid(cx, self.invalid);
            inp.set_enabled(cx, self.enabled);
        }
        self.show_btn.set_visible(cx, !self.revealed);
        self.hide_btn.set_visible(cx, self.revealed);
        self.show_btn.set_disabled(cx, !self.enabled);
        self.hide_btn.set_disabled(cx, !self.enabled);
    }

    pub fn input(&self) -> KitTextInputRef {
        self.input.as_kit_text_input()
    }

    pub fn enabled(&self) -> bool {
        self.enabled
    }

    pub fn set_enabled(&mut self, cx: &mut Cx, enabled: bool) {
        self.runtime_enabled = enabled;
        if self.enabled != enabled {
            self.enabled = enabled;
            if !enabled && self.revealed {
                self.revealed = false;
                self.runtime_revealed = false;
            }
            self.sync_slots(cx, false, false);
            self.redraw(cx);
        }
    }

    pub fn invalid(&self) -> bool {
        self.invalid
    }

    pub fn set_invalid(&mut self, cx: &mut Cx, invalid: bool) {
        self.runtime_invalid = invalid;
        if self.invalid != invalid {
            self.invalid = invalid;
            self.sync_slots(cx, false, false);
            self.redraw(cx);
        }
    }

    pub fn required(&self) -> bool {
        self.required
    }

    pub fn set_required(&mut self, cx: &mut Cx, required: bool) {
        self.runtime_required = required;
        if self.required != required {
            self.required = required;
            self.sync_slots(cx, false, false);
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
            self.sync_slots(cx, false, false);
            self.redraw(cx);
        }
    }

    pub fn is_revealed(&self) -> bool {
        self.revealed
    }

    pub fn set_revealed(&mut self, cx: &mut Cx, revealed: bool) {
        self.runtime_revealed = revealed;
        if !revealed {
            self.had_group_focus = false;
        }
        if self.revealed != revealed {
            self.revealed = revealed;
            self.sync_slots(cx, false, false);
            self.redraw(cx);
        }
    }

    pub fn mask_on_blur(&self) -> bool {
        self.mask_on_blur
    }

    pub fn set_mask_on_blur(&mut self, mask_on_blur: bool) {
        self.runtime_mask_on_blur = mask_on_blur;
        self.mask_on_blur = mask_on_blur;
    }

    pub fn focus(&self, cx: &mut Cx) {
        if self.enabled {
            self.input().focus(cx);
        }
    }

    pub fn focused(&self, cx: &Cx) -> bool {
        self.input().focused(cx) || self.has_toggle_focus(cx)
    }

    fn has_toggle_focus(&self, cx: &Cx) -> bool {
        let sa = self.show_btn.area();
        let ha = self.hide_btn.area();
        (!sa.is_empty() && cx.has_key_focus(sa)) || (!ha.is_empty() && cx.has_key_focus(ha))
    }

    pub fn selection(&self) -> Selection {
        self.input().selection()
    }

    pub fn set_selection(&self, cx: &mut Cx, selection: Selection) {
        self.input().set_selection(cx, selection);
    }

    pub fn selected_text(&self) -> String {
        self.input().selected_text()
    }

    pub fn redacted_summary(&self) -> &'static str {
        redact_secret_preview(self.input.text().is_empty())
    }

    pub fn set_text_reset(&mut self, cx: &mut Cx, text: &str) {
        self.seeded = true;
        self.text = text.to_owned();
        self.revealed = false;
        self.runtime_revealed = false;
        self.input().set_text_reset(cx, text);
        self.sync_slots(cx, false, false);
        self.redraw(cx);
    }

    pub fn sync_external_text(
        &mut self,
        cx: &mut Cx,
        new_text: &str,
    ) -> Result<(), ReplaceRangeError> {
        self.seeded = true;
        let res = self.input().sync_external_text(cx, new_text);
        if res.is_ok() {
            self.text = self.input.text();
            self.draw_chrome.redraw(cx);
        }
        res
    }
}

impl Widget for KitPasswordInput {
    fn is_interactive(&self) -> bool {
        false
    }

    fn handle_event(&mut self, cx: &mut Cx, event: &Event, scope: &mut Scope) {
        if !self.visible {
            return;
        }
        if !self.enabled {
            return;
        }

        if let Event::MouseDown(md) = event {
            let toggle_area = if self.revealed {
                self.hide_btn.area()
            } else {
                self.show_btn.area()
            };
            if toggle_area.is_valid(cx) && toggle_area.clipped_rect(cx).contains(md.abs) {
                self.pre_toggle_selection = Some(self.input().selection());
            }
        }

        let was_input_focused = self.input().focused(cx);
        self.input.handle_event(cx, event, scope);
        self.text = self.input.text();

        let btn_actions = cx.capture_actions(|cx| {
            if self.revealed {
                self.hide_btn.handle_event(cx, event, scope);
            } else {
                self.show_btn.handle_event(cx, event, scope);
            }
        });
        let is_pointer_event = matches!(
            event,
            Event::MouseDown(_) | Event::MouseUp(_) | Event::TouchUpdate(_)
        );
        let toggled = self.show_btn.as_button().clicked(&btn_actions)
            || self.hide_btn.as_button().clicked(&btn_actions);
        if toggled {
            let saved_sel = self
                .pre_toggle_selection
                .take()
                .unwrap_or_else(|| self.input().selection());
            let next_revealed = !self.revealed;
            self.set_revealed(cx, next_revealed);
            if is_pointer_event || !navigation::is_keyboard_modality(cx) {
                navigation::set_keyboard_modality(cx, false);
                self.input().focus(cx);
                self.input().set_selection(cx, saved_sel);
            } else {
                self.input().set_selection(cx, saved_sel);
                self.pending_focus_active_toggle = true;
            }
            cx.widget_action(
                self.uid,
                KitPasswordInputAction::VisibilityChanged(next_revealed),
            );
        }

        if let Event::KeyFocus(kf) = event {
            let in_area = self
                .input
                .borrow::<KitTextInput>()
                .map(|i| i.inner.area())
                .unwrap_or(Area::Empty);
            let sa = self.show_btn.area();
            let ha = self.hide_btn.area();
            let group_has_focus =
                !kf.focus.is_empty() && (kf.focus == in_area || kf.focus == sa || kf.focus == ha);
            if group_has_focus {
                self.had_group_focus = true;
            }
            if self.mask_on_blur
                && self.revealed
                && !group_has_focus
                && !self.pending_focus_active_toggle
                && (self.had_group_focus || kf.prev == in_area || kf.prev == sa || kf.prev == ha)
            {
                self.set_revealed(cx, false);
                cx.widget_action(self.uid, KitPasswordInputAction::VisibilityChanged(false));
            }
            self.draw_chrome.redraw(cx);
        } else if self.input().focused(cx) != was_input_focused {
            if self.input().focused(cx) {
                self.had_group_focus = true;
            }
            self.draw_chrome.redraw(cx);
        }
    }

    fn draw_walk(&mut self, cx: &mut Cx2d, scope: &mut Scope, walk: Walk) -> DrawStep {
        self.runtime_visible = self.visible;
        if !self.visible {
            return DrawStep::done();
        }
        self.seeded = true;
        if self.focused(cx.cx.cx) {
            self.had_group_focus = true;
        } else if self.mask_on_blur
            && self.revealed
            && self.had_group_focus
            && !self.pending_focus_active_toggle
        {
            self.set_revealed(cx.cx.cx, false);
        }
        self.draw_chrome.focus = if self.input().focused(cx.cx.cx) && self.enabled {
            1.0
        } else {
            0.0
        };
        self.draw_chrome.disabled = if self.enabled { 0.0 } else { 1.0 };
        self.draw_chrome.invalid = if self.invalid { 1.0 } else { 0.0 };

        let layout = Layout {
            clip_x: false,
            clip_y: false,
            ..self.layout
        };
        self.draw_chrome.begin(cx, walk, layout);
        let mut in_walk = self.input.walk(cx.cx.cx);
        let inner_w = cx.turtle().inner_width();
        if inner_w.is_finite() {
            let reserved = MD.toggle_side_px as f64 + self.layout.spacing;
            in_walk.width = Size::Fixed((inner_w - reserved).max(24.0));
        }
        let _ = self.input.draw_walk(cx, scope, in_walk);
        if self.revealed {
            let bw = self.hide_btn.walk(cx.cx.cx);
            let _ = self.hide_btn.draw_walk(cx, scope, bw);
            if std::mem::take(&mut self.pending_focus_active_toggle) {
                cx.cx.cx.set_key_focus(self.hide_btn.area());
            }
        } else {
            let bw = self.show_btn.walk(cx.cx.cx);
            let _ = self.show_btn.draw_walk(cx, scope, bw);
            if std::mem::take(&mut self.pending_focus_active_toggle) {
                cx.cx.cx.set_key_focus(self.show_btn.area());
            }
        }
        self.draw_chrome.end(cx);
        DrawStep::done()
    }

    fn text(&self) -> String {
        self.input.text()
    }

    fn set_text(&mut self, cx: &mut Cx, v: &str) {
        match self.sync_external_text(cx, v) {
            Ok(()) => {}
            Err(ReplaceRangeError::Composing | ReplaceRangeError::Rejected) => {}
            Err(_) => self.set_text_reset(cx, v),
        }
    }

    fn set_disabled(&mut self, cx: &mut Cx, disabled: bool) {
        self.set_enabled(cx, !disabled);
    }

    fn disabled(&self, _cx: &Cx) -> bool {
        !self.enabled
    }
}

impl KitPasswordInputRef {
    pub fn input(&self) -> KitTextInputRef {
        self.borrow().map(|inner| inner.input()).unwrap_or_default()
    }

    pub fn changed(&self, actions: &Actions) -> Option<String> {
        self.borrow()?.input().changed(actions)
    }

    pub fn returned(&self, actions: &Actions) -> Option<(String, KeyModifiers)> {
        self.borrow()?.input().returned(actions)
    }

    pub fn visibility_changed(&self, actions: &Actions) -> Option<bool> {
        let uid = self.borrow()?.uid;
        for action in actions.filter_widget_actions_cast::<KitPasswordInputAction>(uid) {
            if let KitPasswordInputAction::VisibilityChanged(revealed) = action {
                return Some(revealed);
            }
        }
        None
    }

    pub fn is_revealed(&self) -> bool {
        self.borrow().is_some_and(|inner| inner.is_revealed())
    }

    pub fn set_revealed(&self, cx: &mut Cx, revealed: bool) {
        if let Some(mut inner) = self.borrow_mut() {
            inner.set_revealed(cx, revealed);
        }
    }

    pub fn set_mask_on_blur(&self, mask_on_blur: bool) {
        if let Some(mut inner) = self.borrow_mut() {
            inner.set_mask_on_blur(mask_on_blur);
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

    pub fn focus(&self, cx: &mut Cx) {
        if let Some(inner) = self.borrow() {
            inner.focus(cx);
        }
    }

    pub fn focused(&self, cx: &Cx) -> bool {
        self.borrow().is_some_and(|inner| inner.focused(cx))
    }

    pub fn selection(&self) -> Selection {
        self.borrow()
            .map(|inner| inner.selection())
            .unwrap_or_default()
    }

    pub fn set_selection(&self, cx: &mut Cx, selection: Selection) {
        if let Some(inner) = self.borrow() {
            inner.set_selection(cx, selection);
        }
    }

    pub fn selected_text(&self) -> String {
        self.borrow()
            .map(|inner| inner.selected_text())
            .unwrap_or_default()
    }

    pub fn redacted_summary(&self) -> &'static str {
        self.borrow()
            .map(|inner| inner.redacted_summary())
            .unwrap_or("empty")
    }

    pub fn sync_external_text(&self, cx: &mut Cx, new_text: &str) -> Result<(), ReplaceRangeError> {
        if let Some(mut inner) = self.borrow_mut() {
            inner.sync_external_text(cx, new_text)
        } else {
            Ok(())
        }
    }

    pub fn set_text_reset(&self, cx: &mut Cx, text: &str) {
        if let Some(mut inner) = self.borrow_mut() {
            inner.set_text_reset(cx, text);
        }
    }
}
