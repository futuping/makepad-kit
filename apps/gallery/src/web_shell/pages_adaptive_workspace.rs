//! End-to-end `v0.5` Closeout `Adaptive Workspace` Block (`blocks/adaptive-workspace`,
//! `features = ["forms", "feedback", "adaptive", "pickers", "dropzone"]`).
//!
//! Walks **one live record draft (`R812 · 亚太结算流 AP-Settlement`)** bidirectionally across
//! wide desktop (`1380px` Docked), breakpoint edges (`900px` Docked vs `899px` Modal), tablet (`768px`),
//! narrow mobile (`390px`, `320px`), and landscape + soft-keyboard occlusion (`667×375`), composing
//! `KitNavigationStack`, `KitDrawer`, `KitSkeletonRegion`, `KitField`, `KitDatePicker`,
//! `KitTimePicker`, `KitColorPicker` (with non-destructive preview cancel), `KitTagInput`,
//! and `KitFileDrop` with `Echoes: 0` and layered `Escape` / Back unwinding.

use makepad_kit::makepad_widgets::*;
#[cfg(all(
    feature = "forms",
    feature = "feedback",
    feature = "adaptive",
    feature = "pickers",
    feature = "dropzone"
))]
use makepad_kit::prelude::*;

#[cfg(all(
    feature = "forms",
    feature = "feedback",
    feature = "adaptive",
    feature = "pickers",
    feature = "dropzone"
))]
mod block_script {
    use makepad_kit::makepad_widgets::*;
    pub fn install(vm: &mut ScriptVm) {
        vm.eval(script! {
            use mod.prelude.widgets.*
            use mod.widgets.*
            use mod.kit.*
            use mod.web.*
            use mod.web_ui.*
            let wp = mod.web_palette

            mod.web_pages = mod.web_pages || {}
            mod.web_pages.AdaptiveWorkspacePage = FlowView{
                width: Fill height: Fit flow: Down spacing: 20

                ShowcaseFigure{
                    // Block Chrome Header Bar
                    FlowView{
                        width: Fill height: Fit flow: Right{ wrap: true } align: Align{ y: 0.5 }
                        padding: Inset{ left: 14 right: 14 top: 8 bottom: 8 } spacing: 8
                        KitIcon{ draw_icon.svg: mod.kit.icons.panel_left }
                        H3{ text: "adaptive-workspace-01" }
                        awp_tier_badge := KitBadge{ text: "Wide 1380 · Docked" }
                        awp_lock_badge := KitBadgeSecondary{ text: "ScrimLock: 0" }
                        View{ width: Fill height: 1 }
                        awp_echo_pill := KitLabelCaption{ text: "Entity: R812 · Commits: 1 · Echoes: 0" }
                    }

                    RoundedView{
                        width: Fill height: Fit flow: Down
                        clip_x: false clip_y: false
                        padding: 14 spacing: 12
                        draw_bg +: {
                            color_dither: 0.0
                            color: wp.surface
                            border_color: wp.border
                            border_size: 1.0
                            border_radius: 14.0
                        }

                        // Responsive Breakpoint & Action Bar (wrapping cleanly on 390px / 320px!)
                        FlowView{
                            width: Fill height: Fit flow: Right{ wrap: true } align: Align{ y: 0.5 } spacing: 6
                            awp_w1380_btn := KitButton{
                                height: 28 draw_bg.border_radius: 8.0 text: "Wide 1380"
                            }
                            awp_w900_btn := KitButtonOutline{
                                height: 28 draw_bg.border_radius: 8.0 text: "Edge 900 (Dock)"
                            }
                            awp_w899_btn := KitButtonOutline{
                                height: 28 draw_bg.border_radius: 8.0 text: "Edge 899 (Modal)"
                            }
                            awp_w768_btn := KitButtonOutline{
                                height: 28 draw_bg.border_radius: 8.0 text: "Tablet 768"
                            }
                            awp_w390_btn := KitButtonOutline{
                                height: 28 draw_bg.border_radius: 8.0 text: "Phone 390"
                            }
                            awp_w320_btn := KitButtonOutline{
                                height: 28 draw_bg.border_radius: 8.0 text: "Narrow 320"
                            }
                            awp_land_btn := KitButtonOutline{
                                height: 28 draw_bg.border_radius: 8.0 text: "Landscape+KB"
                            }
                            awp_open_btn := KitButtonOutline{
                                height: 28 draw_bg.border_radius: 8.0 text: "Inspect R812"
                            }
                            awp_slow_btn := KitButtonOutline{
                                height: 28 draw_bg.border_radius: 8.0 text: "Slow Load"
                            }
                            awp_undo_btn := KitButtonOutline{
                                height: 28 draw_bg.border_radius: 8.0 text: "Undo Edit"
                            }
                            awp_back_btn := KitButtonOutline{
                                height: 28 draw_bg.border_radius: 8.0 text: "System Back"
                            }
                            awp_save_btn := KitButtonSecondary{
                                height: 28 draw_bg.border_radius: 8.0 text: "Save Draft"
                            }
                            awp_reset_btn := KitButtonGhost{
                                height: 28 draw_bg.border_radius: 8.0 text: "Reset"
                            }
                        }

                        // Geometry-preserving Telemetry Skeleton Region (0px shift, 0 focus theft!)
                        RoundedView{
                            width: Fill height: Fit padding: 10
                            clip_x: false clip_y: false
                            draw_bg +: {
                                color_dither: 0.0
                                color: mod.kit.palette.popover
                                border_color: mod.kit.palette.popover_stroke
                                border_size: 1.0
                                border_radius: 10.0
                            }
                            awp_skel := KitSkeletonRegion{
                                width: Fill
                                reserved_height: 54.0
                                anti_flash_delay_ms: 120
                                a11y_name: "Selected record live telemetry"
                                skeleton_slot +: {
                                    spacing: 8.0
                                    KitSkeletonText{ width: 220.0 }
                                    KitSkeletonText{ width: 160.0 }
                                }
                                content_slot +: {
                                    spacing: 4.0
                                    awp_skel_title := KitLabel{
                                        text: "R812 · 亚太结算流 AP-Settlement · 99.98% SLA"
                                    }
                                    awp_skel_body := KitLabelCaption{
                                        width: Fill
                                        text: "Anchor R812 stationary · Skeleton never steals focus during list navigation or undo."
                                    }
                                }
                            }
                        }

                        // Adaptive Split Surface: Left `KitNavigationStack` + Right/Modal `KitDrawer`
                        // (`KitDrawer::walk` returns `Walk::empty()` in Modal mode so `awp_nav` fills 100%!)
                        FlowView{
                            width: Fill height: Fit flow: Right spacing: 12

                            awp_nav := KitNavigationStack{
                                width: Fill
                                height: 320.0
                                page_0_key: "records"
                                page_0_title: "Records"
                                page_1_key: "detail"
                                page_1_title: "Detail"
                                page_2_key: "edit"
                                page_2_title: "Edit"

                                page_1 +: {
                                    padding: 12 spacing: 10
                                    awp_detail_lbl := KitLabel{
                                        text: "Detail · R812 · 亚太结算流 AP-Settlement"
                                    }
                                    KitLabelCaption{
                                        width: Fill
                                        text: "Root list scroll anchor R812 is preserved across Detail -> Edit -> Back × 2."
                                    }
                                    awp_push_edit_btn := KitButtonOutline{
                                        height: 28 draw_bg.border_radius: 8.0 text: "Open Edit Route"
                                    }
                                }

                                page_2 +: {
                                    padding: 12 spacing: 10
                                    awp_edit_lbl := KitLabel{
                                        text: "Edit Route · R812 Live Draft"
                                    }
                                    awp_open_sheet_btn := KitButton{
                                        height: 28 draw_bg.border_radius: 8.0 text: "Open Drawer Sheet"
                                    }
                                }
                            }

                            awp_drawer := KitDrawer{
                                open: true
                                title: "R812 Live Draft Inspector"
                                description: "Single draft instance preserved across Docked <-> Modal."
                                dock_breakpoint_px: 900.0
                                drawer_width: 316.0
                                docked_min_height: 320.0
                                confirm_text: "Commit R812"
                                cancel_text: "Close"
                                sheet +: {
                                    body +: {
                                        spacing: 10.0
                                        awp_note_field := KitField{
                                            width: Fill
                                            label: "Record note"
                                            required: true
                                            text: "分片草稿 R812 · Bidirectional Draft"
                                        }
                                        awp_date := KitDatePicker{
                                            width: Fill
                                            label: "Release date"
                                            value_iso: "2024-02-29"
                                            monday_first: true
                                        }
                                        awp_time := KitTimePicker{
                                            width: Fill
                                            label: "Cutoff time"
                                            value_24h: "23:59"
                                            step_minutes: 15
                                            include_end_of_day: true
                                        }
                                        awp_color := KitColorPicker{
                                            width: Fill
                                            label: "Accent color (Cancel restores #2563EB)"
                                            value_hex: "#2563EB"
                                        }
                                        awp_tags := KitTagInput{
                                            width: Fill
                                            label: "Tags"
                                            max_tags: 6
                                        }
                                        awp_drop := KitFileDrop{
                                            width: Fill
                                            zone_id: "awp-dropzone"
                                            title: "Attach R812 schema / CSV"
                                            hint: "CSV, JSON, Parquet, PNG · max 10.00 MiB"
                                            button_text: "Attach batch..."
                                        }
                                    }
                                }
                            }
                        }

                        awp_status := KitLabelCaption{
                            width: Fill
                            text: "blocks/adaptive-workspace · Entity: R812 · Mode: Docked · Anchor: R812 · Date: 2024-02-29 · Time: 23:59 · Color: #2563EB · Tags: 2 · Files: 0/0 · Echoes: 0"
                        }
                    }
                }

                H2{ text: "Bidirectional Breakpoint Continuity" }
                BodyCopy{
                    text: "The host-owned `AdaptiveWorkspaceModel` retains a single live record draft across `1380px` desktop, `900px` / `899px` dock-threshold edges, `768px` tablet, `390px` / `320px` mobile widths, and `667×375` landscape + soft-keyboard occlusion without resetting edits, leaking scrim locks, or emitting programmatic echoes."
                }

                H2{ text: "Layered Back & Focus Preservation" }
                BodyCopy{
                    text: "`Escape` and `System Back` unwind strictly one layer at a time (`IME Preedit -> Color/Date/Time Popup -> Modal Drawer -> NavigationStack Edit -> Detail -> Records R812`), cancelling unconfirmed color previews while preserving committed `#2563EB`, `DatePicker`, `TimePicker`, `TagInput`, `FileDrop` queues, and stationary `R812` scroll anchors."
                }
            }
        });
    }
}

