//! Standalone Graph Studio external consumer (`C4`,
//! `required-features = ["forms", "feedback", "workbench", "graph", "inspector", "rich-text"]`).
//!
//! Exercises:
//! 1. Deterministic host-owned `GraphStudioWorkspace` with ordinary binary edges, 3-target
//!    hyperedge (`he-events-fanout`, `0` synthetic nodes), duplicate node names
//!    (`"Feature Normalize"` on `n-norm` and `n-norm-b`), long operator title
//!    (`"Distributed Streaming Window Anomaly Drift Interceptor · StreamingWindowAnomalyGate"`), and `CycleDetected`
//!    rejection (`n-sink.feedback -> n-norm.in_rows`, `0` history written).
//! 2. Full workflow `"locate -> multi-select -> drag -> connect -> rename -> batch edit ->
//!    step-by-step undo"` via BOTH mouse+keyboard and 100% pure keyboard, proving byte-for-byte
//!    canonical serialization equality (`parity=true`), valid selection IDs (`sel_valid=true`),
//!    zero synthetic nodes (`nodes=6`), and `Echoes: 0`.
//! 3. Real-clock 5-round Release Metal benchmarks (`KIT_BENCH_GRAPH=1k` for `1,000 / 3,000` and
//!    `KIT_BENCH_GRAPH=10k` for `10,000 / 30,000` full-graph overview + zoomed local view),
//!    separately timing viewport frustum query, hit-testing, path rebuild, and GPU draw pass.
pub use makepad_kit::makepad_widgets;
use makepad_kit::prelude::*;
use std::time::Instant;

kit_app_main!(App);

script_mod! {
    use mod.prelude.widgets.*
    use mod.kit.*

    startup() do #(App::script_component(vm)){
        ui: Root{
            main_window := Window{
                window.title: "Makepad Kit — Graph Studio (v0.4 C4)"
                window.inner_size: vec2(1220, 790)
                pass.clear_color: mod.kit.palette.surface
                body +: {
                    padding: 14
                    flow: Down
                    spacing: 8
                    clip_x: false
                    clip_y: false

                    // Top Chrome Row
                    View{
                        width: Fill height: Fit flow: Right align: Align{ y: 0.5 } spacing: 8
                        clip_x: false clip_y: false
                        KitLabelTitle{ text: "Graph Studio · Host-Owned DAG" }
                        gs_undo_badge := KitBadgeSecondary{ text: "Undo: 0" }
                        gs_parity_badge := KitBadgeOutline{ text: "Roundtrip: MATCH" }
                        View{ width: Fill height: 1 }
                        gs_rev_pill := KitLabelCaption{ text: "Rev: 1 · Nodes: 6 · Edges: 5" }
                        toggle_theme := KitButtonOutline{
                            height: 28 draw_bg.border_radius: 8.0 text: "Toggle theme"
                        }
                    }

                    // Main 3-Column Studio Surface:
                    // Left: Searchable Node List + MiniMap | Center: Controls + NodeGraph + Markdown | Right: InlineRename + InspectorPanel
                    View{
                        width: Fill height: Fill flow: Right spacing: 10
                        clip_x: false clip_y: false

                        // Left Column: SearchInput (first studio NavStop!) + Node Buttons + MiniMap
                        View{
                            width: 204 height: Fill flow: Down spacing: 6
                            clip_x: false clip_y: false
                            gs_search := KitSearchInput{
                                width: Fill
                                a11y_name: "Search studio nodes"
                                empty_text: "Search nodes (Normalize)..."
                            }
                            gs_node_0 := KitButtonOutline{
                                width: Fill height: 28 draw_bg.border_radius: 8.0 text: "Node 0"
                            }
                            gs_node_1 := KitButtonOutline{
                                width: Fill height: 28 draw_bg.border_radius: 8.0 text: "Node 1"
                            }
                            gs_node_2 := KitButtonOutline{
                                width: Fill height: 28 draw_bg.border_radius: 8.0 text: "Node 2"
                            }
                            gs_node_3 := KitButtonOutline{
                                width: Fill height: 28 draw_bg.border_radius: 8.0 text: "Node 3"
                            }
                            gs_node_4 := KitButtonOutline{
                                width: Fill height: 28 draw_bg.border_radius: 8.0 text: "Node 4"
                            }
                            gs_node_5 := KitButtonOutline{
                                width: Fill height: 28 draw_bg.border_radius: 8.0 text: "Node 5"
                            }
                            View{ width: Fill height: Fill }
                            gs_minimap := KitMiniMap{
                                width: Fill
                                height: 124
                                a11y_name: "Graph Studio overview minimap"
                            }
                        }

                        // Center Column: GraphControls + Toolbar + NodeGraph Canvas + MarkdownView
                        View{
                            width: Fill height: Fill flow: Down spacing: 8
                            clip_x: false clip_y: false

                            View{
                                width: Fill height: Fit flow: Right align: Align{ y: 0.5 } spacing: 8
                                clip_x: false clip_y: false
                                gs_controls := KitGraphControls{
                                    listen_shortcuts: false
                                    a11y_name: "Graph Studio viewport controls"
                                }
                                gs_additive_sw := KitSwitchSm{
                                    text: "Multi-Select"
                                    checked: false
                                }
                                View{ width: Fill height: 1 }
                                gs_undo_btn := KitButtonOutline{
                                    height: 28 draw_bg.border_radius: 8.0 text: "Undo"
                                }
                                gs_redo_btn := KitButtonOutline{
                                    height: 28 draw_bg.border_radius: 8.0 text: "Redo"
                                }
                                gs_reset_btn := KitButtonGhost{
                                    height: 28 draw_bg.border_radius: 8.0 text: "Reset Studio"
                                }
                            }

                            gs_graph := KitNodeGraph{
                                width: Fill
                                height: 344
                                fit_padding: 28.0
                                a11y_name: "Graph Studio main DAG canvas"
                            }

                            gs_markdown := KitMarkdownView{
                                width: Fill
                                a11y_name: "Selected operator documentation"
                            }
                        }

                        // Right Column: InlineRename + InspectorPanel (`KitPropertyGrid`)
                        View{
                            width: 324 height: Fill flow: Down spacing: 8
                            clip_x: false clip_y: false
                            View{
                                width: Fill height: Fit flow: Right align: Align{ y: 0.5 } spacing: 6
                                clip_x: false clip_y: false
                                gs_rename := KitInlineRename{
                                    width: Fill
                                    target_id: "n-norm"
                                    text: "Feature Normalize"
                                    a11y_name: "Rename selected graph node"
                                }
                                gs_rename_btn := KitButtonOutline{
                                    height: 28 draw_bg.border_radius: 8.0 text: "Rename"
                                }
                            }
                            gs_inspector := KitInspectorPanel{
                                width: Fill
                                a11y_name: "Selected node property inspector"
                            }
                        }
                    }

                    gs_verify_status := KitLabelCaption{
                        width: Fill
                        text: "Verify: rev=1 undo=0 redo=0 nodes=6 edges=5 sel=[] sel_valid=true parity=true par=none last_reject=none"
                    }
                    coords_status := KitLabelCaption{
                        width: Fill
                        text: "Coords: pending"
                    }
                    echo_status := KitLabelCaption{
                        width: Fill
                        text: "Echoes: 0"
                    }

                    host := KitHost{}
                }
            }
        }
    }
}

