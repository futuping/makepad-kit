//! Context menu trigger wrapper (`KitContextMenu`, `K-022`) aligned with
//! `shadcn/ui` Base (`base-nova`) ContextMenu and rendered by `KitHost`.
//!
//! Wraps any target region or widget and opens a hierarchical command menu
//! (with arbitrary submenu depth, shortcuts, separators, section labels,
//! disabled items, and destructive items) via:
//! - secondary pointer click (right-click) at cursor position,
//! - keyboard context-menu shortcut (`Shift+F10`, or `Ctrl+Enter`, or `Enter`/`Space`
//!   when `focusable_trigger: true`),
//! - touch long-press (`480ms` dwell) or explicit companion button / `open(cx)` API,
//! - accessibility `Actions::SHOW_MENU`.
//!
//! Emits pure `(target_id, command_id)` actions with zero dependency on `workbench`.
use crate::{
    components::host::{resolved_area_rect, CapturedOpener, ContextMenuRequest, KitHost},
    makepad_widgets::{
        event::TouchState,
        makepad_draw::nav::{NavItem, NavRole, NavStop},
        widget::WidgetWeakRef,
        *,
    },
    navigation,
};
pub use makepad_kit_model::{
    ContextMenuActivateOutcome, ContextMenuEntry, ContextMenuEscapeOutcome, ContextMenuLevel,
    ContextMenuMetrics, ContextMenuSession, OverlayCloseReason,
};
use std::{cell::Cell, rc::Rc};

const TOUCH_LONG_PRESS_SECS: f64 = 0.48;
const TOUCH_MOVE_TOLERANCE_PX: f64 = 8.0;

#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub enum KitContextMenuAction {
    #[default]
    None,
    Opened {
        target_id: String,
    },
    Invoked {
        target_id: String,
        command_id: String,
    },
    Dismissed {
        target_id: String,
        reason: OverlayCloseReason,
    },
}

script_mod! {
    use mod.prelude.widgets_internal.*
    use mod.widgets.*
    let p = mod.kit.palette

    mod.kit.DrawKitContextTriggerHaloBase = #(DrawKitContextTriggerHalo::script_component(vm))
    set_type_default() do #(DrawKitContextTriggerHalo::script_shader(vm)){
        ..mod.draw.DrawQuad
    }

    mod.kit.KitContextMenuBase = #(KitContextMenu::register_widget(vm))
    mod.kit.KitContextMenu = set_type_default() do mod.kit.KitContextMenuBase{
        width: Fit
        height: Fit
        flow: Down
        clip_x: false
        clip_y: false
        enabled: true
        focusable_trigger: false
        trigger_radius: 10.0
        target_id: ""
        a11y_name: ""
        command_ids: []
        labels: []
        shortcuts: []
        disabled_ids: []
        destructive_ids: []

        draw_focus_halo +: {
            radius: 10.0
            halo_color: uniform(p.halo)
            ring_color: uniform(p.ring)
            vertex: fn() {
                self.vertex_pos = self.clip_and_transform_vertex(
                    self.rect_pos - vec2(4.0, 4.0),
                    self.rect_size + vec2(8.0, 8.0)
                )
            }
            pixel: fn() {
                if self.focused < 0.5 {
                    return vec4(0.0, 0.0, 0.0, 0.0)
                }
                let q = self.pos * (self.rect_size + vec2(8.0, 8.0)) - vec2(4.0, 4.0)
                let dpi = max(self.draw_pass.dpi_factor, 0.001)
                let origin = self.rect_pos + self.draw_list.view_shift
                let lo = floor(origin * dpi + vec2(0.5)) / dpi - origin
                let hi = floor((origin + self.rect_size) * dpi + vec2(0.5)) / dpi - origin
                let r = min(self.radius, min(hi.x - lo.x, hi.y - lo.y) * 0.5)
                let d = abs(q - (lo + hi) * 0.5) - (hi - lo) * 0.5 + vec2(r)
                let dist = length(max(d, vec2(0.0))) + min(max(d.x, d.y), 0.0) - r

                let halo_outer = clamp(0.5 - (dist - 3.0) * dpi, 0.0, 1.0)
                let outside = clamp(0.5 - dist * dpi, 0.0, 1.0)
                let inside = clamp(0.5 - (dist + 1.0) * dpi, 0.0, 1.0)
                return Pal.premul(self.halo_color) * (halo_outer - outside)
                    + Pal.premul(self.ring_color) * (outside - inside)
            }
        }
    }
}

