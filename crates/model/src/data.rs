//! GUI-independent data & virtualization models for v0.3 `data` controls
//! (`K-034 KitVirtualList` and `K-035 KitTreeView`), built with `#![forbid(unsafe_code)]`
//! and zero GUI, I/O, or clock dependencies.
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

// ============================================================================
// K-034 KitVirtualList — O(log N) Fenwick Variable-Height Prefix & Scroll Anchor
// ============================================================================

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct VirtualListMetrics {
    pub default_estimated_row_height_px: f64,
    pub min_row_height_px: f64,
    pub overscan_rows: usize,
    pub radius_px: u8,
    pub row_radius_px: u8,
    pub pad_px: u8,
    pub row_pad_x_px: u8,
    pub row_pad_y_px: u8,
    pub scrollbar_width_px: u8,
    pub title_font_px: f32,
    pub subtitle_font_px: f32,
}

impl VirtualListMetrics {
    pub const TEMPLATE: &'static str = "KitVirtualList";
    pub const DEFAULT: Self = Self {
        default_estimated_row_height_px: 40.0,
        min_row_height_px: 28.0,
        overscan_rows: 3,
        radius_px: 10,
        row_radius_px: 8,
        pad_px: 4,
        row_pad_x_px: 10,
        row_pad_y_px: 6,
        scrollbar_width_px: 6,
        title_font_px: 13.5,
        subtitle_font_px: 12.0,
    };
}

#[derive(Clone, Debug, PartialEq)]
pub struct VirtualRowSpec {
    pub id: String,
    pub title: String,
    pub subtitle: Option<String>,
    pub badge: Option<String>,
    pub estimated_height_px: Option<f64>,
    pub enabled: bool,
    pub validation_error: Option<String>,
}