#[cfg(not(all(
    feature = "forms",
    feature = "feedback",
    feature = "adaptive",
    feature = "pickers",
    feature = "dropzone"
)))]
mod block_script {
    use makepad_kit::makepad_widgets::*;
    pub fn install(vm: &mut ScriptVm) {
        vm.eval(script! {
            use mod.prelude.widgets.*
            mod.web_pages = mod.web_pages || {}
            mod.web_pages.AdaptiveWorkspacePage = View{ width: Fill height: Fit }
        });
    }
}

pub fn script_mod(vm: &mut ScriptVm) {
    block_script::install(vm);
}

#[cfg(all(
    feature = "forms",
    feature = "feedback",
    feature = "adaptive",
    feature = "pickers",
    feature = "dropzone"
))]
#[derive(Default)]
pub struct AdaptiveWorkspaceBlockState {
    model: AdaptiveWorkspaceModel,
    applying_programmatic: bool,
    echo_count: usize,
    skel_epoch: u64,
}

#[cfg(not(all(
    feature = "forms",
    feature = "feedback",
    feature = "adaptive",
    feature = "pickers",
    feature = "dropzone"
)))]
#[derive(Default)]
pub struct AdaptiveWorkspaceBlockState;

#[cfg(all(
    feature = "forms",
    feature = "feedback",
    feature = "adaptive",
    feature = "pickers",
    feature = "dropzone"
))]
impl AdaptiveWorkspaceBlockState {
    pub fn init(&mut self, cx: &mut Cx, ui: &WidgetRef) {
        self.model = AdaptiveWorkspaceModel::new();
        self.applying_programmatic = true;

        let items: Vec<NavListItem> = (1..=1000)
            .map(|i| {
                let id = format!("R{i:03}");
                let title = if i == 812 {
                    "R812 · 亚太结算流 AP-Settlement".to_owned()
                } else {
                    format!("R{i:03} · Telemetry Stream #{i:03}")
                };
                NavListItem::new(id, title)
            })
            .collect();
        let nav = ui.kit_navigation_stack(cx, ids!(awp_nav));
        nav.set_list_items(cx, items);
        let _ = nav.scroll_to_and_select(cx, "R812");

        self.apply_draft_to_widgets(cx, ui);
        self.applying_programmatic = false;
        self.sync_status(cx, ui, "Ready");
    }

