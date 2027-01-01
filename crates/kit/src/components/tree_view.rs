//! Hierarchical tree view (`K-035 KitTreeView`, `features = ["data"]`)
//! aligned with `shadcn/ui` Base file-tree / sidebar-tree tokens.
//!
//! High-performance direct GPU-rendered virtualized tree:
//! - Separates `expanded_ids` from `selected_id`, flattens visible rows iteratively (cycle-safe
//!   up to `MAX_TREE_DEPTH`), and renders only the visible viewport + bounded overscan window
//!   directly via inline `DrawKitTreeRow` + `DrawSvg` + `DrawText` calls with zero child
//!   `WidgetRef` allocations and zero `cx.widget_tree_mark_dirty` global `WidgetTree` rebuilds.
//! - Uses O(1) mathematical row hit-testing with post-`Align` coordinate resolution and
//!   exposes per-row `Role::TreeItem` nodes via `Widget::semantics_parts`.
//! - Supports WAI-ARIA `ArrowRight`/`ArrowLeft`/`ArrowUp`/`ArrowDown`/`Home`/`End` navigation
//!   (retreating keyboard focus to a parent node whenever a branch containing focus collapses),
//!   monotonic `epoch` lazy async child loading, and `NodeId`-stable duplicate-name reordering.

use crate::{
    components::host::resolved_area_rect,
    makepad_widgets::{makepad_draw::DrawSvg, *},
    navigation,
};
pub use makepad_kit_model::{
    FlatTreeRow, TreeDataError, TreeExpandOutcome, TreeKeyAction, TreeLoadState, TreeMoveError,
    TreeNodeSpec, TreeViewMetrics, TreeViewState, MAX_TREE_DEPTH,
};

const MD: TreeViewMetrics = TreeViewMetrics::DEFAULT;

#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub enum KitTreeViewAction {
    #[default]
    None,
    Selected(String),
    Activated(String),
    Expanded(String),
    Collapsed {
        node_id: String,
        focus_retreated_to: Option<String>,
    },
    LoadChildrenRequested {
        node_id: String,
        epoch: u64,
    },
}

#[derive(Clone, Copy, Debug)]
struct MountedTreeRowHit {
    row_idx: usize,
    area: Area,
    rect: Rect,
    chevron_x_range: Option<(f64, f64)>,
    retry_x_start: Option<f64>,
}

script_mod! {
    use mod.prelude.widgets_internal.*
    use mod.widgets.*
    let p = mod.kit.palette

    mod.kit.DrawKitTreeSurfaceBase = #(DrawKitTreeSurface::script_component(vm))
    set_type_default() do #(DrawKitTreeSurface::script_shader(vm)){
        ..mod.draw.DrawQuad
    }

    mod.kit.DrawKitTreeRowBase = #(DrawKitTreeRow::script_component(vm))
    set_type_default() do #(DrawKitTreeRow::script_shader(vm)){
        ..mod.draw.DrawQuad
    }

    mod.kit.DrawKitTreeScrollbarBase = #(DrawKitTreeScrollbar::script_component(vm))
    set_type_default() do #(DrawKitTreeScrollbar::script_shader(vm)){
        ..mod.draw.DrawQuad
    }

    mod.kit.KitTreeViewBase = #(KitTreeView::register_widget(vm))
    mod.kit.KitTreeView = set_type_default() do mod.kit.KitTreeViewBase{
        width: Fill
        height: 288.0
        visible: true
        enabled: true
        controlled: false
        a11y_name: "Tree view"
        empty_title: "Empty tree"
        empty_description: "No tree nodes configured."

        fg_color: p.foreground
        muted_color: p.muted
        danger_color: p.destructive_ink

        draw_guide +: {
            color: p.separator
        }
        draw_selection +: {
            draw_call_group: @selection
            color: p.selection
        }
        draw_chev_right +: {
            svg: mod.kit.icons.chevron_right
            color: p.muted
        }
        draw_chev_down +: {
            svg: mod.kit.icons.chevron_down
            color: p.muted
        }
        draw_folder +: {
            svg: mod.kit.icons.folder
            color: p.muted
        }
        draw_folder_open +: {
            svg: mod.kit.icons.folder_open
            color: p.foreground
        }
        draw_file +: {
            svg: mod.kit.icons.file
            color: p.muted
        }
        draw_error +: {
            svg: mod.kit.icons.triangle_alert
            color: p.destructive_ink
        }

        draw_label +: {
            color: p.foreground
            text_style: mod.kit.regular{
                font_size: #(MD.font_px * 0.75)
                line_spacing: 1.0
            }
        }
        draw_label_selected +: {
            color: p.foreground
            text_style: mod.kit.medium{
                font_size: #(MD.font_px * 0.75)
                line_spacing: 1.0
            }
        }
        draw_badge +: {
            color: p.muted
            text_style: mod.kit.medium{
                font_size: #(11.5 * 0.75)
                line_spacing: 1.0
            }
        }

        draw_row +: {
            border_radius: #(MD.row_radius_px as f64)
            selected_fill: uniform(p.secondary)
            hover_fill: uniform(p.ghost_hover)
            focus_stroke: uniform(p.ring)

            pixel: fn() {
                let q = self.pos * self.rect_size
                let dpi = max(self.draw_pass.dpi_factor, 1.0)
                let origin = self.rect_pos + self.draw_list.view_shift
                let lo = floor(origin * dpi + vec2(0.5)) / dpi - origin
                let hi = floor((origin + self.rect_size) * dpi + vec2(0.5)) / dpi - origin
                let r = min(self.border_radius, min(hi.x - lo.x, hi.y - lo.y) * 0.5)
                let d = abs(q - (lo + hi) * 0.5) - (hi - lo) * 0.5 + vec2(r)
                let dist = length(max(d, vec2(0.0))) + min(max(d.x, d.y), 0.0) - r

                let outside = clamp(0.5 - dist * dpi, 0.0, 1.0)
                let inside = clamp(0.5 - (dist + 1.0) * dpi, 0.0, 1.0)

                let fill_alpha = max(self.selected, self.hover * (1.0 - self.disabled))
                let fill_col = mix(self.hover_fill, self.selected_fill, self.selected)
                let base = Pal.premul(fill_col) * inside * fill_alpha
                let stroke = Pal.premul(self.focus_stroke) * (outside - inside) * self.focus
                return (base + stroke) * (1.0 - 0.45 * self.disabled)
            }
        }

        draw_empty_title +: {
            color: p.foreground
            text_style: mod.kit.medium{
                font_size: #(14.0 * 0.75)
                line_spacing: 1.2
            }
        }
        draw_empty_desc +: {
            color: p.muted
            text_style: mod.kit.regular{
                font_size: #(12.8 * 0.75)
                line_spacing: 1.3
            }
        }

        draw_scrollbar +: {
            thumb_color: uniform(p.outline_stroke)
            pixel: fn() {
                let q = self.pos * self.rect_size
                let r = min(self.rect_size.x, self.rect_size.y) * 0.5
                let d = abs(q - self.rect_size * 0.5) - self.rect_size * 0.5 + vec2(r)
                let dist = length(max(d, vec2(0.0))) + min(max(d.x, d.y), 0.0) - r
                let dpi = max(self.draw_pass.dpi_factor, 1.0)
                let cov = clamp(0.5 - dist * dpi, 0.0, 1.0)
                return Pal.premul(self.thumb_color) * cov
            }
        }

        draw_surface +: {
            border_radius: #(MD.radius_px as f64)
            fill_color: uniform(p.card)
            stroke_color: uniform(p.card_stroke)
            focus_stroke: uniform(p.ring)
            halo_color: uniform(p.halo)

            vertex: fn() {
                self.vertex_pos = self.clip_and_transform_vertex(
                    self.rect_pos - vec2(3.0, 3.0),
                    self.rect_size + vec2(6.0, 6.0)
                )
            }

            pixel: fn() {
                let q = self.pos * (self.rect_size + vec2(6.0, 6.0)) - vec2(3.0, 3.0)
                let dpi = max(self.draw_pass.dpi_factor, 1.0)
                let origin = self.rect_pos + self.draw_list.view_shift
                let lo = floor(origin * dpi + vec2(0.5)) / dpi - origin
                let hi = floor((origin + self.rect_size) * dpi + vec2(0.5)) / dpi - origin
                let r = min(self.border_radius, min(hi.x - lo.x, hi.y - lo.y) * 0.5)
                let d = abs(q - (lo + hi) * 0.5) - (hi - lo) * 0.5 + vec2(r)
                let dist = length(max(d, vec2(0.0))) + min(max(d.x, d.y), 0.0) - r

                let outside = clamp(0.5 - dist * dpi, 0.0, 1.0)
                let inside = clamp(0.5 - (dist + 1.0) * dpi, 0.0, 1.0)
                let halo = clamp(0.5 - (dist - 3.0) * dpi, 0.0, 1.0) - outside

                let border_col = mix(self.stroke_color, self.focus_stroke, self.focus)
                return Pal.premul(self.fill_color) * inside
                    + Pal.premul(border_col) * (outside - inside)
                    + Pal.premul(self.halo_color) * halo * self.focus
            }
        }
    }
}

