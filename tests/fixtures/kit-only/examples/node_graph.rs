//! Standalone external consumer exercising `makepad-kit` `graph` C2 controls solo
//! (`--no-default-features --features graph`: `K-042 KitNodeGraph` hit priority, 3-node
//! multi-move single-commit transactions, mid-drag `Esc`/revision-conflict/host-reject
//! zero-history aborts, port snap & connection rejection reasons, hyperedge projection,
//! and `K-043 KitMiniMap` one-way navigation with zero recursive camera feedback).
pub use makepad_kit::makepad_widgets;
use makepad_kit::prelude::*;

kit_app_main!(App);

script_mod! {
    use mod.prelude.widgets.*
    use mod.kit.*

    startup() do #(App::script_component(vm)){
        ui: Root{
            main_window := Window{
                window.title: "Makepad Kit — NodeGraph & MiniMap Fixture (C2)"
                window.inner_size: vec2(1020, 700)
                pass.clear_color: mod.kit.palette.surface
                body +: {
                    padding: 16
                    flow: Down
                    spacing: 10
                    clip_x: false
                    clip_y: false

                    View{
                        width: Fill height: Fit flow: Right align: Align{ y: 0.5 } spacing: 8
                        clip_x: false clip_y: false
                        KitLabelTitle{ text: "NodeGraph & MiniMap Fixture · C2" }
                        View{ width: Fill height: 1 }
                        undo_btn := KitButtonOutline{
                            height: 28 draw_bg.border_radius: 8.0 text: "Undo"
                        }
                        restore_btn := KitButtonOutline{
                            height: 28 draw_bg.border_radius: 8.0 text: "Restore DAG"
                        }
                        toggle_theme := KitButtonOutline{
                            height: 28 draw_bg.border_radius: 8.0 text: "Toggle theme"
                        }
                    }

                    View{
                        width: Fill height: Fit flow: Right align: Align{ y: 0.5 } spacing: 8
                        clip_x: false clip_y: false
                        controls := KitGraphControls{
                            a11y_name: "NodeGraph toolbar"
                        }
                        sel3_btn := KitButtonOutline{
                            height: 28 draw_bg.border_radius: 8.0 text: "Select 3"
                        }
                        reject_btn := KitButtonOutline{
                            height: 28 draw_bg.border_radius: 8.0 text: "Reject: OFF"
                        }
                        bump_rev_btn := KitButtonOutline{
                            height: 28 draw_bg.border_radius: 8.0 text: "Bump Rev"
                        }
                        far_btn := KitButtonOutline{
                            height: 28 draw_bg.border_radius: 8.0 text: "Teleport 10^9"
                        }
                        empty_btn := KitButtonOutline{
                            height: 28 draw_bg.border_radius: 8.0 text: "Empty DAG"
                        }
                    }

                    View{
                        width: Fill height: Fit flow: Right align: Align{ y: 0.5 } spacing: 14
                        clip_x: false clip_y: false
                        tx_status := KitLabelCaption{
                            text: "Tx: rev=1 history=0 nodes=5 edges=4 sel=0 event=Init"
                        }
                        mm_status := KitLabelCaption{
                            text: "MiniMap: intents=0 syncs=0 echoes=0 pan=(0.0,0.0)"
                        }
                    }

                    coords_status := KitLabelCaption{
                        width: Fill
                        text: "Coords: norm=(0,0) norm_out=(0,0) norm_rows=(0,0) norm_scale=(0,0) src_metrics=(0,0) sink_fb=(0,0) hub=(0,0)"
                    }

                    KitDivider{}

                    View{
                        width: Fill height: 470 flow: Right spacing: 12
                        clip_x: false clip_y: false

                        graph := KitNodeGraph{
                            width: Fill
                            height: Fill
                            a11y_name: "DAG node graph"
                        }

                        View{
                            width: 196 height: Fill flow: Down spacing: 10
                            clip_x: false clip_y: false

                            minimap := KitMiniMap{
                                width: 196
                                height: 140
                                a11y_name: "Overview minimap"
                            }

                            RoundedView{
                                width: Fill height: Fit flow: Down padding: 12 spacing: 6
                                draw_bg +: {
                                    color: mod.kit.palette.card
                                    border_color: mod.kit.palette.border
                                    border_size: 1.0
                                    border_radius: 10.0
                                }
                                KitLabel{ text: "Hit & Transaction Rules" }
                                KitLabelCaption{
                                    width: Fill
                                    text: "1. Ports > Nodes > Edges > Bg\n2. 3 nodes x N moves -> 1 history\n3. Esc / Blur / Conflict / Reject -> 0\n4. Hyperedge -> 1 edge ID, 0 extra nodes\n5. MiniMap -> one-way camera intent"
                                }
                                echo_status := KitLabelCaption{ text: "Echoes: 0" }
                            }
                        }
                    }

                    host := KitHost{}
                }
            }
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
    applying_programmatic: bool,
    #[rust]
    echoes: usize,
    #[rust]
    doc: NodeGraphDocument,
    #[rust]
    history: Vec<NodeGraphDocument>,
    #[rust]
    reject_moves: bool,
    #[rust]
    next_edge_seq: usize,
    #[rust]
    last_event: String,
}

impl App {
    fn init_demo(&mut self, cx: &mut Cx) {
        self.applying_programmatic = true;
        self.doc = sample_c2_node_graph_document(WorldPoint::ZERO);
        self.history.clear();
        self.reject_moves = false;
        self.next_edge_seq = 1;
        self.last_event = "Ready".to_owned();

        let graph = self.ui.kit_node_graph(cx, ids!(graph));
        let minimap = self.ui.kit_mini_map(cx, ids!(minimap));
        let controls = self.ui.kit_graph_controls(cx, ids!(controls));

        let _ = graph.set_document(cx, self.doc.clone());
        graph.set_default_camera(CanvasCameraState::new(360.0, 224.0, 0.90));
        graph.set_camera(cx, CanvasCameraState::new(360.0, 224.0, 0.90));
        minimap.sync_from_node_graph(cx, &graph);
        controls.sync_from_node_graph(cx, &graph);
        self.ui.button(cx, ids!(undo_btn)).set_disabled(cx, true);
        self.applying_programmatic = false;
        self.sync_status(cx);
    }

    fn sync_status(&self, cx: &mut Cx) {
        let graph = self.ui.kit_node_graph(cx, ids!(graph));
        let minimap = self.ui.kit_mini_map(cx, ids!(minimap));
        self.ui
            .button(cx, ids!(undo_btn))
            .set_disabled(cx, self.history.is_empty());

        self.ui.label(cx, ids!(tx_status)).set_text(
            cx,
            &format!(
                "Tx: rev={} history={} nodes={} edges={} sel={} event={}",
                self.doc.revision,
                self.history.len(),
                self.doc.nodes.len(),
                self.doc.edges.len(),
                graph.selected_nodes().len(),
                self.last_event
            ),
        );

        let (intents, syncs) = minimap.telemetry();
        let cam = graph.camera_state();
        self.ui.label(cx, ids!(mm_status)).set_text(
            cx,
            &format!(
                "MiniMap: intents={intents} syncs={syncs} echoes={} pan=({:.1},{:.1})",
                self.echoes, cam.pan_x, cam.pan_y
            ),
        );

        let norm_drag = graph
            .node_screen_rect(cx, "n-norm")
            .map_or((0.0, 0.0), |r| (r.x + r.w * 0.5, r.y + r.h * 0.24));
        let norm_out = graph
            .port_screen_point(cx, "n-norm", "norm_out")
            .map_or((0.0, 0.0), |p| (p.x, p.y));
        let norm_rows = graph
            .port_screen_point(cx, "n-norm", "in_rows")
            .map_or((0.0, 0.0), |p| (p.x, p.y));
        let norm_scale = graph
            .port_screen_point(cx, "n-norm", "in_scale")
            .map_or((0.0, 0.0), |p| (p.x, p.y));
        let src_metrics = graph
            .port_screen_point(cx, "n-source", "metrics")
            .map_or((0.0, 0.0), |p| (p.x, p.y));
        let sink_fb = graph
            .port_screen_point(cx, "n-sink", "feedback")
            .map_or((0.0, 0.0), |p| (p.x, p.y));
        let hub_pt = graph
            .borrow()
            .and_then(|g| {
                let hw = g.state().cached_hyper_hub(0)?.center;
                let sp = g.screen_at_world(cx, hw);
                Some((sp.x, sp.y))
            })
            .unwrap_or((0.0, 0.0));

        self.ui.label(cx, ids!(coords_status)).set_text(
            cx,
            &format!(
                "Coords: norm=({:.1},{:.1}) norm_out=({:.1},{:.1}) norm_rows=({:.1},{:.1}) norm_scale=({:.1},{:.1}) src_metrics=({:.1},{:.1}) sink_fb=({:.1},{:.1}) hub=({:.1},{:.1})",
                norm_drag.0,
                norm_drag.1,
                norm_out.0,
                norm_out.1,
                norm_rows.0,
                norm_rows.1,
                norm_scale.0,
                norm_scale.1,
                src_metrics.0,
                src_metrics.1,
                sink_fb.0,
                sink_fb.1,
                hub_pt.0,
                hub_pt.1
            ),
        );
        self.ui
            .label(cx, ids!(echo_status))
            .set_text(cx, &format!("Echoes: {}", self.echoes));
    }
}

impl MatchEvent for App {
    fn handle_actions(&mut self, cx: &mut Cx, actions: &Actions) {
        let graph = self.ui.kit_node_graph(cx, ids!(graph));
        let minimap = self.ui.kit_mini_map(cx, ids!(minimap));
        let controls = self.ui.kit_graph_controls(cx, ids!(controls));

        if self.applying_programmatic {
            if graph.viewport_changed(actions).is_some()
                || graph.selection_changed(actions).is_some()
                || minimap.navigate_requested(actions).is_some()
            {
                self.echoes += 1;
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

        if self.ui.button(cx, ids!(sel3_btn)).clicked(actions) {
            self.applying_programmatic = true;
            graph.set_selected_nodes(
                cx,
                [
                    "n-source".to_owned(),
                    "n-norm".to_owned(),
                    "n-audit".to_owned(),
                ],
            );
            minimap.sync_from_node_graph(cx, &graph);
            controls.sync_from_node_graph(cx, &graph);
            self.applying_programmatic = false;
            self.last_event = "Selected3".to_owned();
            self.sync_status(cx);
            return;
        }
        if self.ui.button(cx, ids!(reject_btn)).clicked(actions) {
            self.reject_moves = !self.reject_moves;
            let txt = if self.reject_moves {
                "Reject: ON"
            } else {
                "Reject: OFF"
            };
            self.ui.button(cx, ids!(reject_btn)).set_text(cx, txt);
            self.last_event = if self.reject_moves {
                "RejectOn".to_owned()
            } else {
                "RejectOff".to_owned()
            };
            self.sync_status(cx);
            return;
        }
        if self.ui.button(cx, ids!(bump_rev_btn)).clicked(actions) {
            self.doc.revision += 1;
            self.applying_programmatic = true;
            let aborted = graph.set_document(cx, self.doc.clone());
            minimap.sync_from_node_graph(cx, &graph);
            self.applying_programmatic = false;
            self.last_event = if aborted.is_some() {
                "Aborted(RevisionConflict)".to_owned()
            } else {
                format!("RevBumped({})", self.doc.revision)
            };
            self.sync_status(cx);
            return;
        }
        if self.ui.button(cx, ids!(undo_btn)).clicked(actions) {
            if let Some(prev) = self.history.pop() {
                self.doc = prev;
                self.applying_programmatic = true;
                let _ = graph.set_document(cx, self.doc.clone());
                minimap.sync_from_node_graph(cx, &graph);
                controls.sync_from_node_graph(cx, &graph);
                self.applying_programmatic = false;
                self.last_event = "Undo".to_owned();
                self.sync_status(cx);
            }
            return;
        }
        if self.ui.button(cx, ids!(restore_btn)).clicked(actions) {
            self.doc = sample_c2_node_graph_document(WorldPoint::ZERO);
            self.history.clear();
            self.reject_moves = false;
            self.ui
                .button(cx, ids!(reject_btn))
                .set_text(cx, "Reject: OFF");
            self.applying_programmatic = true;
            let _ = graph.set_document(cx, self.doc.clone());
            let _ = graph.execute_viewport_command(cx, ViewportCommand::FitAll);
            minimap.sync_from_node_graph(cx, &graph);
            controls.sync_from_node_graph(cx, &graph);
            self.applying_programmatic = false;
            self.last_event = "Restored".to_owned();
            self.sync_status(cx);
            return;
        }
        if self.ui.button(cx, ids!(far_btn)).clicked(actions) {
            self.doc =
                sample_c2_node_graph_document(WorldPoint::new(1_000_000_000.0, -500_000_000.0));
            self.applying_programmatic = true;
            let _ = graph.set_document(cx, self.doc.clone());
            let _ = graph.execute_viewport_command(cx, ViewportCommand::FitAll);
            minimap.sync_from_node_graph(cx, &graph);
            controls.sync_from_node_graph(cx, &graph);
            self.applying_programmatic = false;
            self.last_event = "Far1e9".to_owned();
            self.sync_status(cx);
            return;
        }
        if self.ui.button(cx, ids!(empty_btn)).clicked(actions) {
            self.doc = NodeGraphDocument::default();
            self.applying_programmatic = true;
            let _ = graph.set_document(cx, self.doc.clone());
            let _ = graph.execute_viewport_command(cx, ViewportCommand::Reset);
            minimap.sync_from_node_graph(cx, &graph);
            controls.sync_from_node_graph(cx, &graph);
            self.applying_programmatic = false;
            self.last_event = "EmptyDAG".to_owned();
            self.sync_status(cx);
            return;
        }

        if let Some(commit) = graph.move_commit_requested(actions) {
            if self.reject_moves {
                self.applying_programmatic = true;
                let _ = graph.reject_move(cx, "Rejected");
                minimap.sync_from_node_graph(cx, &graph);
                self.applying_programmatic = false;
                self.last_event = "MoveRejected".to_owned();
                self.sync_status(cx);
                return;
            }
            let prev = self.doc.clone();
            if apply_move_commit_to_document(&mut self.doc, &commit).is_ok() {
                self.history.push(prev);
                self.applying_programmatic = true;
                let _ = graph.accept_move(cx, commit.tx_id, self.doc.clone());
                minimap.sync_from_node_graph(cx, &graph);
                controls.sync_from_node_graph(cx, &graph);
                self.applying_programmatic = false;
                self.last_event = format!("MoveCommitted({})", commit.targets.len());
                self.sync_status(cx);
                return;
            }
        }
        if let Some(commit) = graph.connect_commit_requested(actions) {
            let prev = self.doc.clone();
            let eid = format!("e-new-{}", self.next_edge_seq);
            self.next_edge_seq += 1;
            match apply_connect_commit_to_document(
                &mut self.doc,
                GraphConnectRules::default(),
                &commit,
                eid,
            ) {
                Ok(edge_id) => {
                    self.history.push(prev);
                    self.applying_programmatic = true;
                    let _ = graph.set_document(cx, self.doc.clone());
                    minimap.sync_from_node_graph(cx, &graph);
                    self.applying_programmatic = false;
                    self.last_event = format!("Connected({edge_id})");
                }
                Err(reason) => {
                    self.last_event = format!("ConnectRejected({reason:?})");
                }
            }
            self.sync_status(cx);
            return;
        }
        if let Some((_, _, reason)) = graph.connect_rejected(actions) {
            self.last_event = format!("ConnectRejected({reason:?})");
            self.sync_status(cx);
            return;
        }
        if let Some((_, reason)) = graph.transaction_aborted(actions) {
            self.last_event = format!("Aborted({reason:?})");
            self.applying_programmatic = true;
            minimap.sync_from_node_graph(cx, &graph);
            self.applying_programmatic = false;
            self.sync_status(cx);
            return;
        }
        if let Some(eid) = graph.edge_selected(actions) {
            self.last_event = format!("EdgeSelected({eid})");
            self.sync_status(cx);
            return;
        }

        self.applying_programmatic = true;
        let mm_nav = minimap.sync_node_graph_actions(cx, actions, &graph);
        if mm_nav {
            controls.sync_from_node_graph(cx, &graph);
        }
        self.applying_programmatic = false;
        if mm_nav {
            self.last_event = "MiniMapNav".to_owned();
            self.sync_status(cx);
            return;
        }

        if let Some(vc) = controls.sync_node_graph_actions(cx, actions, &graph) {
            self.applying_programmatic = true;
            minimap.sync_from_node_graph(cx, &graph);
            self.applying_programmatic = false;
            self.last_event = format!("Cam({:?})", vc.kind);
            self.sync_status(cx);
            return;
        }
        if let Some(ids) = graph.selection_changed(actions) {
            self.applying_programmatic = true;
            minimap.sync_from_node_graph(cx, &graph);
            controls.sync_from_node_graph(cx, &graph);
            self.applying_programmatic = false;
            self.last_event = format!("Selected({})", ids.len());
            self.sync_status(cx);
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
            self.init_demo(cx);
        }
        self.ui.handle_event(cx, event, &mut Scope::empty());
        self.match_event(cx, event);
        if matches!(event, Event::Draw(_)) {
            self.sync_status(cx);
        }
    }
}
