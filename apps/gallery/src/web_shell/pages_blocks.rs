//! Interactive v0.2 `Create Project` Block (`blocks/create-project`,
//! `features = ["forms", "overlays", "feedback"]`) composing all v0.1 + v0.2 controls
//! (`KitForm`, `KitField`, `KitTextArea`, `KitPasswordInput`, `KitNumberInput`,
//! `KitRadioGroup`, `KitSlider`, `KitComboBox`, `KitPopover`, `KitContextMenu`,
//! `KitBadge`, `KitProgress`, `KitAlert`, `KitToast`, `KitDialog`, `KitHost`)
//! over a deterministic local mock directory & provisioning service.
use makepad_kit::prelude::*;

#[cfg(all(feature = "forms", feature = "overlays", feature = "feedback"))]
use std::{cell::Cell, rc::Rc};

#[cfg(all(feature = "forms", feature = "overlays", feature = "feedback"))]
script_mod! {
    use mod.prelude.widgets.*
    use mod.widgets.*
    use mod.kit.*
    use mod.web.*
    use mod.web_ui.*
    let wp = mod.web_palette

    mod.web_pages.CreateProjectPage = FlowView{
        width: Fill height: Fit flow: Down spacing: 20

        ShowcaseFigure{
            // Block Chrome Header Bar
            FlowView{
                width: Fill height: 44 flow: Right align: Align{ y: 0.5 }
                padding: Inset{ left: 16 right: 14 top: 0 bottom: 0 } spacing: 8
                KitIcon{ draw_icon.svg: mod.kit.icons.plus }
                H3{ text: "create-project-01" }
                cp_plan_badge := KitBadge{ text: "Plan: Pro" }
                KitBadgeSecondary{ text: "Local Mock" }
                View{ width: Fill height: 1 }
                cp_commit_badge := KitBadgeOutline{ text: "Committed#0" }
                cp_echo_label := KitLabelCaption{ text: "Requests: 0 · Echoes: 0" }
            }

            // Live Interactive Create Project Surface
            RoundedView{
                width: Fill height: Fit flow: Down
                clip_x: false clip_y: false
                padding: Inset{ top: 22 bottom: 20 left: 22 right: 22 } spacing: 14
                draw_bg +: {
                    color_dither: 0.0
                    color: wp.surface
                    border_color: wp.border
                    border_size: 1.0
                    border_radius: 16.0
                }

                // Preset ContextMenu bar + Edit Committed modal launcher
                FlowView{
                    width: Fill height: Fit flow: Right align: Align{ y: 0.5 } spacing: 10
                    cp_ctx_menu := KitContextMenu{
                        target_id: "create-project-defaults"
                        cp_preset_btn := KitButtonOutline{
                            height: 28
                            draw_bg.border_radius: 8.0
                            text: "Presets (Right-click or Click)"
                        }
                    }
                    cp_quota_pop := KitPopover{
                        title: "Regional NVMe Quota"
                        description: "Provisioned burst GiB (10–500 GiB). Snapshots bill incrementally; right-click Presets to restore 100 GiB / Write / 30d defaults."
                        popover_width: 280.0
                        trigger := View{
                            width: Fit height: Fit
                            clip_x: false clip_y: false
                            cp_quota_info_btn := KitButtonGhost{
                                height: 28
                                draw_bg.border_radius: 8.0
                                text: "Quota info"
                            }
                        }
                    }
                    View{ width: Fill height: 1 }
                    cp_edit_modal_btn := KitButtonSecondary{
                        height: 28
                        draw_bg.border_radius: 8.0
                        text: "Edit committed project…"
                    }
                }

                // Mock Async Directory & Provisioning Controls (for reproducible race/failure testing)
                FlowView{
                    width: Fill height: Fit flow: Right{ wrap: true } align: Align{ y: 0.5 } spacing: 6
                    KitLabelCaption{ text: "Mock controls:" }
                    cp_race_ba_btn := KitButtonOutline{
                        height: 26
                        draw_bg.border_radius: 7.0
                        text: "Query A→B (B before A)"
                    }
                    cp_empty_q_btn := KitButtonOutline{
                        height: 26
                        draw_bg.border_radius: 7.0
                        text: "Owner empty"
                    }
                    cp_err_q_btn := KitButtonOutline{
                        height: 26
                        draw_bg.border_radius: 7.0
                        text: "Owner error"
                    }
                    cp_rm_u9_sw := KitSwitchSm{
                        text: "Remove u9"
                        checked: false
                    }
                    cp_hold_req_sw := KitSwitchSm{
                        text: "Hold server"
                        checked: false
                    }
                    cp_fail_next_sw := KitSwitchSm{
                        text: "Fail next submit"
                        checked: false
                    }
                    cp_resolve_fail_btn := KitButtonOutline{
                        height: 26
                        draw_bg.border_radius: 7.0
                        text: "Deliver 503"
                    }
                    cp_resolve_ok_btn := KitButtonOutline{
                        height: 26
                        draw_bg.border_radius: 7.0
                        text: "Deliver 200 OK"
                    }
                }

                cp_progress := KitProgress{
                    visible: false
                    width: Fill
                    label: "Provisioning mock project workspace…"
                    show_value: true
                    indeterminate: true
                }

                cp_server_alert := KitAlertDestructive{
                    visible: false
                    title: "Mock provisioning service unavailable (HTTP 503)"
                    description: "Your form draft is preserved locally. Retry when ready."
                    action_text: "Retry create"
                    dismissable: true
                }

                cp_form := KitForm{
                    width: Fill height: Fit
                    submit_on_enter: true
                    submit_text: "Create project"
                    submitting_text: "Creating…"
                    cancel_text: "Reset draft"

                    body +: {
                        FlowView{
                            width: Fill height: Fit flow: Right spacing: 14
                            cp_name := KitField{
                                width: Fill
                                label: "Project name"
                                placeholder: "Acme AI Gateway"
                                required: true
                                description: "Public display name in organization audit logs."
                            }
                            FlowView{
                                width: Fill height: Fit flow: Down spacing: 6
                                KitLabel{ text: "Project owner *" }
                                cp_owner := KitComboBox{
                                    width: Fill
                                    a11y_name: "Project owner"
                                    placeholder: "Search member (Lee u7/u9, Morgan)..."
                                    async_mode: true
                                }
                                cp_owner_err := KitFormErrorLabel{}
                            }
                        }

                        FlowView{
                            width: Fill height: Fit flow: Down spacing: 6
                            KitLabel{ text: "Project description" }
                            cp_desc := KitTextArea{
                                width: Fill
                                min_rows: 3
                                a11y_name: "Project description"
                                empty_text: "Multi-line scope, regional failover notes (CJK & Latin)..."
                            }
                        }

                        FlowView{
                            width: Fill height: Fit flow: Right spacing: 14
                            FlowView{
                                width: Fill height: Fit flow: Down spacing: 6
                                KitLabel{ text: "Optional webhook secret" }
                                cp_secret := KitPasswordInput{
                                    width: Fill
                                    a11y_name: "Optional webhook secret"
                                    empty_text: "Fictional signing secret (redacted in summaries)..."
                                }
                                KitLabelCaption{ text: "Never printed in summaries, logs, or screenshots." }
                            }
                            FlowView{
                                width: Fill height: Fit flow: Down spacing: 6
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

                        FlowView{
                            width: Fill height: Fit flow: Right spacing: 16
                            FlowView{
                                width: Fill height: Fit flow: Down spacing: 6
                                KitLabel{ text: "Default member permission" }
                                cp_perm := KitRadioGroupHorizontal{
                                    a11y_name: "Default member permission"
                                    option_ids: ["read", "write", "admin"]
                                    options: ["Read-only", "Read & Write", "Admin"]
                                    selected_id: "write"
                                }
                            }
                            FlowView{
                                width: 240 height: Fit flow: Down spacing: 6
                                cp_ret_label := KitLabel{ text: "Log retention: 30 days" }
                                cp_retention := KitSlider{
                                    width: Fill
                                    a11y_name: "Log retention days"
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

                cp_summary_label := KitLabelCaption{
                    width: Fill
                    text: "Committed#0 · No project committed yet (local mock)."
                }
                cp_diag_label := KitLabelCaption{
                    width: Fill
                    text: "OwnerSelected: none · IgnoredStale: 0 · FirstInvalid: none · Toasts: 0"
                }
            }
        }

        H2{ text: "End-to-End Composition Contract" }
        BodyCopy{
            text: "Create Project composes `forms` + `overlays` + `feedback` over a deterministic local mock service: out-of-order `KitComboBox` queries (`B` before `A`) disambiguate duplicate `Lee` names by stable ID (`u7` vs `u9`), `KitForm` enforces single in-flight submission while `KitProgress`, `KitAlert`, and `KitToast` report progress, draft-preserving failure, and single-toast commit."
        }
        CodeBox{
            CodeNums{ text: " 1\n 2\n 3\n 4\n 5\n 6\n 7" }
            CodeBody{
                text: "// Cargo.toml:\nmakepad-kit = { ..., default-features = false, features = [\"forms\", \"overlays\", \"feedback\"] }\n\n// Never log or display password plaintext — use redacted length summaries:\nlet secret_tag = pw.redacted_summary(); // e.g. \"[redacted 11 chars]\"\n// Single in-flight submit lock + draft-preserving server error:\nlet _ = form.complete_submit_failure(cx, &ticket, Some(\"HTTP 503\".into()), &[]);"
            }
        }

        cp_toaster := KitToast{
            max_visible: 3
        }
    }

    mod.web_pages.CreateProjectModals = View{
        width: 0 height: 0
        clip_x: false clip_y: false

        cp_edit_dialog := KitDialog{
            title: "Edit committed project"
            description: "Only explicit Save mutates the committed project snapshot; Esc, ×, scrim, and Discard preserve it."
            confirm_text: "Save project"
            cancel_text: "Cancel edit"
            card +: {
                body +: {
                    cp_edit_name := KitField{
                        width: Fill
                        label: "Committed project name"
                        required: true
                    }
                    cp_edit_quota := KitNumberInput{
                        width: Fill
                        a11y_name: "Committed quota GiB"
                        has_min: true
                        min: 10.0
                        has_max: true
                        max: 500.0
                        step: 10.0
                        value: 120.0
                    }
                    cp_edit_perm := KitRadioGroupHorizontal{
                        a11y_name: "Committed permission"
                        option_ids: ["read", "write", "admin"]
                        options: ["Read-only", "Read & Write", "Admin"]
                        selected_id: "write"
                    }
                    cp_edit_discard_btn := KitButtonOutline{
                        height: 28
                        draw_bg.border_radius: 8.0
                        text: "Discard edits…"
                    }
                }
            }
        }

        cp_discard_dialog := KitDialog{
            title: "Discard unsaved edits?"
            description: "Revert modal draft back to the last committed project snapshot."
            destructive: true
            confirm_text: "Discard changes"
            cancel_text: "Keep editing"
        }
    }
}

#[cfg(not(all(feature = "forms", feature = "overlays", feature = "feedback")))]
script_mod! {
    use mod.prelude.widgets.*
    use mod.widgets.*

    mod.web_pages.CreateProjectPage = View{ visible: false }
    mod.web_pages.CreateProjectModals = View{ visible: false }
}

#[cfg(all(feature = "forms", feature = "overlays", feature = "feedback"))]
#[derive(Clone, Debug, PartialEq)]
pub struct CommittedProject {
    pub name: String,
    pub owner_id: String,
    pub description: String,
    pub secret_len: usize,
    pub quota_gib: u32,
    pub permission: String,
    pub retention_days: u32,
}

#[cfg(all(feature = "forms", feature = "overlays", feature = "feedback"))]
impl Default for CommittedProject {
    fn default() -> Self {
        Self {
            name: String::new(),
            owner_id: String::new(),
            description: String::new(),
            secret_len: 0,
            quota_gib: 100,
            permission: "write".to_owned(),
            retention_days: 30,
        }
    }
}

#[cfg(all(feature = "forms", feature = "overlays", feature = "feedback"))]
pub struct CreateProjectBlockState {
    pub u9_removed: Rc<Cell<bool>>,
    pub hold_server: bool,
    pub fail_next_submit: bool,
    pub pending_ticket: Option<FormSubmitTicket>,
    pub last_combo_ticket: Option<ComboBoxQueryTicket>,
    pub commit_seq: usize,
    pub request_count: usize,
    pub echo_count: usize,
    pub ignored_stale: usize,
    pub toast_shown_count: usize,
    pub first_invalid: String,
    pub applying_programmatic: bool,
    pub committed: Option<CommittedProject>,
}

#[cfg(all(feature = "forms", feature = "overlays", feature = "feedback"))]
impl Default for CreateProjectBlockState {
    fn default() -> Self {
        Self {
            u9_removed: Rc::new(Cell::new(false)),
            hold_server: false,
            fail_next_submit: false,
            pending_ticket: None,
            last_combo_ticket: None,
            commit_seq: 0,
            request_count: 0,
            echo_count: 0,
            ignored_stale: 0,
            toast_shown_count: 0,
            first_invalid: "none".to_owned(),
            applying_programmatic: false,
            committed: None,
        }
    }
}

#[cfg(all(feature = "forms", feature = "overlays", feature = "feedback"))]
impl CreateProjectBlockState {
    pub fn directory_options(u9_removed: bool, query: &str) -> Vec<SelectOption> {
        let mut all = vec![
            SelectOption::new("u7", "Lee"),
            SelectOption::new("u12", "Morgan Chen"),
            SelectOption::new("u15", "Priya Nair"),
            SelectOption::disabled("u-bot", "Archived Service Bot"),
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

    pub fn init(&mut self, cx: &mut Cx, ui: &WidgetRef) {
        self.applying_programmatic = true;
        ui.kit_context_menu(cx, ids!(cp_ctx_menu)).set_entries(
            cx,
            vec![
                ContextMenuEntry::section_label("Project presets"),
                ContextMenuEntry::command(
                    "reset-defaults",
                    "Reset quota, permission & retention defaults",
                ),
            ],
        );

        let opts = Self::directory_options(false, "");
        let _ = ui.kit_combo_box(cx, ids!(cp_owner)).set_options(cx, opts);

        let form = ui.kit_form(cx, ids!(cp_form));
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
        let u9_flag = Rc::clone(&self.u9_removed);
        form.register_field(
            cx,
            "owner",
            ids!(cp_owner),
            Some(Rc::new(move |v, _| {
                let id = v.trim();
                if id.is_empty() {
                    return Some("Select a project owner.".to_owned());
                }
                let valid = Self::directory_options(u9_flag.get(), "")
                    .iter()
                    .any(|o| o.id == id && o.enabled);
                (!valid).then(|| format!("Selected owner `{id}` is no longer available."))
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
                    return Some("Enter a valid integer GiB between 10 and 500.".to_owned());
                };
                if !n.is_finite() || !(10.0..=500.0).contains(&n) {
                    Some("Quota must be between 10 and 500 GiB.".to_owned())
                } else {
                    None
                }
            })),
        );
        form.bind_error_label(cx, "quota", ids!(cp_quota_err));
        form.register_field(cx, "perm", ids!(cp_perm), None);
        form.register_field(cx, "retention", ids!(cp_retention), None);
        self.applying_programmatic = false;
        self.refresh_labels(cx, ui);
    }

    pub fn refresh_labels(&self, cx: &mut Cx, ui: &WidgetRef) {
        ui.widget(cx, ids!(cp_commit_badge))
            .set_text(cx, &format!("Committed#{}", self.commit_seq));
        ui.label(cx, ids!(cp_echo_label)).set_text(
            cx,
            &format!(
                "Requests: {} · Echoes: {}",
                self.request_count, self.echo_count
            ),
        );
        let summary = match &self.committed {
            None => "Committed#0 · No project committed yet (local mock).".to_owned(),
            Some(p) => {
                let sec_tag = if p.secret_len == 0 {
                    "none".to_owned()
                } else {
                    format!("[redacted {} chars]", p.secret_len)
                };
                format!(
                    "Committed#{} · {} · owner={} · quota={}GiB · perm={} · ret={}d · secret={sec_tag}",
                    self.commit_seq, p.name, p.owner_id, p.quota_gib, p.permission, p.retention_days
                )
            }
        };
        ui.label(cx, ids!(cp_summary_label)).set_text(cx, &summary);
        let owner_sel = ui
            .kit_combo_box(cx, ids!(cp_owner))
            .selected_id()
            .unwrap_or_else(|| "none".to_owned());
        ui.label(cx, ids!(cp_diag_label)).set_text(
            cx,
            &format!(
                "OwnerSelected: {owner_sel} · IgnoredStale: {} · FirstInvalid: {} · Toasts: {}",
                self.ignored_stale, self.first_invalid, self.toast_shown_count
            ),
        );
    }

    fn apply_defaults(&mut self, cx: &mut Cx, ui: &WidgetRef) {
        self.applying_programmatic = true;
        ui.kit_number_input(cx, ids!(cp_quota))
            .set_value(cx, Some(100.0));
        let _ = ui
            .kit_radio_group(cx, ids!(cp_perm))
            .set_selected_id(cx, "write");
        ui.kit_slider(cx, ids!(cp_retention)).set_value(cx, 30.0);
        ui.label(cx, ids!(cp_ret_label))
            .set_text(cx, "Log retention: 30 days");
        self.applying_programmatic = false;
        self.refresh_labels(cx, ui);
    }

    fn finalize_failure(&mut self, cx: &mut Cx, ui: &WidgetRef, ticket: &FormSubmitTicket) {
        let form = ui.kit_form(cx, ids!(cp_form));
        let _ = form.complete_submit_failure(cx, ticket, None, &[]);
        self.pending_ticket = None;
        ui.widget(cx, ids!(cp_progress)).set_visible(cx, false);
        ui.widget(cx, ids!(cp_server_alert)).set_visible(cx, true);
        self.refresh_labels(cx, ui);
    }

    fn finalize_success(&mut self, cx: &mut Cx, ui: &WidgetRef, ticket: &FormSubmitTicket) {
        let form = ui.kit_form(cx, ids!(cp_form));
        if form.complete_submit_success(cx, ticket).is_ok() {
            self.pending_ticket = None;
            let secret_chars = ui
                .kit_password_input(cx, ids!(cp_secret))
                .text()
                .chars()
                .count();
            let quota = ticket
                .values
                .get("quota")
                .and_then(|s| s.trim().parse::<f64>().ok())
                .unwrap_or(100.0) as u32;
            let ret = ui.kit_slider(cx, ids!(cp_retention)).value().round() as u32;
            let name = ticket.values.get("name").cloned().unwrap_or_default();
            let owner_id = ticket.values.get("owner").cloned().unwrap_or_default();
            let description = ticket.values.get("desc").cloned().unwrap_or_default();
            let permission = ui
                .kit_radio_group(cx, ids!(cp_perm))
                .selected_id()
                .unwrap_or_else(|| "write".to_owned());
            self.committed = Some(CommittedProject {
                name: name.clone(),
                owner_id,
                description,
                secret_len: secret_chars,
                quota_gib: quota,
                permission,
                retention_days: ret,
            });
            self.commit_seq += 1;
            self.first_invalid = "none".to_owned();
            ui.widget(cx, ids!(cp_server_alert)).set_visible(cx, false);
            let prog = ui.kit_progress(cx, ids!(cp_progress));
            prog.set_value(cx, 100.0);
            ui.widget(cx, ids!(cp_progress)).set_visible(cx, true);

            self.toast_shown_count += 1;
            let _ = ui.kit_toast(cx, ids!(cp_toaster)).show(
                cx,
                ToastSpec::new("cp-created", "Project created")
                    .with_tone(ToastTone::Success)
                    .with_description(format!("{name} committed (rev #{}).", self.commit_seq)),
            );
            self.refresh_labels(cx, ui);
        }
    }

    pub fn handle_actions(&mut self, cx: &mut Cx, ui: &WidgetRef, actions: &Actions) -> bool {
        if self.applying_programmatic {
            self.echo_count += 1;
            return false;
        }

        // ContextMenu & Preset button
        let ctx = ui.kit_context_menu(cx, ids!(cp_ctx_menu));
        if ui.button(cx, ids!(cp_preset_btn)).clicked(actions) {
            ctx.open(cx);
            return true;
        }
        if let Some((_, cmd)) = ctx.invoked(actions) {
            if cmd == "reset-defaults" {
                self.apply_defaults(cx, ui);
            }
            return true;
        }

        // Retention slider live preview & commit label
        let slider = ui.kit_slider(cx, ids!(cp_retention));
        if let Some(v) = slider
            .preview(actions)
            .or_else(|| slider.committed(actions))
        {
            ui.label(cx, ids!(cp_ret_label))
                .set_text(cx, &format!("Log retention: {} days", v.round() as u32));
            return true;
        }

        // Mock ComboBox async directory controls
        let owner_cb = ui.kit_combo_box(cx, ids!(cp_owner));
        if let Some(ticket) = owner_cb.queried(actions) {
            let opts = Self::directory_options(self.u9_removed.get(), &ticket.query_text);
            let _ = owner_cb.apply_async_results(cx, &ticket, opts);
            self.last_combo_ticket = Some(ticket);
            return true;
        }
        if let Some(ticket) = owner_cb.retry_requested(actions) {
            let opts = Self::directory_options(self.u9_removed.get(), &ticket.query_text);
            let _ = owner_cb.apply_async_results(cx, &ticket, opts);
            self.refresh_labels(cx, ui);
            return true;
        }
        if owner_cb.changed(actions).is_some() || owner_cb.cleared(actions).is_some() {
            self.refresh_labels(cx, ui);
            return true;
        }

        if ui.button(cx, ids!(cp_race_ba_btn)).clicked(actions) {
            let mut ticket_a = None;
            let mut ticket_b = None;
            let _ = cx.capture_actions(|cx| {
                ticket_a = owner_cb.query_by_user(cx, "Morgan");
                ticket_b = owner_cb.query_by_user(cx, "Lee");
            });
            if let Some(ref tb) = ticket_b {
                let opts_b = Self::directory_options(self.u9_removed.get(), "Lee");
                let _ = owner_cb.apply_async_results(cx, tb, opts_b);
            }
            if let Some(ref ta) = ticket_a {
                let opts_a = Self::directory_options(self.u9_removed.get(), "Morgan");
                if owner_cb.apply_async_results(cx, ta, opts_a).is_err() {
                    self.ignored_stale += 1;
                }
            }
            self.refresh_labels(cx, ui);
            return true;
        }
        if ui.button(cx, ids!(cp_empty_q_btn)).clicked(actions) {
            let mut ticket_opt = None;
            let _ = cx.capture_actions(|cx| {
                ticket_opt = owner_cb.query_by_user(cx, "zzz-no-match");
            });
            if let Some(t) = ticket_opt {
                let _ = owner_cb.apply_async_results(cx, &t, Vec::new());
            }
            self.refresh_labels(cx, ui);
            return true;
        }
        if ui.button(cx, ids!(cp_err_q_btn)).clicked(actions) {
            owner_cb.close(cx);
            let mut ticket_opt = None;
            let _ = cx.capture_actions(|cx| {
                ticket_opt = owner_cb.open(cx);
            });
            if let Some(t) = ticket_opt {
                let _ = owner_cb.apply_async_error(cx, &t, "Directory timeout (mock)", true);
                self.last_combo_ticket = Some(t);
            }
            self.refresh_labels(cx, ui);
            return true;
        }
        if let Some(rm) = ui.kit_switch(cx, ids!(cp_rm_u9_sw)).changed(actions) {
            self.u9_removed.set(rm);
            self.applying_programmatic = true;
            let prev = owner_cb.selected_id();
            let _ = owner_cb.set_options(cx, Self::directory_options(rm, ""));
            if !rm {
                if let Some(ref pid) = prev {
                    let _ = owner_cb.restore_selected_id(cx, pid, Some("Lee"));
                }
            }
            self.applying_programmatic = false;
            self.refresh_labels(cx, ui);
            return true;
        }
        if let Some(hold) = ui.kit_switch(cx, ids!(cp_hold_req_sw)).changed(actions) {
            self.hold_server = hold;
            return true;
        }
        if let Some(fail_next) = ui.kit_switch(cx, ids!(cp_fail_next_sw)).changed(actions) {
            self.fail_next_submit = fail_next;
            return true;
        }
        if ui.button(cx, ids!(cp_resolve_fail_btn)).clicked(actions) {
            if let Some(ticket) = self.pending_ticket.clone() {
                self.finalize_failure(cx, ui, &ticket);
            }
            return true;
        }
        if ui.button(cx, ids!(cp_resolve_ok_btn)).clicked(actions) {
            if let Some(ticket) = self.pending_ticket.clone() {
                self.finalize_success(cx, ui, &ticket);
            }
            return true;
        }

        // Alert retry action
        if ui
            .kit_alert(cx, ids!(cp_server_alert))
            .action_clicked(actions)
        {
            let _ = ui.kit_form(cx, ids!(cp_form)).try_submit(cx);
            return true;
        }

        // Form submission, validation failure & cancel
        let form = ui.kit_form(cx, ids!(cp_form));
        if let Some((first_id, _)) = form.validation_failed(actions) {
            self.first_invalid = first_id;
            self.refresh_labels(cx, ui);
            return true;
        }
        if let Some(ticket) = form.submitted(actions) {
            self.request_count += 1;
            self.first_invalid = "none".to_owned();
            ui.widget(cx, ids!(cp_server_alert)).set_visible(cx, false);
            let prog = ui.kit_progress(cx, ids!(cp_progress));
            prog.set_indeterminate(cx, true);
            ui.widget(cx, ids!(cp_progress)).set_visible(cx, true);
            if self.hold_server {
                self.pending_ticket = Some(ticket);
                self.refresh_labels(cx, ui);
            } else if self.fail_next_submit {
                self.fail_next_submit = false;
                self.applying_programmatic = true;
                ui.kit_switch(cx, ids!(cp_fail_next_sw))
                    .set_checked(cx, false);
                self.applying_programmatic = false;
                self.finalize_failure(cx, ui, &ticket);
            } else {
                self.finalize_success(cx, ui, &ticket);
            }
            return true;
        }
        if form.cancelled(actions).is_some() {
            self.pending_ticket = None;
            ui.widget(cx, ids!(cp_progress)).set_visible(cx, false);
            ui.widget(cx, ids!(cp_server_alert)).set_visible(cx, false);
            self.refresh_labels(cx, ui);
            return true;
        }

        // Edit Committed Project Modal (`cp_edit_dialog` + `cp_discard_dialog` mounted in `PortalUi`)
        if ui.button(cx, ids!(cp_edit_modal_btn)).clicked(actions) {
            self.applying_programmatic = true;
            let snap = self.committed.clone().unwrap_or(CommittedProject {
                name: "Acme AI".to_owned(),
                owner_id: "u9".to_owned(),
                ..CommittedProject::default()
            });
            ui.kit_field(cx, ids!(cp_edit_name))
                .input()
                .set_text_reset(cx, &snap.name);
            ui.kit_number_input(cx, ids!(cp_edit_quota))
                .set_value(cx, Some(snap.quota_gib as f64));
            let _ = ui
                .kit_radio_group(cx, ids!(cp_edit_perm))
                .set_selected_id(cx, &snap.permission);
            self.applying_programmatic = false;
            ui.kit_dialog(cx, ids!(cp_edit_dialog)).open(cx);
            return true;
        }
        if ui.button(cx, ids!(cp_edit_discard_btn)).clicked(actions) {
            ui.kit_dialog(cx, ids!(cp_discard_dialog)).open(cx);
            return true;
        }
        if ui
            .kit_dialog(cx, ids!(cp_discard_dialog))
            .confirmed(actions)
        {
            self.applying_programmatic = true;
            if let Some(ref snap) = self.committed {
                ui.kit_field(cx, ids!(cp_edit_name))
                    .input()
                    .set_text_reset(cx, &snap.name);
                ui.kit_number_input(cx, ids!(cp_edit_quota))
                    .set_value(cx, Some(snap.quota_gib as f64));
                let _ = ui
                    .kit_radio_group(cx, ids!(cp_edit_perm))
                    .set_selected_id(cx, &snap.permission);
            }
            self.applying_programmatic = false;
            ui.kit_dialog(cx, ids!(cp_edit_dialog)).close(cx);
            self.refresh_labels(cx, ui);
            return true;
        }
        if ui.kit_dialog(cx, ids!(cp_edit_dialog)).confirmed(actions) {
            let new_name = ui.kit_field(cx, ids!(cp_edit_name)).text();
            if !new_name.trim().is_empty() {
                let quota = ui
                    .kit_number_input(cx, ids!(cp_edit_quota))
                    .value()
                    .unwrap_or(100.0) as u32;
                let perm = ui
                    .kit_radio_group(cx, ids!(cp_edit_perm))
                    .selected_id()
                    .unwrap_or_else(|| "write".to_owned());
                let mut next = self.committed.clone().unwrap_or_default();
                next.name = new_name.trim().to_owned();
                next.quota_gib = quota;
                next.permission = perm;
                self.committed = Some(next);
                self.commit_seq += 1;
                self.refresh_labels(cx, ui);
            }
            return true;
        }
        false
    }
}