    pub fn close_overlays(&mut self, cx: &mut Cx, ui: &WidgetRef) {
        ui.kit_date_picker(cx, ids!(awp_date)).close_popup(cx);
        ui.kit_time_picker(cx, ids!(awp_time)).close_popup(cx);
        ui.kit_color_picker(cx, ids!(awp_color)).close_popup(cx);
        let drw = ui.kit_drawer(cx, ids!(awp_drawer));
        if drw.mode() == DrawerPresentationMode::Modal {
            drw.close(cx);
        }
    }

    fn apply_draft_to_widgets(&mut self, cx: &mut Cx, ui: &WidgetRef) {
        self.applying_programmatic = true;
        let d = self.model.active_draft().clone();
        let fld = ui.kit_field(cx, ids!(awp_note_field));
        let _ = fld.input().sync_external_text(cx, &d.note);
        fld.set_error(cx, d.validation_error.as_deref().unwrap_or(""));

        ui.kit_date_picker(cx, ids!(awp_date))
            .set_date(cx, Some(d.release_date));
        ui.kit_time_picker(cx, ids!(awp_time))
            .set_time(cx, Some(d.cutoff_time));
        ui.kit_color_picker(cx, ids!(awp_color))
            .set_color(cx, d.committed_color);
        ui.kit_tag_input(cx, ids!(awp_tags))
            .set_tags(cx, d.tags.clone());
        if d.accepted_files.is_empty() && d.rejected_files.is_empty() {
            ui.kit_file_drop(cx, ids!(awp_drop)).clear_all(cx);
        }
        self.applying_programmatic = false;
    }

