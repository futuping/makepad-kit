//! Transparent tooltip wrapper (`KitTooltip`) aligned with shadcn/ui Base Tooltip
//! and rendered by the window's single `KitHost`.
//!
//! Reveals on pointer hover or keyboard focus without overwriting the wrapped
//! control's `a11y_name`, avoids sticking after pointer/touch clicks on controls
//! that acquire focus on release, flips side (`Top <-> Bottom`, `Left <-> Right`)
//! and clamps inboard near window edges, preserves runtime placement across theme
//! reloads, and dismisses immediately when the anchor loses hover/focus, hides,
//! or is unmounted/destroyed.
use crate::{
    components::host::{KitHost, TooltipRequest},
    makepad_widgets::*,
};
pub use makepad_kit_model::{TooltipMetrics, TooltipPlacement};
use std::{cell::Cell, rc::Rc};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Script, ScriptHook)]
#[repr(u32)]
pub enum KitTooltipSide {
    #[default]
    #[pick]
    Top = 0,
    Bottom = 1,
    Left = 2,
    Right = 3,
}

impl KitTooltipSide {
    pub const fn to_model(self) -> TooltipPlacement {
        match self {
            Self::Top => TooltipPlacement::Top,
            Self::Bottom => TooltipPlacement::Bottom,
            Self::Left => TooltipPlacement::Left,
            Self::Right => TooltipPlacement::Right,
        }
    }

    pub const fn from_model(place: TooltipPlacement) -> Self {
        match place {
            TooltipPlacement::Top => Self::Top,
            TooltipPlacement::Bottom => Self::Bottom,
            TooltipPlacement::Left => Self::Left,
            TooltipPlacement::Right => Self::Right,
        }
    }
}

script_mod! {
    use mod.prelude.widgets_internal.*

    mod.kit.KitTooltipSide = set_type_default() do #(KitTooltipSide::script_api(vm))

    use mod.widgets.*

    mod.kit.KitTooltipBase = #(KitTooltip::register_widget(vm))
    mod.kit.KitTooltip = set_type_default() do mod.kit.KitTooltipBase{
        width: Fit
        height: Fit
        clip_x: false
        clip_y: false
        text: ""
        placement: mod.kit.KitTooltipSide.Top
    }
}

#[derive(Script, WidgetRef, WidgetSet, WidgetRegister)]
pub struct KitTooltip {
    #[source]
    source: ScriptObjectRef,
    #[deref]
    view: View,

    #[live]
    pub text: String,
    #[live]
    pub placement: KitTooltipSide,

    #[rust]
    seeded: bool,
    #[rust]
    runtime_placement: KitTooltipSide,
    #[rust]
    hovered: bool,
    #[rust]
    focused: bool,
    #[rust]
    pointer_pressed: bool,
    /// Redraw ID during which a pointer/touch press or release occurred on this anchor,
    /// suppressing `Event::KeyFocus` delivered after `FingerUp` from pinning a focus tip.
    #[rust]
    suppress_focus_redraw: Option<u64>,
    /// Tracks the last redraw this wrapper drew on so re-showing a previously hidden
    /// modal/view does not resurrect stale hover state.
    #[rust]
    last_drawn_redraw: Option<u64>,
    #[rust]
    alive_token: Option<Rc<Cell<bool>>>,
}

impl ScriptHook for KitTooltip {
    fn on_after_new(&mut self, _vm: &mut ScriptVm) {
        self.alive_token = Some(Rc::new(Cell::new(true)));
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
        if !self.seeded && !apply.is_reload() {
            self.seeded = true;
            self.runtime_placement = self.placement;
        } else if apply.is_reload() {
            self.placement = self.runtime_placement;
        } else {
            self.runtime_placement = self.placement;
        }
    }
}

impl Drop for KitTooltip {
    fn drop(&mut self) {
        if let Some(tok) = &self.alive_token {
            tok.set(false);
        }
        self.hovered = false;
        self.focused = false;
    }
}

impl WidgetNode for KitTooltip {
    fn widget_uid(&self) -> WidgetUid {
        self.view.widget_uid()
    }

    fn visible(&self) -> bool {
        self.view.visible() && !self.children_all_hidden()
    }

    fn set_visible(&mut self, cx: &mut Cx, visible: bool) {
        if let Some(tok) = &self.alive_token {
            tok.set(visible);
        }
        if !visible {
            self.last_drawn_redraw = None;
            if self.view.visible {
                self.dismiss(cx);
            }
        }
        if self.sole_child().is_none() {
            return self.view.set_visible(cx, visible);
        }
        if self.view.visible != visible {
            self.view.visible = visible;
            if visible && self.area().is_empty() && !cx.is_in_draw_walk {
                cx.redraw_all();
            } else {
                self.redraw(cx);
            }
        }
    }