#[derive(Script, ScriptHook)]
#[repr(C)]
pub struct DrawKitTreeSurface {
    #[deref]
    draw_super: DrawQuad,
    #[live(10.0)]
    pub border_radius: f32,
    #[live]
    pub focus: f32,
}

#[derive(Script, ScriptHook)]
#[repr(C)]
pub struct DrawKitTreeRow {
    #[deref]
    draw_super: DrawQuad,
    #[live(7.0)]
    pub border_radius: f32,
    #[live]
    pub selected: f32,
    #[live]
    pub hover: f32,
    #[live]
    pub focus: f32,
    #[live]
    pub disabled: f32,
}

#[derive(Script, ScriptHook)]
#[repr(C)]
pub struct DrawKitTreeScrollbar {
    #[deref]
    draw_super: DrawQuad,
}

#[derive(Script, WidgetRef, WidgetSet, WidgetRegister)]
pub struct KitTreeView {
    #[uid]
    uid: WidgetUid,
    #[source]
    source: ScriptObjectRef,
    #[walk]
    walk: Walk,
    #[live]
    draw_surface: DrawKitTreeSurface,
    #[live]
    draw_row: DrawKitTreeRow,
    #[live]
    draw_selection: DrawColor,
    #[live]
    draw_guide: DrawColor,
    #[live]
    draw_chev_right: DrawSvg,
    #[live]
    draw_chev_down: DrawSvg,
    #[live]
    draw_folder: DrawSvg,
    #[live]
    draw_folder_open: DrawSvg,
    #[live]
    draw_file: DrawSvg,
    #[live]
    draw_error: DrawSvg,
    #[live]
    draw_label: DrawText,
    #[live]
    draw_label_selected: DrawText,
    #[live]
    draw_badge: DrawText,
    #[live]
    draw_scrollbar: DrawKitTreeScrollbar,
    #[live]
    draw_empty_title: DrawText,
    #[live]
    draw_empty_desc: DrawText,

    #[live]
    fg_color: Vec4f,
    #[live]
    muted_color: Vec4f,
    #[live]
    danger_color: Vec4f,

    #[live(true)]
    pub visible: bool,
    #[live(true)]
    pub enabled: bool,
    #[live(false)]
    pub controlled: bool,
    #[live]
    pub a11y_name: ArcStringMut,
    #[live]
    pub empty_title: ArcStringMut,
    #[live]
    pub empty_description: ArcStringMut,

    #[rust]
    seeded: bool,
    #[rust]
    runtime_visible: bool,
    #[rust]
    runtime_enabled: bool,
    #[rust]
    runtime_controlled: bool,
    #[rust]
    state: TreeViewState,
    #[rust]
    scroll_y_px: f64,
    #[rust]
    drawn_surface_pos: DVec2,
    #[rust]
    last_viewport_rect: Rect,
    #[rust]
    mounted_rows: Vec<MountedTreeRowHit>,
    #[rust]
    hovered_id: Option<String>,
    #[rust]
    focus_visible: bool,
    #[rust]
    pointer_focus_pending: bool,
    #[rust]
    text_spans: crate::selection::LaidoutSpanGroup,
}

impl WidgetNode for KitTreeView {
    fn widget_uid(&self) -> WidgetUid {
        self.uid
    }

    fn walk(&mut self, _cx: &mut Cx) -> Walk {
        self.walk
    }

    fn area(&self) -> Area {
        self.draw_surface.area()
    }

    fn visible(&self) -> bool {
        self.visible
    }

    fn set_visible(&mut self, cx: &mut Cx, visible: bool) {
        self.runtime_visible = visible;
        if self.visible != visible {
            self.visible = visible;
            if !visible {
                self.hovered_id = None;
                self.text_spans.clear();
            }
            self.redraw(cx);
        }
    }

    fn redraw(&mut self, cx: &mut Cx) {
        self.draw_surface.redraw(cx);
    }

    fn selection_text_len(&self) -> usize {
        self.text_spans.text_len(self.visible)
    }

