//! Per-window floating layer host (`KitHost`).
//!
//! Mount `KitHost{}` once as the last child of a window's `body` (`Walk::empty()`).
//! Partitioned per `DrawPassId` so multi-window apps keep independent overlay state,
//! enforces a single popup-menu layer (`KitSelect`) and a single tooltip layer
//! (`KitTooltip` + backward-compatible upstream `TipAction`) per window, clips and
//! scrolls tall `KitSelect` option lists inside short viewports, lays out true
//! multi-line wrapped `KitTooltip` bubbles via `DrawText::layout`, coordinates
//! layered `Escape` dismissal (`Select` menu -> topmost `Dialog`), implements
//! assistive `Role::Option` actions, and swallows click-away pointer gestures
//! without click-through or wedged focus-loss locks.
use crate::{
    components::select::{KitSelect, KitSelectAction},
    makepad_widgets::{
        overlay_place::{place_overlay, PlaceAlign, PlaceRequest, Placement, Side},
        tip::{TipAction, TipPlace},
        widget::WidgetWeakRef,
        *,
    },
};
use makepad_kit_model::{
    can_commit_select_option, step_enabled_option_index, SelectMetrics, SelectOption, SelectSize,
    TooltipMetrics, TooltipPlacement,
};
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
    pub scroll_y: f64,
    pub opened_by_pointer_press: bool,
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
    inner_rect: Rect,
    rows: Vec<Option<Rect>>,
    options: Vec<SelectOption>,
    selected_id: String,
    max_scroll_y: f64,
}

#[derive(Clone, Debug)]
struct DrawnTooltip {
    text: String,
    rect: Rect,
    placement: TooltipPlacement,
}

#[derive(Default)]
struct WindowOverlayState {
    open_menu: Option<SelectMenuRequest>,
    menu_cancel_scope: Option<CancelScope>,
    escape_consumed_by_menu: bool,
    escape_consumed_by_dialog: bool,
    menu_closed_on_keydown_for: Option<WidgetUid>,
    active_tooltip: Option<TooltipRequest>,
    open_dialogs: Vec<(WidgetUid, Weak<Cell<bool>>)>,
}

#[derive(Default)]
struct KitOverlayBus {
    active_host_by_pass: HashMap<DrawPassId, (WidgetUid, u64)>,
    windows: HashMap<Option<DrawPassId>, WindowOverlayState>,
}

impl KitOverlayBus {
    fn state_mut(&mut self, pass_id: Option<DrawPassId>) -> &mut WindowOverlayState {
        self.windows.entry(pass_id).or_default()
    }

    fn state(&self, pass_id: Option<DrawPassId>) -> Option<&WindowOverlayState> {
        self.windows
            .get(&pass_id)
            .or_else(|| self.windows.get(&None))
    }

    fn find_menu_pass(&self, owner_uid: WidgetUid) -> Option<Option<DrawPassId>> {
        self.windows.iter().find_map(|(&pid, st)| {
            st.open_menu
                .as_ref()
                .is_some_and(|m| m.owner_uid == owner_uid)
                .then_some(pid)
        })
    }

