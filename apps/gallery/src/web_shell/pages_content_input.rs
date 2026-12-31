//! Portal showcase pages for `v0.5` Batch `D3` (`feedback` + `dropzone` features):
//! `K-055 KitSkeleton` (`#skeleton`) and `K-056 KitFileDrop` (`#file-drop`).

use makepad_kit::makepad_widgets::*;
#[cfg(any(feature = "feedback", feature = "dropzone"))]
use makepad_kit::prelude::*;

#[cfg(feature = "feedback")]
mod skel_page_script {
    use makepad_kit::makepad_widgets::*;
    pub fn install(vm: &mut ScriptVm) {
        vm.eval(script! {
            use mod.prelude.widgets.*
            use mod.widgets.*
            use mod.kit.*
            use mod.web.*
            use mod.web_ui.*

            mod.web_pages = mod.web_pages || {}
            mod.web_pages.SkeletonPage = FlowView{
                width: Fill height: Fit flow: Down spacing: 20

                ShowcaseFigure{
                    PreviewStage{
                        FlowView{
                            width: Fill height: Fit flow: Down spacing: 12

                            FlowView{
                                width: Fill height: Fit flow: Right{ wrap: true } align: Align{ y: 0.5 } spacing: 8
                                skp_slow_btn := KitButton{
                                    height: 28 draw_bg.border_radius: 8.0 text: "Slow Load (150ms -> Skeleton)"
                                }
                                skp_fast_btn := KitButtonOutline{
                                    height: 28 draw_bg.border_radius: 8.0 text: "Fast Load (60ms Anti-Flash)"
                                }
                                skp_resolve_ok_btn := KitButtonOutline{
                                    height: 28 draw_bg.border_radius: 8.0 text: "Resolve Loaded"
                                }
                                skp_resolve_empty_btn := KitButtonOutline{
                                    height: 28 draw_bg.border_radius: 8.0 text: "Resolve Empty"
                                }
                                skp_resolve_err_btn := KitButtonOutline{
                                    height: 28 draw_bg.border_radius: 8.0 text: "Resolve Error"
                                }
                                skp_rm_btn := KitButtonGhost{
                                    height: 28 draw_bg.border_radius: 8.0 text: "Toggle Reduced Motion"
                                }
                            }

                            RoundedView{
                                width: Fill
                                height: Fit
                                padding: 14
                                clip_x: false
                                clip_y: false
                                draw_bg +: {
                                    color_dither: 0.0
                                    color: mod.kit.palette.card
                                    border_color: mod.kit.palette.card_stroke
                                    border_size: 1.0
                                    border_radius: 12.0
                                }

                                skp_region := KitSkeletonRegion{
                                    width: Fill
                                    reserved_height: 108.0
                                    anti_flash_delay_ms: 120
                                    a11y_name: "Deployment telemetry summary"

                                    skeleton_slot +: {
                                        spacing: 10.0
                                        FlowView{
                                            width: Fill height: Fit flow: Right align: Align{ y: 0.5 } spacing: 12
                                            skp_av := KitSkeletonCircle{}
                                            FlowView{
                                                width: Fill height: Fit flow: Down spacing: 8
                                                skp_t1 := KitSkeletonText{ width: 240.0 }
                                                skp_t2 := KitSkeletonText{ width: 170.0 }
                                            }
                                        }
                                        skp_t3 := KitSkeleton{ width: Fill height: 34.0 border_radius: 8.0 }
                                    }

                                    content_slot +: {
                                        spacing: 6.0
                                        skp_content_title := KitLabel{
                                            text: "Cluster us-east-1a · Healthy (99.98% uptime)"
                                        }
                                        skp_content_body := KitLabelCaption{
                                            width: Fill
                                            text: "1,420 req/s · p95 latency 14.2 ms · 0 active incidents across 12 shards."
                                        }
                                        skp_content_meta := KitLabelCaption{
                                            width: Fill
                                            text: "Reserved box height stays 108.0 px across Skeleton, Loaded, Empty, and Error."
                                        }
                                    }
                                }
                            }

                            skp_anchor_below := KitLabelCaption{
                                width: Fill
                                text: "skeleton/layout-stability · Phase: ShowingSkeleton · BoxH: 108.0px · Flashes: 1 · ReducedMotion: false"
                            }
                        }
                    }
                    CodeTray{
                        CodeNums{ text: " 1\n 2\n 3\n 4\n 5\n 6\n 7\n 8\n 9\n10\n11" }
                        CodeBody{
                            text: "// Cargo.toml: makepad-kit = { ..., features = [\"feedback\"] }\nuse mod.kit.*\n\nregion := KitSkeletonRegion{\n    reserved_height: 108.0\n    anti_flash_delay_ms: 120\n    skeleton_slot +: {\n        KitSkeletonCircle{}\n        KitSkeletonText{ width: 240.0 }\n    }\n}"
                        }
                    }
                }

                H2{ text: "Layout Stability & Anti-Flash" }
                BodyCopy{
                    text: "`KitSkeletonRegion` reserves the exact target geometry (`reserved_height: 108.0`) across `PendingAntiFlash`, `ShowingSkeleton`, `Loaded`, `EmptyResult`, and `ErrorState`, keeping downstream scroll anchors at `0.0px` drift while suppressing skeleton flashes on sub-120ms requests."
                }

                H2{ text: "Reduced Motion & Busy Semantics" }
                BodyCopy{
                    text: "Individual `KitSkeleton` bars report `is_interactive() -> false` (`0` Tab stops) and `States::HIDDEN` so screen readers never spam-announce decorative bars while the parent `KitSkeletonRegion` owns `States::BUSY`. Enabling `reduced_motion` or resolving the request immediately halts `NextFrame` redraws."
                }
            }
        });
    }
}

