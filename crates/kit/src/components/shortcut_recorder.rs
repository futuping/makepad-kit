//! Keyboard shortcut recorder (`K-032 KitShortcutRecorder`, `features = ["workbench"]`)
//! aligned with `shadcn/ui` Base (`base-nova` `32px` input surface + `22px` `<kbd>` keycap pill).
//!
//! Captures key combinations while preventing active chords (e.g. `⌘S` / `Ctrl+S` Save) from
//! firing underlying commands, normalizes platform modifiers (`⌃⌥⇧⌘` vs `Ctrl+Alt+Shift+`),
//! previews modifier-only holds, rejects reserved/unmodified keys, cancels cleanly on `Escape`
//! or blur, exposes Clear & Restore Default controls, and delegates conflict resolution
//! (`Override` / `Retry` / `Cancel`) to the host.
use crate::{
    components::command_palette::key_code_to_shortcut_key, makepad_widgets::*, navigation,
};
pub use makepad_kit_model::{
    CommandRegistry, PlatformStyle, RecorderKeyOutcome, RecorderRejectReason, ShortcutChord,
    ShortcutConflict, ShortcutKey, ShortcutRecorderMetrics, ShortcutRecorderState,
};

const MD: ShortcutRecorderMetrics = ShortcutRecorderMetrics::DEFAULT;

#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub enum KitShortcutRecorderAction {
    #[default]
    None,
    RecordingStarted,
    Cancelled,
    Rejected(RecorderRejectReason),
    ConflictDetected(ShortcutConflict),
    Changed(Option<ShortcutChord>),
    RestoredDefault(Option<ShortcutChord>),
}