    fn area(&self) -> Area {
        match self.sole_child() {
            Some(child) => child.area(),
            None => self.view.area(),
        }
    }

    fn walk(&mut self, cx: &mut Cx) -> Walk {
        match self.sole_child() {
            Some(child) => child.walk(cx),
            None => self.view.walk(cx),
        }
    }

    fn redraw(&mut self, cx: &mut Cx) {
        self.view.redraw(cx)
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

impl KitTooltip {
    fn children_all_hidden(&self) -> bool {
        !self.view.children.is_empty()
            && self.view.children.iter().all(|(_, child)| !child.visible())
    }

    fn sole_child(&self) -> Option<&WidgetRef> {
        match &self.view.children[..] {
            [(_, child)] => Some(child),
            _ => None,
        }
    }

    fn subtree_contains_area(&self, target: Area) -> bool {
        if target.is_empty() {
            return false;
        }
        if self.area() == target {
            return true;
        }
        fn walk(widget: &WidgetRef, target: Area) -> bool {
            if widget.area() == target {
                return true;
            }
            let mut hit = false;
            widget.children(&mut |_, child| {
                if !hit && walk(&child, target) {
                    hit = true;
                }
            });
            hit
        }
        self.view.children.iter().any(|(_, c)| walk(c, target))
    }

    fn blocked_by_sweep_lock(&self, cx: &Cx) -> bool {
        let Some(lock) = cx.sweep_lock_area() else {
            return false;
        };
        let area = self.area();
        area.draw_list_id() != lock.draw_list_id()
    }

    fn publish(&mut self, cx: &mut Cx) {
        let area = self.area();
        if !self.visible() || self.text.is_empty() || area.is_empty() {
            KitHost::hide_tooltip(cx, self.widget_uid());
            return;
        }
        let Some(anchor_rect) = KitHost::resolved_area_rect(cx, area) else {
            KitHost::hide_tooltip(cx, self.widget_uid());
            return;
        };
        let tok = self
            .alive_token
            .get_or_insert_with(|| Rc::new(Cell::new(true)))
            .clone();
        tok.set(true);
        let child_weak = self.sole_child().map(WidgetRef::downgrade);
        KitHost::show_tooltip(
            cx,
            TooltipRequest {
                owner_uid: self.widget_uid(),
                owner_alive: Some(Rc::downgrade(&tok)),
                child_weak,
                anchor_area: area,
                anchor_rect,
                text: self.text.clone(),
                placement: self.placement.to_model(),
            },
        );
    }

    pub fn dismiss(&mut self, cx: &mut Cx) {
        self.hovered = false;
        self.focused = false;
        self.pointer_pressed = false;
        KitHost::hide_tooltip(cx, self.widget_uid());
    }

    pub fn set_tooltip_text(&mut self, cx: &mut Cx, text: impl Into<String>) {
        self.text = text.into();
        if self.text.is_empty() {
            self.dismiss(cx);
        } else if self.hovered || self.focused {
            self.publish(cx);
        }
    }

    pub fn placement(&self) -> TooltipPlacement {
        self.placement.to_model()
    }

    pub fn set_placement(&mut self, cx: &mut Cx, placement: TooltipPlacement) {
        let side = KitTooltipSide::from_model(placement);
        self.runtime_placement = side;
        self.placement = side;
        if self.hovered || self.focused {
            self.publish(cx);
        }
    }
}

impl Widget for KitTooltip {
    fn is_interactive(&self) -> bool {
        // The wrapper itself is never a leaf keyboard stop; its wrapped child is visited via `children()`.
        false
    }

    fn lets_secondary_press_through(&self) -> bool {
        self.sole_child().map_or(
            self.view.children.is_empty(),
            WidgetRef::lets_secondary_press_through,
        )
    }

    fn semantics(&self, _cx: &Cx, node: &mut a11y_tree::Node) {
        if self.text.is_empty() {
            node.role = a11y_tree::Role::Generic;
            return;
        }
        // Describe the wrapped control via `description` (keeping `name` empty so
        // the child's own accessible `name` is never overwritten); `KitHost` emits
        // the named floating `Role::Tooltip` part while the bubble is shown.
        node.role = a11y_tree::Role::Tooltip;
        makepad_platform::a11y::set_string(&mut node.description, &self.text);
    }

    fn handle_event(&mut self, cx: &mut Cx, event: &Event, scope: &mut Scope) {
        // Record pointer/touch interactions before dispatching to children so any
        // `Event::KeyFocus` queued during `FingerDown` / `FingerUp` is recognized as pointer-originated.
        let area_before = self.area();
        match event {
            Event::MouseDown(md)
                if !self.blocked_by_sweep_lock(cx)
                    && area_before.is_valid(cx)
                    && area_before.rect(cx).contains(md.abs) =>
            {
                self.pointer_pressed = true;
                self.suppress_focus_redraw = Some(cx.redraw_id());
            }
            Event::MouseUp(_) => {
                if self.pointer_pressed {
                    self.suppress_focus_redraw = Some(cx.redraw_id());
                }
            }
            Event::TouchUpdate(tu) if area_before.is_valid(cx) => {
                let rect = area_before.rect(cx);
                if tu.touches.iter().any(|t| rect.contains(t.abs)) {
                    self.suppress_focus_redraw = Some(cx.redraw_id());
                }
            }
            _ => {}
        }

        self.view.handle_event(cx, event, scope);

        if !self.visible() {
            if self.hovered || self.focused {
                self.dismiss(cx);
            }
            return;
        }

        let area = self.area();
        match event {
            Event::ClearHover | Event::MouseLeave(_) | Event::WindowLostFocus(_) => {
                self.pointer_pressed = false;
                if self.hovered {
                    self.hovered = false;
                    if !self.focused {
                        KitHost::hide_tooltip(cx, self.widget_uid());
                    }
                }
            }
            Event::MouseMove(mm) => {
                let over = !self.pointer_pressed
                    && !self.blocked_by_sweep_lock(cx)
                    && KitHost::resolved_area_rect(cx, area).is_some_and(|r| r.contains(mm.abs));
                if over != self.hovered {
                    self.hovered = over;
                    if over {
                        self.publish(cx);
                    } else if !self.focused {
                        KitHost::hide_tooltip(cx, self.widget_uid());
                    }
                }
            }
            Event::MouseDown(md) => {
                let over = !self.blocked_by_sweep_lock(cx)
                    && KitHost::resolved_area_rect(cx, area).is_some_and(|r| r.contains(md.abs));
                if over {
                    self.hovered = false;
                    self.focused = false;
                    KitHost::hide_tooltip(cx, self.widget_uid());
                }
            }
            Event::MouseUp(_) => {
                self.pointer_pressed = false;
            }
            Event::KeyFocus(kf) => {
                let now_in = self.subtree_contains_area(kf.focus);
                let suppressed =
                    self.pointer_pressed || self.suppress_focus_redraw == Some(cx.redraw_id());
                if now_in && !suppressed && !self.blocked_by_sweep_lock(cx) {
                    self.focused = true;
                    self.publish(cx);
                } else if !now_in && self.focused {
                    self.focused = false;
                    if !self.hovered {
                        KitHost::hide_tooltip(cx, self.widget_uid());
                    }
                }
            }
            Event::KeyDown(key) => {
                self.suppress_focus_redraw = None;
                if key.key_code == KeyCode::Escape
                    && !key.is_repeat
                    && (self.hovered || self.focused)
                    && !KitHost::has_any_open_menu(cx)
                {
                    self.hovered = false;
                    self.focused = false;
                    KitHost::hide_tooltip(cx, self.widget_uid());
                }
            }
            _ => {}
        }
    }

    fn draw_walk(&mut self, cx: &mut Cx2d, scope: &mut Scope, walk: Walk) -> DrawStep {
        if !self.visible() {
            self.last_drawn_redraw = None;
            if self.hovered || self.focused {
                self.dismiss(cx.cx);
            }
            return DrawStep::done();
        }
        // If this wrapper was previously hidden/un-drawn (e.g. inside a closed modal that just
        // re-opened), drop any stale hover state before drawing.
        if self.last_drawn_redraw.is_none() && self.hovered && !self.area().is_valid(cx.cx) {
            self.hovered = false;
        }
        let step = match self.sole_child() {
            Some(child) => child.draw_walk(cx, scope, walk),
            None => self.view.draw_walk(cx, scope, walk),
        };
        if step.is_done() {
            self.last_drawn_redraw = Some(cx.cx.redraw_id);
            if self.hovered || self.focused {
                // Only refresh the live `Area` handle here: parent `Align` containers
                // have not called `end_turtle()` yet, so `area.rect(cx)` is not final until
                // the draw pass finishes. `KitHost` resolves the post-`end_turtle` rect.
                KitHost::refresh_tooltip_area(cx.cx, self.widget_uid(), self.area());
            }
        }
        step
    }
}

impl KitTooltipRef {
    pub fn set_tooltip_text(&self, cx: &mut Cx, text: impl Into<String>) {
        if let Some(mut t) = self.borrow_mut() {
            t.set_tooltip_text(cx, text);
        }
    }

    pub fn placement(&self) -> TooltipPlacement {
        self.borrow()
            .map_or(TooltipPlacement::Top, |t| t.placement())
    }

    pub fn set_placement(&self, cx: &mut Cx, placement: TooltipPlacement) {
        if let Some(mut t) = self.borrow_mut() {
            t.set_placement(cx, placement);
        }
    }

    pub fn dismiss(&self, cx: &mut Cx) {
        if let Some(mut t) = self.borrow_mut() {
            t.dismiss(cx);
        }
    }
}