#[derive(Script, ScriptHook)]
#[repr(C)]
pub struct DrawKitContextTriggerHalo {
    #[deref]
    draw_super: DrawQuad,
    #[live(10.0)]
    radius: f32,
    #[live]
    focused: f32,
}

#[derive(Script, WidgetRef, WidgetSet, WidgetRegister)]
pub struct KitContextMenu {
    #[source]
    source: ScriptObjectRef,
    #[deref]
    view: View,

    #[live]
    draw_focus_halo: DrawKitContextTriggerHalo,

    #[live(true)]
    pub enabled: bool,
    /// When `true`, registers a keyboard `NavStop` on the trigger wrapper itself
    /// (with a `3px` `:focus-visible` halo) so non-button cards/surfaces can be
    /// focused with `Tab` and opened via `Shift+F10` / `Enter` / `Space`.
    #[live(false)]
    pub focusable_trigger: bool,
    #[live(10.0)]
    pub trigger_radius: f64,
    #[live]
    pub target_id: String,
    #[live]
    pub a11y_name: String,
    #[live]
    pub command_ids: Vec<String>,
    #[live]
    pub labels: Vec<String>,
    #[live]
    pub shortcuts: Vec<String>,
    #[live]
    pub disabled_ids: Vec<String>,
    #[live]
    pub destructive_ids: Vec<String>,

    #[rust]
    seeded: bool,
    #[rust]
    runtime_enabled: bool,
    #[rust]
    runtime_focusable_trigger: bool,
    #[rust]
    runtime_target_id: String,
    #[rust]
    custom_entries: Option<Vec<ContextMenuEntry>>,
    #[rust]
    touch_timer: Timer,
    #[rust]
    touch_origin: Option<(u64, DVec2)>,
    #[rust]
    alive_token: Option<Rc<Cell<bool>>>,
}

impl ScriptHook for KitContextMenu {
    fn on_after_new(&mut self, _vm: &mut ScriptVm) {
        self.alive_token = Some(Rc::new(Cell::new(true)));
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
        if !self.seeded && !apply.is_reload() {
            self.seeded = true;
            self.runtime_enabled = self.enabled;
            self.runtime_focusable_trigger = self.focusable_trigger;
            self.runtime_target_id = self.target_id.clone();
        } else if apply.is_reload() {
            self.enabled = self.runtime_enabled;
            self.focusable_trigger = self.runtime_focusable_trigger;
            self.target_id = self.runtime_target_id.clone();
        } else {
            self.runtime_enabled = self.enabled;
            self.runtime_focusable_trigger = self.focusable_trigger;
            self.runtime_target_id = self.target_id.clone();
        }
        let cx = vm.cx_mut();
        if !self.enabled && self.is_open(cx) {
            self.close(cx);
        }
    }
}

impl Drop for KitContextMenu {
    fn drop(&mut self) {
        if let Some(tok) = &self.alive_token {
            tok.set(false);
        }
    }
}

impl WidgetNode for KitContextMenu {
    fn widget_uid(&self) -> WidgetUid {
        self.view.widget_uid()
    }

    fn walk(&mut self, cx: &mut Cx) -> Walk {
        self.view.walk(cx)
    }

    fn area(&self) -> Area {
        self.view.area()
    }

    fn visible(&self) -> bool {
        self.view.visible()
    }

    fn set_visible(&mut self, cx: &mut Cx, visible: bool) {
        if let Some(tok) = &self.alive_token {
            tok.set(visible);
        }
        if !visible {
            self.cancel_touch_press(cx);
            if self.is_open(cx) {
                KitHost::close_context_menu(
                    cx,
                    Some(self.widget_uid()),
                    OverlayCloseReason::AnchorUnmounted,
                    true,
                );
            }
        }
        self.view.set_visible(cx, visible)
    }