    fn apply_simulated_viewport(
        &mut self,
        cx: &mut Cx,
        ui: &WidgetRef,
        w: f64,
        h: f64,
        kb: f64,
        label: &str,
    ) {
        self.model.resize_viewport(w, h, kb);
        let drw = ui.kit_drawer(cx, ids!(awp_drawer));
        drw.set_viewport_width_override(cx, w);
        if self.model.active_draft().validation_error.is_some() {
            drw.set_body_scroll_y(cx, 0.0);
        }
        self.sync_status(cx, ui, label);
    }

    pub fn sync_status(&self, cx: &mut Cx, ui: &WidgetRef, note: &str) {
        let drw = ui.kit_drawer(cx, ids!(awp_drawer));
        let nav = ui.kit_navigation_stack(cx, ids!(awp_nav));
        let d = self.model.active_draft();
        let (vw, _vh) = self.model.viewport_size_px();
        let lock_cnt = usize::from(drw.holds_scrim_lock());
        ui.kit_badge(cx, ids!(awp_tier_badge))
            .set_text(cx, &format!("{vw:.0}px · {:?}", drw.mode()));
        ui.kit_badge(cx, ids!(awp_lock_badge))
            .set_text(cx, &format!("ScrimLock: {lock_cnt}"));
        ui.label(cx, ids!(awp_echo_pill)).set_text(
            cx,
            &format!(
                "Entity: {} · Depth: {} · Commits: {} · Echoes: {}",
                d.entity_id,
                nav.depth(),
                self.model.commit_count(),
                self.echo_count
            ),
        );
        let anchor = nav
            .selected_list_id()
            .unwrap_or_else(|| d.entity_id.clone());
        let col_hex = format!(
            "#{:02X}{:02X}{:02X}",
            d.committed_color.r, d.committed_color.g, d.committed_color.b
        );
        ui.label(cx, ids!(awp_status)).set_text(
            cx,
            &format!(
                "blocks/adaptive-workspace · Entity: {} · Mode: {:?} · Lock: {lock_cnt} · Anchor: {anchor} · Date: {} · Time: {} · Color: {col_hex} · Tags: {} · Files: {}/{} · ErrVis: {} · Echoes: {} · {note}",
                d.entity_id,
                drw.mode(),
                d.release_date,
                d.cutoff_time.format_24(),
                d.tags.len(),
                d.accepted_files.len(),
                d.rejected_files.len(),
                self.model.is_first_error_visible(),
                self.echo_count,
            ),
        );
    }

