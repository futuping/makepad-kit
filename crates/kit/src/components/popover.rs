//! Anchored interactive floating panel (`KitPopover`, `K-021`) aligned with
//! `shadcn/ui` Base (`base-nova`) Popover and coordinated with `KitHost`.
//!
//! Renders its inline trigger child(ren) in normal flow while floating `panel`
//! in `OverlayTier::Popup` (`w-72` = `288px` default, `rounded-lg` = `10px`,
//! `p-2.5` = `10px`, `gap-2.5` = `10px`, `sideOffset = 4`, `1px` `p.popover_stroke`,
//! `shadow-md`, `100ms` fade/slide-in). Shares `KitHost`'s post-layout anchor
//! tracking, 4-corner viewport flip & clamping, scroll following, clipped-out /
//! unmounted anchor auto-cleanup, layered `Escape` unwinding (`Menu -> Popover -> Dialog`),
//! click-away dismissal without click-through, and opener focus restoration.
use crate::{
    components::host::{
        first_registered_nav_stop_in, has_composing_or_dragging_in, lift_sweep_lock_for_area,
        model_placement_to_makepad, place_anchored_overlay, rects_differ,
        resolve_tracked_anchor_rect, resolved_area_rect, restore_sweep_lock_for_area,
        AnchorTrackState, CapturedOpener, KitHost,
    },
    makepad_widgets::{overlay_place::claim_escape, widget::WidgetWeakRef, *},
    navigation,
};
pub use makepad_kit_model::{
    OverlayAlign, OverlayCloseReason, OverlayPlacement, OverlaySide, PopoverMetrics,
};
use std::{cell::Cell, rc::Rc};

const POP: PopoverMetrics = PopoverMetrics::DEFAULT;
const PANEL_SCRATCH_ORIGIN: f64 = 48.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Script, ScriptHook)]
#[repr(u32)]
pub enum KitPopoverPlacement {
    #[default]
    #[pick]
    BottomCenter = 0,
    BottomStart = 1,
    BottomEnd = 2,
    TopCenter = 3,
    TopStart = 4,
    TopEnd = 5,
    LeftCenter = 6,
    LeftStart = 7,
    LeftEnd = 8,
    RightCenter = 9,
    RightStart = 10,
    RightEnd = 11,
}

impl KitPopoverPlacement {
    pub const fn to_model(self) -> OverlayPlacement {
        match self {
            Self::BottomCenter => OverlayPlacement::BottomCenter,
            Self::BottomStart => OverlayPlacement::BottomStart,
            Self::BottomEnd => OverlayPlacement::BottomEnd,
            Self::TopCenter => OverlayPlacement::TopCenter,
            Self::TopStart => OverlayPlacement::TopStart,
            Self::TopEnd => OverlayPlacement::TopEnd,
            Self::LeftCenter => OverlayPlacement::LeftCenter,
            Self::LeftStart => OverlayPlacement::LeftStart,
            Self::LeftEnd => OverlayPlacement::LeftEnd,
            Self::RightCenter => OverlayPlacement::RightCenter,
            Self::RightStart => OverlayPlacement::RightStart,
            Self::RightEnd => OverlayPlacement::RightEnd,
        }
    }

