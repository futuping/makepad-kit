//! Per-window floating layer host (`KitHost`).
//!
//! Mount `KitHost{}` once as the last child of a window's `body` (`Walk::empty()`).
//! It enforces a single popup-menu layer (`KitSelect`) and a single tooltip layer
//! (`KitTooltip` + backward-compatible upstream `TipAction`) per window/pass,
//! renders in `OverlayTier::Popup` above any open `KitDialog`, coordinates
//! layered `Escape` dismissal (`Select` menu before `Dialog`), and swallows
//! click-away pointer gestures without click-through.
use crate::{
    components::select::{KitSelect, KitSelectAction},
    makepad_widgets::{
        overlay_place::{place_overlay, PlaceAlign, PlaceRequest, Placement, Side},
        tip::{TipAction, TipPlace},
        *,
    },
};
use makepad_kit_model::{
    can_commit_select_option, step_enabled_option_index, SelectMetrics, SelectOption, SelectSize,
    TooltipMetrics, TooltipPlacement,
};
use makepad_widgets::widget::WidgetWeakRef;
use std::{cell::Cell, collections::HashMap, rc::Weak};

const SELECT_MD: SelectMetrics = SelectSize::Default.metrics();
const TIP_MD: TooltipMetrics = TooltipMetrics::DEFAULT;

#[derive(Clone, Debug)]
pub(crate) struct SelectMenuRequest {
    pub owner_uid: WidgetUid,
    pub owner_alive: Option<Weak<Cell<bool>>>,
    pub trigger_area: Area,
    pub anchor_rect: Rect,
    pub options: Vec<SelectOption>,
    pub selected_id: String,
    pub highlighted: Option<usize>,
}

#[derive(Clone)]
pub(crate) struct TooltipRequest {
    pub owner_uid: WidgetUid,
    pub owner_alive: Option<Weak<Cell<bool>>>,
    pub child_weak: Option<WidgetWeakRef>,
    pub anchor_area: Area,
    pub anchor_rect: Rect,
    pub text: String,
    pub placement: TooltipPlacement,
}

#[derive(Clone, Debug)]
struct DrawnMenu {
    rect: Rect,
    rows: Vec<Rect>,
    options: Vec<SelectOption>,
    selected_id: String,
}

#[derive(Clone, Debug)]
struct DrawnTooltip {
    text: String,
    rect: Rect,
    placement: TooltipPlacement,
}

#[derive(Default)]
struct KitOverlayBus {
    /// Enforces a single active `KitHost` per `DrawPassId` on each redraw (`(host_uid, redraw_id)`).
    active_host_by_pass: HashMap<DrawPassId, (WidgetUid, u64)>,
    open_menu: Option<SelectMenuRequest>,
    menu_cancel_scope: Option<CancelScope>,
    /// True during an `Escape` press that closed an open menu so an underlying `KitDialog`
    /// walked in the same key gesture does not also close.
    escape_consumed_by_menu: bool,
    /// Records the `KitSelect` owner whose menu just closed on the current `KeyDown` so
    /// `EventOrder::Up` dispatch does not immediately re-open that select on the same key event.
    menu_closed_on_keydown_for: Option<WidgetUid>,
    active_tooltip: Option<TooltipRequest>,
    /// Stack of currently open `KitDialog` widget UIDs in activation order.
    open_dialogs: Vec<WidgetUid>,
}

fn ensure_bus(cx: &mut Cx) -> &mut KitOverlayBus {
    if !cx.has_global::<KitOverlayBus>() {
        cx.set_global(KitOverlayBus::default());
    }
    cx.get_global::<KitOverlayBus>()
}

fn try_bus(cx: &Cx) -> Option<&KitOverlayBus> {
    cx.get_global_ref::<KitOverlayBus>()
}

/// Refreshes `area` to the current `redraw_id` of its draw list if still live.
pub(crate) fn refresh_area_after_redraws(cx: &Cx, area: Area) -> Area {
    match area {
        Area::Empty => Area::Empty,
        Area::Instance(inst) => {
            let Some(list) = cx.draw_lists.checked_index(inst.draw_list_id) else {
                return Area::Empty;
            };
            if cx.draw_lists.is_id_freed(inst.draw_list_id) {
                return Area::Empty;
            }
            if list.redraw_id == inst.redraw_id {
                return area;
            }
            if inst.draw_item_id >= list.draw_items.len() {
                return Area::Empty;
            }
            let item = &list.draw_items[inst.draw_item_id];
            let Some(call) = item.kind.draw_call() else {
                return Area::Empty;
            };
            let end = inst.instance_offset + inst.instance_count.max(1) * call.total_instance_slots;
            if item
                .instances
                .as_ref()
                .is_none_or(|buffer| buffer.len() < end)
            {
                return Area::Empty;
            }
            Area::Instance(InstanceArea {
                redraw_id: list.redraw_id,
                ..inst
            })
        }
        Area::Rect(ra) => {
            let Some(list) = cx.draw_lists.checked_index(ra.draw_list_id) else {
                return Area::Empty;
            };
            if cx.draw_lists.is_id_freed(ra.draw_list_id) || ra.rect_id >= list.rect_area_count {
                return Area::Empty;
            }
            Area::Rect(RectArea {
                redraw_id: list.redraw_id,
                ..ra
            })
        }
    }
}

