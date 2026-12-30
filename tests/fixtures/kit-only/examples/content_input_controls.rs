//! Standalone external consumer for `v0.5` Batch `D3` (`--features feedback,dropzone`!):
//! `K-055 KitSkeleton` (`KitSkeletonRegion`) and `K-056 KitFileDrop`.

pub use makepad_kit::makepad_widgets;
use makepad_kit::prelude::*;

kit_app_main!(App);

script_mod! {
    use mod.prelude.widgets.*
    use mod.kit.*

    startup() do #(App::script_component(vm)){
        ui: Root{
            main_window := Window{
                window.title: "Makepad Kit — Skeleton & FileDrop (v0.5 D3)"
                window.inner_size: vec2(1120, 740)
                pass.clear_color: mod.kit.palette.surface
                body +: {
                    padding: 18
                    flow: Down
                    spacing: 12
                    clip_x: false
                    clip_y: false

                    View{
                        width: Fill height: Fit flow: Right align: Align{ y: 0.5 } spacing: 8
                        clip_x: false clip_y: false
                        KitLabelTitle{ text: "Skeleton & FileDrop · v0.5 D3" }
                        View{ width: Fill height: 1 }
                        toggle_theme := KitButtonOutline{
                            height: 28 draw_bg.border_radius: 8.0 text: "Toggle theme"
                        }
                    }

                    View{
                        width: Fill height: Fit flow: Right{ wrap: true } align: Align{ y: 0.5 } spacing: 8
                        clip_x: false clip_y: false
                        sk_fast_btn := KitButtonOutline{
                            height: 28 draw_bg.border_radius: 8.0 text: "Fast 60ms"
                        }
                        sk_slow_btn := KitButtonOutline{
                            height: 28 draw_bg.border_radius: 8.0 text: "Slow 150ms"
                        }
                        sk_loaded_btn := KitButtonOutline{
                            height: 28 draw_bg.border_radius: 8.0 text: "Resolve Loaded"
                        }
                        sk_empty_btn := KitButtonOutline{
                            height: 28 draw_bg.border_radius: 8.0 text: "Resolve Empty"
                        }
                        sk_err_btn := KitButtonOutline{
                            height: 28 draw_bg.border_radius: 8.0 text: "Resolve Error"
                        }
                        sk_rm_btn := KitButtonOutline{
                            height: 28 draw_bg.border_radius: 8.0 text: "Toggle Motion"
                        }
                        fd_drag_btn := KitButtonOutline{
                            height: 28 draw_bg.border_radius: 8.0 text: "Drop Mixed"
                        }
                        fd_pick_btn := KitButtonOutline{
                            height: 28 draw_bg.border_radius: 8.0 text: "Pick Mixed"
                        }
                        fd_nested_btn := KitButtonOutline{
                            height: 28 draw_bg.border_radius: 8.0 text: "Nested Drop"
                        }
                        fd_cancel_btn := KitButtonOutline{
                            height: 28 draw_bg.border_radius: 8.0 text: "Cancel Picker"
                        }
                        fd_nodrag_btn := KitButtonOutline{
                            height: 28 draw_bg.border_radius: 8.0 text: "No-Drag Mode"
                        }
                        reset_all_btn := KitButtonGhost{
                            height: 28 draw_bg.border_radius: 8.0 text: "Reset All"
                        }
                    }

                    View{
                        width: Fill height: Fit flow: Right spacing: 16
                        clip_x: false clip_y: false

                        RoundedView{
                            width: 440 height: Fit flow: Down padding: 14 spacing: 12
                            clip_x: false clip_y: false
                            draw_bg +: {
                                color_dither: 0.0
                                color: mod.kit.palette.popover
                                border_color: mod.kit.palette.popover_stroke
                                border_size: 1.0
                                border_radius: 12.0
                            }
                            KitLabel{ text: "Async Telemetry Card (K-055)" }
                            sk_region := KitSkeletonRegion{
                                width: Fill
                                reserved_height: 112.0
                                anti_flash_delay_ms: 120
                                a11y_name: "Telemetry metrics loading card"

                                skeleton_slot +: {
                                    spacing: 10.0
                                    View{
                                        width: Fill height: Fit flow: Right align: Align{ y: 0.5 } spacing: 10
                                        clip_x: false clip_y: false
                                        KitSkeletonCircle{}
                                        View{
                                            width: Fill height: Fit flow: Down spacing: 8
                                            clip_x: false clip_y: false
                                            KitSkeletonText{ width: 220.0 }
                                            KitSkeletonText{ width: 150.0 }
                                        }
                                    }
                                    KitSkeleton{ width: Fill height: 36.0 border_radius: 8.0 }
                                }

                                content_slot +: {
                                    spacing: 6.0
                                    sk_title := KitLabel{ text: "Cluster us-east-1a · Healthy" }
                                    sk_desc := KitLabelCaption{
                                        width: Fill
                                        text: "1,420 req/s · p95 14.2ms · 0 active incidents."
                                    }
                                }
                            }
                            anchor_probe := KitButtonSecondary{
                                height: 28 draw_bg.border_radius: 8.0 text: "Downstream Anchor Probe"
                            }
                        }

                        RoundedView{
                            width: Fill height: Fit flow: Down padding: 14 spacing: 10
                            clip_x: false clip_y: false
                            draw_bg +: {
                                color_dither: 0.0
                                color: mod.kit.palette.popover
                                border_color: mod.kit.palette.popover_stroke
                                border_size: 1.0
                                border_radius: 12.0
                            }
                            fd_outer := KitFileDrop{
                                width: Fill
                                zone_id: "kit-outer-drop"
                                title: "Outer dataset intake (K-056)"
                                hint: "CSV, JSON, Parquet, PNG · max 10.00 MiB"
                                drop_box +: {
                                    nested_slot +: {
                                        fd_inner := KitFileDrop{
                                            width: Fill
                                            zone_id: "kit-inner-drop"
                                            title: "Nested attachment drop zone"
                                            hint: "Claims shared drop event once"
                                            button_text: "Choose nested..."
                                        }
                                    }
                                }
                            }
                        }
                    }

                    sk_status := KitLabelCaption{ width: Fill text: "Skeleton: pending" }
                    fd_status := KitLabelCaption{ width: Fill text: "FileDrop: pending" }
                    echo_status := KitLabelCaption{ width: Fill text: "Echoes: 0" }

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
    sk_epoch: u64,
    #[rust]
    sk_rm: bool,
    #[rust]
    fd_seq: u64,
    #[rust]
    fd_drag_snapshot: Option<(Vec<FileDescriptor>, Vec<RejectedFileEntry>)>,
    #[rust]
    fd_parity: bool,
    #[rust]
    fd_nested_once: bool,
}

impl App {
    fn sample_mixed_files() -> Vec<FileDescriptor> {
        vec![
            FileDescriptor::new("f-csv", "events_2026.csv", "text/csv", 256_000),
            FileDescriptor::new(
                "f-big",
                "dump_too_large.parquet",
                "application/octet-stream",
                22 * 1024 * 1024,
            ),
            FileDescriptor::new("f-exe", "script.exe", "application/x-msdownload", 4_096),
            FileDescriptor::new("f-json", "manifest.json", "application/json", 8_192),
        ]
    }

    fn init_demo(&mut self, cx: &mut Cx) {
        self.applying_programmatic = true;
        self.sk_rm = false;
        self.fd_seq = 200;
        self.fd_drag_snapshot = None;
        self.fd_parity = false;
        self.fd_nested_once = false;

        let reg = self.ui.kit_skeleton_region(cx, ids!(sk_region));
        reg.set_reduced_motion(cx, true);
        self.sk_rm = true;
        self.sk_epoch = reg.begin_request(cx);
        let _ = reg.advance_time_ms(cx, 150);

        let outer = self.ui.kit_file_drop(cx, ids!(fd_outer));
        let inner = self.ui.kit_file_drop(cx, ids!(fd_inner));
        outer.set_drag_enabled(cx, true);
        outer.clear_all(cx);
        inner.clear_all(cx);

        self.applying_programmatic = false;
        self.sync_status(cx);
    }

    fn sync_status(&self, cx: &mut Cx) {
        let reg = self.ui.kit_skeleton_region(cx, ids!(sk_region));
        self.ui.label(cx, ids!(sk_status)).set_text(
            cx,
            &format!(
                "Skeleton: phase={:?} flashes={} rm={}",
                reg.phase(),
                reg.skeleton_flash_count(),
                self.sk_rm
            ),
        );

        let outer = self.ui.kit_file_drop(cx, ids!(fd_outer));
        let inner = self.ui.kit_file_drop(cx, ids!(fd_inner));
        self.ui.label(cx, ids!(fd_status)).set_text(
            cx,
            &format!(
                "FileDrop: outer_ok={} outer_rej={} inner_ok={} cancels={} drag={} parity={} nested_once={}",
                outer.accepted_files().len(),
                outer.last_rejections().len(),
                inner.accepted_files().len(),
                outer.picker_cancel_count(),
                outer.is_drag_enabled(),
                self.fd_parity,
                self.fd_nested_once,
            ),
        );
        self.ui
            .label(cx, ids!(echo_status))
            .set_text(cx, &format!("Echoes: {}", self.echoes));
    }

    fn handle_actions(&mut self, cx: &mut Cx, actions: &Actions) {
        if self.ui.button(cx, ids!(toggle_theme)).clicked(actions) {
            let next = match base_theme(cx) {
                BaseTheme::Light => BaseTheme::Dark,
                _ => BaseTheme::Light,
            };
            set_base_theme(cx, next);
            cx.request_style_reload();
            return;
        }
        if self.ui.button(cx, ids!(reset_all_btn)).clicked(actions) {
            self.init_demo(cx);
            let _ = self.ui.kit_file_drop(cx, ids!(fd_outer)).receive_intake(
                cx,
                FileIntakeSource::DragAndDrop,
                Self::sample_mixed_files(),
                None,
            );
            self.sync_status(cx);
            return;
        }

        let reg = self.ui.kit_skeleton_region(cx, ids!(sk_region));
        if self.ui.button(cx, ids!(sk_fast_btn)).clicked(actions) {
            let ep = reg.begin_request(cx);
            let _ = reg.advance_time_ms(cx, 60);
            let _ = reg.resolve_loaded(cx, ep);
            self.sk_epoch = ep;
            self.ui
                .label(cx, ids!(sk_title))
                .set_text(cx, "Fast 60ms cache hit");
            self.sync_status(cx);
            return;
        }
        if self.ui.button(cx, ids!(sk_slow_btn)).clicked(actions) {
            self.sk_epoch = reg.begin_request(cx);
            let _ = reg.advance_time_ms(cx, 150);
            self.sync_status(cx);
            return;
        }
        if self.ui.button(cx, ids!(sk_loaded_btn)).clicked(actions) {
            let _ = reg.resolve_loaded(cx, self.sk_epoch);
            self.ui
                .label(cx, ids!(sk_title))
                .set_text(cx, "Cluster us-east-1a · Healthy");
            self.sync_status(cx);
            return;
        }
        if self.ui.button(cx, ids!(sk_empty_btn)).clicked(actions) {
            let _ = reg.resolve_empty(cx, self.sk_epoch);
            self.ui
                .label(cx, ids!(sk_title))
                .set_text(cx, "No telemetry records found");
            self.sync_status(cx);
            return;
        }
        if self.ui.button(cx, ids!(sk_err_btn)).clicked(actions) {
            let _ = reg.resolve_error(cx, self.sk_epoch);
            self.ui
                .label(cx, ids!(sk_title))
                .set_text(cx, "504 Telemetry Timeout");
            self.sync_status(cx);
            return;
        }
        if self.ui.button(cx, ids!(sk_rm_btn)).clicked(actions) {
            self.sk_rm = !self.sk_rm;
            reg.set_reduced_motion(cx, self.sk_rm);
            self.sync_status(cx);
            return;
        }

        let outer = self.ui.kit_file_drop(cx, ids!(fd_outer));
        let inner = self.ui.kit_file_drop(cx, ids!(fd_inner));

        if self.ui.button(cx, ids!(fd_drag_btn)).clicked(actions) {
            outer.clear_all(cx);
            let rep = outer.receive_intake(
                cx,
                FileIntakeSource::DragAndDrop,
                Self::sample_mixed_files(),
                None,
            );
            self.fd_drag_snapshot = Some((rep.accepted, rep.rejected));
            self.sync_status(cx);
            return;
        }
        if self.ui.button(cx, ids!(fd_pick_btn)).clicked(actions) || outer.picker_requested(actions)
        {
            outer.clear_all(cx);
            let rep = outer.receive_intake(
                cx,
                FileIntakeSource::KeyboardOrButtonPicker,
                Self::sample_mixed_files(),
                None,
            );
            if let Some((ref d_ok, ref d_rej)) = self.fd_drag_snapshot {
                self.fd_parity = d_ok == &rep.accepted && d_rej == &rep.rejected;
            }
            self.sync_status(cx);
            return;
        }
        if self.ui.button(cx, ids!(fd_nested_btn)).clicked(actions)
            || inner.picker_requested(actions)
        {
            self.fd_seq += 1;
            let seq = self.fd_seq;
            let batch = vec![FileDescriptor::new(
                format!("nest-{seq}"),
                format!("nested_{seq}.png"),
                "image/png",
                16_384,
            )];
            let r_in =
                inner.receive_intake(cx, FileIntakeSource::DragAndDrop, batch.clone(), Some(seq));
            let r_out = outer.receive_intake(cx, FileIntakeSource::DragAndDrop, batch, Some(seq));
            self.fd_nested_once = r_in.accepted.len() == 1
                && r_out.ignored_nested_duplicate
                && r_out.accepted.is_empty();
            self.sync_status(cx);
            return;
        }
        if self.ui.button(cx, ids!(fd_cancel_btn)).clicked(actions) {
            outer.cancel_file_picker(cx);
            self.sync_status(cx);
            return;
        }
        if self.ui.button(cx, ids!(fd_nodrag_btn)).clicked(actions) {
            let next = !outer.is_drag_enabled();
            outer.set_drag_enabled(cx, next);
            self.sync_status(cx);
            return;
        }
        if outer.file_removed(actions).is_some() || inner.file_removed(actions).is_some() {
            if self.applying_programmatic {
                self.echoes += 1;
            }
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
        if !self.seeded {
            self.seeded = true;
            self.init_demo(cx);
        }
        let actions = cx.capture_actions(|cx| {
            self.ui.handle_event(cx, event, &mut Scope::empty());
        });
        if !actions.is_empty() {
            self.handle_actions(cx, &actions);
        }
    }
}