    fn selection_point_to_char_index(&self, cx: &Cx, abs: DVec2) -> Option<usize> {
        self.text_spans
            .point_to_char_index(cx, self.visible, Some(self.draw_surface.area()), abs)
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
        self.text_spans.get_full_text(self.visible)
    }
}

impl ScriptHook for KitTreeView {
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
            self.runtime_controlled = self.controlled;
        } else if is_reload {
            self.visible = self.runtime_visible;
            self.enabled = self.runtime_enabled;
            self.controlled = self.runtime_controlled;
        } else {
            self.runtime_visible = self.visible;
            self.runtime_enabled = self.enabled;
            self.runtime_controlled = self.controlled;
        }
    }
}

impl KitTreeView {
    fn row_height() -> f64 {
        MD.row_height_px as f64
    }

    fn format_accessible_name(row: &FlatTreeRow) -> String {
        let mut s = row.accessible_path.clone();
        if let Some(b) = &row.badge {
            if !b.is_empty() {
                s.push_str(" (");
                s.push_str(b);
                s.push(')');
            }
        }
        match &row.load_state {
            TreeLoadState::Ready => {}
            TreeLoadState::Loading { .. } => s.push_str(" · Loading…"),
            TreeLoadState::Error { message } => {
                s.push_str(" · Error: ");
                s.push_str(message);
                s.push_str(" (Retry)");
            }
        }
        s
    }

    fn local_point(&self, cx: &Cx, abs_pt: DVec2) -> DVec2 {
        let shift = resolved_area_rect(cx, self.draw_surface.area())
            .map_or(DVec2::default(), |r| r.pos - self.drawn_surface_pos);
        abs_pt - shift
    }

    fn hit_mounted_row(&self, local_pt: DVec2) -> Option<MountedTreeRowHit> {
        if !self.last_viewport_rect.contains(local_pt) || self.mounted_rows.is_empty() {
            return None;
        }
        let rh = Self::row_height();
        let rel_y = local_pt.y - self.last_viewport_rect.pos.y + self.scroll_y_px;
        if rel_y < 0.0 {
            return None;
        }
        let target_idx = (rel_y / rh).floor() as usize;
        let first_idx = self.mounted_rows[0].row_idx;
        if target_idx >= first_idx {
            let slot = target_idx - first_idx;
            if let Some(&hit) = self.mounted_rows.get(slot) {
                if hit.row_idx == target_idx && hit.rect.contains(local_pt) {
                    return Some(hit);
                }
            }
        }
        self.mounted_rows
            .iter()
            .copied()
            .find(|h| h.rect.contains(local_pt))
    }

    fn max_scroll_y(&self) -> f64 {
        let total = (self.state.visible_rows().len() as f64) * Self::row_height();
        let vh = self.last_viewport_rect.size.y.max(1.0);
        (total - vh).max(0.0)
    }

    fn scroll_node_into_view(&mut self, node_id: &str) {
        let Some(idx) = self
            .state
            .visible_rows()
            .iter()
            .position(|r| r.id == node_id)
        else {
            return;
        };
        let rh = Self::row_height();
        let top = (idx as f64) * rh;
        let bot = top + rh;
        let vh = self.last_viewport_rect.size.y.max(rh);
        if top < self.scroll_y_px {
            self.scroll_y_px = top;
        } else if bot > self.scroll_y_px + vh {
            self.scroll_y_px = (bot - vh).max(0.0);
        }
        self.scroll_y_px = self.scroll_y_px.clamp(0.0, self.max_scroll_y());
    }

    pub fn set_enabled(&mut self, cx: &mut Cx, enabled: bool) {
        self.runtime_enabled = enabled;
        if self.enabled != enabled {
            self.enabled = enabled;
            if !enabled {
                self.hovered_id = None;
                let a = self.draw_surface.area();
                if !a.is_empty() && cx.has_key_focus(a) {
                    cx.set_key_focus(Area::Empty);
                }
            }
            self.redraw(cx);
        }
    }

    pub fn try_set_nodes(
        &mut self,
        cx: &mut Cx,
        specs: Vec<TreeNodeSpec>,
    ) -> Result<(), TreeDataError> {
        self.state.try_set_nodes(specs)?;
        self.scroll_y_px = self.scroll_y_px.clamp(0.0, self.max_scroll_y());
        self.redraw(cx);
        Ok(())
    }

    pub fn expand_node(&mut self, cx: &mut Cx, node_id: &str) -> TreeExpandOutcome {
        let out = self.state.expand_node(node_id);
        match &out {
            TreeExpandOutcome::Expanded => {
                self.redraw(cx);
            }
            TreeExpandOutcome::NeedsLazyLoad {
                node_id: nid,
                epoch,
            } => {
                cx.widget_action(
                    self.uid,
                    KitTreeViewAction::LoadChildrenRequested {
                        node_id: nid.clone(),
                        epoch: *epoch,
                    },
                );
                self.redraw(cx);
            }
            _ => {}
        }
        out
    }

    pub fn collapse_node(&mut self, cx: &mut Cx, node_id: &str) -> TreeExpandOutcome {
        let out = self.state.collapse_node(node_id);
        if let TreeExpandOutcome::Collapsed {
            ref focus_retreated_to,
        } = out
        {
            if let Some(fid) = focus_retreated_to {
                self.scroll_node_into_view(fid);
            }
            self.scroll_y_px = self.scroll_y_px.clamp(0.0, self.max_scroll_y());
            self.redraw(cx);
        }
        out
    }

    pub fn resolve_lazy_children(
        &mut self,
        cx: &mut Cx,
        parent_id: &str,
        epoch: u64,
        result: Result<Vec<TreeNodeSpec>, String>,
    ) -> Result<bool, TreeDataError> {
        let applied = self.state.resolve_lazy_children(parent_id, epoch, result)?;
        if applied {
            self.redraw(cx);
        }
        Ok(applied)
    }

    pub fn move_node(
        &mut self,
        cx: &mut Cx,
        node_id: &str,
        new_parent_id: Option<&str>,
        target_index: usize,
    ) -> Result<(), TreeMoveError> {
        self.state.move_node(node_id, new_parent_id, target_index)?;
        self.redraw(cx);
        Ok(())
    }

    pub fn remove_node(&mut self, cx: &mut Cx, node_id: &str) -> bool {
        let removed = self.state.remove_node(node_id);
        if removed {
            self.scroll_y_px = self.scroll_y_px.clamp(0.0, self.max_scroll_y());
            self.redraw(cx);
        }
        removed
    }

