//! Component documentation pages for v0.4 `graph` controls
//! (`K-041 KitCanvasViewport`, `K-042 KitNodeGraph`, `K-043 KitMiniMap`, `K-044 KitGraphControls`,
//! `features = ["graph"]`, Experimental).
use makepad_kit::makepad_widgets::*;
#[cfg(feature = "graph")]
use makepad_kit::prelude::*;

#[cfg(feature = "graph")]
script_mod! {
    use mod.prelude.widgets.*
    use mod.widgets.*
    use mod.kit.*
    use mod.web_ui.*

    mod.web_pages = mod.web_pages || {}

    // K-041 CanvasViewport (`canvas-viewport/default`, `canvas-viewport/zoom-anchor`)
    mod.web_pages.CanvasViewportPage = FlowView{
        width: Fill height: Fit flow: Down spacing: 22

        ShowcaseFigure{
            PreviewStage{
                FlowView{
                    width: 580 height: Fit flow: Down spacing: 12
                    cv_hero := KitCanvasViewport{
                        width: Fill
                        height: 276.0
                        wheel_pan_only_when_focused: true
                        a11y_name: "Feature pipeline canvas viewport"
                    }
                    FlowView{
                        width: Fill height: Fit flow: Right align: Align{ y: 0.5 } spacing: 8
                        cv_zoom_tl_btn := KitButtonOutline{
                            height: 28 draw_bg.border_radius: 8.0 text: "Anchor Zoom TL"
                        }
                        cv_zoom_br_btn := KitButtonOutline{
                            height: 28 draw_bg.border_radius: 8.0 text: "Anchor Zoom BR"
                        }
                        cv_far_1e9_btn := KitButtonOutline{
                            height: 28 draw_bg.border_radius: 8.0 text: "Teleport 10^9"
                        }
                        cv_fit_sel_btn := KitButtonOutline{
                            height: 28 draw_bg.border_radius: 8.0 text: "Fit Selection"
                        }
                    }
                    FlowView{
                        width: Fill height: Fit flow: Right align: Align{ y: 0.5 } spacing: 8
                        cv_empty_btn := KitButtonOutline{
                            height: 28 draw_bg.border_radius: 8.0 text: "Empty Reset"
                        }
                        cv_restore_btn := KitButtonOutline{
                            height: 28 draw_bg.border_radius: 8.0 text: "Restore Origin"
                        }
                    }
                    cv_hero_status := KitLabelCaption{
                        width: Fill
                        text: "canvas-viewport/default · Zoom: 100% · Rebased f32 Δ <= 0.0625 px"
                    }
                }
            }
            CodeTray{
                CodeNums{ text: " 1\n 2\n 3\n 4\n 5\n 6\n 7\n 8\n 9" }
                CodeBody{
                    text: "// Cargo.toml: makepad-kit = { ..., features = [\"graph\"] } // Experimental\nuse mod.kit.*\n\nviewport := KitCanvasViewport{ width: Fill height: 320.0 }\n// Scroll pans; Cmd/Ctrl + Scroll zooms about the exact cursor world point:\nif let Some(change) = viewport.viewport_changed(actions) {\n    // `change.camera` holds `f64` pan & zoom; `matrix_f32` stays finite on 0x0 views\n}\nlet _ = viewport.execute_command(cx, ViewportCommand::FitSelection);"
                }
            }
        }

        H2{ text: "Power-of-Two Local Rebasing vs Fixed Origin (Prototype Comparison)" }
        BodyCopy{
            text: "World coordinates are stored in `f64` while GPU draw lists hold `f32` vertices. Rebasing `local = world - rebase + origin` to a power-of-two cell (`makepad-canvas` `Camera` model) keeps `f32` screen deviation `<= 0.0625 lpx` (`1/16 px << 0.5 dpx`) across zooms `2^-16..=2^6` out to `±10^9` world units, whereas an un-rebased `LOCAL_ORIGIN = 32768.0` path drifts `> 32..1511 lpx` at `±10^9`. `KitCanvasViewport` draws inline inside a clipped turtle and resolves post-layout `Area` coordinates so 4-corner zoom and nested split panels maintain 1:1 hit-vs-draw parity without pulling `makepad-flowgraph` dependencies."
        }
    }

    // K-044 GraphControls (`graph-controls/default`, `graph-controls/keyboard-fit`)
    mod.web_pages.GraphControlsPage = FlowView{
        width: Fill height: Fit flow: Down spacing: 22

        ShowcaseFigure{
            PreviewStage{
                FlowView{
                    width: 580 height: Fit flow: Down spacing: 12
                    FlowView{
                        width: Fill height: Fit flow: Right align: Align{ y: 0.5 } spacing: 10
                        gc_hero_controls := KitGraphControls{
                            a11y_name: "Demo graph controls"
                        }
                        gc_note_input := KitTextInput{
                            width: Fill
                            a11y_name: "Shortcut guard probe input"
                            empty_text: "Focus & type + - 0 f s (no zoom hijack)"
                        }
                    }
                    gc_hero_viewport := KitCanvasViewport{
                        width: Fill
                        height: 244.0
                        wheel_pan_only_when_focused: true
                        a11y_name: "Controlled canvas viewport"
                    }
                    FlowView{
                        width: Fill height: Fit flow: Right align: Align{ y: 0.5 } spacing: 8
                        gc_max_zoom_btn := KitButtonOutline{
                            height: 28 draw_bg.border_radius: 8.0 text: "To Max (400%)"
                        }
                        gc_min_zoom_btn := KitButtonOutline{
                            height: 28 draw_bg.border_radius: 8.0 text: "To Min (10%)"
                        }
                        gc_clear_sel_btn := KitButtonOutline{
                            height: 28 draw_bg.border_radius: 8.0 text: "Clear Selection"
                        }
                        gc_restore_btn := KitButtonOutline{
                            height: 28 draw_bg.border_radius: 8.0 text: "Restore Scene"
                        }
                    }
                    gc_hero_status := KitLabelCaption{
                        width: Fill
                        text: "graph-controls/default · Zoom: 100% · Dispatches: 0 (Mouse: 0, Key: 0)"
                    }
                }
            }
            CodeTray{
                CodeNums{ text: " 1\n 2\n 3\n 4\n 5\n 6\n 7\n 8" }
                CodeBody{
                    text: "// Cargo.toml: makepad-kit = { ..., features = [\"graph\"] } // Experimental\nuse mod.kit.*\n\ncontrols := KitGraphControls{}\nviewport := KitCanvasViewport{ width: Fill height: 320.0 }\n// Mouse clicks & keyboard shortcuts (`+`/`-`/`1` or `F`/`2` or `S`/`0`) share one handler:\ncontrols.sync_actions(cx, actions, &viewport);"
                }
            }
        }

        H2{ text: "Shared Dispatch, Limit Disabling & Text-Editor Shortcut Guard" }
        BodyCopy{
            text: "`KitGraphControls` composes `KitIconButtonGhost` buttons with a tabular live zoom readout. Clicking a toolbar button or pressing `+`/`=`, `-`, `F` (`FitAll`), `S` (`FitSelection`), or `0` (`Reset`) enters the single `dispatch_command` gate, automatically disables `Zoom in` / `Zoom out` at zoom bounds and `Fit selection` when no nodes are selected, and suppresses single-key shortcuts whenever any `TextInput` or `KitTextInput` holds keyboard focus."
        }
    }

    // K-042 NodeGraph (`node-graph/default`, `node-graph/abort-revision`)
    mod.web_pages.NodeGraphPage = FlowView{
        width: Fill height: Fit flow: Down spacing: 22

        ShowcaseFigure{
            PreviewStage{
                FlowView{
                    width: 604 height: Fit flow: Down spacing: 10
                    FlowView{
                        width: Fill height: Fit flow: Right align: Align{ y: 0.5 } spacing: 8
                        ng_controls := KitGraphControls{
                            listen_shortcuts: false
                            a11y_name: "NodeGraph controls"
                        }
                        View{ width: Fill height: 1 }
                        ng_undo_btn := KitButtonOutline{
                            height: 28 draw_bg.border_radius: 8.0 text: "Undo Last"
                        }
                        ng_restore_btn := KitButtonOutline{
                            height: 28 draw_bg.border_radius: 8.0 text: "Restore DAG"
                        }
                    }
                    ng_hero := KitNodeGraph{
                        width: Fill
                        height: 304.0
                        wheel_pan_only_when_focused: true
                        a11y_name: "Streaming DAG node graph"
                    }
                    FlowView{
                        width: Fill height: Fit flow: Right align: Align{ y: 0.5 } spacing: 8
                        ng_sel3_btn := KitButtonOutline{
                            height: 28 draw_bg.border_radius: 8.0 text: "Select 3 Nodes"
                        }
                        ng_reject_toggle_btn := KitButtonOutline{
                            height: 28 draw_bg.border_radius: 8.0 text: "Host Reject: OFF"
                        }
                        ng_bump_rev_btn := KitButtonOutline{
                            height: 28 draw_bg.border_radius: 8.0 text: "Bump External Rev"
                        }
                    }
                    ng_hero_status := KitLabelCaption{
                        width: Fill
                        text: "node-graph/default · Rev: 1 · History: 0 · Selected: 0 · Ready"
                    }
                }
            }
            CodeTray{
                CodeNums{ text: " 1\n 2\n 3\n 4\n 5\n 6\n 7\n 8\n 9" }
                CodeBody{
                    text: "// Cargo.toml: makepad-kit = { ..., features = [\"graph\"] } // Experimental\nuse mod.kit.*\n\ngraph := KitNodeGraph{ width: Fill height: 340.0 }\nif let Some(commit) = graph.move_commit_requested(actions) {\n    // 3 selected nodes x 100 pointer moves -> 1 atomic commit (`0` on Esc/blur/conflict/reject)\n    if apply_move_commit_to_document(&mut doc, &commit).is_ok() {\n        graph.accept_move(cx, commit.tx_id, doc.clone());\n    }\n}"
                }
            }
        }

        H2{ text: "Transactions, Hit Priority (`Port > Node > Edge > Background`) & Hyperedges" }
        BodyCopy{
            text: "`KitNodeGraph` projects host-owned `NodeGraphDocument` snapshots without mutating business documents during pointer drags. Ports take explicit screen-radius hit priority over node bodies, which take priority over cubic edges and multi-endpoint hyperedge hubs (`he-events-fanout` projects a balanced hub without saving extra business nodes). Dragging 3 selected nodes across 100 pointer moves stages relative displacements from `initial_positions` and emits strictly one `MoveCommitRequested` on release, while `Esc`, window blur, external revision conflict, target deletion, or host rejection discard the preview with zero history entries."
        }
    }

    // K-043 MiniMap (`mini-map/default`, `mini-map/feedback-loop`)
    mod.web_pages.MiniMapPage = FlowView{
        width: Fill height: Fit flow: Down spacing: 22

        ShowcaseFigure{
            PreviewStage{
                FlowView{
                    width: 604 height: Fit flow: Down spacing: 10
                    FlowView{
                        width: Fill height: 272.0 flow: Right spacing: 12
                        mm_graph := KitNodeGraph{
                            width: Fill
                            height: Fill
                            wheel_pan_only_when_focused: true
                            a11y_name: "Minimap paired node graph"
                        }
                        FlowView{
                            width: 184.0 height: Fill flow: Down spacing: 10
                            mm_hero := KitMiniMap{
                                width: 184.0
                                height: 132.0
                                a11y_name: "Paired overview minimap"
                            }
                            mm_far_btn := KitButtonOutline{
                                width: Fill height: 28 draw_bg.border_radius: 8.0 text: "Teleport 10^9"
                            }
                            mm_empty_btn := KitButtonOutline{
                                width: Fill height: 28 draw_bg.border_radius: 8.0 text: "Shrink Empty"
                            }
                            mm_restore_btn := KitButtonOutline{
                                width: Fill height: 28 draw_bg.border_radius: 8.0 text: "Restore DAG"
                            }
                        }
                    }
                    mm_hero_status := KitLabelCaption{
                        width: Fill
                        text: "mini-map/default · Intents: 0 · Syncs: 1 · Reverse Feedback: 0"
                    }
                }
            }
            CodeTray{
                CodeNums{ text: " 1\n 2\n 3\n 4\n 5\n 6\n 7" }
                CodeBody{
                    text: "// Cargo.toml: makepad-kit = { ..., features = [\"graph\"] } // Experimental\nuse mod.kit.*\n\ngraph := KitNodeGraph{ width: Fill height: 320.0 }\nminimap := KitMiniMap{ width: 176.0 height: 118.0 }\n// Main camera is single source of truth; minimap emits one-way NavigateCenter intents:\nminimap.sync_node_graph_actions(cx, actions, &graph);"
                }
            }
        }

        H2{ text: "One-Way Navigation Intent & Frozen-Drag Envelope" }
        BodyCopy{
            text: "`KitMiniMap` projects world node/group bounding boxes and overlays the active main-viewport window rectangle. Programmatic `sync_from_node_graph` updates emit zero actions so panning or zooming the main canvas never triggers recursive camera commands; conversely, clicking or dragging inside `KitMiniMap` freezes the world-to-minimap envelope at `FingerDown` and updates the main camera via echo-free `center_on_world`."
        }
    }
}

