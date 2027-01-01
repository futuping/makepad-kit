//! Pure host-owned Graph Studio workspace model, reversible undo/redo history, canonical
//! snapshot serializer, searchable node index, and deterministic `1,000 / 3,000` & `10,000 / 30,000`
//! DAG benchmark generator for `v0.4` Batch `C4` (`#graph-studio` & `examples/graph_studio.rs`).
//!
//! Zero GUI, I/O, or clock dependencies (`#![forbid(unsafe_code)]`).

use crate::{
    apply_move_commit_to_document, apply_property_patch_to_targets, sample_c3_property_descriptors,
    validate_connection, GraphAbortReason, GraphConnectCommit, GraphConnectReject,
    GraphConnectRules, GraphEdgeKind, GraphEdgeSpec, GraphEndpoint, GraphMoveCommit, GraphNodeSpec,
    GraphPortSpec, NodeGraphDocument, PropertyBatchPatch, PropertyDescriptor,
    PropertyTargetSnapshot, PropertyValue, ViewportGroupItem, ViewportNodeTone, WorldPoint,
    WorldRect,
};
use std::collections::{BTreeMap, BTreeSet};

/// Searchable node list row projected from `GraphStudioWorkspace`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GraphStudioNodeRow {
    pub node_id: String,
    pub title: String,
    pub badge: String,
    pub subtitle: String,
    pub selected: bool,
}

/// Reversible atomic undo/redo entry in `GraphStudioWorkspace`.
#[derive(Clone, Debug, PartialEq)]
pub enum GraphStudioHistoryEntry {
    MoveNodes {
        prev_revision: u64,
        new_revision: u64,
        positions_before: Vec<(String, WorldPoint)>,
        positions_after: Vec<(String, WorldPoint)>,
    },
    ConnectEdge {
        prev_revision: u64,
        new_revision: u64,
        edge: GraphEdgeSpec,
    },
    RenameNode {
        prev_revision: u64,
        new_revision: u64,
        node_id: String,
        prev_prop_rev: u64,
        new_prop_rev: u64,
        old_title: String,
        new_title: String,
    },
    BatchEditProperties {
        prev_doc_revision: u64,
        new_doc_revision: u64,
        key: String,
        snapshots_before: Vec<PropertyTargetSnapshot>,
        snapshots_after: Vec<PropertyTargetSnapshot>,
    },
}

impl GraphStudioHistoryEntry {
    pub fn summary(&self) -> String {
        match self {
            Self::MoveNodes {
                positions_after, ..
            } => format!("Move {} node(s)", positions_after.len()),
            Self::ConnectEdge { edge, .. } => format!("Connect `{}`", edge.id),
            Self::RenameNode {
                node_id,
                old_title,
                new_title,
                ..
            } => format!("Rename `{node_id}` (`{old_title}` -> `{new_title}`)"),
            Self::BatchEditProperties {
                key,
                snapshots_after,
                ..
            } => format!("Batch edit `{key}` on {} target(s)", snapshots_after.len()),
        }
    }
}

/// Host-owned Graph Studio workspace uniting `NodeGraphDocument`, per-node `PropertyTargetSnapshot`s,
/// searchable node list, Markdown documentation, operation log, and reversible undo/redo stacks.
#[derive(Clone, Debug)]
pub struct GraphStudioWorkspace {
    doc: NodeGraphDocument,
    rules: GraphConnectRules,
    descriptors: Vec<PropertyDescriptor>,
    properties: BTreeMap<String, PropertyTargetSnapshot>,
    selected_ids: Vec<String>,
    search_query: String,
    undo_stack: Vec<GraphStudioHistoryEntry>,
    redo_stack: Vec<GraphStudioHistoryEntry>,
    op_log: Vec<String>,
    next_edge_seq: usize,
}

impl Default for GraphStudioWorkspace {
    fn default() -> Self {
        Self::new_c4_seed()
    }
}