    fn redraw(&mut self, cx: &mut Cx) {
        self.view.redraw(cx);
        self.draw_focus_halo.redraw(cx);
    }

    fn set_scroll_pos(&mut self, cx: &mut Cx, v: Vec2d) {
        self.view.set_scroll_pos(cx, v)
    }

    fn children(&self, visit: &mut dyn FnMut(LiveId, WidgetRef)) {
        self.view.children(visit)
    }

    fn search_scope(&self) -> bool {
        self.view.search_scope()
    }

    fn find_widgets_from_point(&self, cx: &Cx, point: DVec2, found: &mut dyn FnMut(&WidgetRef)) {
        self.view.find_widgets_from_point(cx, point, found)
    }

    fn selection_text_len(&self) -> usize {
        self.view.selection_text_len()
    }

    fn selection_point_to_char_index(&self, cx: &Cx, abs: DVec2) -> Option<usize> {
        self.view.selection_point_to_char_index(cx, abs)
    }

    fn selection_set(&mut self, anchor: usize, cursor: usize) {
        self.view.selection_set(anchor, cursor)
    }

    fn selection_clear(&mut self) {
        self.view.selection_clear()
    }

    fn selection_select_all(&mut self) {
        self.view.selection_select_all()
    }

    fn selection_get_text_for_range(&self, start: usize, end: usize) -> String {
        self.view.selection_get_text_for_range(start, end)
    }

    fn selection_get_full_text(&self) -> String {
        self.view.selection_get_full_text()
    }
}

impl KitContextMenu {
    pub fn enabled(&self) -> bool {
        self.enabled
    }

    pub fn set_enabled(&mut self, cx: &mut Cx, enabled: bool) {
        self.runtime_enabled = enabled;
        if self.enabled != enabled {
            self.enabled = enabled;
            if !enabled && self.is_open(cx) {
                self.close(cx);
            }
            self.redraw(cx);
        }
    }

    pub fn target_id(&self) -> &str {
        &self.target_id
    }

    /// Echo-free update of the bound `target_id`.
    pub fn set_target_id(&mut self, _cx: &mut Cx, target_id: &str) {
        self.runtime_target_id.clear();
        self.runtime_target_id.push_str(target_id);
        self.target_id.clear();
        self.target_id.push_str(target_id);
    }

    /// Echo-free replacement of the hierarchical context-menu entries (preserved across theme reloads).
    pub fn set_entries(&mut self, cx: &mut Cx, entries: Vec<ContextMenuEntry>) {
        self.custom_entries = Some(entries);
        if self.is_open(cx) {
            self.redraw(cx);
        }
    }

    pub fn entries(&self) -> Vec<ContextMenuEntry> {
        if let Some(entries) = &self.custom_entries {
            return entries.clone();
        }
        let len = self.command_ids.len().max(self.labels.len());
        let mut out = Vec::with_capacity(len);
        for idx in 0..len {
            let id = self
                .command_ids
                .get(idx)
                .cloned()
                .unwrap_or_else(|| format!("cmd-{idx}"));
            if id == "-" {
                out.push(ContextMenuEntry::Separator);
                continue;
            }
            let label = self.labels.get(idx).cloned().unwrap_or_else(|| id.clone());
            let shortcut = self.shortcuts.get(idx).cloned().unwrap_or_default();
            let enabled = !self.disabled_ids.iter().any(|d| d == &id);
            let destructive = self.destructive_ids.iter().any(|d| d == &id);
            out.push(ContextMenuEntry::Command {
                id,
                label,
                shortcut,
                enabled,
                destructive,
            });
        }
        out
    }

    pub fn is_open(&self, cx: &Cx) -> bool {
        KitHost::is_context_menu_open(cx, self.widget_uid())
    }

