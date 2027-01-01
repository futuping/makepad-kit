//! Candidate Experiments `X3` (`HANDOFF.md` §10, isolated under `features = ["candidates"]`):
//! - `K-062 EdgeEditor` (`edge-editor/default`, `edge-editor/cancel-bend`): multi-segment waypoint
//!   control handles reusing single-commit transactions (`100` drag moves -> `1` undo entry),
//!   zoom-invariant screen-space hit-to-draw parity, keyboard nudge, and lossless restore on
//!   `Escape`, blur, or target edge deletion.
//! - `K-063 TreeSelect` (`tree-select/default`, `tree-select/filter-parent`): hierarchical tree
//!   selector preserving ancestor chains & disabled flags under search filtering, separating
//!   `highlighted_id` from committed `selected_id`, disambiguating duplicate child labels, guarding
//!   stale async loads, and restoring original value & trigger focus on cancel.
//! - `K-064 Kanban` (`kanban/default`, `kanban/reject-move`): unified `(card_id, from_col, to_col,
//!   before_card_id)` move intent shared across pointer/touch drag and keyboard `"Move to…"` menu,
//!   empty-column & virtualized scroll positioning, and lossless rollback on deleted target column,
//!   out-of-bounds drop, sort/revision change, or host rejection.

use std::collections::BTreeSet;

// ============================================================================
// K-062 EdgeEditor · Multi-Segment Waypoints, Zoom Hit Parity & Cancel Restore
// ============================================================================

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EdgePoint {
    pub x: f64,
    pub y: f64,
}

impl EdgePoint {
    pub const fn new(x: f64, y: f64) -> Self {
        Self { x, y }
    }

    pub fn to_screen(self, pan: (f64, f64), zoom: f64) -> (f64, f64) {
        (pan.0 + self.x * zoom, pan.1 + self.y * zoom)
    }

