//! Pure host-owned graph projection, spatial grid index, explicit layered hit-testing,
//! single-entry drag/connect transactions (`Begin -> Update -> Commit / Cancel`), hyperedge
//! hub projection, connection validation, and one-way `MiniMap` projection for
//! `K-042 KitNodeGraph` and `K-043 KitMiniMap`.
//!
//! Zero GUI, I/O, or clock dependencies; `#![forbid(unsafe_code)]` inherited from crate root.

use crate::graph::{
    CanvasCameraState, RebasedCanvasCamera, ScreenPoint, ScreenRect, ViewportGroupItem,
    ViewportNodeTone, WorldPoint, WorldRect,
};
use std::collections::{BTreeMap, BTreeSet};

/// Side of a node card where a port is mounted.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GraphPortSide {
    Input,
    Output,
}

/// Port descriptor on a `GraphNodeSpec`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GraphPortSpec {
    pub id: String,
    pub label: String,
    pub data_type: String,
    pub side: GraphPortSide,
}

impl GraphPortSpec {
    pub fn input(
        id: impl Into<String>,
        label: impl Into<String>,
        data_type: impl Into<String>,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            data_type: data_type.into(),
            side: GraphPortSide::Input,
        }
    }

    pub fn output(
        id: impl Into<String>,
        label: impl Into<String>,
        data_type: impl Into<String>,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            data_type: data_type.into(),
            side: GraphPortSide::Output,
        }
    }
}

/// Stable `(node_id, port_id)` endpoint identifier.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct GraphEndpoint {
    pub node_id: String,
    pub port_id: String,
}

impl GraphEndpoint {
    pub fn new(node_id: impl Into<String>, port_id: impl Into<String>) -> Self {
        Self {
            node_id: node_id.into(),
            port_id: port_id.into(),
        }
    }
}

/// Node card projection consumed by `KitNodeGraph`.
#[derive(Clone, Debug, PartialEq)]
pub struct GraphNodeSpec {
    pub id: String,
    pub title: String,
    pub subtitle: String,
    pub badge: String,
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
    pub tone: ViewportNodeTone,
    pub inputs: Vec<GraphPortSpec>,
    pub outputs: Vec<GraphPortSpec>,
}

impl GraphNodeSpec {
    pub const HEADER_HEIGHT: f64 = 46.0;
    pub const PORT_ROW_HEIGHT: f64 = 22.0;
    pub const BOTTOM_PAD: f64 = 10.0;

    pub fn new(
        id: impl Into<String>,
        title: impl Into<String>,
        subtitle: impl Into<String>,
        x: f64,
        y: f64,
        w: f64,
    ) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            subtitle: subtitle.into(),
            badge: String::new(),
            x,
            y,
            w: w.max(120.0),
            h: 76.0,
            tone: ViewportNodeTone::Default,
            inputs: Vec::new(),
            outputs: Vec::new(),
        }
    }

    pub fn with_badge(mut self, badge: impl Into<String>) -> Self {
        self.badge = badge.into();
        self
    }

    pub fn with_tone(mut self, tone: ViewportNodeTone) -> Self {
        self.tone = tone;
        self
    }

    pub fn with_ports(mut self, inputs: Vec<GraphPortSpec>, outputs: Vec<GraphPortSpec>) -> Self {
        let rows = inputs.len().max(outputs.len());
        self.inputs = inputs;
        self.outputs = outputs;
        let auto_h = Self::HEADER_HEIGHT + (rows as f64) * Self::PORT_ROW_HEIGHT + Self::BOTTOM_PAD;
        self.h = self.h.max(auto_h);
        self
    }

    pub fn rect(&self) -> WorldRect {
        WorldRect::new(self.x, self.y, self.w, self.h)
    }

    pub fn rect_with_offset(&self, offset: WorldPoint) -> WorldRect {
        WorldRect::new(self.x + offset.x, self.y + offset.y, self.w, self.h)
    }

    /// World position of a port center on this node (including any staged drag preview `offset`).
    pub fn port_world_pos(
        &self,
        port_id: &str,
        offset: WorldPoint,
    ) -> Option<(WorldPoint, &GraphPortSpec)> {
        if let Some((idx, p)) = self
            .inputs
            .iter()
            .enumerate()
            .find(|(_, p)| p.id == port_id)
        {
            let py = self.y
                + offset.y
                + Self::HEADER_HEIGHT
                + (idx as f64 + 0.5) * Self::PORT_ROW_HEIGHT;
            return Some((WorldPoint::new(self.x + offset.x, py), p));
        }
        if let Some((idx, p)) = self
            .outputs
            .iter()
            .enumerate()
            .find(|(_, p)| p.id == port_id)
        {
            let py = self.y
                + offset.y
                + Self::HEADER_HEIGHT
                + (idx as f64 + 0.5) * Self::PORT_ROW_HEIGHT;
            return Some((WorldPoint::new(self.x + offset.x + self.w, py), p));
        }
        None
    }
}

/// Binary edge or multi-endpoint hyperedge owned by the host application.
///
/// Hyperedges project visually through a computed geometric hub into multiple branch curves
/// without inserting any extra node into `NodeGraphDocument::nodes`; clicking any branch
/// returns the single business `GraphEdgeSpec::id`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GraphEdgeKind {
    Binary {
        from: GraphEndpoint,
        to: GraphEndpoint,
    },
    Hyperedge {
        sources: Vec<GraphEndpoint>,
        targets: Vec<GraphEndpoint>,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GraphEdgeSpec {
    pub id: String,
    pub label: String,
    pub kind: GraphEdgeKind,
}

impl GraphEdgeSpec {
    pub fn binary(
        id: impl Into<String>,
        from_node: impl Into<String>,
        from_port: impl Into<String>,
        to_node: impl Into<String>,
        to_port: impl Into<String>,
    ) -> Self {
        Self {
            id: id.into(),
            label: String::new(),
            kind: GraphEdgeKind::Binary {
                from: GraphEndpoint::new(from_node, from_port),
                to: GraphEndpoint::new(to_node, to_port),
            },
        }
    }

    pub fn hyperedge(
        id: impl Into<String>,
        label: impl Into<String>,
        sources: Vec<GraphEndpoint>,
        targets: Vec<GraphEndpoint>,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            kind: GraphEdgeKind::Hyperedge { sources, targets },
        }
    }

    pub fn touches_node(&self, node_id: &str) -> bool {
        match &self.kind {
            GraphEdgeKind::Binary { from, to } => from.node_id == node_id || to.node_id == node_id,
            GraphEdgeKind::Hyperedge { sources, targets } => {
                sources.iter().any(|e| e.node_id == node_id)
                    || targets.iter().any(|e| e.node_id == node_id)
            }
        }
    }
}

/// Host-owned graph document snapshot at a specific monotonic `revision`.
#[derive(Clone, Debug, PartialEq)]
pub struct NodeGraphDocument {
    pub revision: u64,
    pub groups: Vec<ViewportGroupItem>,
    pub nodes: Vec<GraphNodeSpec>,
    pub edges: Vec<GraphEdgeSpec>,
}

impl Default for NodeGraphDocument {
    fn default() -> Self {
        Self {
            revision: 1,
            groups: Vec::new(),
            nodes: Vec::new(),
            edges: Vec::new(),
        }
    }
}

impl NodeGraphDocument {
    pub fn is_empty(&self) -> bool {
        self.groups.is_empty() && self.nodes.is_empty() && self.edges.is_empty()
    }

    pub fn node(&self, node_id: &str) -> Option<&GraphNodeSpec> {
        self.nodes.iter().find(|n| n.id == node_id)
    }

    pub fn node_mut(&mut self, node_id: &str) -> Option<&mut GraphNodeSpec> {
        self.nodes.iter_mut().find(|n| n.id == node_id)
    }

    /// World bounding box of all groups and nodes (`None` if empty).
    pub fn world_bounds(&self) -> Option<WorldRect> {
        let mut acc: Option<WorldRect> = None;
        for g in &self.groups {
            if g.rect.is_finite() {
                acc = Some(acc.map_or(g.rect, |a| a.union(g.rect)));
            }
        }
        for n in &self.nodes {
            let nr = n.rect();
            if nr.is_finite() {
                acc = Some(acc.map_or(nr, |a| a.union(nr)));
            }
        }
        acc
    }
}

/// Host-configurable connection validation rules.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GraphConnectRules {
    pub allow_self_loop: bool,
    pub allow_duplicate_edge: bool,
    pub allow_cycles: bool,
    pub enforce_port_types: bool,
}

impl Default for GraphConnectRules {
    fn default() -> Self {
        Self {
            allow_self_loop: false,
            allow_duplicate_edge: false,
            allow_cycles: false,
            enforce_port_types: true,
        }
    }
}

/// Explicit reason why a candidate port-to-port connection is rejected.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GraphConnectReject {
    MissingEndpoint,
    SamePortDirection,
    SelfLoop,
    DuplicateEdge,
    TypeMismatch { expected: String, found: String },
    CycleDetected,
    NoTargetPort,
    RevisionConflict { expected: u64, actual: u64 },
    HostRejected(String),
}