#[cfg(not(feature = "graph"))]
script_mod! {
    use mod.prelude.widgets.*
    use mod.widgets.*

    mod.web_pages = mod.web_pages || {}
    mod.web_pages.CanvasViewportPage = View{ visible: false }
    mod.web_pages.GraphControlsPage = View{ visible: false }
    mod.web_pages.NodeGraphPage = View{ visible: false }
    mod.web_pages.MiniMapPage = View{ visible: false }
}

#[cfg(feature = "graph")]
#[derive(Default)]
pub struct GraphPagesState {
    cv_far_mode: bool,
    comparison_max_rebased_lpx: f64,
    comparison_fixed_1e9_lpx: f64,
    ng_doc: NodeGraphDocument,
    ng_history: Vec<NodeGraphDocument>,
    ng_reject_moves: bool,
    ng_next_edge_seq: usize,
    mm_doc: NodeGraphDocument,
}

#[cfg(feature = "graph")]
impl GraphPagesState {
    pub fn init(&mut self, cx: &mut Cx, ui: &WidgetRef) {
        let report = compare_rebased_vs_fixed_origin_32768();
        self.comparison_max_rebased_lpx = report.rebased_max_err_lpx;
        self.comparison_fixed_1e9_lpx = report.fixed_32k_err_at_1e9_1x_lpx;

        let cv = ui.kit_canvas_viewport(cx, ids!(cv_hero));
        cv.set_scene(cx, sample_c1_comparison_scene(WorldPoint::ZERO));
        cv.set_default_camera(CanvasCameraState::new(290.0, 138.0, 0.92));
        cv.set_camera(cx, CanvasCameraState::new(290.0, 138.0, 0.92));

        let gc_vp = ui.kit_canvas_viewport(cx, ids!(gc_hero_viewport));
        let gc_ctrls = ui.kit_graph_controls(cx, ids!(gc_hero_controls));
        gc_vp.set_scene(cx, sample_c1_comparison_scene(WorldPoint::ZERO));
        gc_vp.set_default_camera(CanvasCameraState::new(290.0, 122.0, 0.86));
        gc_vp.set_camera(cx, CanvasCameraState::new(290.0, 122.0, 0.86));
        gc_ctrls.sync_from_viewport(cx, &gc_vp);

        self.ng_doc = sample_c2_node_graph_document(WorldPoint::ZERO);
        self.ng_history.clear();
        self.ng_reject_moves = false;
        self.ng_next_edge_seq = 1;
        let ng = ui.kit_node_graph(cx, ids!(ng_hero));
        let ng_ctrls = ui.kit_graph_controls(cx, ids!(ng_controls));
        let _ = ng.set_document(cx, self.ng_doc.clone());
        ng.set_default_camera(CanvasCameraState::new(288.0, 154.0, 0.78));
        ng.set_camera(cx, CanvasCameraState::new(288.0, 154.0, 0.78));
        ng_ctrls.sync_from_node_graph(cx, &ng);
        ui.button(cx, ids!(ng_undo_btn)).set_disabled(cx, true);

        self.mm_doc = sample_c2_node_graph_document(WorldPoint::ZERO);
        let mm_graph = ui.kit_node_graph(cx, ids!(mm_graph));
        let mm = ui.kit_mini_map(cx, ids!(mm_hero));
        let _ = mm_graph.set_document(cx, self.mm_doc.clone());
        mm_graph.set_default_camera(CanvasCameraState::new(210.0, 138.0, 0.64));
        mm_graph.set_camera(cx, CanvasCameraState::new(210.0, 138.0, 0.64));
        mm.sync_from_node_graph(cx, &mm_graph);

        self.refresh_cv_status(cx, ui, "Ready (power-of-two rebased camera)");
        self.refresh_gc_status(cx, ui, "Ready (mouse & keyboard share dispatch)");
        self.refresh_ng_status(
            cx,
            ui,
            "Drag ports to connect, nodes to move, or marquee-select",
        );
        self.refresh_mm_status(
            cx,
            ui,
            "Click or drag minimap lens (one-way intent, 0 feedback)",
        );
    }