script_mod! {
    use mod.prelude.widgets_internal.*
    use mod.widgets.*
    let p = mod.kit.palette

    mod.kit.DrawKitPopupSurfaceBase = #(DrawKitPopupSurface::script_component(vm))
    set_type_default() do #(DrawKitPopupSurface::script_shader(vm)){
        ..mod.draw.DrawQuad
    }

    mod.kit.DrawKitMenuItemBase = #(DrawKitMenuItem::script_component(vm))
    set_type_default() do #(DrawKitMenuItem::script_shader(vm)){
        ..mod.draw.DrawQuad
    }

    mod.kit.DrawKitTooltipBubbleBase = #(DrawKitTooltipBubble::script_component(vm))
    set_type_default() do #(DrawKitTooltipBubble::script_shader(vm)){
        ..mod.draw.DrawQuad
    }

    mod.kit.KitHostBase = #(KitHost::register_widget(vm))
    mod.kit.KitHost = set_type_default() do mod.kit.KitHostBase{
        width: 0
        height: 0

        draw_menu_backdrop +: {
            pixel: fn() {
                return vec4(0.0, 0.0, 0.0, 0.0)
            }
        }

        draw_menu_surface +: {
            radius: #(SELECT_MD.popup_radius_px as f32)
            bg_color: uniform(p.popover)
            stroke_color: uniform(p.popover_stroke)

            vertex: fn() {
                self.vertex_pos = self.clip_and_transform_vertex(
                    self.rect_pos - vec2(8.0, 6.0),
                    self.rect_size + vec2(16.0, 16.0)
                )
            }

            pixel: fn() {
                let q = self.pos * (self.rect_size + vec2(16.0, 16.0)) - vec2(8.0, 6.0)
                let dpi = max(self.draw_pass.dpi_factor, 0.001)
                let origin = self.rect_pos + self.draw_list.view_shift
                let lo = floor(origin * dpi + vec2(0.5)) / dpi - origin
                let hi = floor((origin + self.rect_size) * dpi + vec2(0.5)) / dpi - origin
                let r = min(self.radius, min(hi.x - lo.x, hi.y - lo.y) * 0.5)

                let d = abs(q - (lo + hi) * 0.5) - (hi - lo) * 0.5 + vec2(r)
                let dist = length(max(d, vec2(0.0))) + min(max(d.x, d.y), 0.0) - r

                // Soft downward shadow ring outside the card
                let ds = abs(q - vec2(0.0, 2.0) - (lo + hi) * 0.5) - (hi - lo) * 0.5 + vec2(r)
                let sdist = length(max(ds, vec2(0.0))) + min(max(ds.x, ds.y), 0.0) - r
                let shadow_a = pow(clamp(1.0 - max(sdist, 0.0) / 7.0, 0.0, 1.0), 2.0) * 0.12

                let outside = clamp(0.5 - dist * dpi, 0.0, 1.0)
                let inside = clamp(0.5 - (dist + 1.0) * dpi, 0.0, 1.0)
                let card = Pal.premul(self.bg_color) * inside
                    + Pal.premul(self.stroke_color) * (outside - inside)
                let shadow = vec4(0.0, 0.0, 0.0, shadow_a) * (1.0 - outside)
                return card + shadow
            }
        }

        draw_menu_item +: {
            radius: #(SELECT_MD.item_radius_px as f32)
            hover_color: uniform(p.popover_hover)
            check_color: uniform(p.foreground)

            pixel: fn() {
                let px = self.pos * self.rect_size
                let s = Sdf2d.viewport(px)
                if self.highlighted > 0.5 {
                    s.box(0.0, 0.0, self.rect_size.x, self.rect_size.y, self.radius)
                    s.fill(self.hover_color)
                }
                if self.selected > 0.5 {
                    let cx = self.rect_size.x - 14.0
                    let cy = self.rect_size.y * 0.5
                    s.move_to(cx - 4.5, cy + 0.2)
                    s.line_to(cx - 1.4, cy + 3.3)
                    s.line_to(cx + 4.6, cy - 3.2)
                    let dim = 1.0 - 0.5 * self.disabled
                    s.stroke(vec4(self.check_color.rgb, self.check_color.a * dim), 1.65)
                }
                return s.result
            }
        }

        draw_item_text +: {
            color_dither: 0.0
            color: p.foreground
            text_style: mod.kit.regular{
                font_size: #(SELECT_MD.item_font_px * 0.75)
                line_spacing: 1.0
            }
        }

        draw_tip_surface +: {
            radius: #(TIP_MD.radius_px as f32)
            bg_color: uniform(p.tooltip_bg)

            pixel: fn() {
                let q = self.pos * self.rect_size
                let dpi = max(self.draw_pass.dpi_factor, 0.001)
                let origin = self.rect_pos + self.draw_list.view_shift
                let lo = floor(origin * dpi + vec2(0.5)) / dpi - origin
                let hi = floor((origin + self.rect_size) * dpi + vec2(0.5)) / dpi - origin
                let r = min(self.radius, min(hi.x - lo.x, hi.y - lo.y) * 0.5)
                let d = abs(q - (lo + hi) * 0.5) - (hi - lo) * 0.5 + vec2(r)
                let dist = length(max(d, vec2(0.0))) + min(max(d.x, d.y), 0.0) - r
                let cov = clamp(0.5 - dist * dpi, 0.0, 1.0)
                return Pal.premul(self.bg_color) * cov
            }
        }

        draw_tip_text +: {
            color_dither: 0.0
            color: p.tooltip_ink
            text_style: mod.kit.regular{
                font_size: #(TIP_MD.font_px * 0.75)
                line_spacing: 1.25
            }
        }
    }
}

#[derive(Script, ScriptHook)]
#[repr(C)]
pub struct DrawKitPopupSurface {
    #[deref]
    draw_super: DrawQuad,
    #[live(10.0)]
    radius: f32,
}

#[derive(Script, ScriptHook)]
#[repr(C)]
pub struct DrawKitMenuItem {
    #[deref]
    draw_super: DrawQuad,
    #[live(8.0)]
    radius: f32,
    #[live]
    highlighted: f32,
    #[live]
    selected: f32,
    #[live]
    disabled: f32,
}

#[derive(Script, ScriptHook)]
#[repr(C)]
pub struct DrawKitTooltipBubble {
    #[deref]
    draw_super: DrawQuad,
    #[live(8.0)]
    radius: f32,
}

#[derive(Script, Widget)]
pub struct KitHost {
    #[uid]
    uid: WidgetUid,
    #[source]
    source: ScriptObjectRef,
    #[walk]
    walk: Walk,
    #[redraw]
    #[area]
    area: Area,

    #[live]
    draw_menu_backdrop: DrawQuad,
    #[live]
    draw_menu_surface: DrawKitPopupSurface,
    #[live]
    draw_menu_item: DrawKitMenuItem,
    #[live]
    draw_item_text: DrawText,
    #[live]
    draw_tip_surface: DrawKitTooltipBubble,
    #[live]
    draw_tip_text: DrawText,

    #[live(true)]
    #[visible]
    pub visible: bool,