    pub fn open(&mut self, cx: &mut Cx) {
        let opener = self.capture_internal_opener(cx);
        self.open_anchored_with_opener(cx, self.target_id.clone(), None, true, opener);
    }

    pub fn open_at(&mut self, cx: &mut Cx, point: DVec2) {
        let opener = self.capture_internal_opener(cx);
        self.open_anchored_with_opener(cx, self.target_id.clone(), Some(point), false, opener);
    }

    pub fn open_for_target(&mut self, cx: &mut Cx, target_id: &str, point: Option<DVec2>) {
        self.set_target_id(cx, target_id);
        let opener = self.capture_internal_opener(cx);
        self.open_anchored_with_opener(cx, target_id.to_owned(), point, point.is_none(), opener);
    }

    pub fn close(&mut self, cx: &mut Cx) {
        KitHost::close_context_menu(
            cx,
            Some(self.widget_uid()),
            OverlayCloseReason::Programmatic,
            true,
        );
    }

    pub fn opened(&self, actions: &Actions) -> Option<String> {
        actions
            .find_widget_action(self.widget_uid())
            .and_then(|wa| match wa.cast::<KitContextMenuAction>() {
                KitContextMenuAction::Opened { target_id } => Some(target_id),
                _ => None,
            })
    }

    pub fn invoked(&self, actions: &Actions) -> Option<(String, String)> {
        actions
            .find_widget_action(self.widget_uid())
            .and_then(|wa| match wa.cast::<KitContextMenuAction>() {
                KitContextMenuAction::Invoked {
                    target_id,
                    command_id,
                } => Some((target_id, command_id)),
                _ => None,
            })
    }

    pub fn invoked_command(&self, actions: &Actions) -> Option<String> {
        self.invoked(actions).map(|(_, cmd)| cmd)
    }

    pub fn dismissed(&self, actions: &Actions) -> Option<(String, OverlayCloseReason)> {
        actions
            .find_widget_action(self.widget_uid())
            .and_then(|wa| match wa.cast::<KitContextMenuAction>() {
                KitContextMenuAction::Dismissed { target_id, reason } => Some((target_id, reason)),
                _ => None,
            })
    }

    fn cancel_touch_press(&mut self, cx: &mut Cx) {
        if !self.touch_timer.is_empty() {
            cx.stop_timer(self.touch_timer);
            self.touch_timer = Timer::empty();
        }
        self.touch_origin = None;
    }

    fn subtree_contains_area(&self, target: Area) -> Option<WidgetWeakRef> {
        if target.is_empty() {
            return None;
        }
        if self.view.area() == target {
            return None;
        }
        fn walk(w: &WidgetRef, target: Area) -> Option<WidgetWeakRef> {
            let _ = w.try_widget_uid()?;
            let mut hit = None;
            w.children(&mut |_, child| {
                if hit.is_none() {
                    hit = walk(&child, target);
                }
            });
            if hit.is_some() {
                return hit;
            }
            (w.area() == target).then(|| w.downgrade())
        }
        let mut hit = None;
        self.view.children(&mut |_, child| {
            if hit.is_none() {
                hit = walk(&child, target);
            }
        });
        hit
    }

    fn has_focus_in_subtree(&self, cx: &Cx) -> bool {
        let focus = cx.key_focus();
        if focus.is_empty() {
            return false;
        }
        focus == self.view.area() || self.subtree_contains_area(focus).is_some()
    }

    fn capture_internal_opener(&self, cx: &Cx) -> CapturedOpener {
        let current = cx.key_focus();
        let focus = if !current.is_empty() {
            current
        } else {
            cx.next_key_focus()
        };
        let weak = self.subtree_contains_area(focus).unwrap_or_default();
        let area = if !focus.is_empty() {
            focus
        } else {
            self.view.area()
        };
        CapturedOpener::from_parts(area, weak, cx.has_key_focus_from_user(area))
    }