    pub const fn from_model(place: OverlayPlacement) -> Self {
        match place {
            OverlayPlacement::BottomCenter => Self::BottomCenter,
            OverlayPlacement::BottomStart => Self::BottomStart,
            OverlayPlacement::BottomEnd => Self::BottomEnd,
            OverlayPlacement::TopCenter => Self::TopCenter,
            OverlayPlacement::TopStart => Self::TopStart,
            OverlayPlacement::TopEnd => Self::TopEnd,
            OverlayPlacement::LeftCenter => Self::LeftCenter,
            OverlayPlacement::LeftStart => Self::LeftStart,
            OverlayPlacement::LeftEnd => Self::LeftEnd,
            OverlayPlacement::RightCenter => Self::RightCenter,
            OverlayPlacement::RightStart => Self::RightStart,
            OverlayPlacement::RightEnd => Self::RightEnd,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub enum KitPopoverAction {
    #[default]
    None,
    Opened,
    Closed(OverlayCloseReason),
}

script_mod! {
    use mod.prelude.widgets_internal.*

    mod.kit.KitPopoverPlacement = set_type_default() do #(KitPopoverPlacement::script_api(vm))

    use mod.widgets.*
    let p = mod.kit.palette

    mod.kit.KitPopoverBase = #(KitPopover::register_widget(vm))
    mod.kit.KitPopover = set_type_default() do mod.kit.KitPopoverBase{
        width: Fit
        height: Fit
        flow: Right
        align: Align{x: 0.0 y: 0.5}
        clip_x: false
        clip_y: false
        open: false
        trap_focus: true
        dismissable: true
        placement: mod.kit.KitPopoverPlacement.BottomCenter
        popover_width: #(POP.default_width_px as f64)
        side_offset: #(POP.side_offset_px as f64)
        title: ""
        description: ""

        draw_backdrop +: {
            pixel: fn() {
                return vec4(0.0, 0.0, 0.0, 0.0)
            }
        }

        panel := View{
            visible: false
            width: #(POP.default_width_px as f64)
            height: Fit
            flow: Down
            padding: #(POP.padding_px as f64)
            spacing: #(POP.content_gap_px as f64)
            show_bg: true
            clip_x: false
            clip_y: false
            a11y: {role: @Dialog}

            draw_bg +: {
                open_t: uniform(1.0)
                bg_color: uniform(p.popover)
                stroke_color: uniform(p.popover_stroke)
                vertex: fn() {
                    self.vertex_pos = self.clip_and_transform_vertex(
                        self.rect_pos - vec2(10.0, 8.0),
                        self.rect_size + vec2(20.0, 20.0)
                    )
                }
                pixel: fn() {
                    let q = self.pos * (self.rect_size + vec2(20.0, 20.0)) - vec2(10.0, 8.0)
                    let dpi = max(self.draw_pass.dpi_factor, 0.001)
                    let origin = self.rect_pos + self.draw_list.view_shift
                    let lo = floor(origin * dpi + vec2(0.5)) / dpi - origin
                    let hi = floor((origin + self.rect_size) * dpi + vec2(0.5)) / dpi - origin
                    let r = min(#(POP.radius_px as f32), min(hi.x - lo.x, hi.y - lo.y) * 0.5)
                    let d = abs(q - (lo + hi) * 0.5) - (hi - lo) * 0.5 + vec2(r)
                    let dist = length(max(d, vec2(0.0))) + min(max(d.x, d.y), 0.0) - r

                    // Tailwind `shadow-md` (`0 4px 6px -1px rgb(0 0 0 / 0.1), 0 2px 4px -2px rgb(0 0 0 / 0.1)`)
                    let ds1 = abs(q - vec2(0.0, 3.0) - (lo + hi) * 0.5) - (hi - lo) * 0.5 + vec2(r)
                    let sdist1 = length(max(ds1, vec2(0.0))) + min(max(ds1.x, ds1.y), 0.0) - r
                    let ds2 = abs(q - vec2(0.0, 1.5) - (lo + hi) * 0.5) - (hi - lo) * 0.5 + vec2(r)
                    let sdist2 = length(max(ds2, vec2(0.0))) + min(max(ds2.x, ds2.y), 0.0) - r
                    let shadow_a = (
                        pow(clamp(1.0 - max(sdist1, 0.0) / 8.0, 0.0, 1.0), 2.0) * 0.10
                        + pow(clamp(1.0 - max(sdist2, 0.0) / 4.0, 0.0, 1.0), 2.0) * 0.06
                    ) * self.open_t

                    let outside = clamp(0.5 - dist * dpi, 0.0, 1.0)
                    let inside = clamp(0.5 - (dist + 1.0) * dpi, 0.0, 1.0)
                    let card = (Pal.premul(self.bg_color) * inside
                        + Pal.premul(self.stroke_color) * (outside - inside)) * self.open_t
                    let shadow = vec4(0.0, 0.0, 0.0, shadow_a) * (1.0 - outside)
                    return card + shadow
                }
            }

            header := View{
                visible: false
                width: Fill
                height: Fit
                flow: Down
                spacing: #(POP.header_gap_px as f64)
                clip_x: false
                clip_y: false

                title_label := mod.kit.KitLabel{
                    width: Fill
                    height: Fit
                }
                description_label := mod.kit.KitLabelMuted{
                    visible: false
                    width: Fill
                    height: Fit
                    draw_text +: {
                        text_style +: {
                            line_spacing: 1.35
                        }
                    }
                }
            }

            body := View{
                width: Fill
                height: Fit
                margin: Inset{top: -4.0 bottom: -4.0 left: 0.0 right: 0.0}
                padding: Inset{top: 4.0 bottom: 4.0 left: 0.0 right: 0.0}
                flow: Down
                spacing: #(POP.content_gap_px as f64)
                clip_x: false
                clip_y: true
                scroll_bars: ScrollBars{show_scroll_x: false show_scroll_y: true}
            }
        }
    }
}

#[derive(Script, WidgetRef, WidgetSet, WidgetRegister)]
pub struct KitPopover {
    #[source]
    source: ScriptObjectRef,
    #[deref]
    view: View,

    #[live]
    draw_backdrop: DrawQuad,

    #[live(false)]
    pub open: bool,
    #[live(true)]
    pub trap_focus: bool,
    #[live(true)]
    pub dismissable: bool,
    #[live]
    pub placement: KitPopoverPlacement,
    #[live(288.0)]
    pub popover_width: f64,
    #[live(4.0)]
    pub side_offset: f64,
    #[live]
    pub title: String,
    #[live]
    pub description: String,

    #[rust]
    overlay_draw_list: Option<DrawList2d>,
    #[rust]
    seeded: bool,
    #[rust]
    is_open: bool,
    #[rust]
    runtime_trap_focus: bool,
    #[rust]
    runtime_dismissable: bool,
    #[rust]
    runtime_placement: KitPopoverPlacement,
    #[rust]
    runtime_popover_width: f64,
    #[rust]
    runtime_side_offset: f64,
    #[rust]
    locked: bool,
    #[rust]
    swallow_pointer_until_up: bool,
    #[rust]
    wants_initial_focus: bool,
    #[rust]
    focus_for_keyboard: bool,
    #[rust]
    opener: CapturedOpener,
    #[rust]
    cancel_scope: Option<CancelScope>,
    #[rust]
    anchor_rect: Rect,
    #[rust]
    panel_rect: Rect,
    #[rust]
    resolved_side: OverlaySide,
    #[rust]
    last_pass_id: Option<DrawPassId>,
    #[rust]
    track_next_frame: NextFrame,
    #[rust]
    anim_next_frame: NextFrame,
    #[rust]
    anim_start: Option<f64>,
    #[rust]
    anim_t: f32,
    #[rust]
    alive_token: Option<Rc<Cell<bool>>>,
}

impl ScriptHook for KitPopover {
    fn on_after_new(&mut self, vm: &mut ScriptVm) {
        self.overlay_draw_list = Some(DrawList2d::script_new(vm));
        self.alive_token = Some(Rc::new(Cell::new(false)));
        self.anim_t = 1.0;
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
        let cx = vm.cx_mut();
        if !self.seeded && !apply.is_reload() {
            self.seeded = true;
            self.runtime_trap_focus = self.trap_focus;
            self.runtime_dismissable = self.dismissable;
            self.runtime_placement = self.placement;
            self.runtime_popover_width = self.popover_width;
            self.runtime_side_offset = self.side_offset;
            if self.open {
                let opener = CapturedOpener::default();
                self.open_with_captured(cx, false, opener, false);
            } else {
                self.set_panel_visible_no_redraw(cx, false);
            }
        } else if apply.is_reload() {
            self.open = self.is_open;
            self.trap_focus = self.runtime_trap_focus;
            self.dismissable = self.runtime_dismissable;
            self.placement = self.runtime_placement;
            self.popover_width = self.runtime_popover_width;
            self.side_offset = self.runtime_side_offset;
            self.set_panel_visible_no_redraw(cx, self.is_open);
        } else {
            self.open = self.is_open;
            self.runtime_trap_focus = self.trap_focus;
            self.runtime_dismissable = self.dismissable;
            self.runtime_placement = self.placement;
            self.runtime_popover_width = self.popover_width;
            self.runtime_side_offset = self.side_offset;
            self.set_panel_visible_no_redraw(cx, self.is_open);
        }
        if let Some(dl) = &self.overlay_draw_list {
            dl.redraw(cx);
        }
    }
}

impl Drop for KitPopover {
    fn drop(&mut self) {
        if let Some(tok) = &self.alive_token {
            tok.set(false);
        }
        self.locked = false;
        self.swallow_pointer_until_up = false;
        self.cancel_scope = None;
    }
}

impl WidgetNode for KitPopover {
    fn widget_uid(&self) -> WidgetUid {
        self.view.widget_uid()
    }

    fn walk(&mut self, cx: &mut Cx) -> Walk {
        self.view.walk(cx)
    }

    fn area(&self) -> Area {
        self.trigger_area()
    }

    fn visible(&self) -> bool {
        self.view.visible() && self.has_visible_trigger()
    }

    fn set_visible(&mut self, cx: &mut Cx, visible: bool) {
        if !visible {
            if self.is_open {
                self.close_with_reason(cx, OverlayCloseReason::AnchorUnmounted, true);
            }
            self.clear_swallow_and_lock(cx);
        }
        self.view.set_visible(cx, visible);
    }

    fn redraw(&mut self, cx: &mut Cx) {
        self.view.redraw(cx);
        if let Some(dl) = &self.overlay_draw_list {
            dl.redraw(cx);
        }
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
        if !self.visible() {
            return 0;
        }
        let parts = crate::selection::collect_child_selection_parts(
            self.trigger_children().into_iter().map(|c| (c, "\n")),
        );
        crate::selection::parts_text_len(&parts)
    }

    fn selection_point_to_char_index(&self, cx: &Cx, abs: DVec2) -> Option<usize> {
        if !self.visible() {
            return None;
        }
        let parts = crate::selection::collect_child_selection_parts(
            self.trigger_children().into_iter().map(|c| (c, "\n")),
        );
        crate::selection::parts_point_to_char_index(cx, self.trigger_area(), &parts, abs)
    }

    fn selection_set(&mut self, anchor: usize, cursor: usize) {
        let parts = crate::selection::collect_child_selection_parts(
            self.trigger_children().into_iter().map(|c| (c, "\n")),
        );
        crate::selection::parts_selection_set(&parts, anchor, cursor);
    }

    fn selection_clear(&mut self) {
        crate::selection::parts_selection_clear(self.trigger_children());
    }

    fn selection_select_all(&mut self) {
        let parts = crate::selection::collect_child_selection_parts(
            self.trigger_children().into_iter().map(|c| (c, "\n")),
        );
        crate::selection::parts_selection_select_all(&parts);
    }

    fn selection_get_text_for_range(&self, start: usize, end: usize) -> String {
        if !self.visible() {
            return String::new();
        }
        let parts = crate::selection::collect_child_selection_parts(
            self.trigger_children().into_iter().map(|c| (c, "\n")),
        );
        crate::selection::parts_get_text_for_range(&parts, start, end)
    }

    fn selection_get_full_text(&self) -> String {
        if !self.visible() {
            return String::new();
        }
        let parts = crate::selection::collect_child_selection_parts(
            self.trigger_children().into_iter().map(|c| (c, "\n")),
        );
        crate::selection::parts_get_full_text(&parts)
    }
}

impl KitPopover {
    pub fn is_open(&self) -> bool {
        self.is_open
    }

    pub fn active_selection_region(
        &self,
        cx: &mut Cx,
    ) -> Option<crate::selection::SelectableRegionSpec> {
        if !self.is_open {
            return None;
        }
        let panel = self.view.widget(cx, ids!(panel));
        let body = self.view.widget(cx, ids!(body));
        Some(crate::selection::SelectableRegionSpec::overlay(
            panel,
            (!body.is_empty()).then_some(body),
            Some(self.draw_backdrop.area()),
            None,
            true,
        ))
    }

    pub fn panel_rect(&self) -> Option<Rect> {
        (self.is_open && self.panel_rect.size.x > 0.0 && self.panel_rect.size.y > 0.0)
            .then_some(self.panel_rect)
    }

    pub fn anchor_rect(&self) -> Option<Rect> {
        (self.is_open && self.anchor_rect.size.x > 0.0 && self.anchor_rect.size.y > 0.0)
            .then_some(self.anchor_rect)
    }

    pub fn resolved_side(&self) -> Option<OverlaySide> {
        self.is_open.then_some(self.resolved_side)
    }

    pub fn placement(&self) -> OverlayPlacement {
        self.placement.to_model()
    }

    pub fn set_placement(&mut self, cx: &mut Cx, placement: OverlayPlacement) {
        let next = KitPopoverPlacement::from_model(placement);
        self.runtime_placement = next;
        if self.placement != next {
            self.placement = next;
            self.redraw(cx);
        }
    }

    pub fn open(&mut self, cx: &mut Cx) {
        let opener = self.capture_opener_from_trigger(cx);
        let kb = navigation::is_keyboard_modality(cx);
        self.open_with_captured(cx, true, opener, kb);
    }

    pub fn close(&mut self, cx: &mut Cx) {
        self.close_with_reason(cx, OverlayCloseReason::Programmatic, true);
    }

    pub(crate) fn close_from_host(&mut self, cx: &mut Cx, reason: OverlayCloseReason) {
        if self.is_open {
            self.close_with_reason(cx, reason, true);
        }
        self.clear_swallow_and_lock(cx);
    }

    pub fn opened(&self, actions: &Actions) -> bool {
        actions
            .find_widget_action(self.widget_uid())
            .is_some_and(|wa| matches!(wa.cast::<KitPopoverAction>(), KitPopoverAction::Opened))
    }

    pub fn closed(&self, actions: &Actions) -> Option<OverlayCloseReason> {
        actions
            .find_widget_action(self.widget_uid())
            .and_then(|wa| match wa.cast::<KitPopoverAction>() {
                KitPopoverAction::Closed(reason) => Some(reason),
                _ => None,
            })
    }

    fn set_panel_visible_no_redraw(&self, cx: &mut Cx, visible: bool) {
        let panel = self.view.widget(cx, ids!(panel));
        if let Some(mut pv) = panel.borrow_mut::<View>() {
            pv.visible = visible;
        };
    }

    fn trigger_children(&self) -> Vec<WidgetRef> {
        let panel_id = live_id!(panel);
        let mut out = Vec::new();
        self.view.children(&mut |id, child| {
            if id != panel_id {
                out.push(child);
            }
        });
        out
    }

    fn has_visible_trigger(&self) -> bool {
        let triggers = self.trigger_children();
        triggers.is_empty() || triggers.iter().any(WidgetRef::visible)
    }

    pub(crate) fn trigger_area(&self) -> Area {
        for child in self.trigger_children() {
            if child.visible() && !child.area().is_empty() {
                return child.area();
            }
        }
        self.view.area()
    }

    fn trigger_has_button(subtree: &WidgetRef) -> bool {
        if subtree.try_widget_uid().is_none() || !subtree.visible() {
            return false;
        }
        if subtree.borrow::<Button>().is_some() {
            return true;
        }
        let mut found = false;
        subtree.children(&mut |_, child| {
            if !found && Self::trigger_has_button(&child) {
                found = true;
            }
        });
        found
    }

    fn find_descendant_by_area(subtree: &WidgetRef, target: Area) -> Option<WidgetWeakRef> {
        let _ = subtree.try_widget_uid()?;
        let mut child_hit = None;
        subtree.children(&mut |_, child| {
            if child_hit.is_none() {
                child_hit = Self::find_descendant_by_area(&child, target);
            }
        });
        if child_hit.is_some() {
            return child_hit;
        }
        (subtree.area() == target).then(|| subtree.downgrade())
    }

    fn capture_opener_from_trigger(&self, cx: &Cx) -> CapturedOpener {
        let current = cx.key_focus();
        let focus = if !current.is_empty() {
            current
        } else {
            cx.next_key_focus()
        };
        let mut matched_weak = WidgetWeakRef::default();
        let mut first_trigger = WidgetWeakRef::default();
        for child in self.trigger_children() {
            if first_trigger.upgrade().is_none() && child.visible() {
                first_trigger = child.downgrade();
            }
            if !focus.is_empty() && matched_weak.upgrade().is_none() {
                if let Some(hit) = Self::find_descendant_by_area(&child, focus) {
                    matched_weak = hit;
                }
            }
        }
        let chosen_weak = if matched_weak.upgrade().is_some() {
            matched_weak
        } else {
            first_trigger
        };
        let fallback_area = if !focus.is_empty() {
            focus
        } else {
            self.trigger_area()
        };
        CapturedOpener::from_parts(
            fallback_area,
            chosen_weak,
            cx.has_key_focus_from_user(fallback_area),
        )
    }

    fn open_with_captured(
        &mut self,
        cx: &mut Cx,
        emit_action: bool,
        opener: CapturedOpener,
        enter_focus: bool,
    ) {
        if self.is_open {
            return;
        }
        // Close any open popup menu in this window before raising the popover.
        if KitHost::has_open_menu_in_pass(cx, self.last_pass_id) {
            KitHost::close_any_menu_in_pass(cx, self.last_pass_id, false, false);
        }

        let live_trigger = self.trigger_area();
        if let Some(rect) = resolved_area_rect(cx, live_trigger)
            .or_else(|| resolved_area_rect(cx, self.view.area()))
        {
            self.anchor_rect = rect;
        }

        self.opener = opener;
        self.is_open = true;
        self.open = true;
        self.swallow_pointer_until_up = false;
        self.wants_initial_focus = enter_focus || self.trap_focus;
        self.focus_for_keyboard = enter_focus;
        self.resolved_side = self.placement.to_model().split().0;
        self.anim_start = None;
        self.anim_t = 0.52;
        self.anim_next_frame = cx.new_next_frame();
        self.track_next_frame = cx.new_next_frame();

        self.set_panel_visible_no_redraw(cx, true);
        self.view
            .widget(cx, ids!(body))
            .set_scroll_pos(cx, dvec2(0.0, 0.0));
        self.cancel_scope = Some(cx.begin_cancel_scope());

        let alive = self
            .alive_token
            .get_or_insert_with(|| Rc::new(Cell::new(true)))
            .clone();
        alive.set(true);
        KitHost::register_open_popover(
            cx,
            self.last_pass_id,
            self.widget_uid(),
            Rc::downgrade(&alive),
            self.draw_backdrop.area(),
        );

        if emit_action {
            cx.widget_action(self.widget_uid(), KitPopoverAction::Opened);
        }
        if let Some(dl) = &self.overlay_draw_list {
            dl.redraw(cx);
        }
        cx.redraw_all();
    }

    fn close_with_reason(&mut self, cx: &mut Cx, reason: OverlayCloseReason, emit_action: bool) {
        if !self.is_open {
            return;
        }
        // If an inner select/context menu owned by a control inside `panel` was open, close it cleanly.
        if KitHost::has_open_menu_in_pass(cx, self.last_pass_id) {
            KitHost::close_any_menu_in_pass(cx, self.last_pass_id, false, false);
        }

        self.is_open = false;
        self.open = false;
        if let Some(tok) = &self.alive_token {
            tok.set(false);
        }
        self.wants_initial_focus = false;
        self.panel_rect = Rect::default();
        self.anim_start = None;
        self.anim_t = 1.0;

        self.set_panel_visible_no_redraw(cx, false);
        if let Some(scope) = self.cancel_scope.take() {
            cx.end_cancel_scope(scope);
        }
        KitHost::unregister_open_popover(cx, self.last_pass_id, self.widget_uid());

        if let Some(dl) = &self.overlay_draw_list {
            CxDraw::set_nav_trap(cx, dl.id(), false);
            dl.redraw(cx);
        }

        if !matches!(reason, OverlayCloseReason::OutsidePointer) && !self.swallow_pointer_until_up {
            self.release_lock(cx);
        }

        if reason.should_restore_focus() {
            let mut opener = std::mem::take(&mut self.opener);
            opener.restore(cx);
        } else {
            self.opener = CapturedOpener::default();
        }

        if emit_action {
            cx.widget_action(self.widget_uid(), KitPopoverAction::Closed(reason));
        }
        cx.redraw_all();
    }

    fn take_lock(&mut self, cx: &mut Cx) {
        let area = self.draw_backdrop.area();
        if (self.is_open || self.swallow_pointer_until_up) && !self.locked && area.is_valid(cx) {
            cx.sweep_lock(area);
            self.locked = true;
            if self.is_open {
                KitHost::update_popover_backdrop_area(
                    cx,
                    self.last_pass_id,
                    self.widget_uid(),
                    area,
                );
            }
        }
    }

    fn release_lock(&mut self, cx: &mut Cx) {
        if self.locked {
            let area = self.draw_backdrop.area();
            let lifted = lift_sweep_lock_for_area(cx, area, &mut self.locked);
            self.locked = false;
            // Re-lock everything OTHER than `area` so outer dialogs/popovers keep their locks!
            if let Some(mut items) = lifted {
                items.retain(|a| a.draw_list_id() != area.draw_list_id());
                restore_sweep_lock_for_area(cx, area, true, Some(items));
            }
        }
    }

    fn clear_swallow_and_lock(&mut self, cx: &mut Cx) {
        self.swallow_pointer_until_up = false;
        self.release_lock(cx);
        if let Some(dl) = &self.overlay_draw_list {
            dl.redraw(cx);
        }
    }

    fn sync_chrome(&self, cx: &mut Cx) {
        let has_title = !self.title.is_empty();
        let has_desc = !self.description.is_empty();
        let header = self.view.widget(cx, ids!(header));
        header.set_visible(cx, has_title || has_desc);

        let title_w = self.view.widget(cx, ids!(title_label));
        title_w.set_visible(cx, has_title);
        if has_title {
            self.view
                .label(cx, ids!(title_label))
                .set_text(cx, &self.title);
        }

        let desc_w = self.view.widget(cx, ids!(description_label));
        desc_w.set_visible(cx, has_desc);
        if has_desc {
            self.view
                .label(cx, ids!(description_label))
                .set_text(cx, &self.description);
        }
    }

    fn check_live_anchor(&mut self, cx: &mut Cx) {
        if !self.is_open {
            return;
        }
        let trigger_area = self.trigger_area();
        let draw_list_freed = trigger_area
            .draw_list_id()
            .is_some_and(|id| cx.draw_lists.is_id_freed(id));
        if !self.visible() || draw_list_freed {
            self.close_with_reason(cx, OverlayCloseReason::AnchorUnmounted, true);
            self.clear_swallow_and_lock(cx);
            return;
        }
        match resolve_tracked_anchor_rect(cx, trigger_area) {
            AnchorTrackState::ClippedOut => {
                self.close_with_reason(cx, OverlayCloseReason::AnchorScrolledOut, true);
                self.clear_swallow_and_lock(cx);
            }
            AnchorTrackState::Live { unclipped, .. } => {
                if rects_differ(unclipped, self.anchor_rect) {
                    self.anchor_rect = unclipped;
                    if let Some(dl) = &self.overlay_draw_list {
                        dl.redraw(cx);
                    }
                    cx.redraw_all();
                }
            }
            AnchorTrackState::PendingRedraw => {}
        }
    }
}

impl Widget for KitPopover {
    fn semantics(&self, _cx: &Cx, node: &mut a11y_tree::Node) {
        node.role = a11y_tree::Role::Group;
        node.states.insert(a11y_tree::States::HAS_POPUP);
        node.states.set(a11y_tree::States::EXPANDED, self.is_open);
    }

    fn is_interactive(&self) -> bool {
        false
    }

    fn handle_event(&mut self, cx: &mut Cx, event: &Event, scope: &mut Scope) {
        if matches!(
            event,
            Event::WindowLostFocus(_) | Event::Pause | Event::Background
        ) && !self.is_open
            && self.swallow_pointer_until_up
        {
            self.clear_swallow_and_lock(cx);
            return;
        }

        if self.track_next_frame.is_event(event).is_some() {
            self.check_live_anchor(cx);
            if self.is_open {
                self.take_lock(cx);
            }
        }

        if let Some(nf) = self.anim_next_frame.is_event(event) {
            if self.is_open && self.anim_t < 1.0 {
                let next_t = match self.anim_start {
                    None => {
                        self.anim_start = Some(nf.time);
                        0.68
                    }
                    Some(t0) => {
                        let dt = nf.time - t0;
                        if dt <= 0.0001 || dt >= 0.10 {
                            1.0
                        } else {
                            let p = (dt / 0.10).clamp(0.0, 1.0) as f32;
                            let ease = 1.0 - (1.0 - p) * (1.0 - p) * (1.0 - p);
                            0.52 + 0.48 * ease
                        }
                    }
                };
                self.anim_t = next_t;
                if let Some(dl) = &self.overlay_draw_list {
                    dl.redraw(cx);
                }
                if self.anim_t < 0.999 {
                    self.anim_next_frame = cx.new_next_frame();
                } else {
                    self.anim_t = 1.0;
                }
            }
        }

        // Swallow the remainder (`MouseMove` -> `MouseUp` / `TouchState::Stop`) of a click-away
        // or trigger-toggle press so underlying buttons behind the dismissed popover never receive
        // click-through, and immediately unlock on release so the very next click lands normally.
        if !self.is_open && self.swallow_pointer_until_up {
            self.take_lock(cx);
            let released = matches!(event, Event::MouseUp(_) | Event::MouseLeave(_))
                || matches!(
                    event,
                    Event::TouchUpdate(tu)
                        if tu.touches.iter().any(|t| matches!(
                            t.state,
                            makepad_widgets::event::TouchState::Stop
                        ))
                );
            if released {
                self.clear_swallow_and_lock(cx);
            }
            return;
        }

        if self.is_open {
            if matches!(
                event,
                Event::Scroll(_) | Event::WindowGeomChange(_) | Event::Actions(_)
            ) {
                self.track_next_frame = cx.new_next_frame();
            }

            let panel = self.view.widget(cx, ids!(panel));

            // Layered Escape: yield to open Select/ContextMenu in `KitHost` and to active IME
            // composition or Slider drag inside `panel` before closing the topmost `KitPopover`.
            if let Event::KeyDown(key) = event {
                if key.key_code == KeyCode::Escape
                    && !key.is_repeat
                    && self.dismissable
                    && !KitHost::menu_blocks_popover_escape(cx, self.last_pass_id)
                    && !has_composing_or_dragging_in(cx, &panel)
                    && KitHost::is_topmost_popover(cx, self.last_pass_id, self.widget_uid())
                {
                    if KitHost::claim_popover_escape(cx, self.last_pass_id) {
                        let _ = claim_escape(cx);
                        self.close_with_reason(cx, OverlayCloseReason::Escape, true);
                    }
                    return;
                }
                if key.key_code == KeyCode::Tab
                    && !self.trap_focus
                    && !KitHost::menu_blocks_popover_escape(cx, self.last_pass_id)
                    && KitHost::is_topmost_popover(cx, self.last_pass_id, self.widget_uid())
                {
                    self.close_with_reason(cx, OverlayCloseReason::TabOut, true);
                    return;
                }
            }

            let scroll_pre = if let Event::Scroll(se) = event {
                let ext = self.view.view(cx, ids!(body)).scroll_extent();
                Some((se.handled_x.get() || se.handled_y.get(), ext))
            } else {
                None
            };

            let backdrop_area = self.draw_backdrop.area();
            let lifted = lift_sweep_lock_for_area(cx, backdrop_area, &mut self.locked);
            let inner_held = cx.sweep_lock_area().is_some()
                || KitHost::has_open_menu_in_pass(cx, self.last_pass_id);

            panel.handle_event(cx, event, scope);

            restore_sweep_lock_for_area(cx, backdrop_area, self.is_open, lifted);
            if !self.is_open {
                return;
            }

            // Allow wheel/trackpad scrolling on outer scroll containers when:
            // - the pointer is outside `panel_rect`,
            // - `panel.body` has no scrollable overflow (`total <= visible + 0.5`), or
            // - an outer scroll container already latched this gesture before `panel` drifted
            //   under the stationary cursor (`was_latched_elsewhere && body_pos_unchanged`).
            // `track_next_frame` and `draw_walk` immediately re-engage `take_lock`.
            if let (Event::Scroll(se), Some((was_handled_before, pre_ext))) = (event, scroll_pre) {
                let post_ext = self.view.view(cx, ids!(body)).scroll_extent();
                let panel_scrollable = post_ext.is_some_and(|ext| {
                    ext.total.y > ext.visible.y + 0.5 || ext.total.x > ext.visible.x + 0.5
                });
                let body_moved = match (pre_ext, post_ext) {
                    (Some(a), Some(b)) => {
                        (a.pos.x - b.pos.x).abs() > 0.01 || (a.pos.y - b.pos.y).abs() > 0.01
                    }
                    _ => false,
                };
                let pass_to_outer = !self.panel_rect.contains(se.abs)
                    || !panel_scrollable
                    || (was_handled_before && !body_moved);
                if !inner_held && pass_to_outer {
                    self.release_lock(cx);
                    self.track_next_frame = cx.new_next_frame();
                    return;
                }
            }

            self.take_lock(cx);

            if !inner_held && self.dismissable && backdrop_area.is_valid(cx) {
                let outside_press = match event {
                    Event::MouseDown(me) => Some((me.abs, me.button.is_primary())),
                    Event::TouchUpdate(tu) => tu.touches.iter().find_map(|t| {
                        matches!(t.state, makepad_widgets::event::TouchState::Start)
                            .then_some((t.abs, true))
                    }),
                    _ => None,
                };
                if let Some((press_abs, is_primary)) = outside_press {
                    if !self.panel_rect.contains(press_abs) {
                        let trigger_rect =
                            resolved_area_rect(cx, self.trigger_area()).unwrap_or(self.anchor_rect);
                        let reason = if is_primary && trigger_rect.contains(press_abs) {
                            OverlayCloseReason::TriggerToggle
                        } else {
                            OverlayCloseReason::OutsidePointer
                        };
                        self.swallow_pointer_until_up = true;
                        let restore_kb = matches!(reason, OverlayCloseReason::TriggerToggle)
                            && navigation::is_keyboard_modality(cx);
                        self.is_open = false;
                        self.open = false;
                        if let Some(tok) = &self.alive_token {
                            tok.set(false);
                        }
                        self.wants_initial_focus = false;
                        self.panel_rect = Rect::default();
                        self.set_panel_visible_no_redraw(cx, false);
                        if let Some(cs) = self.cancel_scope.take() {
                            cx.end_cancel_scope(cs);
                        }
                        KitHost::unregister_open_popover(cx, self.last_pass_id, self.widget_uid());
                        if let Some(dl) = &self.overlay_draw_list {
                            CxDraw::set_nav_trap(cx, dl.id(), false);
                            dl.redraw(cx);
                        }
                        if restore_kb {
                            let mut opener = std::mem::take(&mut self.opener);
                            opener.restore(cx);
                        } else {
                            self.opener = CapturedOpener::default();
                        }
                        // Keep `self.locked` active through `MouseUp` to guarantee zero click-through!
                        cx.widget_action(self.widget_uid(), KitPopoverAction::Closed(reason));
                        cx.redraw_all();
                    }
                }
            }
            return;
        }

        // Closed state: dispatch events only to inline trigger children.
        let triggers = self.trigger_children();
        let has_button = triggers.iter().any(Self::trigger_has_button);
        let locked_out = cx.sweep_lock_area().is_some();

        let inner_actions = cx.capture_actions(|cx| {
            for child in &triggers {
                child.handle_event(cx, event, scope);
            }
        });

        let mut button_clicked = false;
        for act in &inner_actions {
            if let Some(wa) = act.as_widget_action() {
                if matches!(wa.cast::<ButtonAction>(), ButtonAction::Clicked(_)) {
                    button_clicked = true;
                }
            }
        }
        cx.extend_actions(inner_actions);

        if button_clicked && !locked_out {
            let opener = self.capture_opener_from_trigger(cx);
            let kb = navigation::is_keyboard_modality(cx);
            self.open_with_captured(cx, true, opener, kb);
            return;
        }

        if !has_button && !locked_out {
            let t_area = self.trigger_area();
            if matches!(
                event.hits(cx, t_area),
                Hit::FingerUp(fe) if fe.is_primary_hit() && !fe.cancelled && fe.is_over
            ) {
                let opener = self.capture_opener_from_trigger(cx);
                self.open_with_captured(cx, true, opener, false);
            }
        }
    }

    fn draw_walk(&mut self, cx: &mut Cx2d, scope: &mut Scope, walk: Walk) -> DrawStep {
        let pass_id = cx.inside_pass().then(|| cx.current_pass_id());
        if self.last_pass_id != pass_id {
            if self.is_open {
                KitHost::migrate_open_popover_pass(
                    cx.cx,
                    self.last_pass_id,
                    pass_id,
                    self.widget_uid(),
                );
            }
            self.last_pass_id = pass_id;
        }

        // 1. Walk inline trigger children only (`panel` hidden during inline walk without scheduling redraw).
        self.set_panel_visible_no_redraw(cx.cx, false);
        let _ = self.view.draw_walk(cx, scope, walk);

        let Some(mut draw_list) = self.overlay_draw_list.take() else {
            return DrawStep::done();
        };
        let draw_list_id = draw_list.id();

        let trap_here = self.is_open
            && self.trap_focus
            && KitHost::is_topmost_popover(cx.cx, pass_id, self.widget_uid());
        CxDraw::set_nav_trap(cx, draw_list_id, trap_here);

        let pass_size = {
            let s = cx.current_pass_size();
            if s.x > 0.0 && s.y > 0.0 {
                s
            } else {
                let t = cx.turtle().rect().size;
                if t.x > 0.0 && t.y > 0.0 {
                    t
                } else {
                    dvec2(640.0, 480.0)
                }
            }
        };

        if cx.has_overlay() {
            draw_list.begin_popup_overlay(cx);
        } else {
            draw_list.begin_always(cx);
        }
        cx.begin_root_turtle(pass_size, Layout::default());

        if self.is_open {
            self.set_panel_visible_no_redraw(cx.cx, true);
            self.sync_chrome(cx.cx);

            let margin = POP.viewport_margin_px as f64;
            let max_panel_w = (pass_size.x - 2.0 * margin).max(120.0);
            let max_panel_h = (pass_size.y - 2.0 * margin).max(96.0);
            let header_visible = self.view.widget(cx.cx, ids!(header)).visible();
            let header_reserve = if header_visible { 52.0 } else { 20.0 };
            let max_body_h = (max_panel_h - header_reserve).max(48.0);

            let body = self.view.widget(cx.cx, ids!(body));
            if let Some(mut bv) = body.borrow_mut::<View>() {
                bv.walk.height = Size::Fit {
                    min: None,
                    max: Some(FitBound::Abs(max_body_h)),
                };
            }

            let open_t = self.anim_t.clamp(0.0, 1.0);
            let panel = self.view.widget(cx.cx, ids!(panel));
            if let Some(mut pv) = panel.borrow_mut::<View>() {
                pv.walk.width = if self.popover_width > 0.0 {
                    Size::Fixed(self.popover_width.min(max_panel_w))
                } else {
                    Size::Fit {
                        min: Some(FitBound::Abs((POP.min_width_px as f64).min(max_panel_w))),
                        max: Some(FitBound::Abs(max_panel_w)),
                    }
                };
                pv.draw_bg.set_uniform(cx.cx, live_id!(open_t), &[open_t]);
            }

            // Full-pass transparent backdrop stays unshifted at `(0, 0 .. pass_size)`.
            self.draw_backdrop
                .draw_walk(cx, Walk::fill().with_abs_pos(dvec2(0.0, 0.0)));

            // Nested root turtle lays `panel` out at a positive scratch origin, measures its
            // true fitted height, places it via `place_overlay` (flipping & clamping in all
            // 4 corners), and shifts only `panel` into final position when the outer turtle closes.
            cx.begin_root_turtle(
                pass_size,
                Layout {
                    padding: Inset {
                        left: PANEL_SCRATCH_ORIGIN,
                        top: PANEL_SCRATCH_ORIGIN,
                        ..Inset::default()
                    },
                    ..Layout::default()
                },
            );
            panel.draw_all(cx, scope);
            let raw_panel_rect = panel.area().rect(cx);

            // Never overwrite `self.anchor_rect` mid-frame with an unclosed centered parent turtle;
            // only fall back to the raw inline rect if `open: true` was set before Frame 0 had any rect,
            // and schedule `track_next_frame` to reconcile post-layout coordinates cleanly.
            let anchor = if self.anchor_rect.size.x > 0.0 && self.anchor_rect.size.y > 0.0 {
                self.anchor_rect
            } else {
                let raw = self.trigger_area().rect(cx);
                self.anchor_rect = raw;
                self.track_next_frame = cx.new_next_frame();
                raw
            };

            let placed = place_anchored_overlay(
                anchor,
                raw_panel_rect.size,
                pass_size,
                margin,
                self.side_offset.max(0.0),
                model_placement_to_makepad(self.placement.to_model()),
                false,
            );
            self.resolved_side = match placed.side {
                makepad_widgets::overlay_place::Side::Top => OverlaySide::Top,
                makepad_widgets::overlay_place::Side::Bottom => OverlaySide::Bottom,
                makepad_widgets::overlay_place::Side::Left => OverlaySide::Left,
                makepad_widgets::overlay_place::Side::Right => OverlaySide::Right,
            };
            let slide_px = (1.0 - open_t) as f64 * 2.0;
            let slide_vec = match self.resolved_side {
                OverlaySide::Top => dvec2(0.0, slide_px),
                OverlaySide::Bottom => dvec2(0.0, -slide_px),
                OverlaySide::Left => dvec2(slide_px, 0.0),
                OverlaySide::Right => dvec2(-slide_px, 0.0),
            };
            self.panel_rect = placed.rect;
            let target_pos = placed.rect.pos + slide_vec;
            cx.end_pass_sized_turtle_with_shift(Area::Empty, target_pos - raw_panel_rect.pos);
        } else if self.swallow_pointer_until_up {
            self.draw_backdrop
                .draw_walk(cx, Walk::fill().with_abs_pos(dvec2(0.0, 0.0)));
        }

        cx.end_pass_sized_turtle();
        draw_list.end(cx);
        self.overlay_draw_list = Some(draw_list);

        if self.is_open || self.swallow_pointer_until_up {
            self.take_lock(cx.cx);
        } else {
            self.release_lock(cx.cx);
        }

        if self.is_open && self.wants_initial_focus {
            self.wants_initial_focus = false;
            let body = self.view.widget(cx.cx, ids!(body));
            let header = self.view.widget(cx.cx, ids!(header));
            if let Some(target) =
                first_registered_nav_stop_in(cx.cx, draw_list_id, &[&body, &header])
            {
                cx.set_key_focus(target);
            } else if self.focus_for_keyboard && self.trap_focus {
                cx.set_key_focus(Area::Empty);
            }
        }

        DrawStep::done()
    }
}

impl KitPopoverRef {
    pub fn is_open(&self) -> bool {
        self.borrow().is_some_and(|p| p.is_open())
    }

    pub fn panel_rect(&self) -> Option<Rect> {
        self.borrow().and_then(|p| p.panel_rect())
    }

    pub fn anchor_rect(&self) -> Option<Rect> {
        self.borrow().and_then(|p| p.anchor_rect())
    }

    pub fn resolved_side(&self) -> Option<OverlaySide> {
        self.borrow().and_then(|p| p.resolved_side())
    }

    pub fn placement(&self) -> OverlayPlacement {
        self.borrow()
            .map_or(OverlayPlacement::BottomCenter, |p| p.placement())
    }

    pub fn set_placement(&self, cx: &mut Cx, placement: OverlayPlacement) {
        if let Some(mut p) = self.borrow_mut() {
            p.set_placement(cx, placement);
        }
    }

    pub fn open(&self, cx: &mut Cx) {
        if self.is_open() {
            return;
        }
        let opener = CapturedOpener::capture(cx);
        let kb = navigation::is_keyboard_modality(cx);
        if let Some(mut p) = self.borrow_mut() {
            p.open_with_captured(cx, true, opener, kb);
        }
    }

    pub fn close(&self, cx: &mut Cx) {
        if let Some(mut p) = self.borrow_mut() {
            p.close(cx);
        }
    }

    pub fn opened(&self, actions: &Actions) -> bool {
        self.borrow().is_some_and(|p| p.opened(actions))
    }

    pub fn closed(&self, actions: &Actions) -> Option<OverlayCloseReason> {
        self.borrow().and_then(|p| p.closed(actions))
    }
}
