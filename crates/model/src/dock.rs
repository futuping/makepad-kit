//! GUI-independent pure model for v0.3 Batch B5 `dock` layout persistence & recovery:
//! `K-040 KitDockLayout`.
//!
//! Built with `#![forbid(unsafe_code)]` and zero GUI, I/O, clock, or external crate dependencies.
//! Implements the exact 6-stage recovery pipeline from `HANDOFF.md` §07:
//! 1. Validate schema version (`schema: 1`, migrating legacy `0 -> 1`) and tree depth (`<= MAX_DOCK_DEPTH`).
//! 2. Migrate legacy panel keys via host-supplied `key_migrations`.
//! 3. Deduplicate repeated panel keys and filter unregistered/missing plugin panels.
//! 4. Collapse empty branches (falling back to primary workspace panel if all branches empty).
//! 5. Reconcile active tab keys and clamp split ratios (`[MIN_DOCK_RATIO, MAX_DOCK_RATIO]`).
//! 6. Preserve `unrecovered_raw_snapshot` whenever degradation or unrecovered input occurs so the
//!    host application decides how to archive or report it.
use std::collections::{BTreeMap, HashSet};

pub const CURRENT_DOCK_SCHEMA: u32 = 1;
pub const MAX_DOCK_DEPTH: usize = 8;
pub const MIN_DOCK_RATIO: f64 = 0.14;
pub const MAX_DOCK_RATIO: f64 = 0.86;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DockMetrics {
    pub radius_px: u8,
    pub tab_bar_height_px: u8,
    pub tab_height_px: u8,
    pub splitter_hit_px: u8,
    pub min_pane_px: f64,
    pub font_px: f32,
}