    fn find_tooltip_pass(&self, owner_uid: WidgetUid) -> Option<Option<DrawPassId>> {
        self.windows.iter().find_map(|(&pid, st)| {
            st.active_tooltip
                .as_ref()
                .is_some_and(|t| t.owner_uid == owner_uid)
                .then_some(pid)
        })
    }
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

pub(crate) fn pass_id_for_area(cx: &Cx, area: Area) -> Option<DrawPassId> {
    let list_id = area.draw_list_id()?;
    cx.draw_lists.checked_index(list_id)?.draw_pass_id
}

/// Resolves the live post-layout screen `Rect` of `area` (including any enclosing
/// `DrawList` `view_shift` from scrolling/clipping), or `None` if `area` has not been
/// drawn on its draw list's current `redraw_id` or has zero area.
pub(crate) fn resolved_area_rect(cx: &Cx, area: Area) -> Option<Rect> {
    if !area.is_valid(cx) {
        return None;
    }
    let rect = match area {
        Area::Instance(_) => area.rect_union(cx),
        Area::Rect(ra) => {
            let mut r = area.rect(cx);
            if let Some(dl) = cx.draw_lists.checked_index(ra.draw_list_id) {
                if dl.draw_list_has_clip {
                    let u = &dl.draw_list_uniforms;
                    r = r.translate(dvec2(u.view_shift.x as f64, u.view_shift.y as f64));
                }
            }
            r
        }
        Area::Empty => Rect::default(),
    };
    (rect.size.x > 0.0 && rect.size.y > 0.0).then_some(rect)
}

fn rects_differ(a: Rect, b: Rect) -> bool {
    (a.pos.x - b.pos.x).abs() > 0.05
        || (a.pos.y - b.pos.y).abs() > 0.05
        || (a.size.x - b.size.x).abs() > 0.05
        || (a.size.y - b.size.y).abs() > 0.05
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

fn intersect_rect(a: Rect, b: Rect) -> Option<Rect> {
    let x0 = a.pos.x.max(b.pos.x);
    let y0 = a.pos.y.max(b.pos.y);
    let x1 = (a.pos.x + a.size.x).min(b.pos.x + b.size.x);
    let y1 = (a.pos.y + a.size.y).min(b.pos.y + b.size.y);
    (x1 > x0 && y1 > y0).then(|| Rect {
        pos: dvec2(x0, y0),
        size: dvec2(x1 - x0, y1 - y0),
    })
}

fn scroll_row_into_view(scroll_y: f64, index: usize, item_h: f64, viewport_h: f64) -> f64 {
    if viewport_h <= 0.0 {
        return 0.0;
    }
    let row_top = index as f64 * item_h;
    let row_bot = row_top + item_h;
    if row_top < scroll_y {
        row_top
    } else if row_bot > scroll_y + viewport_h {
        (row_bot - viewport_h).max(0.0)
    } else {
        scroll_y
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
            open_t: 1.0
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
                let r = min(self.radius, min(hi.x - lo.x, hi.y - lo.y) * 0.5)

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

        draw_menu_item +: {
            radius: #(SELECT_MD.item_radius_px as f32)
            open_t: 1.0
            hover_color: uniform(p.popover_hover)
            check_color: uniform(p.foreground)

            pixel: fn() {
                let px = self.pos * self.rect_size
                let s = Sdf2d.viewport(px)
                if self.highlighted > 0.5 {
                    s.box(0.0, 0.0, self.rect_size.x, self.rect_size.y, self.radius)
                    s.fill(vec4(self.hover_color.rgb, self.hover_color.a * self.open_t))
                }
                if self.selected > 0.5 {
                    let cx = self.rect_size.x - 16.0
                    let cy = self.rect_size.y * 0.5
                    s.move_to(cx - 4.2, cy + 0.2)
                    s.line_to(cx - 1.3, cy + 3.1)
                    s.line_to(cx + 4.4, cy - 3.0)
                    let dim = (1.0 - 0.5 * self.disabled) * self.open_t
                    s.stroke(vec4(self.check_color.rgb, self.check_color.a * dim), 1.55)
                }
                return s.result
            }
        }

        draw_item_text +: {
            ink_centered: false
            color_dither: 0.0
            color: p.foreground
            max_lines: 1
            text_overflow: TextOverflow.Ellipsis
            text_style: mod.kit.regular{
                font_size: #(SELECT_MD.item_font_px * 0.75)
                line_spacing: 1.0
            }
        }

        draw_tip_surface +: {
            radius: #(TIP_MD.radius_px as f32)
            side: 0.0
            arrow_offset: 24.0
            open_t: 1.0
            bg_color: uniform(p.tooltip_bg)

            vertex: fn() {
                self.vertex_pos = self.clip_and_transform_vertex(
                    self.rect_pos - vec2(6.0, 6.0),
                    self.rect_size + vec2(12.0, 12.0)
                )
            }

            pixel: fn() {
                let q = self.pos * (self.rect_size + vec2(12.0, 12.0)) - vec2(6.0, 6.0)
                let dpi = max(self.draw_pass.dpi_factor, 0.001)
                let origin = self.rect_pos + self.draw_list.view_shift
                let lo = floor(origin * dpi + vec2(0.5)) / dpi - origin
                let hi = floor((origin + self.rect_size) * dpi + vec2(0.5)) / dpi - origin
                let r = min(self.radius, min(hi.x - lo.x, hi.y - lo.y) * 0.5)
                let d = abs(q - (lo + hi) * 0.5) - (hi - lo) * 0.5 + vec2(r)
                let dist_box = length(max(d, vec2(0.0))) + min(max(d.x, d.y), 0.0) - r

                // Official shadcn/ui Base Tooltip 45°-rotated `rounded-[2px]` diamond arrow.
                let ax = clamp(self.arrow_offset, lo.x + 11.0, max(lo.x + 11.0, hi.x - 11.0))
                let ay = clamp(self.arrow_offset, lo.y + 9.0, max(lo.y + 9.0, hi.y - 9.0))
                var ac = vec2(ax, hi.y - 0.6)
                if self.side > 2.5 {
                    ac = vec2(lo.x + 0.6, ay)
                } else if self.side > 1.5 {
                    ac = vec2(hi.x - 0.6, ay)
                } else if self.side > 0.5 {
                    ac = vec2(ax, lo.y + 0.6)
                }
                let p = q - ac
                let rp = vec2((p.x - p.y) * 0.70710678, (p.x + p.y) * 0.70710678)
                let da = abs(rp) - vec2(2.35)
                let dist_arrow = length(max(da, vec2(0.0))) + min(max(da.x, da.y), 0.0) - 1.35

                let dist = min(dist_box, dist_arrow)
                let cov = clamp(0.5 - dist * dpi, 0.0, 1.0)
                return Pal.premul(self.bg_color) * (cov * self.open_t)
            }
        }

        draw_tip_text +: {
            color_dither: 0.0
            color: p.tooltip_ink
            text_style: mod.kit.regular{
                font_size: #(TIP_MD.font_px * 0.75)
                line_spacing: 1.35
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
    #[live(1.0)]
    open_t: f32,
}

#[derive(Script, ScriptHook)]
#[repr(C)]
pub struct DrawKitMenuItem {
    #[deref]
    draw_super: DrawQuad,
    #[live(8.0)]
    radius: f32,
    #[live(1.0)]
    open_t: f32,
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
    #[live]
    side: f32,
    #[live(24.0)]
    arrow_offset: f32,
    #[live(1.0)]
    open_t: f32,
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
    last_pass_id: Option<DrawPassId>,
    #[rust]
    is_active: bool,
    #[rust]
    menu_locked: bool,
    #[rust]
    swallow_pointer_until_up: bool,
    #[rust]
    pressed_option: Option<usize>,
    #[rust]
    dragged_into_menu_from_trigger: bool,
    #[rust]
    drawn_menu: Option<DrawnMenu>,
    #[rust]
    drawn_tooltip: Option<DrawnTooltip>,
    #[rust]
    base_item_ink: Option<Vec4f>,
    #[rust]
    base_tip_ink: Option<Vec4f>,
    #[rust]
    anchor_sync_next_frame: NextFrame,
    #[rust]
    menu_anim_next_frame: NextFrame,
    #[rust]
    menu_anim_key: Option<WidgetUid>,
    #[rust]
    menu_anim_start: Option<f64>,
    #[rust]
    menu_anim_t: f32,
    #[rust]
    tip_anim_next_frame: NextFrame,
    #[rust]
    tip_anim_key: Option<(WidgetUid, String)>,
    #[rust]
    tip_anim_start: Option<f64>,
    #[rust]
    tip_anim_t: f32,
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
        self.walk = Walk::empty();
        self.base_item_ink = Some(self.draw_item_text.color);
        self.base_tip_ink = Some(self.draw_tip_text.color);
        let cx = vm.cx_mut();
        let _ = ensure_bus(cx);
        self.redraw_layers(cx);
    }
}

impl Drop for KitHost {
    fn drop(&mut self) {
        self.menu_locked = false;
    }
}

impl KitHost {
    pub(crate) fn resolved_area_rect(cx: &Cx, area: Area) -> Option<Rect> {
        resolved_area_rect(cx, area)
    }

    pub fn is_active_host(&self) -> bool {
        self.is_active
    }

    pub fn has_open_menu(&self, cx: &Cx) -> bool {
        self.is_active && Self::has_open_menu_in_pass(cx, self.last_pass_id)
    }

    pub fn open_menu_rect(&self) -> Option<Rect> {
        self.drawn_menu.as_ref().map(|m| m.rect)
    }

    pub fn open_menu_row_rect(&self, index: usize) -> Option<Rect> {
        self.drawn_menu
            .as_ref()
            .and_then(|m| m.rows.get(index).copied().flatten())
    }

    pub fn active_tooltip(&self) -> Option<(&str, Rect, TooltipPlacement)> {
        self.drawn_tooltip
            .as_ref()
            .map(|t| (t.text.as_str(), t.rect, t.placement))
    }

    pub(crate) fn open_select_menu(cx: &mut Cx, mut req: SelectMenuRequest) {
        if req.options.is_empty() {
            return;
        }
        if req.highlighted.is_none() {
            req.highlighted = req
                .options
                .iter()
                .position(|o| o.enabled && o.id == req.selected_id)
                .or_else(|| req.options.iter().position(|o| o.enabled));
        }
        let pass_id = pass_id_for_area(cx, req.trigger_area);
        let scope = cx.begin_cancel_scope();
        let st = ensure_bus(cx).state_mut(pass_id);
        st.escape_consumed_by_menu = false;
        st.escape_consumed_by_dialog = false;
        st.menu_closed_on_keydown_for = None;
        st.menu_cancel_scope = Some(scope);
        st.open_menu = Some(req);
        cx.redraw_all();
    }

    pub(crate) fn sync_select_menu_anchor(
        cx: &mut Cx,
        owner_uid: WidgetUid,
        trigger_area: Area,
        anchor_rect: Option<Rect>,
        options: &[SelectOption],
        selected_id: &str,
    ) {
        let bus = ensure_bus(cx);
        let Some(pass_id) = bus.find_menu_pass(owner_uid) else {
            return;
        };
        let Some(open) = bus.state_mut(pass_id).open_menu.as_mut() else {
            return;
        };
        let prev_hi_id = open
            .highlighted
            .and_then(|idx| open.options.get(idx))
            .map(|o| o.id.clone());
        open.trigger_area = trigger_area;
        if let Some(rect) = anchor_rect.filter(|r| r.size.x > 0.0 && r.size.y > 0.0) {
            open.anchor_rect = rect;
        }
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

    pub(crate) fn refresh_tooltip_area(cx: &mut Cx, owner_uid: WidgetUid, anchor_area: Area) {
        let bus = ensure_bus(cx);
        let Some(pid) = bus.find_tooltip_pass(owner_uid) else {
            return;
        };
        if let Some(cur) = bus.state_mut(pid).active_tooltip.as_mut() {
            if cur.owner_uid == owner_uid {
                cur.anchor_area = anchor_area;
            }
        }
    }

    pub(crate) fn close_select_menu(
        cx: &mut Cx,
        owner_uid: Option<WidgetUid>,
        restore_focus: bool,
        emit_dismissed: bool,
    ) {
        let pass_id = owner_uid.and_then(|uid| try_bus(cx).and_then(|b| b.find_menu_pass(uid)));
        if let Some(pid) = pass_id {
            Self::close_select_menu_in_pass(cx, pid, owner_uid, restore_focus, emit_dismissed);
        } else {
            let passes: Vec<Option<DrawPassId>> = try_bus(cx)
                .map(|b| b.windows.keys().copied().collect())
                .unwrap_or_default();
            for pid in passes {
                Self::close_select_menu_in_pass(cx, pid, owner_uid, restore_focus, emit_dismissed);
            }
        }
    }

    pub(crate) fn close_select_menu_in_pass(
        cx: &mut Cx,
        pass_id: Option<DrawPassId>,
        owner_uid: Option<WidgetUid>,
        restore_focus: bool,
        emit_dismissed: bool,
    ) {
        let (closed_owner, focus_area) = {
            let st = ensure_bus(cx).state_mut(pass_id);
            let should_close = match (&st.open_menu, owner_uid) {
                (Some(open), Some(target)) => open.owner_uid == target,
                (Some(_), None) => true,
                (None, _) => false,
            };
            if !should_close {
                (None, Area::Empty)
            } else {
                let open = st.open_menu.take();
                st.menu_cancel_scope = None;
                match open {
                    Some(m) => (Some(m.owner_uid), m.trigger_area),
                    None => (None, Area::Empty),
                }
            }
        };
        if let Some(uid) = closed_owner {
            if restore_focus {
                let live = refresh_area_after_redraws(cx, focus_area);
                if !live.is_empty() {
                    cx.set_key_focus(live);
                }
            }
            if emit_dismissed {
                cx.widget_action(uid, KitSelectAction::Dismissed);
            }
            cx.redraw_all();
        }
    }

    pub(crate) fn is_select_menu_open(cx: &Cx, owner_uid: WidgetUid) -> bool {
        try_bus(cx)
            .and_then(|b| b.find_menu_pass(owner_uid))
            .is_some()
    }

    pub(crate) fn has_any_open_menu(cx: &Cx) -> bool {
        try_bus(cx).is_some_and(|b| b.windows.values().any(|st| st.open_menu.is_some()))
    }

    pub(crate) fn has_open_menu_in_pass(cx: &Cx, pass_id: Option<DrawPassId>) -> bool {
        try_bus(cx)
            .and_then(|b| b.state(pass_id))
            .is_some_and(|st| st.open_menu.is_some())
    }

    pub(crate) fn menu_blocks_dialog_escape(cx: &Cx, pass_id: Option<DrawPassId>) -> bool {
        try_bus(cx)
            .and_then(|b| b.state(pass_id))
            .is_some_and(|st| {
                st.open_menu.is_some() || st.escape_consumed_by_menu || st.escape_consumed_by_dialog
            })
    }

    pub(crate) fn claim_dialog_escape(cx: &mut Cx, pass_id: Option<DrawPassId>) -> bool {
        let st = ensure_bus(cx).state_mut(pass_id);
        if st.escape_consumed_by_dialog || st.escape_consumed_by_menu {
            return false;
        }
        st.escape_consumed_by_dialog = true;
        true
    }

    pub(crate) fn menu_just_closed_for(cx: &Cx, owner_uid: WidgetUid) -> bool {
        try_bus(cx).is_some_and(|b| {
            b.windows
                .values()
                .any(|st| st.menu_closed_on_keydown_for == Some(owner_uid))
        })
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
        let pass_id = pass_id_for_area(cx, req.anchor_area);
        let st = ensure_bus(cx).state_mut(pass_id);
        let changed = st.active_tooltip.as_ref().is_none_or(|cur| {
            cur.owner_uid != req.owner_uid
                || cur.text != req.text
                || cur.placement != req.placement
                || cur.anchor_rect != req.anchor_rect
        });
        st.active_tooltip = Some(req);
        if changed {
            cx.redraw_all();
        }
    }

    pub(crate) fn hide_tooltip(cx: &mut Cx, owner_uid: WidgetUid) {
        let bus = ensure_bus(cx);
        if let Some(pid) = bus.find_tooltip_pass(owner_uid) {
            bus.state_mut(pid).active_tooltip = None;
            cx.redraw_all();
        }
    }

    pub(crate) fn register_open_dialog(
        cx: &mut Cx,
        pass_id: Option<DrawPassId>,
        dialog_uid: WidgetUid,
        alive: Weak<Cell<bool>>,
    ) {
        let st = ensure_bus(cx).state_mut(pass_id);
        st.open_dialogs
            .retain(|(u, w)| *u != dialog_uid && w.upgrade().is_some_and(|c| c.get()));
        st.open_dialogs.push((dialog_uid, alive));
    }

    pub(crate) fn migrate_open_dialog_pass(
        cx: &mut Cx,
        old_pass: Option<DrawPassId>,
        new_pass: Option<DrawPassId>,
        dialog_uid: WidgetUid,
    ) {
        if old_pass == new_pass {
            return;
        }
        let bus = ensure_bus(cx);
        let mut migrated = None;
        if let Some(old_st) = bus.windows.get_mut(&old_pass) {
            if let Some(pos) = old_st
                .open_dialogs
                .iter()
                .position(|(u, _)| *u == dialog_uid)
            {
                migrated = Some(old_st.open_dialogs.remove(pos));
            }
            old_st
                .open_dialogs
                .retain(|(_, w)| w.upgrade().is_some_and(|c| c.get()));
        }
        if let Some((uid, alive)) = migrated.filter(|(_, w)| w.upgrade().is_some_and(|c| c.get())) {
            let new_st = bus.state_mut(new_pass);
            new_st
                .open_dialogs
                .retain(|(u, w)| *u != uid && w.upgrade().is_some_and(|c| c.get()));
            new_st.open_dialogs.push((uid, alive));
        }
    }

    pub(crate) fn unregister_open_dialog(
        cx: &mut Cx,
        pass_id: Option<DrawPassId>,
        dialog_uid: WidgetUid,
    ) {
        let bus = ensure_bus(cx);
        for st in bus.windows.values_mut() {
            st.open_dialogs
                .retain(|(u, w)| *u != dialog_uid && w.upgrade().is_some_and(|c| c.get()));
        }
        let _ = pass_id;
    }

    pub(crate) fn is_topmost_dialog(
        cx: &Cx,
        pass_id: Option<DrawPassId>,
        dialog_uid: WidgetUid,
    ) -> bool {
        let live = |w: &Weak<Cell<bool>>| w.upgrade().is_some_and(|c| c.get());
        try_bus(cx).is_some_and(|b| {
            b.windows
                .get(&pass_id)
                .filter(|st| st.open_dialogs.iter().any(|(_, w)| live(w)))
                .or_else(|| b.windows.get(&None))
                .and_then(|st| st.open_dialogs.iter().rev().find(|(_, w)| live(w)))
                .is_some_and(|(u, _)| *u == dialog_uid)
        })
    }

    fn take_window_menu(&self, cx: &mut Cx) -> Option<SelectMenuRequest> {
        let bus = ensure_bus(cx);
        if bus
            .windows
            .get(&self.last_pass_id)
            .and_then(|st| st.open_menu.as_ref())
            .is_some()
        {
            return bus.state_mut(self.last_pass_id).open_menu.clone();
        }
        if self.last_pass_id.is_some() {
            if let Some(unassigned) = bus
                .windows
                .get_mut(&None)
                .and_then(|st| st.open_menu.take())
            {
                let scope = bus
                    .windows
                    .get_mut(&None)
                    .and_then(|st| st.menu_cancel_scope.take());
                let dst = bus.state_mut(self.last_pass_id);
                dst.open_menu = Some(unassigned.clone());
                dst.menu_cancel_scope = scope;
                return Some(unassigned);
            }
        }
        None
    }

    fn take_window_tooltip(&self, cx: &mut Cx) -> Option<TooltipRequest> {
        let bus = ensure_bus(cx);
        if bus
            .windows
            .get(&self.last_pass_id)
            .and_then(|st| st.active_tooltip.as_ref())
            .is_some()
        {
            return bus.state_mut(self.last_pass_id).active_tooltip.clone();
        }
        if self.last_pass_id.is_some() {
            if let Some(unassigned) = bus
                .windows
                .get_mut(&None)
                .and_then(|st| st.active_tooltip.take())
            {
                bus.state_mut(self.last_pass_id).active_tooltip = Some(unassigned.clone());
                return Some(unassigned);
            }
        }
        None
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
        let pass_id = self.last_pass_id;
        let Some((owner_uid, chosen_id, trigger_area)) = ({
            let st = ensure_bus(cx).state_mut(pass_id);
            st.open_menu.as_ref().and_then(|open| {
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
            let st = ensure_bus(cx).state_mut(pass_id);
            st.open_menu = None;
            st.menu_cancel_scope = None;
            st.menu_closed_on_keydown_for = Some(owner_uid);
        }
        self.pressed_option = None;
        self.dragged_into_menu_from_trigger = false;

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
        if !menu.inner_rect.contains(abs) {
            return None;
        }
        menu.rows
            .iter()
            .position(|slot| slot.is_some_and(|r| r.contains(abs)))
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
            for (index, opt) in menu.options.iter().enumerate() {
                let bounds_rect = menu.rows.get(index).copied().flatten().unwrap_or(Rect {
                    pos: menu.inner_rect.pos,
                    size: dvec2(menu.inner_rect.size.x, 0.0),
                });
                let mut states = States::empty();
                states.set(States::DISABLED, !opt.enabled);
                states.set(States::SELECTED, opt.id == menu.selected_id);
                if opt.enabled {
                    states.insert(States::FOCUSABLE);
                }
                let actions = if opt.enabled {
                    Actions::PRESS | Actions::SELECT | Actions::FOCUS | Actions::SCROLL_INTO_VIEW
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
                        bounds: makepad_platform::a11y::semantic_rect(bounds_rect),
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

    fn handle_action(
        &mut self,
        cx: &mut Cx,
        request: &a11y_tree::ActionRequest,
        _scope: &mut Scope,
    ) -> a11y_tree::ActionResult {
        use a11y_tree::{ActionResult, Actions as A};
        if !self.is_active {
            return ActionResult::Unhandled;
        }
        let Some(key) = cx.a11y.action_part_key(request.node) else {
            return ActionResult::Unhandled;
        };
        if key < 100 {
            return ActionResult::Unhandled;
        }
        let index = (key - 100) as usize;
        let pass_id = self.last_pass_id;
        let opt_enabled = ensure_bus(cx)
            .state_mut(pass_id)
            .open_menu
            .as_ref()
            .and_then(|m| m.options.get(index))
            .map(|o| o.enabled);
        let Some(enabled) = opt_enabled else {
            return ActionResult::Unsupported;
        };
        if !enabled {
            return ActionResult::Disabled;
        }
        match request.action {
            A::PRESS | A::SELECT => {
                self.commit_option(cx, index);
                self.release_menu_lock(cx);
                ActionResult::Handled
            }
            A::FOCUS | A::SCROLL_INTO_VIEW => {
                let viewport_h = self
                    .drawn_menu
                    .as_ref()
                    .map_or(0.0, |m| m.inner_rect.size.y);
                let st = ensure_bus(cx).state_mut(pass_id);
                if let Some(open) = st.open_menu.as_mut() {
                    open.highlighted = Some(index);
                    open.scroll_y = scroll_row_into_view(
                        open.scroll_y,
                        index,
                        SELECT_MD.item_height_px as f64,
                        viewport_h,
                    );
                }
                self.redraw_layers(cx);
                ActionResult::Handled
            }
            _ => ActionResult::Unhandled,
        }
    }

    fn handle_event(&mut self, cx: &mut Cx, event: &Event, _scope: &mut Scope) {
        if !self.is_active || !self.visible {
            return;
        }
        let pass_id = self.last_pass_id;

        if self.anchor_sync_next_frame.is_event(event).is_some() {
            let mut needs_redraw = false;
            let menu_check = ensure_bus(cx).state_mut(pass_id).open_menu.clone();
            if let Some(m) = menu_check {
                if !self.is_menu_owner_alive(cx, &m) {
                    let st = ensure_bus(cx).state_mut(pass_id);
                    st.open_menu = None;
                    st.menu_cancel_scope = None;
                    needs_redraw = true;
                } else if let Some(live_rect) = Self::resolved_area_rect(cx, m.trigger_area) {
                    let moved = rects_differ(live_rect, m.anchor_rect);
                    if let Some(cur) = ensure_bus(cx).state_mut(pass_id).open_menu.as_mut() {
                        cur.anchor_rect = live_rect;
                    }
                    if moved {
                        needs_redraw = true;
                    }
                }
            }
            let tip_check = ensure_bus(cx).state_mut(pass_id).active_tooltip.clone();
            if let Some(t) = tip_check {
                if !self.is_tooltip_owner_alive(cx, &t) {
                    ensure_bus(cx).state_mut(pass_id).active_tooltip = None;
                    needs_redraw = true;
                } else if let Some(live_rect) = Self::resolved_area_rect(cx, t.anchor_area) {
                    let moved = rects_differ(live_rect, t.anchor_rect);
                    if let Some(cur) = ensure_bus(cx).state_mut(pass_id).active_tooltip.as_mut() {
                        cur.anchor_rect = live_rect;
                    }
                    if moved {
                        needs_redraw = true;
                    }
                }
            }
            if needs_redraw {
                cx.redraw_all();
            }
        }

        if let Some(nf) = self.menu_anim_next_frame.is_event(event) {
            if self.menu_anim_key.is_some() && self.menu_anim_t < 1.0 {
                let next_t = match self.menu_anim_start {
                    None => {
                        self.menu_anim_start = Some(nf.time);
                        0.68
                    }
                    Some(t0) => {
                        let dt = nf.time - t0;
                        if dt <= 0.0001 || dt >= 0.10 {
                            1.0
                        } else {
                            let p = (dt / 0.10).clamp(0.0, 1.0) as f32;
                            let ease = 1.0 - (1.0 - p) * (1.0 - p) * (1.0 - p);
                            0.50 + 0.50 * ease
                        }
                    }
                };
                self.menu_anim_t = next_t;
                self.redraw_layers(cx);
                if self.menu_anim_t < 0.999 {
                    self.menu_anim_next_frame = cx.new_next_frame();
                } else {
                    self.menu_anim_t = 1.0;
                }
            }
        }

        if let Some(nf) = self.tip_anim_next_frame.is_event(event) {
            if self.tip_anim_key.is_some() && self.tip_anim_t < 1.0 {
                let next_t = match self.tip_anim_start {
                    None => {
                        self.tip_anim_start = Some(nf.time);
                        0.68
                    }
                    Some(t0) => {
                        let dt = nf.time - t0;
                        if dt <= 0.0001 || dt >= 0.10 {
                            1.0
                        } else {
                            let p = (dt / 0.10).clamp(0.0, 1.0) as f32;
                            let ease = 1.0 - (1.0 - p) * (1.0 - p) * (1.0 - p);
                            0.50 + 0.50 * ease
                        }
                    }
                };
                self.tip_anim_t = next_t;
                self.redraw_layers(cx);
                if self.tip_anim_t < 0.999 {
                    self.tip_anim_next_frame = cx.new_next_frame();
                } else {
                    self.tip_anim_t = 1.0;
                }
            }
        }

        // Reset transient gesture guards cleanly across key/pointer/focus boundaries.
        match event {
            Event::WindowLostFocus(_) | Event::Pause | Event::Background => {
                {
                    let st = ensure_bus(cx).state_mut(pass_id);
                    st.escape_consumed_by_menu = false;
                    st.escape_consumed_by_dialog = false;
                    st.menu_closed_on_keydown_for = None;
                }
                self.swallow_pointer_until_up = false;
                self.pressed_option = None;
                self.dragged_into_menu_from_trigger = false;
                if !Self::has_open_menu_in_pass(cx, pass_id) {
                    self.release_menu_lock(cx);
                }
            }
            Event::KeyUp(key) => {
                let st = ensure_bus(cx).state_mut(pass_id);
                st.menu_closed_on_keydown_for = None;
                if key.key_code == KeyCode::Escape {
                    st.escape_consumed_by_menu = false;
                    st.escape_consumed_by_dialog = false;
                }
            }
            Event::KeyDown(key) => {
                let st = ensure_bus(cx).state_mut(pass_id);
                st.menu_closed_on_keydown_for = None;
                if !key.is_repeat {
                    st.escape_consumed_by_menu = false;
                    st.escape_consumed_by_dialog = false;
                }
            }
            Event::MouseDown(_) | Event::MouseMove(_) => {
                let st = ensure_bus(cx).state_mut(pass_id);
                st.escape_consumed_by_menu = false;
                st.escape_consumed_by_dialog = false;
                st.menu_closed_on_keydown_for = None;
            }
            _ => {}
        }

        // Backward-compatible listener for any upstream `Tip{}` action in this window.
        if let Event::Actions(actions) = event {
            for action in actions {
                if let Some(wa) = action.as_widget_action() {
                    match wa.cast::<TipAction>() {
                        TipAction::HoverIn(text, anchor) => {
                            ensure_bus(cx).state_mut(pass_id).active_tooltip =
                                Some(TooltipRequest {
                                    owner_uid: wa.widget_uid,
                                    owner_alive: None,
                                    child_weak: None,
                                    anchor_area: Area::Empty,
                                    anchor_rect: anchor,
                                    text,
                                    placement: TooltipPlacement::Bottom,
                                });
                            cx.redraw_all();
                        }
                        TipAction::HoverInWith(req) => {
                            ensure_bus(cx).state_mut(pass_id).active_tooltip =
                                Some(TooltipRequest {
                                    owner_uid: wa.widget_uid,
                                    owner_alive: None,
                                    child_weak: None,
                                    anchor_area: Area::Empty,
                                    anchor_rect: req.anchor,
                                    text: req.text,
                                    placement: Self::tip_place_to_placement(req.place),
                                });
                            cx.redraw_all();
                        }
                        TipAction::HoverOut => {
                            let st = ensure_bus(cx).state_mut(pass_id);
                            if st
                                .active_tooltip
                                .as_ref()
                                .is_some_and(|cur| cur.owner_uid == wa.widget_uid)
                            {
                                st.active_tooltip = None;
                                cx.redraw_all();
                            }
                        }
                        TipAction::None => {}
                    }
                }
            }
        }

        let menu_is_open = Self::has_open_menu_in_pass(cx, pass_id);

        if !menu_is_open && self.swallow_pointer_until_up {
            let backdrop_area = self.draw_menu_backdrop.area();
            self.ensure_menu_lock(cx);
            let hit = event.hits_with_sweep_area(cx, backdrop_area, backdrop_area);
            if matches!(hit, Hit::FingerUp(_))
                || matches!(event, Event::MouseUp(_) | Event::MouseLeave(_))
            {
                self.swallow_pointer_until_up = false;
                self.release_menu_lock(cx);
                self.redraw_layers(cx);
            }
            return;
        }

        if !menu_is_open {
            self.dragged_into_menu_from_trigger = false;
            self.release_menu_lock(cx);
            return;
        }

        // Track wheel / trackpad scrolling inside the open menu surface.
        if let Event::Scroll(se) = event {
            if let Some(drawn) = &self.drawn_menu {
                if drawn.rect.contains(se.abs) && drawn.max_scroll_y > 0.0 {
                    let st = ensure_bus(cx).state_mut(pass_id);
                    if let Some(open) = st.open_menu.as_mut() {
                        let next_y = (open.scroll_y + se.scroll.y).clamp(0.0, drawn.max_scroll_y);
                        if (next_y - open.scroll_y).abs() > 0.01 {
                            open.scroll_y = next_y;
                            self.redraw_layers(cx);
                        }
                        se.handled_y.set(true);
                    }
                    return;
                }
            }
        }

        // Keyboard handling while a `KitSelect` popup menu is open.
        if let Event::KeyDown(key) = event {
            match key.key_code {
                KeyCode::Escape if !key.is_repeat => {
                    let owner = ensure_bus(cx)
                        .state_mut(pass_id)
                        .open_menu
                        .as_ref()
                        .map(|m| m.owner_uid);
                    {
                        let st = ensure_bus(cx).state_mut(pass_id);
                        st.escape_consumed_by_menu = true;
                        st.menu_closed_on_keydown_for = owner;
                    }
                    Self::close_select_menu_in_pass(cx, pass_id, None, true, true);
                    self.swallow_pointer_until_up = false;
                    self.pressed_option = None;
                    self.dragged_into_menu_from_trigger = false;
                    self.release_menu_lock(cx);
                    self.redraw_layers(cx);
                    return;
                }
                KeyCode::Tab => {
                    let owner = ensure_bus(cx)
                        .state_mut(pass_id)
                        .open_menu
                        .as_ref()
                        .map(|m| m.owner_uid);
                    ensure_bus(cx).state_mut(pass_id).menu_closed_on_keydown_for = owner;
                    Self::close_select_menu_in_pass(cx, pass_id, None, true, true);
                    self.swallow_pointer_until_up = false;
                    self.pressed_option = None;
                    self.dragged_into_menu_from_trigger = false;
                    self.release_menu_lock(cx);
                    self.redraw_layers(cx);
                    return;
                }
                KeyCode::ArrowDown | KeyCode::ArrowUp | KeyCode::Home | KeyCode::End => {
                    let viewport_h = self
                        .drawn_menu
                        .as_ref()
                        .map_or(0.0, |m| m.inner_rect.size.y);
                    let max_scroll = self
                        .drawn_menu
                        .as_ref()
                        .map_or(f64::INFINITY, |m| m.max_scroll_y);
                    let changed = {
                        let st = ensure_bus(cx).state_mut(pass_id);
                        if let Some(open) = st.open_menu.as_mut() {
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
                            let next_scroll = if let Some(idx) = next {
                                scroll_row_into_view(
                                    open.scroll_y,
                                    idx,
                                    SELECT_MD.item_height_px as f64,
                                    viewport_h,
                                )
                                .clamp(0.0, max_scroll)
                            } else {
                                open.scroll_y
                            };
                            let diff = next != open.highlighted
                                || (next_scroll - open.scroll_y).abs() > 0.01;
                            open.highlighted = next;
                            open.scroll_y = next_scroll;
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
                        .state_mut(pass_id)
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

        // Support press-drag-release starting on the `KitSelect` trigger into the popup menu.
        if let Event::MouseMove(mm) = event {
            let hovered = self.row_at_point(mm.abs);
            let changed = {
                let st = ensure_bus(cx).state_mut(pass_id);
                if let Some(open) = st.open_menu.as_mut() {
                    if open.opened_by_pointer_press && hovered.is_some() {
                        self.dragged_into_menu_from_trigger = true;
                    }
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

        if let Event::MouseUp(mu) = event {
            let opened_by_press = ensure_bus(cx)
                .state_mut(pass_id)
                .open_menu
                .as_mut()
                .map(|m| std::mem::replace(&mut m.opened_by_pointer_press, false))
                .unwrap_or(false);
            if opened_by_press && self.dragged_into_menu_from_trigger {
                self.dragged_into_menu_from_trigger = false;
                if let Some(idx) = self.row_at_point(mu.abs) {
                    let is_enabled = ensure_bus(cx)
                        .state_mut(pass_id)
                        .open_menu
                        .as_ref()
                        .and_then(|m| m.options.get(idx))
                        .is_some_and(|o| o.enabled);
                    if is_enabled {
                        self.commit_option(cx, idx);
                        self.release_menu_lock(cx);
                        return;
                    }
                }
            }
        }

        // Pointer handling on the menu backdrop & option rows.
        // Use `hits_with_sweep_area(..., backdrop_area)` while keeping `backdrop_area`
        // sweep-locked on top so underlying `KitDialog` scrim locks never block option clicks!
        let backdrop_area = self.draw_menu_backdrop.area();
        if !backdrop_area.is_valid(cx) {
            return;
        }
        self.ensure_menu_lock(cx);

        match event.hits_with_sweep_area(cx, backdrop_area, backdrop_area) {
            Hit::FingerDown(fe) if fe.is_primary_hit() => {
                self.dragged_into_menu_from_trigger = false;
                let menu_contains = self
                    .drawn_menu
                    .as_ref()
                    .is_some_and(|m| m.rect.contains(fe.abs));
                if !menu_contains {
                    self.pressed_option = None;
                    self.swallow_pointer_until_up = true;
                    Self::close_select_menu_in_pass(cx, pass_id, None, true, true);
                    self.redraw_layers(cx);
                    return;
                }
                let row = self.row_at_point(fe.abs);
                self.pressed_option = row;
                if let Some(idx) = row {
                    let st = ensure_bus(cx).state_mut(pass_id);
                    if let Some(open) = st.open_menu.as_mut() {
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
                    let st = ensure_bus(cx).state_mut(pass_id);
                    if let Some(open) = st.open_menu.as_mut() {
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
                        .state_mut(pass_id)
                        .open_menu
                        .as_ref()
                        .and_then(|m| m.options.get(idx))
                        .is_some_and(|o| o.enabled);
                    if is_enabled {
                        self.commit_option(cx, idx);
                        self.release_menu_lock(cx);
                    }
                }
            }
            _ => {}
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
        self.last_pass_id = pass_id;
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

        if let Some(mut host_list) = self.host_draw_list.take() {
            Self::begin_layer_list(&mut host_list, cx, pass_size);
            cx.begin_turtle(Walk::fixed(0.0, 0.0), Layout::default());
            cx.end_turtle_with_area(&mut self.area);
            Self::end_layer_list(&mut host_list, cx);
            self.host_draw_list = Some(host_list);
        }

        let mut open_menu = self.take_window_menu(cx.cx);
        if let Some(ref m) = open_menu {
            if m.options.is_empty() || !self.is_menu_owner_alive(cx.cx, m) {
                let st = ensure_bus(cx.cx).state_mut(pass_id);
                st.open_menu = None;
                st.menu_cancel_scope = None;
                open_menu = None;
            }
        }

        // 1. Popup Menu Layer (`KitSelect`) with viewport clipping & scrolling
        self.drawn_menu = None;
        if let Some(mut menu_list) = self.menu_draw_list.take() {
            Self::begin_layer_list(&mut menu_list, cx, pass_size);

            if let Some(mut open) = open_menu {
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
                let total_rows_h = (open.options.len() as f64) * item_h;
                let content_h = 2.0 * pad + total_rows_h;

                let bounds = Rect {
                    pos: dvec2(4.0, 4.0),
                    size: dvec2((pass_size.x - 8.0).max(1.0), (pass_size.y - 8.0).max(1.0)),
                };
                let anchor =
                    if let Some(live_rect) = Self::resolved_area_rect(cx.cx, open.trigger_area) {
                        if let Some(cur) = ensure_bus(cx.cx).state_mut(pass_id).open_menu.as_mut() {
                            cur.anchor_rect = live_rect;
                        }
                        live_rect
                    } else {
                        if !open.trigger_area.is_empty() {
                            self.anchor_sync_next_frame = cx.new_next_frame();
                        }
                        open.anchor_rect
                    };
                if self.menu_anim_key != Some(open.owner_uid) {
                    self.menu_anim_key = Some(open.owner_uid);
                    self.menu_anim_start = None;
                    self.menu_anim_t = 0.50;
                    self.menu_anim_next_frame = cx.new_next_frame();
                }
                let menu_open_t = self.menu_anim_t.clamp(0.0, 1.0);
                let menu_slide_y = (1.0 - menu_open_t) as f64 * -2.0;

                let placed = place_overlay(&PlaceRequest {
                    anchor,
                    size: dvec2(content_w, content_h),
                    bounds,
                    gap: SELECT_MD.popup_gap_px as f64,
                    placement: Placement::BOTTOM_START,
                    match_anchor_width: true,
                });
                let visual_menu_rect = Rect {
                    pos: dvec2(placed.rect.pos.x, placed.rect.pos.y + menu_slide_y),
                    size: placed.rect.size,
                };

                self.draw_menu_surface.open_t = menu_open_t;
                self.draw_menu_surface.draw_abs(cx, visual_menu_rect);

                let inner_rect = Rect {
                    pos: dvec2(placed.rect.pos.x + pad, placed.rect.pos.y + pad),
                    size: dvec2(
                        (placed.rect.size.x - 2.0 * pad).max(1.0),
                        (placed.rect.size.y - 2.0 * pad).max(1.0),
                    ),
                };
                let visual_inner_rect = Rect {
                    pos: dvec2(inner_rect.pos.x, inner_rect.pos.y + menu_slide_y),
                    size: inner_rect.size,
                };
                let max_scroll_y = (total_rows_h - inner_rect.size.y).max(0.0);
                // Keep initial selection/highlight scrolled into view on first open.
                let clamped_scroll = if open.scroll_y == 0.0 {
                    if let Some(hi) = open.highlighted {
                        scroll_row_into_view(0.0, hi, item_h, inner_rect.size.y)
                            .clamp(0.0, max_scroll_y)
                    } else {
                        0.0
                    }
                } else {
                    open.scroll_y.clamp(0.0, max_scroll_y)
                };
                open.scroll_y = clamped_scroll;
                if let Some(live_open) = ensure_bus(cx.cx).state_mut(pass_id).open_menu.as_mut() {
                    live_open.scroll_y = clamped_scroll;
                }

                // Clip all option rows strictly inside `inner_rect`.
                cx.begin_turtle(
                    Walk::fixed(visual_inner_rect.size.x, visual_inner_rect.size.y)
                        .with_abs_pos(visual_inner_rect.pos),
                    Layout {
                        clip_x: true,
                        clip_y: true,
                        ..Layout::default()
                    },
                );

                let base_ink = self.base_item_ink.unwrap_or(self.draw_item_text.color);
                let mut rows = Vec::with_capacity(open.options.len());
                for (i, opt) in open.options.iter().enumerate() {
                    let row_y = inner_rect.pos.y + i as f64 * item_h - clamped_scroll;
                    let logical_row_rect = Rect {
                        pos: dvec2(inner_rect.pos.x, row_y),
                        size: dvec2(inner_rect.size.x, item_h),
                    };
                    let clipped_row = intersect_rect(logical_row_rect, inner_rect);
                    rows.push(clipped_row);
                    if clipped_row.is_none() {
                        continue;
                    }
                    let raw_row_rect = Rect {
                        pos: dvec2(visual_inner_rect.pos.x, row_y + menu_slide_y),
                        size: dvec2(visual_inner_rect.size.x, item_h),
                    };

                    self.draw_menu_item.open_t = menu_open_t;
                    self.draw_menu_item.highlighted = if opt.enabled && open.highlighted == Some(i)
                    {
                        1.0
                    } else {
                        0.0
                    };
                    self.draw_menu_item.selected =
                        if opt.id == open.selected_id { 1.0 } else { 0.0 };
                    self.draw_menu_item.disabled = if opt.enabled { 0.0 } else { 1.0 };
                    self.draw_menu_item.draw_abs(cx, raw_row_rect);

                    let alpha_scale = (if opt.enabled { 1.0 } else { 0.5 }) * menu_open_t;
                    self.draw_item_text.color = Vec4f {
                        x: base_ink.x,
                        y: base_ink.y,
                        z: base_ink.z,
                        w: base_ink.w * alpha_scale,
                    };
                    let text_col_w = (raw_row_rect.size.x - item_pad_l - item_pad_r).max(1.0);
                    let laid = self.draw_item_text.layout(
                        cx.cx.cx,
                        0.0,
                        0.0,
                        Some((text_col_w as f32) / self.draw_item_text.font_scale.max(0.0001)),
                        false,
                        Align::default(),
                        &opt.label,
                    );
                    let text_h = (laid.size_in_lpxs.height * self.draw_item_text.font_scale) as f64;
                    let y_off = ((raw_row_rect.size.y - text_h) * 0.5).max(0.0);
                    cx.begin_turtle(
                        Walk::fixed(text_col_w, raw_row_rect.size.y).with_abs_pos(dvec2(
                            raw_row_rect.pos.x + item_pad_l,
                            raw_row_rect.pos.y,
                        )),
                        Layout {
                            padding: Inset {
                                top: y_off,
                                ..Inset::default()
                            },
                            clip_x: true,
                            clip_y: true,
                            ..Layout::default()
                        },
                    );
                    self.draw_item_text
                        .draw_walk_laidout(cx, Walk::fit(), &laid);
                    cx.end_turtle();
                }
                self.draw_item_text.color = base_ink;
                cx.end_turtle();

                self.drawn_menu = Some(DrawnMenu {
                    rect: placed.rect,
                    inner_rect,
                    rows,
                    options: open.options,
                    selected_id: open.selected_id,
                    max_scroll_y,
                });
            } else {
                self.menu_anim_key = None;
                self.menu_anim_start = None;
                self.menu_anim_t = 1.0;
                if self.swallow_pointer_until_up {
                    self.draw_menu_backdrop
                        .draw_walk(cx, Walk::fill().with_abs_pos(dvec2(0.0, 0.0)));
                }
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
        let mut tip_req = self.take_window_tooltip(cx.cx);
        if let Some(ref t) = tip_req {
            if t.text.is_empty() || !self.is_tooltip_owner_alive(cx.cx, t) {
                ensure_bus(cx.cx).state_mut(pass_id).active_tooltip = None;
                tip_req = None;
            }
        }

        if let Some(mut tip_list) = self.tip_draw_list.take() {
            Self::begin_layer_list(&mut tip_list, cx, pass_size);

            if let Some(tip) = tip_req {
                let anchor = if let Some(live_rect) =
                    Self::resolved_area_rect(cx.cx, tip.anchor_area)
                {
                    if let Some(cur) = ensure_bus(cx.cx).state_mut(pass_id).active_tooltip.as_mut()
                    {
                        cur.anchor_rect = live_rect;
                    }
                    live_rect
                } else {
                    if !tip.anchor_area.is_empty() {
                        self.anchor_sync_next_frame = cx.new_next_frame();
                    }
                    tip.anchor_rect
                };
                if anchor.size.x > 0.0 && anchor.size.y > 0.0 {
                    let tip_key = (tip.owner_uid, tip.text.clone());
                    if self.tip_anim_key.as_ref() != Some(&tip_key) {
                        self.tip_anim_key = Some(tip_key);
                        self.tip_anim_start = None;
                        self.tip_anim_t = 0.50;
                        self.tip_anim_next_frame = cx.new_next_frame();
                    }
                    let tip_open_t = self.tip_anim_t.clamp(0.0, 1.0);

                    let pad_x = TIP_MD.pad_x_px as f64;
                    let pad_y = TIP_MD.pad_y_px as f64;
                    let max_w = TIP_MD.max_width_px as f64;
                    let inner_max_w = (max_w - 2.0 * pad_x).max(24.0) as f32;

                    // Measure and wrap with Makepad's real text layouter so multi-word,
                    // CJK, spaceless tokens, and explicit newlines match `bubble_h` 1:1.
                    let laid = self.draw_tip_text.layout(
                        cx.cx.cx,
                        0.0,
                        0.0,
                        Some(inner_max_w),
                        true,
                        Align::default(),
                        &tip.text,
                    );
                    let text_w = (laid.size_in_lpxs.width * self.draw_tip_text.font_scale) as f64;
                    let text_h = (laid.size_in_lpxs.height * self.draw_tip_text.font_scale) as f64;
                    let bubble_w = (text_w + 2.0 * pad_x + 1.0).ceil().min(max_w);
                    let bubble_h = (text_h + 2.0 * pad_y).ceil();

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

                    let slide_px = (1.0 - tip_open_t) as f64 * 2.0;
                    let (side_code, arrow_off, slide_vec) = match chosen_side {
                        TooltipPlacement::Top => (
                            0.0f32,
                            ((anchor.pos.x + anchor.size.x * 0.5) - placed.rect.pos.x) as f32,
                            dvec2(0.0, slide_px),
                        ),
                        TooltipPlacement::Bottom => (
                            1.0f32,
                            ((anchor.pos.x + anchor.size.x * 0.5) - placed.rect.pos.x) as f32,
                            dvec2(0.0, -slide_px),
                        ),
                        TooltipPlacement::Left => (
                            2.0f32,
                            ((anchor.pos.y + anchor.size.y * 0.5) - placed.rect.pos.y) as f32,
                            dvec2(slide_px, 0.0),
                        ),
                        TooltipPlacement::Right => (
                            3.0f32,
                            ((anchor.pos.y + anchor.size.y * 0.5) - placed.rect.pos.y) as f32,
                            dvec2(-slide_px, 0.0),
                        ),
                    };
                    let visual_tip_rect = Rect {
                        pos: placed.rect.pos + slide_vec,
                        size: placed.rect.size,
                    };

                    self.draw_tip_surface.side = side_code;
                    self.draw_tip_surface.arrow_offset = arrow_off;
                    self.draw_tip_surface.open_t = tip_open_t;
                    self.draw_tip_surface.draw_abs(cx, visual_tip_rect);

                    let base_tip_ink = self.base_tip_ink.unwrap_or(self.draw_tip_text.color);
                    self.draw_tip_text.color = Vec4f {
                        w: base_tip_ink.w * tip_open_t,
                        ..base_tip_ink
                    };
                    cx.begin_turtle(
                        Walk::fixed(visual_tip_rect.size.x, visual_tip_rect.size.y)
                            .with_abs_pos(visual_tip_rect.pos),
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
                    self.draw_tip_text.draw_walk_laidout(cx, Walk::fit(), &laid);
                    cx.end_turtle();
                    self.draw_tip_text.color = base_tip_ink;

                    self.drawn_tooltip = Some(DrawnTooltip {
                        text: tip.text,
                        rect: placed.rect,
                        placement: chosen_side,
                    });
                }
            } else {
                self.tip_anim_key = None;
                self.tip_anim_start = None;
                self.tip_anim_t = 1.0;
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