/// Normalizes `(a, b)` into directed `(Output -> Input)` order and validates against `doc` and `rules`.
pub fn validate_connection(
    doc: &NodeGraphDocument,
    rules: GraphConnectRules,
    a: &GraphEndpoint,
    b: &GraphEndpoint,
) -> Result<(GraphEndpoint, GraphEndpoint), GraphConnectReject> {
    let node_a = doc
        .node(&a.node_id)
        .ok_or(GraphConnectReject::MissingEndpoint)?;
    let node_b = doc
        .node(&b.node_id)
        .ok_or(GraphConnectReject::MissingEndpoint)?;
    let (_, port_a) = node_a
        .port_world_pos(&a.port_id, WorldPoint::ZERO)
        .ok_or(GraphConnectReject::MissingEndpoint)?;
    let (_, port_b) = node_b
        .port_world_pos(&b.port_id, WorldPoint::ZERO)
        .ok_or(GraphConnectReject::MissingEndpoint)?;

    let (src_ep, src_port, dst_ep, dst_port) = match (port_a.side, port_b.side) {
        (GraphPortSide::Output, GraphPortSide::Input) => (a.clone(), port_a, b.clone(), port_b),
        (GraphPortSide::Input, GraphPortSide::Output) => (b.clone(), port_b, a.clone(), port_a),
        _ => return Err(GraphConnectReject::SamePortDirection),
    };

    if !rules.allow_self_loop && src_ep.node_id == dst_ep.node_id {
        return Err(GraphConnectReject::SelfLoop);
    }

    if rules.enforce_port_types
        && src_port.data_type != "*"
        && dst_port.data_type != "*"
        && src_port.data_type != dst_port.data_type
    {
        return Err(GraphConnectReject::TypeMismatch {
            expected: dst_port.data_type.clone(),
            found: src_port.data_type.clone(),
        });
    }

    if !rules.allow_duplicate_edge {
        let dup = doc.edges.iter().any(|e| match &e.kind {
            GraphEdgeKind::Binary { from, to } => from == &src_ep && to == &dst_ep,
            GraphEdgeKind::Hyperedge { sources, targets } => {
                sources.len() == 1
                    && targets.len() == 1
                    && sources[0] == src_ep
                    && targets[0] == dst_ep
            }
        });
        if dup {
            return Err(GraphConnectReject::DuplicateEdge);
        }
    }

    if !rules.allow_cycles && src_ep.node_id != dst_ep.node_id {
        // Check if `src_ep.node_id` is already reachable from `dst_ep.node_id`!
        let mut adj: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
        for edge in &doc.edges {
            match &edge.kind {
                GraphEdgeKind::Binary { from, to } => {
                    adj.entry(from.node_id.as_str())
                        .or_default()
                        .push(to.node_id.as_str());
                }
                GraphEdgeKind::Hyperedge { sources, targets } => {
                    for s in sources {
                        for t in targets {
                            adj.entry(s.node_id.as_str())
                                .or_default()
                                .push(t.node_id.as_str());
                        }
                    }
                }
            }
        }
        let mut stack = vec![dst_ep.node_id.as_str()];
        let mut visited = BTreeSet::new();
        while let Some(cur) = stack.pop() {
            if cur == src_ep.node_id.as_str() {
                return Err(GraphConnectReject::CycleDetected);
            }
            if visited.insert(cur) {
                if let Some(nexts) = adj.get(cur) {
                    stack.extend(nexts.iter().copied());
                }
            }
        }
    }

    Ok((src_ep, dst_ep))
}

/// Sampled cubic Bezier curve shared IDENTICALLY by rendering and edge hit-testing.
#[derive(Clone, Debug, PartialEq)]
pub struct ProjectedEdgeCurve {
    pub edge_id: String,
    pub points: [WorldPoint; 13],
    pub bounds: WorldRect,
    pub is_hyper_branch: bool,
}

impl ProjectedEdgeCurve {
    pub fn cubic(edge_id: String, p0: WorldPoint, p3: WorldPoint, is_hyper_branch: bool) -> Self {
        let dx = (p3.x - p0.x).abs();
        let ctrl = (dx * 0.48).clamp(28.0, 160.0);
        let p1 = WorldPoint::new(p0.x + ctrl, p0.y);
        let p2 = WorldPoint::new(p3.x - ctrl, p3.y);

        let mut pts = [WorldPoint::ZERO; 13];
        pts[0] = p0;
        let mut min_x = p0.x;
        let mut max_x = p0.x;
        let mut min_y = p0.y;
        let mut max_y = p0.y;
        for (i, slot) in pts.iter_mut().enumerate().skip(1) {
            let t = i as f64 / 12.0;
            let u = 1.0 - t;
            let pt = WorldPoint::new(
                u * u * u * p0.x
                    + 3.0 * u * u * t * p1.x
                    + 3.0 * u * t * t * p2.x
                    + t * t * t * p3.x,
                u * u * u * p0.y
                    + 3.0 * u * u * t * p1.y
                    + 3.0 * u * t * t * p2.y
                    + t * t * t * p3.y,
            );
            min_x = min_x.min(pt.x);
            max_x = max_x.max(pt.x);
            min_y = min_y.min(pt.y);
            max_y = max_y.max(pt.y);
            *slot = pt;
        }
        Self {
            edge_id,
            points: pts,
            bounds: WorldRect::new(
                min_x,
                min_y,
                (max_x - min_x).max(0.0),
                (max_y - min_y).max(0.0),
            ),
            is_hyper_branch,
        }
    }

    /// Shortest distance from `pt` to any segment of this sampled curve in world units.
    pub fn distance_to_point(&self, pt: WorldPoint) -> f64 {
        let mut best = f64::INFINITY;
        for seg in self.points.windows(2) {
            let a = seg[0];
            let b = seg[1];
            let abx = b.x - a.x;
            let aby = b.y - a.y;
            let len_sq = abx * abx + aby * aby;
            let t = if len_sq > 1e-9 {
                (((pt.x - a.x) * abx + (pt.y - a.y) * aby) / len_sq).clamp(0.0, 1.0)
            } else {
                0.0
            };
            let px = a.x + abx * t;
            let py = a.y + aby * t;
            let d = pt.distance_to(WorldPoint::new(px, py));
            if d < best {
                best = d;
            }
        }
        best
    }
}

/// Visual hub marker projected for a hyperedge (never persisted as a business node!).
#[derive(Clone, Debug, PartialEq)]
pub struct ProjectedHyperHub {
    pub edge_id: String,
    pub label: String,
    pub center: WorldPoint,
}

/// Uniform 2D spatial hash grid accelerating frustum visibility and hit-testing on 1k..10k+ graphs.
/// Items spanning `> 64` grid cells (e.g. an edge connecting `(0, 0)` to `(10^9, -5*10^8)`) are
/// stored in an `O(1)`-insert `oversized` bucket so `build_rects` never iterates over `10^12` cells!
#[derive(Clone, Debug, Default)]
pub struct GraphSpatialIndex {
    cell_size: f64,
    item_count: usize,
    min_cell: (i64, i64),
    max_cell: (i64, i64),
    cells: BTreeMap<(i64, i64), Vec<usize>>,
    oversized: Vec<(usize, WorldRect)>,
}

impl GraphSpatialIndex {
    pub fn build(nodes: &[GraphNodeSpec], cell_size: f64) -> Self {
        Self::build_rects(nodes.iter().map(GraphNodeSpec::rect), cell_size)
    }

    pub fn build_rects(rects: impl IntoIterator<Item = WorldRect>, cell_size: f64) -> Self {
        let cs = if cell_size.is_finite() && cell_size >= 32.0 {
            cell_size
        } else {
            256.0
        };
        let mut cells: BTreeMap<(i64, i64), Vec<usize>> = BTreeMap::new();
        let mut oversized: Vec<(usize, WorldRect)> = Vec::new();
        let mut item_count = 0usize;
        let mut min_cx = i64::MAX;
        let mut min_cy = i64::MAX;
        let mut max_cx = i64::MIN;
        let mut max_cy = i64::MIN;
        for (idx, r) in rects.into_iter().enumerate() {
            item_count = idx + 1;
            if !r.is_finite() {
                continue;
            }
            let (c0x, c0y, c1x, c1y) = Self::cell_range(r, cs);
            min_cx = min_cx.min(c0x);
            min_cy = min_cy.min(c0y);
            max_cx = max_cx.max(c1x);
            max_cy = max_cy.max(c1y);
            let span = (c1x - c0x + 1).saturating_mul(c1y - c0y + 1);
            if span > 64 {
                oversized.push((idx, r));
            } else {
                for cy in c0y..=c1y {
                    for cx in c0x..=c1x {
                        cells.entry((cx, cy)).or_default().push(idx);
                    }
                }
            }
        }
        Self {
            cell_size: cs,
            item_count,
            min_cell: if item_count > 0 && min_cx <= max_cx {
                (min_cx, min_cy)
            } else {
                (0, 0)
            },
            max_cell: if item_count > 0 && min_cx <= max_cx {
                (max_cx, max_cy)
            } else {
                (0, 0)
            },
            cells,
            oversized,
        }
    }

    fn cell_range(rect: WorldRect, cs: f64) -> (i64, i64, i64, i64) {
        if !rect.is_finite() {
            return (0, 0, 0, 0);
        }
        let c0x = (rect.x / cs).floor().clamp(-1e12, 1e12) as i64;
        let c0y = (rect.y / cs).floor().clamp(-1e12, 1e12) as i64;
        let c1x = ((rect.x + rect.w.max(0.0)) / cs).floor().clamp(-1e12, 1e12) as i64;
        let c1y = ((rect.y + rect.h.max(0.0)) / cs).floor().clamp(-1e12, 1e12) as i64;
        (c0x, c0y, c1x.max(c0x), c1y.max(c0y))
    }

    /// Returns sorted deduplicated indices whose cells or oversized bounds overlap `query_rect`.
    pub fn query_rect(&self, query_rect: WorldRect) -> Vec<usize> {
        if (self.cells.is_empty() && self.oversized.is_empty()) || !query_rect.is_finite() {
            return Vec::new();
        }
        let (c0x, c0y, c1x, c1y) = Self::cell_range(query_rect, self.cell_size);
        if self.item_count > 0
            && c0x <= self.min_cell.0
            && c1x >= self.max_cell.0
            && c0y <= self.min_cell.1
            && c1y >= self.max_cell.1
        {
            return (0..self.item_count).collect();
        }
        let span_cells = (c1x - c0x + 1).saturating_mul(c1y - c0y + 1);
        let mut set = BTreeSet::new();
        if span_cells > 4096 {
            for (&(cx, cy), list) in &self.cells {
                if cx >= c0x && cx <= c1x && cy >= c0y && cy <= c1y {
                    set.extend(list.iter().copied());
                }
            }
        } else {
            for cy in c0y..=c1y {
                for cx in c0x..=c1x {
                    if let Some(list) = self.cells.get(&(cx, cy)) {
                        set.extend(list.iter().copied());
                    }
                }
            }
        }
        for &(idx, r) in &self.oversized {
            let overlaps = r.x <= query_rect.x + query_rect.w.max(0.0)
                && r.x + r.w.max(0.0) >= query_rect.x
                && r.y <= query_rect.y + query_rect.h.max(0.0)
                && r.y + r.h.max(0.0) >= query_rect.y;
            if overlaps {
                set.insert(idx);
            }
        }
        set.into_iter().collect()
    }
}