const BENCH_FRAMES_PER_ROUND: usize = 60;

#[derive(Clone, Copy, PartialEq, Eq)]
enum GraphBenchMode {
    None,
    Dag1k,
    Dag10k,
}

#[derive(Default)]
struct PhaseSamples {
    frame_rounds: [Vec<f64>; 5],
    draw_rounds: [Vec<f64>; 5],
    frustum_us: Vec<f64>,
    hit_us: Vec<f64>,
    path_us: Vec<f64>,
    last_stats: VisibleGraphStats,
    max_visible_nodes: usize,
    max_visible_edges: usize,
    max_drawn_edges: usize,
    max_drawn_labels: usize,
}

impl PhaseSamples {
    fn record_stats(&mut self, st: VisibleGraphStats) {
        self.last_stats = st;
        self.max_visible_nodes = self.max_visible_nodes.max(st.visible_nodes);
        self.max_visible_edges = self.max_visible_edges.max(st.visible_edges);
        self.max_drawn_edges = self.max_drawn_edges.max(st.drawn_edges);
        self.max_drawn_labels = self.max_drawn_labels.max(st.drawn_labels);
    }
}

struct GraphBenchRunner {
    mode: GraphBenchMode,
    phase: usize,
    step_in_phase: usize,
    next_frame: NextFrame,
    last_tick: Option<Instant>,
    last_draw_ms: f64,
    active_tx: Option<u64>,
    drag_targets: [String; 3],
    primary_samples: PhaseSamples,
    local_samples: PhaseSamples,
}

impl Default for GraphBenchRunner {
    fn default() -> Self {
        Self {
            mode: GraphBenchMode::None,
            phase: 0,
            step_in_phase: 0,
            next_frame: NextFrame::default(),
            last_tick: None,
            last_draw_ms: 0.0,
            active_tx: None,
            drag_targets: [
                "bn-120".to_owned(),
                "bn-121".to_owned(),
                "bn-152".to_owned(),
            ],
            primary_samples: PhaseSamples::default(),
            local_samples: PhaseSamples::default(),
        }
    }
}

#[derive(Script, ScriptHook)]
pub struct App {
    #[live]
    ui: WidgetRef,
    #[rust]
    seeded: bool,
    #[rust]
    ws: GraphStudioWorkspace,
    #[rust]
    initial_serialized: String,
    #[rust]
    visible_row_ids: Vec<String>,
    #[rust]
    additive_select: bool,
    #[rust]
    applying_programmatic: bool,
    #[rust]
    echoes: usize,
    #[rust]
    last_reject: String,
    #[rust]
    last_coords_text: String,
    #[rust]
    bench: GraphBenchRunner,
}

fn truncate_halfwidth(text: &str, max_units: usize) -> String {
    let mut used = 0usize;
    let mut out = String::new();
    for ch in text.chars() {
        let w = if ch as u32 > 0x7f { 2 } else { 1 };
        if used + w > max_units {
            out.push('…');
            return out;
        }
        used += w;
        out.push(ch);
    }
    out
}