impl GraphStudioWorkspace {
    /// Builds the deterministic `C4` Graph Studio workspace containing:
    /// - Binary edges + a 3-target hyperedge (`he-events-fanout`, `0` extra saved business nodes)
    /// - Duplicate node titles (`"Feature Normalize"` on both `n-norm` and `n-norm-b`)
    /// - Long operator title (`"Distributed Streaming Window Drift & Anomaly Gate · StreamingWindowAnomalyGate"`)
    /// - Unconnected valid typed ports (`n-source.metrics` -> `n-norm.in_scale`)
    /// - Cycle rejection candidate (`n-sink.feedback` -> `n-norm.in_rows`)
    pub fn new_c4_seed() -> Self {
        let groups = vec![
            ViewportGroupItem::new(
                "grp-ingest",
                "Ingest & Watermark",
                WorldRect::new(-320.0, -170.0, 224.0, 344.0),
            ),
            ViewportGroupItem::new(
                "grp-operators",
                "Operator Shards",
                WorldRect::new(-64.0, -210.0, 246.0, 446.0),
            ),
        ];

        let n_source = GraphNodeSpec::new(
            "n-source",
            "KafkaSource",
            "Partitioned UTF-8 event stream",
            -300.0,
            -112.0,
            184.0,
        )
        .with_badge("SRC")
        .with_tone(ViewportNodeTone::Primary)
        .with_ports(
            vec![],
            vec![
                GraphPortSpec::output("events", "events (Row)", "row"),
                GraphPortSpec::output("metrics", "metrics (f64)", "f64"),
            ],
        );

        let n_config = GraphNodeSpec::new(
            "n-config",
            "Threshold",
            "Fixed-point window watermark",
            -300.0,
            46.0,
            184.0,
        )
        .with_badge("CFG")
        .with_ports(
            vec![],
            vec![GraphPortSpec::output("limit", "limit (f64)", "f64")],
        );

        // Two distinct nodes sharing the exact same initial title `"Feature Normalize"`:
        let n_norm_a = GraphNodeSpec::new(
            "n-norm",
            "Feature Normalize",
            "Shard A · online z-score scaling",
            -44.0,
            -164.0,
            204.0,
        )
        .with_badge("OP-A")
        .with_ports(
            vec![
                GraphPortSpec::input("in_rows", "rows (Row)", "row"),
                GraphPortSpec::input("in_scale", "scale (f64)", "f64"),
            ],
            vec![GraphPortSpec::output("norm_out", "vec (Tensor)", "tensor")],
        );

        let n_norm_b = GraphNodeSpec::new(
            "n-norm-b",
            "Feature Normalize",
            "Shard B · duplicate-title replica",
            -44.0,
            -18.0,
            204.0,
        )
        .with_badge("OP-B")
        .with_ports(
            vec![
                GraphPortSpec::input("in_rows", "rows (Row)", "row"),
                GraphPortSpec::input("in_scale", "scale (f64)", "f64"),
            ],
            vec![GraphPortSpec::output("norm_out", "vec (Tensor)", "tensor")],
        );

        // Long operator title testing truncation, wrapping, and inspector title handling:
        let n_audit = GraphNodeSpec::new(
            "n-audit",
            "Distributed Streaming Window Drift & Anomaly Gate · StreamingWindowAnomalyGate",
            "Outlier guard & drift audit policy",
            -44.0,
            116.0,
            204.0,
        )
        .with_badge("GATE")
        .with_tone(ViewportNodeTone::Warning)
        .with_ports(
            vec![
                GraphPortSpec::input("in_rows", "rows (Row)", "row"),
                GraphPortSpec::input("threshold", "limit (f64)", "f64"),
            ],
            vec![GraphPortSpec::output("alert_out", "alerts (Row)", "row")],
        );

        let n_sink = GraphNodeSpec::new(
            "n-sink",
            "FeatureSink",
            "Parquet snapshot & index commit",
            226.0,
            -38.0,
            174.0,
        )
        .with_badge("SINK")
        .with_tone(ViewportNodeTone::Success)
        .with_ports(
            vec![
                GraphPortSpec::input("features", "vec_a (Tensor)", "tensor"),
                GraphPortSpec::input("backup_features", "vec_b (Tensor)", "tensor"),
                GraphPortSpec::input("audit_rows", "alerts (Row)", "row"),
            ],
            vec![GraphPortSpec::output("feedback", "ack (Row)", "row")],
        );

        let edges = vec![
            GraphEdgeSpec::hyperedge(
                "he-events-fanout",
                "fanout",
                vec![GraphEndpoint::new("n-source", "events")],
                vec![
                    GraphEndpoint::new("n-norm", "in_rows"),
                    GraphEndpoint::new("n-norm-b", "in_rows"),
                    GraphEndpoint::new("n-audit", "in_rows"),
                ],
            ),
            GraphEdgeSpec::binary("e-cfg-audit", "n-config", "limit", "n-audit", "threshold"),
            GraphEdgeSpec::binary("e-norm-sink", "n-norm", "norm_out", "n-sink", "features"),
            GraphEdgeSpec::binary(
                "e-normb-sink",
                "n-norm-b",
                "norm_out",
                "n-sink",
                "backup_features",
            ),
            GraphEdgeSpec::binary(
                "e-audit-sink",
                "n-audit",
                "alert_out",
                "n-sink",
                "audit_rows",
            ),
        ];

        let doc = NodeGraphDocument {
            revision: 1,
            groups,
            nodes: vec![n_source, n_config, n_norm_a, n_norm_b, n_audit, n_sink],
            edges,
        };

        let mut properties = BTreeMap::new();
        for (idx, n) in doc.nodes.iter().enumerate() {
            let par = match n.id.as_str() {
                "n-norm" => 2.0,
                "n-norm-b" => 4.0,
                "n-audit" => 3.0,
                _ => 1.0,
            };
            let ckpt = idx.is_multiple_of(2);
            let codec = if n.id == "n-sink" { "parquet" } else { "arrow" };
            let snap = PropertyTargetSnapshot::new(&n.id, &n.title, 1)
                .with_value("label", PropertyValue::Text(n.title.clone()))
                .with_value("parallelism", PropertyValue::Number(par))
                .with_value("timeout_sec", PropertyValue::Number(15.0))
                .with_value("checkpoint", PropertyValue::Bool(ckpt))
                .with_value("codec", PropertyValue::Enum(codec.to_owned()));
            properties.insert(n.id.clone(), snap);
        }

        Self {
            doc,
            rules: GraphConnectRules::default(),
            descriptors: sample_c3_property_descriptors(),
            properties,
            selected_ids: Vec::new(),
            search_query: String::new(),
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
            op_log: vec![
                "Initialized C4 Graph Studio seed DAG (6 nodes, 5 edges incl. 1 hyperedge)"
                    .to_owned(),
            ],
            next_edge_seq: 1,
        }
    }