/// Explicit hit target ordered strictly by priority:
/// `Port` (highest) > `Node` > `Edge` (binary or hyperedge segment/hub) > `Background`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GraphHitTarget {
    Port {
        endpoint: GraphEndpoint,
        side: GraphPortSide,
    },
    Node {
        node_id: String,
    },
    Edge {
        edge_id: String,
    },
    Background,
}

/// Reason an active drag or connection transaction was cancelled without writing history.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GraphAbortReason {
    Escape,
    FocusLost,
    TargetDeleted,
    RevisionConflict { expected: u64, actual: u64 },
    ZeroDisplacement,
    HostRejected(String),
}

/// Single atomic multi-node move commit payload (`Idle -> Begin -> Update* -> Commit`).
#[derive(Clone, Debug, PartialEq)]
pub struct GraphMoveCommit {
    pub tx_id: u64,
    pub expected_revision: u64,
    pub targets: Vec<String>,
    pub initial_positions: Vec<(String, WorldPoint)>,
    pub total_delta: WorldPoint,
}

/// Single atomic port connection commit payload.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GraphConnectCommit {
    pub tx_id: u64,
    pub expected_revision: u64,
    pub from: GraphEndpoint,
    pub to: GraphEndpoint,
}

#[derive(Clone, Debug)]
struct ActiveMoveTx {
    tx_id: u64,
    expected_revision: u64,
    start_pointer_world: WorldPoint,
    targets: Vec<String>,
    initial_positions: BTreeMap<String, WorldPoint>,
    total_delta: WorldPoint,
    awaiting_host: bool,
}

#[derive(Clone, Debug)]
pub struct ActiveConnectPreview {
    pub tx_id: u64,
    pub expected_revision: u64,
    pub source: GraphEndpoint,
    pub source_side: GraphPortSide,
    pub source_world: WorldPoint,
    pub cursor_world: WorldPoint,
    pub snapped_target: Option<GraphEndpoint>,
    pub candidate_status: Option<Result<(GraphEndpoint, GraphEndpoint), GraphConnectReject>>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MarqueeSelection {
    pub start_world: WorldPoint,
    pub current_world: WorldPoint,
    pub additive: bool,
}

impl MarqueeSelection {
    pub fn world_rect(self) -> WorldRect {
        let min_x = self.start_world.x.min(self.current_world.x);
        let min_y = self.start_world.y.min(self.current_world.y);
        let max_x = self.start_world.x.max(self.current_world.x);
        let max_y = self.start_world.y.max(self.current_world.y);
        WorldRect::new(min_x, min_y, max_x - min_x, max_y - min_y)
    }
}

/// Live visibility telemetry distinguishing total graph size from actually rendered items.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct VisibleGraphStats {
    pub total_nodes: usize,
    pub visible_nodes: usize,
    pub drawn_labels: usize,
    pub total_edges: usize,
    pub visible_edges: usize,
    pub drawn_edges: usize,
    pub lod_tier: u8,
}

/// Pure controller state for `K-042 KitNodeGraph`.
#[derive(Clone, Debug)]
pub struct NodeGraphState {
    doc: NodeGraphDocument,
    pub rules: GraphConnectRules,
    node_index_by_id: BTreeMap<String, usize>,
    incident_edges_by_node: BTreeMap<String, Vec<usize>>,
    spatial: GraphSpatialIndex,
    edge_spatial: GraphSpatialIndex,
    cached_curves: Vec<Vec<ProjectedEdgeCurve>>,
    cached_hubs: Vec<Option<ProjectedHyperHub>>,

    selected_nodes: BTreeSet<String>,
    selected_edge: Option<String>,
    focused_node: Option<String>,

    next_tx_id: u64,
    finished_tx_ids: BTreeSet<u64>,
    move_tx: Option<ActiveMoveTx>,
    connect_tx: Option<ActiveConnectPreview>,
    marquee: Option<MarqueeSelection>,
    keyboard_connect_candidates: Vec<GraphEndpoint>,
    keyboard_connect_idx: usize,
}

impl Default for NodeGraphState {
    fn default() -> Self {
        let mut s = Self {
            doc: NodeGraphDocument::default(),
            rules: GraphConnectRules::default(),
            node_index_by_id: BTreeMap::new(),
            incident_edges_by_node: BTreeMap::new(),
            spatial: GraphSpatialIndex::default(),
            edge_spatial: GraphSpatialIndex::default(),
            cached_curves: Vec::new(),
            cached_hubs: Vec::new(),
            selected_nodes: BTreeSet::new(),
            selected_edge: None,
            focused_node: None,
            next_tx_id: 1,
            finished_tx_ids: BTreeSet::new(),
            move_tx: None,
            connect_tx: None,
            marquee: None,
            keyboard_connect_candidates: Vec::new(),
            keyboard_connect_idx: 0,
        };
        s.rebuild_indices_and_routes();
        s
    }
}

impl NodeGraphState {
    pub const PORT_HIT_RADIUS_LPX: f64 = 12.0;
    pub const PORT_SNAP_RADIUS_LPX: f64 = 20.0;
    pub const WIRE_HIT_RADIUS_LPX: f64 = 7.0;
    pub const HUB_HIT_RADIUS_LPX: f64 = 10.0;

    pub fn document(&self) -> &NodeGraphDocument {
        &self.doc
    }

    pub fn revision(&self) -> u64 {
        self.doc.revision
    }

    pub fn selected_nodes(&self) -> &BTreeSet<String> {
        &self.selected_nodes
    }

    pub fn selected_edge(&self) -> Option<&str> {
        self.selected_edge.as_deref()
    }

    pub fn focused_node(&self) -> Option<&str> {
        self.focused_node.as_deref()
    }

    pub fn active_move_tx_id(&self) -> Option<u64> {
        self.move_tx.as_ref().map(|t| t.tx_id)
    }

    pub fn active_move_delta(&self) -> Option<WorldPoint> {
        self.move_tx.as_ref().map(|t| t.total_delta)
    }

    pub fn active_connect(&self) -> Option<&ActiveConnectPreview> {
        self.connect_tx.as_ref()
    }

    pub fn active_marquee(&self) -> Option<MarqueeSelection> {
        self.marquee
    }

    /// Replaces the projected document snapshot from the host.
    ///
    /// If an active drag/connect transaction references a stale revision or a deleted target node,
    /// aborts the in-progress preview immediately (`0` history) and returns the abort reason.
    pub fn set_document(&mut self, next_doc: NodeGraphDocument) -> Option<(u64, GraphAbortReason)> {
        let mut aborted = None;
        if let Some(tx) = self.move_tx.take() {
            let missing_target = tx.targets.iter().any(|id| next_doc.node(id).is_none());
            if missing_target {
                self.finished_tx_ids.insert(tx.tx_id);
                aborted = Some((tx.tx_id, GraphAbortReason::TargetDeleted));
            } else if next_doc.revision != tx.expected_revision {
                self.finished_tx_ids.insert(tx.tx_id);
                aborted = Some((
                    tx.tx_id,
                    GraphAbortReason::RevisionConflict {
                        expected: tx.expected_revision,
                        actual: next_doc.revision,
                    },
                ));
            } else {
                self.move_tx = Some(tx);
            }
        }
        if let Some(ctx) = self.connect_tx.take() {
            if next_doc.node(&ctx.source.node_id).is_none() {
                self.finished_tx_ids.insert(ctx.tx_id);
                aborted = Some((ctx.tx_id, GraphAbortReason::TargetDeleted));
            } else if next_doc.revision != ctx.expected_revision {
                self.finished_tx_ids.insert(ctx.tx_id);
                aborted = Some((
                    ctx.tx_id,
                    GraphAbortReason::RevisionConflict {
                        expected: ctx.expected_revision,
                        actual: next_doc.revision,
                    },
                ));
            } else {
                self.connect_tx = Some(ctx);
            }
        }

        self.doc = next_doc;
        self.selected_nodes
            .retain(|id| self.doc.nodes.iter().any(|n| &n.id == id));
        if self
            .selected_edge
            .as_ref()
            .is_some_and(|eid| !self.doc.edges.iter().any(|e| &e.id == eid))
        {
            self.selected_edge = None;
        }
        if self
            .focused_node
            .as_ref()
            .is_some_and(|nid| !self.doc.nodes.iter().any(|n| &n.id == nid))
        {
            self.focused_node = self.selected_nodes.iter().next().cloned();
        }
        self.rebuild_indices_and_routes();
        aborted
    }

    pub fn set_selected_nodes(&mut self, ids: impl IntoIterator<Item = String>) {
        self.selected_nodes.clear();
        for id in ids {
            if self.node_index_by_id.contains_key(&id) {
                self.selected_nodes.insert(id);
            }
        }
        self.selected_edge = None;
        if self.focused_node.is_none()
            || !self
                .focused_node
                .as_ref()
                .is_some_and(|f| self.selected_nodes.contains(f))
        {
            self.focused_node = self.selected_nodes.iter().next().cloned();
        }
    }

    pub fn select_single_node(&mut self, node_id: &str, toggle: bool) {
        if !self.node_index_by_id.contains_key(node_id) {
            return;
        }
        self.selected_edge = None;
        if toggle {
            if !self.selected_nodes.remove(node_id) {
                self.selected_nodes.insert(node_id.to_owned());
                self.focused_node = Some(node_id.to_owned());
            } else if self.focused_node.as_deref() == Some(node_id) {
                self.focused_node = self.selected_nodes.iter().next().cloned();
            }
        } else {
            self.selected_nodes.clear();
            self.selected_nodes.insert(node_id.to_owned());
            self.focused_node = Some(node_id.to_owned());
        }
    }

    pub fn select_edge(&mut self, edge_id: Option<&str>) {
        self.selected_nodes.clear();
        self.selected_edge = edge_id
            .filter(|eid| self.doc.edges.iter().any(|e| e.id == *eid))
            .map(str::to_owned);
    }

    /// Preview offset for `node_id` during an active uncommitted drag (`(0, 0)` otherwise).
    pub fn preview_offset_for(&self, node_id: &str) -> WorldPoint {
        if let Some(tx) = &self.move_tx {
            if tx.initial_positions.contains_key(node_id) {
                return tx.total_delta;
            }
        }
        WorldPoint::ZERO
    }

    /// Effective rendered rectangle of `node` including any uncommitted drag preview offset.
    pub fn effective_node_rect(&self, node: &GraphNodeSpec) -> WorldRect {
        node.rect_with_offset(self.preview_offset_for(&node.id))
    }