    fn effective_trigger_area(&self) -> Area {
        let own = self.view.area();
        if !own.is_empty() {
            return own;
        }
        fn first_non_empty(w: &WidgetRef) -> Option<Area> {
            let _ = w.try_widget_uid()?;
            let a = w.area();
            if !a.is_empty() {
                return Some(a);
            }
            let mut hit = None;
            w.children(&mut |_, ch| {
                if hit.is_none() {
                    hit = first_non_empty(&ch);
                }
            });
            hit
        }
        let mut found = None;
        self.view.children(&mut |_, ch| {
            if found.is_none() {
                found = first_non_empty(&ch);
            }
        });
        found.unwrap_or(own)
    }

    pub(crate) fn open_anchored_with_opener(
        &mut self,
        cx: &mut Cx,
        target_id: String,
        point: Option<DVec2>,
        highlight_first: bool,
        opener: CapturedOpener,
    ) {
        if !self.enabled || !self.visible() {
            return;
        }
        let entries = self.entries();
        if entries.is_empty() {
            return;
        }
        let trigger_area = self.effective_trigger_area();
        let anchor_rect = match point {
            Some(pt) => Rect {
                pos: pt,
                size: dvec2(1.0, 1.0),
            },
            None => resolved_area_rect(cx, trigger_area).unwrap_or_else(|| trigger_area.rect(cx)),
        };
        let mut session = ContextMenuSession::new();
        if !session.open(target_id.clone(), entries, highlight_first) {
            return;
        }
        let alive = self
            .alive_token
            .get_or_insert_with(|| Rc::new(Cell::new(true)))
            .clone();
        alive.set(true);

        let uid = self.widget_uid();
        KitHost::open_context_menu(
            cx,
            ContextMenuRequest {
                owner_uid: uid,
                owner_alive: Some(Rc::downgrade(&alive)),
                trigger_area,
                anchor_rect,
                is_point_anchor: point.is_some(),
                opener,
                session,
            },
        );
        cx.widget_action(uid, KitContextMenuAction::Opened { target_id });
    }
}

impl Widget for KitContextMenu {
    fn semantics(&self, cx: &Cx, node: &mut a11y_tree::Node) {
        node.role = if self.focusable_trigger {
            a11y_tree::Role::Button
        } else {
            a11y_tree::Role::Group
        };
        if !self.a11y_name.is_empty() {
            makepad_platform::a11y::set_string(&mut node.name, &self.a11y_name);
        }
        node.states.insert(a11y_tree::States::HAS_POPUP);
        node.states.set(a11y_tree::States::DISABLED, !self.enabled);
        node.states
            .set(a11y_tree::States::EXPANDED, self.is_open(cx));
        if self.enabled {
            node.actions.insert(a11y_tree::Actions::SHOW_MENU);
            if self.focusable_trigger {
                node.states.insert(a11y_tree::States::FOCUSABLE);
                node.actions.insert(a11y_tree::Actions::FOCUS);
                node.actions.insert(a11y_tree::Actions::PRESS);
            }
        }
    }

    fn handle_action(
        &mut self,
        cx: &mut Cx,
        request: &a11y_tree::ActionRequest,
        _scope: &mut Scope,
    ) -> a11y_tree::ActionResult {
        use a11y_tree::{ActionResult, Actions as A};
        if !self.enabled {
            return ActionResult::Disabled;
        }
        match request.action {
            A::SHOW_MENU | A::PRESS | A::EXPAND => {
                self.open(cx);
                ActionResult::Handled
            }
            A::FOCUS if self.focusable_trigger => {
                cx.set_key_focus(self.view.area());
                ActionResult::Handled
            }
            _ => ActionResult::Unhandled,
        }
    }

    fn is_interactive(&self) -> bool {
        self.focusable_trigger && self.enabled
    }