#[cfg(not(feature = "feedback"))]
mod skel_page_script {
    use makepad_kit::makepad_widgets::*;
    pub fn install(vm: &mut ScriptVm) {
        vm.eval(script! {
            use mod.prelude.widgets.*
            mod.web_pages = mod.web_pages || {}
            mod.web_pages.SkeletonPage = View{ width: Fill height: Fit }
        });
    }
}

#[cfg(feature = "dropzone")]
mod fdrop_page_script {
    use makepad_kit::makepad_widgets::*;
    pub fn install(vm: &mut ScriptVm) {
        vm.eval(script! {
            use mod.prelude.widgets.*
            use mod.widgets.*
            use mod.kit.*
            use mod.web.*
            use mod.web_ui.*

            mod.web_pages = mod.web_pages || {}
            mod.web_pages.FileDropPage = FlowView{
                width: Fill height: Fit flow: Down spacing: 20

                ShowcaseFigure{
                    PreviewStage{
                        FlowView{
                            width: Fill height: Fit flow: Down spacing: 12

                            FlowView{
                                width: Fill height: Fit flow: Right{ wrap: true } align: Align{ y: 0.5 } spacing: 8
                                fdp_drag_batch_btn := KitButton{
                                    height: 28 draw_bg.border_radius: 8.0 text: "Drop Mixed Batch"
                                }
                                fdp_pick_batch_btn := KitButtonOutline{
                                    height: 28 draw_bg.border_radius: 8.0 text: "Picker Same Batch"
                                }
                                fdp_nested_drop_btn := KitButtonOutline{
                                    height: 28 draw_bg.border_radius: 8.0 text: "Nested Drop (Once)"
                                }
                                fdp_cancel_pick_btn := KitButtonOutline{
                                    height: 28 draw_bg.border_radius: 8.0 text: "Cancel Picker (Keep)"
                                }
                                fdp_toggle_drag_btn := KitButtonOutline{
                                    height: 28 draw_bg.border_radius: 8.0 text: "Toggle Drag Support"
                                }
                                fdp_clear_btn := KitButtonGhost{
                                    height: 28 draw_bg.border_radius: 8.0 text: "Clear Queue"
                                }
                            }

                            fdp_outer := KitFileDrop{
                                width: Fill
                                zone_id: "portal-outer-drop"
                                title: "Workspace dataset drop zone (Outer)"
                                hint: "CSV, JSON, Parquet, PNG · max 10.00 MiB · host validates & uploads"
                                drop_box +: {
                                    nested_slot +: {
                                        fdp_inner := KitFileDrop{
                                            width: Fill
                                            multiple: false
                                            zone_id: "portal-inner-drop"
                                            title: "Nested schema attachment zone (Inner claims drop once)"
                                            hint: "Single-file system chooser or nested drop · CSV, JSON, Parquet, PNG"
                                            button_text: "Choose nested file..."
                                        }
                                    }
                                }
                            }

                            fdp_status := KitLabelCaption{
                                width: Fill
                                text: "file-drop/partial-reject · Outer: 0 accepted / 0 rejected · Inner: 0 accepted · Cancels: 0 · Parity: Ready"
                            }
                        }
                    }
                    CodeTray{
                        CodeNums{ text: " 1\n 2\n 3\n 4\n 5\n 6\n 7\n 8" }
                        CodeBody{
                            text: "// Cargo.toml: makepad-kit = { ..., features = [\"dropzone\"] }\nuse mod.kit.*\n\nupload := KitFileDrop{\n    zone_id: \"dataset-drop\"\n    title: \"Drop files here, or use Choose files\"\n    button_text: \"Choose files...\"\n}"
                        }
                    }
                }

                H2{ text: "Shared Intake & Per-File Reject" }
                BodyCopy{
                    text: "`KitFileDrop` routes drag-and-drop (`Event::Drag` / `Event::Drop`), keyboard button activation, and system file chooser callbacks through one `FileIntakeIntent` pipeline. Host `FileIntakePolicy` reports per-file rejections (`UnsupportedType`, `ExceedsMaxSize`, `DuplicateFileId`, `MaxFilesReached`) identically across channels."
                }

                H2{ text: "Nested Zones & Keyboard Fallback" }
                BodyCopy{
                    text: "Nested drop zones claim a drop strictly once at the innermost active zone without double-enqueuing on outer ancestors. Cancelling the system file chooser preserves 100% of already-accepted files, and disabling drag-and-drop keeps the entire intake workflow completable via keyboard."
                }
            }
        });
    }
}