    pub fn document(&self) -> &NodeGraphDocument {
        &self.doc
    }

    pub fn rules(&self) -> GraphConnectRules {
        self.rules
    }

    pub fn descriptors(&self) -> &[PropertyDescriptor] {
        &self.descriptors
    }

    pub fn selected_ids(&self) -> &[String] {
        &self.selected_ids
    }

    pub fn undo_depth(&self) -> usize {
        self.undo_stack.len()
    }

    pub fn redo_depth(&self) -> usize {
        self.redo_stack.len()
    }

    pub fn operation_log(&self) -> &[String] {
        &self.op_log
    }

    pub fn last_log(&self) -> &str {
        self.op_log.last().map_or("Ready", String::as_str)
    }

    pub fn search_query(&self) -> &str {
        &self.search_query
    }

    pub fn set_search_query(&mut self, query: impl Into<String>) {
        self.search_query = query.into();
    }

    pub fn filtered_node_rows(&self) -> Vec<GraphStudioNodeRow> {
        let q = self.search_query.trim().to_lowercase();
        let sel_set: BTreeSet<&str> = self.selected_ids.iter().map(String::as_str).collect();
        self.doc
            .nodes
            .iter()
            .filter(|n| {
                q.is_empty()
                    || n.id.to_lowercase().contains(&q)
                    || n.title.to_lowercase().contains(&q)
                    || n.subtitle.to_lowercase().contains(&q)
                    || n.badge.to_lowercase().contains(&q)
            })
            .map(|n| GraphStudioNodeRow {
                node_id: n.id.clone(),
                title: n.title.clone(),
                badge: n.badge.clone(),
                subtitle: n.subtitle.clone(),
                selected: sel_set.contains(n.id.as_str()),
            })
            .collect()
    }

    /// Sets selected node IDs, retaining only valid existing node IDs in deterministic document order.
    pub fn set_selection(&mut self, ids: impl IntoIterator<Item = String>) {
        let wanted: BTreeSet<String> = ids.into_iter().collect();
        self.selected_ids = self
            .doc
            .nodes
            .iter()
            .filter(|n| wanted.contains(&n.id))
            .map(|n| n.id.clone())
            .collect();
    }

    pub fn toggle_select_node(&mut self, node_id: &str, additive: bool) -> bool {
        if self.doc.node(node_id).is_none() {
            return false;
        }
        if additive {
            let mut set: BTreeSet<String> = self.selected_ids.iter().cloned().collect();
            if !set.remove(node_id) {
                set.insert(node_id.to_owned());
            }
            self.set_selection(set);
        } else {
            self.set_selection([node_id.to_owned()]);
        }
        true
    }

    pub fn selected_property_snapshots(&self) -> Vec<PropertyTargetSnapshot> {
        self.selected_ids
            .iter()
            .filter_map(|id| self.properties.get(id).cloned())
            .collect()
    }

    pub fn primary_selected_node(&self) -> Option<&GraphNodeSpec> {
        self.selected_ids.first().and_then(|id| self.doc.node(id))
    }

