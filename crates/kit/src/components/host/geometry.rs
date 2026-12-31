//! Post-layout geometry, anchor tracking, focus restoration, and `sweep_lock` helpers
//! shared by `KitHost` and floating overlay/picker widgets.

#[cfg(feature = "overlays")]
use crate::makepad_widgets::overlay_place::{PlaceAlign, Side};
use crate::{
    components::text_input::KitTextInput,
    makepad_widgets::{
        overlay_place::{place_overlay, PlaceRequest, Placed, Placement},
        widget::WidgetWeakRef,
        *,
    },
    navigation,
};
#[cfg(feature = "overlays")]
use makepad_kit_model::{OverlayAlign, OverlayPlacement, OverlaySide};
use std::{cell::Cell, rc::Weak};

/// Saved focus target before opening an overlay (`KitDialog`, `KitPopover`, `KitContextMenu`,
/// `KitDatePicker`, `KitTimePicker`, `KitColorPicker`).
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
#[cfg(any(feature = "overlays", feature = "pickers"))]
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum AnchorTrackState {
    Live {
        unclipped: Rect,
        #[allow(dead_code)]
        clipped: Rect,
    },
    ClippedOut,
    PendingRedraw,
}

#[cfg(any(feature = "overlays", feature = "pickers"))]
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

pub(crate) fn intersect_rect(a: Rect, b: Rect) -> Option<Rect> {
    let x0 = a.pos.x.max(b.pos.x);
    let y0 = a.pos.y.max(b.pos.y);
    let x1 = (a.pos.x + a.size.x).min(b.pos.x + b.size.x);
    let y1 = (a.pos.y + a.size.y).min(b.pos.y + b.size.y);
    (x1 > x0 && y1 > y0).then(|| Rect {
        pos: dvec2(x0, y0),
        size: dvec2(x1 - x0, y1 - y0),
    })
}

pub(crate) fn scroll_row_into_view(
    scroll_y: f64,
    index: usize,
    item_h: f64,
    viewport_h: f64,
) -> f64 {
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