#[cfg(not(feature = "dropzone"))]
mod fdrop_page_script {
    use makepad_kit::makepad_widgets::*;
    pub fn install(vm: &mut ScriptVm) {
        vm.eval(script! {
            use mod.prelude.widgets.*
            mod.web_pages = mod.web_pages || {}
            mod.web_pages.FileDropPage = View{ width: Fill height: Fit }
        });
    }
}

pub fn script_mod(vm: &mut ScriptVm) {
    self::self_script_noop();
    skel_page_script::install(vm);
    fdrop_page_script::install(vm);
}

fn self_script_noop() {}

#[cfg(any(feature = "feedback", feature = "dropzone"))]
#[derive(Default)]
pub struct ContentInputPagesState {
    #[cfg(feature = "feedback")]
    skp_epoch: u64,
    #[cfg(feature = "feedback")]
    skp_reduced_motion: bool,
    #[cfg(feature = "dropzone")]
    fdp_seq: u64,
    #[cfg(feature = "dropzone")]
    fdp_parity_verified: bool,
}

#[cfg(any(feature = "feedback", feature = "dropzone"))]
impl ContentInputPagesState {
    pub fn init(&mut self, cx: &mut Cx, ui: &WidgetRef) {
        #[cfg(feature = "feedback")]
        {
            let reg = ui.kit_skeleton_region(cx, ids!(skp_region));
            self.skp_epoch = reg.begin_request(cx);
            let _ = reg.advance_time_ms(cx, 150);
            self.sync_skeleton_status(cx, ui, "ShowingSkeleton (150ms)");
        }
        #[cfg(feature = "dropzone")]
        {
            self.fdp_seq = 100;
            self.sync_file_drop_status(cx, ui, "Ready");
        }
        #[cfg(not(any(feature = "feedback", feature = "dropzone")))]
        let _ = (cx, ui);
    }