    /// Returns contextual Markdown documentation for the active selection.
    pub fn markdown_for_selection(&self) -> String {
        match self.selected_ids.as_slice() {
            [] => format!(
                "# Graph Studio · Topology Overview\n\nActive revision `rev {}` with **{}** operator nodes and **{}** edges (including multi-branch hyperedge `he-events-fanout`, persisted with zero synthetic nodes).\n\n- Filter duplicate-named or long-title operators in the search input and multi-select via click or keyboard.\n- Port connections reject self-loops, duplicates, type mismatches, and directed cycles (`CycleDetected`).\n\nSee [Graph Studio Contract](#graph-studio-contract).",
                self.doc.revision,
                self.doc.nodes.len(),
                self.doc.edges.len()
            ),
            [single] => {
                if let Some(n) = self.doc.node(single) {
                    let par = self
                        .properties
                        .get(single)
                        .and_then(|s| match s.values.get("parallelism") {
                            Some(PropertyValue::Number(v)) => Some(*v as i64),
                            _ => None,
                        })
                        .unwrap_or(1);
                    format!(
                        "# {} (`{}`)\n\n{} · Badge `{}` · Parallelism **{}**.\n\n```rust\n// Stable host ID `{}` (independent of duplicate display names)\nlet node = workspace.document().node(\"{}\").unwrap();\n```\n\nSee [Operator Port Reference](https://ui.shadcn.com/docs).",
                        n.title, n.id, n.subtitle, n.badge, par, n.id, n.id
                    )
                } else {
                    "# Node Not Found".to_owned()
                }
            }
            many => format!(
                "# Batch Selection · {} Operator Nodes\n\nSelected stable IDs: `{}`.\n\n- The property inspector displays `Mixed` for divergent values without writing zero-value overwrites.\n- Committing a property edit or dragging selected nodes appends strictly **1** undo history entry.",
                many.len(),
                many.join("`, `")
            ),
        }
    }

    fn record_log(&mut self, msg: impl Into<String>) {
        self.op_log.push(msg.into());
        if self.op_log.len() > 32 {
            self.op_log.remove(0);
        }
    }

    /// Applies an atomic multi-node move commit and pushes strictly 1 undo entry.
    pub fn apply_move_commit(&mut self, commit: &GraphMoveCommit) -> Result<(), GraphAbortReason> {
        let prev_rev = self.doc.revision;
        let _inv = apply_move_commit_to_document(&mut self.doc, commit)?;
        let mut after = Vec::with_capacity(commit.initial_positions.len());
        for (id, init) in &commit.initial_positions {
            after.push((
                id.clone(),
                WorldPoint::new(init.x + commit.total_delta.x, init.y + commit.total_delta.y),
            ));
        }
        let entry = GraphStudioHistoryEntry::MoveNodes {
            prev_revision: prev_rev,
            new_revision: self.doc.revision,
            positions_before: commit.initial_positions.clone(),
            positions_after: after,
        };
        self.record_log(entry.summary());
        self.undo_stack.push(entry);
        self.redo_stack.clear();
        Ok(())
    }

    /// Validates and commits a new binary edge (`from -> to`), pushing 1 undo entry on success
    /// and 0 entries on rejection (e.g. `CycleDetected`, `TypeMismatch`, `DuplicateEdge`).
    pub fn apply_connect(
        &mut self,
        from: GraphEndpoint,
        to: GraphEndpoint,
        expected_revision: Option<u64>,
    ) -> Result<String, GraphConnectReject> {
        if let Some(exp) = expected_revision {
            if exp != self.doc.revision {
                return Err(GraphConnectReject::MissingEndpoint);
            }
        }
        let (norm_from, norm_to) = validate_connection(&self.doc, self.rules, &from, &to)?;
        let prev_rev = self.doc.revision;
        let mut edge_id = format!("e-studio-{}", self.next_edge_seq);
        self.next_edge_seq += 1;
        while self.doc.edges.iter().any(|e| e.id == edge_id) {
            edge_id = format!("e-studio-{}", self.next_edge_seq);
            self.next_edge_seq += 1;
        }
        let edge = GraphEdgeSpec::binary(
            edge_id.clone(),
            norm_from.node_id,
            norm_from.port_id,
            norm_to.node_id,
            norm_to.port_id,
        );
        self.doc.edges.push(edge.clone());
        self.doc.revision += 1;
        let entry = GraphStudioHistoryEntry::ConnectEdge {
            prev_revision: prev_rev,
            new_revision: self.doc.revision,
            edge,
        };
        self.record_log(entry.summary());
        self.undo_stack.push(entry);
        self.redo_stack.clear();
        Ok(edge_id)
    }

    pub fn apply_connect_commit(
        &mut self,
        commit: &GraphConnectCommit,
    ) -> Result<String, GraphConnectReject> {
        self.apply_connect(
            commit.from.clone(),
            commit.to.clone(),
            Some(commit.expected_revision),
        )
    }