    fn handle_event(&mut self, cx: &mut Cx, event: &Event, scope: &mut Scope) {
        if self.touch_timer.is_event(event).is_some() {
            self.touch_timer = Timer::empty();
            if let Some((_, pos)) = self.touch_origin.take() {
                if self.enabled && self.visible() && cx.sweep_lock_area().is_none() {
                    self.open_at(cx, pos);
                    return;
                }
            }
        }

        if let Event::KeyFocus(kf) = event {
            let area = self.view.area();
            if !area.is_empty() && (kf.prev == area || kf.focus == area) {
                self.draw_focus_halo.redraw(cx);
            }
        }

        // Dispatch to wrapped trigger children first.
        self.view.handle_event(cx, event, scope);

        if !self.enabled || !self.visible() {
            return;
        }

        // Keyboard context-menu shortcuts when focus is on or inside this trigger:
        // - `Shift+F10` (standard Windows/Linux/WAI-ARIA context menu shortcut)
        // - `Ctrl+Enter` (cross-platform keyboard fallback)
        // - `Enter` / `Space` when `focusable_trigger: true` and focus is on this wrapper itself.
        if let Event::KeyDown(key) = event {
            if !key.is_repeat
                && !KitHost::has_open_menu_in_pass(
                    cx,
                    crate::components::host::pass_id_for_area(cx, self.view.area()),
                )
                && !KitHost::menu_just_closed_for(cx, self.widget_uid())
            {
                let shift_f10 = key.key_code == KeyCode::F10 && key.modifiers.shift;
                let ctrl_enter = matches!(key.key_code, KeyCode::ReturnKey | KeyCode::NumpadEnter)
                    && key.modifiers.control;
                let direct_activate = self.focusable_trigger
                    && !self.view.area().is_empty()
                    && cx.has_key_focus(self.view.area())
                    && matches!(
                        key.key_code,
                        KeyCode::ReturnKey | KeyCode::NumpadEnter | KeyCode::Space
                    )
                    && !key.modifiers.logo
                    && !key.modifiers.alt;
                if (shift_f10 || ctrl_enter) && self.has_focus_in_subtree(cx) || direct_activate {
                    let opener = self.capture_internal_opener(cx);
                    self.open_anchored_with_opener(cx, self.target_id.clone(), None, true, opener);
                    return;
                }
            }
        }

        let locked_out = cx.sweep_lock_area().is_some();
        if locked_out {
            self.cancel_touch_press(cx);
            return;
        }

        // Secondary pointer press (right-click) opens at exact cursor coordinates.
        if let Event::MouseDown(me) = event {
            if me.button.is_secondary() {
                let area = self.view.area();
                let clip_rect = area.clipped_rect_union(cx);
                let hit_rect = if clip_rect.size.x > 0.0 && clip_rect.size.y > 0.0 {
                    clip_rect
                } else {
                    resolved_area_rect(cx, area).unwrap_or_default()
                };
                if hit_rect.contains(me.abs) {
                    if self.focusable_trigger {
                        cx.set_key_focus(area);
                    }
                    let opener = self.capture_internal_opener(cx);
                    self.open_anchored_with_opener(
                        cx,
                        self.target_id.clone(),
                        Some(me.abs),
                        false,
                        opener,
                    );
                    return;
                }
            }
        }

        // Touch long-press fallback (`480ms` stationary dwell).
        if let Event::TouchUpdate(tu) = event {
            let area = self.view.area();
            let clip_rect = area.clipped_rect_union(cx);
            for t in &tu.touches {
                match t.state {
                    TouchState::Start if clip_rect.contains(t.abs) => {
                        self.cancel_touch_press(cx);
                        self.touch_origin = Some((t.uid, t.abs));
                        self.touch_timer = cx.start_timeout(TOUCH_LONG_PRESS_SECS);
                    }
                    TouchState::Move => {
                        if let Some((uid, origin)) = self.touch_origin {
                            if uid == t.uid && (t.abs - origin).length() > TOUCH_MOVE_TOLERANCE_PX {
                                self.cancel_touch_press(cx);
                            }
                        }
                    }
                    TouchState::Stop if self.touch_origin.is_some_and(|(uid, _)| uid == t.uid) => {
                        self.cancel_touch_press(cx);
                    }
                    _ => {}
                }
            }
        }
    }