    /// Selection world bounding box (for `FitSelection` and `MiniMap`).
    pub fn selection_bounds(&self) -> Option<WorldRect> {
        let mut acc: Option<WorldRect> = None;
        for id in &self.selected_nodes {
            if let Some(&idx) = self.node_index_by_id.get(id) {
                let r = self.effective_node_rect(&self.doc.nodes[idx]);
                acc = Some(acc.map_or(r, |a| a.union(r)));
            }
        }
        acc
    }

    /// Full scene world bounding box including groups and live drag preview positions.
    pub fn scene_bounds(&self) -> Option<WorldRect> {
        let mut acc: Option<WorldRect> = None;
        for g in &self.doc.groups {
            if g.rect.is_finite() {
                acc = Some(acc.map_or(g.rect, |a| a.union(g.rect)));
            }
        }
        for n in &self.doc.nodes {
            let r = self.effective_node_rect(n);
            if r.is_finite() {
                acc = Some(acc.map_or(r, |a| a.union(r)));
            }
        }
        acc
    }

    pub fn cached_edge_curves(&self, edge_idx: usize) -> &[ProjectedEdgeCurve] {
        self.cached_curves.get(edge_idx).map_or(&[], Vec::as_slice)
    }

    pub fn cached_hyper_hub(&self, edge_idx: usize) -> Option<&ProjectedHyperHub> {
        self.cached_hubs.get(edge_idx).and_then(Option::as_ref)
    }

    pub fn query_visible_node_indices(&self, world_frustum: WorldRect) -> Vec<usize> {
        if self.move_tx.is_some() {
            // While a subset of nodes is being preview-dragged, combine spatial index hits
            // with the actively dragged target indices so dragged nodes remain visible anywhere!
            let mut set: BTreeSet<usize> = self
                .spatial
                .query_rect(world_frustum)
                .into_iter()
                .filter(|&i| self.effective_node_rect(&self.doc.nodes[i]).is_finite())
                .collect();
            if let Some(tx) = &self.move_tx {
                for id in &tx.targets {
                    if let Some(&idx) = self.node_index_by_id.get(id) {
                        set.insert(idx);
                    }
                }
            }
            set.into_iter().collect()
        } else {
            self.spatial.query_rect(world_frustum)
        }
    }

    pub fn query_visible_edge_indices(&self, world_frustum: WorldRect) -> Vec<usize> {
        if self.move_tx.is_some() {
            let mut set: BTreeSet<usize> = self
                .edge_spatial
                .query_rect(world_frustum)
                .into_iter()
                .collect();
            if let Some(tx) = &self.move_tx {
                for id in &tx.targets {
                    if let Some(list) = self.incident_edges_by_node.get(id) {
                        set.extend(list.iter().copied());
                    }
                }
            }
            set.into_iter().collect()
        } else {
            self.edge_spatial.query_rect(world_frustum)
        }
    }

    fn rebuild_indices_and_routes(&mut self) {
        self.node_index_by_id.clear();
        self.incident_edges_by_node.clear();
        for (i, n) in self.doc.nodes.iter().enumerate() {
            self.node_index_by_id.insert(n.id.clone(), i);
        }
        for (ei, e) in self.doc.edges.iter().enumerate() {
            match &e.kind {
                GraphEdgeKind::Binary { from, to } => {
                    self.incident_edges_by_node
                        .entry(from.node_id.clone())
                        .or_default()
                        .push(ei);
                    if to.node_id != from.node_id {
                        self.incident_edges_by_node
                            .entry(to.node_id.clone())
                            .or_default()
                            .push(ei);
                    }
                }
                GraphEdgeKind::Hyperedge { sources, targets } => {
                    let mut touched = BTreeSet::new();
                    for ep in sources.iter().chain(targets.iter()) {
                        touched.insert(ep.node_id.clone());
                    }
                    for nid in touched {
                        self.incident_edges_by_node.entry(nid).or_default().push(ei);
                    }
                }
            }
        }
        self.spatial = GraphSpatialIndex::build(&self.doc.nodes, 256.0);
        self.cached_curves.clear();
        self.cached_hubs.clear();
        self.cached_curves.resize(self.doc.edges.len(), Vec::new());
        self.cached_hubs.resize(self.doc.edges.len(), None);
        for ei in 0..self.doc.edges.len() {
            self.recompute_single_edge_route(ei);
        }
        let edge_rects = self.cached_curves.iter().map(|curves| {
            let mut acc: Option<WorldRect> = None;
            for c in curves {
                acc = Some(acc.map_or(c.bounds, |a| a.union(c.bounds)));
            }
            acc.unwrap_or_else(|| WorldRect::new(0.0, 0.0, 1.0, 1.0))
        });
        self.edge_spatial = GraphSpatialIndex::build_rects(edge_rects, 512.0);
    }

    /// Incrementally recomputes ONLY the edges incident to `moved_nodes` during a drag frame!
    fn update_incident_edge_routes(&mut self, moved_nodes: &[String]) {
        let mut dirty_edges = BTreeSet::new();
        for nid in moved_nodes {
            if let Some(list) = self.incident_edges_by_node.get(nid) {
                dirty_edges.extend(list.iter().copied());
            }
        }
        for ei in dirty_edges {
            self.recompute_single_edge_route(ei);
        }
    }

    fn endpoint_world(&self, ep: &GraphEndpoint) -> Option<WorldPoint> {
        let &idx = self.node_index_by_id.get(&ep.node_id)?;
        let node = &self.doc.nodes[idx];
        let off = self.preview_offset_for(&node.id);
        node.port_world_pos(&ep.port_id, off).map(|(pt, _)| pt)
    }

    fn recompute_single_edge_route(&mut self, edge_idx: usize) {
        let Some(edge) = self.doc.edges.get(edge_idx).cloned() else {
            return;
        };
        match &edge.kind {
            GraphEdgeKind::Binary { from, to } => {
                self.cached_hubs[edge_idx] = None;
                if let (Some(p0), Some(p3)) = (self.endpoint_world(from), self.endpoint_world(to)) {
                    self.cached_curves[edge_idx] =
                        vec![ProjectedEdgeCurve::cubic(edge.id, p0, p3, false)];
                } else {
                    self.cached_curves[edge_idx].clear();
                }
            }
            GraphEdgeKind::Hyperedge { sources, targets } => {
                let src_pts: Vec<WorldPoint> = sources
                    .iter()
                    .filter_map(|ep| self.endpoint_world(ep))
                    .collect();
                let dst_pts: Vec<WorldPoint> = targets
                    .iter()
                    .filter_map(|ep| self.endpoint_world(ep))
                    .collect();
                if src_pts.is_empty() || dst_pts.is_empty() {
                    self.cached_curves[edge_idx].clear();
                    self.cached_hubs[edge_idx] = None;
                    return;
                }
                let src_n = src_pts.len() as f64;
                let dst_n = dst_pts.len() as f64;
                let src_mean = WorldPoint::new(
                    src_pts.iter().map(|p| p.x).sum::<f64>() / src_n,
                    src_pts.iter().map(|p| p.y).sum::<f64>() / src_n,
                );
                let dst_mean = WorldPoint::new(
                    dst_pts.iter().map(|p| p.x).sum::<f64>() / dst_n,
                    dst_pts.iter().map(|p| p.y).sum::<f64>() / dst_n,
                );
                let hub = WorldPoint::new(
                    (src_mean.x + dst_mean.x) * 0.5,
                    (src_mean.y + dst_mean.y) * 0.5,
                );
                let mut curves = Vec::with_capacity(src_pts.len() + dst_pts.len());
                for sp in src_pts {
                    curves.push(ProjectedEdgeCurve::cubic(edge.id.clone(), sp, hub, true));
                }
                for dp in dst_pts {
                    curves.push(ProjectedEdgeCurve::cubic(edge.id.clone(), hub, dp, true));
                }
                self.cached_curves[edge_idx] = curves;
                self.cached_hubs[edge_idx] = Some(ProjectedHyperHub {
                    edge_id: edge.id,
                    label: edge.label,
                    center: hub,
                });
            }
        }
    }

    /// Explicit layered hit test in world coordinates using screen-scaled pick radii (`zoom = scale`):
    /// 1. Ports (`PORT_HIT_RADIUS_LPX / zoom`)
    /// 2. Node bodies (reverse draw order)
    /// 3. Edges & Hyperedge segments / hubs (`WIRE_HIT_RADIUS_LPX / zoom`)
    /// 4. Background
    pub fn hit_test(&self, world_pt: WorldPoint, zoom: f64) -> GraphHitTarget {
        if !world_pt.is_finite() {
            return GraphHitTarget::Background;
        }
        let z = if zoom.is_finite() && zoom > 1e-6 {
            zoom
        } else {
            1.0
        };
        let port_r_world = Self::PORT_HIT_RADIUS_LPX / z;
        let wire_r_world = Self::WIRE_HIT_RADIUS_LPX / z;
        let hub_r_world = Self::HUB_HIT_RADIUS_LPX / z;

        let candidate_box = WorldRect::new(
            world_pt.x - port_r_world - 8.0,
            world_pt.y - port_r_world - 8.0,
            (port_r_world + 8.0) * 2.0,
            (port_r_world + 8.0) * 2.0,
        );
        let mut candidates = self.query_visible_node_indices(candidate_box);
        if candidates.is_empty() && self.doc.nodes.len() <= 64 {
            candidates = (0..self.doc.nodes.len()).collect();
        }

        // Priority 1: Ports (closest port within screen radius wins, front-to-back tiebreak):
        let mut best_port: Option<(f64, GraphEndpoint, GraphPortSide)> = None;
        for &idx in candidates.iter().rev() {
            let node = &self.doc.nodes[idx];
            let off = self.preview_offset_for(&node.id);
            for p in node.inputs.iter().chain(node.outputs.iter()) {
                if let Some((p_world, _)) = node.port_world_pos(&p.id, off) {
                    let dist = world_pt.distance_to(p_world);
                    if dist <= port_r_world
                        && best_port.as_ref().is_none_or(|(bd, _, _)| dist < *bd)
                    {
                        best_port = Some((dist, GraphEndpoint::new(&node.id, &p.id), p.side));
                    }
                }
            }
        }
        if let Some((_, endpoint, side)) = best_port {
            return GraphHitTarget::Port { endpoint, side };
        }

        // Priority 2: Nodes (topmost front-to-back):
        for &idx in candidates.iter().rev() {
            let node = &self.doc.nodes[idx];
            if self.effective_node_rect(node).contains(world_pt) {
                return GraphHitTarget::Node {
                    node_id: node.id.clone(),
                };
            }
        }

        // Priority 3: Hyperedge hubs & Edge / Hyperedge curve segments (spatially culled!):
        let wire_box = WorldRect::new(
            world_pt.x - hub_r_world.max(wire_r_world) - 8.0,
            world_pt.y - hub_r_world.max(wire_r_world) - 8.0,
            (hub_r_world.max(wire_r_world) + 8.0) * 2.0,
            (hub_r_world.max(wire_r_world) + 8.0) * 2.0,
        );
        let mut edge_candidates = self.query_visible_edge_indices(wire_box);
        if edge_candidates.is_empty() && self.doc.edges.len() <= 64 {
            edge_candidates = (0..self.doc.edges.len()).collect();
        }
        for &ei in edge_candidates.iter().rev() {
            if let Some(Some(hub)) = self.cached_hubs.get(ei) {
                if world_pt.distance_to(hub.center) <= hub_r_world {
                    return GraphHitTarget::Edge {
                        edge_id: hub.edge_id.clone(),
                    };
                }
            }
        }
        let mut best_edge: Option<(f64, String)> = None;
        for &ei in edge_candidates.iter().rev() {
            if let Some(curves) = self.cached_curves.get(ei) {
                for curve in curves {
                    let pad_bounds = WorldRect::new(
                        curve.bounds.x - wire_r_world,
                        curve.bounds.y - wire_r_world,
                        curve.bounds.w + wire_r_world * 2.0,
                        curve.bounds.h + wire_r_world * 2.0,
                    );
                    if !pad_bounds.contains(world_pt) {
                        continue;
                    }
                    let d = curve.distance_to_point(world_pt);
                    if d <= wire_r_world && best_edge.as_ref().is_none_or(|(bd, _)| d < *bd) {
                        best_edge = Some((d, curve.edge_id.clone()));
                    }
                }
            }
        }
        if let Some((_, edge_id)) = best_edge {
            return GraphHitTarget::Edge { edge_id };
        }

        GraphHitTarget::Background
    }