script_mod! {
    use mod.prelude.widgets_internal.*
    use mod.widgets.*
    let p = mod.kit.palette

    mod.kit.DrawKitRecorderFieldBase = #(DrawKitRecorderField::script_component(vm))
    set_type_default() do #(DrawKitRecorderField::script_shader(vm)){
        ..mod.draw.DrawQuad
    }

    mod.kit.DrawKitKeycapBase = #(DrawKitKeycap::script_component(vm))
    set_type_default() do #(DrawKitKeycap::script_shader(vm)){
        ..mod.draw.DrawQuad
    }

    mod.kit.KitShortcutRecorderBase = #(KitShortcutRecorder::register_widget(vm))
    mod.kit.KitShortcutRecorder = set_type_default() do mod.kit.KitShortcutRecorderBase{
        width: Fill
        height: #(MD.height_px as f64)
        padding: Inset{
            left: #(MD.pad_x_px as f64)
            right: 6.0
            top: 0.0
            bottom: 0.0
        }
        flow: Right
        align: Align{ x: 0.0 y: 0.5 }
        spacing: #(MD.gap_px as f64)
        clip_x: false
        clip_y: false
        visible: true
        enabled: true
        invalid: false
        controlled: false
        command_id: ""
        label: ""
        a11y_name: ""

        fg_color: p.foreground
        muted_color: p.muted
        conflict_color: p.destructive_ink

        clear_btn: mod.kit.KitIconButtonGhost{
            width: 22.0
            height: 22.0
            draw_bg +: { border_radius: 6.0 }
            a11y_name: "Clear shortcut"
            draw_icon +: {
                svg: mod.kit.icons.close
                color: p.muted
            }
        }

        reset_btn: mod.kit.KitButtonGhost{
            height: 22.0
            padding: Inset{ left: 6.0 right: 6.0 top: 0.0 bottom: 0.0 }
            draw_bg +: { border_radius: 6.0 }
            draw_text +: { text_style: mod.kit.medium{ font_size: #(11.5 * 0.75) } }
            text: "Default"
        }

        override_btn: mod.kit.KitButtonDestructive{
            height: 22.0
            padding: Inset{ left: 7.0 right: 7.0 top: 0.0 bottom: 0.0 }
            draw_bg +: { border_radius: 6.0 }
            draw_text +: { text_style: mod.kit.medium{ font_size: #(11.5 * 0.75) } }
            text: "Override"
        }

        retry_btn: mod.kit.KitButtonOutline{
            height: 22.0
            padding: Inset{ left: 7.0 right: 7.0 top: 0.0 bottom: 0.0 }
            draw_bg +: { border_radius: 6.0 }
            draw_text +: { text_style: mod.kit.medium{ font_size: #(11.5 * 0.75) } }
            text: "Retry"
        }

        cancel_conflict_btn: mod.kit.KitButtonGhost{
            height: 22.0
            padding: Inset{ left: 6.0 right: 6.0 top: 0.0 bottom: 0.0 }
            draw_bg +: { border_radius: 6.0 }
            draw_text +: { text_style: mod.kit.medium{ font_size: #(11.5 * 0.75) } }
            text: "Cancel"
        }

        draw_label +: {
            color: p.foreground
            text_style: mod.kit.medium{
                font_size: #(MD.font_px * 0.75)
                line_spacing: 1.0
            }
        }

        draw_keycap_text +: {
            color: p.foreground
            text_style: mod.kit.medium{
                font_size: #(MD.keycap_font_px * 0.75)
                line_spacing: 1.0
            }
        }

        draw_keycap +: {
            border_radius: #(MD.keycap_radius_px as f64)
            fill_color: uniform(p.secondary)
            stroke_color: uniform(p.outline_stroke)

            pixel: fn() {
                let q = self.pos * self.rect_size
                let dpi = max(self.draw_pass.dpi_factor, 0.001)
                let origin = self.rect_pos + self.draw_list.view_shift
                let lo = floor(origin * dpi + vec2(0.5)) / dpi - origin
                let hi = floor((origin + self.rect_size) * dpi + vec2(0.5)) / dpi - origin
                let r = min(self.border_radius, min(hi.x - lo.x, hi.y - lo.y) * 0.5)
                let d = abs(q - (lo + hi) * 0.5) - (hi - lo) * 0.5 + vec2(r)
                let dist = length(max(d, vec2(0.0))) + min(max(d.x, d.y), 0.0) - r
                let outside = clamp(0.5 - dist * dpi, 0.0, 1.0)
                let inside = clamp(0.5 - (dist + 1.0) * dpi, 0.0, 1.0)
                return Pal.premul(self.fill_color) * inside
                    + Pal.premul(self.stroke_color) * (outside - inside)
            }
        }

        draw_bg +: {
            border_radius: #(MD.radius_px as f64)
            fill_color: uniform(p.input_bg)
            fill_disabled: uniform(p.input_disabled_bg)
            stroke_color: uniform(p.input_stroke)
            stroke_focus: uniform(p.ring)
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
                let r = min(self.border_radius, min(hi.x - lo.x, hi.y - lo.y) * 0.5)
                let d = abs(q - (lo + hi) * 0.5) - (hi - lo) * 0.5 + vec2(r)

                let arc = max(d, vec2(0.0))
                let dist = length(arc) + min(max(d.x, d.y), 0.0) - r
                let inv = 0.5 / max(length(arc), 0.0001)
                let round_part = step(0.0001, min(d.x, d.y))
                let out_dist = dist - dist * dist * inv * round_part
                let in_dist = dist + 1.0 - (dist + 1.0) * (dist + 1.0) * inv * round_part
                let derivative = 1.0 / max(length(dFdx(q)), 0.001)
                let aa = if abs(derivative - dpi) < 0.001 { dpi } else { derivative }

                let outside = clamp(0.5 - out_dist * aa, 0.0, 1.0)
                let inside = clamp(0.5 - in_dist * aa, 0.0, 1.0)
                let halo = clamp(0.5 - (dist - 3.0) * aa, 0.0, 1.0) - outside

                let active_ring = max(self.focus, self.recording)
                let base_fill = mix(self.fill_color, self.fill_disabled, self.disabled)
                let normal_border = mix(self.stroke_color, self.stroke_focus, active_ring)
                let border = mix(normal_border, self.invalid_stroke, self.invalid)
                let ring_col = mix(self.halo_color, self.invalid_halo, self.invalid)
                let show_ring = max(active_ring, self.invalid * (1.0 - self.disabled))

                let layers = Pal.premul(base_fill) * inside
                    + Pal.premul(border) * (outside - inside)
                    + Pal.premul(ring_col) * halo * show_ring
                return layers * (1.0 - 0.5 * self.disabled)
            }
        }
    }
}

#[derive(Script, ScriptHook)]
#[repr(C)]
pub struct DrawKitRecorderField {
    #[deref]
    draw_super: DrawQuad,
    #[live(10.0)]
    pub border_radius: f32,
    #[live]
    pub focus: f32,
    #[live]
    pub recording: f32,
    #[live]
    pub disabled: f32,
    #[live]
    pub invalid: f32,
}

#[derive(Script, ScriptHook)]
#[repr(C)]
pub struct DrawKitKeycap {
    #[deref]
    draw_super: DrawQuad,
    #[live(6.0)]
    pub border_radius: f32,
}

#[derive(Script, WidgetRef, WidgetSet, WidgetRegister)]
pub struct KitShortcutRecorder {
    #[uid]
    uid: WidgetUid,
    #[source]
    source: ScriptObjectRef,
    #[walk]
    walk: Walk,
    #[layout]
    layout: Layout,
    #[live]
    draw_bg: DrawKitRecorderField,
    #[live]
    draw_keycap: DrawKitKeycap,
    #[live]
    draw_label: DrawText,
    #[live]
    draw_keycap_text: DrawText,

    #[live(true)]
    pub visible: bool,
    #[live(true)]
    pub enabled: bool,
    #[live(false)]
    pub invalid: bool,
    #[live(false)]
    pub controlled: bool,
    #[live]
    pub command_id: String,
    #[live]
    pub label: String,
    #[live]
    pub a11y_name: ArcStringMut,

    #[live]
    fg_color: Vec4f,
    #[live]
    muted_color: Vec4f,
    #[live]
    conflict_color: Vec4f,

    #[live]
    pub clear_btn: WidgetRef,
    #[live]
    pub reset_btn: WidgetRef,
    #[live]
    pub override_btn: WidgetRef,
    #[live]
    pub retry_btn: WidgetRef,
    #[live]
    pub cancel_conflict_btn: WidgetRef,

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
    platform_override: Option<PlatformStyle>,
    #[rust]
    registry: Option<CommandRegistry>,
    #[rust]
    state: ShortcutRecorderState,
    #[rust]
    focus_visible: bool,
    #[rust]
    pointer_focus_pending: bool,
}

impl WidgetNode for KitShortcutRecorder {
    fn widget_uid(&self) -> WidgetUid {
        self.uid
    }

    fn walk(&mut self, _cx: &mut Cx) -> Walk {
        self.walk
    }

    fn area(&self) -> Area {
        self.draw_bg.area()
    }

    fn visible(&self) -> bool {
        self.visible
    }

    fn set_visible(&mut self, cx: &mut Cx, visible: bool) {
        self.runtime_visible = visible;
        if self.visible != visible {
            self.visible = visible;
            if !visible {
                let _ = self.state.cancel_recording();
            }
            self.redraw(cx);
        }
    }

    fn redraw(&mut self, cx: &mut Cx) {
        self.draw_bg.redraw(cx);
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
            return true;
        }
        for (id, child) in self.named_slots() {
            visit(id, child.clone());
        }
        true
    }

    fn find_widgets_from_point(&self, cx: &Cx, point: DVec2, found: &mut dyn FnMut(&WidgetRef)) {
        if !self.visible {
            return;
        }
        for (_, child) in self.named_slots() {
            child.find_widgets_from_point(cx, point, found);
        }
    }
}

impl ScriptHook for KitShortcutRecorder {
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
            self.seeded = true;
            self.runtime_visible = self.visible;
            self.runtime_enabled = self.enabled;
            self.runtime_invalid = self.invalid;
            self.runtime_controlled = self.controlled;
            if !self.command_id.is_empty() {
                self.state.set_command_id(self.command_id.clone());
            }
        } else if is_reload {
            self.visible = self.runtime_visible;
            self.enabled = self.runtime_enabled;
            self.invalid = self.runtime_invalid;
            self.controlled = self.runtime_controlled;
        } else {
            self.runtime_visible = self.visible;
            self.runtime_enabled = self.enabled;
            self.runtime_invalid = self.invalid;
            self.runtime_controlled = self.controlled;
            if !self.command_id.is_empty() {
                self.state.set_command_id(self.command_id.clone());
            }
        }
        vm.with_cx_mut(|cx| {
            self.sync_slots(cx);
        });
    }
}

impl KitShortcutRecorder {
    fn named_slots(&self) -> [(LiveId, &WidgetRef); 5] {
        [
            (live_id!(clear_btn), &self.clear_btn),
            (live_id!(reset_btn), &self.reset_btn),
            (live_id!(override_btn), &self.override_btn),
            (live_id!(retry_btn), &self.retry_btn),
            (live_id!(cancel_conflict_btn), &self.cancel_conflict_btn),
        ]
    }

    pub fn platform_style(&self) -> PlatformStyle {
        self.platform_override
            .unwrap_or_else(PlatformStyle::current)
    }

    pub fn set_platform_style(&mut self, cx: &mut Cx, style: PlatformStyle) {
        self.platform_override = Some(style);
        self.redraw(cx);
    }

    pub fn enabled(&self) -> bool {
        self.enabled
    }

    pub fn set_enabled(&mut self, cx: &mut Cx, enabled: bool) {
        self.enabled = enabled;
        self.runtime_enabled = enabled;
        if !enabled {
            let _ = self.state.cancel_recording();
            self.focus_visible = false;
            let area = self.draw_bg.area();
            if !area.is_empty() && cx.has_key_focus(area) {
                cx.set_key_focus(Area::Empty);
            }
        }
        self.sync_slots(cx);
        self.redraw(cx);
    }

    pub fn set_registry(&mut self, registry: Option<CommandRegistry>) {
        self.registry = registry;
    }

    pub fn set_bindings(
        &mut self,
        cx: &mut Cx,
        command_id: impl Into<String>,
        default_chord: Option<ShortcutChord>,
        current: Option<ShortcutChord>,
    ) {
        let cid = command_id.into();
        self.command_id = cid.clone();
        self.state.set_command_id(cid);
        self.state.set_default_chord(default_chord);
        self.state.set_current(current);
        self.sync_slots(cx);
        self.redraw(cx);
    }

    /// Echo-free programmatic setter.
    pub fn set_chord(&mut self, cx: &mut Cx, chord: Option<ShortcutChord>) {
        self.state.set_current(chord);
        self.sync_slots(cx);
        self.redraw(cx);
    }

    pub fn chord(&self) -> Option<ShortcutChord> {
        self.state.current()
    }

    pub fn default_chord(&self) -> Option<ShortcutChord> {
        self.state.default_chord()
    }

    pub fn is_recording(&self) -> bool {
        self.state.is_recording()
    }

    pub fn is_capturing(&self) -> bool {
        self.state.is_capturing()
    }

    pub fn pending_conflict(&self) -> Option<&ShortcutConflict> {
        self.state.pending_conflict()
    }

    pub fn display_text(&self) -> String {
        self.state.display_badge(self.platform_style())
    }

    pub fn start_recording(&mut self, cx: &mut Cx) {
        if !self.enabled || !self.visible {
            return;
        }
        self.state.start_recording();
        let area = self.draw_bg.area();
        if !area.is_empty() {
            cx.set_key_focus(area);
        }
        self.sync_slots(cx);
        cx.widget_action(self.uid, KitShortcutRecorderAction::RecordingStarted);
        self.redraw(cx);
    }

    pub fn cancel_recording(&mut self, cx: &mut Cx) {
        if self.state.cancel_recording() {
            self.sync_slots(cx);
            cx.widget_action(self.uid, KitShortcutRecorderAction::Cancelled);
            self.redraw(cx);
        }
    }

    pub fn confirm_conflict_override(&mut self, cx: &mut Cx) -> Option<ShortcutChord> {
        let candidate = self.state.pending_conflict().map(|c| c.candidate)?;
        let out = if self.controlled {
            self.state.cancel_recording();
            Some(candidate)
        } else {
            self.state.confirm_override()
        };
        if let Some(ch) = out {
            self.sync_slots(cx);
            cx.widget_action(self.uid, KitShortcutRecorderAction::Changed(Some(ch)));
            self.redraw(cx);
        }
        out
    }

    pub fn clear(&mut self, cx: &mut Cx) {
        if self.controlled {
            cx.widget_action(self.uid, KitShortcutRecorderAction::Changed(None));
            return;
        }
        if self.state.clear() {
            self.sync_slots(cx);
            cx.widget_action(self.uid, KitShortcutRecorderAction::Changed(None));
            self.redraw(cx);
        }
    }

    pub fn restore_default(&mut self, cx: &mut Cx) {
        let def = self.state.default_chord();
        if !self.controlled {
            let _ = self.state.restore_default();
        }
        self.sync_slots(cx);
        cx.widget_action(self.uid, KitShortcutRecorderAction::RestoredDefault(def));
        cx.widget_action(self.uid, KitShortcutRecorderAction::Changed(def));
        self.redraw(cx);
    }

    pub fn focus(&self, cx: &mut Cx) {
        if self.enabled && self.visible {
            let area = self.draw_bg.area();
            if !area.is_empty() {
                cx.set_key_focus(area);
            }
        }
    }

    fn has_child_button_focus(&self, cx: &Cx) -> bool {
        self.named_slots().iter().any(|(_, w)| {
            let a = w.area();
            !a.is_empty() && cx.has_key_focus(a)
        })
    }

    fn sync_slots(&mut self, cx: &mut Cx) {
        let has_conflict = self.state.pending_conflict().is_some();
        let recording = self.state.is_recording();
        let show_clear =
            self.enabled && !has_conflict && !recording && self.state.current().is_some();
        let show_reset = self.enabled
            && !has_conflict
            && !recording
            && self.state.current() != self.state.default_chord();

        self.clear_btn.set_visible(cx, show_clear);
        self.reset_btn.set_visible(cx, show_reset);
        self.override_btn
            .set_visible(cx, has_conflict && self.enabled);
        self.retry_btn.set_visible(cx, has_conflict && self.enabled);
        self.cancel_conflict_btn
            .set_visible(cx, has_conflict && self.enabled);
    }

    pub fn changed(&self, actions: &Actions) -> Option<Option<ShortcutChord>> {
        for act in actions.filter_widget_actions_cast::<KitShortcutRecorderAction>(self.uid) {
            if let KitShortcutRecorderAction::Changed(ch) = act {
                return Some(ch);
            }
        }
        None
    }

    pub fn conflict_detected(&self, actions: &Actions) -> Option<ShortcutConflict> {
        for act in actions.filter_widget_actions_cast::<KitShortcutRecorderAction>(self.uid) {
            if let KitShortcutRecorderAction::ConflictDetected(c) = act {
                return Some(c);
            }
        }
        None
    }

    pub fn cancelled(&self, actions: &Actions) -> bool {
        actions
            .filter_widget_actions_cast::<KitShortcutRecorderAction>(self.uid)
            .any(|a| matches!(a, KitShortcutRecorderAction::Cancelled))
    }
}

impl Widget for KitShortcutRecorder {
    fn semantics(&self, cx: &Cx, node: &mut a11y_tree::Node) {
        node.role = a11y_tree::Role::Button;
        node.states.set(a11y_tree::States::HIDDEN, !self.visible);
        node.states
            .set(a11y_tree::States::FOCUSABLE, self.enabled && self.visible);
        node.states.set(a11y_tree::States::DISABLED, !self.enabled);
        node.states.set(
            a11y_tree::States::FOCUSED,
            self.enabled
                && !self.draw_bg.area().is_empty()
                && cx.has_key_focus(self.draw_bg.area()),
        );
        node.states.set(
            a11y_tree::States::INVALID,
            self.invalid || self.state.pending_conflict().is_some(),
        );
        if self.enabled && self.visible {
            node.actions.insert(a11y_tree::Actions::FOCUS);
            if !self.state.is_capturing() {
                node.actions.insert(a11y_tree::Actions::PRESS);
            }
        }
        let custom = self.a11y_name.as_ref();
        let name = if !custom.is_empty() {
            custom
        } else if !self.label.is_empty() {
            self.label.as_str()
        } else {
            "Shortcut recorder"
        };
        makepad_platform::a11y::set_string(&mut node.name, name);
        makepad_platform::a11y::set_string(&mut node.value, &self.display_text());
    }

    fn handle_action(
        &mut self,
        cx: &mut Cx,
        action: &a11y_tree::ActionRequest,
        _scope: &mut Scope,
    ) -> a11y_tree::ActionResult {
        if !self.visible {
            return a11y_tree::ActionResult::Unhandled;
        }
        if !self.enabled {
            return a11y_tree::ActionResult::Disabled;
        }
        match action.action {
            a11y_tree::Actions::FOCUS => {
                navigation::set_keyboard_modality(cx, true);
                self.focus_visible = true;
                self.focus(cx);
                a11y_tree::ActionResult::Handled
            }
            a11y_tree::Actions::PRESS => {
                self.start_recording(cx);
                a11y_tree::ActionResult::Handled
            }
            _ => a11y_tree::ActionResult::Unhandled,
        }
    }

    fn is_interactive(&self) -> bool {
        self.enabled && self.visible
    }

    fn handle_event(&mut self, cx: &mut Cx, event: &Event, scope: &mut Scope) {
        if !self.visible {
            return;
        }
        let area = self.draw_bg.area();

        // 1. Focus & blur cancellation
        if matches!(
            event,
            Event::WindowLostFocus(_) | Event::Pause | Event::Background
        ) && self.state.is_recording()
        {
            if self.state.on_blur() {
                self.sync_slots(cx);
                cx.widget_action(self.uid, KitShortcutRecorderAction::Cancelled);
                self.redraw(cx);
            }
            return;
        }
        if let Event::KeyFocus(kf) = event {
            if !area.is_empty() && kf.focus == area {
                let from_pointer = std::mem::take(&mut self.pointer_focus_pending);
                self.focus_visible = !from_pointer && navigation::is_keyboard_modality(cx);
                self.redraw(cx);
            } else if !area.is_empty() && kf.prev == area {
                self.pointer_focus_pending = false;
                self.focus_visible = false;
                // Only cancel recording on blur if focus moved outside our inline conflict buttons!
                if self.state.is_recording() && !self.has_child_button_focus(cx) {
                    let _ = self.state.on_blur();
                    self.sync_slots(cx);
                    cx.widget_action(self.uid, KitShortcutRecorderAction::Cancelled);
                }
                self.redraw(cx);
            }
        }
        if !self.enabled {
            return;
        }

        // 2. Inline trailing buttons (`clear_btn`, `reset_btn`, `override_btn`, `retry_btn`, `cancel_conflict_btn`)
        let btn_acts = cx.capture_actions(|cx| {
            for (_, child) in self.named_slots() {
                if child.visible() {
                    child.handle_event(cx, event, scope);
                }
            }
        });
        let clear_clicked = self.clear_btn.as_button().clicked(&btn_acts);
        let reset_clicked = self.reset_btn.as_button().clicked(&btn_acts);
        let override_clicked = self.override_btn.as_button().clicked(&btn_acts);
        let retry_clicked = self.retry_btn.as_button().clicked(&btn_acts);
        let cancel_clicked = self.cancel_conflict_btn.as_button().clicked(&btn_acts);
        cx.extend_actions(btn_acts);

        if clear_clicked {
            self.clear(cx);
            return;
        }
        if reset_clicked {
            self.restore_default(cx);
            return;
        }
        if override_clicked {
            let _ = self.confirm_conflict_override(cx);
            return;
        }
        if retry_clicked {
            self.state.retry_recording();
            self.focus(cx);
            self.sync_slots(cx);
            cx.widget_action(self.uid, KitShortcutRecorderAction::RecordingStarted);
            self.redraw(cx);
            return;
        }
        if cancel_clicked {
            self.cancel_recording(cx);
            self.focus(cx);
            return;
        }

        // 3. Key capture when focused or actively recording
        let has_focus = !area.is_empty() && cx.has_key_focus(area);
        if self.state.is_capturing() || has_focus {
            if let Event::KeyDown(ke) = event {
                if self.state.is_capturing() {
                    let base_key = key_code_to_shortcut_key(ke.key_code);
                    let pre_current = self.state.current();
                    let outcome = self.state.on_key_down(
                        self.platform_style(),
                        self.registry.as_ref(),
                        ke.modifiers.logo,
                        ke.modifiers.control,
                        ke.modifiers.alt,
                        ke.modifiers.shift,
                        base_key,
                        ke.is_repeat,
                    );
                    match outcome {
                        RecorderKeyOutcome::Ignored(_) => {}
                        RecorderKeyOutcome::PendingModifiers(_) => {
                            self.redraw(cx);
                        }
                        RecorderKeyOutcome::Rejected(reason) => {
                            cx.widget_action(self.uid, KitShortcutRecorderAction::Rejected(reason));
                            self.redraw(cx);
                        }
                        RecorderKeyOutcome::Cancelled => {
                            self.sync_slots(cx);
                            cx.widget_action(self.uid, KitShortcutRecorderAction::Cancelled);
                            self.redraw(cx);
                        }
                        RecorderKeyOutcome::ConflictDetected(conflict) => {
                            self.sync_slots(cx);
                            cx.widget_action(
                                self.uid,
                                KitShortcutRecorderAction::ConflictDetected(conflict),
                            );
                            self.redraw(cx);
                        }
                        RecorderKeyOutcome::Committed(new_chord) => {
                            if self.controlled {
                                self.state.set_current(pre_current);
                            }
                            self.sync_slots(cx);
                            cx.widget_action(
                                self.uid,
                                KitShortcutRecorderAction::Changed(new_chord),
                            );
                            self.redraw(cx);
                        }
                    }
                    return;
                } else if !ke.is_repeat
                    && matches!(
                        ke.key_code,
                        KeyCode::ReturnKey | KeyCode::NumpadEnter | KeyCode::Space
                    )
                {
                    self.start_recording(cx);
                    return;
                }
            }
            if let Event::KeyUp(ke) = event {
                if self.state.is_recording() {
                    let _ = self.state.on_modifier_change(
                        self.platform_style(),
                        ke.modifiers.logo,
                        ke.modifiers.control,
                        ke.modifiers.alt,
                        ke.modifiers.shift,
                    );
                    self.redraw(cx);
                }
            }
        }

        // 4. Pointer click on main field starts recording (unless click landed on a trailing button!)
        match event.hits(cx, area) {
            Hit::FingerHoverIn(_) => {
                cx.set_cursor(MouseCursor::Hand);
            }
            Hit::FingerDown(fe) if fe.is_primary_hit() => {
                let over_btn = self
                    .named_slots()
                    .iter()
                    .any(|(_, b)| b.visible() && b.area().rect(cx).contains(fe.abs));
                if !over_btn {
                    self.pointer_focus_pending = true;
                    navigation::set_keyboard_modality(cx, false);
                    cx.set_key_focus(area);
                }
            }
            Hit::FingerUp(fe) if fe.is_primary_hit() && fe.is_over && !fe.cancelled => {
                let over_btn = self
                    .named_slots()
                    .iter()
                    .any(|(_, b)| b.visible() && b.area().rect(cx).contains(fe.abs));
                if !over_btn && !self.state.is_capturing() {
                    self.start_recording(cx);
                }
            }
            _ => {}
        }
    }

    fn draw_walk(&mut self, cx: &mut Cx2d, scope: &mut Scope, walk: Walk) -> DrawStep {
        if !self.visible {
            return DrawStep::done();
        }
        self.sync_slots(cx.cx);

        let area_before = self.draw_bg.area();
        let has_focus = self.enabled
            && !area_before.is_empty()
            && cx.has_key_focus(area_before)
            && self.focus_visible;
        let has_conflict = self.state.pending_conflict().is_some();

        self.draw_bg.focus = if has_focus { 1.0 } else { 0.0 };
        self.draw_bg.recording = if self.state.is_recording() { 1.0 } else { 0.0 };
        self.draw_bg.disabled = if self.enabled { 0.0 } else { 1.0 };
        self.draw_bg.invalid = if self.invalid || has_conflict {
            1.0
        } else {
            0.0
        };

        self.draw_label.color = if self.enabled {
            self.fg_color
        } else {
            self.muted_color
        };
        self.draw_keycap_text.color = if has_conflict {
            self.conflict_color
        } else if self.state.current().is_none() && !self.state.is_recording() {
            self.muted_color
        } else {
            self.fg_color
        };

        self.draw_bg.begin(cx, walk, self.layout);

        // Defer left label + keycap slot so trailing Clear / Default / Conflict buttons
        // sit strictly inside the right border without ever overflowing!
        let deferred = cx.defer_walk_turtle(Walk::fill_fit());

        for (_, child) in self.named_slots() {
            if child.visible() {
                let cw = child.walk(cx.cx);
                let _ = child.draw_walk(cx, scope, cw);
            }
        }

        let left_box = deferred.map_or(Walk::fit(), |mut dw| dw.resolve(cx));
        let max_left_w = match left_box.width {
            Size::Fixed(w) => Some(w),
            _ => None,
        };
        cx.begin_turtle(
            Walk {
                height: Size::fit(),
                ..left_box
            },
            Layout {
                flow: Flow::right(),
                align: Align { x: 0.0, y: 0.5 },
                spacing: 8.0,
                clip_x: true,
                clip_y: false,
                ..Default::default()
            },
        );
        let mut used_label_w = 0.0;
        if !self.label.is_empty() {
            let label_laid =
                self.draw_label
                    .layout(cx, 0.0, 0.0, None, false, Align::default(), &self.label);
            used_label_w = label_laid.size_in_lpxs.width as f64 + 8.0;
            self.draw_label
                .draw_walk_laidout(cx, Walk::fit(), &label_laid);
        }
        let badge_full = self.display_text();
        let pad_x = MD.keycap_pad_x_px as f64;
        let max_cap_text_w = max_left_w.map(|w| (w - used_label_w - 2.0 * pad_x - 2.0).max(24.0));
        let mut badge_vis = badge_full;
        let mut laid =
            self.draw_keycap_text
                .layout(cx, 0.0, 0.0, None, false, Align::default(), &badge_vis);
        if let Some(limit) = max_cap_text_w {
            if (laid.size_in_lpxs.width as f64) > limit {
                let chars: Vec<char> = badge_vis.chars().collect();
                let mut hi = chars.len();
                while hi > 1 {
                    hi -= 1;
                    let cand: String = chars[..hi].iter().collect::<String>() + "…";
                    let cand_laid = self.draw_keycap_text.layout(
                        cx,
                        0.0,
                        0.0,
                        None,
                        false,
                        Align::default(),
                        &cand,
                    );
                    if (cand_laid.size_in_lpxs.width as f64) <= limit || hi == 1 {
                        badge_vis = cand;
                        laid = cand_laid;
                        break;
                    }
                }
            }
        }
        let _ = badge_vis;
        let text_h = laid.size_in_lpxs.height as f64;
        let cap_h = MD.keycap_height_px as f64;
        self.draw_keycap.begin(
            cx,
            Walk {
                width: Size::fit(),
                height: Size::Fixed(cap_h),
                ..Default::default()
            },
            Layout {
                padding: Inset {
                    left: pad_x,
                    right: pad_x,
                    top: ((cap_h - text_h) * 0.5).max(0.0),
                    bottom: 0.0,
                },
                align: Align { x: 0.5, y: 0.0 },
                clip_x: false,
                clip_y: false,
                ..Default::default()
            },
        );
        self.draw_keycap_text
            .draw_walk_laidout(cx, Walk::fit(), &laid);
        self.draw_keycap.end(cx);
        cx.end_turtle();

        self.draw_bg.end(cx);

        if self.enabled && self.state.pending_conflict().is_none() {
            cx.add_nav_stop(self.draw_bg.area(), NavRole::TextInput, Inset::default());
        }
        DrawStep::done()
    }
}

impl KitShortcutRecorderRef {
    pub fn set_platform_style(&self, cx: &mut Cx, style: PlatformStyle) {
        if let Some(mut r) = self.borrow_mut() {
            r.set_platform_style(cx, style);
        }
    }

    pub fn set_enabled(&self, cx: &mut Cx, enabled: bool) {
        if let Some(mut r) = self.borrow_mut() {
            r.set_enabled(cx, enabled);
        }
    }

    pub fn set_registry(&self, registry: Option<CommandRegistry>) {
        if let Some(mut r) = self.borrow_mut() {
            r.set_registry(registry);
        }
    }

    pub fn set_bindings(
        &self,
        cx: &mut Cx,
        command_id: impl Into<String>,
        default_chord: Option<ShortcutChord>,
        current: Option<ShortcutChord>,
    ) {
        if let Some(mut r) = self.borrow_mut() {
            r.set_bindings(cx, command_id, default_chord, current);
        }
    }

    pub fn set_chord(&self, cx: &mut Cx, chord: Option<ShortcutChord>) {
        if let Some(mut r) = self.borrow_mut() {
            r.set_chord(cx, chord);
        }
    }

    pub fn chord(&self) -> Option<ShortcutChord> {
        self.borrow().and_then(|r| r.chord())
    }

    pub fn default_chord(&self) -> Option<ShortcutChord> {
        self.borrow().and_then(|r| r.default_chord())
    }

    pub fn display_text(&self) -> String {
        self.borrow().map_or_else(String::new, |r| r.display_text())
    }

    pub fn is_recording(&self) -> bool {
        self.borrow().is_some_and(|r| r.is_recording())
    }

    pub fn is_capturing(&self) -> bool {
        self.borrow().is_some_and(|r| r.is_capturing())
    }

    pub fn pending_conflict(&self) -> Option<ShortcutConflict> {
        self.borrow().and_then(|r| r.pending_conflict().cloned())
    }

    pub fn start_recording(&self, cx: &mut Cx) {
        if let Some(mut r) = self.borrow_mut() {
            r.start_recording(cx);
        }
    }

    pub fn cancel_recording(&self, cx: &mut Cx) {
        if let Some(mut r) = self.borrow_mut() {
            r.cancel_recording(cx);
        }
    }

    pub fn confirm_conflict_override(&self, cx: &mut Cx) -> Option<ShortcutChord> {
        self.borrow_mut()
            .and_then(|mut r| r.confirm_conflict_override(cx))
    }

    pub fn clear(&self, cx: &mut Cx) {
        if let Some(mut r) = self.borrow_mut() {
            r.clear(cx);
        }
    }

    pub fn restore_default(&self, cx: &mut Cx) {
        if let Some(mut r) = self.borrow_mut() {
            r.restore_default(cx);
        }
    }

    pub fn focus(&self, cx: &mut Cx) {
        if let Some(r) = self.borrow() {
            r.focus(cx);
        }
    }

    pub fn changed(&self, actions: &Actions) -> Option<Option<ShortcutChord>> {
        self.borrow().and_then(|r| r.changed(actions))
    }

    pub fn conflict_detected(&self, actions: &Actions) -> Option<ShortcutConflict> {
        self.borrow().and_then(|r| r.conflict_detected(actions))
    }

    pub fn cancelled(&self, actions: &Actions) -> bool {
        self.borrow().is_some_and(|r| r.cancelled(actions))
    }
}
