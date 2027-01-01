//! Status & count pill (`K-025 KitBadge`, `features = ["feedback"]`) aligned with
//! `shadcn/ui` Base (`base-nova` `h-5` `20px` pill, `px-2` `8px`, `12px` Geist Medium).
//!
//! Supports zero-value display policy (`ShowZero` / `HideZero`), numeric `max_count`
//! overflow formatting (`"99+"` visually while exposing the exact count in `a11y`),
//! single-line ellipsis truncation preserving full accessible copy, static non-Tab
//! status badges (`is_interactive() == false`), and interactive button badges
//! (`KitBadgeButton`, `Role::Button`, `:focus-visible` `3px` ring).
use crate::{makepad_widgets::*, navigation};
pub use makepad_kit_model::{
    resolve_badge_display, BadgeDisplay, BadgeMetrics, BadgeVariant, BadgeZeroPolicy,
};

const MD: BadgeMetrics = BadgeMetrics::DEFAULT;

#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub enum KitBadgeAction {
    #[default]
    None,
    Clicked,
}

script_mod! {
    use mod.prelude.widgets_internal.*
    use mod.widgets.*
    let p = mod.kit.palette

    mod.kit.DrawKitBadgePillBase = #(DrawKitBadgePill::script_component(vm))
    set_type_default() do #(DrawKitBadgePill::script_shader(vm)){
        ..mod.draw.DrawQuad
    }

    mod.kit.KitBadgeBase = #(KitBadge::register_widget(vm))
    mod.kit.KitBadge = set_type_default() do mod.kit.KitBadgeBase{
        width: Fit
        height: #(MD.height_px as f64)
        padding: Inset{
            left: #(MD.pad_x_px as f64)
            right: #(MD.pad_x_px as f64)
            top: 0.0
            bottom: 0.0
        }
        align: Align{ x: 0.5 y: 0.5 }
        clip_x: false
        clip_y: false
        visible: true
        enabled: true
        interactive: false
        has_count: false
        count: 0
        max_count: 99
        hide_zero: false
        max_width: #(MD.max_width_px as f64)
        text: ""
        a11y_prefix: ""
        text_color: p.primary_ink
        text_color_disabled: p.muted

        draw_selection +: {
            draw_call_group: @selection
            color: p.selection
        }

        draw_text +: {
            color: p.primary_ink
            text_style: mod.kit.medium{
                font_size: #(MD.font_px * 0.75)
                line_spacing: 1.0
            }
        }

        draw_bg +: {
            border_radius: #(MD.radius_px as f64)
            border_width: 0.0
            fill_color: uniform(p.primary)
            hover_color: uniform(p.primary_hover)
            stroke_color: uniform(#0000)
            stroke_focus: uniform(p.ring)
            halo_color: uniform(p.halo)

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
                let bw = max(self.border_width, self.focus)
                let in_dist = dist + bw - (dist + bw) * (dist + bw) * inv * round_part
                let derivative = 1.0 / max(length(dFdx(q)), 0.001)
                let aa = if abs(derivative - dpi) < 0.001 { dpi } else { derivative }

                let outside = clamp(0.5 - out_dist * aa, 0.0, 1.0)
                let inside = if bw > 0.01 {
                    clamp(0.5 - in_dist * aa, 0.0, 1.0)
                } else {
                    outside
                }
                let halo = clamp(0.5 - (dist - 3.0) * aa, 0.0, 1.0) - outside

                let face = mix(self.fill_color, self.hover_color, self.hover * (1.0 - self.disabled))
                let border_col = mix(self.stroke_color, self.stroke_focus, self.focus)

                let layers = Pal.premul(face) * inside
                    + Pal.premul(border_col) * (outside - inside)
                    + Pal.premul(self.halo_color) * halo * self.focus
                return layers * (1.0 - 0.45 * self.disabled)
            }
        }
    }

    mod.kit.KitBadgeSecondary = mod.kit.KitBadge{
        text_color: p.secondary_ink
        draw_selection +: {
            draw_call_group: @selection
            color: p.selection
        }

        draw_text +: { color: p.secondary_ink }
        draw_bg +: {
            fill_color: uniform(p.secondary)
            hover_color: uniform(p.secondary_hover)
        }
    }

    mod.kit.KitBadgeOutline = mod.kit.KitBadge{
        text_color: p.foreground
        draw_selection +: {
            draw_call_group: @selection
            color: p.selection
        }

        draw_text +: { color: p.foreground }
        draw_bg +: {
            border_width: 1.0
            fill_color: uniform(p.outline)
            hover_color: uniform(p.outline_hover)
            stroke_color: uniform(p.outline_stroke)
        }
    }

    mod.kit.KitBadgeDestructive = mod.kit.KitBadge{
        text_color: p.destructive_ink
        draw_selection +: {
            draw_call_group: @selection
            color: p.selection
        }

        draw_text +: { color: p.destructive_ink }
        draw_bg +: {
            fill_color: uniform(p.destructive)
            hover_color: uniform(p.destructive_hover)
            stroke_focus: uniform(p.destructive_ink)
            halo_color: uniform(p.destructive_ring)
        }
    }

    mod.kit.KitBadgeButton = mod.kit.KitBadgeSecondary{
        interactive: true
    }
}