    #[rust]
    host_draw_list: Option<DrawList2d>,
    #[rust]
    menu_draw_list: Option<DrawList2d>,
    #[rust]
    tip_draw_list: Option<DrawList2d>,
    #[rust]
    is_active: bool,
    #[rust]
    menu_locked: bool,
    #[rust]
    swallow_pointer_until_up: bool,
    #[rust]
    pressed_option: Option<usize>,
    #[rust]
    drawn_menu: Option<DrawnMenu>,
    #[rust]
    drawn_tooltip: Option<DrawnTooltip>,
    #[rust]
    base_item_ink: Option<Vec4f>,
}

impl ScriptHook for KitHost {
    fn on_after_new(&mut self, vm: &mut ScriptVm) {
        self.host_draw_list = Some(DrawList2d::script_new(vm));
        self.menu_draw_list = Some(DrawList2d::script_new(vm));
        self.tip_draw_list = Some(DrawList2d::script_new(vm));
        self.is_active = true;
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
        // Always occupy zero layout footprint in the parent body.
        self.walk = Walk::empty();
        self.base_item_ink = Some(self.draw_item_text.color);
        let cx = vm.cx_mut();
        let _ = ensure_bus(cx);
        if let Some(dl) = &self.host_draw_list {
            dl.redraw(cx);
        }
        if let Some(dl) = &self.menu_draw_list {
            dl.redraw(cx);
        }
        if let Some(dl) = &self.tip_draw_list {
            dl.redraw(cx);
        }
    }
}

impl Drop for KitHost {
    fn drop(&mut self) {
        if self.menu_locked && !self.draw_menu_backdrop.area().is_empty() {
            // Upstream window event intake automatically releases stale sweep locks
            // when this host's draw lists are dropped.
            self.menu_locked = false;
        }
    }
}

impl KitHost {
    pub fn is_active_host(&self) -> bool {
        self.is_active
    }

    pub fn has_open_menu(&self, cx: &Cx) -> bool {
        self.is_active && Self::has_any_open_menu(cx)
    }

    pub fn open_menu_rect(&self) -> Option<Rect> {
        self.drawn_menu.as_ref().map(|m| m.rect)
    }

    pub fn open_menu_row_rect(&self, index: usize) -> Option<Rect> {
        self.drawn_menu
            .as_ref()
            .and_then(|m| m.rows.get(index).copied())
    }

    pub fn active_tooltip(&self) -> Option<(&str, Rect, TooltipPlacement)> {
        self.drawn_tooltip
            .as_ref()
            .map(|t| (t.text.as_str(), t.rect, t.placement))
    }

    pub(crate) fn open_select_menu(cx: &mut Cx, mut req: SelectMenuRequest) {
        if req.highlighted.is_none() {
            req.highlighted = req
                .options
                .iter()
                .position(|o| o.enabled && o.id == req.selected_id)
                .or_else(|| req.options.iter().position(|o| o.enabled));
        }
        let scope = cx.begin_cancel_scope();
        let bus = ensure_bus(cx);
        bus.escape_consumed_by_menu = false;
        bus.menu_closed_on_keydown_for = None;
        bus.menu_cancel_scope = Some(scope);
        bus.open_menu = Some(req);
        cx.redraw_all();
    }

    pub(crate) fn sync_select_menu_anchor(
        cx: &mut Cx,
        owner_uid: WidgetUid,
        trigger_area: Area,
        anchor_rect: Rect,
        options: &[SelectOption],
        selected_id: &str,
    ) {
        let bus = ensure_bus(cx);
        let Some(open) = bus.open_menu.as_mut() else {
            return;
        };
        if open.owner_uid != owner_uid {
            return;
        }
        let prev_hi_id = open
            .highlighted
            .and_then(|idx| open.options.get(idx))
            .map(|o| o.id.clone());
        open.trigger_area = trigger_area;
        open.anchor_rect = anchor_rect;
        open.options = options.to_vec();
        open.selected_id.clear();
        open.selected_id.push_str(selected_id);
        open.highlighted = prev_hi_id
            .and_then(|id| options.iter().position(|o| o.enabled && o.id == id))
            .or_else(|| {
                options
                    .iter()
                    .position(|o| o.enabled && o.id == selected_id)
            })
            .or_else(|| options.iter().position(|o| o.enabled));
    }

    pub(crate) fn close_select_menu(
        cx: &mut Cx,
        owner_uid: Option<WidgetUid>,
        restore_focus: bool,
    ) {
        let (focus_area, closed) = {
            let bus = ensure_bus(cx);
            let should_close = match (&bus.open_menu, owner_uid) {
                (Some(open), Some(target)) => open.owner_uid == target,
                (Some(_), None) => true,
                (None, _) => false,
            };
            if !should_close {
                (Area::Empty, false)
            } else {
                let open = bus.open_menu.take();
                bus.menu_cancel_scope = None;
                let area = open.map_or(Area::Empty, |m| m.trigger_area);
                (area, true)
            }
        };
        if closed {
            if restore_focus {
                let live = refresh_area_after_redraws(cx, focus_area);
                if !live.is_empty() {
                    cx.set_key_focus(live);
                }
            }
            cx.redraw_all();
        }
    }

    pub(crate) fn is_select_menu_open(cx: &Cx, owner_uid: WidgetUid) -> bool {
        try_bus(cx)
            .and_then(|b| b.open_menu.as_ref())
            .is_some_and(|m| m.owner_uid == owner_uid)
    }

    pub(crate) fn has_any_open_menu(cx: &Cx) -> bool {
        try_bus(cx).is_some_and(|b| b.open_menu.is_some())
    }

    pub(crate) fn menu_blocks_dialog_escape(cx: &Cx) -> bool {
        try_bus(cx).is_some_and(|b| b.open_menu.is_some() || b.escape_consumed_by_menu)
    }

    pub(crate) fn menu_just_closed_for(cx: &Cx, owner_uid: WidgetUid) -> bool {
        try_bus(cx).is_some_and(|b| b.menu_closed_on_keydown_for == Some(owner_uid))
    }

    fn is_menu_owner_alive(&self, cx: &Cx, req: &SelectMenuRequest) -> bool {
        if let Some(list_id) = req.trigger_area.draw_list_id() {
            if cx.draw_lists.is_id_freed(list_id) {
                return false;
            }
        }
        if let Some(alive) = &req.owner_alive {
            let Some(cell) = alive.upgrade() else {
                return false;
            };
            if !cell.get() {
                return false;
            }
        }
        self.ancestors_visible_if_in_tree(cx, req.owner_uid)
    }

