//! Per-window floating layer host (`KitHost`).
//!
//! Mount `KitHost{}` once as the last child of a window's `body` (`Walk::empty()`).
//! Partitioned per `DrawPassId` so multi-window apps keep independent overlay state,
//! enforces a single popup-menu layer (`KitSelect` / `KitContextMenu`) and a single
//! tooltip layer (`KitTooltip` + backward-compatible upstream `TipAction`) per window,
//! provides shared post-layout anchor resolution, 4-corner viewport flip/clamping,
//! clipped-out / unmounted anchor watchdogs, opener focus capture & restoration, and
//! layered `Escape` unwinding (`ContextMenu Submenu -> Menu -> Popover -> Dialog`).
use crate::{
    components::{
        select::{KitSelect, KitSelectAction},
        text_input::KitTextInput,
    },
    makepad_widgets::{
        overlay_place::{place_overlay, PlaceAlign, PlaceRequest, Placed, Placement, Side},
        tip::{TipAction, TipPlace},
        widget::WidgetWeakRef,
        *,
    },
    navigation,
};
use makepad_kit_model::{
    can_commit_select_option, step_enabled_option_index, ContextMenuActivateOutcome,
    ContextMenuEntry, ContextMenuEscapeOutcome, ContextMenuMetrics, ContextMenuSession,
    OverlayCloseReason, SelectMetrics, SelectOption, SelectSize, TooltipMetrics, TooltipPlacement,
};
#[cfg(feature = "forms")]
use makepad_kit_model::{
    ComboBoxEscapeDecision, ComboBoxLoadState, ComboBoxMetrics, ComboBoxReleaseOutcome,
};
#[cfg(feature = "overlays")]
use makepad_kit_model::{OverlayAlign, OverlayPlacement, OverlaySide};
use std::{cell::Cell, collections::HashMap, rc::Weak};

const SELECT_MD: SelectMetrics = SelectSize::Default.metrics();
#[cfg(feature = "forms")]
const COMBO_MD: ComboBoxMetrics = ComboBoxMetrics::DEFAULT;
const CTX_MD: ContextMenuMetrics = ContextMenuMetrics::DEFAULT;
const TIP_MD: TooltipMetrics = TooltipMetrics::DEFAULT;

/// Saved focus target before opening an overlay (`KitDialog`, `KitPopover`, `KitContextMenu`).
///
/// Always capture **before** mutably borrowing the opening overlay widget to avoid
/// `RefCell` re-entrancy regardless of widget declaration order.
#[derive(Clone, Default)]
pub(crate) struct CapturedOpener {
    focus: Area,
    widget: WidgetWeakRef,
    from_user: bool,
}

impl CapturedOpener {
    #[cfg(feature = "overlays")]
    pub(crate) fn from_parts(focus: Area, widget: WidgetWeakRef, from_user: bool) -> Self {
        Self {
            focus,
            widget,
            from_user,
        }
    }

    pub(crate) fn capture(cx: &Cx) -> Self {
        let current = cx.key_focus();
        let focus = if !current.is_empty() {
            current
        } else {
            cx.next_key_focus()
        };
        let widget = find_widget_by_area(cx, focus);
        let from_user = cx.has_key_focus_from_user(focus);
        Self {
            focus,
            widget,
            from_user,
        }
    }

    pub(crate) fn restore(&mut self, cx: &mut Cx) {
        let weak_area = std::mem::take(&mut self.widget)
            .upgrade()
            .filter(|w| w.visible())
            .map(|w| refresh_area_after_redraws(cx, w.area()))
            .filter(|a| !a.is_empty());
        let saved_area = refresh_area_after_redraws(cx, std::mem::take(&mut self.focus));
        let restore = weak_area.unwrap_or(saved_area);
        if !restore.is_empty() {
            if self.from_user {
                cx.restore_key_focus(restore, true);
            } else {
                cx.set_key_focus(restore);
            }
        } else {
            cx.set_key_focus(Area::Empty);
        }
    }
}

pub(crate) fn find_widget_by_area(cx: &Cx, target: Area) -> WidgetWeakRef {
    if target.is_empty() {
        return WidgetWeakRef::default();
    }
    let tree = cx.widget_tree();
    let root_uid = tree.root_uid();
    if root_uid == WidgetUid(0) {
        return WidgetWeakRef::default();
    }
    let root = tree.widget(root_uid);
    if root.is_empty() {
        return WidgetWeakRef::default();
    }
    fn walk(
        w: &WidgetRef,
        target: Area,
        seen: &mut std::collections::HashSet<WidgetUid>,
    ) -> Option<WidgetWeakRef> {
        let uid = w.try_widget_uid()?;
        if !seen.insert(uid) {
            return None;
        }
        let mut child_hit = None;
        w.children(&mut |_, child| {
            if child_hit.is_none() {
                child_hit = walk(&child, target, seen);
            }
        });
        if child_hit.is_some() {
            return child_hit;
        }
        (w.area() == target).then(|| w.downgrade())
    }
    let mut seen = std::collections::HashSet::new();
    walk(&root, target, &mut seen).unwrap_or_default()
}

/// Live post-layout visibility and scroll-clip state of a tracked anchor `Area`.
#[cfg(feature = "overlays")]
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum AnchorTrackState {
    Live { unclipped: Rect, clipped: Rect },
    ClippedOut,
    PendingRedraw,
}

#[cfg(feature = "overlays")]
pub(crate) fn resolve_tracked_anchor_rect(cx: &Cx, area: Area) -> AnchorTrackState {
    let Some(unclipped) = resolved_area_rect(cx, area) else {
        return AnchorTrackState::PendingRedraw;
    };
    let clipped = area.clipped_rect_union(cx);
    if clipped.size.x > 0.5 && clipped.size.y > 0.5 {
        AnchorTrackState::Live { unclipped, clipped }
    } else {
        AnchorTrackState::ClippedOut
    }
}

#[cfg(feature = "overlays")]
pub(crate) fn model_placement_to_makepad(p: OverlayPlacement) -> Placement {
    let (side, align) = p.split();
    let s = match side {
        OverlaySide::Top => Side::Top,
        OverlaySide::Bottom => Side::Bottom,
        OverlaySide::Left => Side::Left,
        OverlaySide::Right => Side::Right,
    };
    let a = match align {
        OverlayAlign::Start => PlaceAlign::Start,
        OverlayAlign::Center => PlaceAlign::Center,
        OverlayAlign::End => PlaceAlign::End,
    };
    Placement::new(s, a)
}

pub(crate) fn place_anchored_overlay(
    anchor: Rect,
    size: DVec2,
    pass_size: DVec2,
    margin: f64,
    gap: f64,
    placement: Placement,
    match_anchor_width: bool,
) -> Placed {
    let bounds = Rect {
        pos: dvec2(margin, margin),
        size: dvec2(
            (pass_size.x - 2.0 * margin).max(1.0),
            (pass_size.y - 2.0 * margin).max(1.0),
        ),
    };
    place_overlay(&PlaceRequest {
        anchor,
        size,
        bounds,
        gap,
        placement,
        match_anchor_width,
    })
}