impl VirtualRowSpec {
    pub fn new(id: impl Into<String>, title: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            subtitle: None,
            badge: None,
            estimated_height_px: None,
            enabled: true,
            validation_error: None,
        }
    }

    pub fn with_subtitle(mut self, subtitle: impl Into<String>) -> Self {
        self.subtitle = Some(subtitle.into());
        self
    }

    pub fn with_badge(mut self, badge: impl Into<String>) -> Self {
        self.badge = Some(badge.into());
        self
    }

    pub fn with_estimated_height(mut self, height_px: f64) -> Self {
        if height_px.is_finite() && height_px > 0.0 {
            self.estimated_height_px = Some(height_px);
        }
        self
    }

    pub fn with_error(mut self, err: impl Into<String>) -> Self {
        self.validation_error = Some(err.into());
        self
    }

    pub fn disabled(mut self) -> Self {
        self.enabled = false;
        self
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum VirtualListError {
    EmptyRowId,
    DuplicateRowId(String),
}

/// Logical scroll anchor tracking `(RowId, in_row_offset_px)` so head/tail insertions,
/// late variable-height growth, and font/layout re-measurements never jump visible content.
#[derive(Clone, Debug, PartialEq)]
pub struct ScrollAnchor {
    pub row_id: String,
    pub in_row_offset_px: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct MountedVirtualRow {
    pub index: usize,
    pub id: String,
    pub title: String,
    pub subtitle: Option<String>,
    pub badge: Option<String>,
    pub validation_error: Option<String>,
    pub enabled: bool,
    pub selected: bool,
    pub focused: bool,
    pub top_px: f64,
    pub height_px: f64,
    pub is_measured: bool,
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct VirtualWindow {
    pub total_rows: usize,
    pub total_height_px: f64,
    pub viewport_height_px: f64,
    pub scroll_y_px: f64,
    pub max_scroll_y_px: f64,
    pub first_visible_index: usize,
    pub last_visible_index: usize,
    pub mount_start_index: usize,
    pub mount_end_index: usize,
    pub focused_row_mounted: bool,
    pub mounted: Vec<MountedVirtualRow>,
}

/// 1-indexed Fenwick tree (Binary Indexed Tree) supporting `O(N)` construction,
/// `O(log N)` height updates, `O(log N)` prefix sum queries, and `O(log N)` binary-lifted
/// offset-to-index lookup across 10,000+ variable-height rows.
#[derive(Clone, Debug, Default)]
pub struct FenwickHeights {
    heights: Vec<f64>,
    bit: Vec<f64>,
}

impl FenwickHeights {
    pub fn from_heights(heights: Vec<f64>) -> Self {
        let n = heights.len();
        let mut bit = vec![0.0; n + 1];
        for i in 1..=n {
            bit[i] += heights[i - 1];
            let parent = i + i.isolate_lowest_one();
            if parent <= n {
                bit[parent] += bit[i];
            }
        }
        Self { heights, bit }
    }

    pub fn len(&self) -> usize {
        self.heights.len()
    }

    pub fn is_empty(&self) -> bool {
        self.heights.is_empty()
    }

    pub fn height_at(&self, index: usize) -> f64 {
        self.heights.get(index).copied().unwrap_or(0.0)
    }

    /// Offset of row `count` (`sum(heights[0..count])`) in `O(log N)`.
    pub fn prefix_sum(&self, count: usize) -> f64 {
        let mut idx = count.min(self.heights.len());
        let mut acc = 0.0;
        while idx > 0 {
            acc += self.bit[idx];
            idx &= idx - 1;
        }
        acc.max(0.0)
    }

    pub fn total_height(&self) -> f64 {
        self.prefix_sum(self.heights.len())
    }

    /// Updates `heights[index]` in `O(log N)` and returns `new_height - old_height`.
    pub fn update(&mut self, index: usize, new_height: f64) -> f64 {
        if index >= self.heights.len() || !new_height.is_finite() {
            return 0.0;
        }
        let clamped = new_height.max(1.0);
        let old = self.heights[index];
        let delta = clamped - old;
        if delta.abs() < 1e-6 {
            return 0.0;
        }
        self.heights[index] = clamped;
        let n = self.heights.len();
        let mut i = index + 1;
        while i <= n {
            self.bit[i] += delta;
            i += i.isolate_lowest_one();
        }
        delta
    }

    /// Finds the row index `i` whose `[top_i, top_i + h_i)` span contains `offset_y`
    /// (clamped to `0..len - 1`) in strictly `O(log N)` via Fenwick binary lifting.
    pub fn index_at_offset(&self, offset_y: f64) -> usize {
        let n = self.heights.len();
        if n <= 1 || !offset_y.is_finite() || offset_y <= 0.0 {
            return 0;
        }
        let total = self.total_height();
        if offset_y >= total {
            return n - 1;
        }
        let mut idx = 0usize;
        let mut acc = 0.0;
        let mut step = 1usize << (usize::BITS - 1 - n.leading_zeros());
        while step > 0 {
            let next = idx + step;
            if next <= n && acc + self.bit[next] <= offset_y {
                idx = next;
                acc += self.bit[next];
            }
            step >>= 1;
        }
        idx.min(n - 1)
    }
}

#[derive(Clone, Debug)]
pub struct VirtualListState {
    rows: Vec<VirtualRowSpec>,
    id_to_index: HashMap<String, usize>,
    measured_heights: HashMap<String, f64>,
    fenwick: FenwickHeights,
    estimated_row_height_px: f64,
    min_row_height_px: f64,
    overscan_rows: usize,
    viewport_height_px: f64,
    scroll_y_px: f64,
    anchor: Option<ScrollAnchor>,
    selected_id: Option<String>,
    focused_id: Option<String>,
    revision: u64,
}

impl Default for VirtualListState {
    fn default() -> Self {
        Self::new(
            VirtualListMetrics::DEFAULT.default_estimated_row_height_px,
            VirtualListMetrics::DEFAULT.overscan_rows,
        )
    }
}

impl VirtualListState {
    pub fn new(estimated_row_height_px: f64, overscan_rows: usize) -> Self {
        let est = if estimated_row_height_px.is_finite() && estimated_row_height_px >= 16.0 {
            estimated_row_height_px
        } else {
            VirtualListMetrics::DEFAULT.default_estimated_row_height_px
        };
        Self {
            rows: Vec::new(),
            id_to_index: HashMap::new(),
            measured_heights: HashMap::new(),
            fenwick: FenwickHeights::default(),
            estimated_row_height_px: est,
            min_row_height_px: VirtualListMetrics::DEFAULT.min_row_height_px,
            overscan_rows,
            viewport_height_px: 320.0,
            scroll_y_px: 0.0,
            anchor: None,
            selected_id: None,
            focused_id: None,
            revision: 0,
        }
    }

    pub fn revision(&self) -> u64 {
        self.revision
    }

    pub fn len(&self) -> usize {
        self.rows.len()
    }

    pub fn is_empty(&self) -> bool {
        self.rows.is_empty()
    }

    pub fn rows(&self) -> &[VirtualRowSpec] {
        &self.rows
    }

    pub fn row_by_id(&self, id: &str) -> Option<&VirtualRowSpec> {
        self.id_to_index.get(id).and_then(|&i| self.rows.get(i))
    }

    pub fn index_of_id(&self, id: &str) -> Option<usize> {
        self.id_to_index.get(id).copied()
    }

    pub fn scroll_y_px(&self) -> f64 {
        self.scroll_y_px
    }

    pub fn total_height_px(&self) -> f64 {
        self.fenwick.total_height()
    }

    pub fn viewport_height_px(&self) -> f64 {
        self.viewport_height_px
    }

    pub fn max_scroll_y_px(&self) -> f64 {
        (self.total_height_px() - self.viewport_height_px.max(0.0)).max(0.0)
    }

    pub fn anchor(&self) -> Option<&ScrollAnchor> {
        self.anchor.as_ref()
    }

    pub fn selected_id(&self) -> Option<&str> {
        self.selected_id.as_deref()
    }

    pub fn focused_id(&self) -> Option<&str> {
        self.focused_id.as_deref()
    }

    pub fn set_overscan_rows(&mut self, overscan: usize) {
        self.overscan_rows = overscan;
    }

    pub fn set_estimated_row_height(&mut self, estimated_px: f64) {
        if estimated_px.is_finite() && estimated_px >= 16.0 {
            self.estimated_row_height_px = estimated_px;
            self.rebuild_index_and_restore_anchor(None);
        }
    }

    pub fn set_viewport_height(&mut self, viewport_h: f64) {
        if viewport_h.is_finite() && viewport_h > 0.0 {
            self.viewport_height_px = viewport_h;
            let clamped = self.scroll_y_px.clamp(0.0, self.max_scroll_y_px());
            if (clamped - self.scroll_y_px).abs() > 1e-6 {
                self.scroll_y_px = clamped;
                self.refresh_anchor_from_scroll();
            }
        }
    }

    fn effective_height_for_spec(&self, spec: &VirtualRowSpec) -> f64 {
        if let Some(&m) = self.measured_heights.get(&spec.id) {
            return m.max(self.min_row_height_px);
        }
        if let Some(est) = spec.estimated_height_px {
            return est.max(self.min_row_height_px);
        }
        let extra = if spec.subtitle.as_ref().is_some_and(|s| !s.is_empty()) {
            18.0
        } else {
            0.0
        };
        let err_extra = if spec
            .validation_error
            .as_ref()
            .is_some_and(|e| !e.is_empty())
        {
            18.0
        } else {
            0.0
        };
        (self.estimated_row_height_px + extra + err_extra).max(self.min_row_height_px)
    }

    /// Validates and replaces all rows while preserving `ScrollAnchor (RowId, in_row_offset_px)`,
    /// `selected_id`, and `focused_id` whenever their stable `RowId`s remain present.
    pub fn try_set_rows(&mut self, rows: Vec<VirtualRowSpec>) -> Result<(), VirtualListError> {
        let mut seen = HashSet::with_capacity(rows.len());
        for r in &rows {
            let id = r.id.trim();
            if id.is_empty() {
                return Err(VirtualListError::EmptyRowId);
            }
            if !seen.insert(r.id.as_str()) {
                return Err(VirtualListError::DuplicateRowId(r.id.clone()));
            }
        }
        let fallback_idx = self
            .anchor
            .as_ref()
            .and_then(|a| self.id_to_index.get(&a.row_id).copied());
        self.rows = rows;
        self.revision = self.revision.wrapping_add(1);
        self.measured_heights
            .retain(|id, _| self.rows.iter().any(|r| r.id == *id));
        self.rebuild_index_and_restore_anchor(fallback_idx);
        Ok(())
    }

    /// Inserts rows at `at_index` (e.g. `0` for head insertion or `self.len()` for tail insertion)
    /// while holding the visible `ScrollAnchor` stationary!
    pub fn try_insert_rows(
        &mut self,
        at_index: usize,
        new_rows: Vec<VirtualRowSpec>,
    ) -> Result<(), VirtualListError> {
        if new_rows.is_empty() {
            return Ok(());
        }
        let mut batch_seen = HashSet::with_capacity(new_rows.len());
        for r in &new_rows {
            if r.id.trim().is_empty() {
                return Err(VirtualListError::EmptyRowId);
            }
            if self.id_to_index.contains_key(&r.id) || !batch_seen.insert(r.id.as_str()) {
                return Err(VirtualListError::DuplicateRowId(r.id.clone()));
            }
        }
        let pos = at_index.min(self.rows.len());
        self.rows.splice(pos..pos, new_rows);
        self.revision = self.revision.wrapping_add(1);
        self.rebuild_index_and_restore_anchor(Some(pos));
        Ok(())
    }

    /// Removes `row_id` and preserves anchor (falling back to nearest surviving neighbor if the
    /// anchor row itself was deleted).
    pub fn remove_row(&mut self, row_id: &str) -> bool {
        let Some(&idx) = self.id_to_index.get(row_id) else {
            return false;
        };
        self.rows.remove(idx);
        self.measured_heights.remove(row_id);
        self.revision = self.revision.wrapping_add(1);
        if self.selected_id.as_deref() == Some(row_id) {
            self.selected_id = self.nearest_enabled_at(idx);
        }
        if self.focused_id.as_deref() == Some(row_id) {
            self.focused_id = self.nearest_enabled_at(idx);
        }
        self.rebuild_index_and_restore_anchor(Some(idx));
        true
    }

    fn nearest_enabled_at(&self, idx: usize) -> Option<String> {
        if self.rows.is_empty() {
            return None;
        }
        let clamped = idx.min(self.rows.len() - 1);
        self.rows[clamped..]
            .iter()
            .find(|r| r.enabled)
            .or_else(|| self.rows[..clamped].iter().rev().find(|r| r.enabled))
            .map(|r| r.id.clone())
    }

    fn rebuild_index_and_restore_anchor(&mut self, fallback_index: Option<usize>) {
        self.id_to_index.clear();
        self.id_to_index.reserve(self.rows.len());
        let mut heights = Vec::with_capacity(self.rows.len());
        for (i, r) in self.rows.iter().enumerate() {
            self.id_to_index.insert(r.id.clone(), i);
            heights.push(self.effective_height_for_spec(r));
        }
        self.fenwick = FenwickHeights::from_heights(heights);

        if let Some(sel) = self.selected_id.as_deref() {
            if !self.id_to_index.contains_key(sel) {
                self.selected_id = None;
            }
        }
        if let Some(foc) = self.focused_id.as_deref() {
            if !self
                .id_to_index
                .get(foc)
                .is_some_and(|&i| self.rows[i].enabled)
            {
                self.focused_id = None;
            }
        }

        if self.rows.is_empty() {
            self.scroll_y_px = 0.0;
            self.anchor = None;
            return;
        }

        if let Some(prev_anchor) = self.anchor.clone() {
            if let Some(&idx) = self.id_to_index.get(&prev_anchor.row_id) {
                let row_top = self.fenwick.prefix_sum(idx);
                let row_h = self.fenwick.height_at(idx);
                let in_row = prev_anchor
                    .in_row_offset_px
                    .clamp(0.0, (row_h - 0.5).max(0.0));
                self.scroll_y_px = (row_top + in_row).clamp(0.0, self.max_scroll_y_px());
                self.refresh_anchor_from_scroll();
                return;
            }
        }

        if let Some(fb) = fallback_index {
            let idx = fb.min(self.rows.len() - 1);
            let row_top = self.fenwick.prefix_sum(idx);
            self.scroll_y_px = row_top.clamp(0.0, self.max_scroll_y_px());
        } else {
            self.scroll_y_px = self.scroll_y_px.clamp(0.0, self.max_scroll_y_px());
        }
        self.refresh_anchor_from_scroll();
    }

    fn refresh_anchor_from_scroll(&mut self) {
        if self.rows.is_empty() {
            self.anchor = None;
            return;
        }
        let idx = self.fenwick.index_at_offset(self.scroll_y_px);
        let row_top = self.fenwick.prefix_sum(idx);
        let in_row = (self.scroll_y_px - row_top).max(0.0);
        self.anchor = Some(ScrollAnchor {
            row_id: self.rows[idx].id.clone(),
            in_row_offset_px: in_row,
        });
    }

    /// Scrolls to an absolute logical pixel offset and updates `ScrollAnchor`.
    pub fn scroll_to(&mut self, scroll_y_px: f64) -> bool {
        if !scroll_y_px.is_finite() {
            return false;
        }
        let next = scroll_y_px.clamp(0.0, self.max_scroll_y_px());
        let changed = (next - self.scroll_y_px).abs() > 1e-4;
        self.scroll_y_px = next;
        self.refresh_anchor_from_scroll();
        changed
    }

    pub fn scroll_by(&mut self, delta_y_px: f64) -> bool {
        if !delta_y_px.is_finite() {
            return false;
        }
        self.scroll_to(self.scroll_y_px + delta_y_px)
    }

    /// Scrolls so `row_id` sits at the top of the viewport (`+ in_row_offset_px`) and sets `ScrollAnchor`.
    pub fn scroll_to_row_offset(&mut self, row_id: &str, in_row_offset_px: f64) -> bool {
        let Some(&idx) = self.id_to_index.get(row_id) else {
            return false;
        };
        let top = self.fenwick.prefix_sum(idx);
        let h = self.fenwick.height_at(idx);
        let off = if in_row_offset_px.is_finite() {
            in_row_offset_px.clamp(0.0, (h - 0.5).max(0.0))
        } else {
            0.0
        };
        self.scroll_to(top + off)
    }

    /// Scrolls `row_id` minimally into the visible viewport and updates `ScrollAnchor`.
    pub fn scroll_row_into_view(&mut self, row_id: &str) -> bool {
        let Some(&idx) = self.id_to_index.get(row_id) else {
            return false;
        };
        let top = self.fenwick.prefix_sum(idx);
        let h = self.fenwick.height_at(idx);
        let bot = top + h;
        let view_h = self.viewport_height_px.max(1.0);
        let next = if top < self.scroll_y_px {
            top
        } else if bot > self.scroll_y_px + view_h {
            (bot - view_h).max(0.0)
        } else {
            self.scroll_y_px
        };
        self.scroll_to(next)
    }

    /// Records the actual measured height of `row_id` (e.g. after multiline text wrap or late
    /// media arrival), updating the Fenwick prefix tree in `O(log N)` while holding the
    /// current `ScrollAnchor (RowId, in_row_offset_px)` rock-steady!
    pub fn record_measured_height(&mut self, row_id: &str, measured_height_px: f64) -> bool {
        if !measured_height_px.is_finite() || measured_height_px <= 0.0 {
            return false;
        }
        let Some(&idx) = self.id_to_index.get(row_id) else {
            return false;
        };
        let clamped_h = measured_height_px.max(self.min_row_height_px);
        if self
            .measured_heights
            .get(row_id)
            .is_some_and(|&prev| (prev - clamped_h).abs() < 0.25)
        {
            return false;
        }
        self.measured_heights.insert(row_id.to_owned(), clamped_h);
        let delta = self.fenwick.update(idx, clamped_h);
        if delta.abs() < 1e-6 {
            return false;
        }
        // Re-resolve scroll_y from anchor so growth above `anchor.row_id` never shifts viewport!
        if let Some(anc) = self.anchor.clone() {
            if let Some(&anc_idx) = self.id_to_index.get(&anc.row_id) {
                let anc_top = self.fenwick.prefix_sum(anc_idx);
                let anc_h = self.fenwick.height_at(anc_idx);
                let in_row = anc.in_row_offset_px.clamp(0.0, (anc_h - 0.5).max(0.0));
                self.scroll_y_px = (anc_top + in_row).clamp(0.0, self.max_scroll_y_px());
                self.refresh_anchor_from_scroll();
            }
        }
        true
    }

    /// Invalidates cached row measurements on container-width or font-size changes while
    /// preserving the current `ScrollAnchor`.
    pub fn invalidate_measurements_for_layout_change(&mut self) {
        if self.measured_heights.is_empty() {
            return;
        }
        self.measured_heights.clear();
        self.rebuild_index_and_restore_anchor(None);
    }

    /// Echo-free programmatic selection setter.
    pub fn set_selected_id(&mut self, id: Option<&str>) -> bool {
        match id {
            None => {
                let changed = self.selected_id.is_some();
                self.selected_id = None;
                changed
            }
            Some(target) => {
                let Some(&idx) = self.id_to_index.get(target) else {
                    return false;
                };
                let changed = self.selected_id.as_deref() != Some(target);
                self.selected_id = Some(self.rows[idx].id.clone());
                if self.rows[idx].enabled && self.focused_id.is_none() {
                    self.focused_id = Some(self.rows[idx].id.clone());
                }
                changed
            }
        }
    }

    /// User selection intent (rejects disabled or unknown rows).
    pub fn select_user(&mut self, id: &str, controlled: bool) -> Option<String> {
        let &idx = self.id_to_index.get(id)?;
        if !self.rows[idx].enabled {
            return None;
        }
        self.focused_id = Some(self.rows[idx].id.clone());
        if self.selected_id.as_deref() == Some(id) {
            return None;
        }
        if !controlled {
            self.selected_id = Some(self.rows[idx].id.clone());
        }
        Some(self.rows[idx].id.clone())
    }

    pub fn set_focused_id(&mut self, id: Option<&str>) -> bool {
        match id {
            None => {
                let changed = self.focused_id.is_some();
                self.focused_id = None;
                changed
            }
            Some(target) => {
                let Some(&idx) = self.id_to_index.get(target) else {
                    return false;
                };
                if !self.rows[idx].enabled {
                    return false;
                }
                let changed = self.focused_id.as_deref() != Some(target);
                self.focused_id = Some(self.rows[idx].id.clone());
                changed
            }
        }
    }

    pub fn set_row_validation_error(&mut self, row_id: &str, error: Option<String>) -> bool {
        let Some(&idx) = self.id_to_index.get(row_id) else {
            return false;
        };
        if self.rows[idx].validation_error == error {
            return false;
        }
        self.rows[idx].validation_error = error;
        if !self.measured_heights.contains_key(row_id) {
            let new_est = self.effective_height_for_spec(&self.rows[idx]);
            let _ = self.fenwick.update(idx, new_est);
        }
        true
    }

    /// Steps keyboard focus across enabled rows (`ArrowDown` / `ArrowUp` / `PageDown` / `PageUp` / `Home` / `End`)
    /// and scrolls the newly focused row into view!
    pub fn step_focus(&mut self, delta: isize) -> Option<String> {
        if self.rows.is_empty() || !self.rows.iter().any(|r| r.enabled) {
            return None;
        }
        let start_idx = self
            .focused_id
            .as_deref()
            .or(self.selected_id.as_deref())
            .and_then(|id| self.id_to_index.get(id).copied());

        let len = self.rows.len();
        let target_idx = match start_idx {
            None => {
                if delta >= 0 {
                    self.rows.iter().position(|r| r.enabled)?
                } else {
                    self.rows.iter().rposition(|r| r.enabled)?
                }
            }
            Some(cur) => {
                if delta == 0 {
                    if self.rows[cur].enabled {
                        cur
                    } else {
                        self.rows.iter().position(|r| r.enabled)?
                    }
                } else if delta > 0 {
                    let mut idx = cur;
                    let mut rem = delta as usize;
                    while rem > 0 && idx + 1 < len {
                        if let Some(next_rel) = self.rows[idx + 1..].iter().position(|r| r.enabled)
                        {
                            idx = idx + 1 + next_rel;
                            rem -= 1;
                        } else {
                            break;
                        }
                    }
                    idx
                } else {
                    let mut idx = cur;
                    let mut rem = delta.unsigned_abs();
                    while rem > 0 && idx > 0 {
                        if let Some(prev_rel) = self.rows[..idx].iter().rposition(|r| r.enabled) {
                            idx = prev_rel;
                            rem -= 1;
                        } else {
                            break;
                        }
                    }
                    idx
                }
            }
        };

        if !self.rows[target_idx].enabled {
            return None;
        }
        let id = self.rows[target_idx].id.clone();
        self.focused_id = Some(id.clone());
        let _ = self.scroll_row_into_view(&id);
        Some(id)
    }

    /// Computes the strictly bounded `[mount_start..mount_end)` slice of rows to mount for
    /// the current viewport + overscan window in `O(log N + mounted_count)`.
    pub fn compute_window(&self) -> VirtualWindow {
        let total_rows = self.rows.len();
        let total_h = self.total_height_px();
        let view_h = self.viewport_height_px.max(1.0);
        let max_scroll = self.max_scroll_y_px();
        let scroll_y = self.scroll_y_px.clamp(0.0, max_scroll);

        if total_rows == 0 {
            return VirtualWindow {
                total_rows: 0,
                total_height_px: 0.0,
                viewport_height_px: view_h,
                scroll_y_px: 0.0,
                max_scroll_y_px: 0.0,
                first_visible_index: 0,
                last_visible_index: 0,
                mount_start_index: 0,
                mount_end_index: 0,
                focused_row_mounted: false,
                mounted: Vec::new(),
            };
        }

        let first_vis = self.fenwick.index_at_offset(scroll_y);
        let end_y = (scroll_y + view_h - 0.01).max(scroll_y);
        let last_vis = self.fenwick.index_at_offset(end_y).max(first_vis);

        let mount_start = first_vis.saturating_sub(self.overscan_rows);
        let mount_end = (last_vis + 1 + self.overscan_rows).min(total_rows);

        let mut cur_top = self.fenwick.prefix_sum(mount_start);
        let mut mounted = Vec::with_capacity(mount_end - mount_start);
        let mut focused_mounted = false;

        for idx in mount_start..mount_end {
            let spec = &self.rows[idx];
            let h = self.fenwick.height_at(idx);
            let is_focused = spec.enabled && self.focused_id.as_deref() == Some(spec.id.as_str());
            if is_focused {
                focused_mounted = true;
            }
            mounted.push(MountedVirtualRow {
                index: idx,
                id: spec.id.clone(),
                title: spec.title.clone(),
                subtitle: spec.subtitle.clone(),
                badge: spec.badge.clone(),
                validation_error: spec.validation_error.clone(),
                enabled: spec.enabled,
                selected: self.selected_id.as_deref() == Some(spec.id.as_str()),
                focused: is_focused,
                top_px: cur_top,
                height_px: h,
                is_measured: self.measured_heights.contains_key(&spec.id),
            });
            cur_top += h;
        }

        VirtualWindow {
            total_rows,
            total_height_px: total_h,
            viewport_height_px: view_h,
            scroll_y_px: scroll_y,
            max_scroll_y_px: max_scroll,
            first_visible_index: first_vis,
            last_visible_index: last_vis,
            mount_start_index: mount_start,
            mount_end_index: mount_end,
            focused_row_mounted: focused_mounted,
            mounted,
        }
    }
}

// ============================================================================
// K-035 KitTreeView — Separated Expand/Select, Async Subtree Epoch & NodeId Reorder
// ============================================================================

pub const MAX_TREE_DEPTH: usize = 128;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TreeViewMetrics {
    pub row_height_px: u8,
    pub indent_per_level_px: u8,
    pub base_pad_x_px: u8,
    pub pad_px: u8,
    pub radius_px: u8,
    pub row_radius_px: u8,
    pub chevron_px: u8,
    pub icon_px: u8,
    pub font_px: f32,
}

impl TreeViewMetrics {
    pub const TEMPLATE: &'static str = "KitTreeView";
    pub const DEFAULT: Self = Self {
        row_height_px: 30,
        indent_per_level_px: 16,
        base_pad_x_px: 8,
        pad_px: 4,
        radius_px: 10,
        row_radius_px: 7,
        chevron_px: 14,
        icon_px: 15,
        font_px: 13.5,
    };
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TreeNodeSpec {
    pub id: String,
    pub parent_id: Option<String>,
    pub label: String,
    pub badge: Option<String>,
    pub is_folder: bool,
    /// When `true`, expanding this folder before children are loaded enters `Loading { epoch }`
    /// and requests async children from the host.
    pub lazy_children: bool,
    pub enabled: bool,
}

impl TreeNodeSpec {
    pub fn folder(
        id: impl Into<String>,
        parent_id: Option<&str>,
        label: impl Into<String>,
    ) -> Self {
        Self {
            id: id.into(),
            parent_id: parent_id.map(str::to_owned),
            label: label.into(),
            badge: None,
            is_folder: true,
            lazy_children: false,
            enabled: true,
        }
    }

    pub fn lazy_folder(
        id: impl Into<String>,
        parent_id: Option<&str>,
        label: impl Into<String>,
    ) -> Self {
        Self {
            lazy_children: true,
            ..Self::folder(id, parent_id, label)
        }
    }

    pub fn leaf(id: impl Into<String>, parent_id: Option<&str>, label: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            parent_id: parent_id.map(str::to_owned),
            label: label.into(),
            badge: None,
            is_folder: false,
            lazy_children: false,
            enabled: true,
        }
    }

    pub fn with_badge(mut self, badge: impl Into<String>) -> Self {
        self.badge = Some(badge.into());
        self
    }

    pub fn disabled(mut self) -> Self {
        self.enabled = false;
        self
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub enum TreeLoadState {
    #[default]
    Ready,
    Loading {
        epoch: u64,
    },
    Error {
        message: String,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TreeDataError {
    EmptyNodeId,
    DuplicateNodeId(String),
    UnknownParent { node_id: String, parent_id: String },
    ParentNotFolder { node_id: String, parent_id: String },
    CycleDetected(String),
    DepthExceeded(String),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TreeMoveError {
    UnknownNode(String),
    UnknownParent(String),
    ParentNotFolder(String),
    WouldCreateCycle,
    DepthExceeded,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TreeExpandOutcome {
    Unchanged,
    Expanded,
    NeedsLazyLoad { node_id: String, epoch: u64 },
    Collapsed { focus_retreated_to: Option<String> },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TreeKeyAction {
    None,
    FocusMoved(String),
    Activated(String),
    Expanded(String),
    NeedsLazyLoad {
        node_id: String,
        epoch: u64,
    },
    Collapsed {
        node_id: String,
        focus_retreated_to: Option<String>,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FlatTreeRow {
    pub id: String,
    pub parent_id: Option<String>,
    pub label: String,
    pub badge: Option<String>,
    pub accessible_path: String,
    pub depth: usize,
    pub is_folder: bool,
    pub has_expand_affordance: bool,
    pub expanded: bool,
    pub selected: bool,
    pub focused: bool,
    pub enabled: bool,
    pub child_count: usize,
    pub load_state: TreeLoadState,
}

#[derive(Clone, Debug)]
struct StoredNode {
    spec: TreeNodeSpec,
    children: Vec<String>,
    lazy_loaded: bool,
    load_state: TreeLoadState,
}

#[derive(Clone, Debug, Default)]
pub struct TreeViewState {
    nodes: BTreeMap<String, StoredNode>,
    roots: Vec<String>,
    expanded_ids: BTreeSet<String>,
    selected_id: Option<String>,
    focused_id: Option<String>,
    flat_rows: Vec<FlatTreeRow>,
    next_epoch: u64,
}

impl TreeViewState {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn node_count(&self) -> usize {
        self.nodes.len()
    }

    pub fn is_empty(&self) -> bool {
        self.nodes.is_empty()
    }

    pub fn visible_rows(&self) -> &[FlatTreeRow] {
        &self.flat_rows
    }

    pub fn expanded_ids(&self) -> &BTreeSet<String> {
        &self.expanded_ids
    }

    pub fn is_expanded(&self, id: &str) -> bool {
        self.expanded_ids.contains(id)
    }

    pub fn selected_id(&self) -> Option<&str> {
        self.selected_id.as_deref()
    }

    pub fn focused_id(&self) -> Option<&str> {
        self.focused_id.as_deref()
    }

    pub fn load_state(&self, id: &str) -> Option<&TreeLoadState> {
        self.nodes.get(id).map(|n| &n.load_state)
    }

    fn alloc_epoch(&mut self) -> u64 {
        self.next_epoch = self.next_epoch.wrapping_add(1).max(1);
        self.next_epoch
    }

    /// Validates IDs, parent existence, folder-parent rules, cycles, and depth (`<= MAX_TREE_DEPTH`),
    /// then replaces the tree while preserving separated `expanded_ids`, `selected_id`, and `focused_id`.
    pub fn try_set_nodes(&mut self, specs: Vec<TreeNodeSpec>) -> Result<(), TreeDataError> {
        let mut map: BTreeMap<String, StoredNode> = BTreeMap::new();
        let mut order: Vec<String> = Vec::with_capacity(specs.len());

        for spec in specs {
            if spec.id.trim().is_empty() {
                return Err(TreeDataError::EmptyNodeId);
            }
            if map.contains_key(&spec.id) {
                return Err(TreeDataError::DuplicateNodeId(spec.id));
            }
            order.push(spec.id.clone());
            map.insert(
                spec.id.clone(),
                StoredNode {
                    spec,
                    children: Vec::new(),
                    lazy_loaded: false,
                    load_state: TreeLoadState::Ready,
                },
            );
        }

        // Validate parent links & cycles before mutating `self`!
        let mut roots = Vec::new();
        for id in &order {
            let parent_opt = map[id].spec.parent_id.clone();
            if let Some(pid) = parent_opt {
                let Some(pnode) = map.get(&pid) else {
                    return Err(TreeDataError::UnknownParent {
                        node_id: id.clone(),
                        parent_id: pid,
                    });
                };
                if !pnode.spec.is_folder {
                    return Err(TreeDataError::ParentNotFolder {
                        node_id: id.clone(),
                        parent_id: pid,
                    });
                }
                // Walk ancestors to detect self-parent or multi-hop cycle and enforce depth cap!
                let mut cur = Some(pid.as_str());
                let mut depth = 0usize;
                while let Some(anc) = cur {
                    if anc == id.as_str() {
                        return Err(TreeDataError::CycleDetected(id.clone()));
                    }
                    depth += 1;
                    if depth > MAX_TREE_DEPTH {
                        return Err(TreeDataError::DepthExceeded(id.clone()));
                    }
                    cur = map.get(anc).and_then(|n| n.spec.parent_id.as_deref());
                }
                map.get_mut(&pid).unwrap().children.push(id.clone());
            } else {
                roots.push(id.clone());
            }
        }

        // If a lazy folder already received initial children in `specs`, mark `lazy_loaded = true`.
        for node in map.values_mut() {
            if !node.children.is_empty() {
                node.lazy_loaded = true;
            }
        }

        let _ = self.alloc_epoch();
        self.nodes = map;
        self.roots = roots;
        self.expanded_ids
            .retain(|id| self.nodes.get(id).is_some_and(|n| n.spec.is_folder));
        if self
            .selected_id
            .as_deref()
            .is_some_and(|id| !self.nodes.contains_key(id))
        {
            self.selected_id = None;
        }
        if self
            .focused_id
            .as_deref()
            .is_some_and(|id| !self.nodes.get(id).is_some_and(|n| n.spec.enabled))
        {
            self.focused_id = None;
        }
        self.rebuild_flat_rows();
        // If `focused_id` ended up hidden inside a collapsed ancestor, retreat focus to its
        // nearest visible ancestor!
        self.reconcile_hidden_focus();
        Ok(())
    }

    fn is_strict_descendant(&self, candidate_id: &str, ancestor_id: &str) -> bool {
        if candidate_id == ancestor_id {
            return false;
        }
        let mut cur = self
            .nodes
            .get(candidate_id)
            .and_then(|n| n.spec.parent_id.as_deref());
        let mut guard = 0usize;
        while let Some(pid) = cur {
            if pid == ancestor_id {
                return true;
            }
            guard += 1;
            if guard > MAX_TREE_DEPTH {
                break;
            }
            cur = self
                .nodes
                .get(pid)
                .and_then(|n| n.spec.parent_id.as_deref());
        }
        false
    }

    fn depth_of(&self, id: &str) -> usize {
        let mut cur = self.nodes.get(id).and_then(|n| n.spec.parent_id.as_deref());
        let mut depth = 0usize;
        while let Some(pid) = cur {
            depth += 1;
            if depth > MAX_TREE_DEPTH {
                break;
            }
            cur = self
                .nodes
                .get(pid)
                .and_then(|n| n.spec.parent_id.as_deref());
        }
        depth
    }

    fn max_subtree_relative_depth(&self, root_id: &str) -> usize {
        let mut max_rel = 0usize;
        let mut stack = vec![(root_id, 0usize)];
        while let Some((cid, rel)) = stack.pop() {
            max_rel = max_rel.max(rel);
            if rel >= MAX_TREE_DEPTH {
                continue;
            }
            if let Some(node) = self.nodes.get(cid) {
                for ch in &node.children {
                    stack.push((ch.as_str(), rel + 1));
                }
            }
        }
        max_rel
    }

    fn sync_selection_and_focus_flags(&mut self) {
        let sel = self.selected_id.as_deref();
        let foc = self.focused_id.as_deref();
        for row in &mut self.flat_rows {
            row.selected = sel == Some(row.id.as_str());
            row.focused = row.enabled && foc == Some(row.id.as_str());
        }
    }

    fn reconcile_hidden_focus(&mut self) -> Option<String> {
        let foc = self.focused_id.clone()?;
        if self.flat_rows.iter().any(|r| r.id == foc && r.enabled) {
            return None;
        }
        // Walk ancestors of `foc` to find the deepest visible enabled ancestor!
        let mut cur = self.nodes.get(&foc).and_then(|n| n.spec.parent_id.clone());
        let mut guard = 0usize;
        while let Some(pid) = cur {
            if self.flat_rows.iter().any(|r| r.id == pid && r.enabled) {
                self.focused_id = Some(pid.clone());
                self.sync_selection_and_focus_flags();
                return Some(pid);
            }
            guard += 1;
            if guard > MAX_TREE_DEPTH {
                break;
            }
            cur = self.nodes.get(&pid).and_then(|n| n.spec.parent_id.clone());
        }
        self.focused_id = self
            .flat_rows
            .iter()
            .find(|r| r.enabled)
            .map(|r| r.id.clone());
        self.sync_selection_and_focus_flags();
        self.focused_id.clone()
    }

    fn rebuild_flat_rows(&mut self) {
        self.flat_rows.clear();
        // Iterative explicit stack (`(node_id, depth, ancestor_path_prefix)`): zero recursion!
        let mut stack: Vec<(String, usize, String)> = self
            .roots
            .iter()
            .rev()
            .map(|id| (id.clone(), 0usize, String::new()))
            .collect();

        let mut visited = HashSet::with_capacity(self.nodes.len());
        while let Some((id, depth, prefix)) = stack.pop() {
            if depth > MAX_TREE_DEPTH || !visited.insert(id.clone()) {
                continue;
            }
            let Some(node) = self.nodes.get(&id) else {
                continue;
            };
            let full_path = if prefix.is_empty() {
                node.spec.label.clone()
            } else {
                format!("{prefix} / {}", node.spec.label)
            };
            let has_affordance = node.spec.is_folder
                && (!node.children.is_empty() || (node.spec.lazy_children && !node.lazy_loaded));
            let is_exp = node.spec.is_folder && self.expanded_ids.contains(&id);
            let is_sel = self.selected_id.as_deref() == Some(id.as_str());
            let is_foc = node.spec.enabled && self.focused_id.as_deref() == Some(id.as_str());

            self.flat_rows.push(FlatTreeRow {
                id: id.clone(),
                parent_id: node.spec.parent_id.clone(),
                label: node.spec.label.clone(),
                badge: node.spec.badge.clone(),
                accessible_path: full_path.clone(),
                depth,
                is_folder: node.spec.is_folder,
                has_expand_affordance: has_affordance,
                expanded: is_exp,
                selected: is_sel,
                focused: is_foc,
                enabled: node.spec.enabled,
                child_count: node.children.len(),
                load_state: node.load_state.clone(),
            });

            if is_exp {
                for child_id in node.children.iter().rev() {
                    stack.push((child_id.clone(), depth + 1, full_path.clone()));
                }
            }
        }
    }

    /// Expands `node_id` without altering `selected_id` (separated expand & selection!).
    /// If `node_id` is a lazy unloaded folder (or retrying from `Error`), allocates a fresh
    /// `epoch` and returns `TreeExpandOutcome::NeedsLazyLoad { node_id, epoch }`.
    pub fn expand_node(&mut self, node_id: &str) -> TreeExpandOutcome {
        let Some(is_folder) = self
            .nodes
            .get(node_id)
            .map(|n| n.spec.is_folder && n.spec.enabled)
        else {
            return TreeExpandOutcome::Unchanged;
        };
        if !is_folder {
            return TreeExpandOutcome::Unchanged;
        }
        let needs_lazy = self.nodes.get(node_id).is_some_and(|n| {
            n.spec.lazy_children
                && !n.lazy_loaded
                && !matches!(n.load_state, TreeLoadState::Loading { .. })
        });
        let inserted = self.expanded_ids.insert(node_id.to_owned());
        if needs_lazy {
            let epoch = self.alloc_epoch();
            if let Some(n) = self.nodes.get_mut(node_id) {
                n.load_state = TreeLoadState::Loading { epoch };
            }
            self.rebuild_flat_rows();
            return TreeExpandOutcome::NeedsLazyLoad {
                node_id: node_id.to_owned(),
                epoch,
            };
        }
        if inserted {
            self.rebuild_flat_rows();
            TreeExpandOutcome::Expanded
        } else {
            TreeExpandOutcome::Unchanged
        }
    }

    /// Retries a failed lazy load on `node_id` without infinite recursion.
    pub fn retry_lazy_load(&mut self, node_id: &str) -> Option<u64> {
        let is_err = self.nodes.get(node_id).is_some_and(|n| {
            n.spec.is_folder
                && n.spec.enabled
                && n.spec.lazy_children
                && !n.lazy_loaded
                && matches!(n.load_state, TreeLoadState::Error { .. })
        });
        if !is_err {
            return None;
        }
        self.expanded_ids.insert(node_id.to_owned());
        let epoch = self.alloc_epoch();
        if let Some(n) = self.nodes.get_mut(node_id) {
            n.load_state = TreeLoadState::Loading { epoch };
        }
        self.rebuild_flat_rows();
        Some(epoch)
    }

    /// Collapses `node_id`. Preserves `selected_id` even if inside the collapsed branch, while
    /// immediately retreating `focused_id` to `node_id` when `focused_id` was inside that branch!
    pub fn collapse_node(&mut self, node_id: &str) -> TreeExpandOutcome {
        if !self.expanded_ids.remove(node_id) {
            return TreeExpandOutcome::Unchanged;
        }
        let mut retreated = None;
        if let Some(cur_foc) = self.focused_id.clone() {
            if self.is_strict_descendant(&cur_foc, node_id)
                && self.nodes.get(node_id).is_some_and(|n| n.spec.enabled)
            {
                self.focused_id = Some(node_id.to_owned());
                retreated = Some(node_id.to_owned());
            }
        }
        self.rebuild_flat_rows();
        if retreated.is_none() {
            retreated = self.reconcile_hidden_focus();
        }
        TreeExpandOutcome::Collapsed {
            focus_retreated_to: retreated,
        }
    }

    pub fn toggle_expand(&mut self, node_id: &str) -> TreeExpandOutcome {
        if self.expanded_ids.contains(node_id) {
            self.collapse_node(node_id)
        } else {
            self.expand_node(node_id)
        }
    }

    /// Resolves an async lazy-load response for `(parent_id, epoch)`.
    /// Strictly discards stale epochs, unknown/deleted parents, or duplicate/cyclic payloads!
    pub fn resolve_lazy_children(
        &mut self,
        parent_id: &str,
        epoch: u64,
        result: Result<Vec<TreeNodeSpec>, String>,
    ) -> Result<bool, TreeDataError> {
        let matches_epoch = self.nodes.get(parent_id).is_some_and(|n| {
            n.spec.is_folder
                && matches!(n.load_state, TreeLoadState::Loading { epoch: cur } if cur == epoch)
        });
        if !matches_epoch {
            // Stale or deleted subtree response: discard cleanly!
            return Ok(false);
        }

        match result {
            Err(err_msg) => {
                if let Some(p) = self.nodes.get_mut(parent_id) {
                    p.load_state = TreeLoadState::Error { message: err_msg };
                }
                self.rebuild_flat_rows();
                Ok(true)
            }
            Ok(children) => {
                let parent_depth = self.depth_of(parent_id);
                if parent_depth + 1 > MAX_TREE_DEPTH && !children.is_empty() {
                    return Err(TreeDataError::DepthExceeded(parent_id.to_owned()));
                }
                let mut batch_ids = HashSet::with_capacity(children.len());
                for ch in &children {
                    if ch.id.trim().is_empty() {
                        return Err(TreeDataError::EmptyNodeId);
                    }
                    if self.nodes.contains_key(&ch.id) || !batch_ids.insert(ch.id.as_str()) {
                        return Err(TreeDataError::DuplicateNodeId(ch.id.clone()));
                    }
                    if ch.id == parent_id {
                        return Err(TreeDataError::CycleDetected(ch.id.clone()));
                    }
                }

                let mut added_ids = Vec::with_capacity(children.len());
                for mut ch in children {
                    ch.parent_id = Some(parent_id.to_owned());
                    added_ids.push(ch.id.clone());
                    self.nodes.insert(
                        ch.id.clone(),
                        StoredNode {
                            spec: ch,
                            children: Vec::new(),
                            lazy_loaded: false,
                            load_state: TreeLoadState::Ready,
                        },
                    );
                }
                if let Some(p) = self.nodes.get_mut(parent_id) {
                    p.children.extend(added_ids);
                    p.lazy_loaded = true;
                    p.load_state = TreeLoadState::Ready;
                }
                self.rebuild_flat_rows();
                Ok(true)
            }
        }
    }

    /// Echo-free programmatic selection setter.
    pub fn set_selected_id(&mut self, id: Option<&str>) -> bool {
        match id {
            None => {
                let changed = self.selected_id.is_some();
                if changed {
                    self.selected_id = None;
                    self.sync_selection_and_focus_flags();
                }
                changed
            }
            Some(target) => {
                if !self.nodes.contains_key(target) {
                    return false;
                }
                let changed = self.selected_id.as_deref() != Some(target);
                self.selected_id = Some(target.to_owned());
                if self.focused_id.is_none()
                    && self.flat_rows.iter().any(|r| r.id == target && r.enabled)
                {
                    self.focused_id = Some(target.to_owned());
                }
                self.sync_selection_and_focus_flags();
                changed
            }
        }
    }

    pub fn select_user(&mut self, id: &str, controlled: bool) -> Option<String> {
        let node = self.nodes.get(id)?;
        if !node.spec.enabled {
            return None;
        }
        self.focused_id = Some(id.to_owned());
        let changed = self.selected_id.as_deref() != Some(id);
        if !controlled {
            self.selected_id = Some(id.to_owned());
        }
        self.sync_selection_and_focus_flags();
        changed.then(|| id.to_owned())
    }

    pub fn set_focused_id(&mut self, id: Option<&str>) -> bool {
        match id {
            None => {
                let changed = self.focused_id.is_some();
                if changed {
                    self.focused_id = None;
                    self.sync_selection_and_focus_flags();
                }
                changed
            }
            Some(target) => {
                if !self.flat_rows.iter().any(|r| r.id == target && r.enabled) {
                    return false;
                }
                let changed = self.focused_id.as_deref() != Some(target);
                self.focused_id = Some(target.to_owned());
                self.sync_selection_and_focus_flags();
                changed
            }
        }
    }

    /// Reorders or reparents `node_id` under `new_parent_id` at `target_index`.
    /// Rejects self-parenting and descendant cycles, and preserves `selected_id`,
    /// `focused_id`, and `expanded_ids` strictly by stable `NodeId` even when two
    /// parents contain duplicate child labels!
    pub fn move_node(
        &mut self,
        node_id: &str,
        new_parent_id: Option<&str>,
        target_index: usize,
    ) -> Result<(), TreeMoveError> {
        if !self.nodes.contains_key(node_id) {
            return Err(TreeMoveError::UnknownNode(node_id.to_owned()));
        }
        if let Some(np) = new_parent_id {
            let Some(pnode) = self.nodes.get(np) else {
                return Err(TreeMoveError::UnknownParent(np.to_owned()));
            };
            if !pnode.spec.is_folder {
                return Err(TreeMoveError::ParentNotFolder(np.to_owned()));
            }
            if np == node_id || self.is_strict_descendant(np, node_id) {
                return Err(TreeMoveError::WouldCreateCycle);
            }
            let new_base_depth = self.depth_of(np) + 1;
            let sub_rel = self.max_subtree_relative_depth(node_id);
            if new_base_depth + sub_rel > MAX_TREE_DEPTH {
                return Err(TreeMoveError::DepthExceeded);
            }
        }

        let old_parent = self
            .nodes
            .get(node_id)
            .and_then(|n| n.spec.parent_id.clone());
        match old_parent {
            Some(op) => {
                if let Some(p) = self.nodes.get_mut(&op) {
                    p.children.retain(|c| c != node_id);
                }
            }
            None => {
                self.roots.retain(|c| c != node_id);
            }
        }

        if let Some(n) = self.nodes.get_mut(node_id) {
            n.spec.parent_id = new_parent_id.map(str::to_owned);
        }

        match new_parent_id {
            Some(np) => {
                if let Some(p) = self.nodes.get_mut(np) {
                    let pos = target_index.min(p.children.len());
                    p.children.insert(pos, node_id.to_owned());
                }
            }
            None => {
                let pos = target_index.min(self.roots.len());
                self.roots.insert(pos, node_id.to_owned());
            }
        }

        self.rebuild_flat_rows();
        let _ = self.reconcile_hidden_focus();
        Ok(())
    }

    /// Removes `node_id` and its entire descendant subtree, invalidating any in-flight lazy
    /// loads for deleted nodes and falling back cleanly to sibling/parent if active.
    pub fn remove_node(&mut self, node_id: &str) -> bool {
        if !self.nodes.contains_key(node_id) {
            return false;
        }
        let old_vis_idx = self.flat_rows.iter().position(|r| r.id == node_id);
        let parent_id = self
            .nodes
            .get(node_id)
            .and_then(|n| n.spec.parent_id.clone());

        // Collect full subtree iteratively.
        let mut to_remove = Vec::new();
        let mut stack = vec![node_id.to_owned()];
        while let Some(cid) = stack.pop() {
            if let Some(n) = self.nodes.get(&cid) {
                for ch in &n.children {
                    stack.push(ch.clone());
                }
            }
            to_remove.push(cid);
        }
        let removed_set: HashSet<&str> = to_remove.iter().map(String::as_str).collect();

        match &parent_id {
            Some(pid) => {
                if let Some(p) = self.nodes.get_mut(pid) {
                    p.children.retain(|c| c != node_id);
                }
            }
            None => {
                self.roots.retain(|c| c != node_id);
            }
        }

        let selected_removed = self
            .selected_id
            .as_deref()
            .is_some_and(|s| removed_set.contains(s));
        let focused_removed = self
            .focused_id
            .as_deref()
            .is_some_and(|f| removed_set.contains(f));

        for rid in &to_remove {
            self.nodes.remove(rid);
            self.expanded_ids.remove(rid);
        }
        let _ = self.alloc_epoch();
        self.rebuild_flat_rows();

        let fallback = || -> Option<String> {
            if let Some(idx) = old_vis_idx {
                if !self.flat_rows.is_empty() {
                    let clamped = idx.min(self.flat_rows.len() - 1);
                    if let Some(r) = self.flat_rows[clamped..]
                        .iter()
                        .find(|r| r.enabled)
                        .or_else(|| self.flat_rows[..clamped].iter().rev().find(|r| r.enabled))
                    {
                        return Some(r.id.clone());
                    }
                }
            }
            parent_id
                .as_deref()
                .filter(|&pid| self.nodes.get(pid).is_some_and(|n| n.spec.enabled))
                .map(str::to_owned)
        };

        if selected_removed {
            self.selected_id = fallback();
        }
        if focused_removed {
            self.focused_id = fallback();
        }
        self.rebuild_flat_rows();
        true
    }

    // ---- WAI-ARIA TreeView Keyboard Navigation ----

    pub fn step_focus(&mut self, delta: isize) -> TreeKeyAction {
        let enabled_indices: Vec<usize> = self
            .flat_rows
            .iter()
            .enumerate()
            .filter_map(|(i, r)| r.enabled.then_some(i))
            .collect();
        if enabled_indices.is_empty() {
            return TreeKeyAction::None;
        }
        let target_id_ref = self.focused_id.as_deref().or(self.selected_id.as_deref());
        let start = target_id_ref.and_then(|id| {
            enabled_indices
                .iter()
                .position(|&ri| self.flat_rows[ri].id == id)
        });
        let pick_row_idx = match start {
            None => {
                if delta >= 0 {
                    enabled_indices[0]
                } else {
                    enabled_indices[enabled_indices.len() - 1]
                }
            }
            Some(cur) => {
                let target =
                    (cur as isize + delta).clamp(0, enabled_indices.len() as isize - 1) as usize;
                enabled_indices[target]
            }
        };
        let pick = self.flat_rows[pick_row_idx].id.clone();
        self.focused_id = Some(pick.clone());
        self.sync_selection_and_focus_flags();
        TreeKeyAction::FocusMoved(pick)
    }

    /// WAI-ARIA `ArrowRight`:
    /// - On collapsed folder -> expands it (or triggers lazy load);
    /// - On already-expanded folder -> moves focus to its first enabled visible child!
    pub fn on_arrow_right(&mut self) -> TreeKeyAction {
        let Some(cur_id) = self.focused_id.clone().or_else(|| self.selected_id.clone()) else {
            return self.step_focus(1);
        };
        let Some(row_idx) = self
            .flat_rows
            .iter()
            .position(|r| r.id == cur_id && r.enabled)
        else {
            return TreeKeyAction::None;
        };
        let is_folder = self.flat_rows[row_idx].is_folder;
        let is_exp = self.flat_rows[row_idx].expanded;
        if !is_folder {
            return TreeKeyAction::None;
        }
        self.focused_id = Some(cur_id.clone());
        if !is_exp {
            match self.expand_node(&cur_id) {
                TreeExpandOutcome::Expanded => TreeKeyAction::Expanded(cur_id),
                TreeExpandOutcome::NeedsLazyLoad { node_id, epoch } => {
                    TreeKeyAction::NeedsLazyLoad { node_id, epoch }
                }
                _ => TreeKeyAction::None,
            }
        } else {
            // Move focus to first enabled child under `cur_id`!
            let child_opt = self.nodes.get(&cur_id).and_then(|n| {
                n.children
                    .iter()
                    .find(|cid| self.nodes.get(*cid).is_some_and(|cn| cn.spec.enabled))
                    .cloned()
            });
            if let Some(cid) = child_opt {
                self.focused_id = Some(cid.clone());
                self.sync_selection_and_focus_flags();
                TreeKeyAction::FocusMoved(cid)
            } else {
                TreeKeyAction::None
            }
        }
    }

    /// WAI-ARIA `ArrowLeft`:
    /// - On expanded folder -> collapses it;
    /// - On collapsed folder or leaf -> moves focus to its parent folder!
    pub fn on_arrow_left(&mut self) -> TreeKeyAction {
        let Some(cur_id) = self.focused_id.clone().or_else(|| self.selected_id.clone()) else {
            return self.step_focus(-1);
        };
        let Some(row_idx) = self
            .flat_rows
            .iter()
            .position(|r| r.id == cur_id && r.enabled)
        else {
            return TreeKeyAction::None;
        };
        let is_folder = self.flat_rows[row_idx].is_folder;
        let is_exp = self.flat_rows[row_idx].expanded;
        let parent_id = self.flat_rows[row_idx].parent_id.clone();

        if is_folder && is_exp {
            self.focused_id = Some(cur_id.clone());
            match self.collapse_node(&cur_id) {
                TreeExpandOutcome::Collapsed { focus_retreated_to } => TreeKeyAction::Collapsed {
                    node_id: cur_id,
                    focus_retreated_to,
                },
                _ => TreeKeyAction::None,
            }
        } else if let Some(pid) = parent_id {
            if self.flat_rows.iter().any(|r| r.id == pid && r.enabled) {
                self.focused_id = Some(pid.clone());
                self.sync_selection_and_focus_flags();
                TreeKeyAction::FocusMoved(pid)
            } else {
                TreeKeyAction::None
            }
        } else {
            TreeKeyAction::None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn virtual_list_10k_roundtrip_head_tail_insert_late_growth_font_change_and_recycle_isolation() {
        let mut vl = VirtualListState::new(36.0, 3);
        vl.set_viewport_height(288.0); // 8 rows visible + 3 above + 3 below -> <= 15 mounted!

        let rows: Vec<VirtualRowSpec> = (0..10_000)
            .map(|i| {
                let mut spec = VirtualRowSpec::new(format!("row-{i}"), format!("Record #{i}"));
                if i % 5 == 0 {
                    spec = spec.with_subtitle(format!("Variable height detail line for row {i}"));
                }
                if i == 4200 {
                    spec = spec.with_error("Quota exceeded on row-4200");
                }
                spec
            })
            .collect();
        vl.try_set_rows(rows).expect("10k unique rows");

        // Duplicate ID rejection check.
        assert_eq!(
            VirtualListState::default().try_set_rows(vec![
                VirtualRowSpec::new("dup", "A"),
                VirtualRowSpec::new("dup", "B"),
            ]),
            Err(VirtualListError::DuplicateRowId("dup".to_owned()))
        );

        // 1. Rapid 10k roundtrip: top -> bottom (9,999) -> top (0) -> row-4200!
        let w0 = vl.compute_window();
        assert_eq!(w0.first_visible_index, 0);
        assert!(
            w0.mounted.len() <= 16,
            "10k VirtualList mounted too many rows at top: {}",
            w0.mounted.len()
        );

        vl.scroll_to(vl.max_scroll_y_px());
        let w_end = vl.compute_window();
        assert_eq!(w_end.last_visible_index, 9999);
        assert!(w_end.mounted.len() <= 16);

        vl.scroll_to(0.0);
        assert_eq!(vl.compute_window().first_visible_index, 0);

        // Jump to row-4200, select & focus it, then scroll 18px inside row-4200!
        let _ = vl.select_user("row-4200", false);
        vl.scroll_row_into_view("row-4200");
        let idx_4200 = vl.index_of_id("row-4200").unwrap();
        let top_4200 = vl.fenwick.prefix_sum(idx_4200);
        vl.scroll_to(top_4200 + 18.0);
        assert_eq!(
            vl.anchor(),
            Some(&ScrollAnchor {
                row_id: "row-4200".to_owned(),
                in_row_offset_px: 18.0,
            })
        );

        // 2. Head insertion (3 new rows at index 0) + Tail insertion (2 rows at end):
        //    `ScrollAnchor` MUST hold `row-4200` at exact `in_row_offset_px = 18.0`!
        vl.try_insert_rows(
            0,
            vec![
                VirtualRowSpec::new("head-0", "Head 0").with_estimated_height(72.0),
                VirtualRowSpec::new("head-1", "Head 1").with_estimated_height(64.0),
                VirtualRowSpec::new("head-2", "Head 2").with_estimated_height(52.0),
            ],
        )
        .unwrap();
        vl.try_insert_rows(
            vl.len(),
            vec![
                VirtualRowSpec::new("tail-0", "Tail 0"),
                VirtualRowSpec::new("tail-1", "Tail 1"),
            ],
        )
        .unwrap();
        assert_eq!(vl.len(), 10_005);
        assert_eq!(vl.anchor().unwrap().row_id, "row-4200");
        assert!((vl.anchor().unwrap().in_row_offset_px - 18.0).abs() < 1e-4);

        // 3. Late image/content height growth on 10 rows ABOVE `row-4200`:
        //    `ScrollAnchor` AND real `scroll_y_px` / `compute_window().first_visible_index`
        //    MUST keep `row-4200` stationary at `in_row_offset_px = 18.0`!
        for above in 4185..4195 {
            assert!(vl.record_measured_height(&format!("row-{above}"), 128.0));
        }
        let idx_after_growth = vl.index_of_id("row-4200").unwrap();
        assert_eq!(vl.compute_window().first_visible_index, idx_after_growth);
        assert!((vl.scroll_y_px() - (vl.fenwick.prefix_sum(idx_after_growth) + 18.0)).abs() < 1e-4);
        assert_eq!(vl.anchor().unwrap().row_id, "row-4200");
        assert!((vl.anchor().unwrap().in_row_offset_px - 18.0).abs() < 1e-4);

        // 4. Font / width change invalidates measurements while preserving `row-4200` anchor!
        vl.invalidate_measurements_for_layout_change();
        assert_eq!(vl.anchor().unwrap().row_id, "row-4200");

        let w_4200 = vl.compute_window();
        assert!(w_4200.focused_row_mounted);
        let m_4200 = w_4200
            .mounted
            .iter()
            .find(|r| r.id == "row-4200")
            .expect("row-4200 mounted");
        assert!(m_4200.selected && m_4200.focused);
        assert_eq!(
            m_4200.validation_error.as_deref(),
            Some("Quota exceeded on row-4200")
        );

        // 5. Scroll far away to `row-9000` so `row-4200`'s view slot is recycled:
        //    ZERO mounted rows may inherit `selected`, `focused`, or `validation_error`!
        vl.scroll_row_into_view("row-9000");
        let w_9000 = vl.compute_window();
        assert!(!w_9000.focused_row_mounted);
        assert!(w_9000.mounted.len() <= 16);
        assert!(
            w_9000
                .mounted
                .iter()
                .all(|r| !r.selected && !r.focused && r.validation_error.is_none()),
            "recycled window leaked selection, focus, or error: {:?}",
            w_9000.mounted
        );
        // Logical selection and focus remain bound to `row-4200`!
        assert_eq!(vl.selected_id(), Some("row-4200"));
        assert_eq!(vl.focused_id(), Some("row-4200"));
    }

    #[test]
    fn tree_view_separates_expand_select_guards_cycles_discards_stale_lazy_retreats_focus_and_reorders_duplicates(
    ) {
        // 1. Cycle & self-parent guards (zero infinite recursion!)
        let mut bad = TreeViewState::new();
        assert_eq!(
            bad.try_set_nodes(vec![TreeNodeSpec::folder("a", Some("a"), "Self")]),
            Err(TreeDataError::CycleDetected("a".to_owned()))
        );
        assert_eq!(
            bad.try_set_nodes(vec![
                TreeNodeSpec::folder("a", Some("b"), "A"),
                TreeNodeSpec::folder("b", Some("a"), "B"),
            ]),
            Err(TreeDataError::CycleDetected("a".to_owned()))
        );

        // 2. Two parent folders (`svc-auth`, `svc-billing`) each with duplicate `"index.sql"`
        //    plus lazy unloaded folder `svc-archive`!
        let mut tv = TreeViewState::new();
        tv.try_set_nodes(vec![
            TreeNodeSpec::folder("svc-auth", None, "auth"),
            TreeNodeSpec::leaf("auth-idx", Some("svc-auth"), "index.sql"),
            TreeNodeSpec::leaf("auth-cfg", Some("svc-auth"), "config.toml"),
            TreeNodeSpec::folder("svc-billing", None, "billing"),
            TreeNodeSpec::leaf("bill-idx", Some("svc-billing"), "index.sql"),
            TreeNodeSpec::lazy_folder("svc-archive", None, "archive (lazy)"),
        ])
        .unwrap();

        // Initially collapsed: only 3 root folders visible.
        assert_eq!(tv.visible_rows().len(), 3);
        assert_eq!(tv.expand_node("svc-auth"), TreeExpandOutcome::Expanded);
        assert_eq!(tv.expand_node("svc-billing"), TreeExpandOutcome::Expanded);
        assert_eq!(tv.visible_rows().len(), 6);

        // Select & focus `bill-idx` (the SECOND `"index.sql"`).
        assert_eq!(
            tv.select_user("bill-idx", false),
            Some("bill-idx".to_owned())
        );
        assert_eq!(tv.selected_id(), Some("bill-idx"));
        assert_eq!(tv.focused_id(), Some("bill-idx"));

        // 3. Reorder `bill-idx` into `svc-auth` at index 0 (so `svc-auth` now holds TWO `"index.sql"`
        //    children: `bill-idx` and `auth-idx`!): selection & focus MUST follow `"bill-idx"`!
        assert_eq!(
            tv.move_node("svc-auth", Some("auth-idx"), 0),
            Err(TreeMoveError::ParentNotFolder("auth-idx".to_owned()))
        );
        assert_eq!(
            tv.move_node("svc-auth", Some("svc-auth"), 0),
            Err(TreeMoveError::WouldCreateCycle)
        );
        tv.move_node("bill-idx", Some("svc-auth"), 0).unwrap();
        assert_eq!(tv.selected_id(), Some("bill-idx"));
        assert_eq!(tv.focused_id(), Some("bill-idx"));
        assert_eq!(tv.visible_rows()[1].id, "bill-idx");
        assert_eq!(tv.visible_rows()[2].id, "auth-idx");

        // 4. Collapsing `svc-auth` (which contains focused `bill-idx`) MUST keep `selected_id == "bill-idx"`
        //    (separated expand & select!) while retreating `focused_id` to parent `"svc-auth"`!
        assert_eq!(
            tv.collapse_node("svc-auth"),
            TreeExpandOutcome::Collapsed {
                focus_retreated_to: Some("svc-auth".to_owned()),
            }
        );
        assert_eq!(tv.selected_id(), Some("bill-idx"));
        assert_eq!(tv.focused_id(), Some("svc-auth"));

        // `ArrowRight` re-expands `svc-auth`, second `ArrowRight` enters first child `bill-idx`,
        // `ArrowLeft` from leaf `bill-idx` returns focus to `svc-auth`!
        assert_eq!(
            tv.on_arrow_right(),
            TreeKeyAction::Expanded("svc-auth".to_owned())
        );
        assert_eq!(
            tv.on_arrow_right(),
            TreeKeyAction::FocusMoved("bill-idx".to_owned())
        );
        assert_eq!(
            tv.on_arrow_left(),
            TreeKeyAction::FocusMoved("svc-auth".to_owned())
        );

        // 5. Lazy load + error retry + stale/deleted subtree response discard!
        let TreeExpandOutcome::NeedsLazyLoad {
            node_id: lazy_id,
            epoch: ep1,
        } = tv.expand_node("svc-archive")
        else {
            panic!("expected NeedsLazyLoad");
        };
        assert_eq!(lazy_id, "svc-archive");
        // Fail first attempt -> enters Error without recursion, then retry allocates `ep2 > ep1`!
        assert_eq!(
            tv.resolve_lazy_children("svc-archive", ep1, Err("Timeout".to_owned())),
            Ok(true)
        );
        assert_eq!(
            tv.load_state("svc-archive"),
            Some(&TreeLoadState::Error {
                message: "Timeout".to_owned()
            })
        );
        let ep2 = tv.retry_lazy_load("svc-archive").expect("retry epoch");
        assert!(ep2 > ep1);
        // Late response from `ep1` MUST be discarded!
        assert_eq!(
            tv.resolve_lazy_children(
                "svc-archive",
                ep1,
                Ok(vec![TreeNodeSpec::leaf(
                    "stale-leaf",
                    None,
                    "stale.parquet"
                )])
            ),
            Ok(false)
        );
        // Valid response for `ep2` attaches child!
        assert_eq!(
            tv.resolve_lazy_children(
                "svc-archive",
                ep2,
                Ok(vec![TreeNodeSpec::lazy_folder(
                    "arch-2025",
                    None,
                    "2025-snapshots"
                )])
            ),
            Ok(true)
        );
        // Expand `arch-2025` (`ep3`), then DELETE `svc-archive` before `ep3` arrives ->
        // late `ep3` response MUST be discarded without reviving deleted nodes!
        let TreeExpandOutcome::NeedsLazyLoad { epoch: ep3, .. } = tv.expand_node("arch-2025")
        else {
            panic!("expected nested lazy load");
        };
        assert!(tv.remove_node("svc-archive"));
        assert_eq!(
            tv.resolve_lazy_children(
                "arch-2025",
                ep3,
                Ok(vec![TreeNodeSpec::leaf("ghost", None, "ghost.sql")])
            ),
            Ok(false)
        );
        assert!(!tv.visible_rows().iter().any(|r| r.id == "ghost"));
    }
}