    // =========================================================================
    // Multi-Node Move Transaction (`Begin -> Update* -> Commit / Cancel`)
    // =========================================================================

    pub fn begin_move_selected(&mut self, start_pointer_world: WorldPoint) -> Option<u64> {
        if self.selected_nodes.is_empty() || !start_pointer_world.is_finite() {
            return None;
        }
        self.connect_tx = None;
        self.marquee = None;
        let tx_id = self.alloc_tx_id();
        let mut initial_positions = BTreeMap::new();
        let mut targets = Vec::new();
        for id in &self.selected_nodes {
            if let Some(&idx) = self.node_index_by_id.get(id) {
                let n = &self.doc.nodes[idx];
                targets.push(id.clone());
                initial_positions.insert(id.clone(), WorldPoint::new(n.x, n.y));
            }
        }
        if targets.is_empty() {
            return None;
        }
        self.move_tx = Some(ActiveMoveTx {
            tx_id,
            expected_revision: self.doc.revision,
            start_pointer_world,
            targets,
            initial_positions,
            total_delta: WorldPoint::ZERO,
            awaiting_host: false,
        });
        Some(tx_id)
    }

    /// Updates total displacement relative to `start_pointer_world` (never adding per-frame deltas!).
    pub fn update_move(&mut self, tx_id: u64, pointer_world: WorldPoint) -> Option<WorldPoint> {
        if self.finished_tx_ids.contains(&tx_id) || !pointer_world.is_finite() {
            return None;
        }
        let moved_targets = {
            let tx = self
                .move_tx
                .as_mut()
                .filter(|t| t.tx_id == tx_id && !t.awaiting_host)?;
            tx.total_delta = WorldPoint::new(
                pointer_world.x - tx.start_pointer_world.x,
                pointer_world.y - tx.start_pointer_world.y,
            );
            tx.targets.clone()
        };
        self.update_incident_edge_routes(&moved_targets);
        self.move_tx.as_ref().map(|t| t.total_delta)
    }

    /// Finishes pointer drag and produces at most ONE `GraphMoveCommit` intent.
    /// Zero-displacement releases cancel cleanly with `ZeroDisplacement` (`0` history!).
    pub fn commit_move(&mut self, tx_id: u64) -> Result<GraphMoveCommit, GraphAbortReason> {
        if self.finished_tx_ids.contains(&tx_id) {
            return Err(GraphAbortReason::ZeroDisplacement);
        }
        let Some(mut tx) = self.move_tx.take().filter(|t| t.tx_id == tx_id) else {
            return Err(GraphAbortReason::ZeroDisplacement);
        };
        if self.doc.revision != tx.expected_revision {
            self.finished_tx_ids.insert(tx_id);
            self.update_incident_edge_routes(&tx.targets);
            return Err(GraphAbortReason::RevisionConflict {
                expected: tx.expected_revision,
                actual: self.doc.revision,
            });
        }
        if tx
            .targets
            .iter()
            .any(|id| !self.node_index_by_id.contains_key(id))
        {
            self.finished_tx_ids.insert(tx_id);
            self.rebuild_indices_and_routes();
            return Err(GraphAbortReason::TargetDeleted);
        }
        if tx.total_delta.x.abs() < 1e-6 && tx.total_delta.y.abs() < 1e-6 {
            self.finished_tx_ids.insert(tx_id);
            self.update_incident_edge_routes(&tx.targets);
            return Err(GraphAbortReason::ZeroDisplacement);
        }
        let commit = GraphMoveCommit {
            tx_id,
            expected_revision: tx.expected_revision,
            targets: tx.targets.clone(),
            initial_positions: tx
                .initial_positions
                .iter()
                .map(|(k, &v)| (k.clone(), v))
                .collect(),
            total_delta: tx.total_delta,
        };
        tx.awaiting_host = true;
        self.move_tx = Some(tx);
        Ok(commit)
    }

    /// Host accepts a committed move and supplies the updated document (`revision + 1`).
    pub fn accept_move(&mut self, tx_id: u64, updated_doc: NodeGraphDocument) -> bool {
        if self.finished_tx_ids.contains(&tx_id) {
            return false;
        }
        let matches = self.move_tx.as_ref().is_some_and(|t| t.tx_id == tx_id);
        if !matches {
            return false;
        }
        self.finished_tx_ids.insert(tx_id);
        self.move_tx = None;
        self.doc = updated_doc;
        self.rebuild_indices_and_routes();
        true
    }

    /// Cancels an active or awaiting-host move transaction (`Esc`, blur, or host reject),
    /// restoring exact pre-drag positions with zero history mutations.
    pub fn cancel_move(&mut self, reason: GraphAbortReason) -> Option<(u64, GraphAbortReason)> {
        let tx = self.move_tx.take()?;
        self.finished_tx_ids.insert(tx.tx_id);
        self.update_incident_edge_routes(&tx.targets);
        Some((tx.tx_id, reason))
    }

    /// Atomic keyboard nudge of selected nodes (`1` commit intent, `0` if empty or `(0, 0)`).
    pub fn keyboard_nudge_selected(&mut self, dx: f64, dy: f64) -> Option<GraphMoveCommit> {
        if (dx.abs() < 1e-6 && dy.abs() < 1e-6) || self.selected_nodes.is_empty() {
            return None;
        }
        let tx_id = self.begin_move_selected(WorldPoint::ZERO)?;
        let _ = self.update_move(tx_id, WorldPoint::new(dx, dy));
        self.commit_move(tx_id).ok()
    }

    // =========================================================================
    // Port Connection Transaction (`Begin -> Update/Snap -> Commit / Reject / Cancel`)
    // =========================================================================

    pub fn begin_connect(&mut self, source: GraphEndpoint) -> Option<u64> {
        let &idx = self.node_index_by_id.get(&source.node_id)?;
        let (source_world, port) =
            self.doc.nodes[idx].port_world_pos(&source.port_id, WorldPoint::ZERO)?;
        let side = port.side;
        self.move_tx = None;
        self.marquee = None;
        let tx_id = self.alloc_tx_id();
        self.connect_tx = Some(ActiveConnectPreview {
            tx_id,
            expected_revision: self.doc.revision,
            source,
            source_side: side,
            source_world,
            cursor_world: source_world,
            snapped_target: None,
            candidate_status: None,
        });
        Some(tx_id)
    }

    pub fn update_connect(&mut self, tx_id: u64, cursor_world: WorldPoint, zoom: f64) -> bool {
        if self.finished_tx_ids.contains(&tx_id) || !cursor_world.is_finite() {
            return false;
        }
        let Some(source) = self
            .connect_tx
            .as_ref()
            .filter(|c| c.tx_id == tx_id)
            .map(|c| c.source.clone())
        else {
            return false;
        };

        let z = if zoom.is_finite() && zoom > 1e-6 {
            zoom
        } else {
            1.0
        };
        let snap_r_world = Self::PORT_SNAP_RADIUS_LPX / z;

        // Find nearest port (excluding the exact starting port itself) within `snap_r_world`:
        let mut best: Option<(f64, GraphEndpoint, WorldPoint)> = None;
        for n in &self.doc.nodes {
            for p in n.inputs.iter().chain(n.outputs.iter()) {
                let ep = GraphEndpoint::new(&n.id, &p.id);
                if ep == source {
                    continue;
                }
                if let Some((pw, _)) = n.port_world_pos(&p.id, WorldPoint::ZERO) {
                    let d = cursor_world.distance_to(pw);
                    if d <= snap_r_world && best.as_ref().is_none_or(|(bd, _, _)| d < *bd) {
                        best = Some((d, ep, pw));
                    }
                }
            }
        }

        let (snapped_ep, effective_cursor, status) =
            if let Some((_, target_ep, target_world)) = best {
                let check = validate_connection(&self.doc, self.rules, &source, &target_ep);
                // Snap visually to valid ports; hover near invalid ports still evaluates rejection reason!
                let pt = if check.is_ok() {
                    target_world
                } else {
                    cursor_world
                };
                (Some(target_ep), pt, Some(check))
            } else {
                (None, cursor_world, None)
            };

        if let Some(ctx) = self.connect_tx.as_mut().filter(|c| c.tx_id == tx_id) {
            ctx.cursor_world = effective_cursor;
            ctx.snapped_target = snapped_ep;
            ctx.candidate_status = status;
            true
        } else {
            false
        }
    }