#[derive(Script, ScriptHook)]
#[repr(C)]
pub struct DrawKitBadgePill {
    #[deref]
    draw_super: DrawQuad,
    #[live(10.0)]
    pub border_radius: f32,
    #[live(0.0)]
    pub border_width: f32,
    #[live]
    pub hover: f32,
    #[live]
    pub focus: f32,
    #[live]
    pub disabled: f32,
}

#[derive(Script, WidgetRef, WidgetSet, WidgetRegister)]
pub struct KitBadge {
    #[uid]
    uid: WidgetUid,
    #[source]
    source: ScriptObjectRef,
    #[walk]
    walk: Walk,
    #[layout]
    layout: Layout,
    #[live]
    draw_bg: DrawKitBadgePill,
    #[live]
    draw_selection: DrawColor,
    #[live]
    draw_text: DrawText,

    #[live(true)]
    pub visible: bool,
    #[live(true)]
    pub enabled: bool,
    #[live(false)]
    pub interactive: bool,
    #[live(false)]
    pub has_count: bool,
    #[live(0)]
    pub count: u64,
    #[live(99)]
    pub max_count: u64,
    #[live(false)]
    pub hide_zero: bool,
    #[live(180.0)]
    pub max_width: f64,
    #[live]
    pub text: String,
    #[live]
    pub a11y_prefix: String,
    #[live]
    text_color: Vec4f,
    #[live]
    text_color_disabled: Vec4f,

    #[rust]
    seeded: bool,
    #[rust]
    runtime_visible: bool,
    #[rust]
    runtime_enabled: bool,
    #[rust]
    runtime_interactive: bool,
    #[rust]
    runtime_has_count: bool,
    #[rust]
    runtime_count: u64,
    #[rust]
    runtime_max_count: u64,
    #[rust]
    runtime_hide_zero: bool,
    #[rust]
    runtime_max_width: f64,
    #[rust]
    hovered: bool,
    #[rust]
    focus_visible: bool,
    #[rust]
    pointer_focus_pending: bool,
    #[rust]
    text_spans: crate::selection::LaidoutSpanGroup,
}

impl WidgetNode for KitBadge {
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
            self.redraw(cx);
        }
    }

    fn redraw(&mut self, cx: &mut Cx) {
        self.draw_bg.redraw(cx);
    }

    fn selection_text_len(&self) -> usize {
        self.text_spans
            .text_len(!self.interactive && self.is_effectively_visible())
    }

    fn selection_point_to_char_index(&self, cx: &Cx, abs: DVec2) -> Option<usize> {
        self.text_spans.point_to_char_index(
            cx,
            !self.interactive && self.is_effectively_visible(),
            None,
            abs,
        )
    }

    fn selection_set(&mut self, anchor: usize, cursor: usize) {
        self.text_spans.set_selection(anchor, cursor);
    }

    fn selection_clear(&mut self) {
        self.text_spans.clear_selection();
    }

    fn selection_select_all(&mut self) {
        self.text_spans.select_all();
    }

    fn selection_get_text_for_range(&self, start: usize, end: usize) -> String {
        self.text_spans.get_text_for_range(start, end)
    }

    fn selection_get_full_text(&self) -> String {
        self.text_spans
            .get_full_text(!self.interactive && self.is_effectively_visible())
    }
}