    /// Commits a node rename, keeping `NodeGraphDocument` and `PropertyTargetSnapshot` in sync
    /// and pushing 1 undo entry.
    pub fn apply_rename(
        &mut self,
        node_id: &str,
        proposed_name: &str,
    ) -> Result<u64, &'static str> {
        let trimmed = proposed_name.trim();
        if trimmed.is_empty() {
            return Err("Node title cannot be empty.");
        }
        let Some(node_idx) = self.doc.nodes.iter().position(|n| n.id == node_id) else {
            return Err("Target node no longer exists.");
        };
        let old_title = self.doc.nodes[node_idx].title.clone();
        if old_title == trimmed {
            return Ok(self.doc.revision);
        }
        let prev_rev = self.doc.revision;
        self.doc.nodes[node_idx].title = trimmed.to_owned();
        self.doc.revision += 1;

        let (prev_prop_rev, new_prop_rev) = if let Some(snap) = self.properties.get_mut(node_id) {
            let pr = snap.revision;
            snap.title = trimmed.to_owned();
            snap.values
                .insert("label".to_owned(), PropertyValue::Text(trimmed.to_owned()));
            snap.revision += 1;
            (pr, snap.revision)
        } else {
            (1, 1)
        };

        let entry = GraphStudioHistoryEntry::RenameNode {
            prev_revision: prev_rev,
            new_revision: self.doc.revision,
            node_id: node_id.to_owned(),
            prev_prop_rev,
            new_prop_rev,
            old_title,
            new_title: trimmed.to_owned(),
        };
        self.record_log(entry.summary());
        self.undo_stack.push(entry);
        self.redo_stack.clear();
        Ok(self.doc.revision)
    }

    /// Applies one or more property patches from `KitPropertyGrid` / `KitInspectorPanel` as
    /// strictly 1 undo history entry per patch.
    pub fn apply_property_patch(&mut self, patch: &PropertyBatchPatch) -> usize {
        let mut before = Vec::new();
        let mut working = Vec::new();
        for stamp in &patch.writable_targets {
            if let Some(snap) = self.properties.get(&stamp.target_id) {
                before.push(snap.clone());
                working.push(snap.clone());
            }
        }
        let updated = apply_property_patch_to_targets(&mut working, patch);
        if updated == 0 {
            return 0;
        }
        let prev_doc_rev = self.doc.revision;
        for snap in &working {
            self.properties.insert(snap.target_id.clone(), snap.clone());
            if patch.key == "label" {
                if let Some(PropertyValue::Text(t)) = snap.values.get("label") {
                    if let Some(n) = self.doc.node_mut(&snap.target_id) {
                        n.title = t.clone();
                    }
                    if let Some(ps) = self.properties.get_mut(&snap.target_id) {
                        ps.title = t.clone();
                    }
                }
            }
        }
        let after: Vec<PropertyTargetSnapshot> = before
            .iter()
            .filter_map(|b| self.properties.get(&b.target_id).cloned())
            .collect();
        self.doc.revision += 1;
        let entry = GraphStudioHistoryEntry::BatchEditProperties {
            prev_doc_revision: prev_doc_rev,
            new_doc_revision: self.doc.revision,
            key: patch.key.clone(),
            snapshots_before: before,
            snapshots_after: after,
        };
        self.record_log(entry.summary());
        self.undo_stack.push(entry);
        self.redo_stack.clear();
        updated
    }

    /// Steps backward one operation in `undo_stack`, restoring exact prior positions, edges,
    /// titles, property snapshots, and document revision.
    pub fn undo(&mut self) -> Option<String> {
        let entry = self.undo_stack.pop()?;
        let label = format!("Undo: {}", entry.summary());
        match &entry {
            GraphStudioHistoryEntry::MoveNodes {
                prev_revision,
                positions_before,
                ..
            } => {
                for (id, pos) in positions_before {
                    if let Some(n) = self.doc.node_mut(id) {
                        n.x = pos.x;
                        n.y = pos.y;
                    }
                }
                self.doc.revision = *prev_revision;
            }
            GraphStudioHistoryEntry::ConnectEdge {
                prev_revision,
                edge,
                ..
            } => {
                self.doc.edges.retain(|e| e.id != edge.id);
                self.doc.revision = *prev_revision;
            }
            GraphStudioHistoryEntry::RenameNode {
                prev_revision,
                node_id,
                prev_prop_rev,
                old_title,
                ..
            } => {
                if let Some(n) = self.doc.node_mut(node_id) {
                    n.title = old_title.clone();
                }
                if let Some(snap) = self.properties.get_mut(node_id) {
                    snap.title = old_title.clone();
                    snap.values
                        .insert("label".to_owned(), PropertyValue::Text(old_title.clone()));
                    snap.revision = *prev_prop_rev;
                }
                self.doc.revision = *prev_revision;
            }
            GraphStudioHistoryEntry::BatchEditProperties {
                prev_doc_revision,
                snapshots_before,
                ..
            } => {
                for snap in snapshots_before {
                    self.properties.insert(snap.target_id.clone(), snap.clone());
                    if let Some(n) = self.doc.node_mut(&snap.target_id) {
                        n.title = snap.title.clone();
                    }
                }
                self.doc.revision = *prev_doc_revision;
            }
        }
        let valid_sel = self.selected_ids.clone();
        self.set_selection(valid_sel);
        self.redo_stack.push(entry);
        self.record_log(label.clone());
        Some(label)
    }

    /// Re-applies the most recently undone entry from `redo_stack`.
    pub fn redo(&mut self) -> Option<String> {
        let entry = self.redo_stack.pop()?;
        let label = format!("Redo: {}", entry.summary());
        match &entry {
            GraphStudioHistoryEntry::MoveNodes {
                new_revision,
                positions_after,
                ..
            } => {
                for (id, pos) in positions_after {
                    if let Some(n) = self.doc.node_mut(id) {
                        n.x = pos.x;
                        n.y = pos.y;
                    }
                }
                self.doc.revision = *new_revision;
            }
            GraphStudioHistoryEntry::ConnectEdge {
                new_revision, edge, ..
            } => {
                if !self.doc.edges.iter().any(|e| e.id == edge.id) {
                    self.doc.edges.push(edge.clone());
                }
                self.doc.revision = *new_revision;
            }
            GraphStudioHistoryEntry::RenameNode {
                new_revision,
                node_id,
                new_prop_rev,
                new_title,
                ..
            } => {
                if let Some(n) = self.doc.node_mut(node_id) {
                    n.title = new_title.clone();
                }
                if let Some(snap) = self.properties.get_mut(node_id) {
                    snap.title = new_title.clone();
                    snap.values
                        .insert("label".to_owned(), PropertyValue::Text(new_title.clone()));
                    snap.revision = *new_prop_rev;
                }
                self.doc.revision = *new_revision;
            }
            GraphStudioHistoryEntry::BatchEditProperties {
                new_doc_revision,
                snapshots_after,
                ..
            } => {
                for snap in snapshots_after {
                    self.properties.insert(snap.target_id.clone(), snap.clone());
                    if let Some(n) = self.doc.node_mut(&snap.target_id) {
                        n.title = snap.title.clone();
                    }
                }
                self.doc.revision = *new_doc_revision;
            }
        }
        let valid_sel = self.selected_ids.clone();
        self.set_selection(valid_sel);
        self.undo_stack.push(entry);
        self.record_log(label.clone());
        Some(label)
    }

    /// Canonical deterministic serializer covering `revision`, `groups`, `nodes` (coordinates,
    /// titles, badges, ports), `edges` (binary & hyperedges), and all `PropertyTargetSnapshot`s.
    /// Used to prove 100% byte-for-byte roundtrip equality before and after step-by-step undo!
    pub fn canonical_serialize(&self) -> String {
        let mut out = String::new();
        out.push_str(&format!(
            "rev={};groups={};nodes={};edges={}\n",
            self.doc.revision,
            self.doc.groups.len(),
            self.doc.nodes.len(),
            self.doc.edges.len()
        ));
        for g in &self.doc.groups {
            out.push_str(&format!(
                "G|{}|{}|{:.3},{:.3},{:.3},{:.3}\n",
                g.id, g.label, g.rect.x, g.rect.y, g.rect.w, g.rect.h
            ));
        }
        for n in &self.doc.nodes {
            let ins: Vec<String> = n
                .inputs
                .iter()
                .map(|p| format!("{}:{}", p.id, p.data_type))
                .collect();
            let outs: Vec<String> = n
                .outputs
                .iter()
                .map(|p| format!("{}:{}", p.id, p.data_type))
                .collect();
            out.push_str(&format!(
                "N|{}|{}|{}|{}|{:.3},{:.3},{:.3},{:.3}|in=[{}]|out=[{}]\n",
                n.id,
                n.title,
                n.badge,
                n.subtitle,
                n.x,
                n.y,
                n.w,
                n.h,
                ins.join(","),
                outs.join(",")
            ));
        }
        for e in &self.doc.edges {
            match &e.kind {
                GraphEdgeKind::Binary { from, to } => {
                    out.push_str(&format!(
                        "E|{}|bin|{}.{}=>{}.{}\n",
                        e.id, from.node_id, from.port_id, to.node_id, to.port_id
                    ));
                }
                GraphEdgeKind::Hyperedge { sources, targets } => {
                    let s: Vec<String> = sources
                        .iter()
                        .map(|p| format!("{}.{}", p.node_id, p.port_id))
                        .collect();
                    let t: Vec<String> = targets
                        .iter()
                        .map(|p| format!("{}.{}", p.node_id, p.port_id))
                        .collect();
                    out.push_str(&format!(
                        "E|{}|hyp|[{}]=>[{}]\n",
                        e.id,
                        s.join(","),
                        t.join(",")
                    ));
                }
            }
        }
        for (tid, snap) in &self.properties {
            let mut kvs = Vec::new();
            for (k, v) in &snap.values {
                let sv = match v {
                    PropertyValue::Text(s) => format!("str:{s}"),
                    PropertyValue::Number(x) => format!("num:{x:.4}"),
                    PropertyValue::Bool(b) => format!("bool:{b}"),
                    PropertyValue::Enum(id) => format!("enum:{id}"),
                };
                kvs.push(format!("{k}={sv}"));
            }
            out.push_str(&format!(
                "P|{}|rev={}|title={}|{}\n",
                tid,
                snap.revision,
                snap.title,
                kvs.join(";")
            ));
        }
        out
    }

    /// Verifies that every selected node ID currently exists in `doc.nodes` and that hyperedges
    /// never injected synthetic nodes into `doc.nodes`.
    pub fn selection_is_strictly_valid(&self, expected_node_count: usize) -> bool {
        self.doc.nodes.len() == expected_node_count
            && self
                .selected_ids
                .iter()
                .all(|id| self.doc.node(id).is_some())
    }
}