    pub fn from_screen(screen: (f64, f64), pan: (f64, f64), zoom: f64) -> Self {
        let z = zoom.max(1e-6);
        Self {
            x: (screen.0 - pan.0) / z,
            y: (screen.1 - pan.1) / z,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct EditableEdgeSpec {
    pub edge_id: String,
    pub start: EdgePoint,
    pub bends: Vec<EdgePoint>,
    pub end: EdgePoint,
}

impl EditableEdgeSpec {
    pub fn vertices(&self) -> Vec<EdgePoint> {
        let mut pts = Vec::with_capacity(self.bends.len() + 2);
        pts.push(self.start);
        pts.extend_from_slice(&self.bends);
        pts.push(self.end);
        pts
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EdgeHitResult {
    BendHandle { bend_index: usize },
    Segment { segment_index: usize },
}

#[derive(Clone, Debug)]
struct ActiveBendDragTx {
    edge_id: String,
    bend_index: usize,
    origin_point: EdgePoint,
    preview_point: EdgePoint,
}

#[derive(Clone, Debug)]
pub struct EdgeEditorModel {
    edges: Vec<EditableEdgeSpec>,
    selected_bend: Option<(String, usize)>,
    active_tx: Option<ActiveBendDragTx>,
    undo_stack: Vec<Vec<EditableEdgeSpec>>,
}

impl Default for EdgeEditorModel {
    fn default() -> Self {
        Self::new(vec![EditableEdgeSpec {
            edge_id: "e-ingest-norm".to_owned(),
            start: EdgePoint::new(64.0, 68.0),
            bends: vec![EdgePoint::new(196.0, 68.0), EdgePoint::new(196.0, 144.0)],
            end: EdgePoint::new(332.0, 144.0),
        }])
    }
}

impl EdgeEditorModel {
    pub fn new(edges: Vec<EditableEdgeSpec>) -> Self {
        Self {
            edges,
            selected_bend: None,
            active_tx: None,
            undo_stack: Vec::new(),
        }
    }

    pub fn edges(&self) -> &[EditableEdgeSpec] {
        &self.edges
    }

    pub fn undo_depth(&self) -> usize {
        self.undo_stack.len()
    }

    pub fn effective_vertices(&self, edge_id: &str) -> Option<Vec<EdgePoint>> {
        let mut spec = self.edges.iter().find(|e| e.edge_id == edge_id)?.clone();
        if let Some(ref tx) = self.active_tx {
            if tx.edge_id == edge_id && tx.bend_index < spec.bends.len() {
                spec.bends[tx.bend_index] = tx.preview_point;
            }
        }
        Some(spec.vertices())
    }

    /// Screen-space hit testing using the EXACT same `to_screen(pan, zoom)` projection as drawing,
    /// prioritizing bend handles (`<= handle_radius_px`) over polyline segments (`<= seg_radius_px`).
    pub fn hit_test_screen(
        &self,
        edge_id: &str,
        screen_pt: (f64, f64),
        pan: (f64, f64),
        zoom: f64,
        handle_radius_px: f64,
        seg_radius_px: f64,
    ) -> Option<EdgeHitResult> {
        let verts = self.effective_vertices(edge_id)?;
        // 1. Bend handles (indices `1..verts.len()-1`) have top priority:
        for (b_idx, &wp) in verts[1..verts.len() - 1].iter().enumerate() {
            let sp = wp.to_screen(pan, zoom);
            let dist = ((sp.0 - screen_pt.0).powi(2) + (sp.1 - screen_pt.1).powi(2)).sqrt();
            if dist <= handle_radius_px {
                return Some(EdgeHitResult::BendHandle { bend_index: b_idx });
            }
        }
        // 2. Polyline segments:
        for seg_idx in 0..(verts.len() - 1) {
            let a = verts[seg_idx].to_screen(pan, zoom);
            let b = verts[seg_idx + 1].to_screen(pan, zoom);
            let dx = b.0 - a.0;
            let dy = b.1 - a.1;
            let len2 = dx * dx + dy * dy;
            let t = if len2 <= 1e-9 {
                0.0
            } else {
                (((screen_pt.0 - a.0) * dx + (screen_pt.1 - a.1) * dy) / len2).clamp(0.0, 1.0)
            };
            let proj = (a.0 + t * dx, a.1 + t * dy);
            let dist = ((proj.0 - screen_pt.0).powi(2) + (proj.1 - screen_pt.1).powi(2)).sqrt();
            if dist <= seg_radius_px {
                return Some(EdgeHitResult::Segment {
                    segment_index: seg_idx,
                });
            }
        }
        None
    }

    pub fn insert_bend(&mut self, edge_id: &str, segment_index: usize, pt: EdgePoint) -> bool {
        let Some(pos) = self.edges.iter().position(|e| e.edge_id == edge_id) else {
            return false;
        };
        if segment_index > self.edges[pos].bends.len() {
            return false;
        }
        self.undo_stack.push(self.edges.clone());
        self.edges[pos].bends.insert(segment_index, pt);
        self.selected_bend = Some((edge_id.to_owned(), segment_index));
        true
    }

    pub fn remove_bend(&mut self, edge_id: &str, bend_index: usize) -> bool {
        let Some(pos) = self.edges.iter().position(|e| e.edge_id == edge_id) else {
            return false;
        };
        if bend_index >= self.edges[pos].bends.len() {
            return false;
        }
        self.undo_stack.push(self.edges.clone());
        self.edges[pos].bends.remove(bend_index);
        self.selected_bend = None;
        true
    }

    pub fn begin_drag_bend(&mut self, edge_id: &str, bend_index: usize) -> bool {
        let Some(edge) = self.edges.iter().find(|e| e.edge_id == edge_id) else {
            return false;
        };
        let Some(&pt) = edge.bends.get(bend_index) else {
            return false;
        };
        self.selected_bend = Some((edge_id.to_owned(), bend_index));
        self.active_tx = Some(ActiveBendDragTx {
            edge_id: edge_id.to_owned(),
            bend_index,
            origin_point: pt,
            preview_point: pt,
        });
        true
    }

    /// Updates preview delta relative to `origin_point` (never accumulating drift across 100 moves!).
    pub fn update_drag_bend(&mut self, total_world_delta: (f64, f64)) -> bool {
        let Some(ref mut tx) = self.active_tx else {
            return false;
        };
        tx.preview_point = EdgePoint::new(
            tx.origin_point.x + total_world_delta.0,
            tx.origin_point.y + total_world_delta.1,
        );
        true
    }

    pub fn commit_drag_bend(&mut self) -> bool {
        let Some(tx) = self.active_tx.take() else {
            return false;
        };
        let Some(edge) = self.edges.iter_mut().find(|e| e.edge_id == tx.edge_id) else {
            return false;
        };
        if tx.bend_index >= edge.bends.len() {
            return false;
        }
        if (tx.preview_point.x - tx.origin_point.x).abs() < 1e-6
            && (tx.preview_point.y - tx.origin_point.y).abs() < 1e-6
        {
            return false;
        }
        let mut snap = self.edges.clone();
        if let Some(se) = snap.iter_mut().find(|e| e.edge_id == tx.edge_id) {
            se.bends[tx.bend_index] = tx.origin_point;
        }
        let edge_mut = self
            .edges
            .iter_mut()
            .find(|e| e.edge_id == tx.edge_id)
            .unwrap();
        edge_mut.bends[tx.bend_index] = tx.preview_point;
        self.undo_stack.push(snap);
        true
    }

    /// Cancels an active bend drag (on `Escape` or window blur) with 0 undo history pollution!
    pub fn cancel_drag(&mut self) -> bool {
        self.active_tx.take().is_some()
    }

    /// Deletes an edge cleanly, aborting any in-flight drag targeting that edge.
    pub fn delete_edge(&mut self, edge_id: &str) -> bool {
        if self
            .active_tx
            .as_ref()
            .is_some_and(|tx| tx.edge_id == edge_id)
        {
            self.active_tx = None;
        }
        let before = self.edges.len();
        self.edges.retain(|e| e.edge_id != edge_id);
        self.edges.len() != before
    }

    pub fn nudge_selected_keyboard(&mut self, dx: f64, dy: f64) -> bool {
        let Some((ref eid, b_idx)) = self.selected_bend.clone() else {
            return false;
        };
        let Some(pos) = self.edges.iter().position(|e| &e.edge_id == eid) else {
            return false;
        };
        if b_idx >= self.edges[pos].bends.len() {
            return false;
        }
        self.undo_stack.push(self.edges.clone());
        self.edges[pos].bends[b_idx].x += dx;
        self.edges[pos].bends[b_idx].y += dy;
        true
    }

    pub fn undo(&mut self) -> bool {
        let Some(prev) = self.undo_stack.pop() else {
            return false;
        };
        self.active_tx = None;
        self.edges = prev;
        true
    }
}

// ============================================================================
// K-063 TreeSelect · Ancestor-Preserving Filter, Highlight vs Commit & Cancel
// ============================================================================

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TreeSelectNodeSpec {
    pub id: String,
    pub parent_id: Option<String>,
    pub label: String,
    pub selectable: bool,
    pub disabled: bool,
    pub lazy_children: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TreeSelectRow {
    pub id: String,
    pub label: String,
    pub depth: usize,
    pub has_children: bool,
    pub expanded: bool,
    pub selectable: bool,
    pub disabled: bool,
    pub is_ancestor_only_match: bool,
}

#[derive(Clone, Debug)]
pub struct TreeSelectModel {
    nodes: Vec<TreeSelectNodeSpec>,
    expanded_ids: BTreeSet<String>,
    pre_open_expanded: BTreeSet<String>,
    committed_id: Option<String>,
    highlighted_id: Option<String>,
    filter_query: String,
    open: bool,
    async_epoch: u64,
    opener_focus_id: String,
}

impl Default for TreeSelectModel {
    fn default() -> Self {
        Self::sample_cloud_hierarchy()
    }
}

impl TreeSelectModel {
    pub fn sample_cloud_hierarchy() -> Self {
        let nodes = vec![
            TreeSelectNodeSpec {
                id: "us-east".to_owned(),
                parent_id: None,
                label: "US East (Region Group)".to_owned(),
                selectable: false,
                disabled: false,
                lazy_children: false,
            },
            TreeSelectNodeSpec {
                id: "us-east/prod".to_owned(),
                parent_id: Some("us-east".to_owned()),
                label: "prod".to_owned(),
                selectable: true,
                disabled: false,
                lazy_children: false,
            },
            TreeSelectNodeSpec {
                id: "us-east/gov-locked".to_owned(),
                parent_id: Some("us-east".to_owned()),
                label: "gov-prod (Restricted)".to_owned(),
                selectable: true,
                disabled: true,
                lazy_children: false,
            },
            TreeSelectNodeSpec {
                id: "eu-central".to_owned(),
                parent_id: None,
                label: "EU Central (Region Group)".to_owned(),
                selectable: false,
                disabled: false,
                lazy_children: false,
            },
            TreeSelectNodeSpec {
                id: "eu-central/prod".to_owned(),
                parent_id: Some("eu-central".to_owned()),
                label: "prod".to_owned(),
                selectable: true,
                disabled: false,
                lazy_children: false,
            },
            TreeSelectNodeSpec {
                id: "ap-lazy".to_owned(),
                parent_id: None,
                label: "AP Tokyo (Async Cluster)".to_owned(),
                selectable: false,
                disabled: false,
                lazy_children: true,
            },
        ];
        let mut expanded = BTreeSet::new();
        expanded.insert("us-east".to_owned());
        expanded.insert("eu-central".to_owned());
        Self {
            nodes,
            pre_open_expanded: expanded.clone(),
            expanded_ids: expanded,
            committed_id: Some("us-east/prod".to_owned()),
            highlighted_id: Some("us-east/prod".to_owned()),
            filter_query: String::new(),
            open: false,
            async_epoch: 0,
            opener_focus_id: "tree-select-trigger".to_owned(),
        }
    }

    pub fn committed_id(&self) -> Option<&str> {
        self.committed_id.as_deref()
    }

    pub fn highlighted_id(&self) -> Option<&str> {
        self.highlighted_id.as_deref()
    }

    pub fn filter_query(&self) -> &str {
        &self.filter_query
    }

    pub const fn is_open(&self) -> bool {
        self.open
    }

    pub fn opener_focus_id(&self) -> &str {
        &self.opener_focus_id
    }

    pub fn open_popup(&mut self, opener_focus_id: impl Into<String>) {
        self.open = true;
        self.opener_focus_id = opener_focus_id.into();
        self.pre_open_expanded = self.expanded_ids.clone();
        self.filter_query.clear();
        self.highlighted_id = self.committed_id.clone();
    }

    pub fn set_filter(&mut self, query: impl Into<String>) {
        self.filter_query = query.into();
        let rows = self.visible_rows();
        if !rows.iter().any(|r| {
            Some(r.id.as_str()) == self.highlighted_id.as_deref() && r.selectable && !r.disabled
        }) {
            self.highlighted_id = rows
                .iter()
                .find(|r| r.selectable && !r.disabled)
                .map(|r| r.id.clone());
        }
    }

    pub fn set_expanded(&mut self, node_id: &str, expanded: bool) {
        if expanded {
            self.expanded_ids.insert(node_id.to_owned());
        } else {
            self.expanded_ids.remove(node_id);
        }
    }

    pub fn set_highlighted(&mut self, node_id: &str) -> bool {
        let Some(node) = self.nodes.iter().find(|n| n.id == node_id) else {
            return false;
        };
        if !node.selectable || node.disabled {
            return false;
        }
        self.highlighted_id = Some(node_id.to_owned());
        true
    }

    pub fn commit_highlighted(&mut self) -> Result<String, &'static str> {
        let Some(ref hid) = self.highlighted_id else {
            return Err("No selectable item highlighted");
        };
        let Some(node) = self.nodes.iter().find(|n| &n.id == hid) else {
            return Err("Highlighted node no longer exists");
        };
        if node.disabled {
            return Err("Disabled node cannot be selected");
        }
        if !node.selectable {
            return Err("Parent group node is not directly selectable");
        }
        self.committed_id = Some(node.id.clone());
        self.open = false;
        self.filter_query.clear();
        Ok(node.id.clone())
    }

    /// Cancels popup after filtering/collapsing: restores pre-open expansion, clears temporary
    /// filter & highlight, preserves `committed_id`, and returns opener focus target ID!
    pub fn cancel_and_restore(&mut self) -> String {
        self.open = false;
        self.filter_query.clear();
        self.expanded_ids = self.pre_open_expanded.clone();
        self.highlighted_id = self.committed_id.clone();
        self.opener_focus_id.clone()
    }

    pub fn begin_async_expand(&mut self, parent_id: &str) -> u64 {
        self.async_epoch += 1;
        self.expanded_ids.insert(parent_id.to_owned());
        self.async_epoch
    }

    pub fn resolve_async_children(
        &mut self,
        epoch: u64,
        children: Vec<TreeSelectNodeSpec>,
    ) -> bool {
        if epoch != self.async_epoch {
            return false;
        }
        for child in children {
            if !self.nodes.iter().any(|n| n.id == child.id) {
                self.nodes.push(child);
            }
        }
        true
    }

    pub fn visible_rows(&self) -> Vec<TreeSelectRow> {
        let q = self.filter_query.trim().to_ascii_lowercase();
        let mut direct_matches = BTreeSet::new();
        let mut keep_ids = BTreeSet::new();

        if !q.is_empty() {
            for node in &self.nodes {
                if node.label.to_ascii_lowercase().contains(&q)
                    || node.id.to_ascii_lowercase().contains(&q)
                {
                    direct_matches.insert(node.id.clone());
                    keep_ids.insert(node.id.clone());
                    // Walk upward to retain all ancestors!
                    let mut cur_parent = node.parent_id.clone();
                    let mut guard = 0usize;
                    while let Some(pid) = cur_parent {
                        if guard > 32 || !keep_ids.insert(pid.clone()) {
                            break;
                        }
                        cur_parent = self
                            .nodes
                            .iter()
                            .find(|n| n.id == pid)
                            .and_then(|n| n.parent_id.clone());
                        guard += 1;
                    }
                }
            }
        }

        let mut out = Vec::new();
        fn walk(
            model: &TreeSelectModel,
            parent: Option<&str>,
            depth: usize,
            filtering: bool,
            keep: &BTreeSet<String>,
            direct: &BTreeSet<String>,
            out: &mut Vec<TreeSelectRow>,
        ) {
            if depth > 32 {
                return;
            }
            for node in &model.nodes {
                if node.parent_id.as_deref() != parent {
                    continue;
                }
                if filtering && !keep.contains(&node.id) {
                    continue;
                }
                let has_children = node.lazy_children
                    || model
                        .nodes
                        .iter()
                        .any(|c| c.parent_id.as_deref() == Some(node.id.as_str()));
                let expanded = filtering || model.expanded_ids.contains(&node.id);
                out.push(TreeSelectRow {
                    id: node.id.clone(),
                    label: node.label.clone(),
                    depth,
                    has_children,
                    expanded,
                    selectable: node.selectable,
                    disabled: node.disabled,
                    is_ancestor_only_match: filtering && !direct.contains(&node.id),
                });
                if has_children && expanded {
                    walk(
                        model,
                        Some(node.id.as_str()),
                        depth + 1,
                        filtering,
                        keep,
                        direct,
                        out,
                    );
                }
            }
        }
        walk(
            self,
            None,
            0,
            !q.is_empty(),
            &keep_ids,
            &direct_matches,
            &mut out,
        );
        out
    }
}

// ============================================================================
// K-064 Kanban · Unified Pointer/Keyboard Move Intent & Lossless Rollback
// ============================================================================

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KanbanCard {
    pub id: String,
    pub title: String,
    pub tag: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KanbanColumn {
    pub id: String,
    pub title: String,
    pub wip_limit: Option<usize>,
    pub cards: Vec<KanbanCard>,
}

/// Canonical move intent emitted identically by pointer/touch drag AND `"Move to…"` keyboard menu!
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KanbanMoveIntent {
    pub card_id: String,
    pub from_col_id: String,
    pub to_col_id: String,
    /// `Some(neighbor_id)` inserts immediately before `neighbor_id`; `None` appends to column end (or empty column).
    pub before_card_id: Option<String>,
    pub expected_revision: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum KanbanMoveReject {
    OutOfBoundsDrop,
    MissingCard(String),
    MissingTargetColumn(String),
    RevisionChanged { expected: u64, actual: u64 },
    WipLimitExceeded { col_id: String, max_wip: usize },
    HostRejected(String),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KanbanBoardModel {
    columns: Vec<KanbanColumn>,
    revision: u64,
    active_drag_card: Option<(String, String, u64)>,
}

impl Default for KanbanBoardModel {
    fn default() -> Self {
        Self::sample_board()
    }
}

impl KanbanBoardModel {
    pub fn sample_board() -> Self {
        Self {
            revision: 1,
            active_drag_card: None,
            columns: vec![
                KanbanColumn {
                    id: "todo".to_owned(),
                    title: "Backlog".to_owned(),
                    wip_limit: None,
                    cards: vec![
                        KanbanCard {
                            id: "card-101".to_owned(),
                            title: "Calibrate sub-pixel drag selection".to_owned(),
                            tag: "Core".to_owned(),
                        },
                        KanbanCard {
                            id: "card-102".to_owned(),
                            title: "Verify 320px compact breakpoint".to_owned(),
                            tag: "Adaptive".to_owned(),
                        },
                    ],
                },
                KanbanColumn {
                    id: "doing".to_owned(),
                    title: "In Progress (WIP ≤ 2)".to_owned(),
                    wip_limit: Some(2),
                    cards: vec![KanbanCard {
                        id: "card-201".to_owned(),
                        title: "Validate isolated component parity".to_owned(),
                        tag: "X3".to_owned(),
                    }],
                },
                KanbanColumn {
                    id: "done".to_owned(),
                    title: "Done (Empty Slot)".to_owned(),
                    wip_limit: None,
                    cards: Vec::new(),
                },
            ],
        }
    }

    pub fn columns(&self) -> &[KanbanColumn] {
        &self.columns
    }

    pub const fn revision(&self) -> u64 {
        self.revision
    }

    pub fn begin_pointer_drag(&mut self, card_id: &str) -> bool {
        let Some(col) = self
            .columns
            .iter()
            .find(|c| c.cards.iter().any(|k| k.id == card_id))
        else {
            return false;
        };
        self.active_drag_card = Some((card_id.to_owned(), col.id.clone(), self.revision));
        true
    }

    pub fn finish_pointer_drop(
        &mut self,
        target: Option<(&str, Option<&str>)>,
    ) -> Result<KanbanMoveIntent, KanbanMoveReject> {
        let Some((card_id, from_col_id, start_rev)) = self.active_drag_card.take() else {
            return Err(KanbanMoveReject::OutOfBoundsDrop);
        };
        let Some((to_col, before)) = target else {
            return Err(KanbanMoveReject::OutOfBoundsDrop);
        };
        Ok(KanbanMoveIntent {
            card_id,
            from_col_id,
            to_col_id: to_col.to_owned(),
            before_card_id: before.map(str::to_owned),
            expected_revision: start_rev,
        })
    }

    /// Keyboard `"Move to…"` menu builder producing the EXACT same `KanbanMoveIntent` as pointer drop!
    pub fn build_keyboard_move_intent(
        &self,
        card_id: &str,
        to_col_id: &str,
        before_card_id: Option<&str>,
    ) -> Result<KanbanMoveIntent, KanbanMoveReject> {
        let Some(col) = self
            .columns
            .iter()
            .find(|c| c.cards.iter().any(|k| k.id == card_id))
        else {
            return Err(KanbanMoveReject::MissingCard(card_id.to_owned()));
        };
        Ok(KanbanMoveIntent {
            card_id: card_id.to_owned(),
            from_col_id: col.id.clone(),
            to_col_id: to_col_id.to_owned(),
            before_card_id: before_card_id.map(str::to_owned),
            expected_revision: self.revision,
        })
    }

    pub fn apply_move_intent(
        &mut self,
        intent: &KanbanMoveIntent,
        host_allow: bool,
    ) -> Result<u64, KanbanMoveReject> {
        if intent.expected_revision != self.revision {
            return Err(KanbanMoveReject::RevisionChanged {
                expected: intent.expected_revision,
                actual: self.revision,
            });
        }
        if !host_allow {
            return Err(KanbanMoveReject::HostRejected(
                "Host policy rejected card transition.".to_owned(),
            ));
        }
        let Some(to_idx) = self.columns.iter().position(|c| c.id == intent.to_col_id) else {
            return Err(KanbanMoveReject::MissingTargetColumn(
                intent.to_col_id.clone(),
            ));
        };
        let Some(from_idx) = self
            .columns
            .iter()
            .position(|c| c.cards.iter().any(|k| k.id == intent.card_id))
        else {
            return Err(KanbanMoveReject::MissingCard(intent.card_id.clone()));
        };

        if from_idx != to_idx {
            if let Some(max_wip) = self.columns[to_idx].wip_limit {
                if self.columns[to_idx].cards.len() >= max_wip {
                    return Err(KanbanMoveReject::WipLimitExceeded {
                        col_id: self.columns[to_idx].id.clone(),
                        max_wip,
                    });
                }
            }
        }

        let card_pos = self.columns[from_idx]
            .cards
            .iter()
            .position(|k| k.id == intent.card_id)
            .unwrap();
        let card = self.columns[from_idx].cards.remove(card_pos);

        let dest_cards = &mut self.columns[to_idx].cards;
        if let Some(ref before_id) = intent.before_card_id {
            if let Some(ins_pos) = dest_cards.iter().position(|k| &k.id == before_id) {
                dest_cards.insert(ins_pos, card);
            } else {
                dest_cards.push(card);
            }
        } else {
            dest_cards.push(card);
        }

        self.revision += 1;
        Ok(self.revision)
    }

    pub fn delete_column(&mut self, col_id: &str) {
        self.columns.retain(|c| c.id != col_id);
        self.revision += 1;
    }

    pub fn sort_column_by_id(&mut self, col_id: &str) {
        if let Some(col) = self.columns.iter_mut().find(|c| c.id == col_id) {
            col.cards.sort_by(|a, b| a.id.cmp(&b.id));
            self.revision += 1;
        }
    }

    /// Virtualized card slice for tall columns (`O(visible)`).
    pub fn visible_cards_window(
        &self,
        col_id: &str,
        scroll_y_px: f64,
        viewport_h_px: f64,
        card_stride_px: f64,
    ) -> Vec<(usize, KanbanCard)> {
        let Some(col) = self.columns.iter().find(|c| c.id == col_id) else {
            return Vec::new();
        };
        let stride = card_stride_px.max(24.0);
        let first = ((scroll_y_px.max(0.0) / stride).floor() as usize).min(col.cards.len());
        let last = (((scroll_y_px.max(0.0) + viewport_h_px.max(stride)) / stride).ceil() as usize
            + 1)
        .min(col.cards.len());
        col.cards[first..last]
            .iter()
            .cloned()
            .enumerate()
            .map(|(i, k)| (first + i, k))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn x3_edge_editor_matches_hit_and_draw_across_zooms_commits_100_moves_once_and_restores_on_cancel(
    ) {
        let mut ed = EdgeEditorModel::default();
        let orig = ed.edges().to_vec();

        // Hit-to-draw parity across 0.5x, 1.0x, and 2.5x zoom:
        for zoom in [0.5, 1.0, 2.5] {
            let pan = (40.0, -25.0);
            let bend0_screen = EdgePoint::new(196.0, 68.0).to_screen(pan, zoom);
            assert_eq!(
                ed.hit_test_screen("e-ingest-norm", bend0_screen, pan, zoom, 8.0, 6.0),
                Some(EdgeHitResult::BendHandle { bend_index: 0 })
            );
        }

        // 100 drag updates -> strictly 1 undo entry:
        assert!(ed.begin_drag_bend("e-ingest-norm", 0));
        for step in 1..=100 {
            assert!(ed.update_drag_bend((step as f64 * 0.5, step as f64 * 0.25)));
        }
        assert!(ed.commit_drag_bend());
        assert_eq!(ed.undo_depth(), 1);
        assert!(ed.undo());
        assert_eq!(ed.edges(), orig.as_slice());

        // Escape / blur cancel mid-drag leaves original path 100% intact and 0 undo entries:
        assert!(ed.begin_drag_bend("e-ingest-norm", 1));
        assert!(ed.update_drag_bend((99.0, -77.0)));
        assert!(ed.cancel_drag());
        assert_eq!(ed.edges(), orig.as_slice());
        assert_eq!(ed.undo_depth(), 0);
    }

    #[test]
    fn x3_tree_select_preserves_ancestors_disambiguates_duplicate_names_and_restores_on_cancel() {
        let mut ts = TreeSelectModel::sample_cloud_hierarchy();
        ts.open_popup("region-tree-btn");

        // Filter "prod" -> keeps BOTH `us-east/prod` and `eu-central/prod` + their ancestor groups + disabled `gov-locked`!
        ts.set_filter("prod");
        let rows = ts.visible_rows();
        assert!(rows
            .iter()
            .any(|r| r.id == "us-east" && r.is_ancestor_only_match));
        assert!(rows.iter().any(|r| r.id == "us-east/prod"));
        assert!(rows.iter().any(|r| r.id == "eu-central/prod"));
        assert!(rows
            .iter()
            .any(|r| r.id == "us-east/gov-locked" && r.disabled));

        // Disabled & non-selectable parent group cannot be highlighted/committed:
        assert!(!ts.set_highlighted("us-east"));
        assert!(!ts.set_highlighted("us-east/gov-locked"));

        // Temporary highlight of duplicate label `eu-central/prod` followed by Escape cancel restores `us-east/prod` + focus!
        assert!(ts.set_highlighted("eu-central/prod"));
        ts.set_expanded("eu-central", false);
        assert_eq!(ts.committed_id(), Some("us-east/prod"));
        assert_eq!(ts.cancel_and_restore(), "region-tree-btn");
        assert_eq!(ts.committed_id(), Some("us-east/prod"));

        // Empty search preserves committed value:
        ts.open_popup("region-tree-btn");
        ts.set_filter("nonexistent-xyz-999");
        assert!(ts.visible_rows().is_empty());
        let _ = ts.cancel_and_restore();
        assert_eq!(ts.committed_id(), Some("us-east/prod"));

        // Stale async epoch discarded:
        let ep1 = ts.begin_async_expand("ap-lazy");
        let ep2 = ts.begin_async_expand("ap-lazy");
        assert!(!ts.resolve_async_children(
            ep1,
            vec![TreeSelectNodeSpec {
                id: "ap/stale".to_owned(),
                parent_id: Some("ap-lazy".to_owned()),
                label: "stale".to_owned(),
                selectable: true,
                disabled: false,
                lazy_children: false,
            }]
        ));
        assert!(ts.resolve_async_children(
            ep2,
            vec![TreeSelectNodeSpec {
                id: "ap/tokyo-1".to_owned(),
                parent_id: Some("ap-lazy".to_owned()),
                label: "tokyo-1".to_owned(),
                selectable: true,
                disabled: false,
                lazy_children: false,
            }]
        ));
    }

    #[test]
    fn x3_kanban_unifies_pointer_and_keyboard_intents_and_rolls_back_losslessly_on_all_failures() {
        let mut board = KanbanBoardModel::sample_board();

        // Pointer drag and keyboard "Move to…" menu emit the EXACT same `KanbanMoveIntent`:
        assert!(board.begin_pointer_drag("card-101"));
        let ptr_intent = board.finish_pointer_drop(Some(("done", None))).unwrap();
        let kb_intent = board
            .build_keyboard_move_intent("card-101", "done", None)
            .unwrap();
        assert_eq!(ptr_intent, kb_intent);

        // Move into empty `done` column succeeds:
        assert!(board.apply_move_intent(&kb_intent, true).is_ok());
        assert_eq!(board.columns()[2].cards.len(), 1);

        // Snapshot before testing all 4 failure / rollback scenarios:
        let snap = board.clone();

        // 1. Out-of-bounds drop:
        assert!(board.begin_pointer_drag("card-102"));
        assert_eq!(
            board.finish_pointer_drop(None),
            Err(KanbanMoveReject::OutOfBoundsDrop)
        );
        assert_eq!(board.columns(), snap.columns());

        // 2. Host rejection:
        let rej_intent = board
            .build_keyboard_move_intent("card-102", "doing", Some("card-201"))
            .unwrap();
        assert!(matches!(
            board.apply_move_intent(&rej_intent, false),
            Err(KanbanMoveReject::HostRejected(_))
        ));
        assert_eq!(board.columns(), snap.columns());

        // 3. Sort / revision change mid-drag:
        assert!(board.begin_pointer_drag("card-102"));
        board.sort_column_by_id("todo");
        let stale_intent = board.finish_pointer_drop(Some(("doing", None))).unwrap();
        assert!(matches!(
            board.apply_move_intent(&stale_intent, true),
            Err(KanbanMoveReject::RevisionChanged { .. })
        ));

        // 4. Target column deleted mid-drag:
        let snap_before_del = board.columns()[0].cards.clone();
        assert!(board.begin_pointer_drag("card-102"));
        board.delete_column("done");
        let del_intent = board.finish_pointer_drop(Some(("done", None))).unwrap();
        assert!(board.apply_move_intent(&del_intent, true).is_err());
        assert_eq!(board.columns()[0].cards, snap_before_del);
    }
}
