//! End-to-end Workspace Settings sample for v0.1 Batch E, depending only on `makepad-kit`.
//!
//! Exercises all 12 v0.1 resident components (`KitLabel*`, `KitIcon*`, `KitDivider*`,
//! `KitButton*`, `KitIconButton*`, `KitTextInput*`, `KitCheckBox`, `KitSwitch`,
//! `KitField`, `KitSelect*`, `KitTooltip`, `KitDialog`) plus per-window `KitHost`.
//! Strictly separates committed business state from editable draft state so every
//! cancellation or dismissal path leaves committed values untouched with zero echo actions.
pub use makepad_kit::makepad_widgets;
use makepad_kit::prelude::*;

kit_app_main!(App);

script_mod! {
    use mod.prelude.widgets.*
    use mod.widgets.*
    use mod.kit.*

    startup() do #(App::script_component(vm)){
        ui: Root{
            main_window := Window{
                window.title: "Workspace Settings · Makepad Kit"
                window.inner_size: vec2(860, 700)
                pass.clear_color: mod.kit.palette.surface
                body +: {
                    width: Fill
                    height: Fill
                    flow: Down
                    padding: Inset{top: 16 bottom: 16 left: 24 right: 24}
                    spacing: 12
                    show_bg: true
                    draw_bg.color: mod.kit.palette.surface

                    // Header: K-002 Icon (decorative & named), K-001 Label, K-011 Tooltip, K-005 IconButton
                    View{
                        width: Fill height: 36 flow: Right align: Align{y: 0.5} spacing: 10
                        KitIconLg{
                            draw_icon.svg: mod.kit.icons.settings
                        }
                        KitLabelTitle{
                            text: "Workspace Settings"
                        }
                        dirty_badge := KitLabelCaption{
                            text: "State: Saved"
                        }
                        View{width: Fill height: 1}
                        status_icon := KitIcon{
                            a11y_name: "Settings synced"
                            draw_icon.svg: mod.kit.icons.check
                        }
                        copy_tip := KitTooltip{
                            text: "Copy read-only workspace identifier"
                            placement: KitTooltipSide.Bottom
                            copy_id_btn := KitIconButtonOutline{
                                a11y_name: "Copy workspace ID"
                                draw_icon.svg: mod.kit.icons.copy
                            }
                        }
                        theme_tip := KitTooltip{
                            text: "Toggle Light and Dark palette without losing draft state"
                            placement: KitTooltipSide.Bottom
                            theme_btn := KitIconButtonOutline{
                                a11y_name: "Toggle theme"
                                draw_icon.svg: mod.kit.icons.info
                            }
                        }
                    }

                    // K-003 Divider (horizontal hairline)
                    KitDivider{}

                    // Section 1: General — K-009 Field (required + wrapping error), K-006 TextInput (read-only), disabled K-004 Button
                    View{
                        width: Fill height: Fit flow: Down spacing: 10
                        View{
                            width: Fill height: Fit flow: Right spacing: 16
                            name_field := KitField{
                                width: Fill
                                label: "Workspace name"
                                placeholder: "Acme Design"
                                text: "Acme Design"
                                required: true
                                description: "Visible across member invites and audit exports."
                            }
                            slug_field := KitField{
                                width: Fill
                                label: "Workspace handle"
                                placeholder: "acme-design"
                                text: "acme-design"
                                required: true
                                description: "Spaces normalize to hyphens while keeping cursor and undo."
                            }
                        }
                        View{
                            width: Fill height: 30 flow: Right align: Align{y: 0.5} spacing: 10
                            KitLabelMuted{text: "Workspace ID"}
                            workspace_id_input := KitTextInputSm{
                                width: 200
                                a11y_name: "Workspace ID"
                                text: "ws_01J9MAKEPADKIT"
                                is_read_only: true
                            }
                            KitDividerVertical{}
                            locked_policy_btn := KitButtonGhost{
                                height: 28
                                text: "Org billing locked"
                                enabled: false
                            }
                        }
                    }

                    // K-003 Divider (labelled section separator)
                    KitDivider{text: "Regional & Release"}

                    // Section 2: K-010 Select (default with grandfathered disabled ID + compact Sm with disabled option)
                    View{
                        width: Fill height: Fit flow: Right spacing: 16
                        View{
                            width: Fill height: Fit flow: Down spacing: 6
                            KitLabel{text: "Primary data region"}
                            region_select := KitSelect{
                                width: Fill
                                a11y_name: "Primary data region"
                                placeholder: "Choose region"
                                option_ids: ["eu-legacy", "us-east", "eu-central", "ap-tokyo"]
                                options: [
                                    "EU Legacy (Deprecated)",
                                    "US East (Virginia)",
                                    "EU Central (Frankfurt)",
                                    "AP Northeast (Tokyo)"
                                ]
                                disabled_ids: ["eu-legacy"]
                                selected_id: "eu-legacy"
                            }
                            KitLabelCaption{
                                width: Fill
                                text: "EU Legacy stays grandfathered until migrated; Cancel restores it."
                            }
                        }
                        View{
                            width: Fill height: Fit flow: Down spacing: 6
                            KitLabel{text: "Release channel"}
                            channel_select := KitSelectSm{
                                width: Fill
                                a11y_name: "Release channel"
                                placeholder: "Choose channel"
                                option_ids: ["stable", "beta", "nightly-fips"]
                                options: ["Stable", "Beta", "Nightly FIPS (Unsupported)"]
                                disabled_ids: ["nightly-fips"]
                                selected_id: "stable"
                            }
                            KitLabelCaption{
                                width: Fill
                                text: "Unsupported channels remain visible for clarity but cannot commit."
                            }
                        }
                    }

                    KitDivider{text: "Security & Notifications"}

                    // Section 3: K-007 CheckBox (tri-state + child scopes + prerequisite) & K-008 Switch (label_before + controlled gate)
                    View{
                        width: Fill height: Fit flow: Right spacing: 20
                        View{
                            width: Fill height: Fit flow: Down spacing: 10
                            all_alerts_cb := KitCheckBox{
                                text: "All notification scopes"
                                indeterminate: true
                            }
                            View{
                                width: Fill height: Fit flow: Right spacing: 16
                                padding: Inset{left: 18}
                                alert_security_cb := KitCheckBox{
                                    text: "Security advisories"
                                    checked: true
                                }
                                alert_billing_cb := KitCheckBox{
                                    text: "Billing threshold"
                                    checked: false
                                }
                            }
                            sso_cb := KitCheckBox{
                                text: "Hardware key & SSO enrolled"
                                checked: false
                            }
                        }
                        View{
                            width: Fill height: Fit flow: Down spacing: 10
                            backups_sw := KitSwitch{
                                width: Fill
                                text: "Automatic daily backups"
                                checked: true
                                label_before: true
                            }
                            two_fa_sw := KitSwitch{
                                width: Fill
                                text: "Enforce hardware 2FA"
                                checked: false
                                controlled: true
                                label_before: true
                            }
                            notice_label := KitLabelCaption{
                                width: Fill
                                text: "Ready. Enroll SSO & hardware key before enabling 2FA."
                            }
                        }
                    }

                    View{width: Fill height: Fill}

                    KitDivider{}

                    // Footer: committed business snapshot + echo counter + Cancel / Save actions
                    View{
                        width: Fill height: 38 flow: Right align: Align{y: 0.5} spacing: 10
                        committed_summary := KitLabelMuted{
                            width: Fill
                            max_lines: 1
                            text_overflow: TextOverflow.Ellipsis
                            text: "Committed#1: Acme Design | acme-design | eu-legacy | stable | alerts=sec | backups=on | 2fa=off | rollout=immediate"
                        }
                        KitDividerVertical{}
                        echo_label := KitLabelCaption{
                            text: "Echoes: 0"
                        }
                        cancel_btn := KitButtonOutline{
                            text: "Cancel"
                        }
                        save_btn := KitButton{
                            text: "Save changes"
                        }
                    }

                    // K-012 Dialog #1: Destructive discard confirmation
                    discard_dialog := KitDialog{
                        title: "Discard unsaved changes?"
                        description: "Your draft edits will be reverted to the last committed workspace settings."
                        destructive: true
                        confirm_text: "Discard changes"
                        cancel_text: "Keep editing"
                    }

                    // K-012 Dialog #2: Save confirmation with nested K-010 Select & disabled K-004 Button
                    confirm_save_dialog := KitDialog{
                        title: "Confirm settings update"
                        description: "Choose a rollout window to apply your validated workspace settings."
                        confirm_text: "Apply changes"
                        cancel_text: "Keep editing"
                        card +: {
                            body +: {
                                dlg_summary_label := KitLabelMuted{
                                    width: Fill
                                    text: ""
                                }
                                dlg_rollout_select := KitSelect{
                                    width: Fill
                                    a11y_name: "Rollout window"
                                    option_ids: ["immediate", "maintenance", "freeze-locked"]
                                    options: [
                                        "Immediate rollout",
                                        "Next maintenance window",
                                        "Holiday freeze (Locked)"
                                    ]
                                    disabled_ids: ["freeze-locked"]
                                    selected_id: "immediate"
                                }
                                dlg_locked_override_btn := KitButton{
                                    text: "Override freeze"
                                    enabled: false
                                }
                            }
                        }
                    }

                    // Single per-window overlay host
                    host := KitHost{}
                }
            }
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct EditableSettings {
    workspace_name: String,
    workspace_slug: String,
    region_id: String,
    channel_id: String,
    alert_security: bool,
    alert_billing: bool,
    sso_enrolled: bool,
    auto_backups: bool,
    enforce_2fa: bool,
}

impl Default for EditableSettings {
    fn default() -> Self {
        Self {
            workspace_name: "Acme Design".to_owned(),
            workspace_slug: "acme-design".to_owned(),
            region_id: "eu-legacy".to_owned(),
            channel_id: "stable".to_owned(),
            alert_security: true,
            alert_billing: false,
            sso_enrolled: false,
            auto_backups: true,
            enforce_2fa: false,
        }
    }
}

impl EditableSettings {
    fn alert_check_state(&self) -> CheckBoxState {
        match (self.alert_security, self.alert_billing) {
            (true, true) => CheckBoxState::Checked,
            (false, false) => CheckBoxState::Unchecked,
            _ => CheckBoxState::Mixed,
        }
    }

    fn alerts_token(&self) -> &'static str {
        match (self.alert_security, self.alert_billing) {
            (true, true) => "all",
            (true, false) => "sec",
            (false, true) => "bill",
            (false, false) => "none",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct CommittedSettings {
    values: EditableSettings,
    rollout_window: String,
    revision: usize,
}

impl Default for CommittedSettings {
    fn default() -> Self {
        Self {
            values: EditableSettings::default(),
            rollout_window: "immediate".to_owned(),
            revision: 1,
        }
    }
}

impl CommittedSettings {
    fn summary(&self) -> String {
        let v = &self.values;
        format!(
            "Committed#{}: {} | {} | {} | {} | alerts={} | backups={} | 2fa={} | rollout={}",
            self.revision,
            v.workspace_name,
            v.workspace_slug,
            v.region_id,
            v.channel_id,
            v.alerts_token(),
            if v.auto_backups { "on" } else { "off" },
            if v.enforce_2fa { "on" } else { "off" },
            self.rollout_window,
        )
    }
}

fn validate_workspace_name(raw: &str) -> Result<String, &'static str> {
    let trimmed = raw.trim();
    if trimmed.chars().count() < 2 {
        Err("Workspace name must contain at least 2 characters.")
    } else {
        Ok(trimmed.to_owned())
    }
}

fn normalize_slug_draft(raw: &str) -> String {
    raw.trim_start().replace(' ', "-").to_ascii_lowercase()
}

fn validate_workspace_slug(slug: &str) -> Result<(), &'static str> {
    let len = slug.len();
    let valid_chars = slug
        .bytes()
        .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-');
    if !(3..=32).contains(&len)
        || !valid_chars
        || slug.starts_with('-')
        || slug.ends_with('-')
        || slug.contains("--")
    {
        Err("Use 3-32 lowercase letters, numbers, or single hyphens (no leading/trailing hyphen).")
    } else {
        Ok(())
    }
}

#[derive(Script, ScriptHook)]
pub struct App {
    #[live]
    ui: WidgetRef,
    #[rust]
    seeded: bool,
    #[rust]
    committed: CommittedSettings,
    #[rust]
    draft: EditableSettings,
    #[rust]
    echo_count: usize,
    #[rust]
    notice: String,
}

impl App {
    fn ensure_seeded(&mut self) {
        if !self.seeded {
            self.seeded = true;
            self.committed = CommittedSettings::default();
            self.draft = self.committed.values.clone();
            self.notice = "Ready. Enroll SSO & hardware key before enabling 2FA.".to_owned();
        }
    }

    fn is_dirty(&self) -> bool {
        self.draft != self.committed.values
    }

    fn has_field_errors(&self, cx: &mut Cx) -> bool {
        !self.ui.kit_field(cx, ids!(name_field)).error().is_empty()
            || !self.ui.kit_field(cx, ids!(slug_field)).error().is_empty()
    }

    fn count_any_control_actions(&self, cx: &mut Cx, actions: &Actions) -> usize {
        let mut n = 0usize;
        if self
            .ui
            .kit_field(cx, ids!(name_field))
            .changed(actions)
            .is_some()
        {
            n += 1;
        }
        if self
            .ui
            .kit_field(cx, ids!(slug_field))
            .changed(actions)
            .is_some()
        {
            n += 1;
        }
        if self
            .ui
            .kit_select(cx, ids!(region_select))
            .changed(actions)
            .is_some()
        {
            n += 1;
        }
        if self
            .ui
            .kit_select(cx, ids!(channel_select))
            .changed(actions)
            .is_some()
        {
            n += 1;
        }
        for id in [
            ids!(all_alerts_cb),
            ids!(alert_security_cb),
            ids!(alert_billing_cb),
            ids!(sso_cb),
        ] {
            if self.ui.kit_check_box(cx, id).changed(actions).is_some() {
                n += 1;
            }
        }
        for id in [ids!(backups_sw), ids!(two_fa_sw)] {
            if self.ui.kit_switch(cx, id).changed(actions).is_some() {
                n += 1;
            }
        }
        n
    }

    /// Rolls every UI control back to `self.committed.values` while capturing actions
    /// to verify zero echo actions are emitted during programmatic rollback.
    fn rollback_draft_to_committed(&mut self, cx: &mut Cx) {
        self.draft = self.committed.values.clone();
        let snap = self.draft.clone();
        let rollback_actions = cx.capture_actions(|cx| {
            let name_f = self.ui.kit_field(cx, ids!(name_field));
            name_f.input().set_text_reset(cx, &snap.workspace_name);
            name_f.set_error(cx, "");

            let slug_f = self.ui.kit_field(cx, ids!(slug_field));
            slug_f.input().set_text_reset(cx, &snap.workspace_slug);
            slug_f.set_error(cx, "");

            assert!(
                self.ui
                    .kit_select(cx, ids!(region_select))
                    .restore_selected_id(cx, &snap.region_id),
                "restore_selected_id must restore committed region (including grandfathered disabled IDs)"
            );
            assert!(
                self.ui
                    .kit_select(cx, ids!(channel_select))
                    .restore_selected_id(cx, &snap.channel_id),
                "restore_selected_id must restore committed channel"
            );

            self.ui
                .kit_check_box(cx, ids!(all_alerts_cb))
                .set_state(cx, snap.alert_check_state());
            self.ui
                .kit_check_box(cx, ids!(alert_security_cb))
                .set_checked(cx, snap.alert_security);
            self.ui
                .kit_check_box(cx, ids!(alert_billing_cb))
                .set_checked(cx, snap.alert_billing);
            self.ui
                .kit_check_box(cx, ids!(sso_cb))
                .set_checked(cx, snap.sso_enrolled);

            self.ui
                .kit_switch(cx, ids!(backups_sw))
                .set_checked(cx, snap.auto_backups);
            self.ui
                .kit_switch(cx, ids!(two_fa_sw))
                .set_checked(cx, snap.enforce_2fa);
        });
        self.echo_count += self.count_any_control_actions(cx, &rollback_actions);
        self.notice = "Changes discarded. Committed settings remain untouched.".to_owned();
        self.refresh_chrome(cx);
    }

    fn validate_for_save(&mut self, cx: &mut Cx) -> bool {
        let name_field = self.ui.kit_field(cx, ids!(name_field));
        let slug_field = self.ui.kit_field(cx, ids!(slug_field));

        let mut first_invalid: Option<KitFieldRef> = None;

        match validate_workspace_name(&self.draft.workspace_name) {
            Ok(trimmed) => {
                self.draft.workspace_name = trimmed.clone();
                let _ = name_field.input().sync_external_text(cx, &trimmed);
                name_field.set_error(cx, "");
            }
            Err(err) => {
                name_field.set_error(cx, err);
                first_invalid = Some(name_field);
            }
        }

        match validate_workspace_slug(&self.draft.workspace_slug) {
            Ok(()) => slug_field.set_error(cx, ""),
            Err(err) => {
                slug_field.set_error(cx, err);
                if first_invalid.is_none() {
                    first_invalid = Some(slug_field);
                }
            }
        }

        if let Some(bad) = first_invalid {
            bad.focus(cx);
            self.notice = "Fix validation errors before saving.".to_owned();
            self.refresh_chrome(cx);
            return false;
        }
        true
    }

    fn refresh_chrome(&self, cx: &mut Cx) {
        let badge = if self.has_field_errors(cx) {
            "State: Validation error"
        } else if self.is_dirty() {
            "State: Unsaved changes"
        } else {
            "State: Saved"
        };
        self.ui.label(cx, ids!(dirty_badge)).set_text(cx, badge);

        let icon_name = if self.is_dirty() {
            "Unsaved draft edits"
        } else {
            "Settings synced"
        };
        self.ui
            .kit_icon(cx, ids!(status_icon))
            .set_a11y_name(cx, icon_name);

        self.ui
            .label(cx, ids!(notice_label))
            .set_text(cx, &self.notice);
        self.ui
            .label(cx, ids!(committed_summary))
            .set_text(cx, &self.committed.summary());
        self.ui
            .label(cx, ids!(echo_label))
            .set_text(cx, &format!("Echoes: {}", self.echo_count));
    }
}

impl MatchEvent for App {
    fn handle_startup(&mut self, cx: &mut Cx) {
        self.ensure_seeded();
        self.refresh_chrome(cx);
    }

    fn handle_actions(&mut self, cx: &mut Cx, actions: &Actions) {
        self.ensure_seeded();

        if self.ui.button(cx, ids!(theme_btn)).clicked(actions) {
            let next = if base_theme(cx) == BaseTheme::Light {
                BaseTheme::Dark
            } else {
                BaseTheme::Light
            };
            set_base_theme(cx, next);
            cx.request_style_reload();
            return;
        }

        if self.ui.button(cx, ids!(copy_id_btn)).clicked(actions) {
            cx.copy_to_clipboard("ws_01J9MAKEPADKIT");
            self.notice = "Copied workspace ID ws_01J9MAKEPADKIT.".to_owned();
            self.refresh_chrome(cx);
        }

        // 1. Workspace name field
        let name_field = self.ui.kit_field(cx, ids!(name_field));
        if let Some(val) = name_field.changed(actions) {
            self.draft.workspace_name = val;
            if !name_field.input().is_composing() {
                match validate_workspace_name(&self.draft.workspace_name) {
                    Ok(_) => name_field.set_error(cx, ""),
                    Err(err) => name_field.set_error(cx, err),
                }
            }
            self.refresh_chrome(cx);
        }

        // 2. Workspace slug field (selection & undo-preserving normalization)
        let slug_field = self.ui.kit_field(cx, ids!(slug_field));
        if let Some(val) = slug_field.changed(actions) {
            if slug_field.input().is_composing() {
                self.draft.workspace_slug = val;
            } else {
                let normalized = normalize_slug_draft(&val);
                let sync_actions = cx.capture_actions(|cx| {
                    let _ = slug_field.input().sync_external_text(cx, &normalized);
                });
                self.echo_count += self.count_any_control_actions(cx, &sync_actions);
                self.draft.workspace_slug = normalized;
                match validate_workspace_slug(&self.draft.workspace_slug) {
                    Ok(()) => slug_field.set_error(cx, ""),
                    Err(err) => slug_field.set_error(cx, err),
                }
            }
            self.refresh_chrome(cx);
        }

        // 3. Primary region & Release channel selects
        if let Some(region_id) = self.ui.kit_select(cx, ids!(region_select)).changed(actions) {
            self.draft.region_id = region_id;
            self.refresh_chrome(cx);
        }
        if let Some(channel_id) = self
            .ui
            .kit_select(cx, ids!(channel_select))
            .changed(actions)
        {
            self.draft.channel_id = channel_id;
            self.refresh_chrome(cx);
        }

        // 4. Tri-state notification checkboxes
        let all_cb = self.ui.kit_check_box(cx, ids!(all_alerts_cb));
        let sec_cb = self.ui.kit_check_box(cx, ids!(alert_security_cb));
        let bill_cb = self.ui.kit_check_box(cx, ids!(alert_billing_cb));
        if let Some(checked) = all_cb.changed(actions) {
            self.draft.alert_security = checked;
            self.draft.alert_billing = checked;
            let sync = cx.capture_actions(|cx| {
                sec_cb.set_checked(cx, checked);
                bill_cb.set_checked(cx, checked);
            });
            self.echo_count += self.count_any_control_actions(cx, &sync);
            self.refresh_chrome(cx);
        }
        let mut child_toggled = false;
        if let Some(sec) = sec_cb.changed(actions) {
            self.draft.alert_security = sec;
            child_toggled = true;
        }
        if let Some(bill) = bill_cb.changed(actions) {
            self.draft.alert_billing = bill;
            child_toggled = true;
        }
        if child_toggled {
            let parent_state = self.draft.alert_check_state();
            let sync = cx.capture_actions(|cx| {
                all_cb.set_state(cx, parent_state);
            });
            self.echo_count += self.count_any_control_actions(cx, &sync);
            self.refresh_chrome(cx);
        }

        // 5. SSO enrollment checkbox & controlled 2FA switch + backups switch
        if let Some(enrolled) = self.ui.kit_check_box(cx, ids!(sso_cb)).changed(actions) {
            self.draft.sso_enrolled = enrolled;
            if !enrolled && self.draft.enforce_2fa {
                self.draft.enforce_2fa = false;
                let sync = cx.capture_actions(|cx| {
                    self.ui
                        .kit_switch(cx, ids!(two_fa_sw))
                        .set_checked(cx, false);
                });
                self.echo_count += self.count_any_control_actions(cx, &sync);
                self.notice =
                    "Hardware 2FA turned off because SSO enrollment was unchecked.".to_owned();
            } else if enrolled {
                self.notice = "SSO enrolled. Hardware 2FA can now be enabled.".to_owned();
            }
            self.refresh_chrome(cx);
        }

        if let Some(backups) = self.ui.kit_switch(cx, ids!(backups_sw)).changed(actions) {
            self.draft.auto_backups = backups;
            self.refresh_chrome(cx);
        }

        if let Some(requested) = self.ui.kit_switch(cx, ids!(two_fa_sw)).changed(actions) {
            if requested && !self.draft.sso_enrolled {
                // Controlled rejection: switch remains Off with zero mutation or echo!
                self.notice =
                    "Rejected: enroll Hardware key & SSO before enabling hardware 2FA.".to_owned();
            } else {
                self.draft.enforce_2fa = requested;
                let sync = cx.capture_actions(|cx| {
                    self.ui
                        .kit_switch(cx, ids!(two_fa_sw))
                        .set_checked(cx, requested);
                });
                self.echo_count += self.count_any_control_actions(cx, &sync);
                self.notice = if requested {
                    "Hardware 2FA staged in draft (not yet saved).".to_owned()
                } else {
                    "Hardware 2FA disabled in draft (not yet saved).".to_owned()
                };
            }
            self.refresh_chrome(cx);
        }

        // 6. Cancel button -> opens destructive discard confirmation dialog if dirty
        if self.ui.button(cx, ids!(cancel_btn)).clicked(actions) {
            if self.is_dirty() || self.has_field_errors(cx) {
                self.ui.kit_dialog(cx, ids!(discard_dialog)).open(cx);
            } else {
                self.notice = "No unsaved changes to cancel.".to_owned();
                self.refresh_chrome(cx);
            }
        }

        // 7. Save changes button -> validates draft, then opens confirm dialog
        if self.ui.button(cx, ids!(save_btn)).clicked(actions) {
            if !self.validate_for_save(cx) {
                return;
            }
            if !self.is_dirty() {
                self.notice = "No changes to save.".to_owned();
                self.refresh_chrome(cx);
                return;
            }
            let sync = cx.capture_actions(|cx| {
                let _ = self
                    .ui
                    .kit_select(cx, ids!(dlg_rollout_select))
                    .restore_selected_id(cx, &self.committed.rollout_window);
            });
            self.echo_count += self.count_any_control_actions(cx, &sync);
            let preview = format!(
                "Staged: {} ({}) · region={} · channel={} · alerts={} · backups={} · 2fa={}",
                self.draft.workspace_name,
                self.draft.workspace_slug,
                self.draft.region_id,
                self.draft.channel_id,
                self.draft.alerts_token(),
                if self.draft.auto_backups { "on" } else { "off" },
                if self.draft.enforce_2fa { "on" } else { "off" },
            );
            self.ui
                .label(cx, ids!(dlg_summary_label))
                .set_text(cx, &preview);
            self.ui.kit_dialog(cx, ids!(confirm_save_dialog)).open(cx);
        }

        // 8. Discard dialog outcomes (`取消不改业务值`)
        let discard_dlg = self.ui.kit_dialog(cx, ids!(discard_dialog));
        if discard_dlg.confirmed(actions) {
            self.rollback_draft_to_committed(cx);
        } else if discard_dlg.cancelled(actions) || discard_dlg.dismissed(actions) {
            self.notice = "Kept draft edits; committed settings unchanged.".to_owned();
            self.refresh_chrome(cx);
        }

        // 9. Confirm save dialog outcomes (`取消不改业务值`)
        let save_dlg = self.ui.kit_dialog(cx, ids!(confirm_save_dialog));
        if save_dlg.confirmed(actions) {
            let rollout = self
                .ui
                .kit_select(cx, ids!(dlg_rollout_select))
                .selected_id()
                .unwrap_or_else(|| "immediate".to_owned());
            self.committed.values = self.draft.clone();
            self.committed.rollout_window = rollout;
            self.committed.revision += 1;
            self.notice = format!("Saved revision #{}.", self.committed.revision);
            self.refresh_chrome(cx);
        } else if save_dlg.cancelled(actions) || save_dlg.dismissed(actions) {
            self.notice = "Save cancelled; committed settings unchanged.".to_owned();
            self.refresh_chrome(cx);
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
        self.ui.handle_event(cx, event, &mut Scope::empty());
        self.match_event(cx, event);
        if matches!(event, Event::LiveEdit) {
            self.refresh_chrome(cx);
        }
    }
}
