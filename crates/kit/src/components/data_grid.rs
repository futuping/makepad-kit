//! Virtualized `10,000 × 12` editable data grid (`K-037 KitDataGrid`, `features = ["data"]`)
//! keyed strictly by stable `(RowId, ColumnId)` + `revision`.
//!
//! - Mounts ONLY the visible + bounded prefetch (`overscan_rows`) window of pooled
//!   `KitDataGridRowWidget`s (`<= ~16` mounted rows even at `10,000 × 12`) plus horizontal
//!   column culling.
//! - Reuses a single `KitTextInputSm` active cell editor bound to `(RowId, ColumnId)` +
//!   `expected_revision`: IME composition `Enter` finalizes candidate text inside the editor
//!   without committing or jumping cells; `Escape` cancels with zero mutation; sorting mid-edit
//!   (moving `R42` to another screen) keeps the active edit session alive and confirming mutates
//!   **ONLY `R42`**; concurrent row deletion or revision conflict rejects cleanly without writing
//!   to whichever row moved into the old visual index.
use crate::{
    components::{
        host::resolved_area_rect, table::truncate_single_line_with_ellipsis,
        text_input::KitTextInputWidgetRefExt,
    },
    makepad_widgets::{
        makepad_draw::text::selection::{Cursor, Selection},
        *,
    },
    navigation,
};
use makepad_kit_model::TableAlign;
pub use makepad_kit_model::{
    DataGridMetrics, DataGridState, GridCellCommit, GridCellKey, GridColumnSpec, GridCommitError,
    GridDataError, GridEditSession, GridMountedRow, GridRowSpec, GridSortDirection,
    GridVisibleWindow,
};

const MD: DataGridMetrics = DataGridMetrics::DEFAULT;

#[derive(Clone, Debug, PartialEq, Default)]
pub enum KitDataGridAction {
    #[default]
    None,
    CellSelected(GridCellKey),
    EditStarted(GridCellKey),
    CellCommitted(GridCellCommit),
    EditCancelled(GridCellKey),
    CommitRejected(GridCommitError),
    SortChanged {
        col_id: String,
        direction: GridSortDirection,
    },
    ColumnResized {
        col_id: String,
        width_px: f64,
    },
}

#[derive(Clone, Debug, Default)]
enum KitGridRowEvent {
    #[default]
    None,
    CellPointerDown {
        row_id: String,
        abs_x: f64,
        double_click: bool,
    },
}

