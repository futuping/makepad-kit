//! Transparent tooltip wrapper (`KitTooltip`) aligned with shadcn/ui Base Tooltip
//! and rendered by the window's single `KitHost`.
//!
//! Reveals on pointer hover or keyboard focus without overwriting the wrapped
//! control's `a11y_name`, flips side (`Top <-> Bottom`, `Left <-> Right`) and
//! clamps inboard near window edges, and dismisses immediately when the anchor
//! loses hover/focus, hides, or is unmounted/destroyed.
use crate::{
    components::host::{KitHost, TooltipRequest},
    makepad_widgets::*,
};
pub use makepad_kit_model::{TooltipMetrics, TooltipPlacement};
use std::{cell::Cell, rc::Rc};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Script, ScriptHook)]
#[repr(u32)]
pub enum KitTooltipSide {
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
    hovered: bool,
    #[rust]
    focused: bool,
    #[rust]
    pointer_pressed: bool,
    #[rust]
    alive_token: Option<Rc<Cell<bool>>>,
}

impl ScriptHook for KitTooltip {
    fn on_after_new(&mut self, _vm: &mut ScriptVm) {
        self.alive_token = Some(Rc::new(Cell::new(true)));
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
        if !visible && self.view.visible {
            self.dismiss(cx);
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
        if !self.visible() || self.text.is_empty() || area.is_empty() || !area.is_valid(cx) {
            KitHost::hide_tooltip(cx, self.widget_uid());
            return;
        }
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
                anchor_rect: area.rect(cx),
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
        if self.hovered || self.focused {
            self.publish(cx);
        }
    }

    pub fn set_placement(&mut self, cx: &mut Cx, placement: TooltipPlacement) {
        self.placement = KitTooltipSide::from_model(placement);
        if self.hovered || self.focused {
            self.publish(cx);
        }
    }
}

impl Widget for KitTooltip {
    fn is_interactive(&self) -> bool {
        self.sole_child()
            .map_or(!self.view.children.is_empty(), WidgetRef::is_interactive)
    }

    fn lets_secondary_press_through(&self) -> bool {
        self.sole_child().map_or(
            self.view.children.is_empty(),
            WidgetRef::lets_secondary_press_through,
        )
    }

    fn semantics(&self, _cx: &Cx, node: &mut a11y_tree::Node) {
        // Describe the wrapped control via `description` (keeping `name` empty so
        // the child's own accessible `name` is never overwritten); `KitHost` emits
        // the named floating `Role::Tooltip` part while the bubble is shown.
        node.role = a11y_tree::Role::Tooltip;
        makepad_platform::a11y::set_string(&mut node.description, &self.text);
    }

    fn handle_event(&mut self, cx: &mut Cx, event: &Event, scope: &mut Scope) {
        self.view.handle_event(cx, event, scope);

        if !self.visible() {
            if self.hovered || self.focused {
                self.dismiss(cx);
            }
            return;
        }

        let area = self.area();
        match event {
            Event::MouseMove(mm) => {
                let over = !self.blocked_by_sweep_lock(cx) && area.is_valid(cx) && {
                    let r = area.rect(cx);
                    r.size.x > 0.0 && r.size.y > 0.0 && r.contains(mm.abs)
                };
                if over != self.hovered {
                    self.hovered = over;
                    if over {
                        self.publish(cx);
                    } else if !self.focused {
                        KitHost::hide_tooltip(cx, self.widget_uid());
                    }
                }
            }
            Event::MouseLeave(_) => {
                if self.hovered {
                    self.hovered = false;
                    if !self.focused {
                        KitHost::hide_tooltip(cx, self.widget_uid());
                    }
                }
            }
            Event::MouseDown(md) => {
                let over = !self.blocked_by_sweep_lock(cx)
                    && area.is_valid(cx)
                    && area.rect(cx).contains(md.abs);
                if over {
                    self.pointer_pressed = true;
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
                if now_in && !self.pointer_pressed && !self.blocked_by_sweep_lock(cx) {
                    self.focused = true;
                    self.publish(cx);
                } else if !now_in && self.focused {
                    self.focused = false;
                    if !self.hovered {
                        KitHost::hide_tooltip(cx, self.widget_uid());
                    }
                }
            }
            Event::KeyDown(key)
                if key.key_code == KeyCode::Escape
                    && !key.is_repeat
                    && (self.hovered || self.focused)
                    && !KitHost::has_any_open_menu(cx) =>
            {
                self.hovered = false;
                self.focused = false;
                KitHost::hide_tooltip(cx, self.widget_uid());
            }
            _ => {}
        }
    }

    fn draw_walk(&mut self, cx: &mut Cx2d, scope: &mut Scope, walk: Walk) -> DrawStep {
        if !self.visible() {
            if self.hovered || self.focused {
                self.dismiss(cx.cx);
            }
            return DrawStep::done();
        }
        let step = match self.sole_child() {
            Some(child) => child.draw_walk(cx, scope, walk),
            None => self.view.draw_walk(cx, scope, walk),
        };
        if step.is_done() && (self.hovered || self.focused) {
            self.publish(cx.cx);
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