    fn draw_walk(&mut self, cx: &mut Cx2d, scope: &mut Scope, walk: Walk) -> DrawStep {
        let step = self.view.draw_walk(cx, scope, walk);
        let area = self.effective_trigger_area();
        if self.enabled && !area.is_empty() {
            let alive = self
                .alive_token
                .get_or_insert_with(|| Rc::new(Cell::new(true)))
                .clone();
            alive.set(true);
            KitHost::register_context_target(cx.cx, self.widget_uid(), Rc::downgrade(&alive), area);
        }
        if self.focusable_trigger && self.enabled && !area.is_empty() {
            cx.add_nav_stop(area, NavRole::DropDown, Inset::default());
            let show_halo = cx.has_key_focus(area) && navigation::is_keyboard_modality(cx.cx);
            if show_halo {
                let rect = area.rect(cx);
                self.draw_focus_halo.radius = self.trigger_radius as f32;
                self.draw_focus_halo.focused = 1.0;
                self.draw_focus_halo.draw_abs(cx, rect);
            } else {
                self.draw_focus_halo.focused = 0.0;
            }
        } else {
            self.draw_focus_halo.focused = 0.0;
        }
        // Keep `NavItem` import used cleanly across feature combinations.
        let _ = core::mem::size_of::<(NavItem, NavStop)>();
        step
    }
}

impl KitContextMenuRef {
    pub fn enabled(&self) -> bool {
        self.borrow().is_some_and(|m| m.enabled())
    }

    pub fn set_enabled(&self, cx: &mut Cx, enabled: bool) {
        if let Some(mut m) = self.borrow_mut() {
            m.set_enabled(cx, enabled);
        }
    }

    pub fn target_id(&self) -> String {
        self.borrow()
            .map_or_else(String::new, |m| m.target_id().to_owned())
    }

    pub fn set_target_id(&self, cx: &mut Cx, target_id: &str) {
        if let Some(mut m) = self.borrow_mut() {
            m.set_target_id(cx, target_id);
        }
    }

    pub fn set_entries(&self, cx: &mut Cx, entries: Vec<ContextMenuEntry>) {
        if let Some(mut m) = self.borrow_mut() {
            m.set_entries(cx, entries);
        }
    }

    pub fn entries(&self) -> Vec<ContextMenuEntry> {
        self.borrow().map_or_else(Vec::new, |m| m.entries())
    }

    pub fn is_open(&self, cx: &Cx) -> bool {
        self.borrow().is_some_and(|m| m.is_open(cx))
    }

    pub fn open(&self, cx: &mut Cx) {
        let opener = CapturedOpener::capture(cx);
        if let Some(mut m) = self.borrow_mut() {
            let tid = m.target_id().to_owned();
            m.open_anchored_with_opener(cx, tid, None, true, opener);
        }
    }

    pub fn open_at(&self, cx: &mut Cx, point: DVec2) {
        let opener = CapturedOpener::capture(cx);
        if let Some(mut m) = self.borrow_mut() {
            let tid = m.target_id().to_owned();
            m.open_anchored_with_opener(cx, tid, Some(point), false, opener);
        }
    }

    pub fn open_for_target(&self, cx: &mut Cx, target_id: &str, point: Option<DVec2>) {
        let opener = CapturedOpener::capture(cx);
        if let Some(mut m) = self.borrow_mut() {
            m.set_target_id(cx, target_id);
            m.open_anchored_with_opener(cx, target_id.to_owned(), point, point.is_none(), opener);
        }
    }

    pub fn close(&self, cx: &mut Cx) {
        if let Some(mut m) = self.borrow_mut() {
            m.close(cx);
        }
    }

    pub fn opened(&self, actions: &Actions) -> Option<String> {
        self.borrow().and_then(|m| m.opened(actions))
    }

    pub fn invoked(&self, actions: &Actions) -> Option<(String, String)> {
        self.borrow().and_then(|m| m.invoked(actions))
    }

    pub fn invoked_command(&self, actions: &Actions) -> Option<String> {
        self.borrow().and_then(|m| m.invoked_command(actions))
    }

    pub fn dismissed(&self, actions: &Actions) -> Option<(String, OverlayCloseReason)> {
        self.borrow().and_then(|m| m.dismissed(actions))
    }
}