pub(crate) fn ancestors_visible_in_tree(
    cx: &Cx,
    host_uid: WidgetUid,
    owner_uid: WidgetUid,
) -> bool {
    let tree = cx.widget_tree();
    if tree.is_empty() || owner_uid == WidgetUid(0) || host_uid == WidgetUid(0) {
        return true;
    }
    let mut host_ancestors = Vec::with_capacity(8);
    let mut h = Some(host_uid);
    while let Some(uid) = h.filter(|&u| u != WidgetUid(0)) {
        if host_ancestors.len() > 128 {
            break;
        }
        host_ancestors.push(uid);
        h = tree.parent_of(uid);
    }
    if tree.widget(owner_uid).is_empty() {
        let host_in_tree = tree.parent_of(host_uid).is_some() || tree.root_uid() == host_uid;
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

pub(crate) fn is_owner_alive_and_visible(
    cx: &Cx,
    host_uid: WidgetUid,
    owner_uid: WidgetUid,
    owner_alive: Option<&Weak<Cell<bool>>>,
    anchor_area: Area,
) -> bool {
    if let Some(list_id) = anchor_area.draw_list_id() {
        if cx.draw_lists.is_id_freed(list_id) {
            return false;
        }
    }
    if let Some(alive) = owner_alive {
        let Some(cell) = alive.upgrade() else {
            return false;
        };
        if !cell.get() {
            return false;
        }
    }
    ancestors_visible_in_tree(cx, host_uid, owner_uid)
}

/// Temporarily lifts `area`'s `DrawListId` from `cx.sweep_lock` while preserving
/// any higher overlay locks pushed above it.
pub(crate) fn lift_sweep_lock_for_area(
    cx: &mut Cx,
    ours: Area,
    locked: &mut bool,
) -> Option<Vec<Area>> {
    if !*locked {
        return None;
    }
    let mut above = Vec::new();
    let mut found = false;
    while let Some(top) = cx.sweep_lock_area() {
        if top.draw_list_id() == ours.draw_list_id() {
            cx.sweep_unlock(top);
            found = true;
            break;
        }
        cx.sweep_unlock(top);
        above.push(top);
    }
    let mut lifted = Vec::new();
    if found {
        lifted.push(ours);
        while let Some(top) = cx.sweep_lock_area() {
            cx.sweep_unlock(top);
            lifted.push(top);
        }
    } else {
        *locked = false;
    }
    for area in above.into_iter().rev() {
        cx.sweep_lock(area);
    }
    found.then_some(lifted)
}

/// Restores sweep locks previously lifted by [`lift_sweep_lock_for_area`].
pub(crate) fn restore_sweep_lock_for_area(
    cx: &mut Cx,
    ours: Area,
    keep_ours: bool,
    lifted: Option<Vec<Area>>,
) {
    let Some(lifted) = lifted else {
        return;
    };
    let mut now = Vec::new();
    while let Some(top) = cx.sweep_lock_area() {
        cx.sweep_unlock(top);
        now.push(top);
    }
    for area in lifted.into_iter().rev() {
        if !keep_ours && area.draw_list_id() == ours.draw_list_id() {
            continue;
        }
        cx.sweep_lock(area);
    }
    for area in now.into_iter().rev() {
        cx.sweep_lock(area);
    }
}

pub(crate) fn subtree_collect_unavailable(cx: &Cx, subtree: &WidgetRef, out: &mut Vec<Area>) {
    if subtree.try_widget_uid().is_none() {
        return;
    }
    if let Some(area) = navigation::unavailable_area_for(cx, subtree) {
        out.push(area);
    }
    #[cfg(feature = "forms")]
    if let Some(cb) = subtree.borrow::<crate::components::combo_box::KitComboBox>() {
        for aux in [cb.toggle_button_area(), cb.clear_button_area()] {
            if !aux.is_empty() {
                out.push(aux);
            }
        }
    }
    subtree.children(&mut |_, child| subtree_collect_unavailable(cx, &child, out));
}

pub(crate) fn subtree_owns_area(subtree: &WidgetRef, target: Area) -> bool {
    if subtree.try_widget_uid().is_none() || !subtree.visible() {
        return false;
    }
    if subtree.area() == target {
        return true;
    }
    let mut hit = false;
    subtree.children(&mut |_, child| {
        if !hit && subtree_owns_area(&child, target) {
            hit = true;
        }
    });
    hit
}

pub(crate) fn has_composing_or_dragging_in(cx: &Cx, subtree: &WidgetRef) -> bool {
    if subtree.try_widget_uid().is_none() || !subtree.visible() {
        return false;
    }
    if let Some(inp) = subtree.borrow::<KitTextInput>() {
        if inp.focused(cx) && inp.is_composing() {
            return true;
        }
    }
    #[cfg(feature = "forms")]
    if let Some(ta) = subtree.borrow::<crate::components::text_area::KitTextArea>() {
        if ta.focused(cx) && ta.is_composing() {
            return true;
        }
    }
    #[cfg(feature = "forms")]
    if let Some(sl) = subtree.borrow::<crate::components::slider::KitSlider>() {
        if sl.is_dragging() {
            return true;
        }
    }
    #[cfg(feature = "pickers")]
    {
        if let Some(dp) = subtree.borrow::<crate::components::date_picker::KitDatePicker>() {
            if dp.state().is_popup_open() {
                return true;
            }
        }
        if let Some(tp) = subtree.borrow::<crate::components::time_picker::KitTimePicker>() {
            if tp.state().is_popup_open() {
                return true;
            }
        }
        if let Some(cp) = subtree.borrow::<crate::components::color_picker::KitColorPicker>() {
            if cp.state().is_popup_open() {
                return true;
            }
        }
    }
    #[cfg(feature = "workbench")]
    {
        if let Some(ir) = subtree.borrow::<crate::components::inline_rename::KitInlineRename>() {
            if ir.is_editing() {
                return true;
            }
        }
        if let Some(sr) =
            subtree.borrow::<crate::components::shortcut_recorder::KitShortcutRecorder>()
        {
            if sr.is_capturing() {
                return true;
            }
        }
        if let Some(sp) = subtree.borrow::<crate::components::split_pane::KitSplitPane>() {
            if sp.is_dragging() {
                return true;
            }
        }
    }
    #[cfg(feature = "data")]
    if let Some(dg) = subtree.borrow::<crate::components::data_grid::KitDataGrid>() {
        if dg.edit_session().is_some() {
            return true;
        }
    }
    #[cfg(feature = "graph")]
    if let Some(ng) = subtree.borrow::<crate::components::node_graph::KitNodeGraph>() {
        if ng.has_active_gesture() {
            return true;
        }
    }
    let mut found = false;
    subtree.children(&mut |_, child| {
        if !found && has_composing_or_dragging_in(cx, &child) {
            found = true;
        }
    });
    found
}

pub(crate) fn first_registered_nav_stop_in(
    cx: &mut Cx,
    draw_list_id: DrawListId,
    sections: &[&WidgetRef],
) -> Option<Area> {
    let mut unavailable = Vec::new();
    for section in sections {
        subtree_collect_unavailable(cx, section, &mut unavailable);
    }
    let stops: Vec<Area> = CxDraw::nav_scope_stops(cx, draw_list_id)
        .into_iter()
        .filter(|a| !a.is_empty() && a.is_valid(cx) && !unavailable.contains(a))
        .collect();
    if stops.is_empty() {
        return None;
    }
    for section in sections {
        if let Some(&stop) = stops.iter().find(|&&a| subtree_owns_area(section, a)) {
            return Some(stop);
        }
    }
    stops.into_iter().next()
}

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

#[cfg(feature = "forms")]
#[derive(Clone, Debug)]
pub(crate) struct ComboBoxMenuRequest {
    pub owner_uid: WidgetUid,
    pub owner_alive: Option<Weak<Cell<bool>>>,
    pub anchor_area: Area,
    pub anchor_rect: Rect,
    pub options: Vec<SelectOption>,
    pub selected_id: Option<String>,
    pub highlighted_id: Option<String>,
    pub load_state: ComboBoxLoadState,
    pub empty_text: String,
    pub loading_text: String,
    pub retry_text: String,
    pub scroll_y: f64,
}

#[derive(Clone)]
pub(crate) struct ContextMenuRequest {
    pub owner_uid: WidgetUid,
    pub owner_alive: Option<Weak<Cell<bool>>>,
    pub trigger_area: Area,
    pub anchor_rect: Rect,
    pub is_point_anchor: bool,
    pub opener: CapturedOpener,
    pub session: ContextMenuSession,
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

#[cfg(feature = "forms")]
#[derive(Clone, Debug)]
struct DrawnComboMenu {
    rect: Rect,
    inner_rect: Rect,
    /// Virtualized mounted window `(global_option_index, clipped_row_rect)`.
    window_rows: Vec<(usize, Option<Rect>)>,
    options: Vec<SelectOption>,
    selected_id: Option<String>,
    highlighted_id: Option<String>,
    status_text: Option<(String, bool)>,
    status_rect: Option<Rect>,
    retry_text: Option<String>,
    retry_rect: Option<Rect>,
    max_scroll_y: f64,
}

#[derive(Clone, Debug)]
struct DrawnContextLevel {
    depth: usize,
    rect: Rect,
    inner_rect: Rect,
    rows: Vec<Option<Rect>>,
    entries: Vec<ContextMenuEntry>,
    highlighted: Option<usize>,
}

#[derive(Clone, Debug)]
struct DrawnTooltip {
    text: String,
    rect: Rect,
    placement: TooltipPlacement,
}

#[derive(Clone)]
struct RegisteredPopover {
    uid: WidgetUid,
    alive: Weak<Cell<bool>>,
    backdrop_area: Area,
}

#[cfg(feature = "overlays")]
#[derive(Clone)]
struct RegisteredContextTarget {
    uid: WidgetUid,
    alive: Weak<Cell<bool>>,
    area: Area,
}

#[derive(Default)]
struct WindowOverlayState {
    open_menu: Option<SelectMenuRequest>,
    #[cfg(feature = "forms")]
    open_combo_menu: Option<ComboBoxMenuRequest>,
    open_context_menu: Option<ContextMenuRequest>,
    #[cfg(feature = "overlays")]
    context_targets: Vec<RegisteredContextTarget>,
    menu_cancel_scope: Option<CancelScope>,
    escape_consumed_by_menu: bool,
    escape_consumed_by_popover: bool,
    escape_consumed_by_dialog: bool,
    menu_closed_on_keydown_for: Option<WidgetUid>,
    active_tooltip: Option<TooltipRequest>,
    open_popovers: Vec<RegisteredPopover>,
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

    #[cfg(feature = "forms")]
    fn find_combo_menu_pass(&self, owner_uid: WidgetUid) -> Option<Option<DrawPassId>> {
        self.windows.iter().find_map(|(&pid, st)| {
            st.open_combo_menu
                .as_ref()
                .is_some_and(|m| m.owner_uid == owner_uid)
                .then_some(pid)
        })
    }

    #[cfg(feature = "overlays")]
    fn find_context_menu_pass(&self, owner_uid: WidgetUid) -> Option<Option<DrawPassId>> {
        self.windows.iter().find_map(|(&pid, st)| {
            st.open_context_menu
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
    let mut cur = area.draw_list_id();
    for _ in 0..16 {
        let dl = cx.draw_lists.checked_index(cur?)?;
        if let Some(pid) = dl.draw_pass_id {
            return Some(pid);
        }
        cur = dl.codeflow_parent_id;
    }
    None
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

pub(crate) fn rects_differ(a: Rect, b: Rect) -> bool {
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

    mod.kit.DrawKitContextItemBase = #(DrawKitContextItem::script_component(vm))
    set_type_default() do #(DrawKitContextItem::script_shader(vm)){
        ..mod.draw.DrawQuad
    }

    mod.kit.DrawKitTooltipBubbleBase = #(DrawKitTooltipBubble::script_component(vm))
    set_type_default() do #(DrawKitTooltipBubble::script_shader(vm)){
        ..mod.draw.DrawQuad
    }

    mod.kit.DrawKitMenuScrollbarBase = #(DrawKitMenuScrollbar::script_component(vm))
    set_type_default() do #(DrawKitMenuScrollbar::script_shader(vm)){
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

        draw_context_item +: {
            radius: #(CTX_MD.item_radius_px as f32)
            open_t: 1.0
            hover_color: uniform(p.popover_hover)
            danger_hover_color: uniform(p.destructive)
            chevron_color: uniform(p.foreground)
            sep_color: uniform(p.separator)

            pixel: fn() {
                let px = self.pos * self.rect_size
                let dpi = max(self.draw_pass.dpi_factor, 0.001)
                if self.is_separator > 0.5 {
                    let h = max(1.0, floor(1.0 * dpi + 0.5)) / dpi
                    let y0 = floor((self.rect_size.y - h) * 0.5 * dpi + 0.5) / dpi
                    let cov = clamp((px.y - y0) * dpi + 0.5, 0.0, 1.0)
                        - clamp((px.y - (y0 + h)) * dpi + 0.5, 0.0, 1.0)
                    return Pal.premul(self.sep_color) * (cov * self.open_t)
                }
                let s = Sdf2d.viewport(px)
                if self.highlighted > 0.5 || self.submenu_open > 0.5 {
                    s.box(0.0, 0.0, self.rect_size.x, self.rect_size.y, self.radius)
                    if self.destructive > 0.5 && self.highlighted > 0.5 {
                        s.fill(vec4(self.danger_hover_color.rgb, self.danger_hover_color.a * self.open_t))
                    } else {
                        s.fill(vec4(self.hover_color.rgb, self.hover_color.a * self.open_t))
                    }
                }
                if self.has_submenu > 0.5 {
                    let cx = self.rect_size.x - 10.0
                    let cy = self.rect_size.y * 0.5
                    s.move_to(cx - 2.2, cy - 4.0)
                    s.line_to(cx + 1.8, cy)
                    s.line_to(cx - 2.2, cy + 4.0)
                    let dim = (1.0 - 0.5 * self.disabled) * self.open_t
                    s.stroke(vec4(self.chevron_color.rgb, self.chevron_color.a * dim), 1.5)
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

        draw_danger_item_text +: {
            ink_centered: false
            color_dither: 0.0
            color: p.destructive_ink
            max_lines: 1
            text_overflow: TextOverflow.Ellipsis
            text_style: mod.kit.regular{
                font_size: #(CTX_MD.item_font_px * 0.75)
                line_spacing: 1.0
            }
        }

        draw_shortcut_text +: {
            ink_centered: false
            color_dither: 0.0
            color: p.muted
            max_lines: 1
            text_style: mod.kit.regular{
                font_size: #(CTX_MD.shortcut_font_px * 0.75)
                line_spacing: 1.0
            }
        }

        draw_section_text +: {
            ink_centered: false
            color_dither: 0.0
            color: p.muted
            max_lines: 1
            text_overflow: TextOverflow.Ellipsis
            text_style: mod.kit.medium{
                font_size: #(CTX_MD.shortcut_font_px * 0.75)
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

        draw_menu_scrollbar +: {
            open_t: 1.0
            thumb_color: uniform(p.muted)

            pixel: fn() {
                let px = self.pos * self.rect_size
                let s = Sdf2d.viewport(px)
                let r = min(self.rect_size.x, self.rect_size.y) * 0.5
                s.box(0.0, 0.0, self.rect_size.x, self.rect_size.y, r)
                s.fill(vec4(self.thumb_color.rgb, self.thumb_color.a * 0.38 * self.open_t))
                return s.result
            }
        }
    }
}

#[derive(Script, ScriptHook)]
#[repr(C)]
pub struct DrawKitMenuScrollbar {
    #[deref]
    draw_super: DrawQuad,
    #[live(1.0)]
    open_t: f32,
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
pub struct DrawKitContextItem {
    #[deref]
    draw_super: DrawQuad,
    #[live(8.0)]
    radius: f32,
    #[live(1.0)]
    open_t: f32,
    #[live]
    highlighted: f32,
    #[live]
    submenu_open: f32,
    #[live]
    has_submenu: f32,
    #[live]
    destructive: f32,
    #[live]
    disabled: f32,
    #[live]
    is_separator: f32,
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
    draw_context_item: DrawKitContextItem,
    #[live]
    draw_item_text: DrawText,
    #[live]
    draw_danger_item_text: DrawText,
    #[live]
    draw_shortcut_text: DrawText,
    #[live]
    draw_section_text: DrawText,
    #[live]
    draw_tip_surface: DrawKitTooltipBubble,
    #[live]
    draw_tip_text: DrawText,
    #[live]
    draw_menu_scrollbar: DrawKitMenuScrollbar,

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
    pressed_context_row: Option<(u64, usize, usize)>,
    #[rust]
    dragged_into_menu_from_trigger: bool,
    #[rust]
    dragged_into_context_from_trigger: bool,
    #[rust]
    drawn_menu: Option<DrawnMenu>,
    #[cfg(feature = "forms")]
    #[rust]
    drawn_combo: Option<DrawnComboMenu>,
    #[cfg(feature = "forms")]
    #[rust]
    pressed_combo_retry: bool,
    #[cfg(feature = "forms")]
    #[rust]
    combo_retry_hovered: bool,
    #[rust]
    drawn_context_levels: Vec<DrawnContextLevel>,
    #[rust]
    drawn_tooltip: Option<DrawnTooltip>,
    #[rust]
    base_item_ink: Option<Vec4f>,
    #[rust]
    base_danger_ink: Option<Vec4f>,
    #[rust]
    base_shortcut_ink: Option<Vec4f>,
    #[rust]
    base_section_ink: Option<Vec4f>,
    #[rust]
    base_tip_ink: Option<Vec4f>,
    #[rust]
    anchor_sync_next_frame: NextFrame,
    #[rust]
    menu_anim_next_frame: NextFrame,
    #[rust]
    menu_anim_key: Option<(WidgetUid, u64)>,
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
        self.base_danger_ink = Some(self.draw_danger_item_text.color);
        self.base_shortcut_ink = Some(self.draw_shortcut_text.color);
        self.base_section_ink = Some(self.draw_section_text.color);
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

    pub fn has_open_context_menu(&self, cx: &Cx) -> bool {
        self.is_active && Self::has_open_context_menu_in_pass(cx, self.last_pass_id)
    }

    pub fn open_menu_rect(&self) -> Option<Rect> {
        self.drawn_menu.as_ref().map(|m| m.rect)
    }

    pub fn open_menu_row_rect(&self, index: usize) -> Option<Rect> {
        self.drawn_menu
            .as_ref()
            .and_then(|m| m.rows.get(index).copied().flatten())
    }

    #[cfg(feature = "forms")]
    pub fn open_combo_rect(&self) -> Option<Rect> {
        self.drawn_combo.as_ref().map(|m| m.rect)
    }

    #[cfg(feature = "forms")]
    pub fn open_combo_row_rect(&self, index: usize) -> Option<Rect> {
        self.drawn_combo.as_ref().and_then(|m| {
            m.window_rows
                .iter()
                .find_map(|&(i, rect)| (i == index).then_some(rect).flatten())
        })
    }

    #[cfg(feature = "forms")]
    pub fn open_combo_mounted_row_count(&self) -> usize {
        self.drawn_combo.as_ref().map_or(0, |m| m.window_rows.len())
    }

    #[cfg(feature = "forms")]
    pub fn open_combo_retry_rect(&self) -> Option<Rect> {
        self.drawn_combo.as_ref().and_then(|m| m.retry_rect)
    }

    pub fn context_menu_depth(&self) -> usize {
        self.drawn_context_levels.len()
    }

    pub fn context_menu_level_rect(&self, depth: usize) -> Option<Rect> {
        self.drawn_context_levels.get(depth).map(|l| l.rect)
    }

    pub fn context_menu_row_rect(&self, depth: usize, index: usize) -> Option<Rect> {
        self.drawn_context_levels
            .get(depth)
            .and_then(|l| l.rows.get(index).copied().flatten())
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
        #[cfg(feature = "forms")]
        Self::close_combo_menu_in_pass(cx, pass_id, None, true);
        Self::close_context_menu_in_pass(
            cx,
            pass_id,
            None,
            OverlayCloseReason::Programmatic,
            false,
            false,
        );
        let scope = cx.begin_cancel_scope();
        let st = ensure_bus(cx).state_mut(pass_id);
        st.escape_consumed_by_menu = false;
        st.escape_consumed_by_popover = false;
        st.escape_consumed_by_dialog = false;
        st.menu_closed_on_keydown_for = None;
        st.menu_cancel_scope = Some(scope);
        st.open_menu = Some(req);
        cx.redraw_all();
    }

    #[cfg(feature = "overlays")]
    pub(crate) fn register_context_target(
        cx: &mut Cx,
        owner_uid: WidgetUid,
        alive: Weak<Cell<bool>>,
        area: Area,
    ) {
        let pass_id = pass_id_for_area(cx, area);
        let st = ensure_bus(cx).state_mut(pass_id);
        st.context_targets
            .retain(|t| t.uid != owner_uid && t.alive.upgrade().is_some_and(|c| c.get()));
        st.context_targets.push(RegisteredContextTarget {
            uid: owner_uid,
            alive,
            area,
        });
    }

    #[cfg(feature = "overlays")]
    pub(crate) fn open_context_menu(cx: &mut Cx, req: ContextMenuRequest) {
        if !req.session.is_open() {
            return;
        }
        let pass_id = pass_id_for_area(cx, req.trigger_area);
        Self::close_select_menu_in_pass(cx, pass_id, None, false, false);
        #[cfg(feature = "forms")]
        Self::close_combo_menu_in_pass(cx, pass_id, None, true);
        Self::close_context_menu_in_pass(
            cx,
            pass_id,
            None,
            OverlayCloseReason::Programmatic,
            false,
            false,
        );
        let scope = cx.begin_cancel_scope();
        let st = ensure_bus(cx).state_mut(pass_id);
        st.escape_consumed_by_menu = false;
        st.escape_consumed_by_popover = false;
        st.escape_consumed_by_dialog = false;
        st.menu_closed_on_keydown_for = None;
        st.menu_cancel_scope = Some(scope);
        st.open_context_menu = Some(req);
        // Park `key_focus` off any opener `<button>` / control while the context menu owns
        // keyboard navigation so the closing `ReturnKey` / `Space` never triggers a second
        // `Hit::KeyDown` activation on an underlying companion button; `req.opener` restores
        // focus cleanly after the menu closes.
        cx.set_key_focus(Area::Empty);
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

    pub(crate) fn close_any_menu_in_pass(
        cx: &mut Cx,
        pass_id: Option<DrawPassId>,
        restore_focus: bool,
        emit_dismissed: bool,
    ) {
        Self::close_select_menu_in_pass(cx, pass_id, None, restore_focus, emit_dismissed);
        #[cfg(feature = "forms")]
        Self::close_combo_menu_in_pass(cx, pass_id, None, emit_dismissed);
        Self::close_context_menu_in_pass(
            cx,
            pass_id,
            None,
            OverlayCloseReason::Programmatic,
            restore_focus,
            emit_dismissed,
        );
    }

    #[cfg(feature = "forms")]
    pub(crate) fn open_or_update_combo_menu(cx: &mut Cx, req: ComboBoxMenuRequest) {
        let pass_id = pass_id_for_area(cx, req.anchor_area);
        Self::close_select_menu_in_pass(cx, pass_id, None, false, false);
        Self::close_context_menu_in_pass(
            cx,
            pass_id,
            None,
            OverlayCloseReason::Programmatic,
            false,
            false,
        );
        let prev_owner = ensure_bus(cx)
            .state_mut(pass_id)
            .open_combo_menu
            .as_ref()
            .map(|m| m.owner_uid);
        if let Some(prev) = prev_owner.filter(|&p| p != req.owner_uid) {
            Self::close_combo_menu_in_pass(cx, pass_id, Some(prev), true);
        }
        let need_scope = ensure_bus(cx)
            .state_mut(pass_id)
            .menu_cancel_scope
            .is_none();
        let scope = need_scope.then(|| cx.begin_cancel_scope());
        let st = ensure_bus(cx).state_mut(pass_id);
        if let Some(sc) = scope {
            st.menu_cancel_scope = Some(sc);
        }
        st.open_combo_menu = Some(req);
        cx.redraw_all();
    }

    #[cfg(feature = "forms")]
    pub(crate) fn refresh_combo_menu_area(cx: &mut Cx, owner_uid: WidgetUid, anchor_area: Area) {
        let bus = ensure_bus(cx);
        let Some(pid) = bus.find_combo_menu_pass(owner_uid) else {
            return;
        };
        if let Some(cur) = bus.state_mut(pid).open_combo_menu.as_mut() {
            if cur.owner_uid == owner_uid {
                cur.anchor_area = anchor_area;
            }
        }
    }

    #[cfg(feature = "forms")]
    pub(crate) fn close_combo_menu(cx: &mut Cx, owner_uid: Option<WidgetUid>, notify_widget: bool) {
        let pass_id =
            owner_uid.and_then(|uid| try_bus(cx).and_then(|b| b.find_combo_menu_pass(uid)));
        if let Some(pid) = pass_id {
            Self::close_combo_menu_in_pass(cx, pid, owner_uid, notify_widget);
        } else {
            let passes: Vec<Option<DrawPassId>> = try_bus(cx)
                .map(|b| b.windows.keys().copied().collect())
                .unwrap_or_default();
            for pid in passes {
                Self::close_combo_menu_in_pass(cx, pid, owner_uid, notify_widget);
            }
        }
    }

    #[cfg(feature = "forms")]
    pub(crate) fn close_combo_menu_in_pass(
        cx: &mut Cx,
        pass_id: Option<DrawPassId>,
        owner_uid: Option<WidgetUid>,
        notify_widget: bool,
    ) {
        let closed_owner = {
            let st = ensure_bus(cx).state_mut(pass_id);
            let should_close = match (&st.open_combo_menu, owner_uid) {
                (Some(open), Some(target)) => open.owner_uid == target,
                (Some(_), None) => true,
                (None, _) => false,
            };
            if !should_close {
                None
            } else {
                let open = st.open_combo_menu.take();
                if st.open_menu.is_none() && st.open_context_menu.is_none() {
                    st.menu_cancel_scope = None;
                }
                open.map(|m| m.owner_uid)
            }
        };
        if let Some(uid) = closed_owner {
            if notify_widget {
                let w = cx.widget_tree().widget(uid);
                if let Some(mut cb) = w.borrow_mut::<crate::components::combo_box::KitComboBox>() {
                    cb.on_host_dismiss(cx);
                };
            }
            cx.redraw_all();
        }
    }

    #[cfg(feature = "forms")]
    pub(crate) fn is_combo_menu_open(cx: &Cx, owner_uid: WidgetUid) -> bool {
        try_bus(cx)
            .and_then(|b| b.find_combo_menu_pass(owner_uid))
            .is_some()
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
                if st.open_context_menu.is_none() {
                    st.menu_cancel_scope = None;
                }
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

    #[cfg(feature = "overlays")]
    pub(crate) fn close_context_menu(
        cx: &mut Cx,
        owner_uid: Option<WidgetUid>,
        reason: OverlayCloseReason,
        emit_dismissed: bool,
    ) {
        let pass_id =
            owner_uid.and_then(|uid| try_bus(cx).and_then(|b| b.find_context_menu_pass(uid)));
        let restore_focus = reason.should_restore_focus();
        if let Some(pid) = pass_id {
            Self::close_context_menu_in_pass(
                cx,
                pid,
                owner_uid,
                reason,
                restore_focus,
                emit_dismissed,
            );
        } else {
            let passes: Vec<Option<DrawPassId>> = try_bus(cx)
                .map(|b| b.windows.keys().copied().collect())
                .unwrap_or_default();
            for pid in passes {
                Self::close_context_menu_in_pass(
                    cx,
                    pid,
                    owner_uid,
                    reason,
                    restore_focus,
                    emit_dismissed,
                );
            }
        }
    }

    pub(crate) fn close_context_menu_in_pass(
        cx: &mut Cx,
        pass_id: Option<DrawPassId>,
        owner_uid: Option<WidgetUid>,
        reason: OverlayCloseReason,
        restore_focus: bool,
        emit_dismissed: bool,
    ) {
        let taken = {
            let st = ensure_bus(cx).state_mut(pass_id);
            let should_close = match (&st.open_context_menu, owner_uid) {
                (Some(open), Some(target)) => open.owner_uid == target,
                (Some(_), None) => true,
                (None, _) => false,
            };
            if !should_close {
                None
            } else {
                let open = st.open_context_menu.take();
                if st.open_menu.is_none() {
                    st.menu_cancel_scope = None;
                }
                open
            }
        };
        if let Some(mut req) = taken {
            let uid = req.owner_uid;
            let target_id = req.session.target_id().to_owned();
            req.session.close();
            if restore_focus {
                req.opener.restore(cx);
            }
            #[cfg(feature = "overlays")]
            if emit_dismissed {
                cx.widget_action(
                    uid,
                    crate::components::context_menu::KitContextMenuAction::Dismissed {
                        target_id,
                        reason,
                    },
                );
            }
            #[cfg(not(feature = "overlays"))]
            let _ = (uid, target_id, reason, emit_dismissed);
            cx.redraw_all();
        }
    }

    pub(crate) fn is_select_menu_open(cx: &Cx, owner_uid: WidgetUid) -> bool {
        try_bus(cx)
            .and_then(|b| b.find_menu_pass(owner_uid))
            .is_some()
    }

    #[cfg(feature = "overlays")]
    pub(crate) fn is_context_menu_open(cx: &Cx, owner_uid: WidgetUid) -> bool {
        try_bus(cx)
            .and_then(|b| b.find_context_menu_pass(owner_uid))
            .is_some()
    }

    pub(crate) fn has_any_open_menu(cx: &Cx) -> bool {
        try_bus(cx).is_some_and(|b| {
            b.windows.values().any(|st| {
                let combo = {
                    #[cfg(feature = "forms")]
                    {
                        st.open_combo_menu.is_some()
                    }
                    #[cfg(not(feature = "forms"))]
                    {
                        false
                    }
                };
                st.open_menu.is_some() || st.open_context_menu.is_some() || combo
            })
        })
    }

    pub(crate) fn has_open_menu_in_pass(cx: &Cx, pass_id: Option<DrawPassId>) -> bool {
        try_bus(cx)
            .and_then(|b| b.state(pass_id))
            .is_some_and(|st| {
                let combo = {
                    #[cfg(feature = "forms")]
                    {
                        st.open_combo_menu.is_some()
                    }
                    #[cfg(not(feature = "forms"))]
                    {
                        false
                    }
                };
                st.open_menu.is_some() || st.open_context_menu.is_some() || combo
            })
    }

    pub(crate) fn has_open_context_menu_in_pass(cx: &Cx, pass_id: Option<DrawPassId>) -> bool {
        try_bus(cx)
            .and_then(|b| b.state(pass_id))
            .is_some_and(|st| st.open_context_menu.is_some())
    }

    #[cfg(feature = "overlays")]
    pub(crate) fn menu_blocks_popover_escape(cx: &Cx, pass_id: Option<DrawPassId>) -> bool {
        try_bus(cx)
            .and_then(|b| b.state(pass_id))
            .is_some_and(|st| {
                let combo = {
                    #[cfg(feature = "forms")]
                    {
                        st.open_combo_menu.is_some()
                    }
                    #[cfg(not(feature = "forms"))]
                    {
                        false
                    }
                };
                st.open_menu.is_some()
                    || st.open_context_menu.is_some()
                    || combo
                    || st.escape_consumed_by_menu
                    || st.escape_consumed_by_popover
            })
    }

    #[cfg(feature = "overlays")]
    pub(crate) fn claim_popover_escape(cx: &mut Cx, pass_id: Option<DrawPassId>) -> bool {
        let st = ensure_bus(cx).state_mut(pass_id);
        if st.escape_consumed_by_popover || st.escape_consumed_by_menu {
            return false;
        }
        st.escape_consumed_by_popover = true;
        true
    }

    pub(crate) fn menu_blocks_dialog_escape(cx: &Cx, pass_id: Option<DrawPassId>) -> bool {
        let live_popover = |p: &RegisteredPopover| p.alive.upgrade().is_some_and(|c| c.get());
        try_bus(cx)
            .and_then(|b| b.state(pass_id))
            .is_some_and(|st| {
                let combo = {
                    #[cfg(feature = "forms")]
                    {
                        st.open_combo_menu.is_some()
                    }
                    #[cfg(not(feature = "forms"))]
                    {
                        false
                    }
                };
                st.open_menu.is_some()
                    || st.open_context_menu.is_some()
                    || combo
                    || st.open_popovers.iter().any(live_popover)
                    || st.escape_consumed_by_menu
                    || st.escape_consumed_by_popover
                    || st.escape_consumed_by_dialog
            })
    }

    pub(crate) fn claim_dialog_escape(cx: &mut Cx, pass_id: Option<DrawPassId>) -> bool {
        let st = ensure_bus(cx).state_mut(pass_id);
        if st.escape_consumed_by_dialog
            || st.escape_consumed_by_popover
            || st.escape_consumed_by_menu
        {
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

    #[cfg(feature = "forms")]
    pub(crate) fn any_menu_just_closed(cx: &Cx) -> bool {
        try_bus(cx).is_some_and(|b| {
            b.windows
                .values()
                .any(|st| st.menu_closed_on_keydown_for.is_some())
        })
    }

    #[cfg(feature = "overlays")]
    pub(crate) fn register_open_popover(
        cx: &mut Cx,
        pass_id: Option<DrawPassId>,
        popover_uid: WidgetUid,
        alive: Weak<Cell<bool>>,
        backdrop_area: Area,
    ) {
        let st = ensure_bus(cx).state_mut(pass_id);
        st.open_popovers
            .retain(|p| p.uid != popover_uid && p.alive.upgrade().is_some_and(|c| c.get()));
        st.open_popovers.push(RegisteredPopover {
            uid: popover_uid,
            alive,
            backdrop_area,
        });
    }

    #[cfg(feature = "overlays")]
    pub(crate) fn update_popover_backdrop_area(
        cx: &mut Cx,
        pass_id: Option<DrawPassId>,
        popover_uid: WidgetUid,
        backdrop_area: Area,
    ) {
        let bus = ensure_bus(cx);
        for (&pid, st) in bus.windows.iter_mut() {
            if pid == pass_id || pid.is_none() {
                for p in &mut st.open_popovers {
                    if p.uid == popover_uid {
                        p.backdrop_area = backdrop_area;
                    }
                }
            }
        }
    }

    #[cfg(feature = "overlays")]
    pub(crate) fn migrate_open_popover_pass(
        cx: &mut Cx,
        old_pass: Option<DrawPassId>,
        new_pass: Option<DrawPassId>,
        popover_uid: WidgetUid,
    ) {
        if old_pass == new_pass {
            return;
        }
        let bus = ensure_bus(cx);
        let mut migrated = None;
        if let Some(old_st) = bus.windows.get_mut(&old_pass) {
            if let Some(pos) = old_st
                .open_popovers
                .iter()
                .position(|p| p.uid == popover_uid)
            {
                migrated = Some(old_st.open_popovers.remove(pos));
            }
            old_st
                .open_popovers
                .retain(|p| p.alive.upgrade().is_some_and(|c| c.get()));
        }
        if let Some(entry) = migrated.filter(|p| p.alive.upgrade().is_some_and(|c| c.get())) {
            let new_st = bus.state_mut(new_pass);
            new_st
                .open_popovers
                .retain(|p| p.uid != entry.uid && p.alive.upgrade().is_some_and(|c| c.get()));
            new_st.open_popovers.push(entry);
        }
    }

    #[cfg(feature = "overlays")]
    pub(crate) fn unregister_open_popover(
        cx: &mut Cx,
        _pass_id: Option<DrawPassId>,
        popover_uid: WidgetUid,
    ) {
        let bus = ensure_bus(cx);
        for st in bus.windows.values_mut() {
            st.open_popovers
                .retain(|p| p.uid != popover_uid && p.alive.upgrade().is_some_and(|c| c.get()));
        }
    }

    #[cfg(feature = "overlays")]
    pub(crate) fn is_topmost_popover(
        cx: &Cx,
        pass_id: Option<DrawPassId>,
        popover_uid: WidgetUid,
    ) -> bool {
        let live = |p: &RegisteredPopover| p.alive.upgrade().is_some_and(|c| c.get());
        try_bus(cx).is_some_and(|b| {
            b.windows
                .get(&pass_id)
                .filter(|st| st.open_popovers.iter().any(live))
                .or_else(|| b.windows.get(&None))
                .and_then(|st| st.open_popovers.iter().rev().find(|p| live(p)))
                .is_some_and(|p| p.uid == popover_uid)
        })
    }

    /// Root-level watchdog ensuring dropped or ancestor-hidden `KitPopover`s never leave
    /// orphaned `sweep_lock`s or ghost overlay panels on screen.
    fn reconcile_open_popovers(&self, cx: &mut Cx, pass_id: Option<DrawPassId>) -> bool {
        let snapshot: Vec<RegisteredPopover> =
            ensure_bus(cx).state_mut(pass_id).open_popovers.clone();
        if snapshot.is_empty() {
            return false;
        }
        let mut changed = false;
        for entry in snapshot {
            let alive_ok = entry.alive.upgrade().is_some_and(|c| c.get());
            if !alive_ok {
                if !entry.backdrop_area.is_empty() {
                    let mut was_locked = true;
                    let lifted = lift_sweep_lock_for_area(cx, entry.backdrop_area, &mut was_locked);
                    if let Some(mut items) = lifted {
                        items.retain(|a| a.draw_list_id() != entry.backdrop_area.draw_list_id());
                        restore_sweep_lock_for_area(cx, entry.backdrop_area, true, Some(items));
                    }
                }
                ensure_bus(cx)
                    .state_mut(pass_id)
                    .open_popovers
                    .retain(|p| p.uid != entry.uid);
                changed = true;
                continue;
            }
            if !ancestors_visible_in_tree(cx, self.uid, entry.uid) {
                #[cfg(feature = "overlays")]
                {
                    let w = cx.widget_tree().widget(entry.uid);
                    if let Some(mut pop) = w.borrow_mut::<crate::components::popover::KitPopover>()
                    {
                        pop.close_from_host(cx, OverlayCloseReason::AnchorUnmounted);
                    };
                }
                ensure_bus(cx)
                    .state_mut(pass_id)
                    .open_popovers
                    .retain(|p| p.uid != entry.uid);
                changed = true;
            }
        }
        changed
    }

    fn is_menu_owner_alive(&self, cx: &Cx, req: &SelectMenuRequest) -> bool {
        is_owner_alive_and_visible(
            cx,
            self.uid,
            req.owner_uid,
            req.owner_alive.as_ref(),
            req.trigger_area,
        )
    }

    #[cfg(feature = "forms")]
    fn is_combo_menu_owner_alive(&self, cx: &Cx, req: &ComboBoxMenuRequest) -> bool {
        is_owner_alive_and_visible(
            cx,
            self.uid,
            req.owner_uid,
            req.owner_alive.as_ref(),
            req.anchor_area,
        )
    }

    fn is_context_menu_owner_alive(&self, cx: &Cx, req: &ContextMenuRequest) -> bool {
        is_owner_alive_and_visible(
            cx,
            self.uid,
            req.owner_uid,
            req.owner_alive.as_ref(),
            req.trigger_area,
        )
    }

    fn is_tooltip_owner_alive(&self, cx: &Cx, req: &TooltipRequest) -> bool {
        if let Some(child_weak) = &req.child_weak {
            let Some(child) = child_weak.upgrade() else {
                return false;
            };
            if !child.visible() {
                return false;
            }
        }
        is_owner_alive_and_visible(
            cx,
            self.uid,
            req.owner_uid,
            req.owner_alive.as_ref(),
            req.anchor_area,
        )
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
        _pass_id: Option<DrawPassId>,
        dialog_uid: WidgetUid,
    ) {
        let bus = ensure_bus(cx);
        for st in bus.windows.values_mut() {
            st.open_dialogs
                .retain(|(u, w)| *u != dialog_uid && w.upgrade().is_some_and(|c| c.get()));
        }
    }

    pub(crate) fn topmost_dialog_uid(cx: &Cx, pass_id: Option<DrawPassId>) -> Option<WidgetUid> {
        let live = |w: &Weak<Cell<bool>>| w.upgrade().is_some_and(|c| c.get());
        try_bus(cx).and_then(|b| {
            b.windows
                .get(&pass_id)
                .filter(|st| st.open_dialogs.iter().any(|(_, w)| live(w)))
                .or_else(|| b.windows.get(&None))
                .and_then(|st| st.open_dialogs.iter().rev().find(|(_, w)| live(w)))
                .map(|(u, _)| *u)
        })
    }

    pub(crate) fn is_topmost_dialog(
        cx: &Cx,
        pass_id: Option<DrawPassId>,
        dialog_uid: WidgetUid,
    ) -> bool {
        Self::topmost_dialog_uid(cx, pass_id) == Some(dialog_uid)
    }

    fn shares_window_with(&self, cx: &Cx, owner_uid: WidgetUid) -> bool {
        let tree = cx.widget_tree();
        let root_uid = tree.root_uid();
        if tree.is_empty()
            || root_uid == WidgetUid(0)
            || self.uid == WidgetUid(0)
            || owner_uid == WidgetUid(0)
        {
            return true;
        }
        // Walk only `CxWidgetTree::parent_of` (never `WidgetRef::borrow`), because
        // `take_window_*` runs while `self` (`KitHost`) and its enclosing `Window`
        // are already mutably borrowed on the `draw_walk` / `handle_event` stack.
        let root_chain = |start: WidgetUid| -> Vec<WidgetUid> {
            let mut chain = Vec::with_capacity(16);
            let mut cur = Some(start);
            while let Some(u) = cur.filter(|&x| x != WidgetUid(0)) {
                chain.push(u);
                if chain.len() > 128 {
                    break;
                }
                cur = tree.parent_of(u);
            }
            chain.reverse();
            chain
        };
        let host_chain = root_chain(self.uid);
        let owner_chain = root_chain(owner_uid);
        let host_in_root = host_chain.first() == Some(&root_uid);
        let owner_in_root = owner_chain.first() == Some(&root_uid);
        if host_in_root != owner_in_root {
            return false;
        }
        if !host_in_root {
            return true;
        }
        // Headless single-tree tests mount `host := KitHost{}` directly under the test root `View`
        // (`[root_uid, host_uid]`), whereas multi-window `Root` apps mount each `Window` as a
        // direct child of `Root` (`[root_uid, window_uid, ..., host_uid]`).
        if host_chain.len() <= 2 {
            return true;
        }
        host_chain.get(1) == owner_chain.get(1)
    }

    fn take_window_menu(&self, cx: &mut Cx) -> Option<SelectMenuRequest> {
        if ensure_bus(cx)
            .windows
            .get(&self.last_pass_id)
            .and_then(|st| st.open_menu.as_ref())
            .is_some()
        {
            return ensure_bus(cx)
                .state_mut(self.last_pass_id)
                .open_menu
                .clone();
        }
        if self.last_pass_id.is_some() {
            let matches_win = ensure_bus(cx)
                .windows
                .get(&None)
                .and_then(|st| st.open_menu.as_ref())
                .map(|m| m.owner_uid)
                .is_some_and(|owner| self.shares_window_with(cx, owner));
            if matches_win {
                let bus = ensure_bus(cx);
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
        }
        None
    }

    #[cfg(feature = "forms")]
    fn take_window_combo_menu(&self, cx: &mut Cx) -> Option<ComboBoxMenuRequest> {
        if ensure_bus(cx)
            .windows
            .get(&self.last_pass_id)
            .and_then(|st| st.open_combo_menu.as_ref())
            .is_some()
        {
            return ensure_bus(cx)
                .state_mut(self.last_pass_id)
                .open_combo_menu
                .clone();
        }
        if self.last_pass_id.is_some() {
            let matches_win = ensure_bus(cx)
                .windows
                .get(&None)
                .and_then(|st| st.open_combo_menu.as_ref())
                .map(|m| m.owner_uid)
                .is_some_and(|owner| self.shares_window_with(cx, owner));
            if matches_win {
                let bus = ensure_bus(cx);
                if let Some(unassigned) = bus
                    .windows
                    .get_mut(&None)
                    .and_then(|st| st.open_combo_menu.take())
                {
                    let scope = bus
                        .windows
                        .get_mut(&None)
                        .and_then(|st| st.menu_cancel_scope.take());
                    let dst = bus.state_mut(self.last_pass_id);
                    dst.open_combo_menu = Some(unassigned.clone());
                    dst.menu_cancel_scope = scope;
                    return Some(unassigned);
                }
            }
        }
        None
    }

    fn take_window_context_menu(&self, cx: &mut Cx) -> Option<ContextMenuRequest> {
        if ensure_bus(cx)
            .windows
            .get(&self.last_pass_id)
            .and_then(|st| st.open_context_menu.as_ref())
            .is_some()
        {
            return ensure_bus(cx)
                .state_mut(self.last_pass_id)
                .open_context_menu
                .clone();
        }
        if self.last_pass_id.is_some() {
            let matches_win = ensure_bus(cx)
                .windows
                .get(&None)
                .and_then(|st| st.open_context_menu.as_ref())
                .map(|m| m.owner_uid)
                .is_some_and(|owner| self.shares_window_with(cx, owner));
            if matches_win {
                let bus = ensure_bus(cx);
                if let Some(unassigned) = bus
                    .windows
                    .get_mut(&None)
                    .and_then(|st| st.open_context_menu.take())
                {
                    let scope = bus
                        .windows
                        .get_mut(&None)
                        .and_then(|st| st.menu_cancel_scope.take());
                    let dst = bus.state_mut(self.last_pass_id);
                    dst.open_context_menu = Some(unassigned.clone());
                    dst.menu_cancel_scope = scope;
                    return Some(unassigned);
                }
            }
        }
        None
    }

    fn take_window_tooltip(&self, cx: &mut Cx) -> Option<TooltipRequest> {
        if ensure_bus(cx)
            .windows
            .get(&self.last_pass_id)
            .and_then(|st| st.active_tooltip.as_ref())
            .is_some()
        {
            return ensure_bus(cx)
                .state_mut(self.last_pass_id)
                .active_tooltip
                .clone();
        }
        if self.last_pass_id.is_some() {
            let matches_win = ensure_bus(cx)
                .windows
                .get(&None)
                .and_then(|st| st.active_tooltip.as_ref())
                .map(|m| m.owner_uid)
                .is_some_and(|owner| self.shares_window_with(cx, owner));
            if matches_win {
                let bus = ensure_bus(cx);
                if let Some(unassigned) = bus
                    .windows
                    .get_mut(&None)
                    .and_then(|st| st.active_tooltip.take())
                {
                    bus.state_mut(self.last_pass_id).active_tooltip = Some(unassigned.clone());
                    return Some(unassigned);
                }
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

    fn draw_popup_scrollbar(
        &mut self,
        cx: &mut Cx2d,
        viewport: Rect,
        total_h: f64,
        scroll_y: f64,
        max_scroll_y: f64,
        open_t: f32,
    ) {
        if max_scroll_y <= 0.5 || total_h <= viewport.size.y || viewport.size.y <= 12.0 {
            return;
        }
        let track_h = (viewport.size.y - 4.0).max(8.0);
        let ratio = (viewport.size.y / total_h).clamp(0.16, 0.92);
        let thumb_h = (track_h * ratio).max(16.0).min(track_h);
        let travel = (track_h - thumb_h).max(0.0);
        let progress = (scroll_y / max_scroll_y).clamp(0.0, 1.0);
        let thumb_rect = Rect {
            pos: dvec2(
                (viewport.pos.x + viewport.size.x - 4.0).max(viewport.pos.x),
                viewport.pos.y + 2.0 + travel * progress,
            ),
            size: dvec2(3.5, thumb_h),
        };
        self.draw_menu_scrollbar.open_t = open_t;
        self.draw_menu_scrollbar.draw_abs(cx, thumb_rect);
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
            #[cfg(feature = "workbench")]
            {
                if let Some(mut tb) = widget.borrow_mut::<crate::components::toolbar::KitToolbar>()
                {
                    tb.commit_from_host(cx, &chosen_id);
                } else if let Some(mut bc) =
                    widget.borrow_mut::<crate::components::breadcrumb::KitBreadcrumb>()
                {
                    bc.commit_from_host(cx, &chosen_id);
                } else {
                    #[cfg(feature = "dock")]
                    if let Some(mut dk) =
                        widget.borrow_mut::<crate::components::dock_layout::KitDockLayout>()
                    {
                        dk.commit_from_host(cx, &chosen_id);
                        return;
                    }
                    cx.widget_action(owner_uid, KitSelectAction::Changed(chosen_id));
                }
            }
            #[cfg(not(feature = "workbench"))]
            {
                cx.widget_action(owner_uid, KitSelectAction::Changed(chosen_id));
            }
        }

        let live = refresh_area_after_redraws(cx, trigger_area);
        if !live.is_empty() {
            cx.set_key_focus(live);
        }
        self.redraw_layers(cx);
        cx.redraw_all();
    }

    fn finish_context_invocation(
        &mut self,
        cx: &mut Cx,
        pass_id: Option<DrawPassId>,
        target_id: String,
        command_id: String,
        restore_focus: bool,
    ) {
        let taken = {
            let st = ensure_bus(cx).state_mut(pass_id);
            let open = st.open_context_menu.take();
            if st.open_menu.is_none() {
                st.menu_cancel_scope = None;
            }
            if let Some(ref req) = open {
                st.menu_closed_on_keydown_for = Some(req.owner_uid);
            }
            open
        };
        self.pressed_context_row = None;
        self.dragged_into_context_from_trigger = false;

        if let Some(mut req) = taken {
            if restore_focus {
                req.opener.restore(cx);
            }
            #[cfg(feature = "overlays")]
            cx.widget_action(
                req.owner_uid,
                crate::components::context_menu::KitContextMenuAction::Invoked {
                    target_id,
                    command_id,
                },
            );
            #[cfg(not(feature = "overlays"))]
            let _ = (target_id, command_id);
        }
        self.release_menu_lock(cx);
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

    fn any_context_surface_contains(&self, abs: DVec2) -> bool {
        self.drawn_context_levels
            .iter()
            .rev()
            .any(|l| l.rect.contains(abs))
    }

    fn context_row_at_point(&self, abs: DVec2) -> Option<(usize, usize)> {
        for level in self.drawn_context_levels.iter().rev() {
            if !level.rect.contains(abs) {
                continue;
            }
            if !level.inner_rect.contains(abs) {
                return None;
            }
            let row = level
                .rows
                .iter()
                .position(|slot| slot.is_some_and(|r| r.contains(abs)))?;
            return Some((level.depth, row));
        }
        None
    }

    /// When a secondary press (right-click) occurs outside an already-open popup menu,
    /// immediately opens any eligible `KitContextMenu` trigger under `abs` in one gesture
    /// (respecting active modal `KitDialog` scrims without borrowing currently-active ancestor `View`s).
    #[cfg(feature = "overlays")]
    fn try_retarged_context_menu_at_point(
        &self,
        cx: &mut Cx,
        pass_id: Option<DrawPassId>,
        abs: DVec2,
    ) -> bool {
        let mut candidates = ensure_bus(cx).state_mut(pass_id).context_targets.clone();
        if pass_id.is_some() {
            if let Some(none_st) = ensure_bus(cx).windows.get(&None) {
                for extra in &none_st.context_targets {
                    if !candidates.iter().any(|c| c.uid == extra.uid) {
                        candidates.push(extra.clone());
                    }
                }
            }
        }
        if candidates.is_empty() {
            return false;
        }
        let modal_uid = Self::topmost_dialog_uid(cx, pass_id);
        let is_inside_modal = |uid: WidgetUid| -> bool {
            let Some(m_uid) = modal_uid else {
                return true;
            };
            let tree = cx.widget_tree();
            let mut cur = Some(uid);
            let mut depth = 0usize;
            while let Some(u) = cur.filter(|&x| x != WidgetUid(0)) {
                if u == m_uid {
                    return true;
                }
                if depth > 128 {
                    break;
                }
                cur = tree.parent_of(u);
                depth += 1;
            }
            false
        };

        let mut hit_uid = None;
        for cand in candidates.iter().rev() {
            if !cand.alive.upgrade().is_some_and(|c| c.get()) {
                continue;
            }
            if !is_inside_modal(cand.uid) {
                continue;
            }
            if !ancestors_visible_in_tree(cx, self.uid, cand.uid) {
                continue;
            }
            let live_area = refresh_area_after_redraws(cx, cand.area);
            let clip = live_area.clipped_rect_union(cx);
            let rect = if clip.size.x > 0.0 && clip.size.y > 0.0 {
                clip
            } else {
                resolved_area_rect(cx, live_area).unwrap_or_default()
            };
            if rect.contains(abs) {
                hit_uid = Some(cand.uid);
                break;
            }
        }
        let Some(uid) = hit_uid else {
            return false;
        };
        let hit_widget = cx.widget_tree().widget(uid);
        let mut opened = false;
        if let Some(mut cm) =
            hit_widget.borrow_mut::<crate::components::context_menu::KitContextMenu>()
        {
            if cm.enabled() && cm.visible() {
                let tid = cm.target_id().to_owned();
                cm.open_anchored_with_opener(cx, tid, Some(abs), false, CapturedOpener::default());
                opened = true;
            }
        }
        opened
    }

    #[cfg(not(feature = "overlays"))]
    fn try_retarged_context_menu_at_point(
        &self,
        _cx: &mut Cx,
        _pass_id: Option<DrawPassId>,
        _abs: DVec2,
    ) -> bool {
        false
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
        let has_combo = {
            #[cfg(feature = "forms")]
            {
                self.drawn_combo.is_some()
            }
            #[cfg(not(feature = "forms"))]
            {
                false
            }
        };
        let has_content = self.is_active
            && (self.drawn_menu.is_some()
                || has_combo
                || !self.drawn_context_levels.is_empty()
                || self.drawn_tooltip.is_some());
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
        #[cfg(feature = "forms")]
        if let Some(combo) = &self.drawn_combo {
            let listbox_key = 3u64;
            out.push((
                listbox_key,
                None,
                Node {
                    role: Role::ListBox,
                    bounds: makepad_platform::a11y::semantic_rect(combo.rect),
                    set_size: combo.options.len() as u32,
                    ..Default::default()
                },
            ));
            if let Some((ref msg, is_err)) = combo.status_text {
                let srect = combo.status_rect.unwrap_or(combo.inner_rect);
                out.push((
                    2998,
                    Some(listbox_key),
                    Node {
                        role: if is_err { Role::Alert } else { Role::Status },
                        name: msg.clone(),
                        bounds: makepad_platform::a11y::semantic_rect(srect),
                        ..Default::default()
                    },
                ));
            }
            if let Some(rrect) = combo.retry_rect {
                out.push((
                    2999,
                    Some(listbox_key),
                    Node {
                        role: Role::Button,
                        name: combo
                            .retry_text
                            .clone()
                            .unwrap_or_else(|| "Retry".to_owned()),
                        bounds: makepad_platform::a11y::semantic_rect(rrect),
                        states: States::FOCUSABLE,
                        actions: Actions::PRESS | Actions::FOCUS,
                        ..Default::default()
                    },
                ));
            }
            for (slot_idx, &(index, maybe_rect)) in combo.window_rows.iter().enumerate() {
                let Some(opt) = combo.options.get(index) else {
                    continue;
                };
                let bounds_rect = maybe_rect.unwrap_or(Rect {
                    pos: combo.inner_rect.pos,
                    size: dvec2(combo.inner_rect.size.x, 0.0),
                });
                let is_sel = combo.selected_id.as_deref() == Some(opt.id.as_str());
                let is_hi = combo.highlighted_id.as_deref() == Some(opt.id.as_str());
                let mut states = States::empty();
                states.set(States::DISABLED, !opt.enabled);
                states.set(States::SELECTED, is_sel);
                states.set(States::FOCUSED, is_hi);
                if opt.enabled {
                    states.insert(States::FOCUSABLE);
                }
                let actions = if opt.enabled {
                    Actions::PRESS | Actions::SELECT | Actions::FOCUS | Actions::SCROLL_INTO_VIEW
                } else {
                    Actions::empty()
                };
                out.push((
                    3000 + slot_idx as u64,
                    Some(listbox_key),
                    Node {
                        role: Role::Option,
                        name: opt.label.clone(),
                        value: opt.id.clone(),
                        bounds: makepad_platform::a11y::semantic_rect(bounds_rect),
                        states,
                        actions,
                        pos_in_set: index as u32 + 1,
                        set_size: combo.options.len() as u32,
                        ..Default::default()
                    },
                ));
            }
        }
        for level in &self.drawn_context_levels {
            // `NodeId::part` encodes the part key in the high `u16`, so keep all part keys `< 65535`.
            let menu_key = 10 + level.depth as u64;
            let parent_menu = (level.depth > 0).then(|| 10 + (level.depth - 1) as u64);
            let interactive_total = level
                .entries
                .iter()
                .filter(|e| {
                    matches!(
                        e,
                        ContextMenuEntry::Command { .. } | ContextMenuEntry::Submenu { .. }
                    )
                })
                .count() as u32;
            out.push((
                menu_key,
                parent_menu,
                Node {
                    role: Role::Menu,
                    bounds: makepad_platform::a11y::semantic_rect(level.rect),
                    set_size: interactive_total,
                    ..Default::default()
                },
            ));
            let mut pos_in_set = 0u32;
            for (row_idx, entry) in level.entries.iter().enumerate() {
                let bounds_rect = level.rows.get(row_idx).copied().flatten().unwrap_or(Rect {
                    pos: level.inner_rect.pos,
                    size: dvec2(level.inner_rect.size.x, 0.0),
                });
                let part_key = 2000 + (level.depth as u64) * 256 + row_idx as u64;
                match entry {
                    ContextMenuEntry::Command {
                        id,
                        label,
                        shortcut,
                        enabled,
                        ..
                    } => {
                        pos_in_set += 1;
                        let mut states = States::empty();
                        states.set(States::DISABLED, !*enabled);
                        states.set(States::SELECTED, level.highlighted == Some(row_idx));
                        if *enabled {
                            states.insert(States::FOCUSABLE);
                        }
                        let actions = if *enabled {
                            Actions::PRESS | Actions::FOCUS
                        } else {
                            Actions::empty()
                        };
                        out.push((
                            part_key,
                            Some(menu_key),
                            Node {
                                role: Role::MenuItem,
                                name: label.clone(),
                                value: id.clone(),
                                key_shortcut: shortcut.clone(),
                                bounds: makepad_platform::a11y::semantic_rect(bounds_rect),
                                states,
                                actions,
                                pos_in_set,
                                set_size: interactive_total,
                                ..Default::default()
                            },
                        ));
                    }
                    ContextMenuEntry::Submenu {
                        id,
                        label,
                        enabled,
                        children,
                    } => {
                        pos_in_set += 1;
                        let is_enabled = *enabled && !children.is_empty();
                        let is_expanded = self.drawn_context_levels.len() > level.depth + 1
                            && level.highlighted == Some(row_idx);
                        let mut states = States::HAS_POPUP;
                        states.set(States::DISABLED, !is_enabled);
                        states.set(States::EXPANDED, is_expanded);
                        states.set(States::SELECTED, level.highlighted == Some(row_idx));
                        if is_enabled {
                            states.insert(States::FOCUSABLE);
                        }
                        let actions = if is_enabled {
                            Actions::PRESS | Actions::EXPAND | Actions::FOCUS
                        } else {
                            Actions::empty()
                        };
                        out.push((
                            part_key,
                            Some(menu_key),
                            Node {
                                role: Role::MenuItem,
                                name: label.clone(),
                                value: id.clone(),
                                bounds: makepad_platform::a11y::semantic_rect(bounds_rect),
                                states,
                                actions,
                                pos_in_set,
                                set_size: interactive_total,
                                ..Default::default()
                            },
                        ));
                    }
                    ContextMenuEntry::Separator | ContextMenuEntry::Label(_) => {}
                }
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
        let pass_id = self.last_pass_id;
        #[cfg(feature = "forms")]
        if (2998..=3512).contains(&key) {
            let owner_uid = ensure_bus(cx)
                .state_mut(pass_id)
                .open_combo_menu
                .as_ref()
                .map(|m| m.owner_uid);
            let Some(uid) = owner_uid else {
                return ActionResult::Unsupported;
            };
            if key == 2999 {
                if matches!(request.action, A::PRESS | A::SELECT) {
                    let w = cx.widget_tree().widget(uid);
                    let ok = w
                        .borrow_mut::<crate::components::combo_box::KitComboBox>()
                        .is_some_and(|mut cb| cb.request_retry_from_host(cx));
                    return if ok {
                        self.redraw_layers(cx);
                        ActionResult::Handled
                    } else {
                        ActionResult::Disabled
                    };
                }
                return ActionResult::Unhandled;
            }
            if key == 2998 {
                return ActionResult::Unhandled;
            }
            let slot_idx = (key - 3000) as usize;
            let Some(index) = self
                .drawn_combo
                .as_ref()
                .and_then(|m| m.window_rows.get(slot_idx).map(|&(i, _)| i))
            else {
                return ActionResult::Unsupported;
            };
            let opt_enabled = ensure_bus(cx)
                .state_mut(pass_id)
                .open_combo_menu
                .as_ref()
                .and_then(|m| m.options.get(index))
                .map(|o| o.enabled);
            let Some(enabled) = opt_enabled else {
                return ActionResult::Unsupported;
            };
            if !enabled {
                return ActionResult::Disabled;
            }
            return match request.action {
                A::PRESS | A::SELECT => {
                    let w = cx.widget_tree().widget(uid);
                    let committed = w
                        .borrow_mut::<crate::components::combo_box::KitComboBox>()
                        .is_some_and(|mut cb| cb.commit_index_from_host(cx, index));
                    if committed {
                        Self::close_combo_menu_in_pass(cx, pass_id, Some(uid), false);
                        self.release_menu_lock(cx);
                        self.redraw_layers(cx);
                        ActionResult::Handled
                    } else {
                        ActionResult::Disabled
                    }
                }
                A::FOCUS | A::SCROLL_INTO_VIEW => {
                    let viewport_h = self
                        .drawn_combo
                        .as_ref()
                        .map_or(0.0, |m| m.inner_rect.size.y);
                    let w = cx.widget_tree().widget(uid);
                    let hi_id = if let Some(mut cb) =
                        w.borrow_mut::<crate::components::combo_box::KitComboBox>()
                    {
                        let _ = cb.set_highlighted_index_from_host(cx, index);
                        cb.highlighted_id().map(str::to_owned)
                    } else {
                        None
                    };
                    let mut next_scroll = None;
                    let st = ensure_bus(cx).state_mut(pass_id);
                    if let Some(open) = st.open_combo_menu.as_mut() {
                        open.highlighted_id = hi_id;
                        open.scroll_y = scroll_row_into_view(
                            open.scroll_y,
                            index,
                            COMBO_MD.item_height_px as f64,
                            viewport_h,
                        );
                        next_scroll = Some(open.scroll_y);
                    }
                    if let Some(sy) = next_scroll {
                        if let Some(mut cb) =
                            w.borrow_mut::<crate::components::combo_box::KitComboBox>()
                        {
                            cb.set_scroll_y_from_host(sy);
                        };
                    }
                    self.redraw_layers(cx);
                    ActionResult::Handled
                }
                _ => ActionResult::Unhandled,
            };
        }
        if key >= 2000 {
            let rel = (key - 2000) as usize;
            let depth = rel / 256;
            let row_idx = rel % 256;
            match request.action {
                A::PRESS | A::SELECT | A::EXPAND => {
                    let outcome = ensure_bus(cx)
                        .state_mut(pass_id)
                        .open_context_menu
                        .as_mut()
                        .map(|m| m.session.activate_at(depth, row_idx, true))
                        .unwrap_or(ContextMenuActivateOutcome::Ignored);
                    match outcome {
                        ContextMenuActivateOutcome::Invoked {
                            target_id,
                            command_id,
                            ..
                        } => {
                            self.finish_context_invocation(
                                cx, pass_id, target_id, command_id, true,
                            );
                            return ActionResult::Handled;
                        }
                        ContextMenuActivateOutcome::OpenedSubmenu { .. } => {
                            self.redraw_layers(cx);
                            return ActionResult::Handled;
                        }
                        ContextMenuActivateOutcome::Ignored => return ActionResult::Disabled,
                    }
                }
                A::FOCUS => {
                    let changed = ensure_bus(cx)
                        .state_mut(pass_id)
                        .open_context_menu
                        .as_mut()
                        .is_some_and(|m| m.session.hover_at(depth, Some(row_idx)));
                    if changed {
                        self.redraw_layers(cx);
                    }
                    return ActionResult::Handled;
                }
                _ => return ActionResult::Unhandled,
            }
        }
        if key < 100 {
            return ActionResult::Unhandled;
        }
        let index = (key - 100) as usize;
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
        if matches!(
            event,
            Event::KeyDown(_) | Event::KeyUp(_) | Event::TextInput(_)
        ) && !navigation::window_receives_keys(cx, pass_id)
        {
            return;
        }

        if matches!(event, Event::Actions(_)) && self.reconcile_open_popovers(cx, pass_id) {
            cx.redraw_all();
        }

        if self.anchor_sync_next_frame.is_event(event).is_some() {
            let mut needs_redraw = self.reconcile_open_popovers(cx, pass_id);
            let menu_check = ensure_bus(cx).state_mut(pass_id).open_menu.clone();
            if let Some(m) = menu_check {
                if !self.is_menu_owner_alive(cx, &m) {
                    let st = ensure_bus(cx).state_mut(pass_id);
                    st.open_menu = None;
                    if st.open_context_menu.is_none() {
                        st.menu_cancel_scope = None;
                    }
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
            #[cfg(feature = "forms")]
            {
                let combo_check = ensure_bus(cx).state_mut(pass_id).open_combo_menu.clone();
                if let Some(cm) = combo_check {
                    if !self.is_combo_menu_owner_alive(cx, &cm) {
                        Self::close_combo_menu_in_pass(cx, pass_id, Some(cm.owner_uid), true);
                        needs_redraw = true;
                    } else {
                        self.ensure_menu_lock(cx);
                        if let Some(live_rect) = Self::resolved_area_rect(cx, cm.anchor_area) {
                            let moved = rects_differ(live_rect, cm.anchor_rect);
                            if let Some(cur) =
                                ensure_bus(cx).state_mut(pass_id).open_combo_menu.as_mut()
                            {
                                cur.anchor_rect = live_rect;
                            }
                            if moved {
                                needs_redraw = true;
                            }
                        }
                    }
                }
            }
            let ctx_check = ensure_bus(cx).state_mut(pass_id).open_context_menu.clone();
            if let Some(cm) = ctx_check {
                if !self.is_context_menu_owner_alive(cx, &cm) {
                    Self::close_context_menu_in_pass(
                        cx,
                        pass_id,
                        Some(cm.owner_uid),
                        OverlayCloseReason::AnchorUnmounted,
                        false,
                        true,
                    );
                    needs_redraw = true;
                } else if !cm.is_point_anchor {
                    if let Some(live_rect) = Self::resolved_area_rect(cx, cm.trigger_area) {
                        let moved = rects_differ(live_rect, cm.anchor_rect);
                        if let Some(cur) =
                            ensure_bus(cx).state_mut(pass_id).open_context_menu.as_mut()
                        {
                            cur.anchor_rect = live_rect;
                        }
                        if moved {
                            needs_redraw = true;
                        }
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
                    st.escape_consumed_by_popover = false;
                    st.escape_consumed_by_dialog = false;
                    st.menu_closed_on_keydown_for = None;
                }
                self.swallow_pointer_until_up = false;
                self.pressed_option = None;
                self.pressed_context_row = None;
                self.dragged_into_menu_from_trigger = false;
                self.dragged_into_context_from_trigger = false;
                if !Self::has_open_menu_in_pass(cx, pass_id) {
                    self.release_menu_lock(cx);
                }
            }
            Event::KeyUp(key) => {
                let st = ensure_bus(cx).state_mut(pass_id);
                if key.key_code == KeyCode::Escape {
                    st.escape_consumed_by_menu = false;
                    st.escape_consumed_by_popover = false;
                    st.escape_consumed_by_dialog = false;
                }
            }
            Event::KeyDown(key) => {
                let st = ensure_bus(cx).state_mut(pass_id);
                st.menu_closed_on_keydown_for = None;
                if !key.is_repeat {
                    st.escape_consumed_by_menu = false;
                    st.escape_consumed_by_popover = false;
                    st.escape_consumed_by_dialog = false;
                }
            }
            Event::MouseDown(_) | Event::MouseMove(_) => {
                let st = ensure_bus(cx).state_mut(pass_id);
                st.escape_consumed_by_menu = false;
                st.escape_consumed_by_popover = false;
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

        let select_menu_open = try_bus(cx)
            .and_then(|b| b.state(pass_id))
            .is_some_and(|st| st.open_menu.is_some());
        let combo_menu_open = {
            #[cfg(feature = "forms")]
            {
                try_bus(cx)
                    .and_then(|b| b.state(pass_id))
                    .is_some_and(|st| st.open_combo_menu.is_some())
            }
            #[cfg(not(feature = "forms"))]
            {
                false
            }
        };
        let context_menu_open = try_bus(cx)
            .and_then(|b| b.state(pass_id))
            .is_some_and(|st| st.open_context_menu.is_some());
        let menu_is_open = select_menu_open || combo_menu_open || context_menu_open;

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
            self.dragged_into_context_from_trigger = false;
            self.pressed_option = None;
            self.pressed_context_row = None;
            #[cfg(feature = "forms")]
            {
                self.pressed_combo_retry = false;
                self.combo_retry_hovered = false;
            }
            self.release_menu_lock(cx);
            return;
        }

        // Branch A: `KitContextMenu` (`K-022`) hierarchical submenu stack.
        if context_menu_open {
            self.handle_context_menu_event(cx, pass_id, event);
            return;
        }

        // Branch B: `KitComboBox` (`K-019`) editable async popup listbox.
        #[cfg(feature = "forms")]
        if combo_menu_open {
            self.handle_combo_menu_event(cx, pass_id, event);
            return;
        }

        // Branch B: `KitSelect` (`K-010`) popup listbox.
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
            #[cfg(feature = "forms")]
            {
                self.drawn_combo = None;
            }
            self.drawn_context_levels.clear();
            self.drawn_tooltip = None;
            self.release_menu_lock(cx.cx);
            return DrawStep::done();
        }

        let pass_id = cx.inside_pass().then(|| cx.current_pass_id());
        self.last_pass_id = pass_id;
        let redraw_id = cx.cx.redraw_id;

        if let Some(pid) = pass_id {
            let bus = ensure_bus(cx.cx);
            match bus.active_host_by_pass.get(&pid).copied() {
                Some((owner_uid, owner_redraw))
                    if owner_redraw == redraw_id && owner_uid != self.uid =>
                {
                    self.is_active = false;
                    self.drawn_menu = None;
                    #[cfg(feature = "forms")]
                    {
                        self.drawn_combo = None;
                    }
                    self.drawn_context_levels.clear();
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

        let _ = self.reconcile_open_popovers(cx.cx, pass_id);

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
                if st.open_context_menu.is_none() {
                    st.menu_cancel_scope = None;
                }
                open_menu = None;
            }
        }

        let mut open_ctx = self.take_window_context_menu(cx.cx);
        if let Some(ref cm) = open_ctx {
            if !cm.session.is_open() || !self.is_context_menu_owner_alive(cx.cx, cm) {
                let st = ensure_bus(cx.cx).state_mut(pass_id);
                st.open_context_menu = None;
                if st.open_menu.is_none() {
                    st.menu_cancel_scope = None;
                }
                open_ctx = None;
            }
        }

        #[cfg(feature = "forms")]
        let mut open_combo = self.take_window_combo_menu(cx.cx);
        #[cfg(feature = "forms")]
        if let Some(ref cb_req) = open_combo {
            if !self.is_combo_menu_owner_alive(cx.cx, cb_req) {
                Self::close_combo_menu_in_pass(cx.cx, pass_id, Some(cb_req.owner_uid), true);
                open_combo = None;
            }
        }

        // 1. Popup Menu Layer (`KitSelect`, `KitComboBox`, OR `KitContextMenu` submenu stack)
        self.drawn_menu = None;
        #[cfg(feature = "forms")]
        {
            self.drawn_combo = None;
        }
        self.drawn_context_levels.clear();
        if let Some(mut menu_list) = self.menu_draw_list.take() {
            Self::begin_layer_list(&mut menu_list, cx, pass_size);

            if let Some(open_cm) = open_ctx {
                self.draw_context_menu_stack(cx, pass_id, pass_size, open_cm);
            } else {
                #[cfg(feature = "forms")]
                let drew_combo = if let Some(cb_req) = open_combo {
                    self.draw_combo_menu_popup(cx, pass_id, pass_size, cb_req);
                    true
                } else {
                    false
                };
                #[cfg(not(feature = "forms"))]
                let drew_combo = false;

                if !drew_combo {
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
                                .unwrap_or_else(|| {
                                    opt.label.chars().count() as f64 * font_px * 0.58
                                });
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
                        let anchor = if let Some(live_rect) =
                            Self::resolved_area_rect(cx.cx, open.trigger_area)
                        {
                            if let Some(cur) =
                                ensure_bus(cx.cx).state_mut(pass_id).open_menu.as_mut()
                            {
                                cur.anchor_rect = live_rect;
                            }
                            live_rect
                        } else {
                            if !open.trigger_area.is_empty() {
                                self.anchor_sync_next_frame = cx.new_next_frame();
                            }
                            open.anchor_rect
                        };
                        let anim_key = (open.owner_uid, 0u64);
                        if self.menu_anim_key != Some(anim_key) {
                            self.menu_anim_key = Some(anim_key);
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
                        if let Some(live_open) =
                            ensure_bus(cx.cx).state_mut(pass_id).open_menu.as_mut()
                        {
                            live_open.scroll_y = clamped_scroll;
                        }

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
                            self.draw_menu_item.highlighted =
                                if opt.enabled && open.highlighted == Some(i) {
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
                            let text_col_w =
                                (raw_row_rect.size.x - item_pad_l - item_pad_r).max(1.0);
                            let laid = self.draw_item_text.layout(
                                cx.cx.cx,
                                0.0,
                                0.0,
                                Some(
                                    (text_col_w as f32)
                                        / self.draw_item_text.font_scale.max(0.0001),
                                ),
                                false,
                                Align::default(),
                                &opt.label,
                            );
                            let text_h =
                                (laid.size_in_lpxs.height * self.draw_item_text.font_scale) as f64;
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

                        if max_scroll_y > 0.5 && visual_inner_rect.size.y > 12.0 {
                            self.draw_popup_scrollbar(
                                cx,
                                visual_inner_rect,
                                total_rows_h,
                                clamped_scroll,
                                max_scroll_y,
                                menu_open_t,
                            );
                        }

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
                }
            }

            Self::end_layer_list(&mut menu_list, cx);
            self.menu_draw_list = Some(menu_list);
        }

        let has_drawn_combo = {
            #[cfg(feature = "forms")]
            {
                self.drawn_combo.is_some()
            }
            #[cfg(not(feature = "forms"))]
            {
                false
            }
        };
        if self.drawn_menu.is_some()
            || has_drawn_combo
            || !self.drawn_context_levels.is_empty()
            || self.swallow_pointer_until_up
        {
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
                    let placed = place_anchored_overlay(
                        anchor,
                        dvec2(bubble_w, bubble_h),
                        pass_size,
                        margin,
                        TIP_MD.gap_px as f64,
                        Self::placement_for_tooltip(tip.placement),
                        false,
                    );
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

impl KitHost {
    fn handle_context_menu_event(
        &mut self,
        cx: &mut Cx,
        pass_id: Option<DrawPassId>,
        event: &Event,
    ) {
        if let Event::KeyDown(key) = event {
            match key.key_code {
                KeyCode::Escape if !key.is_repeat => {
                    let (outcome, owner_uid) = {
                        let st = ensure_bus(cx).state_mut(pass_id);
                        st.escape_consumed_by_menu = true;
                        match st.open_context_menu.as_mut() {
                            Some(open) => (open.session.handle_escape(), Some(open.owner_uid)),
                            None => (ContextMenuEscapeOutcome::NotOpen, None),
                        }
                    };
                    match outcome {
                        ContextMenuEscapeOutcome::PoppedSubmenu { .. } => {
                            self.pressed_context_row = None;
                            self.redraw_layers(cx);
                            cx.redraw_all();
                        }
                        ContextMenuEscapeOutcome::ClosedRoot => {
                            ensure_bus(cx).state_mut(pass_id).menu_closed_on_keydown_for =
                                owner_uid;
                            Self::close_context_menu_in_pass(
                                cx,
                                pass_id,
                                None,
                                OverlayCloseReason::Escape,
                                true,
                                true,
                            );
                            self.swallow_pointer_until_up = false;
                            self.pressed_context_row = None;
                            self.dragged_into_context_from_trigger = false;
                            self.release_menu_lock(cx);
                            self.redraw_layers(cx);
                        }
                        ContextMenuEscapeOutcome::NotOpen => {}
                    }
                    return;
                }
                KeyCode::Tab => {
                    let owner = ensure_bus(cx)
                        .state_mut(pass_id)
                        .open_context_menu
                        .as_ref()
                        .map(|m| m.owner_uid);
                    ensure_bus(cx).state_mut(pass_id).menu_closed_on_keydown_for = owner;
                    Self::close_context_menu_in_pass(
                        cx,
                        pass_id,
                        None,
                        OverlayCloseReason::TabOut,
                        true,
                        true,
                    );
                    self.swallow_pointer_until_up = false;
                    self.pressed_context_row = None;
                    self.dragged_into_context_from_trigger = false;
                    self.release_menu_lock(cx);
                    self.redraw_layers(cx);
                    return;
                }
                KeyCode::ArrowDown | KeyCode::ArrowUp | KeyCode::Home | KeyCode::End => {
                    let changed = ensure_bus(cx)
                        .state_mut(pass_id)
                        .open_context_menu
                        .as_mut()
                        .is_some_and(|open| match key.key_code {
                            KeyCode::ArrowDown => open.session.step_vertical(1),
                            KeyCode::ArrowUp => open.session.step_vertical(-1),
                            KeyCode::Home => open.session.jump_home(),
                            KeyCode::End => open.session.jump_end(),
                            _ => false,
                        });
                    if changed {
                        self.redraw_layers(cx);
                    }
                    return;
                }
                KeyCode::ArrowRight if !key.is_repeat => {
                    let changed = ensure_bus(cx)
                        .state_mut(pass_id)
                        .open_context_menu
                        .as_mut()
                        .is_some_and(|open| open.session.enter_submenu());
                    if changed {
                        self.redraw_layers(cx);
                    }
                    return;
                }
                KeyCode::ArrowLeft if !key.is_repeat => {
                    let changed = ensure_bus(cx)
                        .state_mut(pass_id)
                        .open_context_menu
                        .as_mut()
                        .is_some_and(|open| open.session.leave_submenu());
                    if changed {
                        self.redraw_layers(cx);
                    }
                    return;
                }
                KeyCode::ReturnKey | KeyCode::NumpadEnter | KeyCode::Space if !key.is_repeat => {
                    let outcome = ensure_bus(cx)
                        .state_mut(pass_id)
                        .open_context_menu
                        .as_mut()
                        .map(|open| open.session.activate_highlighted())
                        .unwrap_or(ContextMenuActivateOutcome::Ignored);
                    match outcome {
                        ContextMenuActivateOutcome::OpenedSubmenu { .. } => {
                            self.redraw_layers(cx);
                        }
                        ContextMenuActivateOutcome::Invoked {
                            target_id,
                            command_id,
                            ..
                        } => {
                            self.finish_context_invocation(
                                cx, pass_id, target_id, command_id, true,
                            );
                        }
                        ContextMenuActivateOutcome::Ignored => {}
                    }
                    return;
                }
                _ => {}
            }
        }

        // Secondary click outside an open context menu: immediately retarget onto another
        // `KitContextMenu` under the pointer if one exists, or dismiss cleanly.
        if let Event::MouseDown(me) = event {
            if me.button.is_secondary() && !self.any_context_surface_contains(me.abs) {
                self.pressed_context_row = None;
                self.dragged_into_context_from_trigger = false;
                Self::close_context_menu_in_pass(
                    cx,
                    pass_id,
                    None,
                    OverlayCloseReason::OutsidePointer,
                    false,
                    true,
                );
                if !self.try_retarged_context_menu_at_point(cx, pass_id, me.abs) {
                    self.swallow_pointer_until_up = true;
                }
                self.redraw_layers(cx);
                return;
            }
        }

        if let Event::MouseMove(mm) = event {
            if let Some((depth, row)) = self.context_row_at_point(mm.abs) {
                self.dragged_into_context_from_trigger = true;
                let changed = ensure_bus(cx)
                    .state_mut(pass_id)
                    .open_context_menu
                    .as_mut()
                    .is_some_and(|open| open.session.hover_at(depth, Some(row)));
                if changed {
                    self.redraw_layers(cx);
                }
            }
        }

        // Support right-press -> drag into menu -> right-release selection without misfiring
        // when releasing an unmoved right-click that merely opened the menu.
        if let Event::MouseUp(mu) = event {
            if mu.button.is_secondary() && self.dragged_into_context_from_trigger {
                self.dragged_into_context_from_trigger = false;
                if let Some((depth, row)) = self.context_row_at_point(mu.abs) {
                    let outcome = ensure_bus(cx)
                        .state_mut(pass_id)
                        .open_context_menu
                        .as_mut()
                        .map(|open| open.session.activate_at(depth, row, false))
                        .unwrap_or(ContextMenuActivateOutcome::Ignored);
                    if let ContextMenuActivateOutcome::Invoked {
                        target_id,
                        command_id,
                        ..
                    } = outcome
                    {
                        self.finish_context_invocation(cx, pass_id, target_id, command_id, false);
                        return;
                    }
                }
            }
        }

        let backdrop_area = self.draw_menu_backdrop.area();
        if !backdrop_area.is_valid(cx) {
            return;
        }
        self.ensure_menu_lock(cx);

        match event.hits_with_sweep_area(cx, backdrop_area, backdrop_area) {
            Hit::FingerDown(fe) if fe.is_primary_hit() => {
                self.dragged_into_context_from_trigger = false;
                if !self.any_context_surface_contains(fe.abs) {
                    self.pressed_context_row = None;
                    self.swallow_pointer_until_up = true;
                    Self::close_context_menu_in_pass(
                        cx,
                        pass_id,
                        None,
                        OverlayCloseReason::OutsidePointer,
                        false,
                        true,
                    );
                    self.redraw_layers(cx);
                    return;
                }
                if let Some((depth, row)) = self.context_row_at_point(fe.abs) {
                    let epoch = ensure_bus(cx)
                        .state_mut(pass_id)
                        .open_context_menu
                        .as_mut()
                        .map(|open| {
                            open.session.hover_at(depth, Some(row));
                            open.session.session_epoch()
                        })
                        .unwrap_or(0);
                    self.pressed_context_row = Some((epoch, depth, row));
                    self.redraw_layers(cx);
                } else {
                    self.pressed_context_row = None;
                }
            }
            Hit::FingerMove(fe) => {
                if let Some((depth, row)) = self.context_row_at_point(fe.abs) {
                    let changed = ensure_bus(cx)
                        .state_mut(pass_id)
                        .open_context_menu
                        .as_mut()
                        .is_some_and(|open| open.session.hover_at(depth, Some(row)));
                    if changed {
                        self.redraw_layers(cx);
                    }
                }
            }
            Hit::FingerUp(fe) if fe.is_primary_hit() && !fe.cancelled => {
                let pressed = self.pressed_context_row.take();
                if let Some((depth, row)) = self.context_row_at_point(fe.abs) {
                    let cur_epoch = ensure_bus(cx)
                        .state_mut(pass_id)
                        .open_context_menu
                        .as_ref()
                        .map_or(0, |m| m.session.session_epoch());
                    let matches_press =
                        pressed.is_none_or(|(ep, d, r)| ep == cur_epoch && d == depth && r == row);
                    if matches_press {
                        let outcome = ensure_bus(cx)
                            .state_mut(pass_id)
                            .open_context_menu
                            .as_mut()
                            .map(|open| open.session.activate_at(depth, row, false))
                            .unwrap_or(ContextMenuActivateOutcome::Ignored);
                        match outcome {
                            ContextMenuActivateOutcome::Invoked {
                                target_id,
                                command_id,
                                ..
                            } => {
                                self.finish_context_invocation(
                                    cx, pass_id, target_id, command_id, false,
                                );
                            }
                            ContextMenuActivateOutcome::OpenedSubmenu { .. } => {
                                self.redraw_layers(cx);
                            }
                            ContextMenuActivateOutcome::Ignored => {}
                        }
                    }
                }
            }
            _ => {}
        }
    }

    fn draw_context_menu_stack(
        &mut self,
        cx: &mut Cx2d,
        pass_id: Option<DrawPassId>,
        pass_size: DVec2,
        open: ContextMenuRequest,
    ) {
        self.draw_menu_backdrop
            .draw_walk(cx, Walk::fill().with_abs_pos(dvec2(0.0, 0.0)));

        let anim_key = (open.owner_uid, open.session.session_epoch());
        if self.menu_anim_key != Some(anim_key) {
            self.menu_anim_key = Some(anim_key);
            self.menu_anim_start = None;
            self.menu_anim_t = 0.50;
            self.menu_anim_next_frame = cx.new_next_frame();
        }
        let open_t = self.menu_anim_t.clamp(0.0, 1.0);
        let slide_y = (1.0 - open_t) as f64 * -2.0;

        let root_anchor = if open.is_point_anchor {
            open.anchor_rect
        } else if let Some(live_rect) = Self::resolved_area_rect(cx.cx, open.trigger_area) {
            if let Some(cur) = ensure_bus(cx.cx)
                .state_mut(pass_id)
                .open_context_menu
                .as_mut()
            {
                cur.anchor_rect = live_rect;
            }
            live_rect
        } else {
            if !open.trigger_area.is_empty() {
                self.anchor_sync_next_frame = cx.new_next_frame();
            }
            open.anchor_rect
        };

        let pad = CTX_MD.popup_padding_px as f64;
        let item_pad_x = CTX_MD.item_pad_x_px as f64;
        let item_gap = CTX_MD.item_gap_px as f64;
        let chevron_w = CTX_MD.chevron_reserve_px as f64;
        let margin = CTX_MD.viewport_margin_px as f64;

        let base_ink = self.base_item_ink.unwrap_or(self.draw_item_text.color);
        let base_danger = self
            .base_danger_ink
            .unwrap_or(self.draw_danger_item_text.color);
        let base_shortcut = self
            .base_shortcut_ink
            .unwrap_or(self.draw_shortcut_text.color);
        let base_section = self
            .base_section_ink
            .unwrap_or(self.draw_section_text.color);

        let depth_count = open.session.depth();
        let mut prev_parent_row_rect: Option<Rect> = None;

        for depth in 0..depth_count {
            let Some(entries) = open.session.entries_at_depth(depth) else {
                break;
            };
            let highlighted = open.session.highlighted_at_depth(depth);
            let open_child_parent_idx = open
                .session
                .levels()
                .get(depth + 1)
                .and_then(|l| l.parent_index);

            let mut max_row_w = 0.0f64;
            let mut total_rows_h = 0.0f64;
            for entry in entries {
                total_rows_h += entry.row_height_px(CTX_MD);
                match entry {
                    ContextMenuEntry::Command {
                        label, shortcut, ..
                    } => {
                        let lw = self
                            .draw_item_text
                            .prepare_single_line_run(cx, label)
                            .map(|r| r.width_in_lpxs as f64)
                            .unwrap_or_else(|| {
                                label.chars().count() as f64 * CTX_MD.item_font_px as f64 * 0.58
                            });
                        let sw = if shortcut.is_empty() {
                            0.0
                        } else {
                            item_gap
                                + self
                                    .draw_shortcut_text
                                    .prepare_single_line_run(cx, shortcut)
                                    .map(|r| r.width_in_lpxs as f64)
                                    .unwrap_or_else(|| {
                                        shortcut.chars().count() as f64
                                            * CTX_MD.shortcut_font_px as f64
                                            * 0.62
                                    })
                        };
                        max_row_w = max_row_w.max(lw + sw + 2.0 * item_pad_x + 4.0);
                    }
                    ContextMenuEntry::Submenu { label, .. } => {
                        let lw = self
                            .draw_item_text
                            .prepare_single_line_run(cx, label)
                            .map(|r| r.width_in_lpxs as f64)
                            .unwrap_or_else(|| {
                                label.chars().count() as f64 * CTX_MD.item_font_px as f64 * 0.58
                            });
                        max_row_w =
                            max_row_w.max(lw + item_gap + chevron_w + 2.0 * item_pad_x + 4.0);
                    }
                    ContextMenuEntry::Label(text) => {
                        let lw = self
                            .draw_section_text
                            .prepare_single_line_run(cx, text)
                            .map(|r| r.width_in_lpxs as f64)
                            .unwrap_or_else(|| {
                                text.chars().count() as f64 * CTX_MD.shortcut_font_px as f64 * 0.58
                            });
                        max_row_w = max_row_w.max(lw + 2.0 * item_pad_x + 4.0);
                    }
                    ContextMenuEntry::Separator => {}
                }
            }

            let content_w = (max_row_w + 2.0 * pad)
                .ceil()
                .clamp(CTX_MD.min_width_px as f64, CTX_MD.max_width_px as f64);
            let content_h = (total_rows_h + 2.0 * pad).ceil();

            let (level_anchor, placement, gap) = if depth == 0 {
                (
                    root_anchor,
                    Placement::BOTTOM_START,
                    if open.is_point_anchor { 2.0 } else { 4.0 },
                )
            } else {
                let parent_r = prev_parent_row_rect.unwrap_or(root_anchor);
                // Shift submenu anchor up by `pad` (`-4px` alignOffset) so the submenu's
                // first row aligns cleanly with its parent trigger row.
                let aligned_anchor = Rect {
                    pos: dvec2(parent_r.pos.x, parent_r.pos.y - pad),
                    size: dvec2(parent_r.size.x, parent_r.size.y + 2.0 * pad),
                };
                (
                    aligned_anchor,
                    Placement::new(Side::Right, PlaceAlign::Start),
                    2.0,
                )
            };

            let placed = place_anchored_overlay(
                level_anchor,
                dvec2(content_w, content_h),
                pass_size,
                margin,
                gap,
                placement,
                false,
            );
            let visual_rect = Rect {
                pos: dvec2(placed.rect.pos.x, placed.rect.pos.y + slide_y),
                size: placed.rect.size,
            };

            self.draw_menu_surface.radius = CTX_MD.radius_px as f32;
            self.draw_menu_surface.open_t = open_t;
            self.draw_menu_surface.draw_abs(cx, visual_rect);

            let inner_rect = Rect {
                pos: dvec2(placed.rect.pos.x + pad, placed.rect.pos.y + pad),
                size: dvec2(
                    (placed.rect.size.x - 2.0 * pad).max(1.0),
                    (placed.rect.size.y - 2.0 * pad).max(1.0),
                ),
            };
            let visual_inner = Rect {
                pos: dvec2(inner_rect.pos.x, inner_rect.pos.y + slide_y),
                size: inner_rect.size,
            };

            cx.begin_turtle(
                Walk::fixed(visual_rect.size.x, visual_rect.size.y).with_abs_pos(visual_rect.pos),
                Layout {
                    clip_x: true,
                    clip_y: true,
                    ..Layout::default()
                },
            );

            let mut cur_y = inner_rect.pos.y;
            let mut rows = Vec::with_capacity(entries.len());
            let mut next_parent_rect = None;

            for (idx, entry) in entries.iter().enumerate() {
                let row_h = entry.row_height_px(CTX_MD);
                let logical_row = Rect {
                    pos: dvec2(inner_rect.pos.x, cur_y),
                    size: dvec2(inner_rect.size.x, row_h),
                };
                cur_y += row_h;

                let clipped = intersect_rect(logical_row, inner_rect);
                rows.push(clipped);
                if open_child_parent_idx == Some(idx) {
                    next_parent_rect = Some(Rect {
                        pos: dvec2(placed.rect.pos.x, logical_row.pos.y),
                        size: dvec2(placed.rect.size.x, row_h),
                    });
                }
                if clipped.is_none() {
                    continue;
                }

                let visual_row = Rect {
                    pos: dvec2(visual_inner.pos.x, logical_row.pos.y + slide_y),
                    size: dvec2(visual_inner.size.x, row_h),
                };

                match entry {
                    ContextMenuEntry::Separator => {
                        // `-mx-1 my-1 h-px bg-border` bleeds across the `4px` popup padding up to the `1px` border.
                        let sep_rect = Rect {
                            pos: dvec2(visual_rect.pos.x + 1.0, visual_row.pos.y),
                            size: dvec2((visual_rect.size.x - 2.0).max(1.0), row_h),
                        };
                        self.draw_context_item.open_t = open_t;
                        self.draw_context_item.is_separator = 1.0;
                        self.draw_context_item.highlighted = 0.0;
                        self.draw_context_item.submenu_open = 0.0;
                        self.draw_context_item.has_submenu = 0.0;
                        self.draw_context_item.destructive = 0.0;
                        self.draw_context_item.disabled = 0.0;
                        self.draw_context_item.draw_abs(cx, sep_rect);
                    }
                    ContextMenuEntry::Label(text) => {
                        self.draw_section_text.color = Vec4f {
                            w: base_section.w * open_t,
                            ..base_section
                        };
                        let text_w = (visual_row.size.x - 2.0 * item_pad_x).max(1.0);
                        let laid = self.draw_section_text.layout(
                            cx.cx.cx,
                            0.0,
                            0.0,
                            Some((text_w as f32) / self.draw_section_text.font_scale.max(0.0001)),
                            false,
                            Align::default(),
                            text,
                        );
                        let th =
                            (laid.size_in_lpxs.height * self.draw_section_text.font_scale) as f64;
                        let y_off = ((visual_row.size.y - th) * 0.5).max(0.0);
                        cx.begin_turtle(
                            Walk::fixed(text_w, visual_row.size.y).with_abs_pos(dvec2(
                                visual_row.pos.x + item_pad_x,
                                visual_row.pos.y,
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
                        self.draw_section_text
                            .draw_walk_laidout(cx, Walk::fit(), &laid);
                        cx.end_turtle();
                    }
                    ContextMenuEntry::Command {
                        label,
                        shortcut,
                        enabled,
                        destructive,
                        ..
                    } => {
                        self.draw_context_item.open_t = open_t;
                        self.draw_context_item.is_separator = 0.0;
                        self.draw_context_item.highlighted = if *enabled && highlighted == Some(idx)
                        {
                            1.0
                        } else {
                            0.0
                        };
                        self.draw_context_item.submenu_open = 0.0;
                        self.draw_context_item.has_submenu = 0.0;
                        self.draw_context_item.destructive = if *destructive { 1.0 } else { 0.0 };
                        self.draw_context_item.disabled = if *enabled { 0.0 } else { 1.0 };
                        self.draw_context_item.draw_abs(cx, visual_row);

                        let alpha = (if *enabled { 1.0 } else { 0.5 }) * open_t;
                        let mut shortcut_reserve = 0.0f64;
                        if !shortcut.is_empty() {
                            self.draw_shortcut_text.color = Vec4f {
                                w: base_shortcut.w * alpha,
                                ..base_shortcut
                            };
                            let slaid = self.draw_shortcut_text.layout(
                                cx.cx.cx,
                                0.0,
                                0.0,
                                None,
                                false,
                                Align::default(),
                                shortcut,
                            );
                            let sw = (slaid.size_in_lpxs.width * self.draw_shortcut_text.font_scale)
                                as f64;
                            let sh = (slaid.size_in_lpxs.height
                                * self.draw_shortcut_text.font_scale)
                                as f64;
                            shortcut_reserve = sw + item_gap;
                            let sy_off = ((visual_row.size.y - sh) * 0.5).max(0.0);
                            cx.begin_turtle(
                                Walk::fixed(sw + 2.0, visual_row.size.y).with_abs_pos(dvec2(
                                    (visual_row.pos.x + visual_row.size.x - item_pad_x - sw)
                                        .max(visual_row.pos.x + item_pad_x),
                                    visual_row.pos.y,
                                )),
                                Layout {
                                    padding: Inset {
                                        top: sy_off,
                                        ..Inset::default()
                                    },
                                    clip_x: true,
                                    clip_y: true,
                                    ..Layout::default()
                                },
                            );
                            self.draw_shortcut_text
                                .draw_walk_laidout(cx, Walk::fit(), &slaid);
                            cx.end_turtle();
                        }

                        let label_w =
                            (visual_row.size.x - 2.0 * item_pad_x - shortcut_reserve).max(1.0);
                        let dt = if *destructive {
                            self.draw_danger_item_text.color = Vec4f {
                                w: base_danger.w * alpha,
                                ..base_danger
                            };
                            &mut self.draw_danger_item_text
                        } else {
                            self.draw_item_text.color = Vec4f {
                                w: base_ink.w * alpha,
                                ..base_ink
                            };
                            &mut self.draw_item_text
                        };
                        let laid = dt.layout(
                            cx.cx.cx,
                            0.0,
                            0.0,
                            Some((label_w as f32) / dt.font_scale.max(0.0001)),
                            false,
                            Align::default(),
                            label,
                        );
                        let th = (laid.size_in_lpxs.height * dt.font_scale) as f64;
                        let y_off = ((visual_row.size.y - th) * 0.5).max(0.0);
                        cx.begin_turtle(
                            Walk::fixed(label_w, visual_row.size.y).with_abs_pos(dvec2(
                                visual_row.pos.x + item_pad_x,
                                visual_row.pos.y,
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
                        dt.draw_walk_laidout(cx, Walk::fit(), &laid);
                        cx.end_turtle();
                    }
                    ContextMenuEntry::Submenu {
                        label,
                        enabled,
                        children,
                        ..
                    } => {
                        let is_enabled = *enabled && !children.is_empty();
                        let sub_open = open_child_parent_idx == Some(idx);
                        self.draw_context_item.open_t = open_t;
                        self.draw_context_item.is_separator = 0.0;
                        self.draw_context_item.highlighted =
                            if is_enabled && highlighted == Some(idx) {
                                1.0
                            } else {
                                0.0
                            };
                        self.draw_context_item.submenu_open = if sub_open { 1.0 } else { 0.0 };
                        self.draw_context_item.has_submenu = 1.0;
                        self.draw_context_item.destructive = 0.0;
                        self.draw_context_item.disabled = if is_enabled { 0.0 } else { 1.0 };
                        self.draw_context_item.draw_abs(cx, visual_row);

                        let alpha = (if is_enabled { 1.0 } else { 0.5 }) * open_t;
                        self.draw_item_text.color = Vec4f {
                            w: base_ink.w * alpha,
                            ..base_ink
                        };
                        let label_w = (visual_row.size.x - 2.0 * item_pad_x - chevron_w).max(1.0);
                        let laid = self.draw_item_text.layout(
                            cx.cx.cx,
                            0.0,
                            0.0,
                            Some((label_w as f32) / self.draw_item_text.font_scale.max(0.0001)),
                            false,
                            Align::default(),
                            label,
                        );
                        let th = (laid.size_in_lpxs.height * self.draw_item_text.font_scale) as f64;
                        let y_off = ((visual_row.size.y - th) * 0.5).max(0.0);
                        cx.begin_turtle(
                            Walk::fixed(label_w, visual_row.size.y).with_abs_pos(dvec2(
                                visual_row.pos.x + item_pad_x,
                                visual_row.pos.y,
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
                }
            }

            cx.end_turtle();

            self.drawn_context_levels.push(DrawnContextLevel {
                depth,
                rect: placed.rect,
                inner_rect,
                rows,
                entries: entries.to_vec(),
                highlighted,
            });
            prev_parent_row_rect = next_parent_rect;
        }

        self.draw_item_text.color = base_ink;
        self.draw_danger_item_text.color = base_danger;
        self.draw_shortcut_text.color = base_shortcut;
        self.draw_section_text.color = base_section;
        self.draw_menu_surface.radius = SELECT_MD.popup_radius_px as f32;
    }
}

impl KitHostRef {
    pub fn is_active_host(&self) -> bool {
        self.borrow().is_some_and(|h| h.is_active_host())
    }

    pub fn has_open_menu(&self, cx: &Cx) -> bool {
        self.borrow().is_some_and(|h| h.has_open_menu(cx))
    }

    pub fn has_open_context_menu(&self, cx: &Cx) -> bool {
        self.borrow().is_some_and(|h| h.has_open_context_menu(cx))
    }

    pub fn open_menu_rect(&self) -> Option<Rect> {
        self.borrow().and_then(|h| h.open_menu_rect())
    }

    pub fn open_menu_row_rect(&self, index: usize) -> Option<Rect> {
        self.borrow().and_then(|h| h.open_menu_row_rect(index))
    }

    pub fn context_menu_depth(&self) -> usize {
        self.borrow().map_or(0, |h| h.context_menu_depth())
    }

    pub fn context_menu_level_rect(&self, depth: usize) -> Option<Rect> {
        self.borrow().and_then(|h| h.context_menu_level_rect(depth))
    }

    pub fn context_menu_row_rect(&self, depth: usize, index: usize) -> Option<Rect> {
        self.borrow()
            .and_then(|h| h.context_menu_row_rect(depth, index))
    }

    pub fn active_tooltip(&self) -> Option<(String, Rect, TooltipPlacement)> {
        self.borrow()
            .and_then(|h| h.active_tooltip().map(|(t, r, p)| (t.to_owned(), r, p)))
    }

    #[cfg(feature = "forms")]
    pub fn open_combo_rect(&self) -> Option<Rect> {
        self.borrow().and_then(|h| h.open_combo_rect())
    }

    #[cfg(feature = "forms")]
    pub fn open_combo_row_rect(&self, index: usize) -> Option<Rect> {
        self.borrow().and_then(|h| h.open_combo_row_rect(index))
    }

    #[cfg(feature = "forms")]
    pub fn open_combo_mounted_row_count(&self) -> usize {
        self.borrow()
            .map_or(0, |h| h.open_combo_mounted_row_count())
    }

    #[cfg(feature = "forms")]
    pub fn open_combo_retry_rect(&self) -> Option<Rect> {
        self.borrow().and_then(|h| h.open_combo_retry_rect())
    }
}

#[cfg(feature = "forms")]
impl KitHost {
    fn combo_row_at_point(&self, abs: DVec2) -> Option<usize> {
        let drawn = self.drawn_combo.as_ref()?;
        if !drawn.inner_rect.contains(abs) {
            return None;
        }
        drawn
            .window_rows
            .iter()
            .find_map(|&(idx, slot)| slot.is_some_and(|r| r.contains(abs)).then_some(idx))
    }

    fn handle_combo_menu_event(&mut self, cx: &mut Cx, pass_id: Option<DrawPassId>, event: &Event) {
        let Some(owner_uid) = ensure_bus(cx)
            .state_mut(pass_id)
            .open_combo_menu
            .as_ref()
            .map(|m| m.owner_uid)
        else {
            return;
        };

        let (owner_composing, owner_dragging_text) = {
            let w = cx.widget_tree().widget(owner_uid);
            let res = if let Some(cb) = w.borrow::<crate::components::combo_box::KitComboBox>() {
                (cb.is_composing(), cb.is_dragging_text())
            } else {
                (false, false)
            };
            res
        };

        if let Event::Scroll(se) = event {
            if let Some(drawn) = &self.drawn_combo {
                if drawn.rect.contains(se.abs) && drawn.max_scroll_y > 0.0 {
                    let mut updated_scroll = None;
                    {
                        let st = ensure_bus(cx).state_mut(pass_id);
                        if let Some(open) = st.open_combo_menu.as_mut() {
                            let next_y =
                                (open.scroll_y + se.scroll.y).clamp(0.0, drawn.max_scroll_y);
                            if (next_y - open.scroll_y).abs() > 0.01 {
                                open.scroll_y = next_y;
                                updated_scroll = Some(next_y);
                            }
                            se.handled_y.set(true);
                        }
                    }
                    if let Some(sy) = updated_scroll {
                        let w = cx.widget_tree().widget(owner_uid);
                        if let Some(mut cb) =
                            w.borrow_mut::<crate::components::combo_box::KitComboBox>()
                        {
                            cb.set_scroll_y_from_host(sy);
                        };
                        self.redraw_layers(cx);
                    }
                    return;
                }
            }
        }

        if let Event::KeyDown(key) = event {
            match key.key_code {
                KeyCode::Escape if !key.is_repeat => {
                    ensure_bus(cx).state_mut(pass_id).escape_consumed_by_menu = true;
                    let w = cx.widget_tree().widget(owner_uid);
                    let decision = w
                        .borrow_mut::<crate::components::combo_box::KitComboBox>()
                        .map_or(ComboBoxEscapeDecision::ClosePopup, |mut cb| {
                            cb.on_host_escape(cx)
                        });
                    if decision == ComboBoxEscapeDecision::ClosePopup {
                        let _ = crate::makepad_widgets::overlay_place::claim_escape(cx);
                        ensure_bus(cx).state_mut(pass_id).menu_closed_on_keydown_for =
                            Some(owner_uid);
                        Self::close_combo_menu_in_pass(cx, pass_id, Some(owner_uid), false);
                        self.swallow_pointer_until_up = false;
                        self.pressed_combo_retry = false;
                        self.release_menu_lock(cx);
                        self.redraw_layers(cx);
                    }
                    return;
                }
                KeyCode::Tab => {
                    ensure_bus(cx).state_mut(pass_id).menu_closed_on_keydown_for = Some(owner_uid);
                    Self::close_combo_menu_in_pass(cx, pass_id, Some(owner_uid), true);
                    self.swallow_pointer_until_up = false;
                    self.pressed_combo_retry = false;
                    self.release_menu_lock(cx);
                    self.redraw_layers(cx);
                    return;
                }
                KeyCode::ArrowDown | KeyCode::ArrowUp | KeyCode::Home | KeyCode::End
                    if !owner_composing =>
                {
                    let viewport_h = self
                        .drawn_combo
                        .as_ref()
                        .map_or(0.0, |m| m.inner_rect.size.y);
                    let max_scroll = self
                        .drawn_combo
                        .as_ref()
                        .map_or(f64::INFINITY, |m| m.max_scroll_y);
                    let w = cx.widget_tree().widget(owner_uid);
                    let stepped = if let Some(mut cb) =
                        w.borrow_mut::<crate::components::combo_box::KitComboBox>()
                    {
                        let idx = match key.key_code {
                            KeyCode::Home => cb.jump_highlight_boundary_from_host(cx, false),
                            KeyCode::End => cb.jump_highlight_boundary_from_host(cx, true),
                            KeyCode::ArrowDown => cb.step_highlight_from_host(cx, 1),
                            _ => cb.step_highlight_from_host(cx, -1),
                        };
                        Some((idx, cb.highlighted_id().map(str::to_owned)))
                    } else {
                        None
                    };
                    if let Some((next_idx, next_hi)) = stepped {
                        let mut changed = false;
                        let mut new_scroll = None;
                        {
                            let st = ensure_bus(cx).state_mut(pass_id);
                            if let Some(open) = st.open_combo_menu.as_mut() {
                                let ns = if let Some(idx) = next_idx {
                                    scroll_row_into_view(
                                        open.scroll_y,
                                        idx,
                                        COMBO_MD.item_height_px as f64,
                                        viewport_h,
                                    )
                                    .clamp(0.0, max_scroll)
                                } else {
                                    open.scroll_y
                                };
                                changed = open.highlighted_id != next_hi
                                    || (ns - open.scroll_y).abs() > 0.01;
                                open.highlighted_id = next_hi;
                                open.scroll_y = ns;
                                new_scroll = Some(ns);
                            }
                        }
                        if let Some(sy) = new_scroll {
                            if let Some(mut cb) =
                                w.borrow_mut::<crate::components::combo_box::KitComboBox>()
                            {
                                cb.set_scroll_y_from_host(sy);
                            };
                        }
                        if changed {
                            self.redraw_layers(cx);
                        }
                    }
                    return;
                }
                KeyCode::ReturnKey | KeyCode::NumpadEnter if !key.is_repeat => {
                    if owner_composing {
                        return;
                    }
                    let retryable_err = ensure_bus(cx)
                        .state_mut(pass_id)
                        .open_combo_menu
                        .as_ref()
                        .is_some_and(|m| {
                            m.options.is_empty()
                                && matches!(
                                    m.load_state,
                                    ComboBoxLoadState::Error {
                                        retryable: true,
                                        ..
                                    }
                                )
                        });
                    let w = cx.widget_tree().widget(owner_uid);
                    if retryable_err {
                        let retried = w
                            .borrow_mut::<crate::components::combo_box::KitComboBox>()
                            .is_some_and(|mut cb| cb.request_retry_from_host(cx));
                        if retried {
                            self.redraw_layers(cx);
                        }
                        return;
                    }
                    let committed = w
                        .borrow_mut::<crate::components::combo_box::KitComboBox>()
                        .is_some_and(|mut cb| cb.commit_highlighted_from_host(cx));
                    if committed {
                        ensure_bus(cx).state_mut(pass_id).menu_closed_on_keydown_for =
                            Some(owner_uid);
                        Self::close_combo_menu_in_pass(cx, pass_id, Some(owner_uid), false);
                        self.pressed_combo_retry = false;
                        self.release_menu_lock(cx);
                        self.redraw_layers(cx);
                    }
                    return;
                }
                _ => {}
            }
        }

        // Let pointer presses, drags, and clicks inside the combobox's own input/clear/chevron
        // chrome pass straight through `KitComboBox` while keeping the popup open or toggling it.
        let pointer_abs = match event {
            Event::MouseDown(me) => Some(me.abs),
            Event::MouseMove(mm) => Some(mm.abs),
            Event::MouseUp(mu) => Some(mu.abs),
            Event::TouchUpdate(tu) => tu.touches.first().map(|t| t.abs),
            _ => None,
        };
        if let Some(abs) = pointer_abs {
            let popup_contains = self
                .drawn_combo
                .as_ref()
                .is_some_and(|m| m.rect.contains(abs));
            let anchor_info = ensure_bus(cx)
                .state_mut(pass_id)
                .open_combo_menu
                .as_ref()
                .map(|m| (m.anchor_area, m.anchor_rect));
            let anchor_rect = anchor_info
                .map(|(area, fallback)| Self::resolved_area_rect(cx, area).unwrap_or(fallback))
                .unwrap_or_default();
            if !popup_contains && (anchor_rect.contains(abs) || owner_dragging_text) {
                self.release_menu_lock(cx);
                self.anchor_sync_next_frame = cx.new_next_frame();
                return;
            }
        }

        if let Event::MouseMove(mm) = event {
            let retry_hit = self
                .drawn_combo
                .as_ref()
                .and_then(|m| m.retry_rect)
                .is_some_and(|r| r.contains(mm.abs));
            let mut changed = retry_hit != self.combo_retry_hovered;
            self.combo_retry_hovered = retry_hit;
            if let Some(idx) = self.combo_row_at_point(mm.abs) {
                let w = cx.widget_tree().widget(owner_uid);
                let hi_update = if let Some(mut cb) =
                    w.borrow_mut::<crate::components::combo_box::KitComboBox>()
                {
                    let did = cb.set_highlighted_index_from_host(cx, idx);
                    did.then(|| cb.highlighted_id().map(str::to_owned))
                } else {
                    None
                };
                if let Some(next_hi) = hi_update {
                    if let Some(open) = ensure_bus(cx).state_mut(pass_id).open_combo_menu.as_mut() {
                        open.highlighted_id = next_hi;
                    }
                    changed = true;
                }
            }
            if changed {
                self.redraw_layers(cx);
            }
        }

        let backdrop_area = self.draw_menu_backdrop.area();
        if !backdrop_area.is_valid(cx) {
            return;
        }
        self.ensure_menu_lock(cx);

        match event.hits_with_sweep_area(cx, backdrop_area, backdrop_area) {
            Hit::FingerDown(fe) if fe.is_primary_hit() => {
                let popup_contains = self
                    .drawn_combo
                    .as_ref()
                    .is_some_and(|m| m.rect.contains(fe.abs));
                if !popup_contains {
                    self.pressed_combo_retry = false;
                    self.swallow_pointer_until_up = true;
                    Self::close_combo_menu_in_pass(cx, pass_id, Some(owner_uid), true);
                    self.redraw_layers(cx);
                    return;
                }
                let on_retry = self
                    .drawn_combo
                    .as_ref()
                    .and_then(|m| m.retry_rect)
                    .is_some_and(|r| r.contains(fe.abs));
                if on_retry {
                    self.pressed_combo_retry = true;
                    return;
                }
                self.pressed_combo_retry = false;
                if let Some(idx) = self.combo_row_at_point(fe.abs) {
                    let w = cx.widget_tree().widget(owner_uid);
                    let next_hi = if let Some(mut cb) =
                        w.borrow_mut::<crate::components::combo_box::KitComboBox>()
                    {
                        cb.begin_pointer_press_from_host(cx, idx)
                            .then(|| cb.highlighted_id().map(str::to_owned))
                    } else {
                        None
                    };
                    if let Some(hi) = next_hi {
                        if let Some(open) =
                            ensure_bus(cx).state_mut(pass_id).open_combo_menu.as_mut()
                        {
                            open.highlighted_id = hi;
                        }
                        self.redraw_layers(cx);
                    }
                } else {
                    let w = cx.widget_tree().widget(owner_uid);
                    if let Some(mut cb) =
                        w.borrow_mut::<crate::components::combo_box::KitComboBox>()
                    {
                        cb.state_cancel_press_from_host();
                    };
                }
            }
            Hit::FingerMove(fe) => {
                if let Some(idx) = self.combo_row_at_point(fe.abs) {
                    let w = cx.widget_tree().widget(owner_uid);
                    let next_hi = if let Some(mut cb) =
                        w.borrow_mut::<crate::components::combo_box::KitComboBox>()
                    {
                        cb.set_highlighted_index_from_host(cx, idx)
                            .then(|| cb.highlighted_id().map(str::to_owned))
                    } else {
                        None
                    };
                    if let Some(hi) = next_hi {
                        if let Some(open) =
                            ensure_bus(cx).state_mut(pass_id).open_combo_menu.as_mut()
                        {
                            open.highlighted_id = hi;
                        }
                        self.redraw_layers(cx);
                    }
                }
            }
            Hit::FingerUp(fe) if fe.is_primary_hit() && !fe.cancelled => {
                if std::mem::take(&mut self.pressed_combo_retry) {
                    let on_retry = self
                        .drawn_combo
                        .as_ref()
                        .and_then(|m| m.retry_rect)
                        .is_some_and(|r| r.contains(fe.abs));
                    if on_retry {
                        let w = cx.widget_tree().widget(owner_uid);
                        let retried = w
                            .borrow_mut::<crate::components::combo_box::KitComboBox>()
                            .is_some_and(|mut cb| cb.request_retry_from_host(cx));
                        if retried {
                            self.redraw_layers(cx);
                        }
                    }
                    return;
                }
                let released_row = self.combo_row_at_point(fe.abs);
                let w = cx.widget_tree().widget(owner_uid);
                let outcome = w
                    .borrow_mut::<crate::components::combo_box::KitComboBox>()
                    .map_or(ComboBoxReleaseOutcome::NoActivePress, |mut cb| {
                        cb.complete_pointer_release_from_host(cx, released_row)
                    });
                if matches!(outcome, ComboBoxReleaseOutcome::Selected(_)) {
                    Self::close_combo_menu_in_pass(cx, pass_id, Some(owner_uid), false);
                    self.release_menu_lock(cx);
                    self.redraw_layers(cx);
                } else if matches!(
                    outcome,
                    ComboBoxReleaseOutcome::CancelledRowChanged
                        | ComboBoxReleaseOutcome::CancelledOutside
                ) {
                    self.redraw_layers(cx);
                }
            }
            _ => {}
        }
    }

    fn draw_combo_menu_popup(
        &mut self,
        cx: &mut Cx2d,
        pass_id: Option<DrawPassId>,
        pass_size: DVec2,
        mut open: ComboBoxMenuRequest,
    ) {
        self.draw_menu_backdrop
            .draw_walk(cx, Walk::fill().with_abs_pos(dvec2(0.0, 0.0)));

        let pad = COMBO_MD.popup_padding_px as f64;
        let item_h = COMBO_MD.item_height_px as f64;
        let status_h = COMBO_MD.status_row_height_px as f64;
        let item_pad_l = SELECT_MD.item_pad_left_px as f64;
        let item_pad_r = SELECT_MD.item_pad_right_px as f64;
        let font_px = COMBO_MD.font_px as f64;

        let anchor = if let Some(live_rect) = Self::resolved_area_rect(cx.cx, open.anchor_area) {
            if let Some(cur) = ensure_bus(cx.cx)
                .state_mut(pass_id)
                .open_combo_menu
                .as_mut()
            {
                cur.anchor_rect = live_rect;
            }
            live_rect
        } else {
            if !open.anchor_area.is_empty() {
                self.anchor_sync_next_frame = cx.new_next_frame();
            }
            open.anchor_rect
        };

        let anim_key = (open.owner_uid, 2u64);
        if self.menu_anim_key != Some(anim_key) {
            self.menu_anim_key = Some(anim_key);
            self.menu_anim_start = None;
            self.menu_anim_t = 0.50;
            self.menu_anim_next_frame = cx.new_next_frame();
        }
        let open_t = self.menu_anim_t.clamp(0.0, 1.0);
        let slide_y = (1.0 - open_t) as f64 * -2.0;

        let (banner_info, show_retry): (Option<(String, bool, f64)>, bool) = match &open.load_state
        {
            ComboBoxLoadState::Idle => {
                if open.options.is_empty() {
                    (Some((open.empty_text.clone(), false, status_h)), false)
                } else {
                    (None, false)
                }
            }
            ComboBoxLoadState::Loading {
                retain_stale_options,
            } => {
                let h = if *retain_stale_options && !open.options.is_empty() {
                    24.0
                } else {
                    status_h
                };
                (Some((open.loading_text.clone(), false, h)), false)
            }
            ComboBoxLoadState::Error { message, retryable } => {
                (Some((message.clone(), true, status_h)), *retryable)
            }
        };

        let mut max_text_w = 0.0f64;
        if open.options.len() <= makepad_kit_model::ComboBoxVirtualWindow::THRESHOLD {
            for opt in &open.options {
                let w = self
                    .draw_item_text
                    .prepare_single_line_run(cx, &opt.label)
                    .map(|r| r.width_in_lpxs as f64)
                    .unwrap_or_else(|| opt.label.chars().count() as f64 * font_px * 0.58);
                max_text_w = max_text_w.max(w);
            }
        } else {
            // For virtualized long option lists (e.g. 10,000 rows), avoid shaping 10,000 lines per frame:
            // sample the head 16 options plus the longest-character-count option for stable popup width!
            for opt in open.options.iter().take(16) {
                let w = self
                    .draw_item_text
                    .prepare_single_line_run(cx, &opt.label)
                    .map(|r| r.width_in_lpxs as f64)
                    .unwrap_or_else(|| opt.label.chars().count() as f64 * font_px * 0.58);
                max_text_w = max_text_w.max(w);
            }
            if let Some(longest) = open.options.iter().max_by_key(|o| o.label.len()) {
                let w = self
                    .draw_item_text
                    .prepare_single_line_run(cx, &longest.label)
                    .map(|r| r.width_in_lpxs as f64)
                    .unwrap_or_else(|| longest.label.chars().count() as f64 * font_px * 0.58);
                max_text_w = max_text_w.max(w);
            }
        }
        if let Some((ref btxt, _, _)) = banner_info {
            let bw = btxt.chars().count() as f64 * font_px * 0.56;
            max_text_w = max_text_w.max(bw);
        }

        let content_w = (max_text_w + item_pad_l + item_pad_r + 2.0 * pad + 4.0)
            .max(anchor.size.x)
            .max(160.0);
        let banner_h = banner_info.as_ref().map_or(0.0, |(_, _, h)| *h);
        let retry_h = if show_retry { item_h } else { 0.0 };
        let total_rows_h = (open.options.len() as f64) * item_h;
        let max_list_h = COMBO_MD.popup_max_height_px as f64;
        let visible_rows_h = total_rows_h.min(max_list_h);
        let content_h = (2.0 * pad + banner_h + retry_h + visible_rows_h).max(2.0 * pad + 28.0);

        let bounds = Rect {
            pos: dvec2(6.0, 6.0),
            size: dvec2((pass_size.x - 12.0).max(1.0), (pass_size.y - 12.0).max(1.0)),
        };
        let placed = place_overlay(&PlaceRequest {
            anchor,
            size: dvec2(content_w, content_h),
            bounds,
            gap: COMBO_MD.popup_side_offset_px as f64,
            placement: Placement::BOTTOM_START,
            match_anchor_width: true,
        });
        let visual_rect = Rect {
            pos: dvec2(placed.rect.pos.x, placed.rect.pos.y + slide_y),
            size: placed.rect.size,
        };

        self.draw_menu_surface.radius = COMBO_MD.popup_radius_px as f32;
        self.draw_menu_surface.open_t = open_t;
        self.draw_menu_surface.draw_abs(cx, visual_rect);

        let full_inner = Rect {
            pos: dvec2(placed.rect.pos.x + pad, placed.rect.pos.y + pad),
            size: dvec2(
                (placed.rect.size.x - 2.0 * pad).max(1.0),
                (placed.rect.size.y - 2.0 * pad).max(1.0),
            ),
        };

        let base_ink = self.base_item_ink.unwrap_or(self.draw_item_text.color);
        let base_danger = self
            .base_danger_ink
            .unwrap_or(self.draw_danger_item_text.color);
        let base_muted = self
            .base_shortcut_ink
            .unwrap_or(self.draw_shortcut_text.color);

        let mut header_offset_y = 0.0;
        let mut status_text_out = None;
        let mut status_rect_out = None;
        let mut retry_rect_out = None;

        if let Some((msg, is_err, bh)) = banner_info {
            let srect = Rect {
                pos: dvec2(full_inner.pos.x, full_inner.pos.y),
                size: dvec2(full_inner.size.x, bh.min(full_inner.size.y)),
            };
            let vsrect = Rect {
                pos: dvec2(srect.pos.x, srect.pos.y + slide_y),
                size: srect.size,
            };
            let dt = if is_err {
                self.draw_danger_item_text.color = Vec4f {
                    w: base_danger.w * open_t,
                    ..base_danger
                };
                &mut self.draw_danger_item_text
            } else {
                self.draw_item_text.color = Vec4f {
                    w: base_muted.w * open_t,
                    ..base_muted
                };
                &mut self.draw_item_text
            };
            let text_max_w = (vsrect.size.x - 16.0).max(1.0);
            let laid = dt.layout(
                cx.cx.cx,
                0.0,
                0.0,
                Some((text_max_w as f32) / dt.font_scale.max(0.0001)),
                false,
                Align::default(),
                &msg,
            );
            let tw = (laid.size_in_lpxs.width * dt.font_scale) as f64;
            let th = (laid.size_in_lpxs.height * dt.font_scale) as f64;
            let center_x = if open.options.is_empty() {
                ((vsrect.size.x - tw) * 0.5).max(8.0)
            } else {
                item_pad_l
            };
            let top_y = ((vsrect.size.y - th) * 0.5).max(0.0);
            cx.begin_turtle(
                Walk::fixed(vsrect.size.x, vsrect.size.y).with_abs_pos(vsrect.pos),
                Layout {
                    padding: Inset {
                        left: center_x,
                        top: top_y,
                        ..Inset::default()
                    },
                    clip_x: true,
                    clip_y: true,
                    ..Layout::default()
                },
            );
            dt.draw_walk_laidout(cx, Walk::fit(), &laid);
            cx.end_turtle();

            header_offset_y += srect.size.y;
            status_text_out = Some((msg, is_err));
            status_rect_out = Some(srect);
        }

        if show_retry {
            let rrect = Rect {
                pos: dvec2(full_inner.pos.x, full_inner.pos.y + header_offset_y),
                size: dvec2(full_inner.size.x, item_h),
            };
            let vrrect = Rect {
                pos: dvec2(rrect.pos.x, rrect.pos.y + slide_y),
                size: rrect.size,
            };
            self.draw_menu_item.open_t = open_t;
            self.draw_menu_item.highlighted = if self.combo_retry_hovered || open.options.is_empty()
            {
                1.0
            } else {
                0.0
            };
            self.draw_menu_item.selected = 0.0;
            self.draw_menu_item.disabled = 0.0;
            self.draw_menu_item.draw_abs(cx, vrrect);

            self.draw_item_text.color = Vec4f {
                w: base_ink.w * open_t,
                ..base_ink
            };
            let rlaid = self.draw_item_text.layout(
                cx.cx.cx,
                0.0,
                0.0,
                Some((vrrect.size.x as f32) / self.draw_item_text.font_scale.max(0.0001)),
                false,
                Align::default(),
                &open.retry_text,
            );
            let rtw = (rlaid.size_in_lpxs.width * self.draw_item_text.font_scale) as f64;
            let rth = (rlaid.size_in_lpxs.height * self.draw_item_text.font_scale) as f64;
            cx.begin_turtle(
                Walk::fixed(vrrect.size.x, vrrect.size.y).with_abs_pos(vrrect.pos),
                Layout {
                    padding: Inset {
                        left: ((vrrect.size.x - rtw) * 0.5).max(8.0),
                        top: ((vrrect.size.y - rth) * 0.5).max(0.0),
                        ..Inset::default()
                    },
                    clip_x: true,
                    clip_y: true,
                    ..Layout::default()
                },
            );
            self.draw_item_text
                .draw_walk_laidout(cx, Walk::fit(), &rlaid);
            cx.end_turtle();

            header_offset_y += item_h;
            retry_rect_out = Some(rrect);
        }

        let list_inner = Rect {
            pos: dvec2(full_inner.pos.x, full_inner.pos.y + header_offset_y),
            size: dvec2(
                full_inner.size.x,
                (full_inner.size.y - header_offset_y).max(0.0),
            ),
        };
        let visual_list_inner = Rect {
            pos: dvec2(list_inner.pos.x, list_inner.pos.y + slide_y),
            size: list_inner.size,
        };

        let hi_index = open
            .highlighted_id
            .as_deref()
            .and_then(|hid| open.options.iter().position(|o| o.id == hid && o.enabled));
        let max_scroll_y = (total_rows_h - list_inner.size.y).max(0.0);
        let clamped_scroll = if open.scroll_y == 0.0 {
            if let Some(hi) = hi_index {
                scroll_row_into_view(0.0, hi, item_h, list_inner.size.y).clamp(0.0, max_scroll_y)
            } else {
                0.0
            }
        } else {
            open.scroll_y.clamp(0.0, max_scroll_y)
        };
        open.scroll_y = clamped_scroll;
        if let Some(live_open) = ensure_bus(cx.cx)
            .state_mut(pass_id)
            .open_combo_menu
            .as_mut()
        {
            live_open.scroll_y = clamped_scroll;
        }

        let win = makepad_kit_model::ComboBoxVirtualWindow::compute(
            open.options.len(),
            clamped_scroll,
            item_h,
            list_inner.size.y,
            4,
        );
        let mut window_rows = Vec::with_capacity(win.mounted_count());
        if list_inner.size.y > 0.5 && !open.options.is_empty() {
            cx.begin_turtle(
                Walk::fixed(visual_list_inner.size.x, visual_list_inner.size.y)
                    .with_abs_pos(visual_list_inner.pos),
                Layout {
                    clip_x: true,
                    clip_y: true,
                    ..Layout::default()
                },
            );

            for i in win.start..win.end {
                let opt = &open.options[i];
                let row_y = list_inner.pos.y + i as f64 * item_h - clamped_scroll;
                let logical_row_rect = Rect {
                    pos: dvec2(list_inner.pos.x, row_y),
                    size: dvec2(list_inner.size.x, item_h),
                };
                let clipped_row = intersect_rect(logical_row_rect, list_inner);
                window_rows.push((i, clipped_row));
                if clipped_row.is_none() {
                    continue;
                }
                let raw_row_rect = Rect {
                    pos: dvec2(visual_list_inner.pos.x, row_y + slide_y),
                    size: dvec2(visual_list_inner.size.x, item_h),
                };

                let is_hi = opt.enabled && open.highlighted_id.as_deref() == Some(opt.id.as_str());
                let is_sel = open.selected_id.as_deref() == Some(opt.id.as_str());
                self.draw_menu_item.open_t = open_t;
                self.draw_menu_item.highlighted = if is_hi { 1.0 } else { 0.0 };
                self.draw_menu_item.selected = if is_sel { 1.0 } else { 0.0 };
                self.draw_menu_item.disabled = if opt.enabled { 0.0 } else { 1.0 };
                self.draw_menu_item.draw_abs(cx, raw_row_rect);

                let alpha_scale = (if opt.enabled { 1.0 } else { 0.5 }) * open_t;
                self.draw_item_text.color = Vec4f {
                    w: base_ink.w * alpha_scale,
                    ..base_ink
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
                    Walk::fixed(text_col_w, raw_row_rect.size.y)
                        .with_abs_pos(dvec2(raw_row_rect.pos.x + item_pad_l, raw_row_rect.pos.y)),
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

            cx.end_turtle();

            if max_scroll_y > 0.5 && visual_list_inner.size.y > 12.0 {
                self.draw_popup_scrollbar(
                    cx,
                    visual_list_inner,
                    total_rows_h,
                    clamped_scroll,
                    max_scroll_y,
                    open_t,
                );
            }
        }

        self.draw_item_text.color = base_ink;
        self.draw_danger_item_text.color = base_danger;
        self.draw_menu_surface.radius = SELECT_MD.popup_radius_px as f32;

        self.drawn_combo = Some(DrawnComboMenu {
            rect: placed.rect,
            inner_rect: list_inner,
            window_rows,
            options: open.options,
            selected_id: open.selected_id,
            highlighted_id: open.highlighted_id,
            status_text: status_text_out,
            status_rect: status_rect_out,
            retry_text: show_retry.then_some(open.retry_text),
            retry_rect: retry_rect_out,
            max_scroll_y,
        });
    }
}