    fn is_tooltip_owner_alive(&self, cx: &Cx, req: &TooltipRequest) -> bool {
        if let Some(list_id) = req.anchor_area.draw_list_id() {
            if cx.draw_lists.is_id_freed(list_id) {
                return false;
            }
        }
        if let Some(alive) = &req.owner_alive {
            let Some(cell) = alive.upgrade() else {
                return false;
            };
            if !cell.get() {
                return false;
            }
        }
        if let Some(child_weak) = &req.child_weak {
            let Some(child) = child_weak.upgrade() else {
                return false;
            };
            if !child.visible() {
                return false;
            }
        }
        self.ancestors_visible_if_in_tree(cx, req.owner_uid)
    }

    fn ancestors_visible_if_in_tree(&self, cx: &Cx, owner_uid: WidgetUid) -> bool {
        let tree = cx.widget_tree();
        if tree.is_empty() || owner_uid == WidgetUid(0) {
            return true;
        }
        // Any shared ancestor with `self` (`KitHost`) is currently on the active `draw_walk`
        // call stack (holding `borrow_mut`), which proves it is mounted and visible.
        let mut host_ancestors = Vec::with_capacity(8);
        let mut h = Some(self.uid);
        while let Some(uid) = h.filter(|&u| u != WidgetUid(0)) {
            if host_ancestors.len() > 128 {
                break;
            }
            host_ancestors.push(uid);
            h = tree.parent_of(uid);
        }
        if tree.widget(owner_uid).is_empty() {
            // If `KitHost` itself is in `tree`, then `owner_uid` being absent means `owner_uid`
            // was unmounted from this tree; otherwise this is an unseeded standalone tree.
            let host_in_tree = tree.parent_of(self.uid).is_some() || tree.root_uid() == self.uid;
            return !host_in_tree;
        }
        let mut cur = Some(owner_uid);
        let mut depth = 0usize;
        while let Some(uid) = cur.filter(|&u| u != WidgetUid(0)) {
            if depth > 128 || host_ancestors.contains(&uid) {
                break;
            }
            let node = tree.widget(uid);
            if node.is_empty() || !node.visible() {
                return false;
            }
            cur = tree.parent_of(uid);
            depth += 1;
        }
        true
    }

    pub(crate) fn show_tooltip(cx: &mut Cx, req: TooltipRequest) {
        if req.text.is_empty() {
            Self::hide_tooltip(cx, req.owner_uid);
            return;
        }
        let bus = ensure_bus(cx);
        let changed = bus.active_tooltip.as_ref().is_none_or(|cur| {
            cur.owner_uid != req.owner_uid
                || cur.text != req.text
                || cur.placement != req.placement
                || cur.anchor_rect != req.anchor_rect
        });
        bus.active_tooltip = Some(req);
        if changed {
            cx.redraw_all();
        }
    }

    pub(crate) fn hide_tooltip(cx: &mut Cx, owner_uid: WidgetUid) {
        let bus = ensure_bus(cx);
        if bus
            .active_tooltip
            .as_ref()
            .is_some_and(|cur| cur.owner_uid == owner_uid)
        {
            bus.active_tooltip = None;
            cx.redraw_all();
        }
    }

    pub(crate) fn register_open_dialog(cx: &mut Cx, dialog_uid: WidgetUid) {
        let bus = ensure_bus(cx);
        bus.open_dialogs.retain(|&u| u != dialog_uid);
        bus.open_dialogs.push(dialog_uid);
    }

    pub(crate) fn unregister_open_dialog(cx: &mut Cx, dialog_uid: WidgetUid) {
        let bus = ensure_bus(cx);
        bus.open_dialogs.retain(|&u| u != dialog_uid);
    }

    pub(crate) fn is_topmost_dialog(cx: &Cx, dialog_uid: WidgetUid) -> bool {
        try_bus(cx).is_some_and(|b| b.open_dialogs.last() == Some(&dialog_uid))
    }

    fn release_menu_lock(&mut self, cx: &mut Cx) {
        if self.menu_locked {
            cx.sweep_unlock(self.draw_menu_backdrop.area());
            self.menu_locked = false;
        }
    }

    fn ensure_menu_lock(&mut self, cx: &mut Cx) {
        let area = self.draw_menu_backdrop.area();
        if !self.menu_locked && area.is_valid(cx) {
            cx.sweep_lock(area);
            self.menu_locked = true;
        }
    }

    fn redraw_layers(&self, cx: &mut Cx) {
        if let Some(dl) = &self.host_draw_list {
            dl.redraw(cx);
        }
        if let Some(dl) = &self.menu_draw_list {
            dl.redraw(cx);
        }
        if let Some(dl) = &self.tip_draw_list {
            dl.redraw(cx);
        }
    }

    fn commit_option(&mut self, cx: &mut Cx, index: usize) {
        let Some((owner_uid, chosen_id, trigger_area)) = ({
            let bus = ensure_bus(cx);
            bus.open_menu.as_ref().and_then(|open| {
                let opt = open.options.get(index)?;
                if !can_commit_select_option(&open.options, &opt.id) {
                    return None;
                }
                Some((open.owner_uid, opt.id.clone(), open.trigger_area))
            })
        }) else {
            return;
        };

        {
            let bus = ensure_bus(cx);
            bus.open_menu = None;
            bus.menu_cancel_scope = None;
            bus.menu_closed_on_keydown_for = Some(owner_uid);
        }
        self.pressed_option = None;

        let widget = cx.widget_tree().widget(owner_uid);
        if let Some(mut select) = widget.borrow_mut::<KitSelect>() {
            select.commit_from_host(cx, &chosen_id);
        } else {
            cx.widget_action(owner_uid, KitSelectAction::Changed(chosen_id));
        }

        let live = refresh_area_after_redraws(cx, trigger_area);
        if !live.is_empty() {
            cx.set_key_focus(live);
        }
        self.redraw_layers(cx);
        cx.redraw_all();
    }

    fn row_at_point(&self, abs: DVec2) -> Option<usize> {
        let menu = self.drawn_menu.as_ref()?;
        if !menu.rect.contains(abs) {
            return None;
        }
        menu.rows.iter().position(|r| r.contains(abs))
    }