impl App {
    fn node_btn_ids() -> [&'static [LiveId]; 6] {
        [
            ids!(gs_node_0),
            ids!(gs_node_1),
            ids!(gs_node_2),
            ids!(gs_node_3),
            ids!(gs_node_4),
            ids!(gs_node_5),
        ]
    }

    fn detect_bench_mode() -> GraphBenchMode {
        match std::env::var("KIT_BENCH_GRAPH").ok().as_deref() {
            Some("1k") | Some("1000") => GraphBenchMode::Dag1k,
            Some("10k") | Some("10000") => GraphBenchMode::Dag10k,
            _ => GraphBenchMode::None,
        }
    }

    fn init_studio(&mut self, cx: &mut Cx) {
        self.bench.mode = Self::detect_bench_mode();
        if self.bench.mode != GraphBenchMode::None {
            self.init_benchmark(cx);
            return;
        }

        self.ws = GraphStudioWorkspace::new_c4_seed();
        self.initial_serialized = self.ws.canonical_serialize();
        self.additive_select = false;
        self.last_reject = "none".to_owned();

        self.applying_programmatic = true;
        self.ui
            .kit_switch(cx, ids!(gs_additive_sw))
            .set_checked(cx, false);
        self.ui
            .kit_search_input(cx, ids!(gs_search))
            .set_text(cx, "");
        self.ui
            .kit_inspector_panel(cx, ids!(gs_inspector))
            .set_descriptors(cx, self.ws.descriptors().to_vec());
        let ng = self.ui.kit_node_graph(cx, ids!(gs_graph));
        ng.set_additive_mode(false);
        let _ = ng.set_document(cx, self.ws.document().clone());
        ng.set_default_camera(CanvasCameraState::new(260.0, 198.0, 0.74));
        ng.set_camera(cx, CanvasCameraState::new(260.0, 198.0, 0.74));
        self.applying_programmatic = false;
        self.sync_all(cx, true);
    }

    fn init_benchmark(&mut self, cx: &mut Cx) {
        let (n_nodes, n_edges, targets) = match self.bench.mode {
            GraphBenchMode::Dag1k => (
                1_000,
                3_000,
                [
                    "bn-120".to_owned(),
                    "bn-121".to_owned(),
                    "bn-152".to_owned(),
                ],
            ),
            GraphBenchMode::Dag10k => (
                10_000,
                30_000,
                [
                    "bn-2050".to_owned(),
                    "bn-2051".to_owned(),
                    "bn-2150".to_owned(),
                ],
            ),
            GraphBenchMode::None => return,
        };
        self.bench.drag_targets = targets.clone();
        let doc = generate_benchmark_dag(n_nodes, n_edges);
        self.applying_programmatic = true;
        let ng = self.ui.kit_node_graph(cx, ids!(gs_graph));
        let _ = ng.set_document(cx, doc);
        if self.bench.mode == GraphBenchMode::Dag10k {
            ng.set_zoom_bounds(cx, 0.015, 4.0);
        } else {
            ng.set_zoom_bounds(cx, 0.10, 4.0);
        }
        ng.set_selected_nodes(cx, targets);
        let _ = ng.execute_viewport_command(cx, ViewportCommand::FitAll);
        self.ui
            .kit_mini_map(cx, ids!(gs_minimap))
            .sync_from_node_graph(cx, &ng);
        self.ui
            .kit_graph_controls(cx, ids!(gs_controls))
            .sync_from_node_graph(cx, &ng);
        self.applying_programmatic = false;

        self.bench.phase = 0;
        self.bench.step_in_phase = 0;
        self.bench.last_tick = None;
        self.bench.next_frame = cx.new_next_frame();
    }

    fn percentile(samples: &[f64], q: f64) -> f64 {
        if samples.is_empty() {
            return 0.0;
        }
        let mut sorted = samples.to_vec();
        sorted.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        let idx = (((sorted.len() - 1) as f64) * q.clamp(0.0, 1.0)).round() as usize;
        sorted[idx.min(sorted.len() - 1)]
    }