    #[cfg(feature = "feedback")]
    fn sync_skeleton_status(&self, cx: &mut Cx, ui: &WidgetRef, note: &str) {
        let reg = ui.kit_skeleton_region(cx, ids!(skp_region));
        let h = ui.widget(cx, ids!(skp_region)).area().rect(cx).size.y;
        let box_h = if h > 0.0 { h } else { 108.0 };
        ui.label(cx, ids!(skp_anchor_below)).set_text(
            cx,
            &format!(
                "skeleton/layout-stability · Phase: {:?} · BoxH: {box_h:.1}px · Flashes: {} · ReducedMotion: {} · {note}",
                reg.phase(),
                reg.skeleton_flash_count(),
                self.skp_reduced_motion,
            ),
        );
    }

    #[cfg(feature = "dropzone")]
    fn sample_mixed_batch() -> Vec<FileDescriptor> {
        vec![
            FileDescriptor::new("f-events", "telemetry_2026.csv", "text/csv", 312_400),
            FileDescriptor::new(
                "f-oversize",
                "warehouse_snapshot.parquet",
                "application/octet-stream",
                24 * 1024 * 1024,
            ),
            FileDescriptor::new(
                "f-exe",
                "unsigned_helper.exe",
                "application/x-msdownload",
                8_192,
            ),
            FileDescriptor::new(
                "f-schema",
                "pipeline_schema.json",
                "application/json",
                12_288,
            ),
        ]
    }

    #[cfg(feature = "dropzone")]
    fn sync_file_drop_status(&self, cx: &mut Cx, ui: &WidgetRef, note: &str) {
        let outer = ui.kit_file_drop(cx, ids!(fdp_outer));
        let inner = ui.kit_file_drop(cx, ids!(fdp_inner));
        ui.label(cx, ids!(fdp_status)).set_text(
            cx,
            &format!(
                "file-drop/partial-reject · Outer: {} accepted / {} rejected · Inner: {} accepted · Cancels: {} · Drag: {} · Parity: {} · {note}",
                outer.accepted_files().len(),
                outer.last_rejections().len(),
                inner.accepted_files().len(),
                outer.picker_cancel_count(),
                outer.is_drag_enabled(),
                if self.fdp_parity_verified { "ExactMatch" } else { "Ready" },
            ),
        );
    }