    pub fn commit_connect(&mut self, tx_id: u64) -> Result<GraphConnectCommit, GraphConnectReject> {
        if self.finished_tx_ids.contains(&tx_id) {
            return Err(GraphConnectReject::NoTargetPort);
        }
        let Some(ctx) = self.connect_tx.take().filter(|c| c.tx_id == tx_id) else {
            return Err(GraphConnectReject::NoTargetPort);
        };
        self.finished_tx_ids.insert(tx_id);
        if self.doc.revision != ctx.expected_revision {
            return Err(GraphConnectReject::RevisionConflict {
                expected: ctx.expected_revision,
                actual: self.doc.revision,
            });
        }
        let Some(target) = ctx.snapped_target else {
            return Err(GraphConnectReject::NoTargetPort);
        };
        let (from, to) = validate_connection(&self.doc, self.rules, &ctx.source, &target)?;
        Ok(GraphConnectCommit {
            tx_id,
            expected_revision: ctx.expected_revision,
            from,
            to,
        })
    }

    pub fn cancel_connect(&mut self) -> Option<u64> {
        let ctx = self.connect_tx.take()?;
        self.finished_tx_ids.insert(ctx.tx_id);
        self.keyboard_connect_candidates.clear();
        Some(ctx.tx_id)
    }

    // =========================================================================
    // Marquee Box Selection & Keyboard Navigation / Connect-To Alternative
    // =========================================================================

    pub fn begin_marquee(&mut self, start_world: WorldPoint, additive: bool) {
        if !start_world.is_finite() {
            return;
        }
        self.marquee = Some(MarqueeSelection {
            start_world,
            current_world: start_world,
            additive,
        });
    }

    pub fn update_marquee(&mut self, current_world: WorldPoint) {
        if let Some(m) = self.marquee.as_mut() {
            if current_world.is_finite() {
                m.current_world = current_world;
            }
        }
    }

    pub fn commit_marquee(&mut self) -> bool {
        let Some(m) = self.marquee.take() else {
            return false;
        };
        let box_rect = m.world_rect();
        if !m.additive {
            self.selected_nodes.clear();
        }
        self.selected_edge = None;
        for idx in self.query_visible_node_indices(box_rect) {
            let n = &self.doc.nodes[idx];
            let nr = self.effective_node_rect(n);
            if nr.x < box_rect.x + box_rect.w
                && nr.x + nr.w > box_rect.x
                && nr.y < box_rect.y + box_rect.h
                && nr.y + nr.h > box_rect.y
            {
                self.selected_nodes.insert(n.id.clone());
            }
        }
        self.focused_node = self.selected_nodes.iter().next().cloned();
        true
    }

    pub fn cancel_marquee(&mut self) -> bool {
        self.marquee.take().is_some()
    }

    pub fn has_active_interaction(&self) -> bool {
        self.connect_tx.is_some() || self.move_tx.is_some() || self.marquee.is_some()
    }

    /// Cancels whichever transient interaction (`connect`, `move`, `marquee`) is active on `Escape`/blur.
    pub fn cancel_active_interaction(
        &mut self,
        reason: GraphAbortReason,
    ) -> Option<(Option<u64>, GraphAbortReason)> {
        if let Some(tx_id) = self.cancel_connect() {
            return Some((Some(tx_id), reason));
        }
        if let Some((tx_id, r)) = self.cancel_move(reason.clone()) {
            return Some((Some(tx_id), r));
        }
        if self.cancel_marquee() {
            return Some((None, reason));
        }
        None
    }

    /// Cycles keyboard node focus forward/backward (`additive` keeps prior selection).
    pub fn cycle_keyboard_node(&mut self, forward: bool, additive: bool) -> Option<String> {
        if self.doc.nodes.is_empty() {
            return None;
        }
        let cur_idx = self
            .focused_node
            .as_deref()
            .and_then(|id| self.node_index_by_id.get(id).copied());
        let len = self.doc.nodes.len();
        let next_idx = match cur_idx {
            Some(i) => {
                if forward {
                    (i + 1) % len
                } else {
                    (i + len - 1) % len
                }
            }
            None => {
                if forward {
                    0
                } else {
                    len - 1
                }
            }
        };
        let next_id = self.doc.nodes[next_idx].id.clone();
        self.selected_edge = None;
        if !additive {
            self.selected_nodes.clear();
        }
        self.selected_nodes.insert(next_id.clone());
        self.focused_node = Some(next_id.clone());
        Some(next_id)
    }

    /// Keyboard connection alternative: starts connecting from the focused node's output port
    /// (cycling output ports when pressed again while already active on a multi-output node!)
    /// and pre-populates reachable input ports across other nodes so `ArrowDown`/`Enter` connects without a mouse!
    pub fn start_keyboard_connect(&mut self) -> Option<u64> {
        let focus_id = self
            .focused_node
            .clone()
            .or_else(|| self.selected_nodes.iter().next().cloned())?;
        let &src_idx = self.node_index_by_id.get(&focus_id)?;
        let outputs = &self.doc.nodes[src_idx].outputs;
        if outputs.is_empty() {
            return None;
        }
        let out_port_id = if let Some(active) = &self.connect_tx {
            if active.source.node_id == focus_id {
                let cur_pos = outputs
                    .iter()
                    .position(|p| p.id == active.source.port_id)
                    .unwrap_or(0);
                outputs[(cur_pos + 1) % outputs.len()].id.clone()
            } else {
                outputs[0].id.clone()
            }
        } else {
            outputs[0].id.clone()
        };
        if let Some(prev) = self.connect_tx.take() {
            self.finished_tx_ids.insert(prev.tx_id);
        }
        let src_ep = GraphEndpoint::new(focus_id.clone(), out_port_id);
        let tx_id = self.begin_connect(src_ep.clone())?;

        let mut candidates = Vec::new();
        for n in &self.doc.nodes {
            if n.id == focus_id {
                continue;
            }
            for inp in &n.inputs {
                candidates.push(GraphEndpoint::new(&n.id, &inp.id));
            }
        }
        self.keyboard_connect_candidates = candidates;
        self.keyboard_connect_idx = 0;
        self.apply_keyboard_connect_candidate(tx_id);
        Some(tx_id)
    }

    pub fn step_keyboard_connect_target(&mut self, forward: bool) -> bool {
        let Some(tx_id) = self.connect_tx.as_ref().map(|c| c.tx_id) else {
            return false;
        };
        if self.keyboard_connect_candidates.is_empty() {
            return false;
        }
        let len = self.keyboard_connect_candidates.len();
        self.keyboard_connect_idx = if forward {
            (self.keyboard_connect_idx + 1) % len
        } else {
            (self.keyboard_connect_idx + len - 1) % len
        };
        self.apply_keyboard_connect_candidate(tx_id);
        true
    }

    fn apply_keyboard_connect_candidate(&mut self, tx_id: u64) {
        let Some(target) = self
            .keyboard_connect_candidates
            .get(self.keyboard_connect_idx)
            .cloned()
        else {
            return;
        };
        let Some(target_world) = self.endpoint_world(&target) else {
            return;
        };
        let Some(source) = self.connect_tx.as_ref().map(|c| c.source.clone()) else {
            return;
        };
        let check = validate_connection(&self.doc, self.rules, &source, &target);
        if let Some(ctx) = self.connect_tx.as_mut().filter(|c| c.tx_id == tx_id) {
            ctx.cursor_world = target_world;
            ctx.snapped_target = Some(target);
            ctx.candidate_status = Some(check);
        }
    }

    /// Accessible relationship summary for screen readers and keyboard inspection.
    pub fn relationship_summary(&self) -> String {
        let hyper_count = self
            .doc
            .edges
            .iter()
            .filter(|e| matches!(e.kind, GraphEdgeKind::Hyperedge { .. }))
            .count();
        format!(
            "Rev {} · {} nodes · {} edges ({} hyper) · {} selected",
            self.doc.revision,
            self.doc.nodes.len(),
            self.doc.edges.len(),
            hyper_count,
            self.selected_nodes.len()
        )
    }

    fn alloc_tx_id(&mut self) -> u64 {
        let id = self.next_tx_id;
        self.next_tx_id += 1;
        id
    }
}

/// Host helper applying an accepted `GraphMoveCommit` to a `NodeGraphDocument` (`revision + 1`)
/// and returning the exact inverse `total_delta` for 1-step Undo.
pub fn apply_move_commit_to_document(
    doc: &mut NodeGraphDocument,
    commit: &GraphMoveCommit,
) -> Result<WorldPoint, GraphAbortReason> {
    if doc.revision != commit.expected_revision {
        return Err(GraphAbortReason::RevisionConflict {
            expected: commit.expected_revision,
            actual: doc.revision,
        });
    }
    if commit.targets.iter().any(|id| doc.node(id).is_none()) {
        return Err(GraphAbortReason::TargetDeleted);
    }
    for (id, init_pos) in &commit.initial_positions {
        if let Some(node) = doc.node_mut(id) {
            node.x = init_pos.x + commit.total_delta.x;
            node.y = init_pos.y + commit.total_delta.y;
        }
    }
    doc.revision += 1;
    Ok(WorldPoint::new(
        -commit.total_delta.x,
        -commit.total_delta.y,
    ))
}

/// Host helper applying an accepted `GraphConnectCommit` to a `NodeGraphDocument` (`revision + 1`).
pub fn apply_connect_commit_to_document(
    doc: &mut NodeGraphDocument,
    rules: GraphConnectRules,
    commit: &GraphConnectCommit,
    new_edge_id: impl Into<String>,
) -> Result<String, GraphConnectReject> {
    if doc.revision != commit.expected_revision {
        return Err(GraphConnectReject::RevisionConflict {
            expected: commit.expected_revision,
            actual: doc.revision,
        });
    }
    let (from, to) = validate_connection(doc, rules, &commit.from, &commit.to)?;
    let eid = new_edge_id.into();
    doc.edges.push(GraphEdgeSpec {
        id: eid.clone(),
        label: String::new(),
        kind: GraphEdgeKind::Binary { from, to },
    });
    doc.revision += 1;
    Ok(eid)
}