    pub fn set_selected_id(&mut self, cx: &mut Cx, id: Option<&str>) -> bool {
        let changed = self.state.set_selected_id(id);
        if changed {
            self.redraw(cx);
        }
        changed
    }

    pub fn set_focused_id(&mut self, cx: &mut Cx, id: Option<&str>) -> bool {
        let changed = self.state.set_focused_id(id);
        if changed {
            if let Some(fid) = id {
                self.scroll_node_into_view(fid);
            }
            self.redraw(cx);
        }
        changed
    }

    pub fn selected_id(&self) -> Option<&str> {
        self.state.selected_id()
    }

    pub fn focused_id(&self) -> Option<&str> {
        self.state.focused_id()
    }

    pub fn is_expanded(&self, id: &str) -> bool {
        self.state.is_expanded(id)
    }

    pub fn visible_rows(&self) -> &[FlatTreeRow] {
        self.state.visible_rows()
    }

    pub fn mounted_row_count(&self) -> usize {
        self.mounted_rows.len()
    }

    pub fn selected(&self, actions: &Actions) -> Option<String> {
        for act in actions.filter_widget_actions_cast::<KitTreeViewAction>(self.uid) {
            if let KitTreeViewAction::Selected(id) = act {
                return Some(id);
            }
        }
        None
    }

    pub fn activated(&self, actions: &Actions) -> Option<String> {
        for act in actions.filter_widget_actions_cast::<KitTreeViewAction>(self.uid) {
            if let KitTreeViewAction::Activated(id) = act {
                return Some(id);
            }
        }
        None
    }

    pub fn load_children_requested(&self, actions: &Actions) -> Option<(String, u64)> {
        for act in actions.filter_widget_actions_cast::<KitTreeViewAction>(self.uid) {
            if let KitTreeViewAction::LoadChildrenRequested { node_id, epoch } = act {
                return Some((node_id, epoch));
            }
        }
        None
    }

    fn apply_toggle_action(&mut self, cx: &mut Cx, node_id: &str) {
        match self.state.toggle_expand(node_id) {
            TreeExpandOutcome::Expanded => {
                cx.widget_action(self.uid, KitTreeViewAction::Expanded(node_id.to_owned()));
                self.redraw(cx);
            }
            TreeExpandOutcome::NeedsLazyLoad {
                node_id: nid,
                epoch,
            } => {
                cx.widget_action(
                    self.uid,
                    KitTreeViewAction::LoadChildrenRequested {
                        node_id: nid,
                        epoch,
                    },
                );
                self.redraw(cx);
            }
            TreeExpandOutcome::Collapsed { focus_retreated_to } => {
                if let Some(ref fid) = focus_retreated_to {
                    self.scroll_node_into_view(fid);
                }
                self.scroll_y_px = self.scroll_y_px.clamp(0.0, self.max_scroll_y());
                cx.widget_action(
                    self.uid,
                    KitTreeViewAction::Collapsed {
                        node_id: node_id.to_owned(),
                        focus_retreated_to,
                    },
                );
                self.redraw(cx);
            }
            TreeExpandOutcome::Unchanged => {}
        }
    }

    fn trigger_retry_load(&mut self, cx: &mut Cx, node_id: &str) {
        if let Some(epoch) = self.state.retry_lazy_load(node_id) {
            cx.widget_action(
                self.uid,
                KitTreeViewAction::LoadChildrenRequested {
                    node_id: node_id.to_owned(),
                    epoch,
                },
            );
            self.redraw(cx);
        }
    }

    fn select_row_from_pointer(&mut self, cx: &mut Cx, node_id: &str, double_click: bool) {
        let surf = self.draw_surface.area();
        self.pointer_focus_pending = true;
        self.focus_visible = false;
        navigation::set_keyboard_modality(cx, false);
        cx.set_key_focus_from_user(surf);
        if let Some(sel) = self.state.select_user(node_id, self.controlled) {
            cx.widget_action(self.uid, KitTreeViewAction::Selected(sel));
        }
        if double_click {
            self.apply_toggle_action(cx, node_id);
            cx.widget_action(self.uid, KitTreeViewAction::Activated(node_id.to_owned()));
        } else {
            self.redraw(cx);
        }
    }
}

impl Widget for KitTreeView {
    fn semantics(&self, cx: &Cx, node: &mut a11y_tree::Node) {
        node.role = a11y_tree::Role::Tree;
        node.states.set(a11y_tree::States::HIDDEN, !self.visible);
        node.states.set(a11y_tree::States::DISABLED, !self.enabled);
        let focusable = self.enabled && self.visible && !self.state.is_empty();
        node.states.set(a11y_tree::States::FOCUSABLE, focusable);
        let surf = self.draw_surface.area();
        node.states.set(
            a11y_tree::States::FOCUSED,
            focusable && !surf.is_empty() && cx.has_key_focus(surf),
        );
        let name = self.a11y_name.as_ref();
        makepad_platform::a11y::set_string(
            &mut node.name,
            if name.is_empty() { "Tree view" } else { name },
        );
        if let Some(sel) = self.state.selected_id() {
            makepad_platform::a11y::set_string(&mut node.value, sel);
        }
        node.actions = if focusable {
            a11y_tree::Actions::FOCUS
        } else {
            a11y_tree::Actions::empty()
        };
    }

    fn semantics_parts(&self, cx: &Cx, out: &mut Vec<(u64, Option<u64>, a11y_tree::Node)>) {
        if !self.visible {
            return;
        }
        let surf = self.draw_surface.area();
        let tree_focused = self.enabled && !surf.is_empty() && cx.has_key_focus(surf);
        let show_focus = tree_focused && self.focus_visible;
        let flat = self.state.visible_rows();

        for (slot_i, hit) in self.mounted_rows.iter().enumerate() {
            if !hit.area.is_valid(cx) {
                continue;
            }
            let Some(frow) = flat.get(hit.row_idx) else {
                continue;
            };
            let row_enabled = self.enabled && frow.enabled;
            let mut st = a11y_tree::States::empty();
            st.set(a11y_tree::States::DISABLED, !row_enabled);
            st.set(a11y_tree::States::SELECTED, frow.selected);
            st.set(
                a11y_tree::States::FOCUSED,
                row_enabled && show_focus && frow.focused,
            );
            if frow.is_folder {
                st.set(a11y_tree::States::EXPANDED, frow.expanded);
                st.set(a11y_tree::States::COLLAPSED, !frow.expanded);
            }
            st.set(
                a11y_tree::States::BUSY,
                matches!(frow.load_state, TreeLoadState::Loading { .. }),
            );
            st.set(
                a11y_tree::States::INVALID,
                matches!(frow.load_state, TreeLoadState::Error { .. }),
            );

            let mut acts = a11y_tree::Actions::empty();
            if row_enabled {
                acts = acts | a11y_tree::Actions::PRESS | a11y_tree::Actions::SELECT;
                if frow.is_folder {
                    acts = acts
                        | if frow.expanded {
                            a11y_tree::Actions::COLLAPSE
                        } else {
                            a11y_tree::Actions::EXPAND
                        };
                }
            }

            let mut n = a11y_tree::Node {
                role: a11y_tree::Role::TreeItem,
                states: st,
                actions: acts,
                ..Default::default()
            };
            let acc_name = Self::format_accessible_name(frow);
            makepad_platform::a11y::set_string(&mut n.name, &acc_name);
            makepad_platform::a11y::set_string(&mut n.value, &frow.id);
            out.push(((slot_i as u64) + 1, None, n));
        }
    }