    fn placement_for_tooltip(place: TooltipPlacement) -> Placement {
        match place {
            TooltipPlacement::Top => Placement::new(Side::Top, PlaceAlign::Center),
            TooltipPlacement::Bottom => Placement::new(Side::Bottom, PlaceAlign::Center),
            TooltipPlacement::Left => Placement::new(Side::Left, PlaceAlign::Center),
            TooltipPlacement::Right => Placement::new(Side::Right, PlaceAlign::Center),
        }
    }

    fn side_to_tooltip_placement(side: Side) -> TooltipPlacement {
        match side {
            Side::Top => TooltipPlacement::Top,
            Side::Bottom => TooltipPlacement::Bottom,
            Side::Left => TooltipPlacement::Left,
            Side::Right => TooltipPlacement::Right,
        }
    }

    fn tip_place_to_placement(place: TipPlace) -> TooltipPlacement {
        match place {
            TipPlace::Top | TipPlace::TopStart | TipPlace::TopEnd => TooltipPlacement::Top,
            TipPlace::Bottom | TipPlace::BottomStart | TipPlace::BottomEnd => {
                TooltipPlacement::Bottom
            }
            TipPlace::Left | TipPlace::LeftStart | TipPlace::LeftEnd => TooltipPlacement::Left,
            TipPlace::Right | TipPlace::RightStart | TipPlace::RightEnd => TooltipPlacement::Right,
        }
    }

    fn begin_layer_list(draw_list: &mut DrawList2d, cx: &mut Cx2d, pass_size: DVec2) {
        if cx.has_overlay() {
            draw_list.begin_overlay_last(cx);
        } else {
            draw_list.begin_always(cx);
        }
        cx.begin_root_turtle(pass_size, Layout::default());
    }

    fn end_layer_list(draw_list: &mut DrawList2d, cx: &mut Cx2d) {
        cx.end_pass_sized_turtle();
        draw_list.end(cx);
    }

    fn pass_dimensions(cx: &Cx2d) -> DVec2 {
        let size = cx.current_pass_size();
        if size.x > 0.0 && size.y > 0.0 {
            size
        } else {
            let turtle = cx.turtle().rect().size;
            if turtle.x > 0.0 && turtle.y > 0.0 {
                turtle
            } else {
                dvec2(640.0, 480.0)
            }
        }
    }
}

impl Widget for KitHost {
    fn semantics(&self, _cx: &Cx, node: &mut a11y_tree::Node) {
        node.role = a11y_tree::Role::Generic;
        let has_content =
            self.is_active && (self.drawn_menu.is_some() || self.drawn_tooltip.is_some());
        node.states.set(a11y_tree::States::HIDDEN, !has_content);
    }

    fn semantics_parts(&self, _cx: &Cx, out: &mut Vec<(u64, Option<u64>, a11y_tree::Node)>) {
        use a11y_tree::{Actions, Node, Role, States};
        if !self.is_active {
            return;
        }
        if let Some(menu) = &self.drawn_menu {
            let listbox_key = 1u64;
            out.push((
                listbox_key,
                None,
                Node {
                    role: Role::ListBox,
                    bounds: makepad_platform::a11y::semantic_rect(menu.rect),
                    set_size: menu.options.len() as u32,
                    ..Default::default()
                },
            ));
            for (index, (opt, rect)) in menu.options.iter().zip(menu.rows.iter()).enumerate() {
                let mut states = States::empty();
                states.set(States::DISABLED, !opt.enabled);
                states.set(States::SELECTED, opt.id == menu.selected_id);
                if opt.enabled {
                    states.insert(States::FOCUSABLE);
                }
                let actions = if opt.enabled {
                    Actions::PRESS | Actions::SELECT | Actions::FOCUS
                } else {
                    Actions::empty()
                };
                out.push((
                    100 + index as u64,
                    Some(listbox_key),
                    Node {
                        role: Role::Option,
                        name: opt.label.clone(),
                        value: opt.id.clone(),
                        bounds: makepad_platform::a11y::semantic_rect(*rect),
                        states,
                        actions,
                        pos_in_set: index as u32 + 1,
                        set_size: menu.options.len() as u32,
                        ..Default::default()
                    },
                ));
            }
        }
        if let Some(tip) = &self.drawn_tooltip {
            out.push((
                2,
                None,
                Node {
                    role: Role::Tooltip,
                    name: tip.text.clone(),
                    bounds: makepad_platform::a11y::semantic_rect(tip.rect),
                    ..Default::default()
                },
            ));
        }
    }

