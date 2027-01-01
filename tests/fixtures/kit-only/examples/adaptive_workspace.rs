//! Standalone external consumer for `v0.5` Closeout Batch `D4`
//! (`--features forms,feedback,adaptive,pickers,dropzone`):
//! walks **one live record draft (`R812 · APAC Settlement Stream`)** bidirectionally across
//! wide desktop (`1380px` Docked), breakpoint edges (`900px` Docked vs `899px` Modal), tablet (`768px`),
//! narrow mobile (`390px`, `320px`), and landscape + soft-keyboard occlusion (`667×375`) under both
//! pointer+keyboard and 100% pure-keyboard operation (`Echoes: 0`).

pub use makepad_kit::makepad_widgets;
use makepad_kit::prelude::*;

kit_app_main!(App);

script_mod! {
    use mod.prelude.widgets.*
    use mod.kit.*

    startup() do #(App::script_component(vm)){
        ui: Root{
            main_window := Window{
                window.title: "Makepad Kit — Adaptive Workspace (v0.5 D4)"
                window.inner_size: vec2(1280, 820)
                pass.clear_color: mod.kit.palette.surface
                body +: {
                    padding: 14
                    flow: Down
                    spacing: 10
                    clip_x: false
                    clip_y: false

                    View{
                        width: Fill height: Fit flow: Right{ wrap: true } align: Align{ y: 0.5 } spacing: 8
                        clip_x: false clip_y: false
                        KitLabelTitle{ text: "Adaptive Workspace · v0.5 D4" }
                        tier_badge := KitBadge{ text: "1280px · Docked" }
                        lock_badge := KitBadgeSecondary{ text: "ScrimLock: 0" }
                        View{ width: Fill height: 1 }
                        toggle_theme := KitButtonOutline{
                            height: 28 draw_bg.border_radius: 8.0 text: "Toggle theme"
                        }
                    }

                    View{
                        width: Fill height: Fit flow: Right{ wrap: true } align: Align{ y: 0.5 } spacing: 6
                        clip_x: false clip_y: false
                        btn_inspect := KitButton{
                            height: 28 draw_bg.border_radius: 8.0 text: "Inspect R812"
                        }
                        btn_edit_date := KitButtonOutline{
                            height: 28 draw_bg.border_radius: 8.0 text: "Date 2024-03-15"
                        }
                        btn_edit_time := KitButtonOutline{
                            height: 28 draw_bg.border_radius: 8.0 text: "Time 09:30"
                        }
                        btn_add_tag := KitButtonOutline{
                            height: 28 draw_bg.border_radius: 8.0 text: "Add Tag v0.5"
                        }
                        btn_color_preview := KitButtonOutline{
                            height: 28 draw_bg.border_radius: 8.0 text: "Preview Color"
                        }
                        btn_color_cancel := KitButtonOutline{
                            height: 28 draw_bg.border_radius: 8.0 text: "Cancel Color"
                        }
                        btn_err_trigger := KitButtonOutline{
                            height: 28 draw_bg.border_radius: 8.0 text: "Trigger Error"
                        }
                        btn_err_fix := KitButtonOutline{
                            height: 28 draw_bg.border_radius: 8.0 text: "Fix Note"
                        }
                        btn_slow_load := KitButtonOutline{
                            height: 28 draw_bg.border_radius: 8.0 text: "Slow Load"
                        }
                        btn_resolve_load := KitButtonOutline{
                            height: 28 draw_bg.border_radius: 8.0 text: "Resolve Load"
                        }
                        btn_temp_tag := KitButtonOutline{
                            height: 28 draw_bg.border_radius: 8.0 text: "Temp Tag"
                        }
                        btn_undo := KitButtonOutline{
                            height: 28 draw_bg.border_radius: 8.0 text: "Undo Edit"
                        }
                        btn_files := KitButtonOutline{
                            height: 28 draw_bg.border_radius: 8.0 text: "Attach Mixed"
                        }
                        btn_back := KitButtonOutline{
                            height: 28 draw_bg.border_radius: 8.0 text: "System Back"
                        }
                        btn_save := KitButtonSecondary{
                            height: 28 draw_bg.border_radius: 8.0 text: "Save Draft"
                        }
                        btn_reset := KitButtonGhost{
                            height: 28 draw_bg.border_radius: 8.0 text: "Reset All"
                        }
                    }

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
                        skel_region := KitSkeletonRegion{
                            width: Fill
                            reserved_height: 52.0
                            anti_flash_delay_ms: 120
                            a11y_name: "Record telemetry banner"
                            skeleton_slot +: {
                                spacing: 8.0
                                KitSkeletonText{ width: 220.0 }
                                KitSkeletonText{ width: 150.0 }
                            }
                            content_slot +: {
                                spacing: 4.0
                                skel_title := KitLabel{
                                    text: "R812 · APAC Settlement Stream · 99.98% SLA"
                                }
                                KitLabelCaption{
                                    width: Fill
                                    text: "Zero layout shift & zero focus theft while editing or undoing."
                                }
                            }
                        }
                    }

                    View{
                        width: Fill height: Fit flow: Right spacing: 12
                        clip_x: false clip_y: false

                        nav_stack := KitNavigationStack{
                            width: Fill
                            height: 360.0
                            page_0_key: "records"
                            page_0_title: "Records"
                            page_1_key: "detail"
                            page_1_title: "Detail"
                            page_2_key: "edit"
                            page_2_title: "Edit"

                            page_1 +: {
                                padding: 12 spacing: 8
                                detail_lbl := KitLabel{
                                    text: "Detail · R812 · APAC Settlement Stream"
                                }
                                push_edit_btn := KitButtonOutline{
                                    height: 28 draw_bg.border_radius: 8.0 text: "Open Edit"
                                }
                            }
                            page_2 +: {
                                padding: 12 spacing: 8
                                edit_lbl := KitLabel{
                                    text: "Edit · R812 Live Draft"
                                }
                                open_sheet_btn := KitButton{
                                    height: 28 draw_bg.border_radius: 8.0 text: "Open Sheet"
                                }
                            }
                        }

                        drawer := KitDrawer{
                            open: true
                            title: "R812 Live Draft Inspector"
                            description: "Preserves draft, selection, scroll & single scrim lock."
                            dock_breakpoint_px: 900.0
                            drawer_width: 332.0
                            docked_min_height: 360.0
                            confirm_text: "Commit R812"
                            cancel_text: "Close"
                            sheet +: {
                                body +: {
                                    spacing: 10.0
                                    note_field := KitField{
                                        width: Fill
                                        label: "Record note"
                                        required: true
                                        text: "Shard Draft R812 · Bidirectional Draft"
                                    }
                                    date_picker := KitDatePicker{
                                        width: Fill
                                        label: "Release date"
                                        value_iso: "2024-02-29"
                                        monday_first: true
                                    }
                                    time_picker := KitTimePicker{
                                        width: Fill
                                        label: "Cutoff time"
                                        value_24h: "23:59"
                                        step_minutes: 15
                                        include_end_of_day: true
                                    }
                                    color_picker := KitColorPicker{
                                        width: Fill
                                        label: "Accent color"
                                        value_hex: "#2563EB"
                                    }
                                    tag_input := KitTagInput{
                                        width: Fill
                                        label: "Tags"
                                        max_tags: 6
                                    }
                                    file_drop := KitFileDrop{
                                        width: Fill
                                        zone_id: "d4-dropzone"
                                        title: "Attach R812 CSV / Schema"
                                        hint: "CSV, JSON, Parquet, PNG · max 10.00 MiB"
                                        button_text: "Attach batch..."
                                    }
                                }
                            }
                        }
                    }

                    status_lbl := KitLabelCaption{ width: Fill text: "Status: pending" }
                    echo_lbl := KitLabelCaption{ width: Fill text: "Echoes: 0" }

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
    model: AdaptiveWorkspaceModel,
    #[rust]
    applying_programmatic: bool,
    #[rust]
    echoes: usize,
    #[rust]
    skel_epoch: u64,
}

impl App {
    fn init_workspace(&mut self, cx: &mut Cx) {
        self.model = AdaptiveWorkspaceModel::new();
        self.applying_programmatic = true;

        let items: Vec<NavListItem> = (1..=1000)
            .map(|i| {
                let id = format!("R{i:03}");
                let title = if i == 812 {
                    "R812 · APAC Settlement Stream".to_owned()
                } else {
                    format!("R{i:03} · Telemetry Stream #{i:03}")
                };
                NavListItem::new(id, title)
            })
            .collect();
        let nav = self.ui.kit_navigation_stack(cx, ids!(nav_stack));
        while nav.can_pop() {
            let _ = nav.pop(cx);
        }
        nav.set_list_items(cx, items);
        let _ = nav.scroll_to_and_select(cx, "R812");

        let sk = self.ui.kit_skeleton_region(cx, ids!(skel_region));
        sk.set_reduced_motion(cx, true);
        let ep = sk.begin_request(cx);
        let _ = sk.resolve_loaded(cx, ep);

        let drw = self.ui.kit_drawer(cx, ids!(drawer));
        drw.set_viewport_width_override(cx, 0.0);
        drw.open(cx);

        self.apply_draft_to_widgets(cx);
        self.applying_programmatic = false;
        self.sync_status(cx);
    }

    fn apply_draft_to_widgets(&mut self, cx: &mut Cx) {
        self.applying_programmatic = true;
        let d = self.model.active_draft().clone();
        let fld = self.ui.kit_field(cx, ids!(note_field));
        let _ = fld.input().sync_external_text(cx, &d.note);
        fld.set_error(cx, d.validation_error.as_deref().unwrap_or(""));

        self.ui
            .kit_date_picker(cx, ids!(date_picker))
            .set_date(cx, Some(d.release_date));
        self.ui
            .kit_time_picker(cx, ids!(time_picker))
            .set_time(cx, Some(d.cutoff_time));
        self.ui
            .kit_color_picker(cx, ids!(color_picker))
            .set_color(cx, d.committed_color);
        self.ui
            .kit_tag_input(cx, ids!(tag_input))
            .set_tags(cx, d.tags.clone());
        if d.accepted_files.is_empty() && d.rejected_files.is_empty() {
            self.ui.kit_file_drop(cx, ids!(file_drop)).clear_all(cx);
        }
        self.applying_programmatic = false;
    }

    fn sync_status(&self, cx: &mut Cx) {
        let drw = self.ui.kit_drawer(cx, ids!(drawer));
        let nav = self.ui.kit_navigation_stack(cx, ids!(nav_stack));
        let sk = self.ui.kit_skeleton_region(cx, ids!(skel_region));
        let d = self.model.active_draft();
        let (vw, vh) = self.model.viewport_size_px();
        let lock_cnt = usize::from(drw.holds_scrim_lock());
        let anchor = nav
            .selected_list_id()
            .unwrap_or_else(|| d.entity_id.clone());

        self.ui
            .kit_badge(cx, ids!(tier_badge))
            .set_text(cx, &format!("{vw:.0}x{vh:.0} · {:?}", drw.mode()));
        self.ui
            .kit_badge(cx, ids!(lock_badge))
            .set_text(cx, &format!("ScrimLock: {lock_cnt}"));
        let col_hex = format!(
            "#{:02X}{:02X}{:02X}",
            d.committed_color.r, d.committed_color.g, d.committed_color.b
        );
        self.ui.label(cx, ids!(status_lbl)).set_text(
            cx,
            &format!(
                "Status: entity={} mode={:?} open={} lock={lock_cnt} depth={} anchor={anchor} date={} time={} color={col_hex} preview_active={} tags={} files={}/{} skel={:?} err_vis={} commits={}",
                d.entity_id,
                drw.mode(),
                drw.is_open(),
                nav.depth(),
                d.release_date,
                d.cutoff_time.format_24(),
                d.color_preview_active,
                d.tags.len(),
                d.accepted_files.len(),
                d.rejected_files.len(),
                sk.phase(),
                self.model.is_first_error_visible(),
                self.model.commit_count(),
            ),
        );
        self.ui
            .label(cx, ids!(echo_lbl))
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
        if self.ui.button(cx, ids!(btn_reset)).clicked(actions) {
            self.init_workspace(cx);
            return;
        }

        let nav = self.ui.kit_navigation_stack(cx, ids!(nav_stack));
        let drw = self.ui.kit_drawer(cx, ids!(drawer));
        let cp = self.ui.kit_color_picker(cx, ids!(color_picker));

        if self.ui.button(cx, ids!(btn_inspect)).clicked(actions) {
            let id = self.model.active_draft().entity_id.clone();
            if drw.mode() == DrawerPresentationMode::Modal && nav.depth() == 1 {
                let _ = nav.push(cx, NavRouteEntry::new("detail", format!("Detail · {id}")));
                let _ = nav.push(cx, NavRouteEntry::new("edit", format!("Edit · {id}")));
            }
            self.model.open_inspector_for_active();
            drw.open(cx);
            self.sync_status(cx);
            return;
        }

        if self.ui.button(cx, ids!(btn_edit_date)).clicked(actions) {
            let dt = CalendarDate::try_new(2024, 3, 15).unwrap();
            self.model.edit_date(dt);
            self.apply_draft_to_widgets(cx);
            self.sync_status(cx);
            return;
        }
        if self.ui.button(cx, ids!(btn_edit_time)).clicked(actions) {
            let tm = LocalTime::try_from_hm(9, 30).unwrap();
            self.model.edit_time(tm);
            self.apply_draft_to_widgets(cx);
            self.sync_status(cx);
            return;
        }
        if self.ui.button(cx, ids!(btn_add_tag)).clicked(actions) {
            let _ = self.model.add_tag(TagItem::new("t-v05", "v0.5-ready"));
            self.apply_draft_to_widgets(cx);
            self.sync_status(cx);
            return;
        }
        if self.ui.button(cx, ids!(btn_temp_tag)).clicked(actions) {
            let _ = self.model.add_tag(TagItem::new("t-temp", "temp-undo"));
            self.apply_draft_to_widgets(cx);
            self.sync_status(cx);
            return;
        }
        if self.ui.button(cx, ids!(btn_color_preview)).clicked(actions) {
            let prev = ColorValue::new_rgba_permille(ColorSpaceTag::Srgb, 225, 29, 72, 0);
            self.model.begin_color_preview(prev);
            let _ = cp.set_preview_alpha_permille(cx, 0);
            cp.open_popup(cx);
            self.sync_status(cx);
            return;
        }
        if self.ui.button(cx, ids!(btn_color_cancel)).clicked(actions) {
            cp.cancel_preview(cx);
            cp.close_popup(cx);
            self.model.cancel_color_preview();
            self.sync_status(cx);
            return;
        }
        if self.ui.button(cx, ids!(btn_err_trigger)).clicked(actions) {
            self.model.edit_note("", (0, 0));
            let _ = self.model.commit_draft();
            self.apply_draft_to_widgets(cx);
            drw.set_body_scroll_y(cx, 0.0);
            self.sync_status(cx);
            return;
        }
        if self.ui.button(cx, ids!(btn_err_fix)).clicked(actions) {
            self.model
                .edit_note("Shard Draft R812 · Updated Bidirectional", (4, 15));
            self.apply_draft_to_widgets(cx);
            self.sync_status(cx);
            return;
        }
        if self.ui.button(cx, ids!(btn_slow_load)).clicked(actions) {
            let sk = self.ui.kit_skeleton_region(cx, ids!(skel_region));
            self.skel_epoch = sk.begin_request(cx);
            let _ = sk.advance_time_ms(cx, 150);
            let _ = self.model.begin_slow_telemetry_load();
            self.sync_status(cx);
            return;
        }
        if self.ui.button(cx, ids!(btn_resolve_load)).clicked(actions) {
            let sk = self.ui.kit_skeleton_region(cx, ids!(skel_region));
            let _ = sk.resolve_loaded(cx, self.skel_epoch);
            let _ = self.model.resolve_telemetry_load(self.skel_epoch);
            self.sync_status(cx);
            return;
        }
        if self.ui.button(cx, ids!(btn_undo)).clicked(actions) {
            if self.model.undo_last_draft_edit() {
                self.apply_draft_to_widgets(cx);
                self.sync_status(cx);
            }
            return;
        }
        if self.ui.button(cx, ids!(btn_files)).clicked(actions)
            || self
                .ui
                .kit_file_drop(cx, ids!(file_drop))
                .picker_requested(actions)
        {
            let batch = vec![
                FileDescriptor::new("f-r812", "r812_metrics.csv", "text/csv", 64_000),
                FileDescriptor::new(
                    "f-big",
                    "overflow.parquet",
                    "application/octet-stream",
                    28 * 1024 * 1024,
                ),
                FileDescriptor::new("f-bad", "autorun.exe", "application/x-msdownload", 2_048),
            ];
            let _ = self.ui.kit_file_drop(cx, ids!(file_drop)).receive_intake(
                cx,
                FileIntakeSource::KeyboardOrButtonPicker,
                batch.clone(),
                None,
            );
            let _ = self
                .model
                .process_files(FileIntakeSource::KeyboardOrButtonPicker, batch);
            self.sync_status(cx);
            return;
        }
        if self.ui.button(cx, ids!(btn_back)).clicked(actions) {
            if cp.is_popup_open() {
                cp.cancel_preview(cx);
                cp.close_popup(cx);
                self.model.cancel_color_preview();
            } else if drw.is_open() && drw.mode() == DrawerPresentationMode::Modal {
                drw.close(cx);
                let _ = self.model.handle_system_back();
            } else if nav.can_pop() {
                let _ = nav.pop(cx);
                let _ = self.model.handle_system_back();
            }
            self.sync_status(cx);
            return;
        }
        if self.ui.button(cx, ids!(btn_save)).clicked(actions) || drw.confirmed(actions) {
            match self.model.commit_draft() {
                Ok(_) => {}
                Err(err) => {
                    self.ui.kit_field(cx, ids!(note_field)).set_error(cx, &err);
                    drw.set_body_scroll_y(cx, 0.0);
                }
            }
            self.sync_status(cx);
            return;
        }

        if let Some(txt) = self.ui.kit_field(cx, ids!(note_field)).changed(actions) {
            if self.applying_programmatic {
                self.echoes += 1;
            } else {
                self.model.edit_note(txt, (0, 0));
            }
            self.sync_status(cx);
            return;
        }
        if self
            .ui
            .kit_date_picker(cx, ids!(date_picker))
            .date_committed(actions)
            .is_some()
            || self
                .ui
                .kit_time_picker(cx, ids!(time_picker))
                .time_committed(actions)
                .is_some()
            || cp.color_committed(actions).is_some()
            || self
                .ui
                .kit_tag_input(cx, ids!(tag_input))
                .added(actions)
                .is_some()
        {
            if self.applying_programmatic {
                self.echoes += 1;
            }
            self.sync_status(cx);
            return;
        }
        if cp.cancelled(actions).is_some() {
            self.model.cancel_color_preview();
            self.sync_status(cx);
            return;
        }
        if drw.mode_changed(actions).is_some()
            || drw.cancelled(actions)
            || drw.dismissed(actions).is_some()
            || nav.popped(actions).is_some()
        {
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
            self.init_workspace(cx);
        }
        if let Event::WindowGeomChange(geom) = event {
            let sz = geom.new_geom.inner_size;
            if sz.x > 0.0 && sz.y > 0.0 {
                let soft_kb = if sz.y <= 400.0 { 160.0 } else { 0.0 };
                self.model.resize_viewport(sz.x, sz.y, soft_kb);
            }
        }
        let actions = cx.capture_actions(|cx| {
            self.ui.handle_event(cx, event, &mut Scope::empty());
        });
        if !actions.is_empty() {
            self.handle_actions(cx, &actions);
        }
        if matches!(event, Event::Draw(_)) {
            self.sync_status(cx);
        }
    }
}
