//! Pure state machines, layout partitioning, and metrics for v0.3 Batch B2 `workbench`
//! navigation & layout controls (`K-027 KitToolbar`, `K-028 KitTabs`, `K-029 KitSidebar`,
//! `K-030 KitSplitPane`, `K-033 KitBreadcrumb`).
//!
//! GUI-independent (`#![forbid(unsafe_code)]`), deterministic, and clock/I/O-free.

use crate::{
    workbench::{CommandInvoke, CommandRegistry, CommandReject},
    SelectOption,
};

// ============================================================================
// K-027 KitToolbar — Priority Overflow Partitioning & Shared CommandInvoke
// ============================================================================

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ToolbarMetrics {
    pub height_px: u8,
    pub radius_px: u8,
    pub pad_x_px: u8,
    pub gap_px: u8,
    pub button_height_px: u8,
    pub icon_button_side_px: u8,
    pub separator_width_px: u8,
}

impl ToolbarMetrics {
    pub const TEMPLATE: &'static str = "KitToolbar";
    pub const DEFAULT: Self = Self {
        height_px: 36,
        radius_px: 10,
        pad_x_px: 6,
        gap_px: 4,
        button_height_px: 28,
        icon_button_side_px: 28,
        separator_width_px: 9,
    };
}

/// Built-in icon key usable across `KitToolbar` and `KitSidebar`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum WorkbenchIcon {
    #[default]
    File,
    Folder,
    Search,
    Settings,
    Plus,
    Minus,
    Check,
    Close,
    PanelLeft,
    Ellipsis,
    Info,
    Warning,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ToolbarEntry {
    /// Command entry referencing `CommandId` in `CommandRegistry`.
    /// `priority == 0` marks primary operations (kept inline longest);
    /// larger `priority` values collapse into the overflow menu first.
    Command {
        command_id: String,
        priority: u8,
        icon_only: bool,
        icon: Option<WorkbenchIcon>,
    },
    Separator,
}

impl ToolbarEntry {
    pub fn primary(command_id: impl Into<String>) -> Self {
        Self::Command {
            command_id: command_id.into(),
            priority: 0,
            icon_only: false,
            icon: None,
        }
    }

    pub fn secondary(command_id: impl Into<String>, priority: u8) -> Self {
        Self::Command {
            command_id: command_id.into(),
            priority: priority.max(1),
            icon_only: false,
            icon: None,
        }
    }

    pub fn with_icon(mut self, icon: WorkbenchIcon, icon_only: bool) -> Self {
        if let Self::Command {
            icon: ref mut slot,
            icon_only: ref mut only,
            ..
        } = self
        {
            *slot = Some(icon);
            *only = icon_only;
        }
        self
    }

