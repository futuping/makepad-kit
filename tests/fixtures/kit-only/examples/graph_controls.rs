//! Standalone external consumer exercising `makepad-kit` `graph` C1 controls solo
//! (`--no-default-features --features graph`: `K-041 KitCanvasViewport` power-of-two rebased
//! camera, 4-corner anchor zoom, `±10^9` world roundtrip, `0×0` finite matrix, nested-panel
//! hit-vs-draw parity, and `K-044 KitGraphControls` shared mouse/keyboard dispatch + text-input guard).
pub use makepad_kit::makepad_widgets;
use makepad_kit::prelude::*;

kit_app_main!(App);

script_mod! {
    use mod.prelude.widgets.*
    use mod.kit.*

    startup() do #(App::script_component(vm)){
        ui: Root{
            main_window := Window{
                window.title: "Makepad Kit — Graph Camera & Controls Fixture (C1)"
                window.inner_size: vec2(960, 660)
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
                        header_title := KitLabelTitle{ text: "Graph Camera & Controls Fixture · C1" }
                        View{ width: Fill height: 1 }
                        restore_btn := KitButtonOutline{
                            height: 28 draw_bg.border_radius: 8.0 text: "Restore Scene"
                        }
                        toggle_theme := KitButtonOutline{
                            height: 28 draw_bg.border_radius: 8.0 text: "Toggle theme"
                        }
                    }

                    View{
                        width: Fill height: Fit flow: Right align: Align{ y: 0.5 } spacing: 10
                        clip_x: false clip_y: false
                        controls := KitGraphControls{
                            a11y_name: "Fixture graph controls"
                        }
                        note_input := KitTextInput{
                            width: 240
                            a11y_name: "Graph note input"
                            empty_text: "Type + - 0 f s here..."
                        }
                        blur_focus_btn := KitButtonOutline{
                            height: 28 draw_bg.border_radius: 8.0 text: "Canvas Focus"
                        }
                    }

                    View{
                        width: Fill height: Fit flow: Right align: Align{ y: 0.5 } spacing: 6
                        clip_x: false clip_y: false
                        corners_btn := KitButtonOutline{
                            height: 28 draw_bg.border_radius: 8.0 text: "Zoom Corners"
                        }
                        far_btn := KitButtonOutline{
                            height: 28 draw_bg.border_radius: 8.0 text: "Teleport 10^9"
                        }
                        collapse_btn := KitButtonOutline{
                            height: 28 draw_bg.border_radius: 8.0 text: "Collapse 0x0"
                        }
                        expand_btn := KitButtonOutline{
                            height: 28 draw_bg.border_radius: 8.0 text: "Expand View"
                        }
                        max_zoom_btn := KitButtonOutline{
                            height: 28 draw_bg.border_radius: 8.0 text: "Max Zoom"
                        }
                        min_zoom_btn := KitButtonOutline{
                            height: 28 draw_bg.border_radius: 8.0 text: "Min Zoom"
                        }
                        clear_sel_btn := KitButtonOutline{
                            height: 28 draw_bg.border_radius: 8.0 text: "Clear Sel"
                        }
                        empty_btn := KitButtonOutline{
                            height: 28 draw_bg.border_radius: 8.0 text: "Empty Scene"
                        }
                    }

                    View{
                        width: Fill height: Fit flow: Right align: Align{ y: 0.5 } spacing: 14
                        clip_x: false clip_y: false
                        cam_status := KitLabelCaption{ text: "Cam: zoom=100% pan=(0.0,0.0) kind=Init" }
                        dispatch_status := KitLabelCaption{ text: "Dispatch: shared=0 mouse=0 key=0 blocked=0" }
                    }
                    View{
                        width: Fill height: Fit flow: Right align: Align{ y: 0.5 } spacing: 14
                        clip_x: false clip_y: false
                        precision_status := KitLabelCaption{ text: "Precision: finite=true rebased_ok=true corner_ok=true" }
                        hit_status := KitLabelCaption{ text: "Hit: last=none norm_center=(0.0,0.0)" }
                    }

                    KitDivider{}

                    // Nested split layout (`left_rail` + offset `canvas_pane`) so viewport origin != (0, 0):
                    View{
                        width: Fill height: 430 flow: Right spacing: 12
                        clip_x: false clip_y: false

                        RoundedView{
                            width: 156 height: Fill flow: Down padding: 12 spacing: 8
                            draw_bg +: {
                                color: mod.kit.palette.card
                                border_color: mod.kit.palette.border
                                border_size: 1.0
                                border_radius: 10.0
                            }
                            KitLabel{ text: "Nested Offset Rail" }
                            KitLabelCaption{
                                width: Fill
                                text: "Offsets `KitCanvasViewport` origin away from `(0, 0)` to verify 1:1 hit-vs-draw alignment."
                            }
                            echo_status := KitLabelCaption{ text: "Echoes: 0" }
                        }

                        canvas_holder := View{
                            width: Fill height: Fill
                            padding: Inset{left: 8 top: 6 right: 4 bottom: 4}
                            clip_x: false clip_y: false
                            viewport := KitCanvasViewport{
                                width: Fill
                                height: Fill
                                a11y_name: "Pipeline canvas viewport"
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
    far_mode: bool,
    #[rust]
    corner_drift_ok: bool,
    #[rust]
    last_kind: String,
    #[rust]
    last_clicked_node: String,
}

impl App {
    fn init_demo(&mut self, cx: &mut Cx) {
        self.applying_programmatic = true;
        self.far_mode = false;
        self.corner_drift_ok = true;
        self.last_kind = "Fit".to_owned();
        self.last_clicked_node = "none".to_owned();

        let vp = self.ui.kit_canvas_viewport(cx, ids!(viewport));
        let ctrls = self.ui.kit_graph_controls(cx, ids!(controls));
        vp.set_scene(cx, sample_c1_comparison_scene(WorldPoint::ZERO));
        vp.set_default_camera(CanvasCameraState::new(340.0, 200.0, 0.95));
        vp.set_camera(cx, CanvasCameraState::new(340.0, 200.0, 0.95));
        ctrls.sync_from_viewport(cx, &vp);
        self.applying_programmatic = false;
        self.sync_status(cx);
    }

    fn sync_status(&self, cx: &mut Cx) {
        let vp = self.ui.kit_canvas_viewport(cx, ids!(viewport));
        let ctrls = self.ui.kit_graph_controls(cx, ids!(controls));
        let cam_st = vp.camera_state();
        let pct = (cam_st.zoom * 100.0).round() as u32;
        self.ui.label(cx, ids!(cam_status)).set_text(
            cx,
            &format!(
                "Cam: zoom={pct}% pan=({:.1},{:.1}) kind={}",
                cam_st.pan_x, cam_st.pan_y, self.last_kind
            ),
        );

        let (shared, mouse, key, blocked) = ctrls.dispatch_counts();
        self.ui.label(cx, ids!(dispatch_status)).set_text(
            cx,
            &format!("Dispatch: shared={shared} mouse={mouse} key={key} blocked={blocked}"),
        );

        let live_cam = vp.live_camera(cx);
        let probe = if self.far_mode {
            WorldPoint::new(1_000_000_000.0, -500_000_000.0)
        } else {
            WorldPoint::ZERO
        };
        let err = live_cam
            .drawn_screen_via_f32(probe)
            .distance_to(live_cam.screen_at(probe));
        let report = compare_rebased_vs_fixed_origin_32768();
        let rebased_ok = err <= 1.0 / 16.0
            && report.rebased_max_err_lpx <= 1.0 / 16.0
            && report.fixed_32k_err_at_1e9_1x_lpx >= 32.0;
        self.ui.label(cx, ids!(precision_status)).set_text(
            cx,
            &format!(
                "Precision: finite={} rebased_ok={rebased_ok} corner_ok={}",
                vp.last_matrix_is_finite(),
                self.corner_drift_ok
            ),
        );

        let (nx, ny) = vp
            .node_screen_rect(cx, "n-norm")
            .map_or((0.0, 0.0), |r| (r.x + r.w * 0.5, r.y + r.h * 0.5));
        self.ui.label(cx, ids!(hit_status)).set_text(
            cx,
            &format!(
                "Hit: last={} norm_center=({nx:.2},{ny:.2})",
                self.last_clicked_node
            ),
        );
        self.ui
            .label(cx, ids!(echo_status))
            .set_text(cx, &format!("Echoes: {}", self.echoes));
    }
}

impl MatchEvent for App {
    fn handle_actions(&mut self, cx: &mut Cx, actions: &Actions) {
        if self.applying_programmatic {
            let vp = self.ui.kit_canvas_viewport(cx, ids!(viewport));
            if vp.viewport_changed(actions).is_some() {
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

        let vp = self.ui.kit_canvas_viewport(cx, ids!(viewport));
        let ctrls = self.ui.kit_graph_controls(cx, ids!(controls));

        if self.ui.button(cx, ids!(blur_focus_btn)).clicked(actions) {
            cx.set_key_focus(Area::Empty);
            self.sync_status(cx);
            return;
        }
        if self.ui.button(cx, ids!(restore_btn)).clicked(actions) {
            self.applying_programmatic = true;
            self.far_mode = false;
            vp.set_scene(cx, sample_c1_comparison_scene(WorldPoint::ZERO));
            self.applying_programmatic = false;
            if let Some(vc) = vp.execute_command(cx, ViewportCommand::FitAll) {
                self.last_kind = format!("{:?}", vc.kind);
            }
            ctrls.sync_from_viewport(cx, &vp);
            self.sync_status(cx);
            return;
        }
        if self.ui.button(cx, ids!(corners_btn)).clicked(actions) {
            let r = vp.live_screen_rect(cx);
            let saved = vp.camera_state();
            let mut all_ok = r.w > 10.0 && r.h > 10.0;
            for corner in [
                ScreenPoint::new(r.x, r.y),
                ScreenPoint::new(r.x + r.w, r.y),
                ScreenPoint::new(r.x, r.y + r.h),
                ScreenPoint::new(r.x + r.w, r.y + r.h),
            ] {
                let w0 = vp.world_at_screen(cx, corner);
                let _ = vp.execute_command(
                    cx,
                    ViewportCommand::ZoomTo {
                        zoom: 1.65,
                        anchor: Some(corner),
                    },
                );
                let w1 = vp.world_at_screen(cx, corner);
                if w0.distance_to(w1) >= 1e-6 {
                    all_ok = false;
                }
                self.applying_programmatic = true;
                vp.set_camera(cx, saved);
                self.applying_programmatic = false;
            }
            self.corner_drift_ok = all_ok;
            self.last_kind = "CornerAnchorVerified".to_owned();
            ctrls.sync_from_viewport(cx, &vp);
            self.sync_status(cx);
            return;
        }
        if self.ui.button(cx, ids!(far_btn)).clicked(actions) {
            self.applying_programmatic = true;
            self.far_mode = true;
            let far = WorldPoint::new(1_000_000_000.0, -500_000_000.0);
            vp.set_scene(cx, sample_c1_comparison_scene(far));
            self.applying_programmatic = false;
            if let Some(vc) = vp.execute_command(cx, ViewportCommand::FitAll) {
                self.last_kind = format!("{:?}", vc.kind);
            }
            ctrls.sync_from_viewport(cx, &vp);
            self.sync_status(cx);
            return;
        }
        if self.ui.button(cx, ids!(collapse_btn)).clicked(actions) {
            vp.set_size_override(cx, Some((0.0, 0.0)));
            let _ = vp.execute_command(cx, ViewportCommand::FitAll);
            self.last_kind = "Collapsed0x0".to_owned();
            self.sync_status(cx);
            return;
        }
        if self.ui.button(cx, ids!(expand_btn)).clicked(actions) {
            vp.set_size_override(cx, None);
            if let Some(vc) = vp.execute_command(cx, ViewportCommand::FitAll) {
                self.last_kind = format!("{:?}", vc.kind);
            }
            ctrls.sync_from_viewport(cx, &vp);
            self.sync_status(cx);
            return;
        }
        if self.ui.button(cx, ids!(max_zoom_btn)).clicked(actions) {
            if let Some(vc) = vp.execute_command(
                cx,
                ViewportCommand::ZoomTo {
                    zoom: DEFAULT_MAX_VIEWPORT_ZOOM,
                    anchor: None,
                },
            ) {
                self.last_kind = format!("{:?}", vc.kind);
            }
            ctrls.sync_from_viewport(cx, &vp);
            self.sync_status(cx);
            return;
        }
        if self.ui.button(cx, ids!(min_zoom_btn)).clicked(actions) {
            if let Some(vc) = vp.execute_command(
                cx,
                ViewportCommand::ZoomTo {
                    zoom: DEFAULT_MIN_VIEWPORT_ZOOM,
                    anchor: None,
                },
            ) {
                self.last_kind = format!("{:?}", vc.kind);
            }
            ctrls.sync_from_viewport(cx, &vp);
            self.sync_status(cx);
            return;
        }
        if self.ui.button(cx, ids!(clear_sel_btn)).clicked(actions) {
            self.applying_programmatic = true;
            vp.set_selected_ids(cx, &[]);
            self.applying_programmatic = false;
            self.last_kind = "ClearedSelection".to_owned();
            ctrls.sync_from_viewport(cx, &vp);
            self.sync_status(cx);
            return;
        }
        if self.ui.button(cx, ids!(empty_btn)).clicked(actions) {
            self.applying_programmatic = true;
            self.far_mode = false;
            vp.set_scene(cx, ViewportScene::default());
            self.applying_programmatic = false;
            self.last_kind = "SceneCleared".to_owned();
            ctrls.sync_from_viewport(cx, &vp);
            self.sync_status(cx);
            return;
        }

        if let Some((_, reason)) = ctrls.command_rejected(actions) {
            self.last_kind = format!("Blocked({reason:?})");
            self.sync_status(cx);
            return;
        }
        if let Some(vc) = ctrls.sync_actions(cx, actions, &vp) {
            self.last_kind = format!("{:?}", vc.kind);
            self.sync_status(cx);
            return;
        }
        if let Some(node_id) = vp.node_clicked(actions) {
            self.last_clicked_node = node_id;
            ctrls.sync_from_viewport(cx, &vp);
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
            // Keep live post-layout `n-norm` center & matrix finiteness readout fresh after layout passes.
            self.sync_status(cx);
        }
    }
}