    fn measure_micro_and_drive_frame(
        &mut self,
        cx: &mut Cx,
        zoom_target: f64,
        phase_is_local: bool,
    ) {
        let ng = self.ui.kit_node_graph(cx, ids!(gs_graph));
        let mm = self.ui.kit_mini_map(cx, ids!(gs_minimap));

        // 1. Zoom/pan camera around full-DAG center (`10k` overview) or dragged target center:
        let view = ng.live_screen_rect(cx);
        let target_world = ng
            .with_state(|st| {
                st.document()
                    .node(&self.bench.drag_targets[0])
                    .map(|n| n.rect().center())
            })
            .flatten()
            .unwrap_or(WorldPoint::new(1800.0, 1200.0));
        let anchor_world = if !phase_is_local && self.bench.mode == GraphBenchMode::Dag10k {
            ng.with_state(|st| st.scene_bounds().map(|b| b.center()))
                .flatten()
                .unwrap_or(target_world)
        } else {
            target_world
        };
        let next_cam = camera_centering_world_point(
            view,
            CanvasCameraState::new(0.0, 0.0, zoom_target),
            anchor_world,
            0.015,
            4.0,
        );
        ng.set_camera(cx, next_cam);
        mm.sync_viewport_only_from_node_graph(cx, &ng);

        // 2. Measure viewport frustum spatial query (`FrustumQuery_us`):
        let cam = RebasedCanvasCamera::new(view, ng.camera_state());
        let tl = cam.world_at(ScreenPoint::new(view.x, view.y));
        let br = cam.world_at(ScreenPoint::new(view.x + view.w, view.y + view.h));
        let frustum = WorldRect::new(
            tl.x.min(br.x) - 32.0,
            tl.y.min(br.y) - 32.0,
            (br.x - tl.x).abs() + 64.0,
            (br.y - tl.y).abs() + 64.0,
        );
        let t_q = Instant::now();
        let _ = ng.with_state(|st| {
            let vn = st.query_visible_node_indices(frustum);
            let ve = st.query_visible_edge_indices(frustum);
            std::hint::black_box((vn.len(), ve.len()))
        });
        let frustum_us = t_q.elapsed().as_secs_f64() * 1_000_000.0;

        // 3. Measure hit-testing (`HitTest_us`):
        let t_h = Instant::now();
        let _ = ng.with_state(|st| {
            let h1 = st.hit_test(anchor_world, zoom_target);
            let h2 = st.hit_test(
                WorldPoint::new(anchor_world.x + 96.0, anchor_world.y + 40.0),
                zoom_target,
            );
            std::hint::black_box((h1, h2))
        });
        let hit_us = t_h.elapsed().as_secs_f64() * 1_000_000.0;

        // 4. Measure 3-node drag + incident edge path rebuild (`PathRebuild_us`):
        let f_in_round = self.bench.step_in_phase % BENCH_FRAMES_PER_ROUND;
        let t_p = Instant::now();
        if f_in_round == 0 {
            if let Some(old_tx) = self.bench.active_tx.take() {
                let _ = ng.with_state_mut(cx, |st| st.cancel_move(GraphAbortReason::Escape));
                let _ = old_tx;
            }
            self.bench.active_tx = ng
                .with_state_mut(cx, |st| st.begin_move_selected(WorldPoint::ZERO))
                .flatten();
        }
        if let Some(tx_id) = self.bench.active_tx {
            let dx = ((f_in_round as f64) * 2.5).sin() * 48.0;
            let dy = ((f_in_round as f64) * 1.7).cos() * 32.0;
            let _ = ng.with_state_mut(cx, |st| st.update_move(tx_id, WorldPoint::new(dx, dy)));
            if f_in_round + 1 == BENCH_FRAMES_PER_ROUND {
                let _ = ng.with_state_mut(cx, |st| st.cancel_move(GraphAbortReason::Escape));
                self.bench.active_tx = None;
            }
        }
        let path_us = t_p.elapsed().as_secs_f64() * 1_000_000.0;

        let stats = ng.last_render_stats();
        let target_samples = if phase_is_local {
            &mut self.bench.local_samples
        } else {
            &mut self.bench.primary_samples
        };
        target_samples.frustum_us.push(frustum_us);
        target_samples.hit_us.push(hit_us);
        target_samples.path_us.push(path_us);
        target_samples.record_stats(stats);
    }

    fn print_phase_report(label: &str, samples: &PhaseSamples) {
        for r in 0..5 {
            let fr = &samples.frame_rounds[r];
            let dr = &samples.draw_rounds[r];
            println!(
                "{label} Round {}: frames={} Frame_P50={:.3}ms Frame_P95={:.3}ms Frame_P99={:.3}ms Frame_Max={:.3}ms DrawPass_P50={:.3}ms DrawPass_P95={:.3}ms DrawPass_P99={:.3}ms DrawPass_Max={:.3}ms",
                r + 1,
                fr.len(),
                Self::percentile(fr, 0.50),
                Self::percentile(fr, 0.95),
                Self::percentile(fr, 0.99),
                Self::percentile(fr, 1.00),
                Self::percentile(dr, 0.50),
                Self::percentile(dr, 0.95),
                Self::percentile(dr, 0.99),
                Self::percentile(dr, 1.00),
            );
        }
        let all_frames: Vec<f64> = samples
            .frame_rounds
            .iter()
            .flat_map(|v| v.iter().copied())
            .collect();
        let all_draws: Vec<f64> = samples
            .draw_rounds
            .iter()
            .flat_map(|v| v.iter().copied())
            .collect();
        println!(
            "{label} Summary (300 frames): Frame_P50={:.3}ms Frame_P95={:.3}ms Frame_P99={:.3}ms Frame_Max={:.3}ms | DrawPass_P50={:.3}ms DrawPass_P95={:.3}ms DrawPass_P99={:.3}ms DrawPass_Max={:.3}ms | FrustumQuery_P50={:.1}us P95={:.1}us | HitTest_P50={:.1}us P95={:.1}us | PathRebuild_P50={:.1}us P95={:.1}us | MaxVisNodes={} MaxVisEdges={} MaxDrawnEdges={} MaxDrawnLabels={} LastLODTier={}",
            Self::percentile(&all_frames, 0.50),
            Self::percentile(&all_frames, 0.95),
            Self::percentile(&all_frames, 0.99),
            Self::percentile(&all_frames, 1.00),
            Self::percentile(&all_draws, 0.50),
            Self::percentile(&all_draws, 0.95),
            Self::percentile(&all_draws, 0.99),
            Self::percentile(&all_draws, 1.00),
            Self::percentile(&samples.frustum_us, 0.50),
            Self::percentile(&samples.frustum_us, 0.95),
            Self::percentile(&samples.hit_us, 0.50),
            Self::percentile(&samples.hit_us, 0.95),
            Self::percentile(&samples.path_us, 0.50),
            Self::percentile(&samples.path_us, 0.95),
            samples.max_visible_nodes,
            samples.max_visible_edges,
            samples.max_drawn_edges,
            samples.max_drawn_labels,
            samples.last_stats.lod_tier,
        );
    }