    pub fn separator() -> Self {
        Self::Separator
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ToolbarInlineItem {
    Command {
        command_id: String,
        title: String,
        enabled: bool,
        disabled_reason: Option<String>,
        icon_only: bool,
        icon: Option<WorkbenchIcon>,
    },
    Separator,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ToolbarFocusTarget {
    Unchanged,
    MoveToOverflowTrigger,
    MoveToInlineCommand(String),
    Clear,
}

#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct ToolbarPartition {
    pub inline: Vec<ToolbarInlineItem>,
    pub overflow: Vec<SelectOption>,
}

impl ToolbarPartition {
    pub fn has_overflow(&self) -> bool {
        !self.overflow.is_empty()
    }

    pub fn inline_command_ids(&self) -> Vec<&str> {
        self.inline
            .iter()
            .filter_map(|it| match it {
                ToolbarInlineItem::Command { command_id, .. } => Some(command_id.as_str()),
                ToolbarInlineItem::Separator => None,
            })
            .collect()
    }
}

#[derive(Clone, Debug, Default)]
pub struct ToolbarState {
    entries: Vec<ToolbarEntry>,
    window_id: String,
    target_id: String,
}

impl ToolbarState {
    pub fn new(window_id: impl Into<String>, target_id: impl Into<String>) -> Self {
        Self {
            entries: Vec::new(),
            window_id: window_id.into(),
            target_id: target_id.into(),
        }
    }

    pub fn set_context(&mut self, window_id: impl Into<String>, target_id: impl Into<String>) {
        self.window_id = window_id.into();
        self.target_id = target_id.into();
    }

    pub fn window_id(&self) -> &str {
        &self.window_id
    }

    pub fn target_id(&self) -> &str {
        &self.target_id
    }

    /// Sets toolbar entries, deduplicating repeated `command_id`s so restoring viewport width
    /// never creates duplicate command buttons.
    pub fn set_entries(&mut self, entries: Vec<ToolbarEntry>) {
        let mut out = Vec::with_capacity(entries.len());
        let mut seen = Vec::<String>::new();
        for entry in entries {
            match entry {
                ToolbarEntry::Command {
                    command_id,
                    priority,
                    icon_only,
                    icon,
                } => {
                    if command_id.trim().is_empty() || seen.iter().any(|s| s == &command_id) {
                        continue;
                    }
                    seen.push(command_id.clone());
                    out.push(ToolbarEntry::Command {
                        command_id,
                        priority,
                        icon_only,
                        icon,
                    });
                }
                ToolbarEntry::Separator => out.push(ToolbarEntry::Separator),
            }
        }
        self.entries = out;
    }

    pub fn entries(&self) -> &[ToolbarEntry] {
        &self.entries
    }

    fn estimate_command_width(title: &str, icon_only: bool, has_icon: bool) -> f64 {
        let m = ToolbarMetrics::DEFAULT;
        if icon_only && has_icon {
            m.icon_button_side_px as f64
        } else {
            let char_w: f64 = title
                .chars()
                .map(|c| if c.is_ascii() { 7.4 } else { 13.5 })
                .sum();
            let icon_extra = if has_icon { 20.0 } else { 0.0 };
            (22.0 + icon_extra + char_w).clamp(44.0, 220.0)
        }
    }

    fn clean_separators(raw: Vec<Option<ToolbarInlineItem>>) -> Vec<ToolbarInlineItem> {
        let mut out: Vec<ToolbarInlineItem> = Vec::with_capacity(raw.len());
        for item in raw.into_iter().flatten() {
            match item {
                ToolbarInlineItem::Separator => {
                    if !out.is_empty() && !matches!(out.last(), Some(ToolbarInlineItem::Separator))
                    {
                        out.push(ToolbarInlineItem::Separator);
                    }
                }
                cmd => out.push(cmd),
            }
        }
        if matches!(out.last(), Some(ToolbarInlineItem::Separator)) {
            out.pop();
        }
        out
    }

    fn measure_inline(items: &[ToolbarInlineItem], include_overflow_btn: bool) -> f64 {
        let m = ToolbarMetrics::DEFAULT;
        let pad = 2.0 * m.pad_x_px as f64;
        let gap = m.gap_px as f64;
        let mut total = pad;
        let mut count = 0usize;
        for it in items {
            let w = match it {
                ToolbarInlineItem::Command {
                    title,
                    icon_only,
                    icon,
                    ..
                } => Self::estimate_command_width(title, *icon_only, icon.is_some()),
                ToolbarInlineItem::Separator => m.separator_width_px as f64,
            };
            if count > 0 {
                total += gap;
            }
            total += w;
            count += 1;
        }
        if include_overflow_btn {
            if count > 0 {
                total += gap;
            }
            total += m.icon_button_side_px as f64;
        }
        total
    }

    /// Deterministically partitions visible commands between inline toolbar buttons and the
    /// `KitHost` overflow menu for `available_width_px`.
    /// - Reserves primary (`priority == 0`) commands ahead of secondary (`priority > 0`) commands.
    /// - Even when `available_width_px` is narrowed to fit only 1 item (or 0 inline items),
    ///   every collapsed command remains accessible inside `overflow` with its disabled reason.
    /// - Union of `inline` + `overflow` commands is strictly disjoint with zero duplicates.
    pub fn partition(
        &self,
        registry: &CommandRegistry,
        available_width_px: f64,
    ) -> ToolbarPartition {
        let avail = if available_width_px.is_finite() {
            available_width_px.max(0.0)
        } else {
            0.0
        };

        struct ResolvedSlot {
            entry_idx: usize,
            command_id: String,
            title: String,
            enabled: bool,
            disabled_reason: Option<String>,
            priority: u8,
            collapsed: bool,
        }

        let mut slots: Vec<ResolvedSlot> = Vec::new();
        let mut raw_template: Vec<Option<ToolbarInlineItem>> =
            Vec::with_capacity(self.entries.len());

        for (entry_idx, entry) in self.entries.iter().enumerate() {
            match entry {
                ToolbarEntry::Separator => {
                    raw_template.push(Some(ToolbarInlineItem::Separator));
                }
                ToolbarEntry::Command {
                    command_id,
                    priority,
                    icon_only,
                    icon,
                } => {
                    let Some(spec) = registry.get(command_id).filter(|c| c.visible) else {
                        raw_template.push(None);
                        continue;
                    };
                    slots.push(ResolvedSlot {
                        entry_idx,
                        command_id: spec.id.clone(),
                        title: spec.title.clone(),
                        enabled: spec.enabled,
                        disabled_reason: spec.disabled_reason.clone(),
                        priority: *priority,
                        collapsed: false,
                    });
                    raw_template.push(Some(ToolbarInlineItem::Command {
                        command_id: spec.id.clone(),
                        title: spec.title.clone(),
                        enabled: spec.enabled,
                        disabled_reason: spec.disabled_reason.clone(),
                        icon_only: *icon_only,
                        icon: *icon,
                    }));
                }
            }
        }

        let build_inline = |slots: &[ResolvedSlot],
                            base: &[Option<ToolbarInlineItem>]|
         -> Vec<ToolbarInlineItem> {
            let mut cur = base.to_vec();
            for s in slots {
                if s.collapsed {
                    cur[s.entry_idx] = None;
                }
            }
            Self::clean_separators(cur)
        };

        // Fast path: everything fits inline with no overflow trigger needed.
        let full_inline = build_inline(&slots, &raw_template);
        if slots.is_empty() || Self::measure_inline(&full_inline, false) <= avail {
            return ToolbarPartition {
                inline: full_inline,
                overflow: Vec::new(),
            };
        }

        // Collapse order: highest `priority` number first; ties collapse right-to-left!
        let mut collapse_order: Vec<usize> = (0..slots.len()).collect();
        collapse_order.sort_by(|&a, &b| {
            slots[b]
                .priority
                .cmp(&slots[a].priority)
                .then_with(|| b.cmp(&a))
        });

        for idx in collapse_order {
            slots[idx].collapsed = true;
            let cand_inline = build_inline(&slots, &raw_template);
            if Self::measure_inline(&cand_inline, true) <= avail {
                break;
            }
        }

        let inline = build_inline(&slots, &raw_template);
        // Preserve natural left-to-right command order inside the overflow menu!
        let overflow = slots
            .iter()
            .filter(|s| s.collapsed)
            .map(|s| {
                let label = match (&s.disabled_reason, s.enabled) {
                    (Some(reason), false) if !reason.trim().is_empty() => {
                        format!("{} — {}", s.title, reason)
                    }
                    _ => s.title.clone(),
                };
                if s.enabled {
                    SelectOption::new(s.command_id.clone(), label)
                } else {
                    SelectOption::disabled(s.command_id.clone(), label)
                }
            })
            .collect();

        ToolbarPartition { inline, overflow }
    }

    /// Preserves visible keyboard focus when responsive width changes collapse or restore items.
    pub fn reconcile_focus_on_repartition(
        prev_focused_cmd: Option<&str>,
        prev_focused_overflow_trigger: bool,
        new_partition: &ToolbarPartition,
    ) -> ToolbarFocusTarget {
        if let Some(cmd_id) = prev_focused_cmd {
            if new_partition
                .inline
                .iter()
                .any(|it| matches!(it, ToolbarInlineItem::Command { command_id, enabled: true, .. } if command_id == cmd_id))
            {
                return ToolbarFocusTarget::Unchanged;
            }
            if new_partition.has_overflow() {
                return ToolbarFocusTarget::MoveToOverflowTrigger;
            }
            return ToolbarFocusTarget::Clear;
        }
        if prev_focused_overflow_trigger && !new_partition.has_overflow() {
            if let Some(first_enabled) = new_partition.inline.iter().find_map(|it| match it {
                ToolbarInlineItem::Command {
                    command_id,
                    enabled: true,
                    ..
                } => Some(command_id.clone()),
                _ => None,
            }) {
                return ToolbarFocusTarget::MoveToInlineCommand(first_enabled);
            }
            return ToolbarFocusTarget::Clear;
        }
        ToolbarFocusTarget::Unchanged
    }

    /// Invokes a toolbar command (from either an inline button or the overflow menu) through
    /// the unified `CommandRegistry::try_invoke` check, guaranteeing identical `CommandInvoke`
    /// payload and blocking disabled commands.
    pub fn invoke(
        &self,
        registry: &CommandRegistry,
        command_id: &str,
    ) -> Result<CommandInvoke, CommandReject> {
        registry.try_invoke(command_id, self.target_id.clone(), self.window_id.clone())
    }
}

// ============================================================================
// K-028 KitTabs — Stable TabId, Dirty Flag, Close Fallback & Reorder
// ============================================================================

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum TabsVariant {
    #[default]
    Default,
    Line,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TabsMetrics {
    pub list_height_px: u8,
    pub list_radius_px: u8,
    pub list_pad_px: u8,
    pub tab_height_px: u8,
    pub tab_radius_px: u8,
    pub tab_pad_x_px: u8,
    pub tab_gap_px: u8,
    pub font_px: f32,
    pub dirty_dot_px: u8,
    pub close_side_px: u8,
}

impl TabsMetrics {
    pub const TEMPLATE: &'static str = "KitTabs";
    pub const DEFAULT: Self = Self {
        list_height_px: 32,
        list_radius_px: 8,
        list_pad_px: 3,
        tab_height_px: 26,
        tab_radius_px: 6,
        tab_pad_x_px: 10,
        tab_gap_px: 6,
        font_px: 13.5,
        dirty_dot_px: 6,
        close_side_px: 18,
    };
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TabSpec {
    pub id: String,
    pub title: String,
    pub dirty: bool,
    pub closable: bool,
    pub enabled: bool,
}

impl TabSpec {
    pub fn new(id: impl Into<String>, title: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            dirty: false,
            closable: false,
            enabled: true,
        }
    }

    pub fn closable(mut self, closable: bool) -> Self {
        self.closable = closable;
        self
    }

    pub fn dirty(mut self, dirty: bool) -> Self {
        self.dirty = dirty;
        self
    }

    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TabCloseOutcome {
    pub closed_id: String,
    pub next_active_id: Option<String>,
    pub active_changed: bool,
    pub entered_empty_state: bool,
}

#[derive(Clone, Debug, Default)]
pub struct TabsState {
    tabs: Vec<TabSpec>,
    active_id: Option<String>,
}

impl TabsState {
    pub fn new() -> Self {
        Self::default()
    }

    /// Replaces the tab list, deduplicating repeated `TabId`s while preserving duplicate titles.
    pub fn set_tabs(&mut self, tabs: Vec<TabSpec>) {
        let mut dedup = Vec::with_capacity(tabs.len());
        for t in tabs {
            if t.id.trim().is_empty() {
                continue;
            }
            if let Some(existing) = dedup.iter_mut().find(|e: &&mut TabSpec| e.id == t.id) {
                *existing = t;
            } else {
                dedup.push(t);
            }
        }
        self.tabs = dedup;
        if let Some(cur) = self.active_id.as_deref() {
            if !self.tabs.iter().any(|t| t.id == cur) {
                self.active_id = self.tabs.iter().find(|t| t.enabled).map(|t| t.id.clone());
            }
        } else {
            self.active_id = self.tabs.iter().find(|t| t.enabled).map(|t| t.id.clone());
        }
    }

    pub fn tabs(&self) -> &[TabSpec] {
        &self.tabs
    }

    pub fn is_empty(&self) -> bool {
        self.tabs.is_empty()
    }

    pub fn active_id(&self) -> Option<&str> {
        self.active_id.as_deref()
    }

    /// Echo-free programmatic setter.
    pub fn set_active_id(&mut self, id: Option<&str>) -> bool {
        match id {
            None => {
                let changed = self.active_id.is_some();
                self.active_id = None;
                changed
            }
            Some(target) => {
                if self.tabs.iter().any(|t| t.id == target && t.enabled) {
                    let changed = self.active_id.as_deref() != Some(target);
                    self.active_id = Some(target.to_owned());
                    changed
                } else {
                    false
                }
            }
        }
    }

    pub fn set_dirty(&mut self, id: &str, dirty: bool) -> bool {
        if let Some(tab) = self.tabs.iter_mut().find(|t| t.id == id) {
            let changed = tab.dirty != dirty;
            tab.dirty = dirty;
            changed
        } else {
            false
        }
    }

    /// User requests activating `id`. In `controlled` mode, emits intent without mutating `active_id`.
    pub fn request_activate(&mut self, id: &str, controlled: bool) -> Option<String> {
        if !self.tabs.iter().any(|t| t.id == id && t.enabled) {
            return None;
        }
        if self.active_id.as_deref() == Some(id) {
            return None;
        }
        if !controlled {
            self.active_id = Some(id.to_owned());
        }
        Some(id.to_owned())
    }

    /// Validates a user close request without mutating `tabs` (so host can reject dirty close
    /// while preserving exact tab order and active tab!).
    pub fn can_request_close(&self, id: &str) -> bool {
        self.tabs
            .iter()
            .any(|t| t.id == id && t.enabled && t.closable)
    }

    /// Commits closing `id`.
    /// - If `id` was active, selects its **right enabled neighbor** first;
    /// - If no right enabled neighbor exists, selects its **left enabled neighbor**;
    /// - If no enabled tabs remain, enters actionable empty state (`next_active_id == None`).
    pub fn confirm_close(&mut self, id: &str) -> Option<TabCloseOutcome> {
        let idx = self.tabs.iter().position(|t| t.id == id)?;
        let was_active = self.active_id.as_deref() == Some(id);
        let removed = self.tabs.remove(idx);

        let next_active = if was_active {
            let right = self.tabs[idx..]
                .iter()
                .find(|t| t.enabled)
                .map(|t| t.id.clone());
            right.or_else(|| {
                self.tabs[..idx]
                    .iter()
                    .rev()
                    .find(|t| t.enabled)
                    .map(|t| t.id.clone())
            })
        } else {
            self.active_id.clone()
        };

        let active_changed = self.active_id != next_active;
        self.active_id = next_active.clone();
        Some(TabCloseOutcome {
            closed_id: removed.id,
            next_active_id: next_active,
            active_changed,
            entered_empty_state: self.tabs.is_empty(),
        })
    }

    /// Reorders `id` to `to_index`, keeping `active_id` bound to its stable `TabId` even across
    /// duplicate tab titles.
    pub fn reorder(&mut self, id: &str, to_index: usize) -> Option<(usize, usize)> {
        if self.tabs.len() < 2 {
            return None;
        }
        let from = self.tabs.iter().position(|t| t.id == id)?;
        let target = to_index.min(self.tabs.len() - 1);
        if from == target {
            return None;
        }
        let tab = self.tabs.remove(from);
        self.tabs.insert(target, tab);
        Some((from, target))
    }

    /// Steps roving keyboard focus across enabled tabs (`ArrowLeft`/`ArrowRight`).
    pub fn step_enabled(&self, from_id: Option<&str>, delta: isize) -> Option<String> {
        let enabled: Vec<&str> = self
            .tabs
            .iter()
            .filter(|t| t.enabled)
            .map(|t| t.id.as_str())
            .collect();
        if enabled.is_empty() {
            return None;
        }
        let cur_pos = from_id
            .or(self.active_id.as_deref())
            .and_then(|id| enabled.iter().position(|&e| e == id));
        let pick = match cur_pos {
            Some(i) => {
                let n = enabled.len() as isize;
                enabled[(i as isize + delta).rem_euclid(n) as usize]
            }
            None => {
                if delta >= 0 {
                    enabled[0]
                } else {
                    enabled[enabled.len() - 1]
                }
            }
        };
        Some(pick.to_owned())
    }

    pub fn boundary_enabled(&self, last: bool) -> Option<String> {
        let mut it = self.tabs.iter().filter(|t| t.enabled);
        let pick = if last { it.next_back() } else { it.next() };
        pick.map(|t| t.id.clone())
    }
}

// ============================================================================
// K-029 KitSidebar — Collapsible Groups, Icon Rail Mode & Deletion Fallback
// ============================================================================

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SidebarMetrics {
    pub expanded_width_px: u16,
    pub collapsed_width_px: u8,
    pub pad_px: u8,
    pub group_header_height_px: u8,
    pub item_height_px: u8,
    pub item_radius_px: u8,
    pub item_pad_x_px: u8,
    pub item_gap_px: u8,
    pub font_px: f32,
}

impl SidebarMetrics {
    pub const TEMPLATE: &'static str = "KitSidebar";
    pub const DEFAULT: Self = Self {
        expanded_width_px: 224,
        collapsed_width_px: 48,
        pad_px: 8,
        group_header_height_px: 28,
        item_height_px: 32,
        item_radius_px: 8,
        item_pad_x_px: 10,
        item_gap_px: 8,
        font_px: 14.0,
    };
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SidebarItem {
    pub id: String,
    pub label: String,
    pub icon: WorkbenchIcon,
    pub badge: Option<String>,
    pub enabled: bool,
}

impl SidebarItem {
    pub fn new(id: impl Into<String>, label: impl Into<String>, icon: WorkbenchIcon) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            icon,
            badge: None,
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

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SidebarGroup {
    pub id: String,
    pub label: String,
    pub collapsible: bool,
    pub collapsed: bool,
    pub fallback_id: Option<String>,
    pub items: Vec<SidebarItem>,
}

impl SidebarGroup {
    pub fn new(id: impl Into<String>, label: impl Into<String>, items: Vec<SidebarItem>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            collapsible: true,
            collapsed: false,
            fallback_id: None,
            items,
        }
    }

    pub fn with_collapsed(mut self, collapsed: bool) -> Self {
        self.collapsed = collapsed;
        self
    }

    pub fn with_fallback(mut self, fallback_id: impl Into<String>) -> Self {
        self.fallback_id = Some(fallback_id.into());
        self
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SidebarRow {
    GroupHeader {
        group_id: String,
        label: String,
        collapsible: bool,
        collapsed: bool,
    },
    Item {
        group_id: String,
        id: String,
        label: String,
        accessible_name: String,
        tooltip: Option<String>,
        icon: WorkbenchIcon,
        badge: Option<String>,
        enabled: bool,
        selected: bool,
        rail_mode: bool,
    },
}

#[derive(Clone, Debug, Default)]
pub struct SidebarState {
    groups: Vec<SidebarGroup>,
    selected_id: Option<String>,
    collapsed: bool,
}

impl SidebarState {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn set_groups(&mut self, groups: Vec<SidebarGroup>) {
        let mut seen_ids = Vec::<String>::new();
        let mut cleaned = Vec::with_capacity(groups.len());
        for mut grp in groups {
            grp.items.retain(|it| {
                if it.id.trim().is_empty() || seen_ids.iter().any(|s| s == &it.id) {
                    false
                } else {
                    seen_ids.push(it.id.clone());
                    true
                }
            });
            cleaned.push(grp);
        }
        self.groups = cleaned;
        if let Some(sel) = self.selected_id.as_deref() {
            if !self.contains_item(sel) {
                self.selected_id = self.first_enabled_item_id();
            }
        }
    }

    pub fn groups(&self) -> &[SidebarGroup] {
        &self.groups
    }

    pub fn is_collapsed(&self) -> bool {
        self.collapsed
    }

    /// Collapsing or expanding the sidebar NEVER clears or mutates `selected_id`.
    pub fn set_collapsed(&mut self, collapsed: bool) -> bool {
        let changed = self.collapsed != collapsed;
        self.collapsed = collapsed;
        changed
    }

    /// Toggles a collapsible group header without losing `selected_id` even if the selected item
    /// lives inside the collapsed group.
    pub fn toggle_group(&mut self, group_id: &str) -> Option<bool> {
        let grp = self
            .groups
            .iter_mut()
            .find(|g| g.id == group_id && g.collapsible)?;
        grp.collapsed = !grp.collapsed;
        Some(grp.collapsed)
    }

    pub fn selected_id(&self) -> Option<&str> {
        self.selected_id.as_deref()
    }

    pub fn contains_item(&self, item_id: &str) -> bool {
        self.groups
            .iter()
            .flat_map(|g| g.items.iter())
            .any(|i| i.id == item_id)
    }

    fn is_enabled_item(&self, item_id: &str) -> bool {
        self.groups
            .iter()
            .flat_map(|g| g.items.iter())
            .any(|i| i.id == item_id && i.enabled)
    }

    fn first_enabled_item_id(&self) -> Option<String> {
        self.groups
            .iter()
            .flat_map(|g| g.items.iter())
            .find(|i| i.enabled)
            .map(|i| i.id.clone())
    }

    /// Echo-free programmatic setter.
    pub fn set_selected_id(&mut self, item_id: Option<&str>) -> bool {
        match item_id {
            None => {
                let changed = self.selected_id.is_some();
                self.selected_id = None;
                changed
            }
            Some(id) => {
                if self.is_enabled_item(id) {
                    let changed = self.selected_id.as_deref() != Some(id);
                    self.selected_id = Some(id.to_owned());
                    changed
                } else {
                    false
                }
            }
        }
    }

    pub fn select_by_user(&mut self, item_id: &str, controlled: bool) -> Option<String> {
        if !self.is_enabled_item(item_id) {
            return None;
        }
        if self.selected_id.as_deref() == Some(item_id) {
            return None;
        }
        if !controlled {
            self.selected_id = Some(item_id.to_owned());
        }
        Some(item_id.to_owned())
    }

    /// Removes `item_id` and, if it was currently selected, falls back deterministically to:
    /// 1. Group's explicit `fallback_id` (if configured & enabled),
    /// 2. Else next enabled sibling in the same group,
    /// 3. Else previous enabled sibling in the same group,
    /// 4. Else nearest enabled item in adjacent groups (or `None` when empty).
    pub fn remove_item(&mut self, item_id: &str) -> Option<Option<String>> {
        let mut found_loc = None;
        for (gi, g) in self.groups.iter().enumerate() {
            if let Some(ii) = g.items.iter().position(|it| it.id == item_id) {
                found_loc = Some((gi, ii));
                break;
            }
        }
        let (gi, ii) = found_loc?;
        self.groups[gi].items.remove(ii);

        if self.selected_id.as_deref() != Some(item_id) {
            return Some(self.selected_id.clone());
        }

        let explicit_fb = self.groups[gi].fallback_id.clone();
        let next_sel = explicit_fb
            .filter(|fb| self.is_enabled_item(fb))
            .or_else(|| {
                self.groups[gi].items[ii..]
                    .iter()
                    .find(|it| it.enabled)
                    .map(|it| it.id.clone())
            })
            .or_else(|| {
                self.groups[gi].items[..ii]
                    .iter()
                    .rev()
                    .find(|it| it.enabled)
                    .map(|it| it.id.clone())
            })
            .or_else(|| {
                self.groups[gi + 1..]
                    .iter()
                    .flat_map(|g| g.items.iter())
                    .find(|it| it.enabled)
                    .map(|it| it.id.clone())
            })
            .or_else(|| {
                self.groups[..gi]
                    .iter()
                    .rev()
                    .flat_map(|g| g.items.iter().rev())
                    .find(|it| it.enabled)
                    .map(|it| it.id.clone())
            });
        self.selected_id = next_sel.clone();
        Some(next_sel)
    }

    /// Produces the visible flattened rows:
    /// - Expanded mode: emits `GroupHeader` + items (omitting items of collapsed groups while
    ///   still preserving `selected_id` in state!).
    /// - Collapsed rail mode (`48px`): omits text group headers and emits compact icon items
    ///   that STILL expose full `accessible_name` + icon `tooltip`!
    pub fn visible_rows(&self) -> Vec<SidebarRow> {
        let mut rows = Vec::new();
        for grp in &self.groups {
            if !self.collapsed && !grp.label.trim().is_empty() {
                rows.push(SidebarRow::GroupHeader {
                    group_id: grp.id.clone(),
                    label: grp.label.clone(),
                    collapsible: grp.collapsible,
                    collapsed: grp.collapsed,
                });
            }
            if !self.collapsed && grp.collapsed {
                continue;
            }
            for it in &grp.items {
                let mut a11y = if self.collapsed && !grp.label.trim().is_empty() {
                    format!("{} · {}", grp.label, it.label)
                } else {
                    it.label.clone()
                };
                if let Some(ref b) = it.badge {
                    if !b.trim().is_empty() {
                        a11y.push_str(&format!(" ({b})"));
                    }
                }
                let tip = self.collapsed.then(|| a11y.clone());
                rows.push(SidebarRow::Item {
                    group_id: grp.id.clone(),
                    id: it.id.clone(),
                    label: it.label.clone(),
                    accessible_name: a11y,
                    tooltip: tip,
                    icon: it.icon,
                    badge: it.badge.clone(),
                    enabled: it.enabled,
                    selected: self.selected_id.as_deref() == Some(it.id.as_str()),
                    rail_mode: self.collapsed,
                });
            }
        }
        rows
    }

    /// Steps keyboard navigation across visible enabled items (`ArrowUp`/`ArrowDown`).
    pub fn step_visible_item(&self, from_id: Option<&str>, delta: isize) -> Option<String> {
        let rows = self.visible_rows();
        let enabled: Vec<&str> = rows
            .iter()
            .filter_map(|r| match r {
                SidebarRow::Item {
                    id, enabled: true, ..
                } => Some(id.as_str()),
                _ => None,
            })
            .collect();
        if enabled.is_empty() {
            return None;
        }
        let cur = from_id
            .or(self.selected_id.as_deref())
            .and_then(|id| enabled.iter().position(|&e| e == id));
        let pick = match cur {
            Some(i) => {
                let n = enabled.len() as isize;
                enabled[(i as isize + delta).rem_euclid(n) as usize]
            }
            None => {
                if delta >= 0 {
                    enabled[0]
                } else {
                    enabled[enabled.len() - 1]
                }
            }
        };
        Some(pick.to_owned())
    }
}

// ============================================================================
// K-030 KitSplitPane — Relative Ratio, Primary-First Min Clamping & Single Commit
// ============================================================================

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum SplitAxis {
    /// Left (`first`) and Right (`second`) panes separated by a vertical divider.
    #[default]
    Horizontal,
    /// Top (`first`) and Bottom (`second`) panes separated by a horizontal divider.
    Vertical,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SplitPaneMetrics {
    pub handle_hit_px: u8,
    pub hairline_px: u8,
    pub grip_length_px: u8,
    pub grip_thickness_px: u8,
}

impl SplitPaneMetrics {
    pub const TEMPLATE: &'static str = "KitSplitPane";
    pub const DEFAULT: Self = Self {
        handle_hit_px: 8,
        hairline_px: 1,
        grip_length_px: 24,
        grip_thickness_px: 4,
    };
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SplitLayout {
    pub first_px: f64,
    pub handle_px: f64,
    pub second_px: f64,
    pub effective_ratio: f64,
}

#[derive(Clone, Debug)]
pub struct SplitPaneState {
    axis: SplitAxis,
    ratio: f64,
    default_ratio: f64,
    min_first_px: f64,
    min_second_px: f64,
    handle_px: f64,
    keyboard_step: f64,
    drag_origin_coord: Option<f64>,
    drag_start_first_px: f64,
    drag_avail_px: f64,
    preview_ratio: Option<f64>,
}

impl Default for SplitPaneState {
    fn default() -> Self {
        Self::new(SplitAxis::Horizontal, 0.35, 120.0, 120.0)
    }
}

impl SplitPaneState {
    pub fn new(axis: SplitAxis, default_ratio: f64, min_first_px: f64, min_second_px: f64) -> Self {
        let r = if default_ratio.is_finite() {
            default_ratio.clamp(0.05, 0.95)
        } else {
            0.5
        };
        Self {
            axis,
            ratio: r,
            default_ratio: r,
            min_first_px: if min_first_px.is_finite() {
                min_first_px.max(0.0)
            } else {
                0.0
            },
            min_second_px: if min_second_px.is_finite() {
                min_second_px.max(0.0)
            } else {
                0.0
            },
            handle_px: SplitPaneMetrics::DEFAULT.handle_hit_px as f64,
            keyboard_step: 0.05,
            drag_origin_coord: None,
            drag_start_first_px: 0.0,
            drag_avail_px: 0.0,
            preview_ratio: None,
        }
    }

    pub fn axis(&self) -> SplitAxis {
        self.axis
    }

    pub fn set_axis(&mut self, axis: SplitAxis) {
        if self.axis != axis {
            let _ = self.cancel_drag();
            self.axis = axis;
        }
    }

    pub fn set_constraints(&mut self, min_first_px: f64, min_second_px: f64) {
        if min_first_px.is_finite() {
            self.min_first_px = min_first_px.max(0.0);
        }
        if min_second_px.is_finite() {
            self.min_second_px = min_second_px.max(0.0);
        }
    }

    pub fn set_default_ratio(&mut self, ratio: f64) {
        if ratio.is_finite() {
            self.default_ratio = ratio.clamp(0.05, 0.95);
        }
    }

    pub fn default_ratio(&self) -> f64 {
        self.default_ratio
    }

    /// Committed relative ratio (untouched by temporary preview or container shrink clamping!).
    pub fn committed_ratio(&self) -> f64 {
        self.ratio
    }

    /// Active ratio (preview during drag, else committed).
    pub fn active_ratio(&self) -> f64 {
        self.preview_ratio.unwrap_or(self.ratio)
    }

    pub fn is_dragging(&self) -> bool {
        self.drag_origin_coord.is_some()
    }

    /// Echo-free programmatic setter.
    pub fn set_ratio(&mut self, ratio: f64) {
        if ratio.is_finite() {
            self.ratio = ratio.clamp(0.0, 1.0);
            let _ = self.cancel_drag();
        }
    }

    /// Computes non-negative pane sizes for `total_px` WITHOUT mutating stored `self.ratio`!
    /// - When `min_first_px + min_second_px > avail`, prioritizes primary (`first`) pane:
    ///   `first_px = min_first_px.min(avail)`, `second_px = (avail - first_px).max(0.0)`.
    /// - Shrinking and restoring `total_px` returns the exact original split with zero drift!
    pub fn compute_layout(&self, total_px: f64) -> SplitLayout {
        if !total_px.is_finite() || total_px <= 0.0 {
            return SplitLayout {
                first_px: 0.0,
                handle_px: 0.0,
                second_px: 0.0,
                effective_ratio: self.active_ratio(),
            };
        }
        let handle = self.handle_px.min(total_px);
        let avail = (total_px - handle).max(0.0);
        if avail <= 0.0 {
            return SplitLayout {
                first_px: 0.0,
                handle_px: handle,
                second_px: 0.0,
                effective_ratio: self.active_ratio(),
            };
        }

        let first_px = if self.min_first_px + self.min_second_px > avail {
            // Prioritize primary pane (`first`) when both minimums cannot simultaneously fit!
            self.min_first_px.min(avail)
        } else {
            let raw = self.active_ratio().clamp(0.0, 1.0) * avail;
            raw.clamp(
                self.min_first_px,
                (avail - self.min_second_px).max(self.min_first_px),
            )
        };
        let second_px = (avail - first_px).max(0.0);
        let effective_ratio = (first_px / avail).clamp(0.0, 1.0);
        SplitLayout {
            first_px,
            handle_px: handle,
            second_px,
            effective_ratio,
        }
    }

    /// Starts a pointer drag in logical coordinates (DPI-invariant!).
    pub fn begin_drag(&mut self, start_coord_lpx: f64, total_lpx: f64) -> bool {
        if !start_coord_lpx.is_finite() || !total_lpx.is_finite() {
            return false;
        }
        let layout = self.compute_layout(total_lpx);
        let avail = (total_lpx - layout.handle_px).max(0.0);
        if avail <= 0.5 {
            return false;
        }
        self.drag_origin_coord = Some(start_coord_lpx);
        self.drag_start_first_px = layout.first_px;
        self.drag_avail_px = avail;
        self.preview_ratio = Some(layout.effective_ratio);
        true
    }

    /// Updates drag preview in logical pixels without committing to `self.ratio`.
    pub fn update_drag(&mut self, current_coord_lpx: f64) -> Option<f64> {
        let origin = self.drag_origin_coord?;
        if !current_coord_lpx.is_finite() || self.drag_avail_px <= 0.5 {
            return self.preview_ratio;
        }
        let delta = current_coord_lpx - origin;
        let desired_first = if self.min_first_px + self.min_second_px > self.drag_avail_px {
            self.min_first_px.min(self.drag_avail_px)
        } else {
            (self.drag_start_first_px + delta).clamp(
                self.min_first_px,
                (self.drag_avail_px - self.min_second_px).max(self.min_first_px),
            )
        };
        let next_ratio = (desired_first / self.drag_avail_px).clamp(0.0, 1.0);
        self.preview_ratio = Some(next_ratio);
        Some(next_ratio)
    }

    /// Releases pointer drag, committing at most ONE change transaction.
    pub fn commit_drag(&mut self, controlled: bool) -> Option<f64> {
        self.drag_origin_coord.take()?;
        let candidate = self.preview_ratio.take().unwrap_or(self.ratio);
        if (candidate - self.ratio).abs() < 1e-6 {
            return None;
        }
        if !controlled {
            self.ratio = candidate;
        }
        Some(candidate)
    }

    /// Cancels active drag on `Escape` or pointer-capture loss, restoring `committed_ratio`!
    pub fn cancel_drag(&mut self) -> bool {
        let was_dragging = self.drag_origin_coord.take().is_some();
        self.preview_ratio = None;
        was_dragging
    }

    /// Double-click or keyboard `Enter` resets splitter to `default_ratio`.
    pub fn reset_to_default(&mut self, controlled: bool) -> Option<f64> {
        let _ = self.cancel_drag();
        let target = self.default_ratio;
        if (target - self.ratio).abs() < 1e-6 {
            return None;
        }
        if !controlled {
            self.ratio = target;
        }
        Some(target)
    }

    /// Keyboard arrow resize (`delta_steps` = `-1` or `+1`), clamped to min-size bounds.
    pub fn step_keyboard(
        &mut self,
        delta_steps: isize,
        total_lpx: f64,
        controlled: bool,
    ) -> Option<f64> {
        let _ = self.cancel_drag();
        let cur_layout = self.compute_layout(total_lpx);
        let avail = (total_lpx - cur_layout.handle_px).max(1.0);
        let raw_ratio = (cur_layout.effective_ratio + (delta_steps as f64) * self.keyboard_step)
            .clamp(0.0, 1.0);
        let clamped_first = if self.min_first_px + self.min_second_px > avail {
            self.min_first_px.min(avail)
        } else {
            (raw_ratio * avail).clamp(
                self.min_first_px,
                (avail - self.min_second_px).max(self.min_first_px),
            )
        };
        let next = (clamped_first / avail).clamp(0.0, 1.0);
        if (next - self.ratio).abs() < 1e-6 {
            return None;
        }
        if !controlled {
            self.ratio = next;
        }
        Some(next)
    }
}

// ============================================================================
// K-033 KitBreadcrumb — 20-Level Middle Collapse, Duplicate Names & Leaf Guard
// ============================================================================

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BreadcrumbMetrics {
    pub height_px: u8,
    pub gap_px: u8,
    pub font_px: f32,
    pub separator_icon_px: u8,
    pub ellipsis_side_px: u8,
    pub max_segment_width_px: u16,
}

impl BreadcrumbMetrics {
    pub const TEMPLATE: &'static str = "KitBreadcrumb";
    pub const DEFAULT: Self = Self {
        height_px: 28,
        gap_px: 6,
        font_px: 14.0,
        separator_icon_px: 14,
        ellipsis_side_px: 24,
        max_segment_width_px: 180,
    };
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BreadcrumbSegment {
    pub id: String,
    pub label: String,
    pub enabled: bool,
}

impl BreadcrumbSegment {
    pub fn new(id: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            id: id.into(),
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
pub enum BreadcrumbDisplayItem {
    AncestorLink {
        id: String,
        label: String,
        enabled: bool,
    },
    Ellipsis {
        collapsed: Vec<BreadcrumbSegment>,
    },
    CurrentPage {
        id: String,
        label: String,
    },
}

#[derive(Clone, Debug, Default)]
pub struct BreadcrumbState {
    segments: Vec<BreadcrumbSegment>,
}

impl BreadcrumbState {
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets path segments, deduplicating identical `id`s while preserving duplicate display labels!
    pub fn set_segments(&mut self, segments: Vec<BreadcrumbSegment>) {
        let mut out = Vec::with_capacity(segments.len());
        for seg in segments {
            if seg.id.trim().is_empty() {
                continue;
            }
            if let Some(existing) = out
                .iter_mut()
                .find(|e: &&mut BreadcrumbSegment| e.id == seg.id)
            {
                *existing = seg;
            } else {
                out.push(seg);
            }
        }
        self.segments = out;
    }

    pub fn segments(&self) -> &[BreadcrumbSegment] {
        &self.segments
    }

    pub fn current_page_id(&self) -> Option<&str> {
        self.segments.last().map(|s| s.id.as_str())
    }

    fn estimate_segment_width(label: &str) -> f64 {
        let char_w: f64 = label
            .chars()
            .map(|c| if c.is_ascii() { 7.4 } else { 13.8 })
            .sum();
        (char_w + 8.0).clamp(24.0, BreadcrumbMetrics::DEFAULT.max_segment_width_px as f64)
    }

    /// Computes visible breadcrumb items for `available_width_px`:
    /// - Always preserves **root** (`index 0`) and **current leaf** (`index len - 1`).
    /// - Collapses middle ancestors `[1 .. tail_start]` into `BreadcrumbDisplayItem::Ellipsis`
    ///   whenever the full path does not fit `available_width_px`.
    pub fn visible_items(&self, available_width_px: f64) -> Vec<BreadcrumbDisplayItem> {
        let n = self.segments.len();
        if n == 0 {
            return Vec::new();
        }
        if n == 1 {
            let last = &self.segments[0];
            return vec![BreadcrumbDisplayItem::CurrentPage {
                id: last.id.clone(),
                label: last.label.clone(),
            }];
        }

        let avail = if available_width_px.is_finite() {
            available_width_px.max(0.0)
        } else {
            0.0
        };
        let m = BreadcrumbMetrics::DEFAULT;
        let sep_cost = (m.separator_icon_px as f64) + 2.0 * (m.gap_px as f64);
        let ellipsis_cost = (m.ellipsis_side_px as f64) + sep_cost;

        let root_w = Self::estimate_segment_width(&self.segments[0].label);
        let leaf_w = Self::estimate_segment_width(&self.segments[n - 1].label);

        // Check if ALL segments fit without collapsing.
        let full_w: f64 = self
            .segments
            .iter()
            .map(|s| Self::estimate_segment_width(&s.label))
            .sum::<f64>()
            + ((n - 1) as f64) * sep_cost;
        if full_w <= avail || n == 2 {
            let mut out = Vec::with_capacity(n);
            for seg in &self.segments[..n - 1] {
                out.push(BreadcrumbDisplayItem::AncestorLink {
                    id: seg.id.clone(),
                    label: seg.label.clone(),
                    enabled: seg.enabled,
                });
            }
            let leaf = &self.segments[n - 1];
            out.push(BreadcrumbDisplayItem::CurrentPage {
                id: leaf.id.clone(),
                label: leaf.label.clone(),
            });
            return out;
        }

        // Greedily include trailing ancestors `[tail_start .. n - 1]` right before leaf while
        // reserving `root_w + ellipsis_cost + sep_cost + leaf_w`.
        let mut used = root_w + ellipsis_cost + sep_cost + leaf_w;
        let mut tail_start = n - 1;
        for idx in (2..n - 1).rev() {
            let seg_cost = Self::estimate_segment_width(&self.segments[idx].label) + sep_cost;
            if used + seg_cost <= avail {
                used += seg_cost;
                tail_start = idx;
            } else {
                break;
            }
        }

        let mut out = Vec::with_capacity(2 + (n - tail_start));
        let root = &self.segments[0];
        out.push(BreadcrumbDisplayItem::AncestorLink {
            id: root.id.clone(),
            label: root.label.clone(),
            enabled: root.enabled,
        });
        out.push(BreadcrumbDisplayItem::Ellipsis {
            collapsed: self.segments[1..tail_start].to_vec(),
        });
        for seg in &self.segments[tail_start..n - 1] {
            out.push(BreadcrumbDisplayItem::AncestorLink {
                id: seg.id.clone(),
                label: seg.label.clone(),
                enabled: seg.enabled,
            });
        }
        let leaf = &self.segments[n - 1];
        out.push(BreadcrumbDisplayItem::CurrentPage {
            id: leaf.id.clone(),
            label: leaf.label.clone(),
        });
        out
    }

    pub fn collapsed_select_options(&self, available_width_px: f64) -> Vec<SelectOption> {
        for item in self.visible_items(available_width_px) {
            if let BreadcrumbDisplayItem::Ellipsis { collapsed } = item {
                return collapsed
                    .into_iter()
                    .map(|seg| {
                        if seg.enabled {
                            SelectOption::new(seg.id, seg.label)
                        } else {
                            SelectOption::disabled(seg.id, seg.label)
                        }
                    })
                    .collect();
            }
        }
        Vec::new()
    }

    /// Validates user navigation to `segment_id`:
    /// - Current leaf (`index == len - 1`) is non-reopenable (`None`)!
    /// - Disabled or unknown segments return `None`!
    /// - Any enabled ancestor (even sharing duplicate display text with another level) returns
    ///   its exact stable `segment_id`.
    pub fn try_navigate(&self, segment_id: &str) -> Option<String> {
        let n = self.segments.len();
        if n < 2 {
            return None;
        }
        if self.segments[n - 1].id == segment_id {
            return None;
        }
        self.segments[..n - 1]
            .iter()
            .find(|s| s.id == segment_id && s.enabled)
            .map(|s| s.id.clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::workbench::CommandSpec;

    #[test]
    fn toolbar_collapses_by_priority_preserves_focus_and_restores_width_without_duplicates() {
        let mut reg = CommandRegistry::new();
        reg.set_commands(vec![
            CommandSpec::new("file.save", "Save").with_group("File"),
            CommandSpec::new("data.run", "Run Query").with_group("Data"),
            CommandSpec::new("data.export", "Export CSV").with_group("Data"),
            CommandSpec::new("data.format", "Format SQL").with_group("Data"),
            CommandSpec::new("data.purge", "Purge").disabled("Admin required"),
        ]);

        let mut tb = ToolbarState::new("win-1", "grid-main");
        tb.set_entries(vec![
            ToolbarEntry::primary("file.save"),
            ToolbarEntry::primary("data.run"),
            ToolbarEntry::separator(),
            ToolbarEntry::secondary("data.export", 1),
            ToolbarEntry::secondary("data.format", 2),
            ToolbarEntry::separator(),
            ToolbarEntry::secondary("data.purge", 3),
            // Duplicate command ID must be deduplicated at registration!
            ToolbarEntry::secondary("data.export", 1),
        ]);

        // Wide viewport: all 5 commands inline, 0 overflow, clean separators.
        let wide = tb.partition(&reg, 900.0);
        assert!(!wide.has_overflow());
        assert_eq!(
            wide.inline_command_ids(),
            vec![
                "file.save",
                "data.run",
                "data.export",
                "data.format",
                "data.purge"
            ]
        );

        // Narrow to fit only 1 primary item + overflow trigger (`110px`):
        let narrow = tb.partition(&reg, 110.0);
        assert!(narrow.has_overflow());
        assert_eq!(narrow.inline_command_ids(), vec!["file.save"]);
        let overflow_ids: Vec<&str> = narrow.overflow.iter().map(|o| o.id.as_str()).collect();
        assert_eq!(
            overflow_ids,
            vec!["data.run", "data.export", "data.format", "data.purge"]
        );
        // Disabled reason preserved in overflow!
        let purge_opt = narrow
            .overflow
            .iter()
            .find(|o| o.id == "data.purge")
            .unwrap();
        assert!(!purge_opt.enabled);
        assert!(purge_opt.label.contains("Admin required"));

        // Focus on `data.export` migrates to overflow trigger when collapsed!
        assert_eq!(
            ToolbarState::reconcile_focus_on_repartition(Some("data.export"), false, &narrow),
            ToolbarFocusTarget::MoveToOverflowTrigger
        );

        // Restoring width back to 900px produces ZERO duplicates and identical single CommandInvoke!
        let restored = tb.partition(&reg, 900.0);
        assert!(!restored.has_overflow());
        assert_eq!(
            restored.inline_command_ids(),
            vec![
                "file.save",
                "data.run",
                "data.export",
                "data.format",
                "data.purge"
            ]
        );
        assert_eq!(
            tb.invoke(&reg, "data.export"),
            Ok(CommandInvoke::new("data.export", "grid-main", "win-1"))
        );
        assert!(matches!(
            tb.invoke(&reg, "data.purge"),
            Err(CommandReject::Disabled { .. })
        ));
    }

    #[test]
    fn tabs_separate_close_intent_select_right_then_left_neighbor_and_isolate_duplicate_titles() {
        let mut tabs = TabsState::new();
        tabs.set_tabs(vec![
            TabSpec::new("t1", "query.sql").closable(true),
            TabSpec::new("t2", "query.sql").closable(true).dirty(true),
            TabSpec::new("t3", "schema.sql").closable(true),
        ]);
        assert!(tabs.set_active_id(Some("t2")));

        // Host rejecting close keeps order and active tab untouched:
        assert!(tabs.can_request_close("t2"));
        assert_eq!(tabs.tabs().len(), 3);
        assert_eq!(tabs.active_id(), Some("t2"));

        // Confirming close of middle active tab `t2` selects right neighbor `t3` first!
        let c1 = tabs.confirm_close("t2").unwrap();
        assert_eq!(c1.next_active_id.as_deref(), Some("t3"));
        assert!(!c1.entered_empty_state);

        // Closing rightmost active tab `t3` selects left neighbor `t1`!
        let c2 = tabs.confirm_close("t3").unwrap();
        assert_eq!(c2.next_active_id.as_deref(), Some("t1"));

        // Closing final tab `t1` enters actionable empty state!
        let c3 = tabs.confirm_close("t1").unwrap();
        assert_eq!(c3.next_active_id, None);
        assert!(c3.entered_empty_state);
        assert!(tabs.is_empty());
    }

    #[test]
    fn sidebar_preserves_selection_and_a11y_across_group_and_rail_collapse_and_falls_back_on_delete(
    ) {
        let mut sb = SidebarState::new();
        sb.set_groups(vec![
            SidebarGroup::new(
                "workspace",
                "Workspace",
                vec![
                    SidebarItem::new("overview", "Overview", WorkbenchIcon::Folder),
                    SidebarItem::new("tables", "Tables", WorkbenchIcon::File).with_badge("12"),
                ],
            )
            .with_fallback("overview"),
            SidebarGroup::new(
                "admin",
                "Admin",
                vec![
                    SidebarItem::new("audit", "Audit Logs", WorkbenchIcon::Info),
                    SidebarItem::new("billing", "Billing", WorkbenchIcon::Settings).disabled(),
                ],
            ),
        ]);

        assert_eq!(
            sb.select_by_user("tables", false).as_deref(),
            Some("tables")
        );
        // Collapse parent group AND collapse whole sidebar into rail mode:
        assert_eq!(sb.toggle_group("workspace"), Some(true));
        assert!(sb.set_collapsed(true));
        assert_eq!(sb.selected_id(), Some("tables"));

        // In rail mode, items STILL expose full accessible names & icon tooltips!
        let rail_rows = sb.visible_rows();
        assert!(rail_rows.iter().any(|r| matches!(
            r,
            SidebarRow::Item {
                id,
                accessible_name,
                tooltip: Some(_),
                selected: true,
                rail_mode: true,
                ..
            } if id == "tables" && accessible_name.contains("Workspace · Tables (12)")
        )));

        // Expand back -> selection intact!
        assert!(sb.set_collapsed(false));
        assert_eq!(sb.toggle_group("workspace"), Some(false));
        assert_eq!(sb.selected_id(), Some("tables"));

        // Delete active `tables` -> falls back to configured `overview`!
        assert_eq!(sb.remove_item("tables"), Some(Some("overview".to_owned())));
        assert_eq!(sb.selected_id(), Some("overview"));
    }

    #[test]
    fn split_pane_prioritizes_primary_when_mins_exceed_space_cancels_drag_and_accumulates_zero_drift(
    ) {
        let mut sp = SplitPaneState::new(SplitAxis::Horizontal, 0.4, 180.0, 160.0);

        // When min_first (180) + min_second (160) > avail (240 - 8 = 232):
        // primary gets 180, secondary gets 52 (never negative!), and committed ratio stays 0.4!
        let tight = sp.compute_layout(240.0);
        assert_eq!(tight.first_px, 180.0);
        assert_eq!(tight.second_px, 52.0);
        assert!(sp.compute_layout(80.0).second_px >= 0.0);
        assert_eq!(sp.compute_layout(0.0).first_px, 0.0);

        // Shrinking to 80px and expanding back to 808px (`avail = 800`) produces ZERO drift (`320px`)!
        let wide = sp.compute_layout(808.0);
        assert!((wide.first_px - 320.0).abs() < 1e-9);

        // Drag preview + cancel restores exact original 0.4 ratio:
        assert!(sp.begin_drag(320.0, 808.0));
        let _ = sp.update_drag(480.0);
        assert!((sp.active_ratio() - 0.6).abs() < 1e-6);
        assert_eq!(sp.committed_ratio(), 0.4);
        assert!(sp.cancel_drag());
        assert_eq!(sp.active_ratio(), 0.4);

        // Multi-step drag commits strictly once on release, and double-click resets to default:
        assert!(sp.begin_drag(320.0, 808.0));
        for x in [360.0, 420.0, 500.0] {
            let _ = sp.update_drag(x);
        }
        let committed = sp.commit_drag(false).unwrap();
        assert!((committed - 0.625).abs() < 1e-6);
        assert_eq!(sp.reset_to_default(false), Some(0.4));
    }

    #[test]
    fn breadcrumb_20_levels_with_duplicate_names_and_cjk_collapses_middle_and_blocks_current_leaf()
    {
        let mut bc = BreadcrumbState::new();
        let segs: Vec<BreadcrumbSegment> = (0..20)
            .map(|i| {
                let label = if i % 5 == 2 {
                    "配置中心 — 生产环境集群".to_owned() // Intentional duplicate long CJK names!
                } else {
                    format!("level-{i}")
                };
                BreadcrumbSegment::new(format!("node-{i}"), label)
            })
            .collect();
        bc.set_segments(segs);

        let vis = bc.visible_items(420.0);
        assert!(
            matches!(&vis[0], BreadcrumbDisplayItem::AncestorLink { id, .. } if id == "node-0")
        );
        assert!(
            matches!(&vis[1], BreadcrumbDisplayItem::Ellipsis { collapsed } if !collapsed.is_empty())
        );
        assert!(
            matches!(vis.last().unwrap(), BreadcrumbDisplayItem::CurrentPage { id, .. } if id == "node-19")
        );

        // Selecting duplicate-named ancestor `node-12` from collapsed menu navigates to exact `node-12`:
        let opts = bc.collapsed_select_options(420.0);
        assert!(opts
            .iter()
            .any(|o| o.id == "node-7" && o.label.contains("配置中心")));
        assert_eq!(bc.try_navigate("node-7").as_deref(), Some("node-7"));
        assert_eq!(bc.try_navigate("node-12").as_deref(), Some("node-12"));

        // Current leaf `node-19` cannot be reopened!
        assert_eq!(bc.try_navigate("node-19"), None);
    }
}