    fn semantics_part_area(&self, key: u64) -> Area {
        self.mounted_rows
            .get(key.saturating_sub(1) as usize)
            .map_or(Area::Empty, |h| h.area)
    }

    fn handle_action(
        &mut self,
        cx: &mut Cx,
        action: &a11y_tree::ActionRequest,
        _scope: &mut Scope,
    ) -> a11y_tree::ActionResult {
        if !self.enabled {
            return a11y_tree::ActionResult::Disabled;
        }
        if let Some(part) = cx.a11y.action_part_key(action.node) {
            let slot_i = part.saturating_sub(1) as usize;
            let Some(row_idx) = self.mounted_rows.get(slot_i).map(|h| h.row_idx) else {
                return a11y_tree::ActionResult::Unhandled;
            };
            let Some((nid, row_en, is_folder, is_err)) =
                self.state.visible_rows().get(row_idx).map(|r| {
                    (
                        r.id.clone(),
                        r.enabled,
                        r.is_folder,
                        matches!(r.load_state, TreeLoadState::Error { .. }),
                    )
                })
            else {
                return a11y_tree::ActionResult::Unhandled;
            };
            if !row_en {
                return a11y_tree::ActionResult::Disabled;
            }
            return match action.action {
                a11y_tree::Actions::EXPAND | a11y_tree::Actions::COLLAPSE if is_folder => {
                    self.apply_toggle_action(cx, &nid);
                    a11y_tree::ActionResult::Handled
                }
                a11y_tree::Actions::PRESS | a11y_tree::Actions::SELECT => {
                    if is_err {
                        self.trigger_retry_load(cx, &nid);
                    } else {
                        self.select_row_from_pointer(cx, &nid, false);
                    }
                    a11y_tree::ActionResult::Handled
                }
                _ => a11y_tree::ActionResult::Unhandled,
            };
        }

        if action.action == a11y_tree::Actions::FOCUS {
            navigation::set_keyboard_modality(cx, true);
            self.focus_visible = true;
            cx.set_key_focus(self.draw_surface.area());
            self.redraw(cx);
            return a11y_tree::ActionResult::Handled;
        }
        a11y_tree::ActionResult::Unhandled
    }

    fn is_interactive(&self) -> bool {
        false
    }