    fn step_benchmark(&mut self, cx: &mut Cx) {
        let now = Instant::now();
        let dt_ms = self
            .bench
            .last_tick
            .map_or(0.0, |prev| now.duration_since(prev).as_secs_f64() * 1000.0);
        self.bench.last_tick = Some(now);

        match self.bench.phase {
            0 => {
                // 20 warmup frames
                let ng = self.ui.kit_node_graph(cx, ids!(gs_graph));
                if self.bench.step_in_phase == 0 {
                    let _ = ng.execute_viewport_command(cx, ViewportCommand::FitAll);
                } else {
                    let z = 0.25 + (self.bench.step_in_phase as f64) * 0.025;
                    ng.set_camera(cx, CanvasCameraState::new(-180.0, -120.0, z));
                }
                self.bench.step_in_phase += 1;
                if self.bench.step_in_phase >= 20 {
                    self.bench.phase = 1;
                    self.bench.step_in_phase = 0;
                    self.bench.last_tick = None;
                }
                self.bench.next_frame = cx.new_next_frame();
            }
            1 => {
                let idx = self.bench.step_in_phase;
                if idx > 0 {
                    let r = (idx - 1) / BENCH_FRAMES_PER_ROUND;
                    if r < 5 && dt_ms > 0.0 {
                        self.bench.primary_samples.frame_rounds[r].push(dt_ms);
                        self.bench.primary_samples.draw_rounds[r].push(self.bench.last_draw_ms);
                    }
                }
                if idx >= 5 * BENCH_FRAMES_PER_ROUND {
                    if self.bench.mode == GraphBenchMode::Dag1k {
                        self.bench.phase = 99;
                        println!("[BENCH_GRAPH_1K_BEGIN]");
                        Self::print_phase_report(
                            "Graph_1k_3k_ZoomDrag",
                            &self.bench.primary_samples,
                        );
                        println!("[BENCH_GRAPH_1K_END]");
                        cx.quit();
                        return;
                    }
                    self.bench.phase = 2;
                    self.bench.step_in_phase = 0;
                    self.bench.last_tick = None;
                    self.bench.next_frame = cx.new_next_frame();
                    return;
                }
                let f = idx % BENCH_FRAMES_PER_ROUND;
                let t = if f < 30 {
                    (f as f64) / 29.0
                } else {
                    ((59 - f) as f64) / 29.0
                };
                let zoom = match self.bench.mode {
                    GraphBenchMode::Dag1k => 0.24 + t * 0.72,
                    GraphBenchMode::Dag10k => 0.018 + t * 0.010, // Full 10k/30k overview (`10,000` visible nodes, `lod_tier = 2`)
                    GraphBenchMode::None => 0.75,
                };
                self.measure_micro_and_drive_frame(cx, zoom, false);
                self.bench.step_in_phase += 1;
                self.bench.next_frame = cx.new_next_frame();
            }
            2 => {
                // `Dag10k` Phase 2: Local zoomed editing (`zoom = 0.68..1.12`, `lod_tier = 0`)
                let idx = self.bench.step_in_phase;
                if idx > 0 {
                    let r = (idx - 1) / BENCH_FRAMES_PER_ROUND;
                    if r < 5 && dt_ms > 0.0 {
                        self.bench.local_samples.frame_rounds[r].push(dt_ms);
                        self.bench.local_samples.draw_rounds[r].push(self.bench.last_draw_ms);
                    }
                }
                if idx >= 5 * BENCH_FRAMES_PER_ROUND {
                    self.bench.phase = 99;
                    println!("[BENCH_GRAPH_10K_BEGIN]");
                    Self::print_phase_report(
                        "Graph_10k_30k_FullOverview",
                        &self.bench.primary_samples,
                    );
                    Self::print_phase_report("Graph_10k_30k_LocalZoom", &self.bench.local_samples);
                    println!("[BENCH_GRAPH_10K_END]");
                    cx.quit();
                    return;
                }
                let f = idx % BENCH_FRAMES_PER_ROUND;
                let t = if f < 30 {
                    (f as f64) / 29.0
                } else {
                    ((59 - f) as f64) / 29.0
                };
                let zoom = 0.68 + t * 0.44;
                self.measure_micro_and_drive_frame(cx, zoom, true);
                self.bench.step_in_phase += 1;
                self.bench.next_frame = cx.new_next_frame();
            }
            _ => {}
        }
    }

