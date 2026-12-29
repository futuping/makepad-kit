//! IME-aware search input (`K-018 KitSearchInput`) combining a leading decorative
//! search icon, `Role::SearchField` input, and clear button with monotonic `epoch`
//! query generation tracking so stale async responses are deterministically invalidated.
use crate::{
    components::text_input::{
        DrawKitInputChrome, KitTextInput, KitTextInputRef, KitTextInputWidgetRefExt,
    },
    makepad_widgets::{text_input::ReplaceRangeError, *},
    navigation,
};
pub use makepad_kit_model::{SearchInputMetrics, SearchInputTracker};

const MD: SearchInputMetrics = SearchInputMetrics::DEFAULT;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum KitSearchInputAction {
    #[default]
    None,
    /// Immediate keystroke / preedit draft notification (never trigger remote requests from this during IME).
    DraftChanged(String),
    /// Emitted once after non-composing edits or IME candidate confirmation with a monotonic `epoch`.
    Query { epoch: u64, query: String },
    /// Emitted once when cleared by button or `Escape` (bumps `epoch` to invalidate older requests).
    Cleared { epoch: u64 },
    /// Emitted when `Enter` is pressed outside active IME composition.
    Submitted { epoch: u64, query: String },
}

script_mod! {
    use mod.prelude.widgets_internal.*
    use mod.widgets.*
    let p = mod.kit.palette

    mod.kit.KitSearchInputBase = #(KitSearchInput::register_widget(vm))
    mod.kit.KitSearchInput = set_type_default() do mod.kit.KitSearchInputBase{
        width: Fill
        height: #(MD.height_px as f64)
        flow: Right
        align: Align{ x: 0.0, y: 0.5 }
        padding: Inset{
            left: #(MD.padding_left_px as f64)
            right: #(MD.padding_right_px as f64)
            top: 0.0
            bottom: 0.0
        }
        spacing: #(MD.gap_px as f64)
        clip_x: false
        clip_y: false
        enabled: true
        invalid: false
        is_read_only: false
        empty_text: "Search..."
        text: ""

        search_icon: mod.kit.KitIconMuted{
            size: #(MD.lead_icon_px as f64)
            icon_walk: Walk{
                width: #(MD.lead_icon_px as f64)
                height: #(MD.lead_icon_px as f64)
            }
            draw_icon +: {
                svg: mod.kit.icons.search
            }
        }

        input: mod.kit.KitTextInput{
            width: Fill
            height: Fill
            inner +: {
                padding: Inset{
                    left: 4.0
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

        clear_btn: mod.kit.KitIconButtonGhost{
            visible: false
            width: #(MD.clear_side_px as f64)
            height: #(MD.clear_side_px as f64)
            a11y_name: "Clear search"
            icon_walk: Walk{
                width: #(MD.clear_icon_px as f64)
                height: #(MD.clear_icon_px as f64)
            }
            draw_bg +: {
                border_radius: #(MD.clear_radius_px as f64)
            }
            draw_icon +: {
                svg: mod.kit.icons.close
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
pub struct KitSearchInput {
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
    pub is_read_only: bool,
    #[live]
    pub empty_text: String,
    #[live]
    pub text: String,
    #[live]
    pub a11y_name: ArcStringMut,

    #[live]
    pub search_icon: WidgetRef,
    #[live]
    pub input: WidgetRef,
    #[live]
    pub clear_btn: WidgetRef,

    #[rust]
    seeded: bool,
    #[rust]
    runtime_visible: bool,
    #[rust]
    runtime_enabled: bool,
    #[rust]
    runtime_invalid: bool,
    #[rust]
    runtime_read_only: bool,
    #[rust]
    composing_redraw_id: Option<u64>,
    #[rust]
    tracker: SearchInputTracker,
}

impl WidgetNode for KitSearchInput {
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

impl ScriptHook for KitSearchInput {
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
            self.runtime_read_only = self.is_read_only;
        } else if is_reload {
            self.visible = self.runtime_visible;
            self.enabled = self.runtime_enabled;
            self.invalid = self.runtime_invalid;
            self.is_read_only = self.runtime_read_only;
        } else {
            self.runtime_visible = self.visible;
            self.runtime_enabled = self.enabled;
            self.runtime_invalid = self.invalid;
            self.runtime_read_only = self.is_read_only;
        }
        vm.with_cx_mut(|cx| {
            self.sync_slots(cx, !self.seeded && !is_reload, is_reload);
            self.seeded = true;
        });
    }
}

impl KitSearchInput {
    fn named_slots(&self) -> [(LiveId, &WidgetRef); 3] {
        [
            (live_id!(search_icon), &self.search_icon),
            (live_id!(input), &self.input),
            (live_id!(clear_btn), &self.clear_btn),
        ]
    }

    fn sync_slots(&mut self, cx: &mut Cx, seed_text: bool, is_reload: bool) {
        if let Some(mut inp) = self.input.borrow_mut::<KitTextInput>() {
            inp.set_role_override(Some(a11y_tree::Role::SearchField));
            inp.empty_text = self.empty_text.clone();
            inp.inner.set_empty_text(cx, self.empty_text.clone());
            let name = if !self.a11y_name.as_ref().is_empty() {
                self.a11y_name.as_ref()
            } else {
                "Search"
            };
            inp.a11y_name.set(name);
            if seed_text && !self.text.is_empty() {
                inp.set_text_reset(cx, &self.text);
                self.tracker.on_programmatic_sync(&self.text);
            } else if is_reload {
                self.text = inp.text();
            }
            inp.set_read_only(cx, self.is_read_only);
            inp.set_invalid(cx, self.invalid);
            inp.set_enabled(cx, self.enabled);
        }
        self.sync_clear_button(cx);
    }

    fn sync_clear_button(&self, cx: &mut Cx) {
        let show_clear = !self.text.is_empty() && self.enabled && !self.is_read_only;
        let changed = self.clear_btn.visible() != show_clear;
        self.clear_btn.set_visible(cx, show_clear);
        self.clear_btn.set_disabled(cx, !show_clear);
        if changed {
            self.draw_chrome.redraw(cx);
        }
    }

    pub fn input(&self) -> KitTextInputRef {
        self.input.as_kit_text_input()
    }

    pub fn query_epoch(&self) -> u64 {
        self.tracker.epoch()
    }

    pub fn last_emitted_query(&self) -> &str {
        self.tracker.last_emitted_query()
    }

    pub fn enabled(&self) -> bool {
        self.enabled
    }

    pub fn set_enabled(&mut self, cx: &mut Cx, enabled: bool) {
        self.runtime_enabled = enabled;
        if self.enabled != enabled {
            self.enabled = enabled;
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

    pub fn focus(&self, cx: &mut Cx) {
        if self.enabled {
            self.input().focus(cx);
        }
    }

    pub fn focused(&self, cx: &Cx) -> bool {
        self.input().focused(cx)
    }

    pub fn is_composing(&self) -> bool {
        self.input().is_composing()
    }

    /// Performs a user-equivalent clear gesture: retains focus on the search input,
    /// bumps `epoch` to invalidate older in-flight queries, and emits `Cleared { epoch }`
    /// once (emitting nothing if already empty).
    pub fn clear_by_user(&mut self, cx: &mut Cx) -> Option<u64> {
        if !self.enabled || self.is_read_only {
            return None;
        }
        let cur = self.input.text();
        self.input().focus(cx);
        let epoch = self.tracker.on_clear(&cur)?;
        self.text.clear();
        self.input().set_text_reset(cx, "");
        self.sync_clear_button(cx);
        self.redraw(cx);
        cx.widget_action(self.uid, KitSearchInputAction::Cleared { epoch });
        Some(epoch)
    }

    /// Echo-free programmatic reset (invalidates stale `epoch` without emitting user actions).
    pub fn set_text_reset(&mut self, cx: &mut Cx, text: &str) {
        self.seeded = true;
        self.text = text.to_owned();
        self.tracker.on_programmatic_sync(text);
        self.input().set_text_reset(cx, text);
        self.sync_clear_button(cx);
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
            self.tracker.on_programmatic_sync(&self.text);
            self.sync_clear_button(cx);
            self.draw_chrome.redraw(cx);
        }
        res
    }
}

impl Widget for KitSearchInput {
    fn is_interactive(&self) -> bool {
        false
    }

    fn handle_event(&mut self, cx: &mut Cx, event: &Event, scope: &mut Scope) {
        if !self.visible || !self.enabled {
            return;
        }

        // Pressing Escape during active IME composition cancels/finalizes preedit ONLY
        // without clearing committed search text or closing an enclosing modal layer.
        if self.input().focused(cx) {
            if let Event::KeyDown(KeyEvent {
                key_code: KeyCode::Escape,
                is_repeat: false,
                ..
            }) = event
            {
                if self.input().is_composing() {
                    if let Some(mut inp) = self.input.borrow_mut::<KitTextInput>() {
                        let sel = inp.selection();
                        inp.set_selection(cx, sel);
                    }
                    self.text = self.input.text();
                    self.sync_clear_button(cx);
                    if let Some((epoch, query)) = self.tracker.on_edit(&self.text, false) {
                        cx.widget_action(self.uid, KitSearchInputAction::Query { epoch, query });
                    }
                    return;
                }
                if !self.input.text().is_empty() && !self.is_read_only && !cx.has_cancel_owner() {
                    let _ = self.clear_by_user(cx);
                    return;
                }
            }
        }

        let btn_actions = cx.capture_actions(|cx| {
            self.clear_btn.handle_event(cx, event, scope);
        });
        if self.clear_btn.as_button().clicked(&btn_actions) {
            let _ = self.clear_by_user(cx);
            return;
        }

        let before_text = self.input.text();
        let was_composing = self.input().is_composing();
        let was_focused = self.input().focused(cx);
        let is_enter_keydown = was_focused
            && matches!(
                event,
                Event::KeyDown(KeyEvent {
                    key_code: KeyCode::ReturnKey | KeyCode::NumpadEnter,
                    ..
                })
            );

        self.input.handle_event(cx, event, scope);

        // Clicking the leading decorative search icon / padding well focuses the input,
        // restoring focus on release after `TextInput`'s outside-click blur check runs.
        match event.hits(cx, self.draw_chrome.area()) {
            Hit::FingerDown(fe) if fe.is_primary_hit() => {
                let clear_hit = self.clear_btn.visible()
                    && self.clear_btn.area().is_valid(cx)
                    && self.clear_btn.area().clipped_rect(cx).contains(fe.abs);
                if !clear_hit {
                    navigation::set_keyboard_modality(cx, false);
                    self.input().focus(cx);
                }
            }
            Hit::FingerUp(fe) if fe.is_primary_hit() && !fe.cancelled && fe.is_over => {
                let clear_hit = self.clear_btn.visible()
                    && self.clear_btn.area().is_valid(cx)
                    && self.clear_btn.area().clipped_rect(cx).contains(fe.abs);
                if !clear_hit && !self.input().focused(cx) {
                    navigation::set_keyboard_modality(cx, false);
                    self.input().focus(cx);
                }
            }
            _ => {}
        }

        let now_composing = self.input().is_composing();
        let had_same_frame_ime =
            was_composing || now_composing || self.composing_redraw_id == Some(cx.redraw_id());
        if was_composing || now_composing {
            self.composing_redraw_id = Some(cx.redraw_id());
        }
        let now_text = self.input.text();
        let text_mutated = now_text != before_text;
        self.text = now_text.clone();
        self.sync_clear_button(cx);

        if text_mutated {
            cx.widget_action(
                self.uid,
                KitSearchInputAction::DraftChanged(now_text.clone()),
            );
            if let Some((epoch, query)) = self.tracker.on_edit(&now_text, now_composing) {
                cx.widget_action(self.uid, KitSearchInputAction::Query { epoch, query });
            }
        } else if was_composing && !now_composing {
            if let Some((epoch, query)) = self.tracker.on_edit(&now_text, false) {
                cx.widget_action(self.uid, KitSearchInputAction::Query { epoch, query });
            }
        }

        if is_enter_keydown && !had_same_frame_ime {
            if let Some((epoch, query)) = self.tracker.on_edit(&now_text, false) {
                cx.widget_action(self.uid, KitSearchInputAction::Query { epoch, query });
            }
            cx.widget_action(
                self.uid,
                KitSearchInputAction::Submitted {
                    epoch: self.tracker.epoch(),
                    query: now_text,
                },
            );
        }

        if matches!(event, Event::KeyFocus(_)) || self.input().focused(cx) != was_focused {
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
        self.draw_chrome.invalid = if self.invalid { 1.0 } else { 0.0 };

        let layout = Layout {
            clip_x: false,
            clip_y: false,
            ..self.layout
        };
        self.draw_chrome.begin(cx, walk, layout);
        let iw = self.search_icon.walk(cx.cx.cx);
        let _ = self.search_icon.draw_walk(cx, scope, iw);
        let show_clear = self.clear_btn.visible();
        let mut in_w = self.input.walk(cx.cx.cx);
        let inner_w = cx.turtle().inner_width();
        if inner_w.is_finite() {
            let lead_reserved = MD.lead_icon_px as f64 + self.layout.spacing;
            let trail_reserved = if show_clear {
                MD.clear_side_px as f64 + self.layout.spacing
            } else {
                6.0
            };
            in_w.width = Size::Fixed((inner_w - lead_reserved - trail_reserved).max(24.0));
        }
        let _ = self.input.draw_walk(cx, scope, in_w);
        if show_clear {
            let cw = self.clear_btn.walk(cx.cx.cx);
            let _ = self.clear_btn.draw_walk(cx, scope, cw);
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

impl KitSearchInputRef {
    pub fn input(&self) -> KitTextInputRef {
        self.borrow().map(|inner| inner.input()).unwrap_or_default()
    }

    pub fn draft_changed(&self, actions: &Actions) -> Option<String> {
        let uid = self.borrow()?.uid;
        for action in actions.filter_widget_actions_cast::<KitSearchInputAction>(uid) {
            if let KitSearchInputAction::DraftChanged(text) = action {
                return Some(text);
            }
        }
        None
    }

    pub fn queried(&self, actions: &Actions) -> Option<(u64, String)> {
        let uid = self.borrow()?.uid;
        for action in actions.filter_widget_actions_cast::<KitSearchInputAction>(uid) {
            if let KitSearchInputAction::Query { epoch, query } = action {
                return Some((epoch, query));
            }
        }
        None
    }

    pub fn cleared(&self, actions: &Actions) -> Option<u64> {
        let uid = self.borrow()?.uid;
        for action in actions.filter_widget_actions_cast::<KitSearchInputAction>(uid) {
            if let KitSearchInputAction::Cleared { epoch } = action {
                return Some(epoch);
            }
        }
        None
    }

    pub fn submitted(&self, actions: &Actions) -> Option<(u64, String)> {
        let uid = self.borrow()?.uid;
        for action in actions.filter_widget_actions_cast::<KitSearchInputAction>(uid) {
            if let KitSearchInputAction::Submitted { epoch, query } = action {
                return Some((epoch, query));
            }
        }
        None
    }

    pub fn query_epoch(&self) -> u64 {
        self.borrow().map(|inner| inner.query_epoch()).unwrap_or(0)
    }

    pub fn clear_by_user(&self, cx: &mut Cx) -> Option<u64> {
        self.borrow_mut()
            .and_then(|mut inner| inner.clear_by_user(cx))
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

    pub fn is_composing(&self) -> bool {
        self.borrow().is_some_and(|inner| inner.is_composing())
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