    fn refresh_cv_status(&self, cx: &mut Cx, ui: &WidgetRef, note: &str) {
        let cv = ui.kit_canvas_viewport(cx, ids!(cv_hero));
        let cam = cv.live_camera(cx);
        let probe = if self.cv_far_mode {
            WorldPoint::new(1_000_000_000.0, -500_000_000.0)
        } else {
            WorldPoint::ZERO
        };
        let live_err = cam
            .drawn_screen_via_f32(probe)
            .distance_to(cam.screen_at(probe));
        let pct = (cv.camera_state().zoom * 100.0).round() as u32;
        ui.label(cx, ids!(cv_hero_status)).set_text(
            cx,
            &format!(
                "canvas-viewport/zoom-anchor · Zoom: {pct}% · Rebased f32 Δ: {live_err:.4}px (max {:.4}px vs 32k {:.1}px) · {note}",
                self.comparison_max_rebased_lpx,
                self.comparison_fixed_1e9_lpx
            ),
        );
    }

    fn refresh_gc_status(&self, cx: &mut Cx, ui: &WidgetRef, note: &str) {
        let gc_ctrls = ui.kit_graph_controls(cx, ids!(gc_hero_controls));
        let st = gc_ctrls.state();
        let (total, mouse, key, rejected) = gc_ctrls.dispatch_counts();
        ui.label(cx, ids!(gc_hero_status)).set_text(
            cx,
            &format!(
                "graph-controls/keyboard-fit · Zoom: {} · Shared: {total} (Mouse: {mouse}, Key: {key}, Blocked: {rejected}) · FitSel: {} · {note}",
                st.format_zoom_label(),
                st.can_fit_selection()
            ),
        );
    }