impl DockMetrics {
    pub const TEMPLATE: &'static str = "KitDockLayout";
    pub const DEFAULT: Self = Self {
        radius_px: 10,
        tab_bar_height_px: 34,
        tab_height_px: 26,
        splitter_hit_px: 8,
        min_pane_px: 96.0,
        font_px: 12.8,
    };
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum DockAxis {
    #[default]
    Horizontal,
    Vertical,
}

impl DockAxis {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Horizontal => "horizontal",
            Self::Vertical => "vertical",
        }
    }

    pub fn from_str_name(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "horizontal" | "row" | "h" => Some(Self::Horizontal),
            "vertical" | "column" | "col" | "v" => Some(Self::Vertical),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DockDropZone {
    Center,
    Left,
    Right,
    Top,
    Bottom,
}

impl DockDropZone {
    pub const ALL: [Self; 5] = [
        Self::Center,
        Self::Left,
        Self::Right,
        Self::Top,
        Self::Bottom,
    ];

    pub const fn label(self) -> &'static str {
        match self {
            Self::Center => "Dock as Tab",
            Self::Left => "Split Left",
            Self::Right => "Split Right",
            Self::Top => "Split Top",
            Self::Bottom => "Split Bottom",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DockPanelSpec {
    pub id: String,
    pub title: String,
    pub subtitle: String,
    pub closable: bool,
}

impl DockPanelSpec {
    pub fn new(id: impl Into<String>, title: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            subtitle: String::new(),
            closable: true,
        }
    }

    pub fn with_subtitle(mut self, subtitle: impl Into<String>) -> Self {
        self.subtitle = subtitle.into();
        self
    }

    pub fn pinned_primary(mut self) -> Self {
        self.closable = false;
        self
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum DockNode {
    Tabs {
        tabs: Vec<String>,
        active: String,
    },
    Split {
        axis: DockAxis,
        ratio: f64,
        first: Box<DockNode>,
        second: Box<DockNode>,
    },
}

impl DockNode {
    pub fn tabs(panel_ids: Vec<impl Into<String>>, active: impl Into<String>) -> Self {
        let tabs: Vec<String> = panel_ids.into_iter().map(Into::into).collect();
        let act = active.into();
        let resolved_active = if tabs.iter().any(|t| t == &act) {
            act
        } else {
            tabs.first().cloned().unwrap_or_default()
        };
        Self::Tabs {
            tabs,
            active: resolved_active,
        }
    }

    pub fn split(axis: DockAxis, ratio: f64, first: DockNode, second: DockNode) -> Self {
        let clamped = if ratio.is_finite() {
            ratio.clamp(MIN_DOCK_RATIO, MAX_DOCK_RATIO)
        } else {
            0.5
        };
        Self::Split {
            axis,
            ratio: clamped,
            first: Box::new(first),
            second: Box::new(second),
        }
    }

    pub fn depth(&self) -> usize {
        match self {
            Self::Tabs { .. } => 1,
            Self::Split { first, second, .. } => 1 + first.depth().max(second.depth()),
        }
    }

    pub fn contains_panel(&self, panel_id: &str) -> bool {
        match self {
            Self::Tabs { tabs, .. } => tabs.iter().any(|t| t == panel_id),
            Self::Split { first, second, .. } => {
                first.contains_panel(panel_id) || second.contains_panel(panel_id)
            }
        }
    }

    pub fn collect_panel_ids(&self, out: &mut Vec<String>) {
        match self {
            Self::Tabs { tabs, .. } => out.extend(tabs.iter().cloned()),
            Self::Split { first, second, .. } => {
                first.collect_panel_ids(out);
                second.collect_panel_ids(out);
            }
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct DockRecoveryReport {
    pub degraded: bool,
    pub migrated_from_schema: Option<u32>,
    pub migrated_keys: Vec<(String, String)>,
    pub deduplicated_keys: Vec<String>,
    pub missing_panels: Vec<String>,
    pub clamped_ratios: usize,
    pub collapsed_empty_branches: usize,
    pub depth_truncated: bool,
    pub fatal_reason: Option<String>,
    /// Preserved verbatim whenever any unrecovered panel, unsupported schema, or parse error occurred!
    pub unrecovered_raw_snapshot: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DockMoveError {
    UnknownPanel(String),
    UnknownTargetGroup(String),
    SameSinglePanelGroup,
    MaxDepthExceeded,
}

#[derive(Clone, Debug, PartialEq)]
pub struct FlatDockGroup {
    /// Deterministic path identifier (e.g. `"root"`, `"root.0"`, `"root.1.0"`).
    pub group_id: String,
    pub tabs: Vec<String>,
    pub active: String,
}

#[derive(Clone, Debug)]
pub struct DockState {
    panels: Vec<DockPanelSpec>,
    panel_by_id: BTreeMap<String, DockPanelSpec>,
    primary_panel_id: String,
    key_migrations: BTreeMap<String, String>,
    default_root: DockNode,
    root: DockNode,
    focused_panel_id: Option<String>,
    last_recovery: Option<DockRecoveryReport>,
}

impl Default for DockState {
    fn default() -> Self {
        Self::new(
            vec![DockPanelSpec::new("editor", "Editor").pinned_primary()],
            "editor",
            DockNode::tabs(vec!["editor"], "editor"),
        )
    }
}

impl DockState {
    pub fn new(
        panels: Vec<DockPanelSpec>,
        primary_panel_id: impl Into<String>,
        default_root: DockNode,
    ) -> Self {
        let mut panel_by_id = BTreeMap::new();
        for p in &panels {
            if !p.id.trim().is_empty() {
                panel_by_id.insert(p.id.clone(), p.clone());
            }
        }
        let requested_primary = primary_panel_id.into();
        let primary = if panel_by_id.contains_key(&requested_primary) {
            requested_primary
        } else {
            panels
                .first()
                .map_or_else(|| "editor".to_owned(), |p| p.id.clone())
        };
        if !panel_by_id.contains_key(&primary) {
            let fallback_spec =
                DockPanelSpec::new(primary.clone(), primary.clone()).pinned_primary();
            panel_by_id.insert(primary.clone(), fallback_spec);
        }

        let mut st = Self {
            panels,
            panel_by_id,
            primary_panel_id: primary.clone(),
            key_migrations: BTreeMap::new(),
            default_root: default_root.clone(),
            root: default_root,
            focused_panel_id: Some(primary),
            last_recovery: None,
        };
        let mut dummy_report = DockRecoveryReport::default();
        st.root = st.sanitize_tree(st.root.clone(), &mut dummy_report);
        st.default_root = st.root.clone();
        st.reconcile_focus();
        st
    }

    pub fn set_key_migrations(&mut self, migrations: BTreeMap<String, String>) {
        self.key_migrations = migrations;
    }

    pub fn set_panels(&mut self, panels: Vec<DockPanelSpec>, primary_panel_id: &str) {
        self.panel_by_id.clear();
        for p in &panels {
            if !p.id.trim().is_empty() {
                self.panel_by_id.insert(p.id.clone(), p.clone());
            }
        }
        self.panels = panels;
        if self.panel_by_id.contains_key(primary_panel_id) {
            self.primary_panel_id = primary_panel_id.to_owned();
        } else if let Some(first) = self.panels.first() {
            self.primary_panel_id = first.id.clone();
        }
        let mut rep = DockRecoveryReport::default();
        self.root = self.sanitize_tree(self.root.clone(), &mut rep);
        self.reconcile_focus();
    }

    pub fn set_default_root(&mut self, default_root: DockNode) {
        let mut rep = DockRecoveryReport::default();
        let clean = self.sanitize_tree(default_root, &mut rep);
        self.default_root = clean.clone();
        self.root = clean;
        self.last_recovery = None;
        self.reconcile_focus();
    }

    pub fn root(&self) -> &DockNode {
        &self.root
    }

    pub fn default_root(&self) -> &DockNode {
        &self.default_root
    }

    pub fn primary_panel_id(&self) -> &str {
        &self.primary_panel_id
    }

    pub fn panel_spec(&self, id: &str) -> Option<&DockPanelSpec> {
        self.panel_by_id.get(id)
    }

    pub fn registered_panels(&self) -> &[DockPanelSpec] {
        &self.panels
    }

    pub fn focused_panel_id(&self) -> Option<&str> {
        self.focused_panel_id.as_deref()
    }

    pub fn last_recovery(&self) -> Option<&DockRecoveryReport> {
        self.last_recovery.as_ref()
    }

    pub fn clear_recovery_banner(&mut self) {
        if let Some(rep) = &mut self.last_recovery {
            rep.degraded = false;
        }
    }

    pub fn groups(&self) -> Vec<FlatDockGroup> {
        let mut out = Vec::new();
        Self::collect_groups(&self.root, "root", &mut out);
        out
    }

    fn collect_groups(node: &DockNode, path: &str, out: &mut Vec<FlatDockGroup>) {
        match node {
            DockNode::Tabs { tabs, active } => out.push(FlatDockGroup {
                group_id: path.to_owned(),
                tabs: tabs.clone(),
                active: active.clone(),
            }),
            DockNode::Split { first, second, .. } => {
                Self::collect_groups(first, &format!("{path}.0"), out);
                Self::collect_groups(second, &format!("{path}.1"), out);
            }
        }
    }

    /// Resets ONLY this `DockState` instance to `default_root` (re-sanitized against currently
    /// registered panels so even if a default plugin was uninstalled, primary workspace stays live!).
    pub fn reset_to_default(&mut self) {
        let mut rep = DockRecoveryReport::default();
        self.root = self.sanitize_tree(self.default_root.clone(), &mut rep);
        self.last_recovery = None;
        self.reconcile_focus();
    }

    pub fn activate_panel(&mut self, panel_id: &str) -> bool {
        if !self.panel_by_id.contains_key(panel_id) {
            return false;
        }
        let changed = Self::activate_in_node(&mut self.root, panel_id);
        if changed || self.root.contains_panel(panel_id) {
            self.focused_panel_id = Some(panel_id.to_owned());
        }
        changed
    }

    fn activate_in_node(node: &mut DockNode, panel_id: &str) -> bool {
        match node {
            DockNode::Tabs { tabs, active } => {
                if tabs.iter().any(|t| t == panel_id) && active != panel_id {
                    *active = panel_id.to_owned();
                    true
                } else {
                    false
                }
            }
            DockNode::Split { first, second, .. } => {
                Self::activate_in_node(first, panel_id) || Self::activate_in_node(second, panel_id)
            }
        }
    }

    pub fn close_panel(&mut self, panel_id: &str) -> bool {
        // Never allow closing the primary workspace panel so the user cannot strand an empty shell!
        if panel_id == self.primary_panel_id {
            return false;
        }
        if let Some(spec) = self.panel_by_id.get(panel_id) {
            if !spec.closable {
                return false;
            }
        }
        if !self.root.contains_panel(panel_id) {
            return false;
        }
        let next = Self::remove_panel_from_node(self.root.clone(), panel_id).unwrap_or_else(|| {
            DockNode::tabs(
                vec![self.primary_panel_id.clone()],
                self.primary_panel_id.clone(),
            )
        });
        self.root = next;
        self.reconcile_focus();
        true
    }

    fn remove_panel_from_node(node: DockNode, target_panel: &str) -> Option<DockNode> {
        match node {
            DockNode::Tabs {
                mut tabs,
                mut active,
            } => {
                if let Some(pos) = tabs.iter().position(|t| t == target_panel) {
                    tabs.remove(pos);
                    if tabs.is_empty() {
                        return None;
                    }
                    if active == target_panel {
                        let next_idx = pos.min(tabs.len() - 1);
                        active = tabs[next_idx].clone();
                    }
                }
                Some(DockNode::Tabs { tabs, active })
            }
            DockNode::Split {
                axis,
                ratio,
                first,
                second,
            } => {
                let f = Self::remove_panel_from_node(*first, target_panel);
                let s = Self::remove_panel_from_node(*second, target_panel);
                match (f, s) {
                    (Some(nf), Some(ns)) => Some(DockNode::Split {
                        axis,
                        ratio,
                        first: Box::new(nf),
                        second: Box::new(ns),
                    }),
                    (Some(only), None) | (None, Some(only)) => Some(only),
                    (None, None) => None,
                }
            }
        }
    }

    /// Updates a split node's ratio by deterministic `split_path` (`"root"`, `"root.0"`, etc.).
    pub fn set_split_ratio(&mut self, split_path: &str, requested_ratio: f64) -> Option<f64> {
        if !requested_ratio.is_finite() {
            return None;
        }
        let clamped = requested_ratio.clamp(MIN_DOCK_RATIO, MAX_DOCK_RATIO);
        Self::set_ratio_at_path(&mut self.root, "root", split_path, clamped)
    }

    fn set_ratio_at_path(
        node: &mut DockNode,
        cur_path: &str,
        target_path: &str,
        clamped: f64,
    ) -> Option<f64> {
        match node {
            DockNode::Tabs { .. } => None,
            DockNode::Split {
                ratio,
                first,
                second,
                ..
            } => {
                if cur_path == target_path {
                    if (*ratio - clamped).abs() < 1e-4 {
                        return None;
                    }
                    *ratio = clamped;
                    return Some(clamped);
                }
                Self::set_ratio_at_path(first, &format!("{cur_path}.0"), target_path, clamped)
                    .or_else(|| {
                        Self::set_ratio_at_path(
                            second,
                            &format!("{cur_path}.1"),
                            target_path,
                            clamped,
                        )
                    })
            }
        }
    }

    /// Moves or splits `panel_id` onto `target_group_id` at `zone` (used identically by pointer
    /// drag-drop AND keyboard `"Move panel to…"` menu!).
    pub fn move_panel(
        &mut self,
        panel_id: &str,
        target_group_id: &str,
        zone: DockDropZone,
        split_ratio: f64,
    ) -> Result<(), DockMoveError> {
        if !self.panel_by_id.contains_key(panel_id) {
            return Err(DockMoveError::UnknownPanel(panel_id.to_owned()));
        }
        let groups = self.groups();
        let Some(target_grp) = groups.iter().find(|g| g.group_id == target_group_id) else {
            return Err(DockMoveError::UnknownTargetGroup(
                target_group_id.to_owned(),
            ));
        };
        if target_grp.tabs.len() == 1 && target_grp.tabs[0] == panel_id {
            return Err(DockMoveError::SameSinglePanelGroup);
        }

        // Anchor to a surviving tab inside `target_grp` (not `panel_id` itself!) so path lookup
        // stays valid even after removing `panel_id` from its old group collapses an ancestor split!
        let Some(anchor_tab) = target_grp
            .tabs
            .iter()
            .find(|t| t.as_str() != panel_id)
            .cloned()
        else {
            return Err(DockMoveError::SameSinglePanelGroup);
        };

        let without_panel = Self::remove_panel_from_node(self.root.clone(), panel_id)
            .ok_or(DockMoveError::SameSinglePanelGroup)?;

        let ratio = if split_ratio.is_finite() {
            split_ratio.clamp(MIN_DOCK_RATIO, MAX_DOCK_RATIO)
        } else {
            0.5
        };
        let candidate =
            Self::insert_panel_at_anchor(without_panel, &anchor_tab, panel_id, zone, ratio);
        if candidate.depth() > MAX_DOCK_DEPTH {
            return Err(DockMoveError::MaxDepthExceeded);
        }
        self.root = candidate;
        self.focused_panel_id = Some(panel_id.to_owned());
        Ok(())
    }

    fn insert_panel_at_anchor(
        node: DockNode,
        anchor_tab: &str,
        panel_id: &str,
        zone: DockDropZone,
        ratio: f64,
    ) -> DockNode {
        match node {
            DockNode::Tabs { mut tabs, active } => {
                if !tabs.iter().any(|t| t == anchor_tab) {
                    return DockNode::Tabs { tabs, active };
                }
                match zone {
                    DockDropZone::Center => {
                        if !tabs.iter().any(|t| t == panel_id) {
                            tabs.push(panel_id.to_owned());
                        }
                        DockNode::Tabs {
                            tabs,
                            active: panel_id.to_owned(),
                        }
                    }
                    DockDropZone::Left => DockNode::split(
                        DockAxis::Horizontal,
                        ratio,
                        DockNode::tabs(vec![panel_id.to_owned()], panel_id.to_owned()),
                        DockNode::Tabs { tabs, active },
                    ),
                    DockDropZone::Right => DockNode::split(
                        DockAxis::Horizontal,
                        1.0 - ratio,
                        DockNode::Tabs { tabs, active },
                        DockNode::tabs(vec![panel_id.to_owned()], panel_id.to_owned()),
                    ),
                    DockDropZone::Top => DockNode::split(
                        DockAxis::Vertical,
                        ratio,
                        DockNode::tabs(vec![panel_id.to_owned()], panel_id.to_owned()),
                        DockNode::Tabs { tabs, active },
                    ),
                    DockDropZone::Bottom => DockNode::split(
                        DockAxis::Vertical,
                        1.0 - ratio,
                        DockNode::Tabs { tabs, active },
                        DockNode::tabs(vec![panel_id.to_owned()], panel_id.to_owned()),
                    ),
                }
            }
            DockNode::Split {
                axis,
                ratio: cur_r,
                first,
                second,
            } => DockNode::Split {
                axis,
                ratio: cur_r,
                first: Box::new(Self::insert_panel_at_anchor(
                    *first, anchor_tab, panel_id, zone, ratio,
                )),
                second: Box::new(Self::insert_panel_at_anchor(
                    *second, anchor_tab, panel_id, zone, ratio,
                )),
            },
        }
    }

    /// Serializes the active dock tree into the canonical `schema: 1` JSON snapshot
    /// (`HANDOFF.md` §07: strictly panel keys, split axes, ratios, and active tab keys;
    /// NEVER `WidgetRef`, `Area`, PID, or data row indices!).
    pub fn to_json_pretty(&self) -> String {
        let mut out = String::from("{\n  \"schema\": 1,\n  \"root\": ");
        Self::write_node_json(&self.root, 2, &mut out);
        out.push_str("\n}");
        out
    }

    fn write_node_json(node: &DockNode, indent: usize, out: &mut String) {
        let pad = " ".repeat(indent);
        let inner = " ".repeat(indent + 2);
        match node {
            DockNode::Tabs { tabs, active } => {
                out.push_str("{ \"tabs\": [");
                for (i, t) in tabs.iter().enumerate() {
                    if i > 0 {
                        out.push_str(", ");
                    }
                    Self::write_escaped_json_str(t, out);
                }
                out.push_str("], \"active\": ");
                Self::write_escaped_json_str(active, out);
                out.push_str(" }");
            }
            DockNode::Split {
                axis,
                ratio,
                first,
                second,
            } => {
                out.push_str("{\n");
                out.push_str(&inner);
                out.push_str("\"axis\": ");
                Self::write_escaped_json_str(axis.as_str(), out);
                out.push_str(",\n");
                out.push_str(&inner);
                out.push_str(&format!("\"ratio\": {:.4},\n", ratio));
                out.push_str(&inner);
                out.push_str("\"first\": ");
                Self::write_node_json(first, indent + 2, out);
                out.push_str(",\n");
                out.push_str(&inner);
                out.push_str("\"second\": ");
                Self::write_node_json(second, indent + 2, out);
                out.push('\n');
                out.push_str(&pad);
                out.push('}');
            }
        }
    }

    fn write_escaped_json_str(s: &str, out: &mut String) {
        out.push('"');
        for ch in s.chars() {
            match ch {
                '"' => out.push_str("\\\""),
                '\\' => out.push_str("\\\\"),
                '\n' => out.push_str("\\n"),
                '\r' => out.push_str("\\r"),
                '\t' => out.push_str("\\t"),
                c if c.is_control() => out.push_str(&format!("\\u{:04x}", c as u32)),
                c => out.push(c),
            }
        }
        out.push('"');
    }

    /// Executes the 6-stage `HANDOFF.md` §07 recovery pipeline from a host-supplied JSON snapshot:
    /// 1. Validate schema version (`0` legacy migrated -> `1`; `> 1` or corrupt -> degraded fallback) & tree depth.
    /// 2. Migrate panel keys (`key_migrations`).
    /// 3. Deduplicate repeated panel keys & filter missing/uninstalled plugin panels.
    /// 4. Collapse empty branches (guaranteeing `primary_panel_id` remains visible).
    /// 5. Fix active tab keys & clamp out-of-range/non-finite ratios.
    /// 6. Reconcile focus & preserve `unrecovered_raw_snapshot` whenever anything could not be restored cleanly.
    pub fn restore_from_json(&mut self, raw_json: &str) -> DockRecoveryReport {
        let mut report = DockRecoveryReport::default();
        let parsed = match parse_json_value(raw_json) {
            Ok(v) => v,
            Err(err) => {
                report.degraded = true;
                report.fatal_reason = Some(format!("Invalid JSON: {err}"));
                report.unrecovered_raw_snapshot = Some(raw_json.to_owned());
                self.root = self.sanitize_tree(
                    self.default_root.clone(),
                    &mut DockRecoveryReport::default(),
                );
                self.reconcile_focus();
                self.last_recovery = Some(report.clone());
                return report;
            }
        };

        let Some(obj) = parsed.as_object() else {
            report.degraded = true;
            report.fatal_reason = Some("Root JSON value must be an object".to_owned());
            report.unrecovered_raw_snapshot = Some(raw_json.to_owned());
            self.root = self.sanitize_tree(
                self.default_root.clone(),
                &mut DockRecoveryReport::default(),
            );
            self.reconcile_focus();
            self.last_recovery = Some(report.clone());
            return report;
        };

        // Stage 1: Schema version check (`schema: 1`, legacy `0` or omitted -> migrated to `1`)
        let schema_num = match obj.get("schema") {
            Some(JsonVal::Number(n)) if *n >= 0.0 && (*n - n.round()).abs() < 1e-6 => {
                n.round() as u32
            }
            None => 0,
            _ => u32::MAX,
        };
        if schema_num == 0 {
            report.migrated_from_schema = Some(0);
        } else if schema_num != CURRENT_DOCK_SCHEMA {
            report.degraded = true;
            report.fatal_reason = Some(format!("Unsupported dock schema version: {schema_num}"));
            report.unrecovered_raw_snapshot = Some(raw_json.to_owned());
            self.root = self.sanitize_tree(
                self.default_root.clone(),
                &mut DockRecoveryReport::default(),
            );
            self.reconcile_focus();
            self.last_recovery = Some(report.clone());
            return report;
        }

        let Some(root_val) = obj.get("root") else {
            report.degraded = true;
            report.fatal_reason = Some("Missing `root` node in dock snapshot".to_owned());
            report.unrecovered_raw_snapshot = Some(raw_json.to_owned());
            self.root = self.sanitize_tree(
                self.default_root.clone(),
                &mut DockRecoveryReport::default(),
            );
            self.reconcile_focus();
            self.last_recovery = Some(report.clone());
            return report;
        };

        let raw_tree = match Self::decode_raw_node(root_val, 1, &mut report) {
            Ok(node) => node,
            Err(err) => {
                report.degraded = true;
                report.fatal_reason = Some(err);
                report.unrecovered_raw_snapshot = Some(raw_json.to_owned());
                self.root = self.sanitize_tree(
                    self.default_root.clone(),
                    &mut DockRecoveryReport::default(),
                );
                self.reconcile_focus();
                self.last_recovery = Some(report.clone());
                return report;
            }
        };

        // Stages 2..=5: Migrate keys -> deduplicate & filter missing -> collapse empty -> clamp ratio & active
        self.root = self.sanitize_tree(raw_tree, &mut report);

        if report.degraded
            || !report.missing_panels.is_empty()
            || !report.deduplicated_keys.is_empty()
            || report.depth_truncated
            || report.migrated_from_schema.is_some()
            || !report.migrated_keys.is_empty()
        {
            report.unrecovered_raw_snapshot = Some(raw_json.to_owned());
        }
        if !report.missing_panels.is_empty()
            || !report.deduplicated_keys.is_empty()
            || report.clamped_ratios > 0
            || report.collapsed_empty_branches > 0
            || report.depth_truncated
        {
            report.degraded = true;
        }

        // Stage 6: Reconcile focus onto a valid restored panel
        self.reconcile_focus();
        self.last_recovery = Some(report.clone());
        report
    }

    fn decode_raw_node(
        val: &JsonVal,
        depth: usize,
        report: &mut DockRecoveryReport,
    ) -> Result<DockNode, String> {
        let Some(obj) = val.as_object() else {
            return Err("Dock node must be a JSON object".to_owned());
        };
        if depth > MAX_DOCK_DEPTH {
            report.depth_truncated = true;
            // Flatten over-deep subtrees into a single Tabs leaf so valid panel keys aren't crashed on!
            let mut flat_tabs = Vec::new();
            Self::harvest_tabs_from_json(val, &mut flat_tabs, 0);
            let active = flat_tabs.first().cloned().unwrap_or_default();
            return Ok(DockNode::Tabs {
                tabs: flat_tabs,
                active,
            });
        }

        if let Some(tabs_val) = obj.get("tabs") {
            let Some(arr) = tabs_val.as_array() else {
                return Err("`tabs` field must be an array of panel keys".to_owned());
            };
            let mut tabs = Vec::with_capacity(arr.len());
            for item in arr {
                if let Some(s) = item.as_str() {
                    tabs.push(s.to_owned());
                }
            }
            let active = obj
                .get("active")
                .and_then(JsonVal::as_str)
                .unwrap_or("")
                .to_owned();
            return Ok(DockNode::Tabs { tabs, active });
        }

        if obj.contains_key("first") || obj.contains_key("second") || obj.contains_key("axis") {
            let axis = obj
                .get("axis")
                .and_then(JsonVal::as_str)
                .and_then(DockAxis::from_str_name)
                .unwrap_or_else(|| {
                    report.degraded = true;
                    DockAxis::Horizontal
                });
            let raw_ratio = match obj.get("ratio") {
                Some(JsonVal::Number(n)) => *n,
                _ => {
                    report.clamped_ratios += 1;
                    0.5
                }
            };
            let first_val = obj
                .get("first")
                .ok_or_else(|| "Split node missing `first`".to_owned())?;
            let second_val = obj
                .get("second")
                .ok_or_else(|| "Split node missing `second`".to_owned())?;
            let first = Self::decode_raw_node(first_val, depth + 1, report)?;
            let second = Self::decode_raw_node(second_val, depth + 1, report)?;
            return Ok(DockNode::Split {
                axis,
                ratio: raw_ratio,
                first: Box::new(first),
                second: Box::new(second),
            });
        }

        Err("Dock node object has neither `tabs` nor `first`/`second`".to_owned())
    }

    fn harvest_tabs_from_json(val: &JsonVal, out: &mut Vec<String>, guard_depth: usize) {
        if guard_depth > 32 {
            return;
        }
        let Some(obj) = val.as_object() else {
            return;
        };
        if let Some(arr) = obj.get("tabs").and_then(JsonVal::as_array) {
            for item in arr {
                if let Some(s) = item.as_str() {
                    out.push(s.to_owned());
                }
            }
        }
        if let Some(f) = obj.get("first") {
            Self::harvest_tabs_from_json(f, out, guard_depth + 1);
        }
        if let Some(s) = obj.get("second") {
            Self::harvest_tabs_from_json(s, out, guard_depth + 1);
        }
    }

    fn sanitize_tree(&self, raw: DockNode, report: &mut DockRecoveryReport) -> DockNode {
        let mut seen = HashSet::new();
        let cleaned = self.sanitize_node(raw, &mut seen, 1, report);
        let mut root = match cleaned {
            Some(node) => node,
            None => {
                report.degraded = true;
                report.collapsed_empty_branches += 1;
                DockNode::tabs(
                    vec![self.primary_panel_id.clone()],
                    self.primary_panel_id.clone(),
                )
            }
        };

        // Guarantee the primary workspace panel (`primary_panel_id`, e.g. core `"editor"`) is ALWAYS
        // visible after degraded recovery so missing plugins never leave the user without their core editor!
        if !root.contains_panel(&self.primary_panel_id)
            && self.panel_by_id.contains_key(&self.primary_panel_id)
        {
            report.degraded = true;
            Self::inject_primary_into_first_group(&mut root, &self.primary_panel_id);
        }
        root
    }

    fn inject_primary_into_first_group(node: &mut DockNode, primary_id: &str) {
        match node {
            DockNode::Tabs { tabs, active } => {
                tabs.insert(0, primary_id.to_owned());
                if active.is_empty() {
                    *active = primary_id.to_owned();
                }
            }
            DockNode::Split { first, .. } => {
                Self::inject_primary_into_first_group(first, primary_id);
            }
        }
    }

    fn sanitize_node(
        &self,
        node: DockNode,
        seen: &mut HashSet<String>,
        depth: usize,
        report: &mut DockRecoveryReport,
    ) -> Option<DockNode> {
        if depth > MAX_DOCK_DEPTH {
            report.depth_truncated = true;
            let mut raw_ids = Vec::new();
            node.collect_panel_ids(&mut raw_ids);
            return self.sanitize_tabs_leaf(raw_ids, String::new(), seen, report);
        }

        match node {
            DockNode::Tabs { tabs, active } => self.sanitize_tabs_leaf(tabs, active, seen, report),
            DockNode::Split {
                axis,
                ratio,
                first,
                second,
            } => {
                let clamped =
                    if !ratio.is_finite() || !(MIN_DOCK_RATIO..=MAX_DOCK_RATIO).contains(&ratio) {
                        report.clamped_ratios += 1;
                        if ratio.is_finite() {
                            ratio.clamp(MIN_DOCK_RATIO, MAX_DOCK_RATIO)
                        } else {
                            0.5
                        }
                    } else {
                        ratio
                    };
                let f = self.sanitize_node(*first, seen, depth + 1, report);
                let s = self.sanitize_node(*second, seen, depth + 1, report);
                match (f, s) {
                    (Some(nf), Some(ns)) => Some(DockNode::Split {
                        axis,
                        ratio: clamped,
                        first: Box::new(nf),
                        second: Box::new(ns),
                    }),
                    (Some(only), None) | (None, Some(only)) => {
                        report.collapsed_empty_branches += 1;
                        Some(only)
                    }
                    (None, None) => {
                        report.collapsed_empty_branches += 1;
                        None
                    }
                }
            }
        }
    }

    fn sanitize_tabs_leaf(
        &self,
        raw_tabs: Vec<String>,
        raw_active: String,
        seen: &mut HashSet<String>,
        report: &mut DockRecoveryReport,
    ) -> Option<DockNode> {
        let mut kept = Vec::new();
        for raw_key in raw_tabs {
            let trimmed = raw_key.trim();
            if trimmed.is_empty() {
                continue;
            }
            // Stage 2: Migrate legacy panel keys
            let mapped = if let Some(target) = self.key_migrations.get(trimmed) {
                report
                    .migrated_keys
                    .push((trimmed.to_owned(), target.clone()));
                target.clone()
            } else {
                trimmed.to_owned()
            };

            // Stage 3: Filter unregistered / uninstalled plugin panels & deduplicate
            if !self.panel_by_id.contains_key(&mapped) {
                if !report.missing_panels.contains(&mapped) {
                    report.missing_panels.push(mapped);
                }
                continue;
            }
            if !seen.insert(mapped.clone()) {
                report.deduplicated_keys.push(mapped);
                continue;
            }
            kept.push(mapped);
        }

        // Stage 4: Collapse empty tab groups
        if kept.is_empty() {
            return None;
        }

        // Stage 5: Reconcile active tab key (including migrated active key!)
        let mapped_active = self
            .key_migrations
            .get(raw_active.trim())
            .cloned()
            .unwrap_or_else(|| raw_active.trim().to_owned());
        let active = if kept.iter().any(|k| k == &mapped_active) {
            mapped_active
        } else {
            kept[0].clone()
        };
        Some(DockNode::Tabs { tabs: kept, active })
    }

    fn reconcile_focus(&mut self) {
        if let Some(cur) = self.focused_panel_id.as_deref() {
            if self.root.contains_panel(cur) {
                return;
            }
        }
        if self.root.contains_panel(&self.primary_panel_id) {
            self.focused_panel_id = Some(self.primary_panel_id.clone());
        } else {
            self.focused_panel_id = self.groups().first().map(|g| g.active.clone());
        }
    }
}

// ============================================================================
// Minimal, zero-dependency, `#![forbid(unsafe_code)]` JSON parser for Dock trees
// ============================================================================

#[derive(Clone, Debug, PartialEq)]
enum JsonVal {
    Null,
    Bool(bool),
    Number(f64),
    Str(String),
    Array(Vec<JsonVal>),
    Object(BTreeMap<String, JsonVal>),
}

impl JsonVal {
    fn as_object(&self) -> Option<&BTreeMap<String, JsonVal>> {
        if let Self::Object(m) = self {
            Some(m)
        } else {
            None
        }
    }

    fn as_array(&self) -> Option<&[JsonVal]> {
        if let Self::Array(a) = self {
            Some(a)
        } else {
            None
        }
    }

    fn as_str(&self) -> Option<&str> {
        if let Self::Str(s) = self {
            Some(s)
        } else {
            None
        }
    }
}

struct JsonParser<'a> {
    bytes: &'a [u8],
    src: &'a str,
    pos: usize,
}

fn parse_json_value(src: &str) -> Result<JsonVal, String> {
    let mut p = JsonParser {
        bytes: src.as_bytes(),
        src,
        pos: 0,
    };
    p.skip_ws();
    let val = p.parse_val(0)?;
    p.skip_ws();
    if p.pos != p.bytes.len() {
        return Err(format!("Trailing characters at byte {}", p.pos));
    }
    Ok(val)
}

impl<'a> JsonParser<'a> {
    fn skip_ws(&mut self) {
        while self.pos < self.bytes.len()
            && matches!(self.bytes[self.pos], b' ' | b'\t' | b'\n' | b'\r')
        {
            self.pos += 1;
        }
    }

    fn peek(&self) -> Option<u8> {
        self.bytes.get(self.pos).copied()
    }

    fn parse_val(&mut self, depth: usize) -> Result<JsonVal, String> {
        if depth > 48 {
            return Err("JSON nesting depth exceeded 48".to_owned());
        }
        self.skip_ws();
        match self.peek() {
            Some(b'{') => self.parse_obj(depth + 1),
            Some(b'[') => self.parse_arr(depth + 1),
            Some(b'"') => self.parse_str().map(JsonVal::Str),
            Some(b't') if self.src[self.pos..].starts_with("true") => {
                self.pos += 4;
                Ok(JsonVal::Bool(true))
            }
            Some(b'f') if self.src[self.pos..].starts_with("false") => {
                self.pos += 5;
                Ok(JsonVal::Bool(false))
            }
            Some(b'n') if self.src[self.pos..].starts_with("null") => {
                self.pos += 4;
                Ok(JsonVal::Null)
            }
            Some(c) if c == b'-' || c.is_ascii_digit() => self.parse_num().map(JsonVal::Number),
            Some(c) => Err(format!(
                "Unexpected character {:?} at byte {}",
                c as char, self.pos
            )),
            None => Err("Unexpected end of JSON".to_owned()),
        }
    }

    fn parse_obj(&mut self, depth: usize) -> Result<JsonVal, String> {
        self.pos += 1; // '{'
        self.skip_ws();
        let mut map = BTreeMap::new();
        if self.peek() == Some(b'}') {
            self.pos += 1;
            return Ok(JsonVal::Object(map));
        }
        loop {
            self.skip_ws();
            if self.peek() != Some(b'"') {
                return Err(format!("Expected object key string at byte {}", self.pos));
            }
            let key = self.parse_str()?;
            self.skip_ws();
            if self.peek() != Some(b':') {
                return Err(format!("Expected ':' at byte {}", self.pos));
            }
            self.pos += 1;
            let val = self.parse_val(depth)?;
            map.insert(key, val);
            self.skip_ws();
            match self.peek() {
                Some(b',') => self.pos += 1,
                Some(b'}') => {
                    self.pos += 1;
                    return Ok(JsonVal::Object(map));
                }
                _ => return Err(format!("Expected ',' or '}}' at byte {}", self.pos)),
            }
        }
    }

    fn parse_arr(&mut self, depth: usize) -> Result<JsonVal, String> {
        self.pos += 1; // '['
        self.skip_ws();
        let mut arr = Vec::new();
        if self.peek() == Some(b']') {
            self.pos += 1;
            return Ok(JsonVal::Array(arr));
        }
        loop {
            arr.push(self.parse_val(depth)?);
            self.skip_ws();
            match self.peek() {
                Some(b',') => self.pos += 1,
                Some(b']') => {
                    self.pos += 1;
                    return Ok(JsonVal::Array(arr));
                }
                _ => return Err(format!("Expected ',' or ']' at byte {}", self.pos)),
            }
        }
    }

    fn parse_str(&mut self) -> Result<String, String> {
        self.pos += 1; // '"'
        let mut out = String::new();
        while self.pos < self.bytes.len() {
            let b = self.bytes[self.pos];
            if b == b'"' {
                self.pos += 1;
                return Ok(out);
            }
            if b == b'\\' {
                self.pos += 1;
                let esc = *self
                    .bytes
                    .get(self.pos)
                    .ok_or_else(|| "Unterminated escape".to_owned())?;
                self.pos += 1;
                match esc {
                    b'"' => out.push('"'),
                    b'\\' => out.push('\\'),
                    b'/' => out.push('/'),
                    b'n' => out.push('\n'),
                    b'r' => out.push('\r'),
                    b't' => out.push('\t'),
                    b'b' => out.push('\u{0008}'),
                    b'f' => out.push('\u{000c}'),
                    b'u' => {
                        if self.pos + 4 > self.bytes.len() {
                            return Err("Truncated \\uXXXX escape".to_owned());
                        }
                        let hex = &self.src[self.pos..self.pos + 4];
                        let code = u32::from_str_radix(hex, 16)
                            .map_err(|_| format!("Invalid \\u{hex} escape"))?;
                        let ch = char::from_u32(code)
                            .ok_or_else(|| format!("Invalid scalar \\u{hex}"))?;
                        out.push(ch);
                        self.pos += 4;
                    }
                    other => return Err(format!("Invalid escape \\{}", other as char)),
                }
                continue;
            }
            let ch = self.src[self.pos..]
                .chars()
                .next()
                .ok_or_else(|| "Invalid UTF-8".to_owned())?;
            out.push(ch);
            self.pos += ch.len_utf8();
        }
        Err("Unterminated string literal".to_owned())
    }

    fn parse_num(&mut self) -> Result<f64, String> {
        let start = self.pos;
        if self.peek() == Some(b'-') {
            self.pos += 1;
        }
        while self
            .peek()
            .is_some_and(|c| c.is_ascii_digit() || matches!(c, b'.' | b'e' | b'E' | b'+' | b'-'))
        {
            self.pos += 1;
        }
        self.src[start..self.pos]
            .parse::<f64>()
            .map_err(|_| format!("Invalid number at byte {start}"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_dock() -> DockState {
        let panels = vec![
            DockPanelSpec::new("files", "Explorer"),
            DockPanelSpec::new("editor", "SQL Grid").pinned_primary(),
            DockPanelSpec::new("table", "Summary"),
            DockPanelSpec::new("inspector", "Details"),
        ];
        let default_tree = DockNode::split(
            DockAxis::Horizontal,
            0.24,
            DockNode::tabs(vec!["files"], "files"),
            DockNode::tabs(vec!["editor", "table"], "table"),
        );
        let mut st = DockState::new(panels, "editor", default_tree);
        let mut mig = BTreeMap::new();
        mig.insert("legacy_tree".to_owned(), "files".to_owned());
        mig.insert("old_grid".to_owned(), "editor".to_owned());
        st.set_key_migrations(mig);
        st
    }

    #[test]
    fn dock_schema1_roundtrips_and_recovers_missing_plugin_duplicates_empty_branches_bad_ratios_and_old_schema(
    ) {
        let mut dock = sample_dock();

        // 1. Canonical HANDOFF §07 schema:1 JSON roundtrip!
        let handoff_json = r#"{
  "schema": 1,
  "root": {
    "axis": "horizontal",
    "ratio": 0.24,
    "first": { "tabs": ["files"], "active": "files" },
    "second": { "tabs": ["editor", "table"], "active": "table" }
  }
}"#;
        let rep_clean = dock.restore_from_json(handoff_json);
        assert!(
            !rep_clean.degraded,
            "clean schema:1 should not degrade: {rep_clean:?}"
        );
        assert!(rep_clean.unrecovered_raw_snapshot.is_none());
        let saved = dock.to_json_pretty();
        let rep_rt = dock.restore_from_json(&saved);
        assert!(!rep_rt.degraded);
        assert_eq!(dock.groups().len(), 2);
        assert_eq!(dock.groups()[1].active, "table");

        // 2. Degraded recovery: legacy schema 0, migrated keys (`legacy_tree` -> `files`),
        //    duplicate key (`files` twice), uninstalled plugin (`deleted_metrics_plugin`),
        //    empty group (`{"tabs": []}`), and illegal ratios (`-3.0` and `9.5`)!
        let dirty_snapshot = r#"{
  "schema": 0,
  "root": {
    "axis": "horizontal",
    "ratio": -3.0,
    "first": {
      "axis": "vertical",
      "ratio": 9.5,
      "first": { "tabs": ["legacy_tree", "deleted_metrics_plugin"], "active": "deleted_metrics_plugin" },
      "second": { "tabs": [] }
    },
    "second": { "tabs": ["files", "table"], "active": "unknown_tab" }
  }
}"#;
        let rep = dock.restore_from_json(dirty_snapshot);
        assert!(rep.degraded);
        assert_eq!(rep.migrated_from_schema, Some(0));
        assert_eq!(
            rep.migrated_keys,
            vec![("legacy_tree".to_owned(), "files".to_owned())]
        );
        assert_eq!(
            rep.missing_panels,
            vec!["deleted_metrics_plugin".to_owned()]
        );
        assert_eq!(rep.deduplicated_keys, vec!["files".to_owned()]);
        assert!(rep.collapsed_empty_branches >= 1);
        assert!(rep.clamped_ratios >= 2);
        // Raw snapshot MUST be preserved verbatim for the host!
        assert_eq!(
            rep.unrecovered_raw_snapshot.as_deref(),
            Some(dirty_snapshot)
        );
        // Primary workspace `"editor"` MUST still be visible even though it was omitted in `dirty_snapshot`!
        assert!(
            dock.root().contains_panel("editor"),
            "primary workspace `editor` must stay visible after degraded recovery: {:?}",
            dock.root()
        );

        // 3. Unsupported future schema (99) & corrupt JSON preserve raw snapshot & keep primary visible!
        let future_raw = r#"{ "schema": 99, "root": { "tabs": ["files"] } }"#;
        let rep_fut = dock.restore_from_json(future_raw);
        assert!(rep_fut.degraded);
        assert_eq!(
            rep_fut.unrecovered_raw_snapshot.as_deref(),
            Some(future_raw)
        );
        assert!(dock.root().contains_panel("editor"));

        // 4. Drag/keyboard split, re-dock, reset-to-default & multi-window isolation!
        dock.reset_to_default();
        assert_eq!(dock.groups().len(), 2);
        // Move `table` from group `root.1` to `Bottom` of `root.1` -> 3 groups!
        dock.move_panel("table", "root.1", DockDropZone::Bottom, 0.35)
            .unwrap();
        assert_eq!(dock.groups().len(), 3);
        // Re-dock `table` back into `Center` of `root.0` (`files`) -> collapses bottom split back to 2 groups!
        dock.move_panel("table", "root.0", DockDropZone::Center, 0.5)
            .unwrap();
        assert_eq!(dock.groups().len(), 2);
        assert_eq!(dock.groups()[0].tabs, vec!["files", "table"]);
        assert_eq!(dock.groups()[0].active, "table");

        // Second window instance is 100% isolated from resetting window A!
        let win_b = dock.clone();
        dock.reset_to_default();
        assert_eq!(dock.groups()[0].tabs, vec!["files"]);
        assert_eq!(win_b.groups()[0].tabs, vec!["files", "table"]);
    }
}