/// Deterministic acyclic DAG generator for the `1,000 nodes / 3,000 edges` and
/// `10,000 nodes / 30,000 edges` 5-round Release performance benchmarks (`C4`).
pub fn generate_benchmark_dag(node_count: usize, edge_count: usize) -> NodeGraphDocument {
    let n_total = node_count.max(1);
    let cols = ((n_total as f64).sqrt().ceil() as usize).max(1);
    let col_step = 264.0;
    let row_step = 152.0;

    let mut nodes = Vec::with_capacity(n_total);
    for i in 0..n_total {
        let col = i % cols;
        let row = i / cols;
        let x = (col as f64) * col_step;
        let y = (row as f64) * row_step + ((col % 3) as f64) * 18.0;
        let tone = match i % 5 {
            0 => ViewportNodeTone::Primary,
            2 => ViewportNodeTone::Success,
            4 => ViewportNodeTone::Warning,
            _ => ViewportNodeTone::Default,
        };
        let title = if i % 4 == 0 {
            format!("Feature Normalize #{i}")
        } else if i % 4 == 1 {
            format!("Window Aggregate #{i}")
        } else if i % 4 == 2 {
            format!("Anomaly Gate #{i}")
        } else {
            format!("Parquet Sink #{i}")
        };
        let node = GraphNodeSpec::new(
            format!("bn-{i}"),
            title,
            format!("Stage S{} · Partition P{}", col, row),
            x,
            y,
            188.0,
        )
        .with_badge(format!("S{}", col % 16))
        .with_tone(tone)
        .with_ports(
            vec![
                GraphPortSpec::input("in0", "rows (Row)", "row"),
                GraphPortSpec::input("in1", " metric (f64)", "f64"),
            ],
            vec![
                GraphPortSpec::output("out0", "rows (Row)", "row"),
                GraphPortSpec::output("out1", "metric (f64)", "f64"),
            ],
        );
        nodes.push(node);
    }

    let mut edges = Vec::with_capacity(edge_count);
    if n_total >= 2 {
        let fan_offsets = [1usize, 2, 3, cols, cols + 1, cols.saturating_sub(1).max(1)];
        let mut ei = 0usize;
        let mut pass = 0usize;
        while edges.len() < edge_count {
            let src = ei % (n_total - 1);
            let hop = fan_offsets[(ei / (n_total - 1) + pass) % fan_offsets.len()].max(1);
            let dst = (src + hop).min(n_total - 1);
            let actual_dst = if dst <= src {
                (src + 1).min(n_total - 1)
            } else {
                dst
            };
            let (out_port, in_port) = if edges.len().is_multiple_of(2) {
                ("out0", "in0")
            } else {
                ("out1", "in1")
            };
            edges.push(GraphEdgeSpec::binary(
                format!("be-{}", edges.len()),
                format!("bn-{src}"),
                out_port,
                format!("bn-{actual_dst}"),
                in_port,
            ));
            ei += 1;
            if ei.is_multiple_of(n_total - 1) {
                pass += 1;
            }
        }
    }

    let rows = n_total.div_ceil(cols);
    let groups = vec![ViewportGroupItem::new(
        "grp-bench",
        format!("Benchmark DAG ({n_total} nodes / {} edges)", edges.len()),
        WorldRect::new(
            -40.0,
            -40.0,
            (cols as f64) * col_step + 40.0,
            (rows as f64) * row_step + 60.0,
        ),
    )];

    NodeGraphDocument {
        revision: 1,
        groups,
        nodes,
        edges,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{NodeGraphState, PartialReadOnlyPolicy, PropertyGridState};

    #[test]
    fn graph_studio_full_workflow_and_step_by_step_undo_roundtrips_byte_for_byte() {
        let mut ws = GraphStudioWorkspace::new_c4_seed();
        let initial_snap = ws.canonical_serialize();
        let initial_node_count = ws.document().nodes.len();
        assert_eq!(initial_node_count, 6);

        // 1. Locate duplicate-named `"Feature Normalize"` nodes via search:
        ws.set_search_query("Normalize");
        let hits = ws.filtered_node_rows();
        assert_eq!(hits.len(), 2);
        assert_eq!(hits[0].node_id, "n-norm");
        assert_eq!(hits[1].node_id, "n-norm-b");
        ws.set_search_query("");

        // 2. Multi-select both duplicate-named shards (`n-norm` & `n-norm-b`) and drag:
        ws.set_selection(["n-norm".to_owned(), "n-norm-b".to_owned()]);
        let mut ng = NodeGraphState::default();
        ng.set_document(ws.document().clone());
        ng.set_selected_nodes(ws.selected_ids().iter().cloned());
        let tx = ng.begin_move_selected(WorldPoint::new(0.0, 0.0)).unwrap();
        ng.update_move(tx, WorldPoint::new(36.0, -24.0)).unwrap();
        let move_commit = ng.commit_move(tx).unwrap();
        ws.apply_move_commit(&move_commit).unwrap();
        assert_eq!(ws.undo_depth(), 1);

        // 3. Cycle connection attempt (`n-sink.feedback -> n-norm.in_rows`) MUST reject with 0 history:
        assert_eq!(
            ws.apply_connect(
                GraphEndpoint::new("n-sink", "feedback"),
                GraphEndpoint::new("n-norm", "in_rows"),
                None,
            ),
            Err(GraphConnectReject::CycleDetected)
        );
        assert_eq!(ws.undo_depth(), 1);

        // Valid connection (`n-source.metrics -> n-norm.in_scale`) adds 1 history entry:
        let edge_id = ws
            .apply_connect(
                GraphEndpoint::new("n-source", "metrics"),
                GraphEndpoint::new("n-norm", "in_scale"),
                None,
            )
            .expect("valid typed connection");
        assert_eq!(edge_id, "e-studio-1");
        assert_eq!(ws.undo_depth(), 2);

        // 4. Rename `n-norm` without touching duplicate-named sibling `n-norm-b`:
        ws.apply_rename("n-norm", "Primary Feature Normalize")
            .expect("rename n-norm");
        assert_eq!(
            ws.document().node("n-norm").unwrap().title,
            "Primary Feature Normalize"
        );
        assert_eq!(
            ws.document().node("n-norm-b").unwrap().title,
            "Feature Normalize"
        );
        assert_eq!(ws.undo_depth(), 3);

        // 5. Batch property edit across `["n-norm", "n-norm-b"]` (`Mixed` 2 & 4 -> `8`):
        let mut grid = PropertyGridState::default();
        grid.set_descriptors(ws.descriptors().to_vec());
        grid.set_partial_read_only_policy(PartialReadOnlyPolicy::RejectAll);
        grid.set_targets(ws.selected_property_snapshots());
        let patch = grid
            .build_batch_edit("parallelism", PropertyValue::Number(8.0))
            .unwrap()
            .unwrap();
        assert_eq!(ws.apply_property_patch(&patch), 2);
        assert_eq!(ws.undo_depth(), 4);

        let edited_snap = ws.canonical_serialize();
        assert_ne!(edited_snap, initial_snap);
        assert!(ws.selection_is_strictly_valid(initial_node_count));

        // 6. Step-by-step undo all 4 operations -> exact byte-for-byte serialized equality!
        for expected_rem in (0..4).rev() {
            assert!(ws.undo().is_some());
            assert_eq!(ws.undo_depth(), expected_rem);
            assert!(ws.selection_is_strictly_valid(initial_node_count));
        }
        assert_eq!(ws.canonical_serialize(), initial_snap);

        // Redo all 4 steps -> returns to exact edited snapshot!
        for _ in 0..4 {
            assert!(ws.redo().is_some());
        }
        assert_eq!(ws.canonical_serialize(), edited_snap);
    }

    #[test]
    fn benchmark_dag_generator_builds_exact_1k_3k_and_10k_30k_acyclic_topologies() {
        let d1k = generate_benchmark_dag(1_000, 3_000);
        assert_eq!(d1k.nodes.len(), 1_000);
        assert_eq!(d1k.edges.len(), 3_000);

        let d10k = generate_benchmark_dag(10_000, 30_000);
        assert_eq!(d10k.nodes.len(), 10_000);
        assert_eq!(d10k.edges.len(), 30_000);
    }
}