    fn handle_event(&mut self, cx: &mut Cx, event: &Event, _scope: &mut Scope) {
        if !self.visible {
            return;
        }
        let surf = self.draw_surface.area();
        if let Event::KeyFocus(kf) = event {
            if !surf.is_empty() && kf.focus == surf {
                let from_ptr = std::mem::take(&mut self.pointer_focus_pending);
                self.focus_visible = !from_ptr && navigation::is_keyboard_modality(cx);
                if self.state.focused_id().is_none() {
                    let _ = self.state.step_focus(0);
                }
                self.redraw(cx);
            } else if !surf.is_empty() && kf.prev == surf {
                self.pointer_focus_pending = false;
                self.focus_visible = false;
                self.redraw(cx);
            }
        }
        if !self.enabled || self.state.is_empty() {
            return;
        }

        if let Event::Scroll(se) = event {
            if !se.handled_y.get()
                && cx.sweep_lock_area().is_none()
                && surf.is_valid(cx)
                && surf.clipped_rect(cx).contains(se.abs)
            {
                let local_pt = self.local_point(cx, se.abs);
                if self.last_viewport_rect.contains(local_pt) {
                    let max_sy = self.max_scroll_y();
                    if max_sy > 0.5 {
                        let next = (self.scroll_y_px + se.scroll.y).clamp(0.0, max_sy);
                        if (next - self.scroll_y_px).abs() > 0.1 {
                            self.scroll_y_px = next;
                            se.handled_y.set(true);
                            self.redraw(cx);
                        }
                    }
                }
            }
        }

        if !surf.is_empty() && cx.has_key_focus(surf) {
            if let Event::TextCopy(tc) = event {
                if tc.response.borrow().is_none() {
                    if let Some(target_id) =
                        self.state.selected_id().or_else(|| self.state.focused_id())
                    {
                        if let Some(row) =
                            self.state.visible_rows().iter().find(|r| r.id == target_id)
                        {
                            *tc.response.borrow_mut() = Some(Self::format_accessible_name(row));
                        }
                    }
                }
            }
            if let Event::KeyDown(ke) = event {
                if ke.key_code == KeyCode::KeyC
                    && (ke.modifiers.logo || ke.modifiers.control)
                    && !ke.modifiers.alt
                    && !ke.modifiers.shift
                {
                    if let Some(target_id) =
                        self.state.selected_id().or_else(|| self.state.focused_id())
                    {
                        if let Some(row) =
                            self.state.visible_rows().iter().find(|r| r.id == target_id)
                        {
                            cx.copy_to_clipboard(&Self::format_accessible_name(row));
                            return;
                        }
                    }
                }
                match ke.key_code {
                    KeyCode::ArrowDown => {
                        navigation::set_keyboard_modality(cx, true);
                        self.focus_visible = true;
                        if let TreeKeyAction::FocusMoved(fid) = self.state.step_focus(1) {
                            self.scroll_node_into_view(&fid);
                            self.redraw(cx);
                        }
                        return;
                    }
                    KeyCode::ArrowUp => {
                        navigation::set_keyboard_modality(cx, true);
                        self.focus_visible = true;
                        if let TreeKeyAction::FocusMoved(fid) = self.state.step_focus(-1) {
                            self.scroll_node_into_view(&fid);
                            self.redraw(cx);
                        }
                        return;
                    }
                    KeyCode::Home => {
                        navigation::set_keyboard_modality(cx, true);
                        self.focus_visible = true;
                        let n = self.state.visible_rows().len() as isize;
                        if let TreeKeyAction::FocusMoved(fid) = self.state.step_focus(-n) {
                            self.scroll_node_into_view(&fid);
                            self.redraw(cx);
                        }
                        return;
                    }
                    KeyCode::End => {
                        navigation::set_keyboard_modality(cx, true);
                        self.focus_visible = true;
                        let n = self.state.visible_rows().len() as isize;
                        if let TreeKeyAction::FocusMoved(fid) = self.state.step_focus(n) {
                            self.scroll_node_into_view(&fid);
                            self.redraw(cx);
                        }
                        return;
                    }
                    KeyCode::ArrowRight => {
                        navigation::set_keyboard_modality(cx, true);
                        self.focus_visible = true;
                        match self.state.on_arrow_right() {
                            TreeKeyAction::FocusMoved(fid) => {
                                self.scroll_node_into_view(&fid);
                                self.redraw(cx);
                            }
                            TreeKeyAction::Expanded(nid) => {
                                cx.widget_action(self.uid, KitTreeViewAction::Expanded(nid));
                                self.redraw(cx);
                            }
                            TreeKeyAction::NeedsLazyLoad { node_id, epoch } => {
                                cx.widget_action(
                                    self.uid,
                                    KitTreeViewAction::LoadChildrenRequested { node_id, epoch },
                                );
                                self.redraw(cx);
                            }
                            _ => {}
                        }
                        return;
                    }
                    KeyCode::ArrowLeft => {
                        navigation::set_keyboard_modality(cx, true);
                        self.focus_visible = true;
                        match self.state.on_arrow_left() {
                            TreeKeyAction::FocusMoved(fid) => {
                                self.scroll_node_into_view(&fid);
                                self.redraw(cx);
                            }
                            TreeKeyAction::Collapsed {
                                node_id,
                                focus_retreated_to,
                            } => {
                                if let Some(ref fid) = focus_retreated_to {
                                    self.scroll_node_into_view(fid);
                                }
                                self.scroll_y_px = self.scroll_y_px.clamp(0.0, self.max_scroll_y());
                                cx.widget_action(
                                    self.uid,
                                    KitTreeViewAction::Collapsed {
                                        node_id,
                                        focus_retreated_to,
                                    },
                                );
                                self.redraw(cx);
                            }
                            _ => {}
                        }
                        return;
                    }
                    KeyCode::ReturnKey | KeyCode::NumpadEnter | KeyCode::Space if !ke.is_repeat => {
                        if let Some(fid) = self.state.focused_id().map(str::to_owned) {
                            if matches!(
                                self.state.load_state(&fid),
                                Some(TreeLoadState::Error { .. })
                            ) {
                                self.trigger_retry_load(cx, &fid);
                                return;
                            }
                            if let Some(sel) = self.state.select_user(&fid, self.controlled) {
                                cx.widget_action(self.uid, KitTreeViewAction::Selected(sel));
                            }
                            cx.widget_action(self.uid, KitTreeViewAction::Activated(fid));
                            self.redraw(cx);
                        }
                        return;
                    }
                    _ => {}
                }
            }
        }

        match event.hits(cx, surf) {
            Hit::FingerHoverIn(fh) | Hit::FingerHoverOver(fh) => {
                let pt = self.local_point(cx, fh.abs);
                let next_id = self.hit_mounted_row(pt).and_then(|hit| {
                    let row = self.state.visible_rows().get(hit.row_idx)?;
                    row.enabled.then_some(row.id.as_str())
                });
                if next_id.is_some() {
                    cx.set_cursor(MouseCursor::Hand);
                }
                if self.hovered_id.as_deref() != next_id {
                    self.hovered_id = next_id.map(str::to_owned);
                    self.redraw(cx);
                }
            }
            Hit::FingerHoverOut(_) => {
                if self.hovered_id.take().is_some() {
                    self.redraw(cx);
                }
            }
            Hit::FingerDown(fe) if fe.is_primary_hit() => {
                let pt = self.local_point(cx, fe.abs);
                let Some(hit) = self.hit_mounted_row(pt) else {
                    return;
                };
                let Some((nid, row_en)) = self
                    .state
                    .visible_rows()
                    .get(hit.row_idx)
                    .map(|r| (r.id.clone(), r.enabled))
                else {
                    return;
                };
                if !row_en {
                    return;
                }
                if let Some(rx) = hit.retry_x_start {
                    if pt.x >= rx {
                        self.trigger_retry_load(cx, &nid);
                        return;
                    }
                }
                if let Some((cx0, cx1)) = hit.chevron_x_range {
                    if pt.x >= cx0 && pt.x <= cx1 {
                        self.apply_toggle_action(cx, &nid);
                        return;
                    }
                }
                self.select_row_from_pointer(cx, &nid, fe.tap_count >= 2);
            }
            _ => {}
        }
    }