    fn sync_all(&mut self, cx: &mut Cx, sync_graph_doc: bool) {
        self.applying_programmatic = true;
        let ng = self.ui.kit_node_graph(cx, ids!(gs_graph));
        if sync_graph_doc {
            let _ = ng.set_document(cx, self.ws.document().clone());
        }
        ng.set_selected_nodes(cx, self.ws.selected_ids().iter().cloned());
        self.ui
            .kit_graph_controls(cx, ids!(gs_controls))
            .sync_from_node_graph(cx, &ng);
        self.ui
            .kit_mini_map(cx, ids!(gs_minimap))
            .sync_from_node_graph(cx, &ng);

        // Searchable node list buttons (`gs_node_0..5`):
        let rows = self.ws.filtered_node_rows();
        self.visible_row_ids.clear();
        let btns = Self::node_btn_ids();
        for (slot_idx, btn_id) in btns.iter().enumerate() {
            let btn = self.ui.button(cx, btn_id);
            if let Some(row) = rows.get(slot_idx) {
                self.visible_row_ids.push(row.node_id.clone());
                let mark = if row.selected { "● " } else { "" };
                let short_title = truncate_halfwidth(&row.title, 15);
                btn.set_visible(cx, true);
                btn.set_text(cx, &format!("{mark}[{}] {short_title}", row.badge));
            } else {
                btn.set_visible(cx, false);
            }
        }

        // Primary selected node -> `KitInlineRename`:
        let rename = self.ui.kit_inline_rename(cx, ids!(gs_rename));
        if let Some(primary) = self.ws.primary_selected_node() {
            rename.set_disabled(cx, false);
            rename.bind_target(
                cx,
                primary.id.clone(),
                primary.title.clone(),
                self.ws.document().revision,
            );
            self.ui
                .button(cx, ids!(gs_rename_btn))
                .set_disabled(cx, false);
        } else {
            let _ = rename.notify_target_deleted(cx, &rename.committed_name());
            rename.bind_target(cx, "", "(Select node to rename)", 1);
            rename.set_disabled(cx, true);
            self.ui
                .button(cx, ids!(gs_rename_btn))
                .set_disabled(cx, true);
        }

        // Selected property snapshots -> `KitInspectorPanel`:
        self.ui
            .kit_inspector_panel(cx, ids!(gs_inspector))
            .force_set_targets(cx, self.ws.selected_property_snapshots());

        // Contextual Markdown -> `KitMarkdownView`:
        self.ui
            .kit_markdown_view(cx, ids!(gs_markdown))
            .set_markdown(cx, &self.ws.markdown_for_selection());

        // Badges & verification status:
        let undo_d = self.ws.undo_depth();
        let redo_d = self.ws.redo_depth();
        let parity = self.ws.canonical_serialize() == self.initial_serialized;
        let sel_valid = self.ws.selection_is_strictly_valid(6);

        self.ui
            .button(cx, ids!(gs_undo_btn))
            .set_disabled(cx, undo_d == 0);
        self.ui
            .button(cx, ids!(gs_redo_btn))
            .set_disabled(cx, redo_d == 0);
        self.ui
            .kit_badge(cx, ids!(gs_undo_badge))
            .set_text(cx, &format!("Undo: {undo_d}"));
        self.ui.kit_badge(cx, ids!(gs_parity_badge)).set_text(
            cx,
            if parity {
                "Roundtrip: MATCH"
            } else {
                "Roundtrip: DIRTY"
            },
        );
        self.ui.label(cx, ids!(gs_rev_pill)).set_text(
            cx,
            &format!(
                "Rev: {} · Nodes: {} · Edges: {}",
                self.ws.document().revision,
                self.ws.document().nodes.len(),
                self.ws.document().edges.len()
            ),
        );

        let par_summary = {
            let snaps = self.ws.selected_property_snapshots();
            if snaps.is_empty() {
                "none".to_owned()
            } else {
                let vals: Vec<String> = snaps
                    .iter()
                    .map(|s| match s.values.get("parallelism") {
                        Some(PropertyValue::Number(v)) => format!("{}", *v as i64),
                        _ => "?".to_owned(),
                    })
                    .collect();
                vals.join("/")
            }
        };
        let norm_a_title = self
            .ws
            .document()
            .node("n-norm")
            .map_or("", |n| n.title.as_str());
        let norm_b_title = self
            .ws
            .document()
            .node("n-norm-b")
            .map_or("", |n| n.title.as_str());

        self.ui.label(cx, ids!(gs_verify_status)).set_text(
            cx,
            &format!(
                "Verify: rev={} undo={undo_d} redo={redo_d} nodes={} edges={} sel=[{}] sel_valid={sel_valid} parity={parity} par={par_summary} normA={norm_a_title} normB={norm_b_title} last_reject={}",
                self.ws.document().revision,
                self.ws.document().nodes.len(),
                self.ws.document().edges.len(),
                self.ws.selected_ids().join(","),
                self.last_reject
            ),
        );
        self.ui
            .label(cx, ids!(echo_status))
            .set_text(cx, &format!("Echoes: {}", self.echoes));

        self.applying_programmatic = false;
        self.sync_coords(cx);
    }