    fn handle_event(&mut self, cx: &mut Cx, event: &Event, _scope: &mut Scope) {
        if !self.is_active || !self.visible {
            return;
        }

        // Clear transient key-gesture guards on key release or pointer events.
        match event {
            Event::KeyUp(key) => {
                let bus = ensure_bus(cx);
                bus.menu_closed_on_keydown_for = None;
                if key.key_code == KeyCode::Escape {
                    bus.escape_consumed_by_menu = false;
                }
            }
            Event::KeyDown(key) => {
                let bus = ensure_bus(cx);
                bus.menu_closed_on_keydown_for = None;
                if key.key_code != KeyCode::Escape {
                    bus.escape_consumed_by_menu = false;
                }
            }
            Event::MouseDown(_) | Event::MouseMove(_) => {
                let bus = ensure_bus(cx);
                bus.escape_consumed_by_menu = false;
                bus.menu_closed_on_keydown_for = None;
            }
            _ => {}
        }

        // Backward-compatible listener for any upstream `Tip{}` action in this window.
        if let Event::Actions(actions) = event {
            for action in actions {
                if let Some(wa) = action.as_widget_action() {
                    match wa.cast::<TipAction>() {
                        TipAction::HoverIn(text, anchor) => {
                            Self::show_tooltip(
                                cx,
                                TooltipRequest {
                                    owner_uid: wa.widget_uid,
                                    owner_alive: None,
                                    child_weak: None,
                                    anchor_area: Area::Empty,
                                    anchor_rect: anchor,
                                    text,
                                    placement: TooltipPlacement::Bottom,
                                },
                            );
                        }
                        TipAction::HoverInWith(req) => {
                            Self::show_tooltip(
                                cx,
                                TooltipRequest {
                                    owner_uid: wa.widget_uid,
                                    owner_alive: None,
                                    child_weak: None,
                                    anchor_area: Area::Empty,
                                    anchor_rect: req.anchor,
                                    text: req.text,
                                    placement: Self::tip_place_to_placement(req.place),
                                },
                            );
                        }
                        TipAction::HoverOut => {
                            Self::hide_tooltip(cx, wa.widget_uid);
                        }
                        TipAction::None => {}
                    }
                }
            }
        }

        let menu_is_open = Self::has_any_open_menu(cx);

        // If a click-outside closed the menu on FingerDown, swallow the matching FingerUp
        // before releasing the sweep lock so underlying widgets never receive a stray click.
        if !menu_is_open && self.swallow_pointer_until_up {
            let was_locked = self.menu_locked;
            if was_locked {
                cx.sweep_unlock(self.draw_menu_backdrop.area());
            }
            let hit = event.hits(cx, self.draw_menu_backdrop.area());
            if matches!(hit, Hit::FingerUp(_))
                || matches!(event, Event::MouseUp(_) | Event::MouseLeave(_))
            {
                self.swallow_pointer_until_up = false;
                self.menu_locked = false;
                self.redraw_layers(cx);
                return;
            }
            if was_locked {
                cx.sweep_lock(self.draw_menu_backdrop.area());
            }
            return;
        }

        if !menu_is_open {
            self.release_menu_lock(cx);
            return;
        }

        // Keyboard handling while a `KitSelect` popup menu is open.
        if let Event::KeyDown(key) = event {
            match key.key_code {
                KeyCode::Escape if !key.is_repeat => {
                    let owner = ensure_bus(cx).open_menu.as_ref().map(|m| m.owner_uid);
                    {
                        let bus = ensure_bus(cx);
                        bus.escape_consumed_by_menu = true;
                        bus.menu_closed_on_keydown_for = owner;
                    }
                    Self::close_select_menu(cx, None, true);
                    self.swallow_pointer_until_up = false;
                    self.pressed_option = None;
                    self.release_menu_lock(cx);
                    self.redraw_layers(cx);
                    return;
                }
                KeyCode::Tab => {
                    let owner = ensure_bus(cx).open_menu.as_ref().map(|m| m.owner_uid);
                    ensure_bus(cx).menu_closed_on_keydown_for = owner;
                    Self::close_select_menu(cx, None, true);
                    self.swallow_pointer_until_up = false;
                    self.pressed_option = None;
                    self.release_menu_lock(cx);
                    self.redraw_layers(cx);
                    return;
                }
                KeyCode::ArrowDown | KeyCode::ArrowUp | KeyCode::Home | KeyCode::End => {
                    let changed = {
                        let bus = ensure_bus(cx);
                        if let Some(open) = bus.open_menu.as_mut() {
                            let next = match key.key_code {
                                KeyCode::ArrowDown => {
                                    step_enabled_option_index(&open.options, open.highlighted, 1)
                                }
                                KeyCode::ArrowUp => {
                                    step_enabled_option_index(&open.options, open.highlighted, -1)
                                }
                                KeyCode::Home => open.options.iter().position(|o| o.enabled),
                                KeyCode::End => open.options.iter().rposition(|o| o.enabled),
                                _ => open.highlighted,
                            };
                            let diff = next != open.highlighted;
                            open.highlighted = next;
                            diff
                        } else {
                            false
                        }
                    };
                    if changed {
                        self.redraw_layers(cx);
                    }
                    return;
                }
                KeyCode::ReturnKey | KeyCode::NumpadEnter | KeyCode::Space if !key.is_repeat => {
                    let hi = ensure_bus(cx)
                        .open_menu
                        .as_ref()
                        .and_then(|open| open.highlighted);
                    if let Some(index) = hi {
                        self.commit_option(cx, index);
                        self.release_menu_lock(cx);
                    }
                    return;
                }
                _ => {}
            }
        }

        // Pointer handling on the menu backdrop & option rows.
        let backdrop_area = self.draw_menu_backdrop.area();
        if !backdrop_area.is_valid(cx) {
            return;
        }
        let was_locked = self.menu_locked;
        if was_locked {
            cx.sweep_unlock(backdrop_area);
        }

        if let Event::MouseMove(mm) = event {
            let hovered = self.row_at_point(mm.abs);
            let changed = {
                let bus = ensure_bus(cx);
                if let Some(open) = bus.open_menu.as_mut() {
                    let next = hovered.filter(|&i| open.options.get(i).is_some_and(|o| o.enabled));
                    if next.is_some() && next != open.highlighted {
                        open.highlighted = next;
                        true
                    } else {
                        false
                    }
                } else {
                    false
                }
            };
            if changed {
                self.redraw_layers(cx);
            }
        }

        match event.hits(cx, backdrop_area) {
            Hit::FingerDown(fe) if fe.is_primary_hit() => {
                let menu_contains = self
                    .drawn_menu
                    .as_ref()
                    .is_some_and(|m| m.rect.contains(fe.abs));
                if !menu_contains {
                    // Click outside: dismiss menu immediately and keep swallowing until FingerUp.
                    self.pressed_option = None;
                    self.swallow_pointer_until_up = true;
                    Self::close_select_menu(cx, None, true);
                    if was_locked {
                        cx.sweep_lock(backdrop_area);
                        self.menu_locked = true;
                    }
                    self.redraw_layers(cx);
                    return;
                }
                let row = self.row_at_point(fe.abs);
                self.pressed_option = row;
                if let Some(idx) = row {
                    let bus = ensure_bus(cx);
                    if let Some(open) = bus.open_menu.as_mut() {
                        if open.options.get(idx).is_some_and(|o| o.enabled) {
                            open.highlighted = Some(idx);
                            self.redraw_layers(cx);
                        }
                    }
                }
            }
            Hit::FingerMove(fe) => {
                let row = self.row_at_point(fe.abs);
                if let Some(idx) = row {
                    let bus = ensure_bus(cx);
                    if let Some(open) = bus.open_menu.as_mut() {
                        if open.options.get(idx).is_some_and(|o| o.enabled)
                            && open.highlighted != Some(idx)
                        {
                            open.highlighted = Some(idx);
                            self.redraw_layers(cx);
                        }
                    }
                }
            }
            Hit::FingerUp(fe) if fe.is_primary_hit() && !fe.cancelled => {
                let row = self.row_at_point(fe.abs);
                let pressed = self.pressed_option.take();
                if let Some(idx) = row.filter(|&r| pressed.is_none_or(|p| p == r)) {
                    let is_enabled = ensure_bus(cx)
                        .open_menu
                        .as_ref()
                        .and_then(|m| m.options.get(idx))
                        .is_some_and(|o| o.enabled);
                    if is_enabled {
                        self.commit_option(cx, idx);
                        self.menu_locked = false;
                        return;
                    }
                    // Disabled option: refuse commit and keep the menu open with sweep lock intact.
                }
            }
            _ => {}
        }

        if was_locked && Self::has_any_open_menu(cx) {
            cx.sweep_lock(backdrop_area);
            self.menu_locked = true;
        }
    }