    fn draw_walk(&mut self, cx: &mut Cx2d, _scope: &mut Scope, walk: Walk) -> DrawStep {
        if !self.visible {
            self.text_spans.clear();
            return DrawStep::done();
        }
        self.mounted_rows.clear();
        self.text_spans.begin_draw(cx, &mut self.draw_selection);
        let surf_before = self.draw_surface.area();
        let tree_focused = self.enabled && !surf_before.is_empty() && cx.has_key_focus(surf_before);
        self.draw_surface.focus = if tree_focused && self.focus_visible {
            1.0
        } else {
            0.0
        };

        let pad = MD.pad_px as f64;
        self.draw_surface.begin(
            cx,
            walk,
            Layout {
                flow: Flow::Down,
                padding: Inset {
                    left: pad,
                    right: pad,
                    top: pad,
                    bottom: pad,
                },
                clip_x: true,
                clip_y: true,
                ..Default::default()
            },
        );

        let inner_pos = cx.turtle().pos() + dvec2(pad, pad);
        let inner_w = cx.turtle().inner_width().max(48.0);
        let inner_h = {
            let h = cx.turtle().inner_height();
            if h.is_finite() && h > 1.0 {
                h
            } else {
                280.0
            }
        };
        self.last_viewport_rect = Rect {
            pos: inner_pos,
            size: dvec2(inner_w, inner_h),
        };

        if self.state.is_empty() {
            cx.begin_turtle(
                Walk::fixed(inner_w, inner_h),
                Layout {
                    flow: Flow::Down,
                    align: Align { x: 0.5, y: 0.5 },
                    spacing: 6.0,
                    padding: Inset {
                        left: 16.0,
                        right: 16.0,
                        top: 16.0,
                        bottom: 16.0,
                    },
                    ..Default::default()
                },
            );
            let et = self.empty_title.as_ref();
            if !et.is_empty() {
                let laid = self.draw_empty_title.layout(
                    cx.cx.cx,
                    0.0,
                    0.0,
                    None,
                    false,
                    Align::default(),
                    et,
                );
                let r = self
                    .draw_empty_title
                    .draw_walk_laidout(cx, Walk::fit(), &laid);
                self.text_spans.push_laidout(
                    cx,
                    &mut self.draw_selection,
                    r,
                    laid,
                    et,
                    None,
                    self.draw_empty_title.font_scale,
                    false,
                    "\n",
                );
            }
            let ed = self.empty_description.as_ref();
            if !ed.is_empty() {
                let laid = self.draw_empty_desc.layout(
                    cx.cx.cx,
                    0.0,
                    0.0,
                    None,
                    false,
                    Align::default(),
                    ed,
                );
                let r = self
                    .draw_empty_desc
                    .draw_walk_laidout(cx, Walk::fit(), &laid);
                self.text_spans.push_laidout(
                    cx,
                    &mut self.draw_selection,
                    r,
                    laid,
                    ed,
                    None,
                    self.draw_empty_desc.font_scale,
                    false,
                    "\n",
                );
            }
            cx.end_turtle();
            self.draw_surface.end(cx);
            self.drawn_surface_pos = self.draw_surface.area().rect(cx).pos;
            return DrawStep::done();
        }

        let rh = Self::row_height();
        let total_rows = self.state.visible_rows().len();
        let total_h = (total_rows as f64) * rh;
        let max_sy = (total_h - inner_h).max(0.0);
        self.scroll_y_px = self.scroll_y_px.clamp(0.0, max_sy);

        let first_vis =
            ((self.scroll_y_px / rh).floor() as usize).min(total_rows.saturating_sub(1));
        let last_vis = (((self.scroll_y_px + inner_h - 0.01).max(0.0) / rh).floor() as usize)
            .min(total_rows.saturating_sub(1))
            .max(first_vis);
        let mount_start = first_vis.saturating_sub(3);
        let mount_end = (last_vis + 1 + 3).min(total_rows);

        let gutter = if max_sy > 0.5 { 8.0 } else { 0.0 };
        let row_w = (inner_w - gutter).max(32.0);
        let show_row_focus = tree_focused && self.focus_visible;
        let base_pad = MD.base_pad_x_px as f64;
        let indent_step = MD.indent_per_level_px as f64;

        let flat = self.state.visible_rows();
        for (row_idx, frow) in flat.iter().enumerate().take(mount_end).skip(mount_start) {
            let y = inner_pos.y + (row_idx as f64) * rh - self.scroll_y_px;
            let row_rect = Rect {
                pos: dvec2(inner_pos.x, y),
                size: dvec2(row_w, rh),
            };

            let row_en = self.enabled && frow.enabled;
            let is_hov = row_en && self.hovered_id.as_deref() == Some(frow.id.as_str());
            let is_foc = row_en && show_row_focus && frow.focused;

            self.draw_row.selected = if frow.selected { 1.0 } else { 0.0 };
            self.draw_row.hover = if is_hov { 1.0 } else { 0.0 };
            self.draw_row.focus = if is_foc { 1.0 } else { 0.0 };
            self.draw_row.disabled = if row_en { 0.0 } else { 1.0 };
            self.draw_row.draw_abs(cx, row_rect);
            let row_area = self.draw_row.area();

            let depth_clamped = frow.depth.min(16);
            for lvl in 0..depth_clamped {
                let gx = row_rect.pos.x + base_pad + (lvl as f64) * indent_step + 7.0;
                self.draw_guide.draw_abs(
                    cx,
                    Rect {
                        pos: dvec2(gx, y),
                        size: dvec2(1.0, rh),
                    },
                );
            }

            let indent = (depth_clamped as f64) * indent_step;
            let left_x = row_rect.pos.x + base_pad + indent;
            let has_chev = frow.has_expand_affordance || frow.is_folder;

            if has_chev {
                let chev_rect = Rect {
                    pos: dvec2(left_x, y + (rh - 14.0) * 0.5),
                    size: dvec2(14.0, 14.0),
                };
                if frow.expanded {
                    self.draw_chev_down.draw_abs(cx, chev_rect);
                } else {
                    self.draw_chev_right.draw_abs(cx, chev_rect);
                }
            }

            let icon_rect = Rect {
                pos: dvec2(left_x + 20.0, y + (rh - 15.0) * 0.5),
                size: dvec2(15.0, 15.0),
            };
            if matches!(frow.load_state, TreeLoadState::Error { .. }) {
                self.draw_error.draw_abs(cx, icon_rect);
            } else if frow.is_folder {
                if frow.expanded {
                    self.draw_folder_open.draw_abs(cx, icon_rect);
                } else {
                    self.draw_folder.draw_abs(cx, icon_rect);
                }
            } else {
                self.draw_file.draw_abs(cx, icon_rect);
            }

            let trailing: Option<(&str, bool)> = match &frow.load_state {
                TreeLoadState::Loading { .. } => Some(("Loading…", false)),
                TreeLoadState::Error { .. } => Some(("Retry", true)),
                TreeLoadState::Ready => frow
                    .badge
                    .as_deref()
                    .filter(|b| !b.is_empty())
                    .map(|b| (b, false)),
            };

            let alpha = if row_en { 1.0 } else { 0.55 };
            let mut trail_w = 0.0;
            let mut retry_x_start = None;
            let mut laid_badge = None;
            if let Some((t_txt, is_retry)) = trailing {
                self.draw_badge.color = if is_retry {
                    self.danger_color
                } else {
                    Vec4f {
                        w: self.muted_color.w * alpha,
                        ..self.muted_color
                    }
                };
                let blaid = self.draw_badge.layout(
                    cx.cx.cx,
                    0.0,
                    0.0,
                    None,
                    false,
                    Align::default(),
                    t_txt,
                );
                let bw = (blaid.size_in_lpxs.width * self.draw_badge.font_scale) as f64;
                let bh = (blaid.size_in_lpxs.height * self.draw_badge.font_scale) as f64;
                trail_w = bw + 10.0;
                if is_retry {
                    retry_x_start = Some(row_rect.pos.x + row_w - trail_w - 8.0);
                }
                laid_badge = Some((t_txt, blaid, bw, bh));
            }

            let text_x = left_x + 41.0;
            let max_label_w =
                (row_rect.pos.x + row_w - base_pad - trail_w - text_x).max(20.0) as f32;
            let dt = if frow.selected {
                &mut self.draw_label_selected
            } else {
                &mut self.draw_label
            };
            dt.color = Vec4f {
                w: self.fg_color.w * alpha,
                ..self.fg_color
            };
            let dt_scale = dt.font_scale;
            let llaid = dt.layout(
                cx.cx.cx,
                0.0,
                0.0,
                Some(max_label_w / dt_scale.max(0.0001)),
                false,
                Align::default(),
                &frow.label,
            );
            let th = (llaid.size_in_lpxs.height * dt_scale) as f64;
            let lrect = dt.draw_walk_laidout(
                cx,
                Walk {
                    abs_pos: Some(dvec2(text_x, y + (rh - th) * 0.5)),
                    ..Walk::fit()
                },
                &llaid,
            );
            self.text_spans.push_laidout(
                cx,
                &mut self.draw_selection,
                lrect,
                llaid,
                &frow.label,
                None,
                dt_scale,
                false,
                "\n",
            );

            if let Some((t_txt, blaid, bw, bh)) = laid_badge {
                let bx = row_rect.pos.x + row_w - base_pad - bw;
                let brect = self.draw_badge.draw_walk_laidout(
                    cx,
                    Walk {
                        abs_pos: Some(dvec2(bx, y + (rh - bh) * 0.5)),
                        ..Walk::fit()
                    },
                    &blaid,
                );
                self.text_spans.push_laidout(
                    cx,
                    &mut self.draw_selection,
                    brect,
                    blaid,
                    t_txt,
                    None,
                    self.draw_badge.font_scale,
                    false,
                    "\t",
                );
            }

            let chevron_x_range = has_chev.then_some((left_x - 4.0, left_x + 18.0));
            self.mounted_rows.push(MountedTreeRowHit {
                row_idx,
                area: row_area,
                rect: row_rect,
                chevron_x_range,
                retry_x_start,
            });
        }

        if max_sy > 0.5 && total_h > inner_h {
            let track_h = (inner_h - 4.0).max(12.0);
            let ratio = (inner_h / total_h).clamp(0.08, 0.92);
            let thumb_h = (track_h * ratio).max(20.0).min(track_h);
            let travel = (track_h - thumb_h).max(0.0);
            let progress = (self.scroll_y_px / max_sy).clamp(0.0, 1.0);
            let thumb_rect = Rect {
                pos: dvec2(
                    inner_pos.x + inner_w - 6.0,
                    inner_pos.y + 2.0 + travel * progress,
                ),
                size: dvec2(5.0, thumb_h),
            };
            self.draw_scrollbar.draw_abs(cx, thumb_rect);
        }

        self.draw_surface.end(cx);
        self.drawn_surface_pos = self.draw_surface.area().rect(cx).pos;

        if self.enabled {
            cx.add_nav_stop(
                self.draw_surface.area(),
                NavRole::TextInput,
                Inset::default(),
            );
        }
        DrawStep::done()
    }
}