impl ScriptHook for KitBadge {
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
            self.runtime_enabled = self.enabled;
            self.runtime_interactive = self.interactive;
            self.runtime_has_count = self.has_count;
            self.runtime_count = self.count;
            self.runtime_max_count = self.max_count;
            self.runtime_hide_zero = self.hide_zero;
            self.runtime_max_width = self.max_width;
        } else if is_reload {
            self.visible = self.runtime_visible;
            self.enabled = self.runtime_enabled;
            self.interactive = self.runtime_interactive;
            self.has_count = self.runtime_has_count;
            self.count = self.runtime_count;
            self.max_count = self.runtime_max_count;
            self.hide_zero = self.runtime_hide_zero;
            self.max_width = self.runtime_max_width;
        } else {
            self.runtime_visible = self.visible;
            self.runtime_enabled = self.enabled;
            self.runtime_interactive = self.interactive;
            self.runtime_has_count = self.has_count;
            self.runtime_count = self.count;
            self.runtime_max_count = self.max_count;
            self.runtime_hide_zero = self.hide_zero;
            self.runtime_max_width = self.max_width;
        }
    }
}

impl KitBadge {
    pub fn display(&self) -> BadgeDisplay {
        let cnt = self.has_count.then_some(self.count);
        let policy = if self.hide_zero {
            BadgeZeroPolicy::HideZero
        } else {
            BadgeZeroPolicy::ShowZero
        };
        resolve_badge_display(&self.text, cnt, self.max_count, policy, &self.a11y_prefix)
    }

    pub fn is_effectively_visible(&self) -> bool {
        self.visible && self.display().visible
    }

    pub fn set_count(&mut self, cx: &mut Cx, count: u64) {
        self.has_count = true;
        self.runtime_has_count = true;
        self.count = count;
        self.runtime_count = count;
        self.draw_bg.redraw(cx);
    }

    pub fn clear_count(&mut self, cx: &mut Cx) {
        self.has_count = false;
        self.runtime_has_count = false;
        self.draw_bg.redraw(cx);
    }

    pub fn set_zero_policy(&mut self, cx: &mut Cx, policy: BadgeZeroPolicy) {
        let hide = policy == BadgeZeroPolicy::HideZero;
        self.hide_zero = hide;
        self.runtime_hide_zero = hide;
        self.draw_bg.redraw(cx);
    }

    pub fn set_max_count(&mut self, cx: &mut Cx, max_count: u64) {
        self.max_count = max_count;
        self.runtime_max_count = max_count;
        self.draw_bg.redraw(cx);
    }

    pub fn set_enabled(&mut self, cx: &mut Cx, enabled: bool) {
        self.enabled = enabled;
        self.runtime_enabled = enabled;
        if !enabled {
            self.hovered = false;
            self.focus_visible = false;
            let area = self.draw_bg.area();
            if !area.is_empty() && cx.has_key_focus(area) {
                cx.set_key_focus(Area::Empty);
            }
        }
        self.draw_bg.redraw(cx);
    }

    pub fn set_interactive(&mut self, cx: &mut Cx, interactive: bool) {
        self.interactive = interactive;
        self.runtime_interactive = interactive;
        if !interactive {
            self.hovered = false;
            self.focus_visible = false;
            let area = self.draw_bg.area();
            if !area.is_empty() && cx.has_key_focus(area) {
                cx.set_key_focus(Area::Empty);
            }
        }
        self.draw_bg.redraw(cx);
    }

    pub fn focus(&self, cx: &mut Cx) {
        if self.interactive && self.enabled && self.is_effectively_visible() {
            let area = self.draw_bg.area();
            if !area.is_empty() {
                cx.set_key_focus(area);
            }
        }
    }

    pub fn clicked(&self, actions: &Actions) -> bool {
        actions
            .filter_widget_actions_cast::<KitBadgeAction>(self.uid)
            .any(|a| matches!(a, KitBadgeAction::Clicked))
    }