// =============================================================================
// K-043 MiniMap Pure One-Way Projection & Frozen-Drag Mapping
// =============================================================================

/// Pure world <-> minimap coordinate mapping for `K-043 KitMiniMap`.
///
/// The main viewport camera is ALWAYS the sole source of truth:
/// - Updating `MiniMapTransform` from the main graph/camera emits **0** actions.
/// - Clicking or dragging inside `KitMiniMap` maps the minimap screen point through a
///   frozen `MiniMapTransform` to a target `WorldPoint` center, computing the one-way
///   `CanvasCameraState` pan for the main viewport without feedback recursion.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MiniMapTransform {
    pub map_rect: ScreenRect,
    pub world_envelope: WorldRect,
    pub scale: f64,
    pub offset_x: f64,
    pub offset_y: f64,
    pub is_empty_scene: bool,
}

impl MiniMapTransform {
    pub fn compute(
        map_rect: ScreenRect,
        scene_bounds: Option<WorldRect>,
        viewport_world_rect: Option<WorldRect>,
        pad_px: f64,
    ) -> Self {
        let safe_map = ScreenRect::new(
            if map_rect.x.is_finite() {
                map_rect.x
            } else {
                0.0
            },
            if map_rect.y.is_finite() {
                map_rect.y
            } else {
                0.0
            },
            if map_rect.w.is_finite() && map_rect.w > 0.0 {
                map_rect.w
            } else {
                0.0
            },
            if map_rect.h.is_finite() && map_rect.h > 0.0 {
                map_rect.h
            } else {
                0.0
            },
        );
        let is_empty_scene = scene_bounds.is_none();
        let envelope = match (
            scene_bounds.filter(|r| r.is_finite()),
            viewport_world_rect.filter(|r| r.is_finite()),
        ) {
            (Some(s), Some(v)) => s.union(v),
            (Some(s), None) => s,
            (None, Some(v)) => v,
            (None, None) => WorldRect::new(-200.0, -120.0, 400.0, 240.0),
        };
        let env_w = envelope.w.max(1.0);
        let env_h = envelope.h.max(1.0);
        let pad = if pad_px.is_finite() && pad_px >= 0.0 {
            pad_px
        } else {
            8.0
        };
        let avail_w = (safe_map.w - pad * 2.0).max(1.0);
        let avail_h = (safe_map.h - pad * 2.0).max(1.0);
        let raw_scale = (avail_w / env_w).min(avail_h / env_h);
        let scale = if raw_scale.is_finite() && raw_scale > 0.0 {
            raw_scale
        } else {
            1.0
        };
        let drawn_w = env_w * scale;
        let drawn_h = env_h * scale;
        let offset_x = safe_map.x + (safe_map.w - drawn_w) * 0.5;
        let offset_y = safe_map.y + (safe_map.h - drawn_h) * 0.5;
        Self {
            map_rect: safe_map,
            world_envelope: WorldRect::new(envelope.x, envelope.y, env_w, env_h),
            scale,
            offset_x: if offset_x.is_finite() { offset_x } else { 0.0 },
            offset_y: if offset_y.is_finite() { offset_y } else { 0.0 },
            is_empty_scene,
        }
    }

    pub fn world_to_minimap(&self, world: WorldPoint) -> ScreenPoint {
        ScreenPoint::new(
            self.offset_x + (world.x - self.world_envelope.x) * self.scale,
            self.offset_y + (world.y - self.world_envelope.y) * self.scale,
        )
    }

    pub fn world_rect_to_minimap(&self, rect: WorldRect) -> ScreenRect {
        let tl = self.world_to_minimap(WorldPoint::new(rect.x, rect.y));
        ScreenRect::new(
            tl.x,
            tl.y,
            (rect.w * self.scale).max(2.0),
            (rect.h * self.scale).max(2.0),
        )
    }

    pub fn minimap_to_world(&self, pt: ScreenPoint) -> WorldPoint {
        WorldPoint::new(
            self.world_envelope.x + (pt.x - self.offset_x) / self.scale,
            self.world_envelope.y + (pt.y - self.offset_y) / self.scale,
        )
    }
}

/// Computes the world-space visible rectangle currently shown by the main viewport.
pub fn main_viewport_world_rect(
    main_view: ScreenRect,
    camera: CanvasCameraState,
) -> Option<WorldRect> {
    if !main_view.has_positive_area() {
        return None;
    }
    let reb = RebasedCanvasCamera::new(main_view, camera);
    let tl = reb.world_at(ScreenPoint::new(main_view.x, main_view.y));
    let br = reb.world_at(ScreenPoint::new(
        main_view.x + main_view.w,
        main_view.y + main_view.h,
    ));
    let r = WorldRect::new(
        tl.x.min(br.x),
        tl.y.min(br.y),
        (br.x - tl.x).abs(),
        (br.y - tl.y).abs(),
    );
    r.is_finite().then_some(r)
}

/// Computes the target `CanvasCameraState` that centers `target_world_center` inside `main_view`
/// while preserving `current_camera.zoom`.
pub fn camera_centering_world_point(
    main_view: ScreenRect,
    current_camera: CanvasCameraState,
    target_world_center: WorldPoint,
    min_zoom: f64,
    max_zoom: f64,
) -> CanvasCameraState {
    let cur = current_camera.sanitized(min_zoom, max_zoom);
    if !main_view.has_positive_area() || !target_world_center.is_finite() {
        return cur;
    }
    let pan_x = main_view.w * 0.5 - target_world_center.x * cur.zoom;
    let pan_y = main_view.h * 0.5 - target_world_center.y * cur.zoom;
    CanvasCameraState::new(pan_x, pan_y, cur.zoom).sanitized(min_zoom, max_zoom)
}