impl KitTreeViewRef {
    pub fn set_enabled(&self, cx: &mut Cx, enabled: bool) {
        if let Some(mut tv) = self.borrow_mut() {
            tv.set_enabled(cx, enabled);
        }
    }

    pub fn try_set_nodes(
        &self,
        cx: &mut Cx,
        specs: Vec<TreeNodeSpec>,
    ) -> Result<(), TreeDataError> {
        self.borrow_mut()
            .map_or(Ok(()), |mut tv| tv.try_set_nodes(cx, specs))
    }

    pub fn expand_node(&self, cx: &mut Cx, node_id: &str) -> TreeExpandOutcome {
        self.borrow_mut()
            .map_or(TreeExpandOutcome::Unchanged, |mut tv| {
                tv.expand_node(cx, node_id)
            })
    }

    pub fn collapse_node(&self, cx: &mut Cx, node_id: &str) -> TreeExpandOutcome {
        self.borrow_mut()
            .map_or(TreeExpandOutcome::Unchanged, |mut tv| {
                tv.collapse_node(cx, node_id)
            })
    }

    pub fn resolve_lazy_children(
        &self,
        cx: &mut Cx,
        parent_id: &str,
        epoch: u64,
        result: Result<Vec<TreeNodeSpec>, String>,
    ) -> Result<bool, TreeDataError> {
        self.borrow_mut().map_or(Ok(false), |mut tv| {
            tv.resolve_lazy_children(cx, parent_id, epoch, result)
        })
    }

    pub fn move_node(
        &self,
        cx: &mut Cx,
        node_id: &str,
        new_parent_id: Option<&str>,
        target_index: usize,
    ) -> Result<(), TreeMoveError> {
        self.borrow_mut().map_or(Ok(()), |mut tv| {
            tv.move_node(cx, node_id, new_parent_id, target_index)
        })
    }

    pub fn remove_node(&self, cx: &mut Cx, node_id: &str) -> bool {
        self.borrow_mut()
            .is_some_and(|mut tv| tv.remove_node(cx, node_id))
    }

    pub fn set_selected_id(&self, cx: &mut Cx, id: Option<&str>) -> bool {
        self.borrow_mut()
            .is_some_and(|mut tv| tv.set_selected_id(cx, id))
    }

    pub fn set_focused_id(&self, cx: &mut Cx, id: Option<&str>) -> bool {
        self.borrow_mut()
            .is_some_and(|mut tv| tv.set_focused_id(cx, id))
    }

    pub fn selected_id(&self) -> Option<String> {
        self.borrow()
            .and_then(|tv| tv.selected_id().map(str::to_owned))
    }

    pub fn focused_id(&self) -> Option<String> {
        self.borrow()
            .and_then(|tv| tv.focused_id().map(str::to_owned))
    }

    pub fn is_expanded(&self, id: &str) -> bool {
        self.borrow().is_some_and(|tv| tv.is_expanded(id))
    }

    pub fn visible_row_count(&self) -> usize {
        self.borrow().map_or(0, |tv| tv.visible_rows().len())
    }

    pub fn mounted_row_count(&self) -> usize {
        self.borrow().map_or(0, |tv| tv.mounted_row_count())
    }

    pub fn selected(&self, actions: &Actions) -> Option<String> {
        self.borrow().and_then(|tv| tv.selected(actions))
    }

    pub fn activated(&self, actions: &Actions) -> Option<String> {
        self.borrow().and_then(|tv| tv.activated(actions))
    }

    pub fn load_children_requested(&self, actions: &Actions) -> Option<(String, u64)> {
        self.borrow()
            .and_then(|tv| tv.load_children_requested(actions))
    }
}