    fn truncate_to_width(&mut self, cx: &mut Cx2d, raw: &str, max_inner_w: f64) -> String {
        if max_inner_w <= 0.0 || raw.is_empty() {
            return raw.to_owned();
        }
        let full = self
            .draw_text
            .layout(cx, 0.0, 0.0, None, false, Align::default(), raw);
        if (full.size_in_lpxs.width as f64) <= max_inner_w + 0.5 {
            return raw.to_owned();
        }
        let mut chars: Vec<char> = raw.chars().collect();
        while !chars.is_empty() {
            chars.pop();
            let cand: String = chars.iter().collect::<String>() + "…";
            let laid = self
                .draw_text
                .layout(cx, 0.0, 0.0, None, false, Align::default(), &cand);
            if (laid.size_in_lpxs.width as f64) <= max_inner_w + 0.5 {
                return cand;
            }
        }
        "…".to_owned()
    }
}

impl Widget for KitBadge {
    fn semantics(&self, cx: &Cx, node: &mut a11y_tree::Node) {
        let disp = self.display();
        if self.interactive {
            node.role = a11y_tree::Role::Button;
            let focusable = self.enabled && disp.visible && self.visible;
            node.states.set(a11y_tree::States::FOCUSABLE, focusable);
            node.states.set(
                a11y_tree::States::FOCUSED,
                focusable
                    && !self.draw_bg.area().is_empty()
                    && cx.has_key_focus(self.draw_bg.area()),
            );
            node.states.set(a11y_tree::States::DISABLED, !self.enabled);
            if focusable {
                node.actions
                    .insert(a11y_tree::Actions::PRESS | a11y_tree::Actions::FOCUS);
            }
        } else {
            node.role = a11y_tree::Role::Status;
            node.states.set(a11y_tree::States::FOCUSABLE, false);
        }
        node.states
            .set(a11y_tree::States::HIDDEN, !self.visible || !disp.visible);
        if !disp.a11y_label.is_empty() {
            makepad_platform::a11y::set_string(&mut node.name, &disp.a11y_label);
        }
        if self.has_count && disp.visible {
            let exact = self.count.to_string();
            makepad_platform::a11y::set_string(&mut node.value, &exact);
        }
    }