    fn draw_walk(&mut self, cx: &mut Cx2d, _scope: &mut Scope, _walk: Walk) -> DrawStep {
        if !self.visible {
            self.drawn_menu = None;
            self.drawn_tooltip = None;
            self.release_menu_lock(cx.cx);
            return DrawStep::done();
        }

        let pass_id = cx.inside_pass().then(|| cx.current_pass_id());
        let redraw_id = cx.cx.redraw_id;

        // Enforce single active `KitHost` per window/pass on each redraw.
        if let Some(pid) = pass_id {
            let bus = ensure_bus(cx.cx);
            match bus.active_host_by_pass.get(&pid).copied() {
                Some((owner_uid, owner_redraw))
                    if owner_redraw == redraw_id && owner_uid != self.uid =>
                {
                    self.is_active = false;
                    self.drawn_menu = None;
                    self.drawn_tooltip = None;
                    self.area = Area::Empty;
                    self.release_menu_lock(cx.cx);
                    return DrawStep::done();
                }
                _ => {
                    bus.active_host_by_pass.insert(pid, (self.uid, redraw_id));
                    self.is_active = true;
                }
            }
        } else {
            self.is_active = true;
        }

        let pass_size = Self::pass_dimensions(cx);

        // Anchor area for `KitHost`'s semantic node on the popup tier.
        if let Some(mut host_list) = self.host_draw_list.take() {
            Self::begin_layer_list(&mut host_list, cx, pass_size);
            cx.begin_turtle(Walk::fixed(0.0, 0.0), Layout::default());
            cx.end_turtle_with_area(&mut self.area);
            Self::end_layer_list(&mut host_list, cx);
            self.host_draw_list = Some(host_list);
        }

        // Validate open menu's owner anchor: if its trigger was hidden or unmounted, close immediately.
        let menu_dead = ensure_bus(cx.cx)
            .open_menu
            .clone()
            .is_some_and(|m| !self.is_menu_owner_alive(cx.cx, &m));
        if menu_dead {
            let bus = ensure_bus(cx.cx);
            bus.open_menu = None;
            bus.menu_cancel_scope = None;
        }
        let open_menu = ensure_bus(cx.cx).open_menu.clone();

        // 1. Popup Menu Layer (`KitSelect`)
        self.drawn_menu = None;
        if let Some(mut menu_list) = self.menu_draw_list.take() {
            Self::begin_layer_list(&mut menu_list, cx, pass_size);

            if let Some(open) = open_menu {
                self.draw_menu_backdrop
                    .draw_walk(cx, Walk::fill().with_abs_pos(dvec2(0.0, 0.0)));

                let pad = SELECT_MD.popup_padding_px as f64;
                let item_h = SELECT_MD.item_height_px as f64;
                let item_pad_l = SELECT_MD.item_pad_left_px as f64;
                let item_pad_r = SELECT_MD.item_pad_right_px as f64;
                let font_px = SELECT_MD.item_font_px as f64;

                let mut max_text_w = 0.0f64;
                for opt in &open.options {
                    let w = self
                        .draw_item_text
                        .prepare_single_line_run(cx, &opt.label)
                        .map(|r| r.width_in_lpxs as f64)
                        .unwrap_or_else(|| opt.label.chars().count() as f64 * font_px * 0.58);
                    max_text_w = max_text_w.max(w);
                }
                let content_w = (max_text_w + item_pad_l + item_pad_r + 2.0 * pad + 4.0)
                    .max(open.anchor_rect.size.x)
                    .max(SELECT_MD.popup_min_width_px as f64);
                let content_h = 2.0 * pad + (open.options.len() as f64) * item_h;

                let bounds = Rect {
                    pos: dvec2(4.0, 4.0),
                    size: dvec2((pass_size.x - 8.0).max(1.0), (pass_size.y - 8.0).max(1.0)),
                };
                let anchor = if open.trigger_area.is_valid(cx.cx) {
                    open.trigger_area.rect(cx.cx)
                } else {
                    open.anchor_rect
                };
                let placed = place_overlay(&PlaceRequest {
                    anchor,
                    size: dvec2(content_w, content_h),
                    bounds,
                    gap: SELECT_MD.popup_gap_px as f64,
                    placement: Placement::BOTTOM_START,
                    match_anchor_width: true,
                });

                self.draw_menu_surface.draw_abs(cx, placed.rect);

                let base_ink = self.base_item_ink.unwrap_or(self.draw_item_text.color);
                let mut rows = Vec::with_capacity(open.options.len());
                for (i, opt) in open.options.iter().enumerate() {
                    let row_rect = Rect {
                        pos: dvec2(
                            placed.rect.pos.x + pad,
                            placed.rect.pos.y + pad + i as f64 * item_h,
                        ),
                        size: dvec2((placed.rect.size.x - 2.0 * pad).max(1.0), item_h),
                    };
                    rows.push(row_rect);

                    self.draw_menu_item.highlighted = if opt.enabled && open.highlighted == Some(i)
                    {
                        1.0
                    } else {
                        0.0
                    };
                    self.draw_menu_item.selected =
                        if opt.id == open.selected_id { 1.0 } else { 0.0 };
                    self.draw_menu_item.disabled = if opt.enabled { 0.0 } else { 1.0 };
                    self.draw_menu_item.draw_abs(cx, row_rect);

                    let alpha_scale = if opt.enabled { 1.0 } else { 0.5 };
                    self.draw_item_text.color = Vec4f {
                        x: base_ink.x,
                        y: base_ink.y,
                        z: base_ink.z,
                        w: base_ink.w * alpha_scale,
                    };
                    cx.begin_turtle(
                        Walk::fixed(row_rect.size.x, row_rect.size.y).with_abs_pos(row_rect.pos),
                        Layout {
                            flow: Flow::right(),
                            align: Align { x: 0.0, y: 0.5 },
                            padding: Inset {
                                left: item_pad_l,
                                right: item_pad_r,
                                top: 0.0,
                                bottom: 0.0,
                            },
                            clip_x: true,
                            clip_y: true,
                            ..Layout::default()
                        },
                    );
                    self.draw_item_text.draw_walk(
                        cx,
                        Walk::fit(),
                        Align { x: 0.0, y: 0.5 },
                        &opt.label,
                    );
                    cx.end_turtle();
                }
                self.draw_item_text.color = base_ink;

                self.drawn_menu = Some(DrawnMenu {
                    rect: placed.rect,
                    rows,
                    options: open.options,
                    selected_id: open.selected_id,
                });
            } else if self.swallow_pointer_until_up {
                self.draw_menu_backdrop
                    .draw_walk(cx, Walk::fill().with_abs_pos(dvec2(0.0, 0.0)));
            }

            Self::end_layer_list(&mut menu_list, cx);
            self.menu_draw_list = Some(menu_list);
        }

        if self.drawn_menu.is_some() || self.swallow_pointer_until_up {
            self.ensure_menu_lock(cx.cx);
        } else {
            self.release_menu_lock(cx.cx);
        }

        // 2. Tooltip Layer (`KitTooltip` + `TipAction`), painted strictly above menus & dialogs.
        self.drawn_tooltip = None;
        let tip_dead = ensure_bus(cx.cx)
            .active_tooltip
            .clone()
            .is_some_and(|t| t.text.is_empty() || !self.is_tooltip_owner_alive(cx.cx, &t));
        if tip_dead {
            ensure_bus(cx.cx).active_tooltip = None;
        }
        let tip_req = ensure_bus(cx.cx).active_tooltip.clone();

        if let Some(mut tip_list) = self.tip_draw_list.take() {
            Self::begin_layer_list(&mut tip_list, cx, pass_size);

            if let Some(tip) = tip_req {
                let anchor = if tip.anchor_area.is_valid(cx.cx) {
                    tip.anchor_area.rect(cx.cx)
                } else {
                    tip.anchor_rect
                };
                if anchor.size.x > 0.0 && anchor.size.y > 0.0 {
                    let pad_x = TIP_MD.pad_x_px as f64;
                    let pad_y = TIP_MD.pad_y_px as f64;
                    let max_w = TIP_MD.max_width_px as f64;
                    let font_px = TIP_MD.font_px as f64;

                    let mut text_w = 0.0f64;
                    let mut raw_lines = 0.0f64;
                    for line in tip.text.lines() {
                        let lw = self
                            .draw_tip_text
                            .prepare_single_line_run(cx, line)
                            .map(|r| r.width_in_lpxs as f64)
                            .unwrap_or_else(|| line.chars().count() as f64 * font_px * 0.58);
                        text_w = text_w.max(lw);
                        raw_lines += 1.0;
                    }
                    let raw_lines = raw_lines.max(1.0);
                    let (bubble_w, lines) = if text_w + 2.0 * pad_x > max_w {
                        let inner_room = (max_w - 2.0 * pad_x).max(font_px * 4.0);
                        (max_w, (text_w / inner_room).ceil().max(1.0) * raw_lines)
                    } else {
                        ((text_w + 2.0 * pad_x + 2.0).ceil(), raw_lines)
                    };
                    let line_h = (font_px * 1.35).ceil();
                    let bubble_h = (lines * line_h + 2.0 * pad_y).ceil();

                    let margin = TIP_MD.viewport_margin_px as f64;
                    let bounds = Rect {
                        pos: dvec2(margin, margin),
                        size: dvec2(
                            (pass_size.x - 2.0 * margin).max(1.0),
                            (pass_size.y - 2.0 * margin).max(1.0),
                        ),
                    };
                    let placed = place_overlay(&PlaceRequest {
                        anchor,
                        size: dvec2(bubble_w, bubble_h),
                        bounds,
                        gap: TIP_MD.gap_px as f64,
                        placement: Self::placement_for_tooltip(tip.placement),
                        match_anchor_width: false,
                    });
                    let chosen_side = Self::side_to_tooltip_placement(placed.side);

                    self.draw_tip_surface.draw_abs(cx, placed.rect);
                    cx.begin_turtle(
                        Walk::fixed(placed.rect.size.x, placed.rect.size.y)
                            .with_abs_pos(placed.rect.pos),
                        Layout {
                            flow: Flow::Down,
                            align: Align { x: 0.0, y: 0.5 },
                            padding: Inset {
                                left: pad_x,
                                right: pad_x,
                                top: pad_y,
                                bottom: pad_y,
                            },
                            clip_x: true,
                            clip_y: true,
                            ..Layout::default()
                        },
                    );
                    self.draw_tip_text.draw_walk(
                        cx,
                        Walk::fill_fit(),
                        Align { x: 0.0, y: 0.5 },
                        &tip.text,
                    );
                    cx.end_turtle();

                    self.drawn_tooltip = Some(DrawnTooltip {
                        text: tip.text,
                        rect: placed.rect,
                        placement: chosen_side,
                    });
                }
            }

            Self::end_layer_list(&mut tip_list, cx);
            self.tip_draw_list = Some(tip_list);
        }

        DrawStep::done()
    }
}

impl KitHostRef {
    pub fn is_active_host(&self) -> bool {
        self.borrow().is_some_and(|h| h.is_active_host())
    }

    pub fn has_open_menu(&self, cx: &Cx) -> bool {
        self.borrow().is_some_and(|h| h.has_open_menu(cx))
    }

    pub fn open_menu_rect(&self) -> Option<Rect> {
        self.borrow().and_then(|h| h.open_menu_rect())
    }

    pub fn open_menu_row_rect(&self, index: usize) -> Option<Rect> {
        self.borrow().and_then(|h| h.open_menu_row_rect(index))
    }

    pub fn active_tooltip(&self) -> Option<(String, Rect, TooltipPlacement)> {
        self.borrow()
            .and_then(|h| h.active_tooltip().map(|(t, r, p)| (t.to_owned(), r, p)))
    }
}
