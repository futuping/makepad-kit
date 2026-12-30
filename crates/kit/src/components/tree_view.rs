//! Hierarchical tree view (`K-035 KitTreeView`, `features = ["data"]`)
//! aligned with `shadcn/ui` Base file-tree / sidebar-tree tokens.
//!
//! Separates `expanded_ids` from `selected_id`, flattens visible rows iteratively (cycle-safe
//! up to `MAX_TREE_DEPTH`), mounts only the visible viewport + bounded overscan window, supports
//! WAI-ARIA `ArrowRight`/`ArrowLeft`/`ArrowUp`/`ArrowDown`/`Home`/`End` parent-child navigation
//! (retreating keyboard focus to a parent node whenever a branch containing focus collapses),
//! guards lazy async child loading by monotonic `epoch` (discarding stale or deleted subtree
//! responses), and preserves `NodeId` identity across duplicate-named child reordering.
use crate::{makepad_widgets::*, navigation};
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

#[derive(Clone, Debug, Default)]
enum KitTreeRowEvent {
    #[default]
    None,
    ToggleChevron(String),
    RetryLoad(String),
    SelectRow {
        node_id: String,
        double_click: bool,
    },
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

    mod.kit.KitTreeRowWidgetBase = #(KitTreeRowWidget::register_widget(vm))
    mod.kit.KitTreeRowWidget = set_type_default() do mod.kit.KitTreeRowWidgetBase{
        width: Fill
        height: #(MD.row_height_px as f64)

        fg_color: p.foreground
        muted_color: p.muted
        danger_color: p.destructive_ink

        icon_chev_right: mod.kit.KitIconSm{
            draw_icon +: { svg: mod.kit.icons.chevron_right color: p.muted }
        }
        icon_chev_down: mod.kit.KitIconSm{
            draw_icon +: { svg: mod.kit.icons.chevron_down color: p.muted }
        }
        icon_folder: mod.kit.KitIcon{
            draw_icon +: { svg: mod.kit.icons.folder color: p.muted }
        }
        icon_folder_open: mod.kit.KitIcon{
            draw_icon +: { svg: mod.kit.icons.folder_open color: p.foreground }
        }
        icon_file: mod.kit.KitIcon{
            draw_icon +: { svg: mod.kit.icons.file color: p.muted }
        }
        icon_error: mod.kit.KitIcon{
            draw_icon +: { svg: mod.kit.icons.triangle_alert color: p.destructive_ink }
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

        draw_bg +: {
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

        row_template: mod.kit.KitTreeRowWidget{}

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

#[derive(Script, ScriptHook, WidgetRef, WidgetSet, WidgetRegister)]
pub struct KitTreeRowWidget {
    #[uid]
    uid: WidgetUid,
    #[source]
    source: ScriptObjectRef,
    #[walk]
    walk: Walk,
    #[live]
    draw_bg: DrawKitTreeRow,
    #[live]
    draw_label: DrawText,
    #[live]
    draw_label_selected: DrawText,
    #[live]
    draw_badge: DrawText,
    #[live]
    fg_color: Vec4f,
    #[live]
    muted_color: Vec4f,
    #[live]
    danger_color: Vec4f,
    #[live]
    icon_chev_right: WidgetRef,
    #[live]
    icon_chev_down: WidgetRef,
    #[live]
    icon_folder: WidgetRef,
    #[live]
    icon_folder_open: WidgetRef,
    #[live]
    icon_file: WidgetRef,
    #[live]
    icon_error: WidgetRef,

    #[rust]
    node_id: String,
    #[rust]
    label: String,
    #[rust]
    badge: Option<String>,
    #[rust]
    accessible_path: String,
    #[rust]
    depth: usize,
    #[rust]
    is_folder: bool,
    #[rust]
    has_expand_affordance: bool,
    #[rust]
    expanded: bool,
    #[rust]
    selected: bool,
    #[rust]
    focused: bool,
    #[rust]
    enabled: bool,
    #[rust]
    load_state: TreeLoadState,
    #[rust]
    hovered: bool,
    #[rust]
    last_chevron_x_range: Option<(f64, f64)>,
    #[rust]
    last_retry_x_start: Option<f64>,
}

impl KitTreeRowWidget {
    fn bind_flat_row(&mut self, row: &FlatTreeRow, parent_enabled: bool, show_focus: bool) {
        if self.node_id != row.id {
            self.hovered = false;
        }
        self.node_id = row.id.clone();
        self.label = row.label.clone();
        self.badge = row.badge.clone();
        self.accessible_path = row.accessible_path.clone();
        self.depth = row.depth;
        self.is_folder = row.is_folder;
        self.has_expand_affordance = row.has_expand_affordance;
        self.expanded = row.expanded;
        self.selected = row.selected;
        self.enabled = parent_enabled && row.enabled;
        self.focused = self.enabled && show_focus && row.focused;
        self.load_state = row.load_state.clone();
    }

    fn accessible_name(&self) -> String {
        let mut s = self.accessible_path.clone();
        if let Some(b) = &self.badge {
            if !b.is_empty() {
                s.push_str(" (");
                s.push_str(b);
                s.push(')');
            }
        }
        match &self.load_state {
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
}

impl WidgetNode for KitTreeRowWidget {
    fn widget_uid(&self) -> WidgetUid {
        self.uid
    }

    fn walk(&mut self, _cx: &mut Cx) -> Walk {
        self.walk
    }

    fn area(&self) -> Area {
        self.draw_bg.area()
    }

    fn redraw(&mut self, cx: &mut Cx) {
        self.draw_bg.redraw(cx);
    }
}

impl Widget for KitTreeRowWidget {
    fn semantics(&self, _cx: &Cx, node: &mut a11y_tree::Node) {
        node.role = a11y_tree::Role::TreeItem;
        node.states.set(a11y_tree::States::DISABLED, !self.enabled);
        node.states.set(a11y_tree::States::SELECTED, self.selected);
        node.states
            .set(a11y_tree::States::FOCUSED, self.enabled && self.focused);
        if self.is_folder {
            node.states.set(a11y_tree::States::EXPANDED, self.expanded);
        }
        node.states.set(
            a11y_tree::States::BUSY,
            matches!(self.load_state, TreeLoadState::Loading { .. }),
        );
        node.states.set(
            a11y_tree::States::INVALID,
            matches!(self.load_state, TreeLoadState::Error { .. }),
        );
        makepad_platform::a11y::set_string(&mut node.name, &self.accessible_name());
        makepad_platform::a11y::set_string(&mut node.value, &self.node_id);
        let mut acts = a11y_tree::Actions::empty();
        if self.enabled {
            acts = acts | a11y_tree::Actions::PRESS | a11y_tree::Actions::SELECT;
            if self.is_folder {
                acts = acts
                    | if self.expanded {
                        a11y_tree::Actions::COLLAPSE
                    } else {
                        a11y_tree::Actions::EXPAND
                    };
            }
        }
        node.actions = acts;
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
        match action.action {
            a11y_tree::Actions::EXPAND | a11y_tree::Actions::COLLAPSE if self.is_folder => {
                cx.widget_action(
                    self.uid,
                    KitTreeRowEvent::ToggleChevron(self.node_id.clone()),
                );
                a11y_tree::ActionResult::Handled
            }
            a11y_tree::Actions::PRESS | a11y_tree::Actions::SELECT => {
                if matches!(self.load_state, TreeLoadState::Error { .. }) {
                    cx.widget_action(self.uid, KitTreeRowEvent::RetryLoad(self.node_id.clone()));
                } else {
                    cx.widget_action(
                        self.uid,
                        KitTreeRowEvent::SelectRow {
                            node_id: self.node_id.clone(),
                            double_click: false,
                        },
                    );
                }
                a11y_tree::ActionResult::Handled
            }
            _ => a11y_tree::ActionResult::Unhandled,
        }
    }

    fn is_interactive(&self) -> bool {
        false
    }

    fn handle_event(&mut self, cx: &mut Cx, event: &Event, _scope: &mut Scope) {
        if !self.enabled {
            return;
        }
        match event.hits(cx, self.draw_bg.area()) {
            Hit::FingerHoverIn(_) => {
                self.hovered = true;
                cx.set_cursor(MouseCursor::Hand);
                self.draw_bg.redraw(cx);
            }
            Hit::FingerHoverOut(_) => {
                self.hovered = false;
                self.draw_bg.redraw(cx);
            }
            Hit::FingerDown(fe) if fe.is_primary_hit() => {
                if let Some(rx) = self.last_retry_x_start {
                    if fe.abs.x >= rx {
                        cx.widget_action(
                            self.uid,
                            KitTreeRowEvent::RetryLoad(self.node_id.clone()),
                        );
                        return;
                    }
                }
                if let Some((cx0, cx1)) = self.last_chevron_x_range {
                    if fe.abs.x >= cx0 && fe.abs.x <= cx1 {
                        cx.widget_action(
                            self.uid,
                            KitTreeRowEvent::ToggleChevron(self.node_id.clone()),
                        );
                        return;
                    }
                }
                cx.widget_action(
                    self.uid,
                    KitTreeRowEvent::SelectRow {
                        node_id: self.node_id.clone(),
                        double_click: fe.tap_count >= 2,
                    },
                );
            }
            _ => {}
        }
    }

    fn draw_walk(&mut self, cx: &mut Cx2d, scope: &mut Scope, walk: Walk) -> DrawStep {
        let row_h = MD.row_height_px as f64;
        let indent = (self.depth.min(16) as f64) * (MD.indent_per_level_px as f64);
        let base_pad = MD.base_pad_x_px as f64;

        self.draw_bg.selected = if self.selected { 1.0 } else { 0.0 };
        self.draw_bg.hover = if self.hovered && self.enabled {
            1.0
        } else {
            0.0
        };
        self.draw_bg.focus = if self.focused && self.enabled {
            1.0
        } else {
            0.0
        };
        self.draw_bg.disabled = if self.enabled { 0.0 } else { 1.0 };

        self.draw_bg.begin(
            cx,
            walk,
            Layout {
                flow: Flow::right(),
                align: Align { x: 0.0, y: 0.5 },
                padding: Inset {
                    left: base_pad + indent,
                    right: base_pad,
                    top: 0.0,
                    bottom: 0.0,
                },
                spacing: 6.0,
                clip_x: true,
                clip_y: true,
                ..Default::default()
            },
        );

        let has_chev = self.has_expand_affordance || self.is_folder;

        // 1. Expand/collapse chevron slot (`16px` wide so folders and sibling leaves align cleanly!)
        if has_chev {
            let chev_icon = if self.expanded {
                &self.icon_chev_down
            } else {
                &self.icon_chev_right
            };
            let _ = chev_icon.draw_walk(cx, scope, Walk::fixed(14.0, 14.0));
        } else {
            cx.walk_turtle(Walk::fixed(14.0, 14.0));
        }

        // 2. Folder / file / error icon (`16px`)
        let main_icon = if matches!(self.load_state, TreeLoadState::Error { .. }) {
            &self.icon_error
        } else if self.is_folder {
            if self.expanded {
                &self.icon_folder_open
            } else {
                &self.icon_folder
            }
        } else {
            &self.icon_file
        };
        let _ = main_icon.draw_walk(cx, scope, Walk::fixed(16.0, 16.0));

        // 3. Trailing status/badge text measurement
        let trailing_str: Option<(String, bool)> = match &self.load_state {
            TreeLoadState::Loading { .. } => Some(("Loading…".to_owned(), false)),
            TreeLoadState::Error { .. } => Some(("Retry".to_owned(), true)),
            TreeLoadState::Ready => self
                .badge
                .as_ref()
                .filter(|b| !b.is_empty())
                .map(|b| (b.clone(), false)),
        };

        let avail_rem = cx.turtle().inner_width().max(20.0);
        let trail_w = if let Some((ref t_txt, _)) = trailing_str {
            let blaid =
                self.draw_badge
                    .layout(cx.cx.cx, 0.0, 0.0, None, false, Align::default(), t_txt);
            (blaid.size_in_lpxs.width * self.draw_badge.font_scale) as f64 + 10.0
        } else {
            0.0
        };
        let label_col_w = (avail_rem - 42.0 - trail_w).max(20.0);

        let alpha = if self.enabled { 1.0 } else { 0.55 };
        let dt = if self.selected {
            &mut self.draw_label_selected
        } else {
            &mut self.draw_label
        };
        dt.color = Vec4f {
            w: self.fg_color.w * alpha,
            ..self.fg_color
        };
        let llaid = dt.layout(
            cx.cx.cx,
            0.0,
            0.0,
            Some((label_col_w as f32) / dt.font_scale.max(0.0001)),
            false,
            Align::default(),
            &self.label,
        );
        let th = (llaid.size_in_lpxs.height * dt.font_scale) as f64;
        let y_off = ((row_h - th) * 0.5).max(0.0);
        cx.begin_turtle(
            Walk::fixed(label_col_w, row_h),
            Layout {
                padding: Inset {
                    top: y_off,
                    ..Default::default()
                },
                clip_x: true,
                clip_y: true,
                ..Default::default()
            },
        );
        dt.draw_walk_laidout(cx, Walk::fit(), &llaid);
        cx.end_turtle();

        let mut has_retry_btn = false;
        if let Some((t_txt, is_retry)) = trailing_str {
            has_retry_btn = is_retry;
            self.draw_badge.color = if is_retry {
                self.danger_color
            } else {
                Vec4f {
                    w: self.muted_color.w * alpha,
                    ..self.muted_color
                }
            };
            self.draw_badge
                .draw_walk(cx, Walk::fit(), Align::default(), &t_txt);
        }

        self.draw_bg.end(cx);

        // Compute hit sub-zones AFTER `self.draw_bg.end(cx)` so `area().rect(cx)` reflects this exact row!
        let row_rect = self.draw_bg.area().rect(cx.cx);
        if has_chev {
            let chev_x0 = row_rect.pos.x + base_pad + indent;
            self.last_chevron_x_range = Some((chev_x0 - 4.0, chev_x0 + 18.0));
        } else {
            self.last_chevron_x_range = None;
        }
        if has_retry_btn {
            self.last_retry_x_start = Some(row_rect.pos.x + row_rect.size.x - trail_w - 8.0);
        } else {
            self.last_retry_x_start = None;
        }
        DrawStep::done()
    }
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
    draw_scrollbar: DrawKitTreeScrollbar,
    #[live]
    draw_empty_title: DrawText,
    #[live]
    draw_empty_desc: DrawText,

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

    #[live]
    row_template: ScriptObjectRef,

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
    last_viewport_rect: Rect,
    #[rust]
    row_pool: Vec<WidgetRef>,
    #[rust]
    active_rows: Vec<WidgetRef>,
    #[rust]
    focus_visible: bool,
    #[rust]
    pointer_focus_pending: bool,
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
            self.redraw(cx);
        }
    }

    fn redraw(&mut self, cx: &mut Cx) {
        self.draw_surface.redraw(cx);
        for r in &self.active_rows {
            r.redraw(cx);
        }
    }

    fn children(&self, visit: &mut dyn FnMut(LiveId, WidgetRef)) {
        for (i, row) in self.active_rows.iter().enumerate() {
            visit(LiveId::from_num(live_id!(trow).0, i as u64), row.clone());
        }
    }

    fn find_widgets_from_point(&self, cx: &Cx, point: DVec2, found: &mut dyn FnMut(&WidgetRef)) {
        if !self.visible {
            return;
        }
        for row in &self.active_rows {
            row.find_widgets_from_point(cx, point, found);
        }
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
            self.row_pool.clear();
            self.active_rows.clear();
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
        cx.widget_tree_mark_dirty(self.uid);
        Ok(())
    }

    pub fn expand_node(&mut self, cx: &mut Cx, node_id: &str) -> TreeExpandOutcome {
        let out = self.state.expand_node(node_id);
        match &out {
            TreeExpandOutcome::Expanded => {
                self.redraw(cx);
                cx.widget_tree_mark_dirty(self.uid);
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
                cx.widget_tree_mark_dirty(self.uid);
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
            cx.widget_tree_mark_dirty(self.uid);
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
            cx.widget_tree_mark_dirty(self.uid);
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
        cx.widget_tree_mark_dirty(self.uid);
        Ok(())
    }

    pub fn remove_node(&mut self, cx: &mut Cx, node_id: &str) -> bool {
        let removed = self.state.remove_node(node_id);
        if removed {
            self.scroll_y_px = self.scroll_y_px.clamp(0.0, self.max_scroll_y());
            self.redraw(cx);
            cx.widget_tree_mark_dirty(self.uid);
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
        self.active_rows.len()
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
                cx.widget_tree_mark_dirty(self.uid);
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
                cx.widget_tree_mark_dirty(self.uid);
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
                cx.widget_tree_mark_dirty(self.uid);
            }
            TreeExpandOutcome::Unchanged => {}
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

    fn handle_action(
        &mut self,
        cx: &mut Cx,
        action: &a11y_tree::ActionRequest,
        _scope: &mut Scope,
    ) -> a11y_tree::ActionResult {
        if !self.enabled {
            return a11y_tree::ActionResult::Disabled;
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

    fn handle_event(&mut self, cx: &mut Cx, event: &Event, scope: &mut Scope) {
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
            if !se.handled_y.get() && self.last_viewport_rect.contains(se.abs) {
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

        if !surf.is_empty() && cx.has_key_focus(surf) {
            if let Event::KeyDown(ke) = event {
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
                                cx.widget_tree_mark_dirty(self.uid);
                            }
                            TreeKeyAction::NeedsLazyLoad { node_id, epoch } => {
                                cx.widget_action(
                                    self.uid,
                                    KitTreeViewAction::LoadChildrenRequested { node_id, epoch },
                                );
                                self.redraw(cx);
                                cx.widget_tree_mark_dirty(self.uid);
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
                                cx.widget_tree_mark_dirty(self.uid);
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
                                if let Some(epoch) = self.state.retry_lazy_load(&fid) {
                                    cx.widget_action(
                                        self.uid,
                                        KitTreeViewAction::LoadChildrenRequested {
                                            node_id: fid,
                                            epoch,
                                        },
                                    );
                                    self.redraw(cx);
                                }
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

        let row_acts = cx.capture_actions(|cx| {
            for r in &self.active_rows {
                r.handle_event(cx, event, scope);
            }
        });
        for act in row_acts {
            if let Some(wa) = act.as_widget_action() {
                match wa.cast() {
                    KitTreeRowEvent::ToggleChevron(nid) => {
                        self.apply_toggle_action(cx, &nid);
                        return;
                    }
                    KitTreeRowEvent::RetryLoad(nid) => {
                        if let Some(epoch) = self.state.retry_lazy_load(&nid) {
                            cx.widget_action(
                                self.uid,
                                KitTreeViewAction::LoadChildrenRequested {
                                    node_id: nid,
                                    epoch,
                                },
                            );
                            self.redraw(cx);
                        }
                        return;
                    }
                    KitTreeRowEvent::SelectRow {
                        node_id,
                        double_click,
                    } => {
                        self.pointer_focus_pending = true;
                        self.focus_visible = false;
                        navigation::set_keyboard_modality(cx, false);
                        cx.set_key_focus_from_user(surf);
                        if let Some(sel) = self.state.select_user(&node_id, self.controlled) {
                            cx.widget_action(self.uid, KitTreeViewAction::Selected(sel));
                        }
                        if double_click {
                            self.apply_toggle_action(cx, &node_id);
                            cx.widget_action(self.uid, KitTreeViewAction::Activated(node_id));
                        } else {
                            self.redraw(cx);
                        }
                        return;
                    }
                    KitTreeRowEvent::None => {}
                }
            }
        }
    }

    fn draw_walk(&mut self, cx: &mut Cx2d, scope: &mut Scope, walk: Walk) -> DrawStep {
        if !self.visible {
            return DrawStep::done();
        }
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
            self.active_rows.clear();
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
                self.draw_empty_title
                    .draw_walk(cx, Walk::fit(), Align::default(), et);
            }
            let ed = self.empty_description.as_ref();
            if !ed.is_empty() {
                self.draw_empty_desc
                    .draw_walk(cx, Walk::fit(), Align::default(), ed);
            }
            cx.end_turtle();
            self.draw_surface.end(cx);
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
        let mount_len = mount_end - mount_start;

        if self.row_pool.len() < mount_len && !self.row_template.is_zero() {
            let tpl = self.row_template.clone();
            while self.row_pool.len() < mount_len {
                let w = cx
                    .cx
                    .with_vm(|vm| WidgetRef::script_from_value(vm, tpl.as_object().into()));
                self.row_pool.push(w);
            }
        }

        let gutter = if max_sy > 0.5 { 8.0 } else { 0.0 };
        let row_w = (inner_w - gutter).max(32.0);
        let show_row_focus = tree_focused && self.focus_visible;
        let prev_mounted = self.active_rows.len();
        self.active_rows.clear();

        let flat = self.state.visible_rows();
        for (slot_i, row_idx) in (mount_start..mount_end).enumerate() {
            let Some(rw) = self.row_pool.get(slot_i).cloned() else {
                break;
            };
            let frow = &flat[row_idx];
            if let Some(mut inner) = rw.borrow_mut::<KitTreeRowWidget>() {
                inner.bind_flat_row(frow, self.enabled, show_row_focus);
            }
            let y = inner_pos.y + (row_idx as f64) * rh - self.scroll_y_px;
            let rwalk = Walk::fixed(row_w, rh).with_abs_pos(dvec2(inner_pos.x, y));
            let _ = rw.draw_walk(cx, scope, rwalk);
            self.active_rows.push(rw);
        }

        if self.active_rows.len() != prev_mounted {
            cx.cx.widget_tree_mark_dirty(self.uid);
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