    fn handle_action(
        &mut self,
        cx: &mut Cx,
        action: &a11y_tree::ActionRequest,
        _scope: &mut Scope,
    ) -> a11y_tree::ActionResult {
        use a11y_tree::{ActionResult, Actions as A};
        if !self.interactive || !self.is_effectively_visible() {
            return ActionResult::Unhandled;
        }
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
            A::PRESS => {
                cx.widget_action(self.uid, KitBadgeAction::Clicked);
                ActionResult::Handled
            }
            _ => ActionResult::Unhandled,
        }
    }

    fn is_interactive(&self) -> bool {
        self.interactive && self.enabled && self.is_effectively_visible()
    }

    fn handle_event(&mut self, cx: &mut Cx, event: &Event, _scope: &mut Scope) {
        if !self.interactive || !self.is_effectively_visible() {
            return;
        }
        let area = self.draw_bg.area();
        if let Event::KeyFocus(kf) = event {
            if !area.is_empty() && kf.focus == area {
                let from_pointer = std::mem::take(&mut self.pointer_focus_pending);
                self.focus_visible = !from_pointer && navigation::is_keyboard_modality(cx);
                self.draw_bg.redraw(cx);
            } else if !area.is_empty() && kf.prev == area {
                self.pointer_focus_pending = false;
                self.focus_visible = false;
                self.draw_bg.redraw(cx);
            }
        }
        if !self.enabled {
            return;
        }

        if !area.is_empty() && cx.has_key_focus(area) {
            if let Event::KeyDown(ke) = event {
                if !ke.is_repeat
                    && matches!(
                        ke.key_code,
                        KeyCode::Space | KeyCode::ReturnKey | KeyCode::NumpadEnter
                    )
                {
                    cx.widget_action(self.uid, KitBadgeAction::Clicked);
                    return;
                }
            }
        }

        match event.hits(cx, area) {
            Hit::FingerHoverIn(_) => {
                cx.set_cursor(MouseCursor::Hand);
                if !self.hovered {
                    self.hovered = true;
                    self.draw_bg.redraw(cx);
                }
            }
            Hit::FingerHoverOut(_) => {
                if self.hovered {
                    self.hovered = false;
                    self.draw_bg.redraw(cx);
                }
            }
            Hit::FingerDown(fe) if fe.is_primary_hit() => {
                self.pointer_focus_pending = true;
                navigation::set_keyboard_modality(cx, false);
                cx.set_key_focus(area);
            }
            Hit::FingerUp(fe) if fe.is_primary_hit() && fe.is_over && !fe.cancelled => {
                cx.widget_action(self.uid, KitBadgeAction::Clicked);
            }
            _ => {}
        }
    }

    fn draw_walk(&mut self, cx: &mut Cx2d, _scope: &mut Scope, walk: Walk) -> DrawStep {
        let disp = self.display();
        if !self.visible || !disp.visible {
            return DrawStep::done();
        }
        let area_before = self.draw_bg.area();
        let has_focus = self.interactive
            && self.enabled
            && !area_before.is_empty()
            && cx.has_key_focus(area_before)
            && self.focus_visible;
        self.draw_bg.hover = if self.interactive && self.hovered && self.enabled {
            1.0
        } else {
            0.0
        };
        self.draw_bg.focus = if has_focus { 1.0 } else { 0.0 };
        self.draw_bg.disabled = if self.interactive && !self.enabled {
            1.0
        } else {
            0.0
        };
        self.draw_text.color = if self.interactive && !self.enabled {
            self.text_color_disabled
        } else {
            self.text_color
        };

        let pad_x = self.layout.padding.left + self.layout.padding.right;
        let max_inner_w = (self.max_width - pad_x).max(16.0);
        let fitted = self.truncate_to_width(cx, &disp.visual_text, max_inner_w);
        let laid = self
            .draw_text
            .layout(cx, 0.0, 0.0, None, false, Align::default(), &fitted);
        let text_h = laid.size_in_lpxs.height as f64;
        let mut layout = self.layout;
        layout.align.y = 0.0;
        layout.padding.top = ((MD.height_px as f64 - text_h) * 0.5).max(0.0);
        layout.padding.bottom = 0.0;

        self.text_spans.begin_draw(cx, &mut self.draw_selection);
        self.draw_bg.begin(cx, walk, layout);
        let trect = self.draw_text.draw_walk_laidout(cx, Walk::fit(), &laid);
        if !self.interactive {
            self.text_spans.push_laidout(
                cx,
                &mut self.draw_selection,
                trect,
                laid,
                &fitted,
                Some(disp.visual_text.clone()),
                self.draw_text.font_scale,
                self.draw_text.ink_centered,
                "",
            );
        }
        self.draw_bg.end(cx);

        if self.interactive && self.enabled {
            cx.add_nav_stop(self.draw_bg.area(), NavRole::TextInput, Inset::default());
        }
        DrawStep::done()
    }

    fn text(&self) -> String {
        self.display().visual_text
    }

    fn set_text(&mut self, cx: &mut Cx, v: &str) {
        self.text = v.to_owned();
        self.draw_bg.redraw(cx);
    }
}

impl KitBadgeRef {
    pub fn display(&self) -> Option<BadgeDisplay> {
        self.borrow().map(|b| b.display())
    }

    pub fn set_count(&self, cx: &mut Cx, count: u64) {
        if let Some(mut b) = self.borrow_mut() {
            b.set_count(cx, count);
        }
    }

    pub fn clear_count(&self, cx: &mut Cx) {
        if let Some(mut b) = self.borrow_mut() {
            b.clear_count(cx);
        }
    }

    pub fn set_zero_policy(&self, cx: &mut Cx, policy: BadgeZeroPolicy) {
        if let Some(mut b) = self.borrow_mut() {
            b.set_zero_policy(cx, policy);
        }
    }

    pub fn set_max_count(&self, cx: &mut Cx, max_count: u64) {
        if let Some(mut b) = self.borrow_mut() {
            b.set_max_count(cx, max_count);
        }
    }

    pub fn set_enabled(&self, cx: &mut Cx, enabled: bool) {
        if let Some(mut b) = self.borrow_mut() {
            b.set_enabled(cx, enabled);
        }
    }

    pub fn set_interactive(&self, cx: &mut Cx, interactive: bool) {
        if let Some(mut b) = self.borrow_mut() {
            b.set_interactive(cx, interactive);
        }
    }

    pub fn focus(&self, cx: &mut Cx) {
        if let Some(b) = self.borrow() {
            b.focus(cx);
        }
    }

    pub fn clicked(&self, actions: &Actions) -> bool {
        self.borrow().is_some_and(|b| b.clicked(actions))
    }
}