    pub fn handle_event(&mut self, cx: &mut Cx, ui: &WidgetRef, event: &Event) {
        if let Event::WindowGeomChange(geom) = event {
            let sz = geom.new_geom.inner_size;
            if sz.x > 0.0 && sz.y > 0.0 {
                self.model.resize_viewport(sz.x, sz.y, 0.0);
                ui.kit_drawer(cx, ids!(awp_drawer))
                    .set_viewport_width_override(cx, 0.0);
            }
        }
        if matches!(event, Event::Draw(_)) {
            self.sync_status(cx, ui, "Live");
        }
    }

    pub fn handle_actions(
        &mut self,
        cx: &mut Cx,
        ui: &WidgetRef,
        actions: &Actions,
    ) -> Option<String> {
        for (btn_id, w, h, kb, label) in [
            (ids!(awp_w1380_btn), 1380.0, 880.0, 0.0, "Wide 1380px"),
            (
                ids!(awp_w900_btn),
                900.0,
                860.0,
                0.0,
                "Breakpoint 900px Docked",
            ),
            (
                ids!(awp_w899_btn),
                899.0,
                860.0,
                0.0,
                "Breakpoint 899px Modal",
            ),
            (ids!(awp_w768_btn), 768.0, 1024.0, 0.0, "Tablet 768px"),
            (ids!(awp_w390_btn), 390.0, 844.0, 0.0, "Phone 390px"),
            (ids!(awp_w320_btn), 320.0, 568.0, 0.0, "Narrow 320px"),
            (
                ids!(awp_land_btn),
                667.0,
                375.0,
                190.0,
                "Landscape 667x375 + SoftKB",
            ),
        ] {
            if ui.button(cx, btn_id).clicked(actions) {
                self.apply_simulated_viewport(cx, ui, w, h, kb, label);
                return Some(format!("Adaptive Workspace -> {label}"));
            }
        }

        let nav = ui.kit_navigation_stack(cx, ids!(awp_nav));
        let drw = ui.kit_drawer(cx, ids!(awp_drawer));

        if ui.button(cx, ids!(awp_open_btn)).clicked(actions) {
            let id = self.model.active_draft().entity_id.clone();
            if drw.mode() == DrawerPresentationMode::Modal && nav.depth() == 1 {
                let _ = nav.push(cx, NavRouteEntry::new("detail", format!("Detail · {id}")));
                let _ = nav.push(cx, NavRouteEntry::new("edit", format!("Edit · {id}")));
            }
            self.model.open_inspector_for_active();
            drw.open(cx);
            self.sync_status(cx, ui, "Opened R812 inspector");
            return Some("Opened Adaptive Workspace inspector".to_owned());
        }
        if ui.button(cx, ids!(awp_push_edit_btn)).clicked(actions) {
            let id = self.model.active_draft().entity_id.clone();
            let _ = nav.push(cx, NavRouteEntry::new("edit", format!("Edit · {id}")));
            self.sync_status(cx, ui, "Pushed Edit route");
            return Some("Pushed Edit route".to_owned());
        }
        if ui.button(cx, ids!(awp_open_sheet_btn)).clicked(actions) {
            drw.open(cx);
            self.sync_status(cx, ui, "Opened Modal Sheet");
            return Some("Opened Modal Drawer Sheet".to_owned());
        }

        if ui.button(cx, ids!(awp_slow_btn)).clicked(actions) {
            let sk = ui.kit_skeleton_region(cx, ids!(awp_skel));
            if matches!(sk.phase(), AsyncContentPhase::ShowingSkeleton) {
                let _ = sk.resolve_loaded(cx, self.skel_epoch);
                let _ = self.model.resolve_telemetry_load(self.skel_epoch);
                self.sync_status(cx, ui, "Resolved slow telemetry");
                return Some("Resolved Skeleton slow load".to_owned());
            } else {
                self.skel_epoch = sk.begin_request(cx);
                let _ = sk.advance_time_ms(cx, 150);
                let _ = self.model.begin_slow_telemetry_load();
                self.sync_status(cx, ui, "Skeleton slow load active (0 focus theft)");
                return Some("Started Skeleton slow load".to_owned());
            }
        }

        if ui.button(cx, ids!(awp_undo_btn)).clicked(actions) && self.model.undo_last_draft_edit() {
            self.apply_draft_to_widgets(cx, ui);
            self.sync_status(cx, ui, "Undid last draft edit");
            return Some("Undid last draft edit".to_owned());
        }

        if ui.button(cx, ids!(awp_back_btn)).clicked(actions) {
            let cp = ui.kit_color_picker(cx, ids!(awp_color));
            let dp = ui.kit_date_picker(cx, ids!(awp_date));
            let tp = ui.kit_time_picker(cx, ids!(awp_time));
            if cp.is_popup_open() {
                cp.cancel_preview(cx);
                cp.close_popup(cx);
                self.model.cancel_color_preview();
                self.sync_status(cx, ui, "Back closed Color popup (cancelled preview)");
            } else if dp.is_popup_open() {
                dp.close_popup(cx);
                self.sync_status(cx, ui, "Back closed Date popup");
            } else if tp.is_popup_open() {
                tp.close_popup(cx);
                self.sync_status(cx, ui, "Back closed Time popup");
            } else if drw.is_open() && drw.mode() == DrawerPresentationMode::Modal {
                drw.close(cx);
                let _ = self.model.handle_system_back();
                self.sync_status(cx, ui, "Back closed Modal Drawer");
            } else if nav.can_pop() {
                let _ = nav.pop(cx);
                let _ = self.model.handle_system_back();
                self.sync_status(cx, ui, "Back popped NavigationStack");
            }
            return Some("Handled layered System Back".to_owned());
        }

        if ui.button(cx, ids!(awp_save_btn)).clicked(actions) || drw.confirmed(actions) {
            match self.model.commit_draft() {
                Ok(seq) => {
                    self.sync_status(cx, ui, &format!("Committed#{seq}"));
                    return Some(format!("Committed Adaptive Draft #{seq}"));
                }
                Err(err) => {
                    ui.kit_field(cx, ids!(awp_note_field)).set_error(cx, &err);
                    drw.set_body_scroll_y(cx, 0.0);
                    self.sync_status(cx, ui, "Scrolled first validation error into view");
                    return Some("Validation blocked save; scrolled to first error".to_owned());
                }
            }
        }

        if ui.button(cx, ids!(awp_reset_btn)).clicked(actions) {
            self.init(cx, ui);
            drw.set_viewport_width_override(cx, 0.0);
            drw.open(cx);
            self.sync_status(cx, ui, "Reset workspace");
            return Some("Reset Adaptive Workspace".to_owned());
        }

        if let Some(rec_id) = nav
            .list_record_selected(actions)
            .or_else(|| nav.list_record_activated(actions))
        {
            if self.model.select_record(&rec_id) {
                ui.label(cx, ids!(awp_detail_lbl))
                    .set_text(cx, &format!("Detail · {}", self.model.active_draft().title));
                ui.label(cx, ids!(awp_edit_lbl))
                    .set_text(cx, &format!("Edit · {}", self.model.active_draft().title));
                ui.label(cx, ids!(awp_skel_title)).set_text(
                    cx,
                    &format!("{} · 99.98% SLA", self.model.active_draft().title),
                );
                self.apply_draft_to_widgets(cx, ui);
                self.sync_status(cx, ui, &format!("Selected {rec_id}"));
                return Some(format!("Selected record {rec_id}"));
            }
        }

        // Live draft field mutations (strictly zero-echo checked):
        if let Some(txt) = ui.kit_field(cx, ids!(awp_note_field)).changed(actions) {
            if self.applying_programmatic {
                self.echo_count += 1;
            } else {
                self.model.edit_note(txt, (0, 0));
                let err = self
                    .model
                    .active_draft()
                    .validation_error
                    .clone()
                    .unwrap_or_default();
                ui.kit_field(cx, ids!(awp_note_field)).set_error(cx, &err);
                if !err.is_empty() {
                    drw.set_body_scroll_y(cx, 0.0);
                }
                self.sync_status(cx, ui, "Edited note");
                return Some("Edited record note".to_owned());
            }
        }
        if let Some(Some(dt)) = ui
            .kit_date_picker(cx, ids!(awp_date))
            .date_committed(actions)
        {
            if self.applying_programmatic {
                self.echo_count += 1;
            } else {
                self.model.edit_date(dt);
                self.sync_status(cx, ui, "Updated release date");
                return Some("Updated release date".to_owned());
            }
        }
        if let Some(Some(tm)) = ui
            .kit_time_picker(cx, ids!(awp_time))
            .time_committed(actions)
        {
            if self.applying_programmatic {
                self.echo_count += 1;
            } else {
                self.model.edit_time(tm);
                self.sync_status(cx, ui, "Updated cutoff time");
                return Some("Updated cutoff time".to_owned());
            }
        }
        let cp = ui.kit_color_picker(cx, ids!(awp_color));
        if let Some(prev) = cp.preview_changed(actions) {
            self.model.begin_color_preview(prev);
            self.sync_status(cx, ui, "Previewing color");
            return Some("Previewing accent color".to_owned());
        }
        if cp.cancelled(actions).is_some() {
            self.model.cancel_color_preview();
            self.sync_status(cx, ui, "Cancelled color preview");
            return Some("Cancelled color preview".to_owned());
        }
        if let Some(col) = cp.color_committed(actions) {
            if self.applying_programmatic {
                self.echo_count += 1;
            } else {
                self.model.begin_color_preview(col);
                self.model.commit_color_preview();
                self.sync_status(cx, ui, "Committed accent color");
                return Some("Committed accent color".to_owned());
            }
        }
        if let Some(added) = ui.kit_tag_input(cx, ids!(awp_tags)).added(actions) {
            if self.applying_programmatic {
                self.echo_count += 1;
            } else {
                for item in added {
                    let _ = self.model.add_tag(item);
                }
                self.sync_status(cx, ui, "Added tag");
                return Some("Added draft tag".to_owned());
            }
        }

        let fd = ui.kit_file_drop(cx, ids!(awp_drop));
        if fd.picker_requested(actions) {
            let batch = vec![
                FileDescriptor::new("f-r812", "r812_settlement.csv", "text/csv", 84_000),
                FileDescriptor::new(
                    "f-big",
                    "raw_shard.parquet",
                    "application/octet-stream",
                    26 * 1024 * 1024,
                ),
                FileDescriptor::new("f-exe", "hook.exe", "application/x-msdownload", 4_096),
            ];
            let _ = fd.receive_intake(
                cx,
                FileIntakeSource::KeyboardOrButtonPicker,
                batch.clone(),
                None,
            );
            let _ = self
                .model
                .process_files(FileIntakeSource::KeyboardOrButtonPicker, batch);
            self.sync_status(cx, ui, "Processed mixed file batch (+1 ok, 2 rejected)");
            return Some("Processed mixed FileDrop batch".to_owned());
        }

        if drw.mode_changed(actions).is_some()
            || drw.cancelled(actions)
            || drw.dismissed(actions).is_some()
            || nav.popped(actions).is_some()
        {
            self.sync_status(cx, ui, "Updated navigation/drawer layer");
            return Some("Updated Adaptive Workspace layer".to_owned());
        }

        None
    }
}
