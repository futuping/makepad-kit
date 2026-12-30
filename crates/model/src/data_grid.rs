//! GUI-independent pure models for v0.3 Batch B4 `data` controls:
//! `K-036 KitTable`, `K-037 KitDataGrid`, and `K-039 KitPagination`.
//! Built with `#![forbid(unsafe_code)]` and zero GUI, I/O, or clock dependencies.
use std::collections::{HashMap, HashSet};

// ============================================================================
// K-036 KitTable — Small static table with header preservation & column isolation
// ============================================================================

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum TableAlign {
    #[default]
    Left,
    Center,
    Right,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TableMetrics {
    pub header_height_px: u8,
    pub row_height_px: u8,
    pub footer_height_px: u8,
    pub cell_pad_x_px: u8,
    pub radius_px: u8,
    pub font_px: f32,
    pub caption_font_px: f32,
}

impl TableMetrics {
    pub const TEMPLATE: &'static str = "KitTable";
    pub const DEFAULT: Self = Self {
        header_height_px: 40,
        row_height_px: 38,
        footer_height_px: 38,
        cell_pad_x_px: 10,
        radius_px: 10,
        font_px: 13.5,
        caption_font_px: 12.5,
    };
}

#[derive(Clone, Debug, PartialEq)]
pub struct TableColumnSpec {
    pub id: String,
    pub header: String,
    pub width_weight: f64,
    pub min_width_px: f64,
    pub align: TableAlign,
}

impl TableColumnSpec {
    pub fn new(id: impl Into<String>, header: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            header: header.into(),
            width_weight: 1.0,
            min_width_px: 72.0,
            align: TableAlign::Left,
        }
    }

    pub fn with_weight(mut self, weight: f64) -> Self {
        if weight.is_finite() && weight > 0.05 {
            self.width_weight = weight;
        }
        self
    }

    pub fn with_min_width(mut self, min_px: f64) -> Self {
        if min_px.is_finite() && min_px >= 32.0 {
            self.min_width_px = min_px;
        }
        self
    }

    pub fn with_align(mut self, align: TableAlign) -> Self {
        self.align = align;
        self
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TableRowAction {
    pub action_id: String,
    pub label: String,
    pub enabled: bool,
}

impl TableRowAction {
    pub fn new(action_id: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            action_id: action_id.into(),
            label: label.into(),
            enabled: true,
        }
    }

    pub fn disabled(mut self) -> Self {
        self.enabled = false;
        self
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TableRowSpec {
    pub id: String,
    pub cells: Vec<String>,
    pub action: Option<TableRowAction>,
}

impl TableRowSpec {
    pub fn new(id: impl Into<String>, cells: Vec<String>) -> Self {
        Self {
            id: id.into(),
            cells,
            action: None,
        }
    }

    pub fn with_action(mut self, action: TableRowAction) -> Self {
        self.action = Some(action);
        self
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ResolvedTableColumnSpan {
    pub x_px: f64,
    pub width_px: f64,
}

#[derive(Clone, Debug, Default)]
pub struct TableState {
    caption: String,
    empty_message: String,
    columns: Vec<TableColumnSpec>,
    rows: Vec<TableRowSpec>,
    footer_cells: Vec<String>,
    action_header: String,
    action_col_width_px: f64,
}

impl TableState {
    pub fn new() -> Self {
        Self {
            caption: String::new(),
            empty_message: "No rows to display.".to_owned(),
            columns: Vec::new(),
            rows: Vec::new(),
            footer_cells: Vec::new(),
            action_header: "Actions".to_owned(),
            action_col_width_px: 88.0,
        }
    }

    pub fn set_caption(&mut self, caption: impl Into<String>) {
        self.caption = caption.into();
    }

    pub fn caption(&self) -> &str {
        &self.caption
    }

    pub fn set_empty_message(&mut self, msg: impl Into<String>) {
        self.empty_message = msg.into();
    }

    pub fn empty_message(&self) -> &str {
        if self.empty_message.is_empty() {
            "No rows to display."
        } else {
            &self.empty_message
        }
    }

    pub fn set_action_column(&mut self, header: impl Into<String>, width_px: f64) {
        self.action_header = header.into();
        if width_px.is_finite() && width_px >= 48.0 {
            self.action_col_width_px = width_px;
        }
    }

    pub fn set_columns(&mut self, columns: Vec<TableColumnSpec>) {
        self.columns = columns;
    }

    pub fn columns(&self) -> &[TableColumnSpec] {
        &self.columns
    }

    pub fn set_rows(&mut self, rows: Vec<TableRowSpec>) {
        self.rows = rows;
    }

    pub fn rows(&self) -> &[TableRowSpec] {
        &self.rows
    }

    pub fn set_footer_cells(&mut self, cells: Vec<String>) {
        self.footer_cells = cells;
    }

    pub fn footer_cells(&self) -> &[String] {
        &self.footer_cells
    }

    pub fn has_action_column(&self) -> bool {
        self.rows.iter().any(|r| r.action.is_some())
    }

    /// Computes strictly non-overlapping column spans `(data_columns, optional_action_column)`
    /// inside `total_width_px` so long text in any cell never overlaps or covers the trailing
    /// action column!
    pub fn resolve_column_spans(
        &self,
        total_width_px: f64,
    ) -> (
        Vec<ResolvedTableColumnSpan>,
        Option<ResolvedTableColumnSpan>,
    ) {
        let total = if total_width_px.is_finite() && total_width_px > 40.0 {
            total_width_px
        } else {
            480.0
        };
        let has_act = self.has_action_column();
        let act_w = if has_act {
            self.action_col_width_px.min(total * 0.35).max(52.0)
        } else {
            0.0
        };
        let data_budget = (total - act_w).max(24.0);
        if self.columns.is_empty() {
            let act_span = has_act.then_some(ResolvedTableColumnSpan {
                x_px: data_budget,
                width_px: act_w,
            });
            return (Vec::new(), act_span);
        }

        let weight_sum: f64 = self
            .columns
            .iter()
            .map(|c| c.width_weight.max(0.05))
            .sum::<f64>()
            .max(0.05);
        let mut x = 0.0;
        let mut spans = Vec::with_capacity(self.columns.len());
        for (i, col) in self.columns.iter().enumerate() {
            let w = if i + 1 == self.columns.len() {
                (data_budget - x).max(16.0)
            } else {
                (data_budget * (col.width_weight.max(0.05) / weight_sum)).max(16.0)
            };
            spans.push(ResolvedTableColumnSpan {
                x_px: x,
                width_px: w,
            });
            x += w;
        }
        let act_span = has_act.then_some(ResolvedTableColumnSpan {
            x_px: data_budget,
            width_px: act_w,
        });
        (spans, act_span)
    }
}

// ============================================================================
// K-037 KitDataGrid — 10,000 × 12 `(RowId, ColumnId)` Grid with Sort-Mid-Edit Safety
// ============================================================================

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum GridSortDirection {
    #[default]
    None,
    Ascending,
    Descending,
}

impl GridSortDirection {
    pub const fn next(self) -> Self {
        match self {
            Self::None => Self::Ascending,
            Self::Ascending => Self::Descending,
            Self::Descending => Self::None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DataGridMetrics {
    pub header_height_px: u8,
    pub row_height_px: u8,
    pub overscan_rows: usize,
    pub cell_pad_x_px: u8,
    pub resize_hit_half_px: u8,
    pub radius_px: u8,
    pub scrollbar_px: u8,
    pub font_px: f32,
}

impl DataGridMetrics {
    pub const TEMPLATE: &'static str = "KitDataGrid";
    pub const DEFAULT: Self = Self {
        header_height_px: 36,
        row_height_px: 34,
        overscan_rows: 3,
        cell_pad_x_px: 10,
        resize_hit_half_px: 4,
        radius_px: 10,
        scrollbar_px: 6,
        font_px: 13.0,
    };
}

#[derive(Clone, Debug, PartialEq)]
pub struct GridColumnSpec {
    pub id: String,
    pub title: String,
    pub width_px: f64,
    pub min_width_px: f64,
    pub max_width_px: f64,
    pub sortable: bool,
    pub editable: bool,
    pub align: TableAlign,
}

impl GridColumnSpec {
    pub fn new(id: impl Into<String>, title: impl Into<String>, width_px: f64) -> Self {
        let w = if width_px.is_finite() {
            width_px.clamp(48.0, 640.0)
        } else {
            120.0
        };
        Self {
            id: id.into(),
            title: title.into(),
            width_px: w,
            min_width_px: 56.0,
            max_width_px: 520.0,
            sortable: true,
            editable: true,
            align: TableAlign::Left,
        }
    }

    pub fn read_only(mut self) -> Self {
        self.editable = false;
        self
    }

    pub fn unsortable(mut self) -> Self {
        self.sortable = false;
        self
    }

    pub fn with_bounds(mut self, min_px: f64, max_px: f64) -> Self {
        if min_px.is_finite() && max_px.is_finite() && max_px >= min_px && min_px >= 40.0 {
            self.min_width_px = min_px;
            self.max_width_px = max_px;
            self.width_px = self.width_px.clamp(min_px, max_px);
        }
        self
    }

    pub fn with_align(mut self, align: TableAlign) -> Self {
        self.align = align;
        self
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GridRowSpec {
    pub id: String,
    pub revision: u64,
    pub cells: Vec<String>,
    pub enabled: bool,
}

impl GridRowSpec {
    pub fn new(id: impl Into<String>, cells: Vec<String>) -> Self {
        Self {
            id: id.into(),
            revision: 1,
            cells,
            enabled: true,
        }
    }

    pub fn with_revision(mut self, revision: u64) -> Self {
        self.revision = revision;
        self
    }

    pub fn disabled(mut self) -> Self {
        self.enabled = false;
        self
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GridCellKey {
    pub row_id: String,
    pub col_id: String,
}

impl GridCellKey {
    pub fn new(row_id: impl Into<String>, col_id: impl Into<String>) -> Self {
        Self {
            row_id: row_id.into(),
            col_id: col_id.into(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GridEditSession {
    pub key: GridCellKey,
    pub expected_revision: u64,
    pub original_value: String,
    pub draft_value: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GridCellCommit {
    pub key: GridCellKey,
    pub previous_revision: u64,
    pub new_revision: u64,
    pub old_value: String,
    pub new_value: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GridDataError {
    EmptyColumnId,
    DuplicateColumnId(String),
    EmptyRowId,
    DuplicateRowId(String),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GridCommitError {
    NoActiveEdit,
    UnknownColumn(String),
    ColumnReadOnly(String),
    RowDeleted(String),
    RowDisabled(String),
    RevisionConflict {
        row_id: String,
        expected: u64,
        actual: u64,
    },
}

#[derive(Clone, Debug, PartialEq)]
pub struct GridMountedRow {
    pub view_index: usize,
    pub row_id: String,
    pub revision: u64,
    pub enabled: bool,
    pub top_px: f64,
    pub cells: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct GridVisibleWindow {
    pub total_rows: usize,
    pub total_height_px: f64,
    pub total_width_px: f64,
    pub scroll_x_px: f64,
    pub scroll_y_px: f64,
    pub max_scroll_x_px: f64,
    pub max_scroll_y_px: f64,
    pub mount_start: usize,
    pub mount_end: usize,
    pub mounted_rows: Vec<GridMountedRow>,
}

#[derive(Clone, Debug)]
pub struct DataGridState {
    columns: Vec<GridColumnSpec>,
    col_id_to_index: HashMap<String, usize>,
    master_rows: Vec<GridRowSpec>,
    row_id_to_master: HashMap<String, usize>,
    view_order: Vec<usize>,
    sort_col_id: Option<String>,
    sort_dir: GridSortDirection,
    selected_cell: Option<GridCellKey>,
    edit_session: Option<GridEditSession>,
    cell_errors: HashMap<(String, String), String>,
    row_height_px: f64,
    overscan_rows: usize,
    scroll_x_px: f64,
    scroll_y_px: f64,
    viewport_width_px: f64,
    viewport_height_px: f64,
}

impl Default for DataGridState {
    fn default() -> Self {
        Self::new()
    }
}

impl DataGridState {
    pub fn new() -> Self {
        Self {
            columns: Vec::new(),
            col_id_to_index: HashMap::new(),
            master_rows: Vec::new(),
            row_id_to_master: HashMap::new(),
            view_order: Vec::new(),
            sort_col_id: None,
            sort_dir: GridSortDirection::None,
            selected_cell: None,
            edit_session: None,
            cell_errors: HashMap::new(),
            row_height_px: DataGridMetrics::DEFAULT.row_height_px as f64,
            overscan_rows: DataGridMetrics::DEFAULT.overscan_rows,
            scroll_x_px: 0.0,
            scroll_y_px: 0.0,
            viewport_width_px: 640.0,
            viewport_height_px: 300.0,
        }
    }

    pub fn columns(&self) -> &[GridColumnSpec] {
        &self.columns
    }

    pub fn row_count(&self) -> usize {
        self.view_order.len()
    }

    pub fn is_empty(&self) -> bool {
        self.view_order.is_empty()
    }

    pub fn sort_state(&self) -> (Option<&str>, GridSortDirection) {
        (self.sort_col_id.as_deref(), self.sort_dir)
    }

    pub fn selected_cell(&self) -> Option<&GridCellKey> {
        self.selected_cell.as_ref()
    }

    pub fn edit_session(&self) -> Option<&GridEditSession> {
        self.edit_session.as_ref()
    }

    pub fn cell_error(&self, row_id: &str, col_id: &str) -> Option<&str> {
        self.cell_errors
            .get(&(row_id.to_owned(), col_id.to_owned()))
            .map(String::as_str)
    }

    pub fn total_width_px(&self) -> f64 {
        self.columns.iter().map(|c| c.width_px).sum()
    }

    pub fn total_height_px(&self) -> f64 {
        (self.view_order.len() as f64) * self.row_height_px
    }

    pub fn max_scroll_x_px(&self) -> f64 {
        (self.total_width_px() - self.viewport_width_px.max(1.0)).max(0.0)
    }

    pub fn max_scroll_y_px(&self) -> f64 {
        (self.total_height_px() - self.viewport_height_px.max(1.0)).max(0.0)
    }

    pub fn scroll_x_px(&self) -> f64 {
        self.scroll_x_px
    }

    pub fn scroll_y_px(&self) -> f64 {
        self.scroll_y_px
    }

    pub fn set_viewport(&mut self, width_px: f64, height_px: f64) {
        if width_px.is_finite() && width_px > 1.0 {
            self.viewport_width_px = width_px;
        }
        if height_px.is_finite() && height_px > 1.0 {
            self.viewport_height_px = height_px;
        }
        self.scroll_x_px = self.scroll_x_px.clamp(0.0, self.max_scroll_x_px());
        self.scroll_y_px = self.scroll_y_px.clamp(0.0, self.max_scroll_y_px());
    }

    pub fn scroll_to(&mut self, scroll_x_px: f64, scroll_y_px: f64) -> bool {
        let nx = if scroll_x_px.is_finite() {
            scroll_x_px.clamp(0.0, self.max_scroll_x_px())
        } else {
            self.scroll_x_px
        };
        let ny = if scroll_y_px.is_finite() {
            scroll_y_px.clamp(0.0, self.max_scroll_y_px())
        } else {
            self.scroll_y_px
        };
        let changed = (nx - self.scroll_x_px).abs() > 1e-3 || (ny - self.scroll_y_px).abs() > 1e-3;
        self.scroll_x_px = nx;
        self.scroll_y_px = ny;
        changed
    }

    pub fn try_set_columns(&mut self, cols: Vec<GridColumnSpec>) -> Result<(), GridDataError> {
        let mut seen = HashSet::with_capacity(cols.len());
        for c in &cols {
            if c.id.trim().is_empty() {
                return Err(GridDataError::EmptyColumnId);
            }
            if !seen.insert(c.id.as_str()) {
                return Err(GridDataError::DuplicateColumnId(c.id.clone()));
            }
        }
        self.col_id_to_index.clear();
        for (i, c) in cols.iter().enumerate() {
            self.col_id_to_index.insert(c.id.clone(), i);
        }
        self.columns = cols;
        if self
            .sort_col_id
            .as_deref()
            .is_some_and(|id| !self.col_id_to_index.contains_key(id))
        {
            self.sort_col_id = None;
            self.sort_dir = GridSortDirection::None;
        }
        self.scroll_x_px = self.scroll_x_px.clamp(0.0, self.max_scroll_x_px());
        Ok(())
    }

    pub fn try_set_rows(&mut self, rows: Vec<GridRowSpec>) -> Result<(), GridDataError> {
        let mut seen = HashSet::with_capacity(rows.len());
        for r in &rows {
            if r.id.trim().is_empty() {
                return Err(GridDataError::EmptyRowId);
            }
            if !seen.insert(r.id.as_str()) {
                return Err(GridDataError::DuplicateRowId(r.id.clone()));
            }
        }
        self.row_id_to_master.clear();
        self.row_id_to_master.reserve(rows.len());
        for (i, r) in rows.iter().enumerate() {
            self.row_id_to_master.insert(r.id.clone(), i);
        }
        self.master_rows = rows;
        self.recompute_view_order();

        if let Some(sel) = &self.selected_cell {
            if !self.row_id_to_master.contains_key(&sel.row_id)
                || !self.col_id_to_index.contains_key(&sel.col_id)
            {
                self.selected_cell = None;
            }
        }
        self.scroll_y_px = self.scroll_y_px.clamp(0.0, self.max_scroll_y_px());
        Ok(())
    }

    /// Reads cell value directly by stable `(RowId, ColumnId)` regardless of current sort order!
    pub fn cell_value(&self, row_id: &str, col_id: &str) -> Option<&str> {
        let &m_idx = self.row_id_to_master.get(row_id)?;
        let &c_idx = self.col_id_to_index.get(col_id)?;
        self.master_rows[m_idx].cells.get(c_idx).map(String::as_str)
    }

    pub fn row_revision(&self, row_id: &str) -> Option<u64> {
        let &m_idx = self.row_id_to_master.get(row_id)?;
        Some(self.master_rows[m_idx].revision)
    }

    pub fn view_index_of_row(&self, row_id: &str) -> Option<usize> {
        let &m_idx = self.row_id_to_master.get(row_id)?;
        self.view_order.iter().position(|&v| v == m_idx)
    }

    /// Bumps or updates a row externally (simulating concurrent server edit for revision-conflict guard).
    pub fn update_row_external(
        &mut self,
        row_id: &str,
        col_id: &str,
        new_value: impl Into<String>,
        new_revision: u64,
    ) -> bool {
        let Some(&m_idx) = self.row_id_to_master.get(row_id) else {
            return false;
        };
        let Some(&c_idx) = self.col_id_to_index.get(col_id) else {
            return false;
        };
        let row = &mut self.master_rows[m_idx];
        if row.cells.len() <= c_idx {
            row.cells.resize(c_idx + 1, String::new());
        }
        row.cells[c_idx] = new_value.into();
        row.revision = new_revision;
        self.recompute_view_order();
        true
    }

    /// Removes `row_id` without invalidating an active `edit_session` prematurely so `commit_edit`
    /// can explicitly detect `GridCommitError::RowDeleted(row_id)` rather than silently writing to
    /// whichever row moved into the deleted row's visual index!
    pub fn remove_row(&mut self, row_id: &str) -> bool {
        let Some(&dead_m_idx) = self.row_id_to_master.get(row_id) else {
            return false;
        };
        self.row_id_to_master.remove(row_id);
        self.view_order.retain(|&m| m != dead_m_idx);
        self.cell_errors.retain(|(rid, _), _| rid != row_id);
        if self
            .selected_cell
            .as_ref()
            .is_some_and(|s| s.row_id == row_id)
        {
            self.selected_cell = self.view_order.first().and_then(|&m| {
                let c0 = self.columns.first()?.id.clone();
                Some(GridCellKey::new(self.master_rows[m].id.clone(), c0))
            });
        }
        self.scroll_y_px = self.scroll_y_px.clamp(0.0, self.max_scroll_y_px());
        true
    }

    /// Resizes `col_id` within its `[min_width_px, max_width_px]` bounds.
    pub fn resize_column(&mut self, col_id: &str, requested_width_px: f64) -> Option<f64> {
        if !requested_width_px.is_finite() {
            return None;
        }
        let &c_idx = self.col_id_to_index.get(col_id)?;
        let col = &mut self.columns[c_idx];
        let clamped = requested_width_px.clamp(col.min_width_px, col.max_width_px);
        if (clamped - col.width_px).abs() < 0.1 {
            return None;
        }
        col.width_px = clamped;
        self.scroll_x_px = self.scroll_x_px.clamp(0.0, self.max_scroll_x_px());
        Some(clamped)
    }

    pub fn column_x_span(&self, col_id: &str) -> Option<(f64, f64)> {
        let &target = self.col_id_to_index.get(col_id)?;
        let mut x = 0.0;
        for (i, c) in self.columns.iter().enumerate() {
            if i == target {
                return Some((x, c.width_px));
            }
            x += c.width_px;
        }
        None
    }

    /// Sorts `view_order` by `col_id` and `direction` while preserving `(RowId, ColumnId)`
    /// selection and any in-progress `GridEditSession` (`data-grid/sort-mid-edit`)!
    pub fn sort_by(&mut self, col_id: &str, direction: GridSortDirection) -> bool {
        let Some(&c_idx) = self.col_id_to_index.get(col_id) else {
            return false;
        };
        if !self.columns[c_idx].sortable {
            return false;
        }
        if direction == GridSortDirection::None {
            self.sort_col_id = None;
            self.sort_dir = GridSortDirection::None;
        } else {
            self.sort_col_id = Some(col_id.to_owned());
            self.sort_dir = direction;
        }
        self.recompute_view_order();
        true
    }

    pub fn cycle_sort(&mut self, col_id: &str) -> Option<GridSortDirection> {
        let &c_idx = self.col_id_to_index.get(col_id)?;
        if !self.columns[c_idx].sortable {
            return None;
        }
        let next = if self.sort_col_id.as_deref() == Some(col_id) {
            self.sort_dir.next()
        } else {
            GridSortDirection::Ascending
        };
        self.sort_by(col_id, next);
        Some(next)
    }

    fn recompute_view_order(&mut self) {
        self.view_order = (0..self.master_rows.len())
            .filter(|i| self.row_id_to_master.get(&self.master_rows[*i].id).copied() == Some(*i))
            .collect();

        if let Some(scol) = self.sort_col_id.as_deref() {
            if let Some(&c_idx) = self.col_id_to_index.get(scol) {
                let dir = self.sort_dir;
                if dir != GridSortDirection::None {
                    self.view_order.sort_by(|&a, &b| {
                        let sa = self.master_rows[a]
                            .cells
                            .get(c_idx)
                            .map_or("", String::as_str);
                        let sb = self.master_rows[b]
                            .cells
                            .get(c_idx)
                            .map_or("", String::as_str);
                        // Numeric-aware natural fallback comparison for clean sorting of numbers & strings.
                        let ord = match (sa.parse::<f64>(), sb.parse::<f64>()) {
                            (Ok(na), Ok(nb)) => na.total_cmp(&nb),
                            _ => sa.cmp(sb),
                        }
                        .then_with(|| a.cmp(&b));
                        if dir == GridSortDirection::Descending {
                            ord.reverse()
                        } else {
                            ord
                        }
                    });
                }
            }
        }
    }

    pub fn select_cell(&mut self, row_id: &str, col_id: &str) -> bool {
        let Some(&m_idx) = self.row_id_to_master.get(row_id) else {
            return false;
        };
        if !self.master_rows[m_idx].enabled || !self.col_id_to_index.contains_key(col_id) {
            return false;
        }
        let next = GridCellKey::new(row_id, col_id);
        let changed = self.selected_cell.as_ref() != Some(&next);
        self.selected_cell = Some(next);
        changed
    }

    pub fn scroll_cell_into_view(&mut self, row_id: &str, col_id: &str) {
        if let Some(v_idx) = self.view_index_of_row(row_id) {
            let top = (v_idx as f64) * self.row_height_px;
            let bot = top + self.row_height_px;
            let vh = self.viewport_height_px.max(self.row_height_px);
            if top < self.scroll_y_px {
                self.scroll_y_px = top;
            } else if bot > self.scroll_y_px + vh {
                self.scroll_y_px = (bot - vh).max(0.0);
            }
            self.scroll_y_px = self.scroll_y_px.clamp(0.0, self.max_scroll_y_px());
        }
        if let Some((cx0, cw)) = self.column_x_span(col_id) {
            let cx1 = cx0 + cw;
            let vw = self.viewport_width_px.max(cw);
            if cx0 < self.scroll_x_px {
                self.scroll_x_px = cx0;
            } else if cx1 > self.scroll_x_px + vw {
                self.scroll_x_px = (cx1 - vw).max(0.0);
            }
            self.scroll_x_px = self.scroll_x_px.clamp(0.0, self.max_scroll_x_px());
        }
    }

    pub fn step_selection(&mut self, d_row: isize, d_col: isize) -> Option<GridCellKey> {
        if self.view_order.is_empty() || self.columns.is_empty() {
            return None;
        }
        let (cur_v, cur_c) = match &self.selected_cell {
            Some(sel) => (
                self.view_index_of_row(&sel.row_id).unwrap_or(0),
                self.col_id_to_index.get(&sel.col_id).copied().unwrap_or(0),
            ),
            None => (0, 0),
        };
        let next_c = (cur_c as isize + d_col).clamp(0, self.columns.len() as isize - 1) as usize;
        let mut cand_v =
            (cur_v as isize + d_row).clamp(0, self.view_order.len() as isize - 1) as usize;

        if !self.master_rows[self.view_order[cand_v]].enabled {
            let step: isize = if d_row >= 0 { 1 } else { -1 };
            let mut probe = cand_v as isize;
            while probe >= 0 && (probe as usize) < self.view_order.len() {
                if self.master_rows[self.view_order[probe as usize]].enabled {
                    cand_v = probe as usize;
                    break;
                }
                probe += step;
            }
            if !self.master_rows[self.view_order[cand_v]].enabled {
                return None;
            }
        }

        let row_id = self.master_rows[self.view_order[cand_v]].id.clone();
        let col_id = self.columns[next_c].id.clone();
        self.selected_cell = Some(GridCellKey::new(row_id.clone(), col_id.clone()));
        self.scroll_cell_into_view(&row_id, &col_id);
        self.selected_cell.clone()
    }

    /// Starts editing `(row_id, col_id)` pinned to its stable key and current `revision`.
    pub fn begin_edit(
        &mut self,
        row_id: &str,
        col_id: &str,
    ) -> Result<&GridEditSession, GridCommitError> {
        let Some(&c_idx) = self.col_id_to_index.get(col_id) else {
            return Err(GridCommitError::UnknownColumn(col_id.to_owned()));
        };
        if !self.columns[c_idx].editable {
            return Err(GridCommitError::ColumnReadOnly(col_id.to_owned()));
        };
        let Some(&m_idx) = self.row_id_to_master.get(row_id) else {
            return Err(GridCommitError::RowDeleted(row_id.to_owned()));
        };
        let row = &self.master_rows[m_idx];
        if !row.enabled {
            return Err(GridCommitError::RowDisabled(row_id.to_owned()));
        }
        let val = row.cells.get(c_idx).cloned().unwrap_or_default();
        self.selected_cell = Some(GridCellKey::new(row_id, col_id));
        self.edit_session = Some(GridEditSession {
            key: GridCellKey::new(row_id, col_id),
            expected_revision: row.revision,
            original_value: val.clone(),
            draft_value: val,
        });
        Ok(self.edit_session.as_ref().unwrap())
    }

    pub fn update_edit_draft(&mut self, draft: impl Into<String>) -> bool {
        let Some(ed) = self.edit_session.as_mut() else {
            return false;
        };
        ed.draft_value = draft.into();
        true
    }

    /// Cancels active edit (`Escape`) with zero mutation to `master_rows`!
    pub fn cancel_edit(&mut self) -> Option<GridCellKey> {
        self.edit_session.take().map(|s| s.key)
    }

    /// Commits the active edit strictly by `(RowId, ColumnId)` + `expected_revision`!
    /// - Even if `sort_by` moved `row_id` to a different screen mid-edit, mutates ONLY `row_id`!
    /// - If `row_id` was deleted or its `revision` changed concurrently, rejects cleanly without
    ///   touching any other row!
    pub fn commit_edit(&mut self, controlled: bool) -> Result<GridCellCommit, GridCommitError> {
        let Some(session) = self.edit_session.take() else {
            return Err(GridCommitError::NoActiveEdit);
        };
        let Some(&c_idx) = self.col_id_to_index.get(&session.key.col_id) else {
            return Err(GridCommitError::UnknownColumn(session.key.col_id));
        };
        if !self.columns[c_idx].editable {
            return Err(GridCommitError::ColumnReadOnly(session.key.col_id));
        }
        let Some(&m_idx) = self.row_id_to_master.get(&session.key.row_id) else {
            return Err(GridCommitError::RowDeleted(session.key.row_id));
        };
        let row = &mut self.master_rows[m_idx];
        if !row.enabled {
            return Err(GridCommitError::RowDisabled(session.key.row_id));
        }
        if row.revision != session.expected_revision {
            return Err(GridCommitError::RevisionConflict {
                row_id: session.key.row_id,
                expected: session.expected_revision,
                actual: row.revision,
            });
        }

        if row.cells.len() <= c_idx {
            row.cells.resize(c_idx + 1, String::new());
        }
        let old_val = row.cells[c_idx].clone();
        let prev_rev = row.revision;
        let new_rev = if !controlled && old_val != session.draft_value {
            row.cells[c_idx] = session.draft_value.clone();
            row.revision = row.revision.wrapping_add(1);
            row.revision
        } else {
            prev_rev
        };
        self.cell_errors
            .remove(&(session.key.row_id.clone(), session.key.col_id.clone()));
        if !controlled && self.sort_col_id.as_deref() == Some(session.key.col_id.as_str()) {
            self.recompute_view_order();
        }

        Ok(GridCellCommit {
            key: session.key,
            previous_revision: prev_rev,
            new_revision: new_rev,
            old_value: old_val,
            new_value: session.draft_value,
        })
    }

    /// Host failure write-back: reverts cell value (when matching `expected_revision`) and
    /// attaches a visible cell error keyed by `(RowId, ColumnId)`.
    pub fn rollback_failed_commit(
        &mut self,
        row_id: &str,
        col_id: &str,
        revert_value: impl Into<String>,
        error_message: Option<String>,
    ) -> bool {
        let Some(&m_idx) = self.row_id_to_master.get(row_id) else {
            return false;
        };
        let Some(&c_idx) = self.col_id_to_index.get(col_id) else {
            return false;
        };
        let row = &mut self.master_rows[m_idx];
        if row.cells.len() <= c_idx {
            row.cells.resize(c_idx + 1, String::new());
        }
        row.cells[c_idx] = revert_value.into();
        match error_message {
            Some(msg) if !msg.is_empty() => {
                self.cell_errors
                    .insert((row_id.to_owned(), col_id.to_owned()), msg);
            }
            _ => {
                self.cell_errors
                    .remove(&(row_id.to_owned(), col_id.to_owned()));
            }
        }
        self.recompute_view_order();
        true
    }

    /// Computes the bounded visible + overscan slice (`<= ~18` rows even for `10,000 × 12`!).
    pub fn compute_window(&self) -> GridVisibleWindow {
        let total_rows = self.view_order.len();
        let total_h = self.total_height_px();
        let total_w = self.total_width_px();
        let max_sx = self.max_scroll_x_px();
        let max_sy = self.max_scroll_y_px();
        let sx = self.scroll_x_px.clamp(0.0, max_sx);
        let sy = self.scroll_y_px.clamp(0.0, max_sy);

        if total_rows == 0 {
            return GridVisibleWindow {
                total_rows: 0,
                total_height_px: 0.0,
                total_width_px: total_w,
                scroll_x_px: sx,
                scroll_y_px: 0.0,
                max_scroll_x_px: max_sx,
                max_scroll_y_px: 0.0,
                mount_start: 0,
                mount_end: 0,
                mounted_rows: Vec::new(),
            };
        }

        let rh = self.row_height_px.max(16.0);
        let first_vis = ((sy / rh).floor() as usize).min(total_rows - 1);
        let last_vis = (((sy + self.viewport_height_px.max(rh) - 0.01) / rh).floor() as usize)
            .min(total_rows - 1)
            .max(first_vis);
        let mount_start = first_vis.saturating_sub(self.overscan_rows);
        let mount_end = (last_vis + 1 + self.overscan_rows).min(total_rows);

        let mut mounted_rows = Vec::with_capacity(mount_end - mount_start);
        for v_idx in mount_start..mount_end {
            let m_idx = self.view_order[v_idx];
            let r = &self.master_rows[m_idx];
            mounted_rows.push(GridMountedRow {
                view_index: v_idx,
                row_id: r.id.clone(),
                revision: r.revision,
                enabled: r.enabled,
                top_px: (v_idx as f64) * rh,
                cells: r.cells.clone(),
            });
        }

        GridVisibleWindow {
            total_rows,
            total_height_px: total_h,
            total_width_px: total_w,
            scroll_x_px: sx,
            scroll_y_px: sy,
            max_scroll_x_px: max_sx,
            max_scroll_y_px: max_sy,
            mount_start,
            mount_end,
            mounted_rows,
        }
    }
}

// ============================================================================
// K-039 KitPagination — 1-Indexed Host-Controlled Pagination, Loading Lock & Unknown-Total
// ============================================================================

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PaginationMetrics {
    pub button_height_px: u8,
    pub page_button_side_px: u8,
    pub radius_px: u8,
    pub gap_px: u8,
    pub font_px: f32,
}

impl PaginationMetrics {
    pub const TEMPLATE: &'static str = "KitPagination";
    pub const DEFAULT: Self = Self {
        button_height_px: 32,
        page_button_side_px: 32,
        radius_px: 10,
        gap_px: 4,
        font_px: 13.5,
    };
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PaginationSlot {
    Page(usize),
    Ellipsis,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PaginationRequest {
    pub epoch: u64,
    /// Explicitly 1-indexed (`page >= 1`).
    pub page: usize,
    pub page_size: usize,
}

#[derive(Clone, Debug)]
pub struct PaginationState {
    /// Strictly 1-indexed (`page >= 1`).
    page: usize,
    page_size: usize,
    /// `Some(total)` when total count is known; `None` when total is unknown (cursor/stream mode).
    total_items: Option<usize>,
    /// Used ONLY when `total_items.is_none()` — never guesses a fake last page!
    has_next_when_unknown: bool,
    loading: bool,
    next_epoch: u64,
    active_request: Option<PaginationRequest>,
}

impl Default for PaginationState {
    fn default() -> Self {
        Self::new_known(1, 10, 0)
    }
}

impl PaginationState {
    /// Creates a 1-indexed pagination state with a known total item count.
    pub fn new_known(page: usize, page_size: usize, total_items: usize) -> Self {
        let ps = page_size.max(1);
        let max_p = Self::compute_max_page(total_items, ps);
        Self {
            page: page.max(1).min(max_p),
            page_size: ps,
            total_items: Some(total_items),
            has_next_when_unknown: false,
            loading: false,
            next_epoch: 0,
            active_request: None,
        }
    }

    /// Creates a 1-indexed pagination state with an unknown total item count (`has_next` only).
    pub fn new_unknown(page: usize, page_size: usize, has_next: bool) -> Self {
        Self {
            page: page.max(1),
            page_size: page_size.max(1),
            total_items: None,
            has_next_when_unknown: has_next,
            loading: false,
            next_epoch: 0,
            active_request: None,
        }
    }

    pub fn compute_max_page(total_items: usize, page_size: usize) -> usize {
        let ps = page_size.max(1);
        if total_items == 0 {
            1
        } else {
            total_items.div_ceil(ps)
        }
    }

    /// Current confirmed 1-indexed page (`>= 1`).
    pub fn page(&self) -> usize {
        self.page
    }

    pub fn page_size(&self) -> usize {
        self.page_size
    }

    pub fn total_items(&self) -> Option<usize> {
        self.total_items
    }

    pub fn total_pages(&self) -> Option<usize> {
        self.total_items
            .map(|t| Self::compute_max_page(t, self.page_size))
    }

    pub fn is_loading(&self) -> bool {
        self.loading
    }

    pub fn active_request(&self) -> Option<PaginationRequest> {
        self.active_request
    }

    pub fn can_go_prev(&self) -> bool {
        !self.loading && self.page > 1
    }

    pub fn can_go_next(&self) -> bool {
        if self.loading {
            return false;
        }
        match self.total_pages() {
            Some(max_p) => self.page < max_p,
            None => self.has_next_when_unknown,
        }
    }

    /// Builds visible page slots:
    /// - Known total: `[1, ..., p-1, p, p+1, ..., last]` with `Ellipsis` gaps.
    /// - Unknown total: ONLY `[1..=current]` (with leading ellipsis if `page > 3`), NEVER guessing a fake last page!
    pub fn visible_slots(&self) -> Vec<PaginationSlot> {
        match self.total_pages() {
            None => {
                let mut out = Vec::new();
                if self.page <= 3 {
                    for p in 1..=self.page {
                        out.push(PaginationSlot::Page(p));
                    }
                } else {
                    out.push(PaginationSlot::Page(1));
                    out.push(PaginationSlot::Ellipsis);
                    out.push(PaginationSlot::Page(self.page - 1));
                    out.push(PaginationSlot::Page(self.page));
                }
                out
            }
            Some(max_p) => {
                if max_p <= 7 {
                    return (1..=max_p).map(PaginationSlot::Page).collect();
                }
                let mut out = Vec::with_capacity(7);
                out.push(PaginationSlot::Page(1));
                if self.page <= 4 {
                    for p in 2..=5 {
                        out.push(PaginationSlot::Page(p));
                    }
                    out.push(PaginationSlot::Ellipsis);
                } else if self.page + 3 >= max_p {
                    out.push(PaginationSlot::Ellipsis);
                    for p in (max_p - 4)..max_p {
                        out.push(PaginationSlot::Page(p));
                    }
                } else {
                    out.push(PaginationSlot::Ellipsis);
                    out.push(PaginationSlot::Page(self.page - 1));
                    out.push(PaginationSlot::Page(self.page));
                    out.push(PaginationSlot::Page(self.page + 1));
                    out.push(PaginationSlot::Ellipsis);
                }
                out.push(PaginationSlot::Page(max_p));
                out
            }
        }
    }

    fn issue_request(&mut self, target_page: usize, target_page_size: usize) -> PaginationRequest {
        self.next_epoch = self.next_epoch.wrapping_add(1).max(1);
        let req = PaginationRequest {
            epoch: self.next_epoch,
            page: target_page.max(1),
            page_size: target_page_size.max(1),
        };
        self.loading = true;
        self.active_request = Some(req);
        req
    }

    pub fn request_page(&mut self, target_page: usize) -> Option<PaginationRequest> {
        if self.loading || target_page < 1 || target_page == self.page {
            return None;
        }
        if let Some(max_p) = self.total_pages() {
            if target_page > max_p {
                return None;
            }
        } else if target_page > self.page + 1
            || (target_page == self.page + 1 && !self.has_next_when_unknown)
        {
            return None;
        }
        Some(self.issue_request(target_page, self.page_size))
    }

    pub fn request_prev(&mut self) -> Option<PaginationRequest> {
        if !self.can_go_prev() {
            return None;
        }
        self.request_page(self.page - 1)
    }

    pub fn request_next(&mut self) -> Option<PaginationRequest> {
        if !self.can_go_next() {
            return None;
        }
        self.request_page(self.page + 1)
    }

    /// Changes `page_size` while keeping the current first-row anchor `(old_page - 1) * old_size`.
    pub fn request_page_size(&mut self, new_page_size: usize) -> Option<PaginationRequest> {
        let next_ps = new_page_size.max(1);
        if self.loading || next_ps == self.page_size {
            return None;
        }
        let first_item_idx = (self.page - 1) * self.page_size;
        let mut target_page = (first_item_idx / next_ps) + 1;
        if let Some(total) = self.total_items {
            target_page = target_page.min(Self::compute_max_page(total, next_ps));
        }
        Some(self.issue_request(target_page, next_ps))
    }

    /// Updates `total_items` (e.g. after deleting the sole item on Page 3 of 21 items @ 10/page -> 20 items).
    /// If `self.page > new_max_page`, emits a fallback request to `new_max_page` **strictly ONCE**!
    pub fn reconcile_known_total(&mut self, new_total_items: usize) -> Option<PaginationRequest> {
        self.total_items = Some(new_total_items);
        let max_p = Self::compute_max_page(new_total_items, self.page_size);
        if self.page <= max_p {
            return None;
        }
        // Guard against duplicate fallback requests if already requesting `max_p`!
        if self.loading
            && self
                .active_request
                .is_some_and(|r| r.page == max_p && r.page_size == self.page_size)
        {
            return None;
        }
        Some(self.issue_request(max_p, self.page_size))
    }

    /// Applies an async page response ONLY when `epoch` matches the active in-flight request!
    /// Stale responses return `false` without overwriting `page` or `total_items`!
    pub fn complete_request(
        &mut self,
        epoch: u64,
        confirmed_page: usize,
        confirmed_page_size: usize,
        total_items: Option<usize>,
        has_next_when_unknown: bool,
    ) -> bool {
        let Some(active) = self.active_request else {
            return false;
        };
        if active.epoch != epoch {
            return false;
        }
        self.active_request = None;
        self.loading = false;
        self.page_size = confirmed_page_size.max(1);
        self.total_items = total_items;
        self.has_next_when_unknown = has_next_when_unknown;
        let max_p = self.total_pages().unwrap_or(usize::MAX);
        self.page = confirmed_page.max(1).min(max_p);
        true
    }

    /// Echo-free direct state sync from host (cancels any stale loading flag).
    pub fn sync_host_known(&mut self, page: usize, page_size: usize, total_items: usize) {
        let ps = page_size.max(1);
        let max_p = Self::compute_max_page(total_items, ps);
        self.page = page.max(1).min(max_p);
        self.page_size = ps;
        self.total_items = Some(total_items);
        self.has_next_when_unknown = false;
        self.loading = false;
        self.active_request = None;
    }

    pub fn sync_host_unknown(&mut self, page: usize, page_size: usize, has_next: bool) {
        self.page = page.max(1);
        self.page_size = page_size.max(1);
        self.total_items = None;
        self.has_next_when_unknown = has_next;
        self.loading = false;
        self.active_request = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn table_preserves_headers_when_empty_and_isolates_long_text_from_action_column() {
        let mut tbl = TableState::new();
        tbl.set_columns(vec![
            TableColumnSpec::new("id", "ID").with_weight(0.6),
            TableColumnSpec::new("desc", "Description").with_weight(2.0),
            TableColumnSpec::new("amount", "Amount")
                .with_weight(0.8)
                .with_align(TableAlign::Right),
        ]);
        // Empty table still keeps all 3 column headers!
        assert_eq!(tbl.columns().len(), 3);
        assert!(tbl.rows().is_empty());

        tbl.set_rows(vec![TableRowSpec::new(
            "r1",
            vec![
                "INV-001".to_owned(),
                "Very long multilingual description — 超长文本绝不能越界覆盖右侧操作列按钮"
                    .to_owned(),
                "$1,280.00".to_owned(),
            ],
        )
        .with_action(TableRowAction::new("inspect", "Inspect"))]);

        let (data_spans, act_span) = tbl.resolve_column_spans(520.0);
        assert_eq!(data_spans.len(), 3);
        let act = act_span.expect("action column span");
        let last_data_end = data_spans[2].x_px + data_spans[2].width_px;
        assert!(
            last_data_end <= act.x_px + 1e-6,
            "data columns overlapped action column: last_data_end={last_data_end}, act={act:?}"
        );
    }

    #[test]
    fn data_grid_10k_x_12_sort_mid_edit_mutates_only_r42_and_guards_delete_and_revision_conflict() {
        let mut grid = DataGridState::new();
        grid.set_viewport(640.0, 272.0);
        let cols: Vec<GridColumnSpec> = (0..12)
            .map(|c| {
                let spec = GridColumnSpec::new(format!("C{c}"), format!("Col {c}"), 110.0);
                if c == 0 {
                    spec.read_only()
                } else {
                    spec
                }
            })
            .collect();
        grid.try_set_columns(cols).unwrap();

        let rows: Vec<GridRowSpec> = (0..10_000)
            .map(|r| {
                let cells = (0..12)
                    .map(|c| {
                        if c == 1 {
                            format!("{}", 10_000 - r)
                        } else {
                            format!("R{r}_C{c}")
                        }
                    })
                    .collect();
                GridRowSpec::new(format!("R{r}"), cells)
            })
            .collect();
        grid.try_set_rows(rows).unwrap();

        let w0 = grid.compute_window();
        assert_eq!(w0.total_rows, 10_000);
        assert!(
            w0.mounted_rows.len() <= 16,
            "10k x 12 DataGrid mounted too many rows: {}",
            w0.mounted_rows.len()
        );

        // Read-only column C0 rejects edit.
        assert_eq!(
            grid.begin_edit("R42", "C0"),
            Err(GridCommitError::ColumnReadOnly("C0".to_owned()))
        );

        // 1. Begin editing R42 / C3, type draft, then SORT BY C1 Ascending so R42 moves to the far end (index 9957)!
        grid.begin_edit("R42", "C3").unwrap();
        assert!(grid.update_edit_draft("EDITED_R42_C3"));
        let old_row_at_42_after_sort = {
            assert!(grid.sort_by("C1", GridSortDirection::Ascending));
            // At visual index 42 now sits R9957 (NOT R42, which moved to visual index 9957!)
            assert_eq!(grid.view_index_of_row("R42"), Some(9957));
            grid.master_rows[grid.view_order[42]].id.clone()
        };
        assert_ne!(old_row_at_42_after_sort, "R42");

        // Confirming edit MUST mutate ONLY R42/C3 and leave `old_row_at_42_after_sort` untouched!
        let commit = grid.commit_edit(false).unwrap();
        assert_eq!(commit.key, GridCellKey::new("R42", "C3"));
        assert_eq!(grid.cell_value("R42", "C3"), Some("EDITED_R42_C3"));
        assert_eq!(
            grid.cell_value(&old_row_at_42_after_sort, "C3"),
            Some(format!("{old_row_at_42_after_sort}_C3").as_str())
        );

        // 2. Escape cancels active edit without mutating R42!
        grid.begin_edit("R42", "C3").unwrap();
        grid.update_edit_draft("DISCARD_ME");
        assert_eq!(grid.cancel_edit(), Some(GridCellKey::new("R42", "C3")));
        assert_eq!(grid.cell_value("R42", "C3"), Some("EDITED_R42_C3"));

        // 3. Concurrent revision conflict rejects commit without overwriting!
        grid.begin_edit("R42", "C3").unwrap();
        grid.update_edit_draft("STALE_DRAFT");
        assert!(grid.update_row_external("R42", "C3", "SERVER_V9", 9));
        assert_eq!(
            grid.commit_edit(false),
            Err(GridCommitError::RevisionConflict {
                row_id: "R42".to_owned(),
                expected: 2,
                actual: 9,
            })
        );
        assert_eq!(grid.cell_value("R42", "C3"), Some("SERVER_V9"));

        // 4. Deleting row mid-edit rejects with `RowDeleted` and NEVER writes to neighbor!
        grid.begin_edit("R42", "C3").unwrap();
        grid.update_edit_draft("GHOST_WRITE");
        assert!(grid.remove_row("R42"));
        assert_eq!(
            grid.commit_edit(false),
            Err(GridCommitError::RowDeleted("R42".to_owned()))
        );

        // 5. Column width resize clamps within bounds.
        assert_eq!(grid.resize_column("C2", 240.0), Some(240.0));
        assert_eq!(grid.resize_column("C2", 10.0), Some(56.0));
    }

    #[test]
    fn pagination_21_items_delete_sole_page3_requests_page2_once_locks_loading_and_guards_unknown_total(
    ) {
        // 1. 21 items @ 10/page, currently on Page 3 (`[21]`).
        let mut pg = PaginationState::new_known(3, 10, 21);
        assert_eq!(pg.page(), 3);
        assert_eq!(pg.total_pages(), Some(3));
        assert!(!pg.can_go_next());

        // Delete sole item on Page 3 -> 20 items (`max_page == 2`): MUST request Page 2 strictly ONCE!
        let req = pg.reconcile_known_total(20).expect("fallback to page 2");
        assert_eq!(req.page, 2);
        assert_eq!(req.page_size, 10);
        assert!(pg.is_loading());
        // Calling reconcile again or clicking prev/next while loading produces ZERO duplicate requests!
        assert_eq!(pg.reconcile_known_total(20), None);
        assert_eq!(pg.request_prev(), None);
        assert_eq!(pg.request_next(), None);

        // Stale epoch response is rejected without mutating page!
        assert!(!pg.complete_request(req.epoch + 77, 1, 10, Some(20), false));
        assert!(pg.is_loading());

        // Matching epoch completes transition to Page 2!
        assert!(pg.complete_request(req.epoch, 2, 10, Some(20), false));
        assert!(!pg.is_loading());
        assert_eq!(pg.page(), 2);

        // 2. Changing page_size from 10 -> 5 on Page 2 (first item zero-idx = 10) anchors to Page 3!
        let ps_req = pg.request_page_size(5).expect("page size change");
        assert_eq!(ps_req.page, 3);
        assert_eq!(ps_req.page_size, 5);
        assert!(pg.complete_request(ps_req.epoch, ps_req.page, 5, Some(20), false));
        assert_eq!(pg.page(), 3);

        // 3. Unknown total mode (`total_items == None`): never guesses a fake last page!
        let unk = PaginationState::new_unknown(2, 10, true);
        assert_eq!(unk.total_pages(), None);
        assert!(unk.can_go_prev());
        assert!(unk.can_go_next());
        assert_eq!(
            unk.visible_slots(),
            vec![PaginationSlot::Page(1), PaginationSlot::Page(2)]
        );
    }
}