script_mod! {
    use mod.prelude.widgets_internal.*
    use mod.widgets.*
    let p = mod.kit.palette

    mod.kit.DrawKitGridSurfaceBase = #(DrawKitGridSurface::script_component(vm))
    set_type_default() do #(DrawKitGridSurface::script_shader(vm)){
        ..mod.draw.DrawQuad
    }

    mod.kit.DrawKitGridHeaderBase = #(DrawKitGridHeader::script_component(vm))
    set_type_default() do #(DrawKitGridHeader::script_shader(vm)){
        ..mod.draw.DrawQuad
    }

    mod.kit.DrawKitGridCellBase = #(DrawKitGridCell::script_component(vm))
    set_type_default() do #(DrawKitGridCell::script_shader(vm)){
        ..mod.draw.DrawQuad
    }

    mod.kit.DrawKitGridScrollbarBase = #(DrawKitGridScrollbar::script_component(vm))
    set_type_default() do #(DrawKitGridScrollbar::script_shader(vm)){
        ..mod.draw.DrawQuad
    }

    mod.kit.DrawKitGridRowHoverBase = #(DrawKitGridRowHover::script_component(vm))
    set_type_default() do #(DrawKitGridRowHover::script_shader(vm)){
        ..mod.draw.DrawQuad
    }

    mod.kit.KitDataGridRowWidgetBase = #(KitDataGridRowWidget::register_widget(vm))
    mod.kit.KitDataGridRowWidget = set_type_default() do mod.kit.KitDataGridRowWidgetBase{
        width: Fill
        height: #(MD.row_height_px as f64)
        fg_color: p.foreground
        muted_color: p.muted
        danger_color: p.destructive_ink

        draw_selection +: {
            draw_call_group: @selection
            color: p.selection
        }

        draw_text +: {
            color: p.foreground
            text_style: mod.kit.regular{
                font_size: #(MD.font_px * 0.75)
                line_spacing: 1.0
            }
        }

        draw_cell +: {
            selected_fill: uniform(p.secondary)
            error_fill: uniform(p.destructive)
            focus_stroke: uniform(p.ring)
            invalid_stroke: uniform(p.invalid_stroke)
            sep_color: uniform(p.separator)

            pixel: fn() {
                let q = self.pos * self.rect_size
                let dpi = max(self.draw_pass.dpi_factor, 1.0)
                let one_px = max(1.0, floor(dpi + 0.5)) / dpi

                let bg_alpha = max(self.selected * 0.75, self.invalid * 0.35)
                let bg_col = mix(self.selected_fill, self.error_fill, self.invalid)
                let bg = Pal.premul(bg_col) * bg_alpha

                let r_line = step(self.rect_size.x - one_px, q.x) * step(q.x, self.rect_size.x)
                let b_line = step(self.rect_size.y - one_px, q.y) * step(q.y, self.rect_size.y)
                let grid_mask = max(r_line * 0.7, b_line)
                let grid = Pal.premul(self.sep_color) * grid_mask

                // Crisp 1.5px inner outline for active selected / invalid cell
                let bw = one_px * 1.5
                let box_mask = max(
                    max(step(q.x, bw), step(self.rect_size.x - bw, q.x)),
                    max(step(q.y, bw), step(self.rect_size.y - bw, q.y))
                )
                let ring_alpha = max(self.selected, self.invalid)
                let ring_col = mix(self.focus_stroke, self.invalid_stroke, self.invalid)
                let ring = Pal.premul(ring_col) * box_mask * ring_alpha

                let base = bg * (1.0 - grid_mask) + grid
                return (base * (1.0 - box_mask * ring_alpha) + ring) * (1.0 - 0.45 * self.disabled)
            }
        }

        draw_row_bg +: {
            hover_fill: uniform(p.ghost_hover)
            pixel: fn() {
                return Pal.premul(self.hover_fill) * self.hover * 0.55
            }
        }
    }

    mod.kit.KitDataGridBase = #(KitDataGrid::register_widget(vm))
    mod.kit.KitDataGrid = set_type_default() do mod.kit.KitDataGridBase{
        width: Fill
        height: 312.0
        visible: true
        enabled: true
        controlled: false
        a11y_name: "Data grid"
        empty_message: "No records loaded."

        row_template: mod.kit.KitDataGridRowWidget{}
        editor_input: mod.kit.KitTextInputSm{
            width: 120.0
            height: 28.0
        }

        draw_header_text +: {
            color: p.foreground
            text_style: mod.kit.medium{
                font_size: #(12.5 * 0.75)
                line_spacing: 1.0
            }
        }
        draw_pinned_label +: {
            color: p.foreground
            text_style: mod.kit.medium{
                font_size: #(12.0 * 0.75)
                line_spacing: 1.0
            }
        }
        draw_empty +: {
            color: p.muted
            text_style: mod.kit.regular{
                font_size: #(13.5 * 0.75)
                line_spacing: 1.2
            }
        }

        draw_header_cell +: {
            fill_color: uniform(p.secondary)
            active_fill: uniform(p.ghost_hover)
            sep_color: uniform(p.separator)
            pixel: fn() {
                let q = self.pos * self.rect_size
                let dpi = max(self.draw_pass.dpi_factor, 1.0)
                let one_px = max(1.0, floor(dpi + 0.5)) / dpi
                let col = mix(self.fill_color, self.active_fill, self.sorted * 0.6)
                let bg = Pal.premul(col) * 0.7
                let r_line = step(self.rect_size.x - one_px, q.x) * step(q.x, self.rect_size.x)
                let b_line = step(self.rect_size.y - one_px, q.y) * step(q.y, self.rect_size.y)
                let line = Pal.premul(self.sep_color) * max(r_line, b_line)
                return bg * (1.0 - max(r_line, b_line)) + line
            }
        }

        draw_scrollbar +: {
            thumb_color: uniform(p.outline_stroke)
            thumb_active: uniform(p.muted)
            pixel: fn() {
                let q = self.pos * self.rect_size
                let r = min(self.rect_size.x, self.rect_size.y) * 0.5
                let d = abs(q - self.rect_size * 0.5) - self.rect_size * 0.5 + vec2(r)
                let dist = length(max(d, vec2(0.0))) + min(max(d.x, d.y), 0.0) - r
                let dpi = max(self.draw_pass.dpi_factor, 1.0)
                let cov = clamp(0.5 - dist * dpi, 0.0, 1.0)
                let col = mix(self.thumb_color, self.thumb_active, self.active)
                return Pal.premul(col) * cov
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
pub struct DrawKitGridSurface {
    #[deref]
    draw_super: DrawQuad,
    #[live(10.0)]
    pub border_radius: f32,
    #[live]
    pub focus: f32,
}

#[derive(Script, ScriptHook)]
#[repr(C)]
pub struct DrawKitGridHeader {
    #[deref]
    draw_super: DrawQuad,
    #[live]
    pub sorted: f32,
}

#[derive(Script, ScriptHook)]
#[repr(C)]
pub struct DrawKitGridCell {
    #[deref]
    draw_super: DrawQuad,
    #[live]
    pub selected: f32,
    #[live]
    pub invalid: f32,
    #[live]
    pub disabled: f32,
}

#[derive(Script, ScriptHook)]
#[repr(C)]
pub struct DrawKitGridScrollbar {
    #[deref]
    draw_super: DrawQuad,
    #[live]
    pub active: f32,
}

#[derive(Script, ScriptHook)]
#[repr(C)]
pub struct DrawKitGridRowHover {
    #[deref]
    draw_super: DrawQuad,
    #[live]
    pub hover: f32,
}

#[derive(Clone, Debug)]
struct BoundGridCell {
    col_id: String,
    col_title: String,
    value: String,
    x_in_viewport: f64,
    width_px: f64,
    align: TableAlign,
    selected: bool,
    invalid_msg: Option<String>,
}

#[derive(Script, ScriptHook, WidgetRef, WidgetSet, WidgetRegister)]
pub struct KitDataGridRowWidget {
    #[uid]
    uid: WidgetUid,
    #[source]
    source: ScriptObjectRef,
    #[walk]
    walk: Walk,
    #[live]
    draw_row_bg: DrawKitGridRowHover,
    #[live]
    draw_cell: DrawKitGridCell,
    #[live]
    draw_selection: DrawColor,
    #[live]
    draw_text: DrawText,
    #[live]
    fg_color: Vec4f,
    #[live]
    muted_color: Vec4f,
    #[live]
    danger_color: Vec4f,

    #[rust]
    row_id: String,
    #[rust]
    view_index: usize,
    #[rust]
    enabled: bool,
    #[rust]
    hovered: bool,
    #[rust]
    row_summary: String,
    #[rust]
    visible_cells: Vec<BoundGridCell>,
    #[rust]
    text_spans: crate::selection::LaidoutSpanGroup,
}

impl KitDataGridRowWidget {
    /// Overwrites ALL transient and bound fields so pooled row recycling NEVER leaks
    /// selection, validation error, or hover state across `RowId`s!
    fn bind_row(
        &mut self,
        mrow: &GridMountedRow,
        state: &DataGridState,
        viewport_w: f64,
        parent_enabled: bool,
    ) {
        if self.row_id != mrow.row_id {
            self.hovered = false;
        }
        self.row_id = mrow.row_id.clone();
        self.view_index = mrow.view_index;
        self.enabled = parent_enabled && mrow.enabled;
        self.visible_cells.clear();

        let selected = state.selected_cell();
        let scroll_x_px = state.scroll_x_px();
        let mut summary = format!("Row {}", mrow.row_id);
        let mut x = 0.0;
        for (c_idx, col) in state.columns().iter().enumerate() {
            let val = mrow.cells.get(c_idx).cloned().unwrap_or_default();
            if c_idx < 4 {
                summary.push_str(" · ");
                summary.push_str(&col.title);
                summary.push_str(": ");
                summary.push_str(&val);
            }
            let x0 = x - scroll_x_px;
            let x1 = x0 + col.width_px;
            x += col.width_px;
            // Horizontal column culling: draw only columns intersecting viewport!
            if x1 <= -1.0 || x0 >= viewport_w + 1.0 {
                continue;
            }
            let is_sel = selected.is_some_and(|s| s.row_id == mrow.row_id && s.col_id == col.id);
            let err = state
                .cell_error(&mrow.row_id, &col.id)
                .map(ToOwned::to_owned);
            self.visible_cells.push(BoundGridCell {
                col_id: col.id.clone(),
                col_title: col.title.clone(),
                value: val,
                x_in_viewport: x0,
                width_px: col.width_px,
                align: col.align,
                selected: is_sel,
                invalid_msg: err,
            });
        }
        self.row_summary = summary;
    }
}

impl WidgetNode for KitDataGridRowWidget {
    fn widget_uid(&self) -> WidgetUid {
        self.uid
    }

    fn walk(&mut self, _cx: &mut Cx) -> Walk {
        self.walk
    }

    fn area(&self) -> Area {
        self.draw_row_bg.area()
    }

    fn redraw(&mut self, cx: &mut Cx) {
        self.draw_row_bg.redraw(cx);
    }

    fn selection_text_len(&self) -> usize {
        self.text_spans.text_len(true)
    }

    fn selection_point_to_char_index(&self, cx: &Cx, abs: DVec2) -> Option<usize> {
        self.text_spans
            .point_to_char_index(cx, true, Some(self.draw_row_bg.area()), abs)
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
        self.text_spans.get_full_text(true)
    }
}

impl Widget for KitDataGridRowWidget {
    fn semantics(&self, _cx: &Cx, node: &mut a11y_tree::Node) {
        node.role = a11y_tree::Role::Row;
        node.states.set(a11y_tree::States::DISABLED, !self.enabled);
        let any_sel = self.visible_cells.iter().any(|c| c.selected);
        let any_err = self.visible_cells.iter().any(|c| c.invalid_msg.is_some());
        node.states.set(a11y_tree::States::SELECTED, any_sel);
        node.states.set(a11y_tree::States::INVALID, any_err);
        makepad_platform::a11y::set_string(&mut node.name, &self.row_summary);
        makepad_platform::a11y::set_string(&mut node.value, &self.row_id);
        node.actions = if self.enabled {
            a11y_tree::Actions::PRESS | a11y_tree::Actions::SELECT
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
        if matches!(
            action.action,
            a11y_tree::Actions::PRESS | a11y_tree::Actions::SELECT
        ) {
            let rect = self.draw_row_bg.area().rect(cx);
            cx.widget_action(
                self.uid,
                KitGridRowEvent::CellPointerDown {
                    row_id: self.row_id.clone(),
                    abs_x: rect.pos.x + 12.0,
                    double_click: false,
                },
            );
            return a11y_tree::ActionResult::Handled;
        }
        a11y_tree::ActionResult::Unhandled
    }

    fn is_interactive(&self) -> bool {
        false
    }

    fn handle_event(&mut self, cx: &mut Cx, event: &Event, _scope: &mut Scope) {
        if !self.enabled {
            return;
        }
        match event.hits(cx, self.draw_row_bg.area()) {
            Hit::FingerHoverIn(_) => {
                self.hovered = true;
                self.draw_row_bg.redraw(cx);
            }
            Hit::FingerHoverOut(_) => {
                self.hovered = false;
                self.draw_row_bg.redraw(cx);
            }
            Hit::FingerDown(fe) if fe.is_primary_hit() => {
                cx.widget_action(
                    self.uid,
                    KitGridRowEvent::CellPointerDown {
                        row_id: self.row_id.clone(),
                        abs_x: fe.abs.x,
                        double_click: fe.tap_count >= 2,
                    },
                );
            }
            _ => {}
        }
    }

    fn draw_walk(&mut self, cx: &mut Cx2d, _scope: &mut Scope, walk: Walk) -> DrawStep {
        let row_h = MD.row_height_px as f64;
        let pad_x = MD.cell_pad_x_px as f64;
        self.draw_row_bg.hover = if self.hovered && self.enabled {
            1.0
        } else {
            0.0
        };
        self.draw_row_bg.begin(
            cx,
            walk,
            Layout {
                clip_x: true,
                clip_y: true,
                ..Default::default()
            },
        );
        let row_origin = cx.turtle().pos();
        let alpha = if self.enabled { 1.0 } else { 0.55 };
        self.text_spans.begin_draw(cx, &mut self.draw_selection);

        for cell in &self.visible_cells {
            let cell_pos = dvec2(row_origin.x + cell.x_in_viewport, row_origin.y);
            self.draw_cell.selected = if cell.selected { 1.0 } else { 0.0 };
            self.draw_cell.invalid = if cell.invalid_msg.is_some() { 1.0 } else { 0.0 };
            self.draw_cell.disabled = if self.enabled { 0.0 } else { 1.0 };

            self.draw_cell.draw_abs(
                cx,
                Rect {
                    pos: cell_pos,
                    size: dvec2(cell.width_px, row_h),
                },
            );

            let inner_w = (cell.width_px - pad_x * 2.0).max(4.0);
            let display = truncate_single_line_with_ellipsis(
                cx.cx.cx,
                &mut self.draw_text,
                &cell.value,
                inner_w,
            );
            self.draw_text.color = if cell.invalid_msg.is_some() {
                self.danger_color
            } else {
                Vec4f {
                    w: self.fg_color.w * alpha,
                    ..self.fg_color
                }
            };
            let laid =
                self.draw_text
                    .layout(cx.cx.cx, 0.0, 0.0, None, false, Align::default(), &display);
            let tw = (laid.size_in_lpxs.width * self.draw_text.font_scale) as f64;
            let th = (laid.size_in_lpxs.height * self.draw_text.font_scale) as f64;
            let left_pad = match cell.align {
                TableAlign::Left => pad_x,
                TableAlign::Center => pad_x + ((inner_w - tw) * 0.5).max(0.0),
                TableAlign::Right => pad_x + (inner_w - tw).max(0.0),
            };
            cx.begin_turtle(
                Walk {
                    abs_pos: Some(cell_pos),
                    width: Size::Fixed(cell.width_px),
                    height: Size::Fixed(row_h),
                    ..Default::default()
                },
                Layout {
                    padding: Inset {
                        left: left_pad,
                        right: pad_x,
                        top: ((row_h - th) * 0.5).max(0.0),
                        ..Default::default()
                    },
                    clip_x: true,
                    clip_y: true,
                    ..Default::default()
                },
            );
            let crect = self.draw_text.draw_walk_laidout(cx, Walk::fit(), &laid);
            self.text_spans.push_laidout(
                cx,
                &mut self.draw_selection,
                crect,
                laid,
                &display,
                Some(cell.value.clone()),
                self.draw_text.font_scale,
                self.draw_text.ink_centered,
                "\t",
            );
            cx.end_turtle();
            let _ = (&cell.col_id, &cell.col_title);
        }

        self.draw_row_bg.end(cx);
        DrawStep::done()
    }
}

#[derive(Clone, Debug)]
struct ColumnResizeDrag {
    col_id: String,
    start_mouse_x: f64,
    start_width_px: f64,
    changed: bool,
}

#[derive(Script, WidgetRef, WidgetSet, WidgetRegister)]
pub struct KitDataGrid {
    #[uid]
    uid: WidgetUid,
    #[source]
    source: ScriptObjectRef,
    #[walk]
    walk: Walk,
    #[live]
    draw_surface: DrawKitGridSurface,
    #[live]
    draw_header_cell: DrawKitGridHeader,
    #[live]
    draw_header_text: DrawText,
    #[live]
    draw_pinned_label: DrawText,
    #[live]
    draw_empty: DrawText,
    #[live]
    draw_scrollbar: DrawKitGridScrollbar,

    #[live(true)]
    pub visible: bool,
    #[live(true)]
    pub enabled: bool,
    #[live(false)]
    pub controlled: bool,
    #[live]
    pub a11y_name: ArcStringMut,
    #[live]
    pub empty_message: ArcStringMut,

    #[live]
    row_template: ScriptObjectRef,
    #[live]
    pub editor_input: WidgetRef,

    #[rust]
    seeded: bool,
    #[rust]
    runtime_visible: bool,
    #[rust]
    runtime_enabled: bool,
    #[rust]
    runtime_controlled: bool,
    #[rust]
    state: DataGridState,
    #[rust]
    row_pool: Vec<WidgetRef>,
    #[rust]
    active_rows: Vec<WidgetRef>,
    #[rust]
    last_window: GridVisibleWindow,
    #[rust]
    last_header_rect: Rect,
    #[rust]
    last_body_rect: Rect,
    #[rust]
    drawn_surface_pos: DVec2,
    #[rust]
    last_v_thumb_rect: Option<Rect>,
    #[rust]
    last_h_thumb_rect: Option<Rect>,
    #[rust]
    v_scroll_drag: Option<(f64, f64)>,
    #[rust]
    h_scroll_drag: Option<(f64, f64)>,
    #[rust]
    resize_drag: Option<ColumnResizeDrag>,
    #[rust]
    focus_visible: bool,
    #[rust]
    pointer_focus_pending: bool,
}

impl KitDataGrid {
    pub fn state(&self) -> &DataGridState {
        &self.state
    }

    pub fn mounted_row_count(&self) -> usize {
        self.active_rows.len()
    }

    pub fn total_row_count(&self) -> usize {
        self.state.row_count()
    }

    pub fn column_count(&self) -> usize {
        self.state.columns().len()
    }

    pub fn selected_cell(&self) -> Option<&GridCellKey> {
        self.state.selected_cell()
    }

    pub fn edit_session(&self) -> Option<&GridEditSession> {
        self.state.edit_session()
    }

    pub fn cell_value(&self, row_id: &str, col_id: &str) -> Option<&str> {
        self.state.cell_value(row_id, col_id)
    }

    pub fn sort_state(&self) -> (Option<&str>, GridSortDirection) {
        self.state.sort_state()
    }

    pub fn set_enabled(&mut self, cx: &mut Cx, enabled: bool) {
        self.runtime_enabled = enabled;
        if self.enabled != enabled {
            self.enabled = enabled;
            if !enabled {
                let _ = self.state.cancel_edit();
                self.focus_visible = false;
                self.resize_drag = None;
                self.v_scroll_drag = None;
                self.h_scroll_drag = None;
            }
            self.redraw(cx);
        }
    }

    pub fn try_set_columns(
        &mut self,
        cx: &mut Cx,
        cols: Vec<GridColumnSpec>,
    ) -> Result<(), GridDataError> {
        self.state.try_set_columns(cols)?;
        cx.widget_tree_mark_dirty(self.uid);
        self.redraw(cx);
        Ok(())
    }

    pub fn try_set_rows(
        &mut self,
        cx: &mut Cx,
        rows: Vec<GridRowSpec>,
    ) -> Result<(), GridDataError> {
        self.state.try_set_rows(rows)?;
        cx.widget_tree_mark_dirty(self.uid);
        self.redraw(cx);
        Ok(())
    }

    pub fn select_cell(&mut self, cx: &mut Cx, row_id: &str, col_id: &str) -> bool {
        let changed = self.state.select_cell(row_id, col_id);
        if changed {
            self.state.scroll_cell_into_view(row_id, col_id);
            self.redraw(cx);
        }
        changed
    }

    pub fn scroll_to(&mut self, cx: &mut Cx, scroll_x_px: f64, scroll_y_px: f64) -> bool {
        let changed = self.state.scroll_to(scroll_x_px, scroll_y_px);
        if changed {
            self.redraw(cx);
        }
        changed
    }

    pub fn sort_by(&mut self, cx: &mut Cx, col_id: &str, direction: GridSortDirection) -> bool {
        let ok = self.state.sort_by(col_id, direction);
        if ok {
            self.redraw(cx);
        }
        ok
    }

    pub fn resize_column(&mut self, cx: &mut Cx, col_id: &str, width_px: f64) -> Option<f64> {
        let out = self.state.resize_column(col_id, width_px);
        if out.is_some() {
            self.redraw(cx);
        }
        out
    }

    pub fn update_row_external(
        &mut self,
        cx: &mut Cx,
        row_id: &str,
        col_id: &str,
        new_value: &str,
        new_revision: u64,
    ) -> bool {
        let ok = self
            .state
            .update_row_external(row_id, col_id, new_value, new_revision);
        if ok {
            self.redraw(cx);
        }
        ok
    }

    pub fn remove_row(&mut self, cx: &mut Cx, row_id: &str) -> bool {
        let ok = self.state.remove_row(row_id);
        if ok {
            cx.widget_tree_mark_dirty(self.uid);
            self.redraw(cx);
        }
        ok
    }

    pub fn rollback_failed_commit(
        &mut self,
        cx: &mut Cx,
        row_id: &str,
        col_id: &str,
        revert_value: &str,
        error_message: Option<String>,
    ) -> bool {
        let ok = self
            .state
            .rollback_failed_commit(row_id, col_id, revert_value, error_message);
        if ok {
            self.redraw(cx);
        }
        ok
    }

    pub fn begin_edit(
        &mut self,
        cx: &mut Cx,
        row_id: &str,
        col_id: &str,
    ) -> Result<GridCellKey, GridCommitError> {
        if !self.enabled {
            return Err(GridCommitError::RowDisabled(row_id.to_owned()));
        }
        let (key, draft) = {
            let sess = self.state.begin_edit(row_id, col_id)?;
            (sess.key.clone(), sess.draft_value.clone())
        };
        self.state.scroll_cell_into_view(&key.row_id, &key.col_id);
        let editor = self.editor_input.as_kit_text_input();
        editor.set_text_reset(cx, &draft);
        editor.set_selection(
            cx,
            Selection {
                anchor: Cursor {
                    index: 0,
                    prefer_next_row: false,
                },
                cursor: Cursor {
                    index: draft.len(),
                    prefer_next_row: false,
                },
            },
        );
        editor.focus(cx);
        cx.widget_tree_mark_dirty(self.uid);
        cx.widget_action(self.uid, KitDataGridAction::EditStarted(key.clone()));
        self.redraw(cx);
        Ok(key)
    }

    pub fn update_edit_draft(&mut self, cx: &mut Cx, draft: &str) -> bool {
        let ok = self.state.update_edit_draft(draft);
        if ok {
            let _ = self
                .editor_input
                .as_kit_text_input()
                .sync_external_text(cx, draft);
            self.redraw(cx);
        }
        ok
    }

    pub fn cancel_edit(&mut self, cx: &mut Cx) -> Option<GridCellKey> {
        let key = self.state.cancel_edit()?;
        cx.widget_tree_mark_dirty(self.uid);
        let surf = self.draw_surface.area();
        if !surf.is_empty() {
            cx.set_key_focus(surf);
        }
        cx.widget_action(self.uid, KitDataGridAction::EditCancelled(key.clone()));
        self.redraw(cx);
        Some(key)
    }

    pub fn commit_edit(&mut self, cx: &mut Cx) -> Result<GridCellCommit, GridCommitError> {
        let res = self.state.commit_edit(self.controlled);
        cx.widget_tree_mark_dirty(self.uid);
        let surf = self.draw_surface.area();
        if !surf.is_empty() {
            cx.set_key_focus(surf);
        }
        match &res {
            Ok(commit) => {
                cx.widget_action(self.uid, KitDataGridAction::CellCommitted(commit.clone()));
            }
            Err(err) => {
                cx.widget_action(self.uid, KitDataGridAction::CommitRejected(err.clone()));
            }
        }
        self.redraw(cx);
        res
    }

    /// Maps a window-space X coordinate inside the grid body/header to either a resize handle
    /// `Err(col_id)` (within `±resize_hit_half_px` of a column's right edge) or a column hit `Ok(col_id)`.
    fn local_point(&self, cx: &Cx, abs_pt: DVec2) -> DVec2 {
        let shift = resolved_area_rect(cx, self.draw_surface.area())
            .map_or(DVec2::default(), |r| r.pos - self.drawn_surface_pos);
        abs_pt - shift
    }

    fn hit_column_at_x(
        &self,
        abs_x: f64,
        allow_resize_handle: bool,
    ) -> Option<Result<String, String>> {
        let rel_x = abs_x - self.last_body_rect.pos.x + self.state.scroll_x_px();
        if rel_x < 0.0 {
            return None;
        }
        let resize_half = MD.resize_hit_half_px as f64;
        let mut x = 0.0;
        for col in self.state.columns() {
            let right = x + col.width_px;
            if allow_resize_handle && (rel_x - right).abs() <= resize_half {
                return Some(Err(col.id.clone()));
            }
            if rel_x >= x && rel_x < right {
                return Some(Ok(col.id.clone()));
            }
            x = right;
        }
        None
    }

    fn ensure_row_pool(&mut self, cx: &mut Cx, needed: usize) {
        if self.row_pool.len() >= needed || self.row_template.is_zero() {
            return;
        }
        let tpl = self.row_template.as_object();
        while self.row_pool.len() < needed {
            let w = cx.with_vm(|vm| WidgetRef::script_from_value(vm, tpl.into()));
            self.row_pool.push(w);
        }
    }
}

impl ScriptHook for KitDataGrid {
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
            self.state = DataGridState::new();
        } else if is_reload && self.seeded {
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

impl WidgetNode for KitDataGrid {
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
            self.resize_drag = None;
            self.v_scroll_drag = None;
            self.h_scroll_drag = None;
            self.redraw(cx);
        }
    }

    fn redraw(&mut self, cx: &mut Cx) {
        self.draw_surface.redraw(cx);
        for r in &self.active_rows {
            r.redraw(cx);
        }
        if self.state.edit_session().is_some() {
            self.editor_input.redraw(cx);
        }
    }

    fn children(&self, visit: &mut dyn FnMut(LiveId, WidgetRef)) {
        if !self.visible {
            return;
        }
        for (i, row) in self.active_rows.iter().enumerate() {
            visit(LiveId::from_num(live_id!(grow).0, i as u64), row.clone());
        }
        if self.state.edit_session().is_some() {
            visit(live_id!(editor_input), self.editor_input.clone());
        }
    }

    fn find_widgets_from_point(&self, cx: &Cx, point: DVec2, found: &mut dyn FnMut(&WidgetRef)) {
        if !self.visible {
            return;
        }
        if self.state.edit_session().is_some() {
            self.editor_input.find_widgets_from_point(cx, point, found);
        }
        for row in &self.active_rows {
            row.find_widgets_from_point(cx, point, found);
        }
    }

    fn selection_text_len(&self) -> usize {
        if !self.visible {
            return 0;
        }
        let parts = crate::selection::collect_child_selection_parts(
            self.active_rows.iter().map(|r| (r.clone(), "\n")),
        );
        crate::selection::parts_text_len(&parts)
    }

    fn selection_point_to_char_index(&self, cx: &Cx, abs: DVec2) -> Option<usize> {
        if !self.visible {
            return None;
        }
        let parts = crate::selection::collect_child_selection_parts(
            self.active_rows.iter().map(|r| (r.clone(), "\n")),
        );
        crate::selection::parts_point_to_char_index(cx, self.draw_surface.area(), &parts, abs)
    }

    fn selection_set(&mut self, anchor: usize, cursor: usize) {
        let parts = crate::selection::collect_child_selection_parts(
            self.active_rows.iter().map(|r| (r.clone(), "\n")),
        );
        crate::selection::parts_selection_set(&parts, anchor, cursor);
    }

    fn selection_clear(&mut self) {
        crate::selection::parts_selection_clear(self.active_rows.iter().cloned());
    }

    fn selection_select_all(&mut self) {
        let parts = crate::selection::collect_child_selection_parts(
            self.active_rows.iter().map(|r| (r.clone(), "\n")),
        );
        crate::selection::parts_selection_select_all(&parts);
    }

    fn selection_get_text_for_range(&self, start: usize, end: usize) -> String {
        if !self.visible {
            return String::new();
        }
        let parts = crate::selection::collect_child_selection_parts(
            self.active_rows.iter().map(|r| (r.clone(), "\n")),
        );
        crate::selection::parts_get_text_for_range(&parts, start, end)
    }

    fn selection_get_full_text(&self) -> String {
        if !self.visible {
            return String::new();
        }
        let parts = crate::selection::collect_child_selection_parts(
            self.active_rows.iter().map(|r| (r.clone(), "\n")),
        );
        crate::selection::parts_get_full_text(&parts)
    }
}

impl Widget for KitDataGrid {
    fn semantics(&self, cx: &Cx, node: &mut a11y_tree::Node) {
        node.role = a11y_tree::Role::Grid;
        node.states.set(a11y_tree::States::HIDDEN, !self.visible);
        node.states.set(a11y_tree::States::DISABLED, !self.enabled);
        let focusable = self.enabled && self.visible && !self.state.is_empty();
        node.states.set(a11y_tree::States::FOCUSABLE, focusable);
        let surf = self.draw_surface.area();
        node.states.set(
            a11y_tree::States::FOCUSED,
            focusable && !surf.is_empty() && cx.has_key_focus(surf),
        );
        let title = {
            let s = self.a11y_name.as_ref().trim();
            if s.is_empty() {
                "Data grid"
            } else {
                s
            }
        };
        let summary = format!(
            "{title} ({} rows × {} columns, {} mounted)",
            self.state.row_count(),
            self.state.columns().len(),
            self.active_rows.len()
        );
        makepad_platform::a11y::set_string(&mut node.name, &summary);
        if let Some(sel) = self.state.selected_cell() {
            let val = self
                .state
                .cell_value(&sel.row_id, &sel.col_id)
                .unwrap_or("");
            makepad_platform::a11y::set_string(
                &mut node.value,
                &format!("{}:{}={val}", sel.row_id, sel.col_id),
            );
        }
        node.actions = if self.enabled {
            a11y_tree::Actions::FOCUS | a11y_tree::Actions::SCROLL
        } else {
            a11y_tree::Actions::empty()
        };
    }

    fn is_interactive(&self) -> bool {
        false
    }

    fn handle_event(&mut self, cx: &mut Cx, event: &Event, scope: &mut Scope) {
        if !self.visible || !self.enabled {
            return;
        }

        // 1. Active cell editor (`KitTextInputSm`): handles typing, IME composition Enter guard,
        //    non-composing Enter commit, and Escape cancel!
        if self.state.edit_session().is_some() {
            let ed_acts = cx.capture_actions(|cx| {
                self.editor_input.handle_event(cx, event, scope);
            });
            let editor = self.editor_input.as_kit_text_input();
            if let Some(new_draft) = editor.changed(&ed_acts) {
                self.state.update_edit_draft(new_draft);
            }
            if editor.escaped(&ed_acts) {
                let _ = self.cancel_edit(cx);
                return;
            }
            if editor.returned(&ed_acts).is_some() {
                let _ = self.commit_edit(cx);
                return;
            }
        }

        // 2. Column resize drag & scrollbar thumb drag
        match event {
            Event::MouseMove(mm) => {
                if let Some(mut drag) = self.resize_drag.clone() {
                    let next_w = drag.start_width_px + (mm.abs.x - drag.start_mouse_x);
                    if self.state.resize_column(&drag.col_id, next_w).is_some() {
                        drag.changed = true;
                        self.resize_drag = Some(drag);
                        self.redraw(cx);
                    }
                    cx.set_cursor(MouseCursor::ColResize);
                    return;
                }
                if let Some((start_my, start_sy)) = self.v_scroll_drag {
                    let track_h = (self.last_body_rect.size.y - 8.0).max(24.0);
                    let thumb_h = self.last_v_thumb_rect.map_or(28.0, |r| r.size.y);
                    let travel = (track_h - thumb_h).max(1.0);
                    let ratio = (mm.abs.y - start_my) / travel;
                    let next_sy = start_sy + ratio * self.state.max_scroll_y_px();
                    if self.state.scroll_to(self.state.scroll_x_px(), next_sy) {
                        self.redraw(cx);
                    }
                    return;
                }
                if let Some((start_mx, start_sx)) = self.h_scroll_drag {
                    let track_w = (self.last_body_rect.size.x - 14.0).max(24.0);
                    let thumb_w = self.last_h_thumb_rect.map_or(28.0, |r| r.size.x);
                    let travel = (track_w - thumb_w).max(1.0);
                    let ratio = (mm.abs.x - start_mx) / travel;
                    let next_sx = start_sx + ratio * self.state.max_scroll_x_px();
                    if self.state.scroll_to(next_sx, self.state.scroll_y_px()) {
                        self.redraw(cx);
                    }
                    return;
                }
                let surf_area = self.draw_surface.area();
                if cx.sweep_lock_area().is_none()
                    && surf_area.is_valid(cx)
                    && surf_area.clipped_rect(cx).contains(mm.abs)
                {
                    let local_mm = self.local_point(cx, mm.abs);
                    if self.last_header_rect.contains(local_mm) {
                        if let Some(Err(_)) = self.hit_column_at_x(local_mm.x, true) {
                            cx.set_cursor(MouseCursor::ColResize);
                        }
                    }
                }
            }
            Event::MouseUp(_) => {
                if let Some(drag) = self.resize_drag.take() {
                    if drag.changed {
                        if let Some((_, w)) = self.state.column_x_span(&drag.col_id) {
                            cx.widget_action(
                                self.uid,
                                KitDataGridAction::ColumnResized {
                                    col_id: drag.col_id,
                                    width_px: w,
                                },
                            );
                        }
                    }
                    self.redraw(cx);
                }
                if self.v_scroll_drag.take().is_some() || self.h_scroll_drag.take().is_some() {
                    self.redraw(cx);
                }
            }
            Event::Scroll(se) => {
                let surf_area = self.draw_surface.area();
                if surf_area.is_valid(cx)
                    && surf_area.clipped_rect(cx).contains(se.abs)
                    && cx.sweep_lock_area().is_none()
                {
                    let prev_x = self.state.scroll_x_px();
                    let prev_y = self.state.scroll_y_px();
                    let nx = if se.handled_x.get() {
                        prev_x
                    } else {
                        prev_x + se.scroll.x
                    };
                    let ny = if se.handled_y.get() {
                        prev_y
                    } else {
                        prev_y + se.scroll.y
                    };
                    if self.state.scroll_to(nx, ny) {
                        if (self.state.scroll_y_px() - prev_y).abs() > 0.05 {
                            se.handled_y.set(true);
                        }
                        if (self.state.scroll_x_px() - prev_x).abs() > 0.05 {
                            se.handled_x.set(true);
                        }
                        self.redraw(cx);
                    }
                }
            }
            Event::KeyFocus(kf) => {
                let area = self.draw_surface.area();
                if kf.focus == area {
                    self.focus_visible =
                        !self.pointer_focus_pending && navigation::is_keyboard_modality(cx);
                    self.pointer_focus_pending = false;
                    if self.state.selected_cell().is_none() {
                        let _ = self.state.step_selection(0, 0);
                    }
                    self.redraw(cx);
                } else if kf.prev == area {
                    self.focus_visible = false;
                    self.pointer_focus_pending = false;
                    self.redraw(cx);
                }
            }
            _ => {}
        }

        // 3. Header click (sort OR column resize handle) & scrollbar thumb press
        if let Event::MouseDown(md) = event {
            let surf_area = self.draw_surface.area();
            if md.button.is_primary()
                && cx.sweep_lock_area().is_none()
                && surf_area.is_valid(cx)
                && surf_area.clipped_rect(cx).contains(md.abs)
            {
                let local_md = self.local_point(cx, md.abs);
                if self.last_v_thumb_rect.is_some_and(|r| r.contains(local_md)) {
                    cx.claim_finger_drag(live_id!(mouse).into());
                    self.v_scroll_drag = Some((md.abs.y, self.state.scroll_y_px()));
                    self.redraw(cx);
                    return;
                }
                if self.last_h_thumb_rect.is_some_and(|r| r.contains(local_md)) {
                    cx.claim_finger_drag(live_id!(mouse).into());
                    self.h_scroll_drag = Some((md.abs.x, self.state.scroll_x_px()));
                    self.redraw(cx);
                    return;
                }
                if self.last_header_rect.contains(local_md) {
                    match self.hit_column_at_x(local_md.x, true) {
                        Some(Err(col_id)) => {
                            if let Some((_, w)) = self.state.column_x_span(&col_id) {
                                cx.claim_finger_drag(live_id!(mouse).into());
                                self.resize_drag = Some(ColumnResizeDrag {
                                    col_id,
                                    start_mouse_x: md.abs.x,
                                    start_width_px: w,
                                    changed: false,
                                });
                            }
                            return;
                        }
                        Some(Ok(col_id)) => {
                            if let Some(dir) = self.state.cycle_sort(&col_id) {
                                // Preserve active edit focus across header sort (`data-grid/sort-mid-edit`)!
                                if self.state.edit_session().is_some() {
                                    self.editor_input.as_kit_text_input().focus(cx);
                                }
                                cx.widget_action(
                                    self.uid,
                                    KitDataGridAction::SortChanged {
                                        col_id,
                                        direction: dir,
                                    },
                                );
                                self.redraw(cx);
                            }
                            return;
                        }
                        None => {}
                    }
                }
            }
        }

        // 4. Mounted row pointer events (single click selects cell; double click opens cell editor)
        let editor_hit = self.state.edit_session().is_some()
            && matches!(event, Event::MouseDown(md) if self.editor_input.area().clipped_rect(cx).contains(md.abs));
        if !editor_hit {
            let rows_snapshot = self.active_rows.clone();
            let row_acts = cx.capture_actions(|cx| {
                for row in &rows_snapshot {
                    row.handle_event(cx, event, scope);
                }
            });
            for row in &rows_snapshot {
                let ruid = row.widget_uid();
                for ev in row_acts.filter_widget_actions_cast::<KitGridRowEvent>(ruid) {
                    if let KitGridRowEvent::CellPointerDown {
                        row_id,
                        abs_x,
                        double_click,
                    } = ev
                    {
                        if let Some(Ok(col_id)) = self.hit_column_at_x(abs_x, false) {
                            // If clicking a DIFFERENT cell while editing, commit current edit first!
                            if self
                                .state
                                .edit_session()
                                .as_ref()
                                .is_some_and(|s| s.key.row_id != row_id || s.key.col_id != col_id)
                            {
                                let _ = self.commit_edit(cx);
                            }
                            self.pointer_focus_pending = true;
                            self.focus_visible = false;
                            let _ = self.state.select_cell(&row_id, &col_id);
                            let key = GridCellKey::new(row_id.clone(), col_id.clone());
                            cx.widget_action(self.uid, KitDataGridAction::CellSelected(key));
                            if double_click {
                                let _ = self.begin_edit(cx, &row_id, &col_id);
                            } else {
                                let surf = self.draw_surface.area();
                                if !surf.is_empty() {
                                    cx.set_key_focus(surf);
                                }
                                self.redraw(cx);
                            }
                            return;
                        }
                    }
                }
            }
        }

        // 5. Keyboard grid navigation & clipboard copy (when surface has focus & not actively typing in editor)
        if self.state.edit_session().is_none() {
            if let Event::TextCopy(tc) = event {
                let surf = self.draw_surface.area();
                if !surf.is_empty() && cx.has_key_focus(surf) && tc.response.borrow().is_none() {
                    if let Some(sel) = self.state.selected_cell() {
                        if let Some(val) = self.state.cell_value(&sel.row_id, &sel.col_id) {
                            *tc.response.borrow_mut() = Some(val.to_owned());
                        }
                    }
                }
            }
            if let Hit::KeyDown(ke) = event.hits(cx, self.draw_surface.area()) {
                if ke.key_code == KeyCode::KeyC
                    && (ke.modifiers.logo || ke.modifiers.control)
                    && !ke.modifiers.alt
                {
                    if let Some(sel) = self.state.selected_cell() {
                        if let Some(val) = self.state.cell_value(&sel.row_id, &sel.col_id) {
                            cx.copy_to_clipboard(val);
                        }
                    }
                    return;
                }
                let step = match ke.key_code {
                    KeyCode::ArrowUp => Some((-1, 0)),
                    KeyCode::ArrowDown => Some((1, 0)),
                    KeyCode::ArrowLeft => Some((0, -1)),
                    KeyCode::ArrowRight => Some((0, 1)),
                    KeyCode::PageUp => Some((-8, 0)),
                    KeyCode::PageDown => Some((8, 0)),
                    KeyCode::Home => Some((-(self.state.row_count() as isize), 0)),
                    KeyCode::End => Some((self.state.row_count() as isize, 0)),
                    KeyCode::ReturnKey | KeyCode::NumpadEnter | KeyCode::F2 => {
                        if let Some(sel) = self.state.selected_cell().cloned() {
                            let _ = self.begin_edit(cx, &sel.row_id, &sel.col_id);
                        }
                        None
                    }
                    _ => None,
                };
                if let Some((dr, dc)) = step {
                    self.focus_visible = true;
                    if let Some(next_key) = self.state.step_selection(dr, dc) {
                        cx.widget_action(self.uid, KitDataGridAction::CellSelected(next_key));
                        self.redraw(cx);
                    }
                }
            }
        }
    }

    fn draw_walk(&mut self, cx: &mut Cx2d, scope: &mut Scope, walk: Walk) -> DrawStep {
        if !self.visible {
            return DrawStep::done();
        }
        self.draw_surface.focus = if self.focus_visible && self.enabled {
            1.0
        } else {
            0.0
        };

        self.draw_surface.begin(
            cx,
            walk,
            Layout {
                flow: Flow::Down,
                padding: Inset {
                    left: 1.0,
                    right: 1.0,
                    top: 1.0,
                    bottom: 1.0,
                },
                clip_x: true,
                clip_y: true,
                ..Default::default()
            },
        );
        if self.enabled {
            cx.add_nav_stop(
                self.draw_surface.area(),
                NavRole::DropDown,
                Inset::default(),
            );
        }

        let inner_w = cx.turtle().inner_width().max(80.0);
        let inner_h = cx.turtle().inner_height().max(80.0);
        let header_h = MD.header_height_px as f64;
        let pinned_offscreen_edit = self.state.edit_session().as_ref().and_then(|sess| {
            let v_idx = self.state.view_index_of_row(&sess.key.row_id);
            let row_h = MD.row_height_px as f64;
            let body_h_est = (inner_h - header_h).max(row_h);
            let in_y = v_idx.is_some_and(|idx| {
                let top = (idx as f64) * row_h - self.state.scroll_y_px();
                top + row_h > 2.0 && top < body_h_est - 2.0
            });
            let in_x = self
                .state
                .column_x_span(&sess.key.col_id)
                .is_some_and(|(cx0, cw)| {
                    let x0 = cx0 - self.state.scroll_x_px();
                    x0 + cw > 4.0 && x0 < inner_w - 4.0
                });
            (!in_y || !in_x).then(|| sess.key.clone())
        });
        let pinned_bar_h = if pinned_offscreen_edit.is_some() {
            34.0
        } else {
            0.0
        };
        let body_h = (inner_h - header_h - pinned_bar_h).max(MD.row_height_px as f64);

        self.state.set_viewport(inner_w, body_h);
        let win = self.state.compute_window();
        let scroll_x = win.scroll_x_px;

        // 1. Sticky horizontally-scrolled column header bar
        let header_origin = cx.turtle().pos();
        cx.begin_turtle(
            Walk::fixed(inner_w, header_h),
            Layout {
                clip_x: true,
                clip_y: true,
                ..Default::default()
            },
        );
        self.last_header_rect = Rect {
            pos: header_origin,
            size: dvec2(inner_w, header_h),
        };
        let (sort_col, sort_dir) = self.state.sort_state();
        let sort_col_owned = sort_col.map(ToOwned::to_owned);
        let cols_snapshot = self.state.columns().to_vec();
        let mut hx = 0.0;
        for col in &cols_snapshot {
            let x0 = hx - scroll_x;
            let x1 = x0 + col.width_px;
            hx += col.width_px;
            if x1 <= -1.0 || x0 >= inner_w + 1.0 {
                continue;
            }
            let is_sorted = sort_col_owned.as_deref() == Some(col.id.as_str())
                && sort_dir != GridSortDirection::None;
            self.draw_header_cell.sorted = if is_sorted { 1.0 } else { 0.0 };
            let cpos = dvec2(header_origin.x + x0, header_origin.y);
            self.draw_header_cell.draw_abs(
                cx,
                Rect {
                    pos: cpos,
                    size: dvec2(col.width_px, header_h),
                },
            );
            let arrow = if is_sorted {
                match sort_dir {
                    GridSortDirection::Ascending => " ↑",
                    GridSortDirection::Descending => " ↓",
                    GridSortDirection::None => "",
                }
            } else {
                ""
            };
            let title_full = format!("{}{arrow}", col.title);
            let pad_x = MD.cell_pad_x_px as f64;
            let display = truncate_single_line_with_ellipsis(
                cx.cx.cx,
                &mut self.draw_header_text,
                &title_full,
                (col.width_px - pad_x * 2.0).max(4.0),
            );
            let hlaid = self.draw_header_text.layout(
                cx.cx.cx,
                0.0,
                0.0,
                None,
                false,
                Align::default(),
                &display,
            );
            let th = (hlaid.size_in_lpxs.height * self.draw_header_text.font_scale) as f64;
            cx.begin_turtle(
                Walk {
                    abs_pos: Some(cpos),
                    width: Size::Fixed(col.width_px),
                    height: Size::Fixed(header_h),
                    ..Default::default()
                },
                Layout {
                    padding: Inset {
                        left: pad_x,
                        top: ((header_h - th) * 0.5).max(0.0),
                        ..Default::default()
                    },
                    clip_x: true,
                    clip_y: true,
                    ..Default::default()
                },
            );
            self.draw_header_text
                .draw_walk_laidout(cx, Walk::fit(), &hlaid);
            cx.end_turtle();
        }
        cx.end_turtle();

        // 2. Pinned edit bar when active edit cell `(RowId, ColumnId)` was sorted/scrolled off-screen!
        //    Keeps `editor_input` mounted & focused so Enter/Escape/IME work seamlessly on `R42`!
        if let Some(off_key) = &pinned_offscreen_edit {
            let bar_origin = cx.turtle().pos();
            self.draw_header_cell.sorted = 1.0;
            self.draw_header_cell.draw_abs(
                cx,
                Rect {
                    pos: bar_origin,
                    size: dvec2(inner_w, pinned_bar_h),
                },
            );
            cx.begin_turtle(
                Walk::fixed(inner_w, pinned_bar_h),
                Layout {
                    flow: Flow::right(),
                    align: Align { x: 0.0, y: 0.5 },
                    padding: Inset {
                        left: 10.0,
                        right: 10.0,
                        ..Default::default()
                    },
                    spacing: 8.0,
                    clip_x: true,
                    clip_y: true,
                    ..Default::default()
                },
            );
            let badge = format!(
                "Editing {} · {} (off-screen):",
                off_key.row_id, off_key.col_id
            );
            self.draw_pinned_label
                .draw_walk(cx, Walk::fit(), Align::default(), &badge);
            let ed_w = (inner_w - 220.0).clamp(96.0, 260.0);
            let _ = self
                .editor_input
                .draw_walk(cx, scope, Walk::fixed(ed_w, 28.0));
            cx.end_turtle();
        }

        // 3. Virtualized body viewport (`<= ~16` pooled row widgets for `10,000 × 12`!)
        let body_origin = cx.turtle().pos();
        self.last_body_rect = Rect {
            pos: body_origin,
            size: dvec2(inner_w, body_h),
        };
        cx.begin_turtle(
            Walk::fixed(inner_w, body_h),
            Layout {
                clip_x: true,
                clip_y: true,
                ..Default::default()
            },
        );

        let prev_mounted_len = self.active_rows.len();
        self.active_rows.clear();
        if win.total_rows == 0 {
            let msg = self.empty_message.as_ref().trim();
            let msg = if msg.is_empty() {
                "No records loaded."
            } else {
                msg
            };
            let elaid =
                self.draw_empty
                    .layout(cx.cx.cx, 0.0, 0.0, None, false, Align::default(), msg);
            let tw = (elaid.size_in_lpxs.width * self.draw_empty.font_scale) as f64;
            let th = (elaid.size_in_lpxs.height * self.draw_empty.font_scale) as f64;
            cx.begin_turtle(
                Walk::fixed(inner_w, body_h),
                Layout {
                    padding: Inset {
                        left: ((inner_w - tw) * 0.5).max(12.0),
                        top: ((body_h - th) * 0.5).max(12.0),
                        ..Default::default()
                    },
                    ..Default::default()
                },
            );
            self.draw_empty.draw_walk_laidout(cx, Walk::fit(), &elaid);
            cx.end_turtle();
        } else {
            let needed = win.mounted_rows.len();
            self.ensure_row_pool(cx.cx.cx, needed);
            let row_h = MD.row_height_px as f64;
            for (slot_idx, mrow) in win.mounted_rows.iter().enumerate() {
                let Some(row_w) = self.row_pool.get(slot_idx).cloned() else {
                    break;
                };
                if let Some(mut rw) = row_w.borrow_mut::<KitDataGridRowWidget>() {
                    rw.bind_row(mrow, &self.state, inner_w, self.enabled);
                }
                let y_in_body = mrow.top_px - win.scroll_y_px;
                let rwalk = Walk {
                    abs_pos: Some(dvec2(body_origin.x, body_origin.y + y_in_body)),
                    width: Size::Fixed(inner_w),
                    height: Size::Fixed(row_h),
                    ..Default::default()
                };
                let _ = row_w.draw_walk(cx, scope, rwalk);
                self.active_rows.push(row_w);
            }

            // Inline overlaid cell editor when the active `(RowId, ColumnId)` is on-screen!
            if pinned_offscreen_edit.is_none() {
                if let Some(sess) = self.state.edit_session().cloned() {
                    if let (Some(v_idx), Some((cx0, cw))) = (
                        self.state.view_index_of_row(&sess.key.row_id),
                        self.state.column_x_span(&sess.key.col_id),
                    ) {
                        let y_in_body = (v_idx as f64) * row_h - win.scroll_y_px;
                        let x_in_body = cx0 - scroll_x;
                        let ed_pos = dvec2(
                            body_origin.x + x_in_body + 2.0,
                            body_origin.y + y_in_body + 3.0,
                        );
                        let ed_walk = Walk {
                            abs_pos: Some(ed_pos),
                            width: Size::Fixed((cw - 4.0).max(48.0)),
                            height: Size::Fixed((row_h - 6.0).max(24.0)),
                            ..Default::default()
                        };
                        let _ = self.editor_input.draw_walk(cx, scope, ed_walk);
                    }
                }
            }
        }

        if self.active_rows.len() != prev_mounted_len {
            cx.cx.widget_tree_mark_dirty(self.uid);
        }

        // 4. Vertical & horizontal scrollbars
        self.last_v_thumb_rect = None;
        if win.max_scroll_y_px > 1.0 {
            let sb_w = MD.scrollbar_px as f64;
            let track_h = (body_h - 10.0).max(24.0);
            let thumb_h = ((body_h / win.total_height_px.max(1.0)) * track_h).clamp(24.0, track_h);
            let travel = (track_h - thumb_h).max(0.0);
            let ty = body_origin.y + 4.0 + (win.scroll_y_px / win.max_scroll_y_px) * travel;
            let trect = Rect {
                pos: dvec2(body_origin.x + inner_w - sb_w - 3.0, ty),
                size: dvec2(sb_w, thumb_h),
            };
            self.draw_scrollbar.active = if self.v_scroll_drag.is_some() {
                1.0
            } else {
                0.0
            };
            self.draw_scrollbar.draw_abs(cx, trect);
            self.last_v_thumb_rect = Some(trect);
        }

        self.last_h_thumb_rect = None;
        if win.max_scroll_x_px > 1.0 {
            let sb_h = MD.scrollbar_px as f64;
            let track_w = (inner_w - 14.0).max(24.0);
            let thumb_w = ((inner_w / win.total_width_px.max(1.0)) * track_w).clamp(24.0, track_w);
            let travel = (track_w - thumb_w).max(0.0);
            let tx = body_origin.x + 4.0 + (win.scroll_x_px / win.max_scroll_x_px) * travel;
            let trect = Rect {
                pos: dvec2(tx, body_origin.y + body_h - sb_h - 3.0),
                size: dvec2(thumb_w, sb_h),
            };
            self.draw_scrollbar.active = if self.h_scroll_drag.is_some() {
                1.0
            } else {
                0.0
            };
            self.draw_scrollbar.draw_abs(cx, trect);
            self.last_h_thumb_rect = Some(trect);
        }

        self.last_window = win;
        cx.end_turtle();
        self.draw_surface.end(cx);
        self.drawn_surface_pos = self.draw_surface.area().rect(cx).pos;
        DrawStep::done()
    }
}

impl KitDataGridRef {
    pub fn cell_selected(&self, actions: &Actions) -> Option<GridCellKey> {
        let uid = self.borrow()?.widget_uid();
        for act in actions.filter_widget_actions_cast::<KitDataGridAction>(uid) {
            if let KitDataGridAction::CellSelected(k) = act {
                return Some(k);
            }
        }
        None
    }

    pub fn edit_started(&self, actions: &Actions) -> Option<GridCellKey> {
        let uid = self.borrow()?.widget_uid();
        for act in actions.filter_widget_actions_cast::<KitDataGridAction>(uid) {
            if let KitDataGridAction::EditStarted(k) = act {
                return Some(k);
            }
        }
        None
    }

    pub fn cell_committed(&self, actions: &Actions) -> Option<GridCellCommit> {
        let uid = self.borrow()?.widget_uid();
        for act in actions.filter_widget_actions_cast::<KitDataGridAction>(uid) {
            if let KitDataGridAction::CellCommitted(c) = act {
                return Some(c);
            }
        }
        None
    }

    pub fn edit_cancelled(&self, actions: &Actions) -> Option<GridCellKey> {
        let uid = self.borrow()?.widget_uid();
        for act in actions.filter_widget_actions_cast::<KitDataGridAction>(uid) {
            if let KitDataGridAction::EditCancelled(k) = act {
                return Some(k);
            }
        }
        None
    }

    pub fn commit_rejected(&self, actions: &Actions) -> Option<GridCommitError> {
        let uid = self.borrow()?.widget_uid();
        for act in actions.filter_widget_actions_cast::<KitDataGridAction>(uid) {
            if let KitDataGridAction::CommitRejected(e) = act {
                return Some(e);
            }
        }
        None
    }

    pub fn sort_changed(&self, actions: &Actions) -> Option<(String, GridSortDirection)> {
        let uid = self.borrow()?.widget_uid();
        for act in actions.filter_widget_actions_cast::<KitDataGridAction>(uid) {
            if let KitDataGridAction::SortChanged { col_id, direction } = act {
                return Some((col_id, direction));
            }
        }
        None
    }

    pub fn column_resized(&self, actions: &Actions) -> Option<(String, f64)> {
        let uid = self.borrow()?.widget_uid();
        for act in actions.filter_widget_actions_cast::<KitDataGridAction>(uid) {
            if let KitDataGridAction::ColumnResized { col_id, width_px } = act {
                return Some((col_id, width_px));
            }
        }
        None
    }

    pub fn mounted_row_count(&self) -> usize {
        self.borrow().map_or(0, |inner| inner.mounted_row_count())
    }

    pub fn total_row_count(&self) -> usize {
        self.borrow().map_or(0, |inner| inner.total_row_count())
    }

    pub fn column_count(&self) -> usize {
        self.borrow().map_or(0, |inner| inner.column_count())
    }

    pub fn selected_cell(&self) -> Option<GridCellKey> {
        self.borrow()
            .and_then(|inner| inner.selected_cell().cloned())
    }

    pub fn edit_session(&self) -> Option<GridEditSession> {
        self.borrow()
            .and_then(|inner| inner.edit_session().cloned())
    }

    pub fn cell_value(&self, row_id: &str, col_id: &str) -> Option<String> {
        self.borrow()
            .and_then(|inner| inner.cell_value(row_id, col_id).map(ToOwned::to_owned))
    }

    pub fn sort_state(&self) -> (Option<String>, GridSortDirection) {
        self.borrow()
            .map(|inner| {
                let (c, d) = inner.sort_state();
                (c.map(ToOwned::to_owned), d)
            })
            .unwrap_or((None, GridSortDirection::None))
    }

    pub fn set_enabled(&self, cx: &mut Cx, enabled: bool) {
        if let Some(mut inner) = self.borrow_mut() {
            inner.set_enabled(cx, enabled);
        }
    }

    pub fn try_set_columns(
        &self,
        cx: &mut Cx,
        cols: Vec<GridColumnSpec>,
    ) -> Result<(), GridDataError> {
        if let Some(mut inner) = self.borrow_mut() {
            inner.try_set_columns(cx, cols)
        } else {
            Ok(())
        }
    }

    pub fn try_set_rows(&self, cx: &mut Cx, rows: Vec<GridRowSpec>) -> Result<(), GridDataError> {
        if let Some(mut inner) = self.borrow_mut() {
            inner.try_set_rows(cx, rows)
        } else {
            Ok(())
        }
    }

    pub fn select_cell(&self, cx: &mut Cx, row_id: &str, col_id: &str) -> bool {
        self.borrow_mut()
            .is_some_and(|mut inner| inner.select_cell(cx, row_id, col_id))
    }

    pub fn scroll_to(&self, cx: &mut Cx, scroll_x_px: f64, scroll_y_px: f64) -> bool {
        self.borrow_mut()
            .is_some_and(|mut inner| inner.scroll_to(cx, scroll_x_px, scroll_y_px))
    }

    pub fn sort_by(&self, cx: &mut Cx, col_id: &str, direction: GridSortDirection) -> bool {
        self.borrow_mut()
            .is_some_and(|mut inner| inner.sort_by(cx, col_id, direction))
    }

    pub fn resize_column(&self, cx: &mut Cx, col_id: &str, width_px: f64) -> Option<f64> {
        self.borrow_mut()
            .and_then(|mut inner| inner.resize_column(cx, col_id, width_px))
    }

    pub fn update_row_external(
        &self,
        cx: &mut Cx,
        row_id: &str,
        col_id: &str,
        new_value: &str,
        new_revision: u64,
    ) -> bool {
        self.borrow_mut().is_some_and(|mut inner| {
            inner.update_row_external(cx, row_id, col_id, new_value, new_revision)
        })
    }

    pub fn remove_row(&self, cx: &mut Cx, row_id: &str) -> bool {
        self.borrow_mut()
            .is_some_and(|mut inner| inner.remove_row(cx, row_id))
    }

    pub fn rollback_failed_commit(
        &self,
        cx: &mut Cx,
        row_id: &str,
        col_id: &str,
        revert_value: &str,
        error_message: Option<String>,
    ) -> bool {
        self.borrow_mut().is_some_and(|mut inner| {
            inner.rollback_failed_commit(cx, row_id, col_id, revert_value, error_message)
        })
    }

    pub fn begin_edit(
        &self,
        cx: &mut Cx,
        row_id: &str,
        col_id: &str,
    ) -> Result<GridCellKey, GridCommitError> {
        let Some(mut inner) = self.borrow_mut() else {
            return Err(GridCommitError::NoActiveEdit);
        };
        inner.begin_edit(cx, row_id, col_id)
    }

    pub fn update_edit_draft(&self, cx: &mut Cx, draft: &str) -> bool {
        self.borrow_mut()
            .is_some_and(|mut inner| inner.update_edit_draft(cx, draft))
    }

    pub fn cancel_edit(&self, cx: &mut Cx) -> Option<GridCellKey> {
        self.borrow_mut()
            .and_then(|mut inner| inner.cancel_edit(cx))
    }

    pub fn commit_edit(&self, cx: &mut Cx) -> Result<GridCellCommit, GridCommitError> {
        let Some(mut inner) = self.borrow_mut() else {
            return Err(GridCommitError::NoActiveEdit);
        };
        inner.commit_edit(cx)
    }
}