    pub fn handle_actions(
        &mut self,
        cx: &mut Cx,
        ui: &WidgetRef,
        actions: &Actions,
    ) -> Option<String> {
        #[cfg(feature = "feedback")]
        {
            let reg = ui.kit_skeleton_region(cx, ids!(skp_region));
            if ui.button(cx, ids!(skp_slow_btn)).clicked(actions) {
                self.skp_epoch = reg.begin_request(cx);
                let _ = reg.advance_time_ms(cx, 150);
                self.sync_skeleton_status(cx, ui, "Slow load -> Skeleton active");
                return Some("Started slow load (Skeleton active)".to_owned());
            }
            if ui.button(cx, ids!(skp_fast_btn)).clicked(actions) {
                let before_flashes = reg.skeleton_flash_count();
                let ep = reg.begin_request(cx);
                let _ = reg.advance_time_ms(cx, 60);
                let _ = reg.resolve_loaded(cx, ep);
                self.skp_epoch = ep;
                ui.label(cx, ids!(skp_content_title))
                    .set_text(cx, "Fast 60ms cache hit · Anti-flash suppressed");
                ui.label(cx, ids!(skp_content_body)).set_text(
                    cx,
                    &format!(
                        "Resolved in 60ms (< 120ms threshold); flash count stayed {before_flashes}."
                    ),
                );
                self.sync_skeleton_status(cx, ui, "Fast 60ms resolved (0 flash)");
                return Some("Fast 60ms load suppressed skeleton flash".to_owned());
            }
            if ui.button(cx, ids!(skp_resolve_ok_btn)).clicked(actions) {
                let ep = if matches!(
                    reg.phase(),
                    AsyncContentPhase::PendingAntiFlash | AsyncContentPhase::ShowingSkeleton
                ) {
                    self.skp_epoch
                } else {
                    let e = reg.begin_request(cx);
                    self.skp_epoch = e;
                    e
                };
                let _ = reg.resolve_loaded(cx, ep);
                ui.label(cx, ids!(skp_content_title))
                    .set_text(cx, "Cluster us-east-1a · Healthy (99.98% uptime)");
                ui.label(cx, ids!(skp_content_body)).set_text(
                    cx,
                    "1,420 req/s · p95 latency 14.2 ms · 0 active incidents across 12 shards.",
                );
                self.sync_skeleton_status(cx, ui, "Resolved Loaded (0px shift)");
                return Some("Resolved Skeleton -> Loaded".to_owned());
            }
            if ui.button(cx, ids!(skp_resolve_empty_btn)).clicked(actions) {
                let ep = if matches!(
                    reg.phase(),
                    AsyncContentPhase::PendingAntiFlash | AsyncContentPhase::ShowingSkeleton
                ) {
                    self.skp_epoch
                } else {
                    let e = reg.begin_request(cx);
                    self.skp_epoch = e;
                    e
                };
                let _ = reg.resolve_empty(cx, ep);
                ui.label(cx, ids!(skp_content_title))
                    .set_text(cx, "No telemetry records in selected window");
                ui.label(cx, ids!(skp_content_body)).set_text(
                    cx,
                    "Empty state keeps reserved 108.0px container height without scroll jump.",
                );
                self.sync_skeleton_status(cx, ui, "Resolved EmptyResult (0px shift)");
                return Some("Resolved Skeleton -> EmptyResult".to_owned());
            }
            if ui.button(cx, ids!(skp_resolve_err_btn)).clicked(actions) {
                let ep = if matches!(
                    reg.phase(),
                    AsyncContentPhase::PendingAntiFlash | AsyncContentPhase::ShowingSkeleton
                ) {
                    self.skp_epoch
                } else {
                    let e = reg.begin_request(cx);
                    self.skp_epoch = e;
                    e
                };
                let _ = reg.resolve_error(cx, ep);
                ui.label(cx, ids!(skp_content_title))
                    .set_text(cx, "Metrics endpoint timeout (504 Gateway Timeout)");
                ui.label(cx, ids!(skp_content_body)).set_text(
                    cx,
                    "Error fallback preserves exact reserved 108.0px geometry.",
                );
                self.sync_skeleton_status(cx, ui, "Resolved ErrorState (0px shift)");
                return Some("Resolved Skeleton -> ErrorState".to_owned());
            }
            if ui.button(cx, ids!(skp_rm_btn)).clicked(actions) {
                self.skp_reduced_motion = !self.skp_reduced_motion;
                reg.set_reduced_motion(cx, self.skp_reduced_motion);
                self.sync_skeleton_status(cx, ui, "Toggled reduced_motion");
                return Some(format!(
                    "Skeleton reduced_motion -> {}",
                    self.skp_reduced_motion
                ));
            }
        }

        #[cfg(feature = "dropzone")]
        {
            let outer = ui.kit_file_drop(cx, ids!(fdp_outer));
            let inner = ui.kit_file_drop(cx, ids!(fdp_inner));

            if ui.button(cx, ids!(fdp_drag_batch_btn)).clicked(actions) {
                outer.clear_all(cx);
                let drag_rep = outer.receive_intake(
                    cx,
                    FileIntakeSource::DragAndDrop,
                    Self::sample_mixed_batch(),
                    None,
                );
                let mut probe = FileDropState::new("probe");
                let btn_rep = probe.process_intake(
                    FileIntakeIntent {
                        source: FileIntakeSource::KeyboardOrButtonPicker,
                        candidates: Self::sample_mixed_batch(),
                    },
                    None,
                );
                self.fdp_parity_verified =
                    drag_rep.accepted == btn_rep.accepted && drag_rep.rejected == btn_rep.rejected;
                self.sync_file_drop_status(cx, ui, "Dropped mixed batch (+2 ok, 2 rejected)");
                return Some("Processed mixed DragAndDrop batch".to_owned());
            }
            if ui.button(cx, ids!(fdp_pick_batch_btn)).clicked(actions) {
                outer.clear_all(cx);
                let btn_rep = outer.receive_intake(
                    cx,
                    FileIntakeSource::KeyboardOrButtonPicker,
                    Self::sample_mixed_batch(),
                    None,
                );
                let mut probe = FileDropState::new("probe");
                probe.set_drag_enabled(true);
                let drag_rep = probe.process_intake(
                    FileIntakeIntent {
                        source: FileIntakeSource::DragAndDrop,
                        candidates: Self::sample_mixed_batch(),
                    },
                    None,
                );
                self.fdp_parity_verified =
                    btn_rep.accepted == drag_rep.accepted && btn_rep.rejected == drag_rep.rejected;
                self.sync_file_drop_status(cx, ui, "Picked mixed batch (+2 ok, 2 rejected)");
                return Some("Processed KeyboardOrButtonPicker batch".to_owned());
            }
            if ui.button(cx, ids!(fdp_nested_drop_btn)).clicked(actions) {
                self.fdp_seq += 1;
                let seq = self.fdp_seq;
                let batch = vec![FileDescriptor::new(
                    format!("nested-{seq}"),
                    format!("nested_spec_{seq}.json"),
                    "application/json",
                    4_096,
                )];
                let r_in = inner.receive_intake(
                    cx,
                    FileIntakeSource::DragAndDrop,
                    batch.clone(),
                    Some(seq),
                );
                let r_out =
                    outer.receive_intake(cx, FileIntakeSource::DragAndDrop, batch, Some(seq));
                let note = format!(
                    "Nested seq#{seq}: inner+{}, outer_ignored={}",
                    r_in.accepted.len(),
                    r_out.ignored_nested_duplicate
                );
                self.sync_file_drop_status(cx, ui, &note);
                return Some("Verified nested drop claimed once by inner zone".to_owned());
            }
            if ui.button(cx, ids!(fdp_cancel_pick_btn)).clicked(actions) {
                outer.cancel_file_picker(cx);
                self.sync_file_drop_status(cx, ui, "Picker cancelled (accepted preserved)");
                return Some("Cancelled file picker without losing accepted items".to_owned());
            }
            if outer.picker_cancelled(actions) || inner.picker_cancelled(actions) {
                self.sync_file_drop_status(
                    cx,
                    ui,
                    "System file dialog cancelled (accepted preserved)",
                );
                return Some("System file dialog cancelled (accepted items preserved)".to_owned());
            }
            if ui.button(cx, ids!(fdp_toggle_drag_btn)).clicked(actions) {
                let next = !outer.is_drag_enabled();
                outer.set_drag_enabled(cx, next);
                self.sync_file_drop_status(cx, ui, "Toggled drag capability");
                return Some(format!("FileDrop drag_enabled -> {next}"));
            }
            if ui.button(cx, ids!(fdp_clear_btn)).clicked(actions) {
                outer.clear_all(cx);
                inner.clear_all(cx);
                self.sync_file_drop_status(cx, ui, "Cleared queues");
                return Some("Cleared FileDrop queues".to_owned());
            }
            if outer.file_removed(actions).is_some()
                || inner.file_removed(actions).is_some()
                || outer.intake_processed(actions).is_some()
                || inner.intake_processed(actions).is_some()
            {
                self.sync_file_drop_status(cx, ui, "Updated queue");
                return Some("Updated FileDrop queue".to_owned());
            }
        }

        #[cfg(not(any(feature = "feedback", feature = "dropzone")))]
        let _ = (cx, ui, actions);
        None
    }
}