    fn refresh_ng_status(&self, cx: &mut Cx, ui: &WidgetRef, note: &str) {
        let ng = ui.kit_node_graph(cx, ids!(ng_hero));
        ui.button(cx, ids!(ng_undo_btn))
            .set_disabled(cx, self.ng_history.is_empty());
        ui.label(cx, ids!(ng_hero_status)).set_text(
            cx,
            &format!(
                "node-graph/abort-revision · Rev: {} · History: {} · Nodes: {} · Edges: {} · Selected: {} · {note}",
                self.ng_doc.revision,
                self.ng_history.len(),
                self.ng_doc.nodes.len(),
                self.ng_doc.edges.len(),
                ng.selected_nodes().len(),
            ),
        );
    }

    fn refresh_mm_status(&self, cx: &mut Cx, ui: &WidgetRef, note: &str) {
        let mm = ui.kit_mini_map(cx, ids!(mm_hero));
        let mm_graph = ui.kit_node_graph(cx, ids!(mm_graph));
        let (intents, syncs) = mm.telemetry();
        let cam = mm_graph.camera_state();
        ui.label(cx, ids!(mm_hero_status)).set_text(
            cx,
            &format!(
                "mini-map/feedback-loop · Intents: {intents} · Syncs: {syncs} · Feedback: 0 · Pan: ({:.0},{:.0}) · {note}",
                cam.pan_x, cam.pan_y
            ),
        );
    }