    fn sync_coords(&mut self, cx: &mut Cx) {
        let ng = self.ui.kit_node_graph(cx, ids!(gs_graph));
        let norm_a = ng
            .node_screen_rect(cx, "n-norm")
            .map_or((0.0, 0.0), |r| (r.x + r.w * 0.5, r.y + r.h * 0.24));
        let norm_b = ng
            .node_screen_rect(cx, "n-norm-b")
            .map_or((0.0, 0.0), |r| (r.x + r.w * 0.5, r.y + r.h * 0.24));
        let src_metrics = ng
            .port_screen_point(cx, "n-source", "metrics")
            .map_or((0.0, 0.0), |p| (p.x, p.y));
        let norm_scale = ng
            .port_screen_point(cx, "n-norm", "in_scale")
            .map_or((0.0, 0.0), |p| (p.x, p.y));
        let norm_rows = ng
            .port_screen_point(cx, "n-norm", "in_rows")
            .map_or((0.0, 0.0), |p| (p.x, p.y));
        let sink_fb = ng
            .port_screen_point(cx, "n-sink", "feedback")
            .map_or((0.0, 0.0), |p| (p.x, p.y));
        let txt = format!(
            "Coords: norm=({:.1},{:.1}) norm_b=({:.1},{:.1}) src_metrics=({:.1},{:.1}) norm_scale=({:.1},{:.1}) norm_rows=({:.1},{:.1}) sink_fb=({:.1},{:.1})",
            norm_a.0,
            norm_a.1,
            norm_b.0,
            norm_b.1,
            src_metrics.0,
            src_metrics.1,
            norm_scale.0,
            norm_scale.1,
            norm_rows.0,
            norm_rows.1,
            sink_fb.0,
            sink_fb.1
        );
        if self.last_coords_text != txt {
            self.last_coords_text = txt.clone();
            self.ui.label(cx, ids!(coords_status)).set_text(cx, &txt);
        }
    }
}