/// Deterministic C2 sample graph document featuring nested clusters, typed ports,
/// a multi-branch hyperedge (`he-broadcast` connecting `1` source -> `2` targets with zero extra nodes!),
/// duplicate node titles with distinct IDs, and CJK/Latin labels.
pub fn sample_c2_node_graph_document(origin: WorldPoint) -> NodeGraphDocument {
    let ox = origin.x;
    let oy = origin.y;
    let groups = vec![
        ViewportGroupItem::new(
            "grp-stream",
            "Streaming Feature DAG",
            WorldRect::new(ox - 300.0, oy - 160.0, 660.0, 336.0),
        ),
        ViewportGroupItem::new(
            "grp-transform",
            "Operator Fusion Stage",
            WorldRect::new(ox - 54.0, oy - 126.0, 220.0, 280.0),
        ),
    ];

    let n1 = GraphNodeSpec::new(
        "n-source",
        "KafkaSource",
        "Partitioned UTF-8 event stream",
        ox - 280.0,
        oy - 96.0,
        178.0,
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

    let n2 = GraphNodeSpec::new(
        "n-config",
        "Threshold Config",
        "Fixed-point window watermark",
        ox - 280.0,
        oy + 42.0,
        178.0,
    )
    .with_badge("CFG")
    .with_ports(
        vec![],
        vec![GraphPortSpec::output("limit", "limit (f64)", "f64")],
    );

    let n3 = GraphNodeSpec::new(
        "n-norm",
        "Feature Normalize",
        "Online z-score standardization",
        ox - 36.0,
        oy - 102.0,
        184.0,
    )
    .with_badge("OP")
    .with_ports(
        vec![
            GraphPortSpec::input("in_rows", "rows (Row)", "row"),
            GraphPortSpec::input("in_scale", "scale (f64)", "f64"),
        ],
        vec![GraphPortSpec::output("norm_out", "vec (Tensor)", "tensor")],
    );

    let n4 = GraphNodeSpec::new(
        "n-audit",
        "AnomalyGate",
        "Outlier guard & drift alerts",
        ox - 36.0,
        oy + 38.0,
        184.0,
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

    let n5 = GraphNodeSpec::new(
        "n-sink",
        "FeatureSink",
        "Parquet snapshot & index writer",
        ox + 194.0,
        oy - 32.0,
        152.0,
    )
    .with_badge("SINK")
    .with_tone(ViewportNodeTone::Success)
    .with_ports(
        vec![
            GraphPortSpec::input("features", "vec (Tensor)", "tensor"),
            GraphPortSpec::input("audit_rows", "alerts (Row)", "row"),
        ],
        vec![GraphPortSpec::output("feedback", "ack (Row)", "row")],
    );

    // Includes 1 hyperedge (`he-events-fanout`: `n-source.events` -> `{n-norm.in_rows, n-audit.in_rows}`)
    // plus 3 binary edges:
    let edges = vec![
        GraphEdgeSpec::hyperedge(
            "he-events-fanout",
            "fanout",
            vec![GraphEndpoint::new("n-source", "events")],
            vec![
                GraphEndpoint::new("n-norm", "in_rows"),
                GraphEndpoint::new("n-audit", "in_rows"),
            ],
        ),
        GraphEdgeSpec::binary("e-cfg-audit", "n-config", "limit", "n-audit", "threshold"),
        GraphEdgeSpec::binary("e-norm-sink", "n-norm", "norm_out", "n-sink", "features"),
        GraphEdgeSpec::binary(
            "e-audit-sink",
            "n-audit",
            "alert_out",
            "n-sink",
            "audit_rows",
        ),
    ];

    NodeGraphDocument {
        revision: 1,
        groups,
        nodes: vec![n1, n2, n3, n4, n5],
        edges,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::graph::{DEFAULT_MAX_VIEWPORT_ZOOM, DEFAULT_MIN_VIEWPORT_ZOOM};

    #[test]
    fn three_nodes_hundred_moves_emit_one_history_entry_and_aborts_emit_zero() {
        let mut host_doc = sample_c2_node_graph_document(WorldPoint::ZERO);
        let mut history: Vec<GraphMoveCommit> = Vec::new();
        let mut state = NodeGraphState::default();
        state.set_document(host_doc.clone());

        // Select 3 nodes and move 100 times -> strictly 1 commit & 1 history entry!
        state.set_selected_nodes([
            "n-source".to_owned(),
            "n-norm".to_owned(),
            "n-sink".to_owned(),
        ]);
        let orig_source = (
            host_doc.node("n-source").unwrap().x,
            host_doc.node("n-source").unwrap().y,
        );
        let tx = state
            .begin_move_selected(WorldPoint::new(10.0, 20.0))
            .expect("begin move");
        for step in 1..=100 {
            let delta = state
                .update_move(
                    tx,
                    WorldPoint::new(10.0 + step as f64 * 1.5, 20.0 - step as f64 * 0.75),
                )
                .expect("update move");
            assert!((delta.x - step as f64 * 1.5).abs() < 1e-9);
            // Host document MUST remain unmutated during preview!
            assert_eq!(
                (
                    host_doc.node("n-source").unwrap().x,
                    host_doc.node("n-source").unwrap().y
                ),
                orig_source
            );
        }
        let commit = state.commit_move(tx).expect("single commit");
        assert_eq!(commit.targets.len(), 3);
        assert_eq!(commit.total_delta, WorldPoint::new(150.0, -75.0));
        let inverse = apply_move_commit_to_document(&mut host_doc, &commit).expect("host apply");
        assert_eq!(inverse, WorldPoint::new(-150.0, 75.0));
        history.push(commit);
        assert!(state.accept_move(tx, host_doc.clone()));
        assert_eq!(history.len(), 1);
        assert_eq!(host_doc.revision, 2);
        // Duplicate release on same tx_id writes 0 history:
        assert!(state.commit_move(tx).is_err());
        assert_eq!(history.len(), 1);

        // Abort Case 1: Escape mid-drag -> 0 history!
        let tx_esc = state
            .begin_move_selected(WorldPoint::new(0.0, 0.0))
            .unwrap();
        state.update_move(tx_esc, WorldPoint::new(40.0, 30.0));
        assert_eq!(
            state.cancel_move(GraphAbortReason::Escape),
            Some((tx_esc, GraphAbortReason::Escape))
        );
        assert!(state.commit_move(tx_esc).is_err());
        assert_eq!(history.len(), 1);

        // Abort Case 2: Focus lost mid-drag -> 0 history!
        let tx_blur = state
            .begin_move_selected(WorldPoint::new(0.0, 0.0))
            .unwrap();
        state.update_move(tx_blur, WorldPoint::new(25.0, 15.0));
        assert_eq!(
            state.cancel_move(GraphAbortReason::FocusLost),
            Some((tx_blur, GraphAbortReason::FocusLost))
        );
        assert_eq!(history.len(), 1);

        // Abort Case 3: External revision conflict mid-drag -> 0 history!
        let tx_rev = state
            .begin_move_selected(WorldPoint::new(0.0, 0.0))
            .unwrap();
        state.update_move(tx_rev, WorldPoint::new(50.0, 50.0));
        let mut external_doc = host_doc.clone();
        external_doc.revision = 99;
        let abort = state.set_document(external_doc.clone());
        assert_eq!(
            abort,
            Some((
                tx_rev,
                GraphAbortReason::RevisionConflict {
                    expected: 2,
                    actual: 99,
                }
            ))
        );
        assert_eq!(history.len(), 1);

        // Abort Case 4: Target deleted mid-drag -> 0 history!
        let tx_del = state
            .begin_move_selected(WorldPoint::new(0.0, 0.0))
            .unwrap();
        state.update_move(tx_del, WorldPoint::new(12.0, 12.0));
        let mut deleted_doc = external_doc.clone();
        deleted_doc.nodes.retain(|n| n.id != "n-sink");
        assert_eq!(
            state.set_document(deleted_doc),
            Some((tx_del, GraphAbortReason::TargetDeleted))
        );
        assert_eq!(history.len(), 1);

        // Abort Case 5: Host rejection after commit -> restores preview to committed doc, 0 history!
        state.set_selected_nodes(["n-source".to_owned()]);
        let tx_rej = state
            .begin_move_selected(WorldPoint::new(0.0, 0.0))
            .unwrap();
        state.update_move(tx_rej, WorldPoint::new(88.0, 44.0));
        let _pending = state.commit_move(tx_rej).unwrap();
        assert_eq!(
            state.cancel_move(GraphAbortReason::HostRejected("locked".to_owned())),
            Some((tx_rej, GraphAbortReason::HostRejected("locked".to_owned())))
        );
        assert_eq!(state.preview_offset_for("n-source"), WorldPoint::ZERO);
        assert_eq!(history.len(), 1);
    }

    #[test]
    fn explicit_hit_priority_hyperedge_single_id_and_connection_rejections_hold() {
        let doc = sample_c2_node_graph_document(WorldPoint::ZERO);
        let node_count_before = doc.nodes.len();
        let mut state = NodeGraphState::default();
        state.set_document(doc.clone());

        // 1. Port sits right on the edge of `n-source` card: Port priority MUST beat Node card!
        let src_node = state.document().node("n-source").unwrap();
        let (port_pt, _) = src_node
            .port_world_pos("metrics", WorldPoint::ZERO)
            .unwrap();
        // Move 3px *inside* the node card body from the port center: Port still wins!
        let inside_near_port = WorldPoint::new(port_pt.x - 3.0, port_pt.y);
        assert!(src_node.rect().contains(inside_near_port));
        assert_eq!(
            state.hit_test(inside_near_port, 1.0),
            GraphHitTarget::Port {
                endpoint: GraphEndpoint::new("n-source", "metrics"),
                side: GraphPortSide::Output,
            }
        );

        // 2. Interior of `n-source` away from ports hits `Node`:
        assert_eq!(
            state.hit_test(src_node.rect().center(), 1.0),
            GraphHitTarget::Node {
                node_id: "n-source".to_owned(),
            }
        );

        // 3. Hyperedge `he-events-fanout` projects 3 branch curves + 1 hub, all hitting `"he-events-fanout"`
        //    with ZERO extra nodes added to `doc.nodes`!
        assert_eq!(state.document().nodes.len(), node_count_before);
        let hub = state.cached_hyper_hub(0).expect("hyperedge hub");
        assert_eq!(
            state.hit_test(hub.center, 1.0),
            GraphHitTarget::Edge {
                edge_id: "he-events-fanout".to_owned(),
            }
        );
        let curves = state.cached_edge_curves(0);
        assert_eq!(curves.len(), 3);
        for branch in curves {
            // Probe near the hub-side interior of each branch (away from the terminal node port):
            let probe = if branch.points[0].distance_to(hub.center) < 1.0 {
                branch.points[4]
            } else {
                branch.points[8]
            };
            assert_eq!(
                state.hit_test(probe, 1.0),
                GraphHitTarget::Edge {
                    edge_id: "he-events-fanout".to_owned(),
                }
            );
        }

        // 4. Connection rejections: SelfLoop, TypeMismatch, DuplicateEdge, CycleDetected, and valid connect!
        assert_eq!(
            validate_connection(
                state.document(),
                state.rules,
                &GraphEndpoint::new("n-norm", "norm_out"),
                &GraphEndpoint::new("n-norm", "in_rows"),
            ),
            Err(GraphConnectReject::SelfLoop)
        );
        assert_eq!(
            validate_connection(
                state.document(),
                state.rules,
                &GraphEndpoint::new("n-source", "metrics"), // f64
                &GraphEndpoint::new("n-sink", "features"),  // tensor
            ),
            Err(GraphConnectReject::TypeMismatch {
                expected: "tensor".to_owned(),
                found: "f64".to_owned(),
            })
        );
        assert_eq!(
            validate_connection(
                state.document(),
                state.rules,
                &GraphEndpoint::new("n-norm", "norm_out"),
                &GraphEndpoint::new("n-sink", "features"),
            ),
            Err(GraphConnectReject::DuplicateEdge)
        );
        // `n-sink.feedback (row)` -> `n-norm.in_rows (row)` creates cycle `n-norm -> n-sink -> n-norm`!
        assert_eq!(
            validate_connection(
                state.document(),
                state.rules,
                &GraphEndpoint::new("n-sink", "feedback"),
                &GraphEndpoint::new("n-norm", "in_rows"),
            ),
            Err(GraphConnectReject::CycleDetected)
        );
        // Valid connection: `n-source.metrics (f64)` -> `n-norm.in_scale (f64)`!
        assert!(validate_connection(
            state.document(),
            state.rules,
            &GraphEndpoint::new("n-source", "metrics"),
            &GraphEndpoint::new("n-norm", "in_scale"),
        )
        .is_ok());
    }

    #[test]
    fn minimap_transform_handles_far_1e9_empty_graph_and_one_way_centering_without_drift() {
        let main_view = ScreenRect::new(100.0, 80.0, 800.0, 500.0);
        let map_rect = ScreenRect::new(720.0, 440.0, 160.0, 110.0);
        let far = WorldPoint::new(1_000_000_000.0, -500_000_000.0);
        let doc = sample_c2_node_graph_document(far);
        let cam = CanvasCameraState::new(400.0 - far.x * 1.0, 250.0 - far.y * 1.0, 1.0);
        let vp_world = main_viewport_world_rect(main_view, cam);
        let tf = MiniMapTransform::compute(map_rect, doc.world_bounds(), vp_world, 8.0);
        assert!(!tf.is_empty_scene);

        // Clicking minimap point and computing one-way camera centers exact world point:
        let click_pt = ScreenPoint::new(map_rect.x + 42.0, map_rect.y + 33.0);
        let target_world = tf.minimap_to_world(click_pt);
        let next_cam = camera_centering_world_point(
            main_view,
            cam,
            target_world,
            DEFAULT_MIN_VIEWPORT_ZOOM,
            DEFAULT_MAX_VIEWPORT_ZOOM,
        );
        let next_reb = RebasedCanvasCamera::new(main_view, next_cam);
        let actual_center = next_reb.world_at(main_view.center());
        assert!(actual_center.distance_to(target_world) < 1e-5);

        // Empty graph minimap remains 100% finite!
        let tf_empty = MiniMapTransform::compute(map_rect, None, None, 8.0);
        assert!(tf_empty.is_empty_scene);
        assert!(tf_empty.minimap_to_world(map_rect.center()).is_finite());

        // Oversized 10^9-spanning edge indexes in O(1) without iterating 10^12 cells:
        let mut far_span_doc = sample_c2_node_graph_document(WorldPoint::ZERO);
        far_span_doc.nodes[4].x = 1_000_000_000.0;
        far_span_doc.nodes[4].y = -500_000_000.0;
        let mut far_state = NodeGraphState::default();
        far_state.set_document(far_span_doc);
        assert!(!far_state
            .query_visible_edge_indices(WorldRect::new(-500.0, -500.0, 1000.0, 1000.0))
            .is_empty());
    }
}