    pub fn handle_actions(
        &mut self,
        cx: &mut Cx,
        ui: &WidgetRef,
        actions: &Actions,
    ) -> Option<String> {
        let cv = ui.kit_canvas_viewport(cx, ids!(cv_hero));
        if ui.button(cx, ids!(cv_zoom_tl_btn)).clicked(actions) {
            let r = cv.live_screen_rect(cx);
            let corner = ScreenPoint::new(r.x, r.y);
            let next_z = (cv.camera_state().zoom * 1.35).min(DEFAULT_MAX_VIEWPORT_ZOOM);
            let _ = cv.execute_command(
                cx,
                ViewportCommand::ZoomTo {
                    zoom: next_z,
                    anchor: Some(corner),
                },
            );
            self.refresh_cv_status(cx, ui, "Anchored zoom at Top-Left corner");
            return Some("CanvasViewport Top-Left anchor zoom".to_owned());
        }
        if ui.button(cx, ids!(cv_zoom_br_btn)).clicked(actions) {
            let r = cv.live_screen_rect(cx);
            let corner = ScreenPoint::new(r.x + r.w, r.y + r.h);
            let next_z = (cv.camera_state().zoom * 1.35).min(DEFAULT_MAX_VIEWPORT_ZOOM);
            let _ = cv.execute_command(
                cx,
                ViewportCommand::ZoomTo {
                    zoom: next_z,
                    anchor: Some(corner),
                },
            );
            self.refresh_cv_status(cx, ui, "Anchored zoom at Bottom-Right corner");
            return Some("CanvasViewport Bottom-Right anchor zoom".to_owned());
        }
        if ui.button(cx, ids!(cv_far_1e9_btn)).clicked(actions) {
            self.cv_far_mode = true;
            let far = WorldPoint::new(1_000_000_000.0, -500_000_000.0);
            cv.set_scene(cx, sample_c1_comparison_scene(far));
            let _ = cv.execute_command(cx, ViewportCommand::FitAll);
            self.refresh_cv_status(cx, ui, "Teleported to (10^9, -5*10^8)");
            return Some("Teleported CanvasViewport to ±10^9 world coords".to_owned());
        }
        if ui.button(cx, ids!(cv_fit_sel_btn)).clicked(actions) {
            let res = cv.execute_command(cx, ViewportCommand::FitSelection);
            let note = match res.map(|r| r.kind) {
                Some(ViewportChangeKind::FitSelection) => "Fitted selected nodes",
                _ => "No selection (defined no-op)",
            };
            self.refresh_cv_status(cx, ui, note);
            return Some(note.to_owned());
        }
        if ui.button(cx, ids!(cv_empty_btn)).clicked(actions) {
            self.cv_far_mode = false;
            cv.set_scene(cx, ViewportScene::default());
            let _ = cv.execute_command(cx, ViewportCommand::FitAll);
            self.refresh_cv_status(cx, ui, "Empty scene -> ResetEmpty");
            return Some("Empty CanvasViewport reset cleanly".to_owned());
        }
        if ui.button(cx, ids!(cv_restore_btn)).clicked(actions) {
            self.cv_far_mode = false;
            cv.set_scene(cx, sample_c1_comparison_scene(WorldPoint::ZERO));
            let _ = cv.execute_command(cx, ViewportCommand::FitAll);
            self.refresh_cv_status(cx, ui, "Restored origin scene");
            return Some("Restored CanvasViewport origin scene".to_owned());
        }
        if let Some(node_id) = cv.node_clicked(actions) {
            self.refresh_cv_status(cx, ui, &format!("Toggled node `{node_id}`"));
            return Some(format!("CanvasViewport clicked `{node_id}`"));
        }
        if cv.viewport_changed(actions).is_some() {
            self.refresh_cv_status(cx, ui, "Camera updated");
            return Some("CanvasViewport camera updated".to_owned());
        }

        let gc_vp = ui.kit_canvas_viewport(cx, ids!(gc_hero_viewport));
        let gc_ctrls = ui.kit_graph_controls(cx, ids!(gc_hero_controls));
        if ui.button(cx, ids!(gc_max_zoom_btn)).clicked(actions) {
            let _ = gc_vp.execute_command(
                cx,
                ViewportCommand::ZoomTo {
                    zoom: DEFAULT_MAX_VIEWPORT_ZOOM,
                    anchor: None,
                },
            );
            gc_ctrls.sync_from_viewport(cx, &gc_vp);
            self.refresh_gc_status(cx, ui, "At 400% max (Zoom In disabled)");
            return Some("GraphControls reached max zoom (Zoom In disabled)".to_owned());
        }
        if ui.button(cx, ids!(gc_min_zoom_btn)).clicked(actions) {
            let _ = gc_vp.execute_command(
                cx,
                ViewportCommand::ZoomTo {
                    zoom: DEFAULT_MIN_VIEWPORT_ZOOM,
                    anchor: None,
                },
            );
            gc_ctrls.sync_from_viewport(cx, &gc_vp);
            self.refresh_gc_status(cx, ui, "At 10% min (Zoom Out disabled)");
            return Some("GraphControls reached min zoom (Zoom Out disabled)".to_owned());
        }
        if ui.button(cx, ids!(gc_clear_sel_btn)).clicked(actions) {
            gc_vp.set_selected_ids(cx, &[]);
            gc_ctrls.sync_from_viewport(cx, &gc_vp);
            self.refresh_gc_status(cx, ui, "Selection cleared (Fit Selection disabled)");
            return Some("Cleared selection (Fit Selection disabled)".to_owned());
        }
        if ui.button(cx, ids!(gc_restore_btn)).clicked(actions) {
            gc_vp.set_scene(cx, sample_c1_comparison_scene(WorldPoint::ZERO));
            let _ = gc_vp.execute_command(cx, ViewportCommand::FitAll);
            gc_ctrls.sync_from_viewport(cx, &gc_vp);
            self.refresh_gc_status(cx, ui, "Restored scene & selection");
            return Some("Restored GraphControls demo scene".to_owned());
        }
        if let Some((cmd, reason)) = gc_ctrls.command_rejected(actions) {
            self.refresh_gc_status(cx, ui, &format!("Blocked {cmd:?} ({reason:?})"));
            return None;
        }
        if let Some(vc) = gc_ctrls.sync_actions(cx, actions, &gc_vp) {
            self.refresh_gc_status(cx, ui, &format!("Applied {:?}", vc.kind));
            return Some(format!("GraphControls applied {:?}", vc.kind));
        }
        if let Some(node_id) = gc_vp.node_clicked(actions) {
            gc_ctrls.sync_from_viewport(cx, &gc_vp);
            self.refresh_gc_status(cx, ui, &format!("Toggled `{node_id}`"));
            return Some(format!("GraphControls canvas toggled `{node_id}`"));
        }

        // K-042 NodeGraph page actions:
        let ng = ui.kit_node_graph(cx, ids!(ng_hero));
        let ng_ctrls = ui.kit_graph_controls(cx, ids!(ng_controls));
        if ui.button(cx, ids!(ng_sel3_btn)).clicked(actions) {
            ng.set_selected_nodes(
                cx,
                [
                    "n-source".to_owned(),
                    "n-norm".to_owned(),
                    "n-audit".to_owned(),
                ],
            );
            ng_ctrls.sync_from_node_graph(cx, &ng);
            self.refresh_ng_status(cx, ui, "Selected 3 nodes (drag for 1 atomic commit)");
            return Some("Selected 3 nodes in NodeGraph".to_owned());
        }
        if ui.button(cx, ids!(ng_reject_toggle_btn)).clicked(actions) {
            self.ng_reject_moves = !self.ng_reject_moves;
            let label = if self.ng_reject_moves {
                "Host Reject: ON"
            } else {
                "Host Reject: OFF"
            };
            ui.button(cx, ids!(ng_reject_toggle_btn))
                .set_text(cx, label);
            self.refresh_ng_status(cx, ui, label);
            return Some(format!("NodeGraph {label}"));
        }
        if ui.button(cx, ids!(ng_bump_rev_btn)).clicked(actions) {
            self.ng_doc.revision += 1;
            let aborted = ng.set_document(cx, self.ng_doc.clone());
            let note = if let Some((_, reason)) = aborted {
                format!("Aborted active preview ({reason:?}) · 0 history")
            } else {
                format!("External revision bumped to {}", self.ng_doc.revision)
            };
            self.refresh_ng_status(cx, ui, &note);
            return Some(note);
        }
        if ui.button(cx, ids!(ng_undo_btn)).clicked(actions) {
            if let Some(prev) = self.ng_history.pop() {
                self.ng_doc = prev;
                let _ = ng.set_document(cx, self.ng_doc.clone());
                ng_ctrls.sync_from_node_graph(cx, &ng);
                self.refresh_ng_status(cx, ui, "Undid last atomic commit");
                return Some("Undid last NodeGraph commit".to_owned());
            }
        }
        if ui.button(cx, ids!(ng_restore_btn)).clicked(actions) {
            self.ng_doc = sample_c2_node_graph_document(WorldPoint::ZERO);
            self.ng_history.clear();
            let _ = ng.set_document(cx, self.ng_doc.clone());
            let _ = ng.execute_viewport_command(cx, ViewportCommand::FitAll);
            ng_ctrls.sync_from_node_graph(cx, &ng);
            self.refresh_ng_status(cx, ui, "Restored deterministic DAG");
            return Some("Restored NodeGraph DAG".to_owned());
        }
        if let Some(commit) = ng.move_commit_requested(actions) {
            if self.ng_reject_moves {
                let _ = ng.reject_move(cx, "Rejected by host policy");
                self.refresh_ng_status(cx, ui, "Host rejected move (0 history)");
                return Some("NodeGraph host rejected move (0 history)".to_owned());
            }
            let snapshot = self.ng_doc.clone();
            if apply_move_commit_to_document(&mut self.ng_doc, &commit).is_ok() {
                self.ng_history.push(snapshot);
                let count = commit.targets.len();
                let _ = ng.accept_move(cx, commit.tx_id, self.ng_doc.clone());
                ng_ctrls.sync_from_node_graph(cx, &ng);
                let note = format!("Committed {count}-node move (+1 history)");
                self.refresh_ng_status(cx, ui, &note);
                return Some(note);
            }
        }
        if let Some(commit) = ng.connect_commit_requested(actions) {
            let snapshot = self.ng_doc.clone();
            let edge_id = format!("e-user-{}", self.ng_next_edge_seq);
            self.ng_next_edge_seq += 1;
            match apply_connect_commit_to_document(
                &mut self.ng_doc,
                GraphConnectRules::default(),
                &commit,
                edge_id,
            ) {
                Ok(eid) => {
                    self.ng_history.push(snapshot);
                    let _ = ng.set_document(cx, self.ng_doc.clone());
                    let note = format!("Connected `{eid}` (+1 history)");
                    self.refresh_ng_status(cx, ui, &note);
                    return Some(note);
                }
                Err(reason) => {
                    let note = format!("Connect rejected: {reason:?}");
                    self.refresh_ng_status(cx, ui, &note);
                    return Some(note);
                }
            }
        }
        if let Some((_, _, reason)) = ng.connect_rejected(actions) {
            let note = format!("Connect rejected: {reason:?}");
            self.refresh_ng_status(cx, ui, &note);
            return Some(note);
        }
        if let Some((_, reason)) = ng.transaction_aborted(actions) {
            let note = format!("Aborted ({reason:?}) · 0 history");
            self.refresh_ng_status(cx, ui, &note);
            return Some(note);
        }
        if let Some(eid) = ng.edge_selected(actions) {
            let note = format!("Selected edge `{eid}` (0 extra nodes)");
            self.refresh_ng_status(cx, ui, &note);
            return Some(note);
        }
        if let Some(ids) = ng.selection_changed(actions) {
            ng_ctrls.sync_from_node_graph(cx, &ng);
            let note = format!("Selected {} node(s)", ids.len());
            self.refresh_ng_status(cx, ui, &note);
            return Some(note);
        }
        if let Some(vc) = ng_ctrls.sync_node_graph_actions(cx, actions, &ng) {
            self.refresh_ng_status(cx, ui, &format!("Camera {:?}", vc.kind));
            return Some(format!("NodeGraph camera {:?}", vc.kind));
        }

        // K-043 MiniMap page actions:
        let mm_graph = ui.kit_node_graph(cx, ids!(mm_graph));
        let mm = ui.kit_mini_map(cx, ids!(mm_hero));
        if ui.button(cx, ids!(mm_far_btn)).clicked(actions) {
            self.mm_doc =
                sample_c2_node_graph_document(WorldPoint::new(1_000_000_000.0, -500_000_000.0));
            let _ = mm_graph.set_document(cx, self.mm_doc.clone());
            let _ = mm_graph.execute_viewport_command(cx, ViewportCommand::FitAll);
            mm.sync_from_node_graph(cx, &mm_graph);
            self.refresh_mm_status(cx, ui, "Teleported to (10^9, -5*10^8)");
            return Some("MiniMap teleported to ±10^9".to_owned());
        }
        if ui.button(cx, ids!(mm_empty_btn)).clicked(actions) {
            self.mm_doc = NodeGraphDocument::default();
            let _ = mm_graph.set_document(cx, self.mm_doc.clone());
            let _ = mm_graph.execute_viewport_command(cx, ViewportCommand::Reset);
            mm.sync_from_node_graph(cx, &mm_graph);
            self.refresh_mm_status(cx, ui, "Shrunk to empty graph");
            return Some("MiniMap shrunk to empty graph".to_owned());
        }
        if ui.button(cx, ids!(mm_restore_btn)).clicked(actions) {
            self.mm_doc = sample_c2_node_graph_document(WorldPoint::ZERO);
            let _ = mm_graph.set_document(cx, self.mm_doc.clone());
            let _ = mm_graph.execute_viewport_command(cx, ViewportCommand::FitAll);
            mm.sync_from_node_graph(cx, &mm_graph);
            self.refresh_mm_status(cx, ui, "Restored DAG");
            return Some("MiniMap restored DAG".to_owned());
        }
        if mm.sync_node_graph_actions(cx, actions, &mm_graph) {
            self.refresh_mm_status(cx, ui, "Navigated via minimap (0 reverse actions)");
            return Some("MiniMap one-way navigation applied".to_owned());
        }
        if mm_graph.viewport_changed(actions).is_some()
            || mm_graph.selection_changed(actions).is_some()
        {
            self.refresh_mm_status(cx, ui, "Projected main graph change");
            return Some("MiniMap projected main graph update".to_owned());
        }

        None
    }
}