impl MatchEvent for App {
    fn handle_actions(&mut self, cx: &mut Cx, actions: &Actions) {
        let ng = self.ui.kit_node_graph(cx, ids!(gs_graph));
        let mm = self.ui.kit_mini_map(cx, ids!(gs_minimap));
        let ctrls = self.ui.kit_graph_controls(cx, ids!(gs_controls));
        let srch = self.ui.kit_search_input(cx, ids!(gs_search));
        let rename = self.ui.kit_inline_rename(cx, ids!(gs_rename));
        let insp = self.ui.kit_inspector_panel(cx, ids!(gs_inspector));
        let sw = self.ui.kit_switch(cx, ids!(gs_additive_sw));

        if self.applying_programmatic {
            if ng.viewport_changed(actions).is_some()
                || ng.selection_changed(actions).is_some()
                || mm.navigate_requested(actions).is_some()
                || sw.changed(actions).is_some()
                || srch.draft_changed(actions).is_some()
                || rename.commit_requested(actions).is_some()
                || insp.validation_requested(actions).is_some()
            {
                self.echoes += 1;
                self.ui
                    .label(cx, ids!(echo_status))
                    .set_text(cx, &format!("Echoes: {}", self.echoes));
            }
            return;
        }

        if self.ui.button(cx, ids!(toggle_theme)).clicked(actions) {
            let next = if base_theme(cx) == BaseTheme::Light {
                BaseTheme::Dark
            } else {
                BaseTheme::Light
            };
            set_base_theme(cx, next);
            cx.request_style_reload();
            return;
        }

        if ctrls.sync_node_graph_actions(cx, actions, &ng).is_some() {
            self.applying_programmatic = true;
            mm.sync_viewport_only_from_node_graph(cx, &ng);
            self.applying_programmatic = false;
            self.sync_coords(cx);
            return;
        }
        self.applying_programmatic = true;
        let mm_nav = mm.sync_node_graph_actions(cx, actions, &ng);
        if mm_nav {
            ctrls.sync_from_node_graph(cx, &ng);
        }
        self.applying_programmatic = false;
        if mm_nav {
            self.sync_coords(cx);
            return;
        }

        if let Some(checked) = sw.changed(actions) {
            self.additive_select = checked;
            ng.set_additive_mode(checked);
            return;
        }

        if let Some(q) = srch
            .draft_changed(actions)
            .or_else(|| srch.queried(actions).map(|(_, q)| q))
        {
            self.ws.set_search_query(q);
            self.sync_all(cx, false);
            return;
        }
        if srch.cleared(actions).is_some() {
            self.ws.set_search_query("");
            self.sync_all(cx, false);
            return;
        }

        for (slot_idx, btn_id) in Self::node_btn_ids().iter().enumerate() {
            if self.ui.button(cx, btn_id).clicked(actions) {
                if let Some(nid) = self.visible_row_ids.get(slot_idx).cloned() {
                    self.ws.toggle_select_node(&nid, self.additive_select);
                    if let Some(n) = self.ws.document().node(&nid) {
                        self.applying_programmatic = true;
                        ng.center_on_world(cx, n.rect().center());
                        self.applying_programmatic = false;
                    }
                    self.sync_all(cx, false);
                    return;
                }
            }
        }

        if self.ui.button(cx, ids!(gs_undo_btn)).clicked(actions) {
            if self.ws.undo().is_some() {
                self.sync_all(cx, true);
            }
            return;
        }
        if self.ui.button(cx, ids!(gs_redo_btn)).clicked(actions) {
            if self.ws.redo().is_some() {
                self.sync_all(cx, true);
            }
            return;
        }
        if self.ui.button(cx, ids!(gs_reset_btn)).clicked(actions) {
            self.init_studio(cx);
            return;
        }

        if let Some(sel) = ng.selection_changed(actions) {
            self.ws.set_selection(sel);
            self.sync_all(cx, false);
            return;
        }
        if let Some(commit) = ng.move_commit_requested(actions) {
            if self.ws.apply_move_commit(&commit).is_ok() {
                self.applying_programmatic = true;
                let _ = ng.accept_move(cx, commit.tx_id, self.ws.document().clone());
                self.applying_programmatic = false;
                self.sync_all(cx, false);
            }
            return;
        }
        if let Some(commit) = ng.connect_commit_requested(actions) {
            match self.ws.apply_connect_commit(&commit) {
                Ok(_) => {
                    self.sync_all(cx, true);
                }
                Err(reason) => {
                    self.last_reject = format!("{reason:?}");
                    self.sync_all(cx, false);
                }
            }
            return;
        }
        if let Some((_, _, reason)) = ng.connect_rejected(actions) {
            self.last_reject = format!("{reason:?}");
            self.sync_all(cx, false);
            return;
        }

        if self.ui.button(cx, ids!(gs_rename_btn)).clicked(actions) {
            let _ = rename.start_edit(cx);
            return;
        }
        if let Some(ticket) = rename.commit_requested(actions) {
            match self
                .ws
                .apply_rename(&ticket.target_id, &ticket.proposed_name)
            {
                Ok(new_rev) => {
                    self.applying_programmatic = true;
                    let _ = rename.accept_commit(cx, &ticket, &ticket.proposed_name, new_rev);
                    self.applying_programmatic = false;
                    self.sync_all(cx, true);
                }
                Err(msg) => {
                    self.last_reject = format!("Rename({msg})");
                    let _ = rename.reject_commit(cx, &ticket, msg);
                    self.sync_all(cx, false);
                }
            }
            return;
        }

        if let Some(ticket) = insp.validation_requested(actions) {
            for patch in &ticket.patches {
                let _ = self.ws.apply_property_patch(patch);
            }
            let updated_snaps = self.ws.selected_property_snapshots();
            self.applying_programmatic = true;
            let _ = insp.complete_validation(cx, &ticket, Ok(updated_snaps));
            self.applying_programmatic = false;
            self.sync_all(cx, true);
        }
    }
}

impl AppMain for App {
    fn script_mod(vm: &mut ScriptVm) -> ScriptValue {
        if !vm.is_reload() {
            set_base_theme(vm.cx_mut(), BaseTheme::Light);
        }
        makepad_widgets::script_mod(vm);
        makepad_kit::script_mod(vm);
        self::script_mod(vm)
    }

    fn handle_event(&mut self, cx: &mut Cx, event: &Event) {
        if !self.seeded && matches!(event, Event::Startup | Event::Draw(_)) {
            self.seeded = true;
            self.init_studio(cx);
        }

        if self.bench.mode != GraphBenchMode::None {
            if self.bench.next_frame.is_event(event).is_some() {
                self.step_benchmark(cx);
            }
            let draw_t0 = matches!(event, Event::Draw(_)).then(Instant::now);
            self.ui.handle_event(cx, event, &mut Scope::empty());
            if let Some(t0) = draw_t0 {
                self.bench.last_draw_ms = t0.elapsed().as_secs_f64() * 1000.0;
            }
            return;
        }

        // Workspace-level Undo / Redo shortcut (`⌘Z` / `Ctrl+Z` and `⇧⌘Z` / `⇧Ctrl+Z`)
        // when no inline text editor currently holds focus:
        if let Event::KeyDown(ke) = event {
            if !ke.is_repeat
                && ke.key_code == KeyCode::KeyZ
                && (ke.modifiers.logo || ke.modifiers.control)
                && !self.ui.kit_inline_rename(cx, ids!(gs_rename)).is_editing()
                && !self.ui.kit_search_input(cx, ids!(gs_search)).focused(cx)
            {
                let changed = if ke.modifiers.shift {
                    self.ws.redo().is_some()
                } else {
                    self.ws.undo().is_some()
                };
                if changed {
                    self.sync_all(cx, true);
                    return;
                }
            }
        }

        self.ui.handle_event(cx, event, &mut Scope::empty());
        self.match_event(cx, event);
        if matches!(event, Event::Draw(_)) && self.seeded {
            self.sync_coords(cx);
        }
    }
}
