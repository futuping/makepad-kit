//! Standalone v0.2 milestone integration consumer (`A8 · Create Project`)
//! exercising `forms` + `overlays` + `feedback` end-to-end using only `makepad-kit`
//! over a deterministic local mock directory & provisioning service.
pub use makepad_kit::makepad_widgets;
use makepad_kit::prelude::*;
use std::{cell::Cell, rc::Rc};

kit_app_main!(App);

script_mod! {
    use mod.prelude.widgets.*
    use mod.widgets.*
    use mod.kit.*

    startup() do #(App::script_component(vm)){
        ui: Root{
            main_window := Window{
                window.title: "Kit v0.2 Create Project integration fixture"
                window.inner_size: vec2(1040, 780)
                pass.clear_color: mod.kit.palette.surface
                body +: {
                    flow: Down
                    padding: Inset{ top: 14 left: 20 right: 20 bottom: 14 }
                    spacing: 8
                    clip_x: false
                    clip_y: false

                    // Header bar with Plan Badge, Local Mock Badge, Theme Toggle & Edit Modal trigger
                    View{
                        width: Fill height: 32 flow: Right align: Align{ y: 0.5 } spacing: 8
                        clip_x: false clip_y: false
                        KitLabelTitle{ text: "Create Project" }
                        plan_badge := KitBadge{ text: "Plan: Pro" }
                        mock_badge := KitBadgeSecondary{ text: "Local Mock" }
                        KitDividerVertical{}
                        cp_ctx_menu := KitContextMenu{
                            target_id: "create-project-presets"
                            preset_btn := KitButtonOutline{
                                height: 28
                                draw_bg.border_radius: 8.0
                                text: "Presets"
                            }
                        }
                        cp_quota_pop := KitPopover{
                            title: "Regional NVMe Quota"
                            description: "Provisioned GiB (10–500 GiB). Snapshots bill incrementally."
                            popover_width: 260.0
                            trigger := View{
                                width: Fit height: Fit
                                clip_x: false clip_y: false
                                quota_help_btn := KitButtonGhost{
                                    height: 28
                                    draw_bg.border_radius: 8.0
                                    text: "Quota info"
                                }
                            }
                        }
                        View{ width: Fill height: 1 }
                        edit_project_btn := KitButtonSecondary{
                            height: 28
                            draw_bg.border_radius: 8.0
                            text: "Edit project"
                        }
                        toggle_theme := KitButtonOutline{
                            height: 28
                            draw_bg.border_radius: 8.0
                            text: "Toggle theme"
                        }
                    }

                    KitDivider{}

                    // Deterministic Mock Async & Server Controls (kept in top-left/top row clear of bottom-right Toast stack!)
                    View{
                        width: Fill height: Fit flow: Right{ wrap: true } align: Align{ y: 0.5 } spacing: 6
                        clip_x: false clip_y: false
                        race_ba_btn := KitButtonOutline{
                            height: 26
                            draw_bg.border_radius: 7.0
                            text: "Race A->B"
                        }
                        owner_empty_btn := KitButtonOutline{
                            height: 26
                            draw_bg.border_radius: 7.0
                            text: "Owner Empty"
                        }
                        owner_err_btn := KitButtonOutline{
                            height: 26
                            draw_bg.border_radius: 7.0
                            text: "Owner Error"
                        }
                        rm_u9_sw := KitSwitchSm{
                            text: "Remove u9"
                            checked: false
                        }
                        hold_server_sw := KitSwitchSm{
                            text: "Hold server"
                            checked: true
                        }
                        deliver_fail_btn := KitButtonOutline{
                            height: 26
                            draw_bg.border_radius: 7.0
                            text: "Deliver 503"
                        }
                        deliver_ok_btn := KitButtonOutline{
                            height: 26
                            draw_bg.border_radius: 7.0
                            text: "Deliver 200"
                        }
                    }

                    cp_progress := KitProgress{
                        visible: false
                        width: Fill
                        label: "Provisioning mock project…"
                        show_value: true
                        indeterminate: true
                        reduced_motion: true
                    }

                    cp_alert := KitAlertDestructive{
                        visible: false
                        title: "Mock quota service returned HTTP 503"
                        description: "Draft preserved locally; retry when ready."
                        action_text: "Retry submit"
                        dismissable: true
                    }

                    // Main Create Project KitForm (uses built-in `body +:` and `form_footer +:`!)
                    cp_form := KitForm{
                        width: Fill height: Fit
                        submit_on_enter: true
                        submit_text: "Create project"
                        submitting_text: "Creating…"
                        cancel_text: "Reset draft"

                        // Keep form footer buttons aligned LEFT (`align.x = 0.0`) so they never
                        // sit underneath the bottom-right 356px floating Toast overlay!
                        form_footer +: {
                            align: Align{ x: 0.0 y: 0.5 }
                        }

                        body +: {
                            View{
                                width: Fill height: Fit flow: Right spacing: 14
                                clip_x: false clip_y: false
                                cp_name := KitField{
                                    width: Fill
                                    label: "Project name"
                                    placeholder: "Acme AI"
                                    required: true
                                    description: "Displayed across workspace audit logs."
                                }
                                View{
                                    width: Fill height: Fit flow: Down spacing: 6
                                    clip_x: false clip_y: false
                                    KitLabel{ text: "Project owner *" }
                                    cp_owner := KitComboBox{
                                        width: Fill
                                        a11y_name: "Project owner"
                                        placeholder: "Search member (Lee, 陈默)..."
                                        async_mode: true
                                    }
                                    cp_owner_err := KitFormErrorLabel{}
                                }
                            }

                            View{
                                width: Fill height: Fit flow: Down spacing: 6
                                clip_x: false clip_y: false
                                KitLabel{ text: "Description" }
                                cp_desc := KitTextArea{
                                    width: Fill
                                    min_rows: 3
                                    a11y_name: "Project description"
                                    empty_text: "Multi-line CJK & English project notes..."
                                }
                            }

                            View{
                                width: Fill height: Fit flow: Right spacing: 14
                                clip_x: false clip_y: false
                                View{
                                    width: Fill height: Fit flow: Down spacing: 6
                                    clip_x: false clip_y: false
                                    KitLabel{ text: "Optional webhook secret" }
                                    cp_secret := KitPasswordInput{
                                        width: Fill
                                        a11y_name: "Optional webhook secret"
                                        empty_text: "Fictional token (never logged)..."
                                    }
                                }
                                View{
                                    width: Fill height: Fit flow: Down spacing: 6
                                    clip_x: false clip_y: false
                                    KitLabel{ text: "Storage quota (10–500 GiB) *" }
                                    cp_quota := KitNumberInput{
                                        width: Fill
                                        a11y_name: "Storage quota GiB"
                                        has_min: true
                                        min: 10.0
                                        has_max: true
                                        max: 500.0
                                        step: 10.0
                                        value: 100.0
                                    }
                                    cp_quota_err := KitFormErrorLabel{}
                                }
                            }

                            View{
                                width: Fill height: Fit flow: Right spacing: 16
                                clip_x: false clip_y: false
                                View{
                                    width: Fill height: Fit flow: Down spacing: 6
                                    clip_x: false clip_y: false
                                    KitLabel{ text: "Permissions" }
                                    cp_perm := KitRadioGroupHorizontal{
                                        a11y_name: "Permissions"
                                        option_ids: ["read", "write", "admin"]
                                        options: ["Read-only", "Read & Write", "Admin"]
                                        selected_id: "write"
                                    }
                                }
                                View{
                                    width: 260 height: Fit flow: Down spacing: 6
                                    clip_x: false clip_y: false
                                    cp_ret_label := KitLabel{ text: "Retention: 30 days" }
                                    cp_retention := KitSlider{
                                        width: Fill
                                        a11y_name: "Retention days"
                                        min: 7.0
                                        max: 90.0
                                        step: 1.0
                                        value: 30.0
                                    }
                                }
                            }
                        }
                    }

                    KitDivider{}

                    // Non-sensitive status & redacted commit telemetry
                    View{
                        width: Fill height: 20 flow: Right align: Align{ y: 0.5 } spacing: 14
                        commit_status := KitLabelCaption{ text: "Committed#0" }
                        req_status := KitLabelCaption{ text: "Requests: 0" }
                        echo_status := KitLabelCaption{ text: "Echoes: 0" }
                        owner_status := KitLabelCaption{ text: "OwnerId: none" }
                        stale_status := KitLabelCaption{ text: "IgnoredStale: 0" }
                        invalid_status := KitLabelCaption{ text: "FirstInvalid: none" }
                        toast_status := KitLabelCaption{ text: "Toasts: 0" }
                    }
                    summary_status := KitLabelCaption{
                        width: Fill
                        text: "Summary: none"
                    }

                    // Step 4 Re-open & Edit Modal + Stacked Discard Confirmation Modal
                    edit_dialog := KitDialog{
                        title: "Edit committed project"
                        description: "Only explicit Save mutates the committed project snapshot."
                        confirm_text: "Save project"
                        cancel_text: "Cancel edit"
                        card +: {
                            body +: {
                                edit_name := KitField{
                                    width: Fill
                                    label: "Committed project name"
                                    required: true
                                }
                                edit_quota := KitNumberInput{
                                    width: Fill
                                    a11y_name: "Committed quota GiB"
                                    has_min: true
                                    min: 10.0
                                    has_max: true
                                    max: 500.0
                                    step: 10.0
                                    value: 120.0
                                }
                                edit_perm := KitRadioGroupHorizontal{
                                    a11y_name: "Committed permission"
                                    option_ids: ["read", "write", "admin"]
                                    options: ["Read-only", "Read & Write", "Admin"]
                                    selected_id: "write"
                                }
                                discard_open_btn := KitButtonOutline{
                                    height: 28
                                    draw_bg.border_radius: 8.0
                                    text: "Discard edits…"
                                }
                            }
                        }
                    }

                    discard_dialog := KitDialog{
                        title: "Discard unsaved edits?"
                        description: "Revert modal draft back to the last committed project snapshot."
                        destructive: true
                        confirm_text: "Discard changes"
                        cancel_text: "Keep editing"
                    }

                    toaster := KitToast{
                        auto_timer: false
                        max_visible: 3
                    }
                    host := KitHost{}
                }
            }
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
struct ProjectSnapshot {
    name: String,
    owner_id: String,
    description: String,
    secret_len: usize,
    quota_gib: u32,
    permission: String,
    retention_days: u32,
}

#[derive(Script, ScriptHook)]
pub struct App {
    #[live]
    ui: WidgetRef,
    #[rust]
    initialized: bool,
    #[rust]
    u9_removed: Option<Rc<Cell<bool>>>,
    #[rust]
    hold_server: bool,
    #[rust]
    pending_ticket: Option<FormSubmitTicket>,
    #[rust]
    commit_seq: usize,
    #[rust]
    request_count: usize,
    #[rust]
    echo_count: usize,
    #[rust]
    ignored_stale: usize,
    #[rust]
    toast_shown_count: usize,
    #[rust]
    first_invalid: String,
    #[rust]
    applying_programmatic: bool,
    #[rust]
    committed: Option<ProjectSnapshot>,
}

impl App {
    fn directory_options(u9_removed: bool, query: &str) -> Vec<SelectOption> {
        let mut all = vec![
            SelectOption::new("u7", "Lee"),
            SelectOption::new("u12", "陈默"),
            SelectOption::new("u15", "Priya Nair"),
            SelectOption::disabled("u-bot", "Archived Bot"),
        ];
        if !u9_removed {
            all.insert(1, SelectOption::new("u9", "Lee"));
        }
        let q = query.trim().to_lowercase();
        if q.is_empty() {
            all
        } else {
            all.into_iter()
                .filter(|o| o.label.to_lowercase().contains(&q) || o.id.to_lowercase().contains(&q))
                .collect()
        }
    }

    fn u9_flag(&mut self) -> Rc<Cell<bool>> {
        if let Some(rc) = &self.u9_removed {
            Rc::clone(rc)
        } else {
            let rc = Rc::new(Cell::new(false));
            self.u9_removed = Some(Rc::clone(&rc));
            rc
        }
    }

    fn ensure_init(&mut self, cx: &mut Cx) {
        if self.initialized {
            return;
        }
        self.initialized = true;
        self.hold_server = true;
        self.first_invalid = "none".to_owned();
        self.applying_programmatic = true;

        self.ui.kit_context_menu(cx, ids!(cp_ctx_menu)).set_entries(
            cx,
            vec![
                ContextMenuEntry::section_label("Form presets"),
                ContextMenuEntry::command("reset-defaults", "Reset defaults"),
            ],
        );

        let _ = self
            .ui
            .kit_combo_box(cx, ids!(cp_owner))
            .set_options(cx, Self::directory_options(false, ""));

        let u9_flag = self.u9_flag();
        let form = self.ui.kit_form(cx, ids!(cp_form));
        form.register_field(
            cx,
            "name",
            ids!(cp_name),
            Some(Rc::new(|v, _| {
                v.trim()
                    .is_empty()
                    .then(|| "Project name is required.".to_owned())
            })),
        );
        form.register_field(
            cx,
            "owner",
            ids!(cp_owner),
            Some(Rc::new(move |v, _| {
                let id = v.trim();
                if id.is_empty() {
                    return Some("Project owner is required.".to_owned());
                }
                let ok = Self::directory_options(u9_flag.get(), "")
                    .iter()
                    .any(|o| o.id == id && o.enabled);
                (!ok).then(|| format!("Owner `{id}` is unavailable."))
            })),
        );
        form.bind_error_label(cx, "owner", ids!(cp_owner_err));
        form.register_field(cx, "desc", ids!(cp_desc), None);
        form.register_field(cx, "secret", ids!(cp_secret), None);
        form.register_field(
            cx,
            "quota",
            ids!(cp_quota),
            Some(Rc::new(|v, _| {
                let Ok(n) = v.trim().parse::<f64>() else {
                    return Some("Enter a valid number (10–500 GiB).".to_owned());
                };
                if !n.is_finite() || !(10.0..=500.0).contains(&n) {
                    Some("Quota must be 10–500 GiB.".to_owned())
                } else {
                    None
                }
            })),
        );
        form.bind_error_label(cx, "quota", ids!(cp_quota_err));
        form.register_field(cx, "perm", ids!(cp_perm), None);
        form.register_field(cx, "retention", ids!(cp_retention), None);

        self.applying_programmatic = false;
        self.refresh_status(cx);
    }

    fn refresh_status(&mut self, cx: &mut Cx) {
        self.ui
            .label(cx, ids!(commit_status))
            .set_text(cx, &format!("Committed#{}", self.commit_seq));
        self.ui
            .label(cx, ids!(req_status))
            .set_text(cx, &format!("Requests: {}", self.request_count));
        self.ui
            .label(cx, ids!(echo_status))
            .set_text(cx, &format!("Echoes: {}", self.echo_count));
        let owner_id = self
            .ui
            .kit_combo_box(cx, ids!(cp_owner))
            .selected_id()
            .unwrap_or_else(|| "none".to_owned());
        self.ui
            .label(cx, ids!(owner_status))
            .set_text(cx, &format!("OwnerId: {owner_id}"));
        self.ui
            .label(cx, ids!(stale_status))
            .set_text(cx, &format!("IgnoredStale: {}", self.ignored_stale));
        self.ui
            .label(cx, ids!(invalid_status))
            .set_text(cx, &format!("FirstInvalid: {}", self.first_invalid));
        self.ui
            .label(cx, ids!(toast_status))
            .set_text(cx, &format!("Toasts: {}", self.toast_shown_count));

        let summary = match &self.committed {
            None => "Summary: none".to_owned(),
            Some(p) => {
                let sec = if p.secret_len == 0 {
                    "none".to_owned()
                } else {
                    format!("Redacted({} chars)", p.secret_len)
                };
                format!(
                    "Summary: {} | owner={} | quota={}GiB | perm={} | ret={}d | secret={sec}",
                    p.name, p.owner_id, p.quota_gib, p.permission, p.retention_days
                )
            }
        };
        self.ui
            .label(cx, ids!(summary_status))
            .set_text(cx, &summary);
    }

    fn reset_defaults(&mut self, cx: &mut Cx) {
        self.applying_programmatic = true;
        self.ui
            .kit_number_input(cx, ids!(cp_quota))
            .set_value(cx, Some(100.0));
        let _ = self
            .ui
            .kit_radio_group(cx, ids!(cp_perm))
            .set_selected_id(cx, "write");
        self.ui
            .kit_slider(cx, ids!(cp_retention))
            .set_value(cx, 30.0);
        self.ui
            .label(cx, ids!(cp_ret_label))
            .set_text(cx, "Retention: 30 days");
        self.applying_programmatic = false;
        self.refresh_status(cx);
    }

    fn seed_edit_modal(&mut self, cx: &mut Cx) {
        self.applying_programmatic = true;
        if let Some(ref snap) = self.committed {
            self.ui
                .kit_field(cx, ids!(edit_name))
                .input()
                .set_text_reset(cx, &snap.name);
            self.ui
                .kit_number_input(cx, ids!(edit_quota))
                .set_value(cx, Some(snap.quota_gib as f64));
            let _ = self
                .ui
                .kit_radio_group(cx, ids!(edit_perm))
                .set_selected_id(cx, &snap.permission);
        }
        self.applying_programmatic = false;
    }
}

impl MatchEvent for App {
    fn handle_startup(&mut self, cx: &mut Cx) {
        self.ensure_init(cx);
    }

    fn handle_actions(&mut self, cx: &mut Cx, actions: &Actions) {
        if self.applying_programmatic {
            self.echo_count += 1;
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

        // ContextMenu reset defaults
        let ctx = self.ui.kit_context_menu(cx, ids!(cp_ctx_menu));
        if self.ui.button(cx, ids!(preset_btn)).clicked(actions) {
            ctx.open(cx);
            return;
        }
        if let Some((_, cmd)) = ctx.invoked(actions) {
            if cmd == "reset-defaults" {
                self.reset_defaults(cx);
            }
            return;
        }

        // Slider retention label
        let slider = self.ui.kit_slider(cx, ids!(cp_retention));
        if let Some(v) = slider
            .preview(actions)
            .or_else(|| slider.committed(actions))
        {
            self.ui
                .label(cx, ids!(cp_ret_label))
                .set_text(cx, &format!("Retention: {} days", v.round() as u32));
            return;
        }

        // Owner ComboBox async directory & out-of-order race controls
        let u9_removed = self.u9_flag().get();
        let owner_cb = self.ui.kit_combo_box(cx, ids!(cp_owner));
        if let Some(ticket) = owner_cb.queried(actions) {
            let opts = Self::directory_options(u9_removed, &ticket.query_text);
            let _ = owner_cb.apply_async_results(cx, &ticket, opts);
            self.refresh_status(cx);
            return;
        }
        if let Some(ticket) = owner_cb.retry_requested(actions) {
            let opts = Self::directory_options(u9_removed, &ticket.query_text);
            let _ = owner_cb.apply_async_results(cx, &ticket, opts);
            self.refresh_status(cx);
            return;
        }
        if owner_cb.changed(actions).is_some() || owner_cb.cleared(actions).is_some() {
            self.refresh_status(cx);
            return;
        }
        if self.ui.button(cx, ids!(race_ba_btn)).clicked(actions) {
            let mut ticket_a = None;
            let mut ticket_b = None;
            let _ = cx.capture_actions(|cx| {
                ticket_a = owner_cb.query_by_user(cx, "陈");
                ticket_b = owner_cb.query_by_user(cx, "Lee");
            });
            if let Some(ref tb) = ticket_b {
                let opts_b = Self::directory_options(u9_removed, "Lee");
                let _ = owner_cb.apply_async_results(cx, tb, opts_b);
            }
            if let Some(ref ta) = ticket_a {
                let opts_a = Self::directory_options(u9_removed, "陈");
                if owner_cb.apply_async_results(cx, ta, opts_a).is_err() {
                    self.ignored_stale += 1;
                }
            }
            self.refresh_status(cx);
            return;
        }
        if self.ui.button(cx, ids!(owner_empty_btn)).clicked(actions) {
            let mut ticket_opt = None;
            let _ = cx.capture_actions(|cx| {
                ticket_opt = owner_cb.query_by_user(cx, "zzz-empty");
            });
            if let Some(t) = ticket_opt {
                let _ = owner_cb.apply_async_results(cx, &t, Vec::new());
            }
            self.refresh_status(cx);
            return;
        }
        if self.ui.button(cx, ids!(owner_err_btn)).clicked(actions) {
            owner_cb.close(cx);
            let mut ticket_opt = None;
            let _ = cx.capture_actions(|cx| {
                ticket_opt = owner_cb.open(cx);
            });
            if let Some(t) = ticket_opt {
                let _ = owner_cb.apply_async_error(cx, &t, "Mock directory 504", true);
            }
            self.refresh_status(cx);
            return;
        }
        if let Some(rm) = self.ui.kit_switch(cx, ids!(rm_u9_sw)).changed(actions) {
            self.u9_flag().set(rm);
            self.applying_programmatic = true;
            let prev = owner_cb.selected_id();
            let _ = owner_cb.set_options(cx, Self::directory_options(rm, ""));
            if !rm {
                if let Some(ref pid) = prev {
                    let _ = owner_cb.restore_selected_id(cx, pid, Some("Lee"));
                }
            }
            self.applying_programmatic = false;
            self.refresh_status(cx);
            return;
        }
        if let Some(hold) = self
            .ui
            .kit_switch(cx, ids!(hold_server_sw))
            .changed(actions)
        {
            self.hold_server = hold;
            return;
        }

        // In-flight server resolution controls
        if self.ui.button(cx, ids!(deliver_fail_btn)).clicked(actions) {
            if let Some(ticket) = self.pending_ticket.take() {
                let _ = self.ui.kit_form(cx, ids!(cp_form)).complete_submit_failure(
                    cx,
                    &ticket,
                    None,
                    &[],
                );
                self.ui.widget(cx, ids!(cp_progress)).set_visible(cx, false);
                self.ui.widget(cx, ids!(cp_alert)).set_visible(cx, true);
                self.refresh_status(cx);
            }
            return;
        }
        if self.ui.button(cx, ids!(deliver_ok_btn)).clicked(actions) {
            if let Some(ticket) = self.pending_ticket.take() {
                let form = self.ui.kit_form(cx, ids!(cp_form));
                if form.complete_submit_success(cx, &ticket).is_ok() {
                    let secret_len = self
                        .ui
                        .kit_password_input(cx, ids!(cp_secret))
                        .text()
                        .chars()
                        .count();
                    let quota = ticket
                        .values
                        .get("quota")
                        .and_then(|s| s.trim().parse::<f64>().ok())
                        .unwrap_or(100.0) as u32;
                    let ret = self.ui.kit_slider(cx, ids!(cp_retention)).value().round() as u32;
                    let name = ticket.values.get("name").cloned().unwrap_or_default();
                    let owner_id = ticket.values.get("owner").cloned().unwrap_or_default();
                    let description = ticket.values.get("desc").cloned().unwrap_or_default();
                    let permission = self
                        .ui
                        .kit_radio_group(cx, ids!(cp_perm))
                        .selected_id()
                        .unwrap_or_else(|| "write".to_owned());
                    self.committed = Some(ProjectSnapshot {
                        name: name.clone(),
                        owner_id,
                        description,
                        secret_len,
                        quota_gib: quota,
                        permission,
                        retention_days: ret,
                    });
                    self.commit_seq += 1;
                    self.first_invalid = "none".to_owned();
                    self.ui.widget(cx, ids!(cp_alert)).set_visible(cx, false);
                    let prog = self.ui.kit_progress(cx, ids!(cp_progress));
                    prog.set_value(cx, 100.0);
                    self.ui.widget(cx, ids!(cp_progress)).set_visible(cx, true);

                    self.toast_shown_count += 1;
                    let _ = self.ui.kit_toast(cx, ids!(toaster)).show(
                        cx,
                        ToastSpec::new("project-created", "Project created")
                            .with_tone(ToastTone::Success)
                            .with_description(format!("{name} committed (#{}).", self.commit_seq)),
                    );
                    self.refresh_status(cx);
                }
            }
            return;
        }

        if self
            .ui
            .kit_alert(cx, ids!(cp_alert))
            .action_clicked(actions)
        {
            let _ = self.ui.kit_form(cx, ids!(cp_form)).try_submit(cx);
            return;
        }

        // Form actions
        let form = self.ui.kit_form(cx, ids!(cp_form));
        if let Some((first_id, _)) = form.validation_failed(actions) {
            self.first_invalid = first_id;
            self.refresh_status(cx);
            return;
        }
        if let Some(ticket) = form.submitted(actions) {
            self.request_count += 1;
            self.first_invalid = "none".to_owned();
            self.ui.widget(cx, ids!(cp_alert)).set_visible(cx, false);
            let prog = self.ui.kit_progress(cx, ids!(cp_progress));
            prog.set_indeterminate(cx, true);
            self.ui.widget(cx, ids!(cp_progress)).set_visible(cx, true);
            if self.hold_server {
                self.pending_ticket = Some(ticket);
            }
            self.refresh_status(cx);
            return;
        }
        if form.cancelled(actions).is_some() {
            self.pending_ticket = None;
            self.ui.widget(cx, ids!(cp_progress)).set_visible(cx, false);
            self.ui.widget(cx, ids!(cp_alert)).set_visible(cx, false);
            self.refresh_status(cx);
            return;
        }

        // Step 4 Re-open & Edit Modal + Stacked Discard Confirmation Modal
        if self.ui.button(cx, ids!(edit_project_btn)).clicked(actions) {
            self.seed_edit_modal(cx);
            self.ui.kit_dialog(cx, ids!(edit_dialog)).open(cx);
            return;
        }
        if self.ui.button(cx, ids!(discard_open_btn)).clicked(actions) {
            self.ui.kit_dialog(cx, ids!(discard_dialog)).open(cx);
            return;
        }
        if self
            .ui
            .kit_dialog(cx, ids!(discard_dialog))
            .confirmed(actions)
        {
            self.seed_edit_modal(cx);
            self.ui.kit_dialog(cx, ids!(edit_dialog)).close(cx);
            self.refresh_status(cx);
            return;
        }
        if self.ui.kit_dialog(cx, ids!(edit_dialog)).confirmed(actions) {
            let new_name = self.ui.kit_field(cx, ids!(edit_name)).text();
            if !new_name.trim().is_empty() {
                let quota = self
                    .ui
                    .kit_number_input(cx, ids!(edit_quota))
                    .value()
                    .unwrap_or(120.0) as u32;
                let perm = self
                    .ui
                    .kit_radio_group(cx, ids!(edit_perm))
                    .selected_id()
                    .unwrap_or_else(|| "write".to_owned());
                if let Some(ref mut snap) = self.committed {
                    snap.name = new_name.trim().to_owned();
                    snap.quota_gib = quota;
                    snap.permission = perm;
                }
                self.commit_seq += 1;
                self.refresh_status(cx);
            }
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
        if let Event::KeyDown(KeyEvent {
            key_code: KeyCode::F3,
            is_repeat: false,
            ..
        }) = event
        {
            let next = if base_theme(cx) == BaseTheme::Light {
                BaseTheme::Dark
            } else {
                BaseTheme::Light
            };
            set_base_theme(cx, next);
            cx.request_style_reload();
            return;
        }
        self.ui.handle_event(cx, event, &mut Scope::empty());
        self.match_event(cx, event);
    }
}
