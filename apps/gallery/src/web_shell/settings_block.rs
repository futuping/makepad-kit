//! Embedded `Workspace Settings` Block state, validation, snapshot rollback, and action handling.

use super::PortalState;
use makepad_kit::prelude::*;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct SettingsSnapshot {
    pub name: String,
    pub slug: String,
    pub region_id: String,
    pub channel_id: String,
    pub sec_alerts: bool,
    pub bill_alerts: bool,
    pub sso_ready: bool,
    pub backups: bool,
    pub two_fa: bool,
    pub rollout_id: String,
}

impl Default for SettingsSnapshot {
    fn default() -> Self {
        Self {
            name: "Acme Design".to_owned(),
            slug: "acme-design".to_owned(),
            region_id: "eu-legacy".to_owned(),
            channel_id: "stable".to_owned(),
            sec_alerts: true,
            bill_alerts: false,
            sso_ready: false,
            backups: true,
            two_fa: false,
            rollout_id: "immediate".to_owned(),
        }
    }
}

impl PortalState {
    pub(crate) fn init_settings_block(&mut self, cx: &mut Cx, ui: &WidgetRef) {
        let snap = self.committed.clone();
        self.apply_settings_snapshot_to_widgets(cx, ui, &snap);
        ui.kit_text_input(cx, ids!(blk_id_readonly))
            .set_text_reset(cx, "ws_01J9MAKEPADKIT");
        let note = self.last_settings_note.clone();
        self.sync_settings_status(cx, ui, &note);
    }

    pub(crate) fn apply_settings_snapshot_to_widgets(
        &mut self,
        cx: &mut Cx,
        ui: &WidgetRef,
        snap: &SettingsSnapshot,
    ) {
        self.applying_programmatic = true;
        let name_field = ui.kit_field(cx, ids!(blk_name_field));
        name_field.input().set_text_reset(cx, &snap.name);
        name_field.set_error(cx, "");

        let slug_field = ui.kit_field(cx, ids!(blk_slug_field));
        slug_field.input().set_text_reset(cx, &snap.slug);
        slug_field.set_error(cx, "");

        let _ = ui
            .kit_select(cx, ids!(blk_region_select))
            .restore_selected_id(cx, &snap.region_id);
        let _ = ui
            .kit_select(cx, ids!(blk_channel_select))
            .restore_selected_id(cx, &snap.channel_id);

        ui.kit_check_box(cx, ids!(blk_sec_alerts_cb))
            .set_checked(cx, snap.sec_alerts);
        ui.kit_check_box(cx, ids!(blk_bill_alerts_cb))
            .set_checked(cx, snap.bill_alerts);
        let parent_state = match (snap.sec_alerts, snap.bill_alerts) {
            (true, true) => CheckBoxState::Checked,
            (false, false) => CheckBoxState::Unchecked,
            _ => CheckBoxState::Mixed,
        };
        ui.kit_check_box(cx, ids!(blk_all_alerts_cb))
            .set_state(cx, parent_state);
        ui.kit_check_box(cx, ids!(blk_sso_ready_cb))
            .set_checked(cx, snap.sso_ready);
        ui.kit_switch(cx, ids!(blk_backups_sw))
            .set_checked(cx, snap.backups);
        ui.kit_switch(cx, ids!(blk_two_fa_sw))
            .set_checked(cx, snap.two_fa);
        let _ = ui
            .kit_select(cx, ids!(blk_dlg_rollout))
            .restore_selected_id(cx, &snap.rollout_id);
        self.applying_programmatic = false;
    }

    pub(crate) fn validate_settings(&self, cx: &mut Cx, ui: &WidgetRef) -> bool {
        let name_err = if self.draft.name.trim().is_empty() {
            "Workspace name is required."
        } else {
            ""
        };
        ui.kit_field(cx, ids!(blk_name_field))
            .set_error(cx, name_err);

        let slug = self.draft.slug.as_str();
        let slug_valid = slug.len() >= 3
            && !slug.starts_with('-')
            && !slug.ends_with('-')
            && slug
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-');
        let slug_err = if !slug_valid {
            "Use 3+ lowercase letters, digits or hyphens (no edge hyphens)."
        } else {
            ""
        };
        ui.kit_field(cx, ids!(blk_slug_field))
            .set_error(cx, slug_err);
        name_err.is_empty() && slug_err.is_empty()
    }

    pub(crate) fn sync_settings_status(&mut self, cx: &mut Cx, ui: &WidgetRef, note: &str) {
        self.last_settings_note = note.to_owned();
        let page = ui.widget(cx, ids!(page_settings));
        let dirty = self.draft != self.committed;
        let has_err = page.kit_field(cx, ids!(blk_name_field)).input().invalid()
            || page.kit_field(cx, ids!(blk_slug_field)).input().invalid();
        let (badge, sync_a11y) = if has_err {
            ("State: Fix validation errors", "Validation errors pending")
        } else if dirty {
            ("State: Unsaved changes", "Unsaved edits pending")
        } else {
            ("State: Saved", "Settings synced")
        };
        page.label(cx, ids!(blk_state_badge)).set_text(cx, badge);
        page.kit_icon(cx, ids!(blk_sync_icon))
            .set_a11y_name(cx, sync_a11y);
        page.label(cx, ids!(blk_status_note)).set_text(cx, note);
        page.label(cx, ids!(blk_echo_label))
            .set_text(cx, &format!("Echoes: {}", self.echo_count));
        let summary = format!(
            "Committed#{}: {} | {} | {} | {} | backups={} | 2fa={} | rollout={}",
            self.commit_seq,
            self.committed.name,
            self.committed.slug,
            self.committed.region_id,
            self.committed.channel_id,
            if self.committed.backups { "on" } else { "off" },
            if self.committed.two_fa { "on" } else { "off" },
            self.committed.rollout_id,
        );
        page.label(cx, ids!(blk_committed_summary))
            .set_text(cx, &summary);
    }

    pub(crate) fn handle_settings_block_actions(
        &mut self,
        cx: &mut Cx,
        ui: &WidgetRef,
        actions: &Actions,
    ) {
        if self.applying_programmatic {
            self.echo_count += 1;
            return;
        }

        let page = ui.widget(cx, ids!(page_settings));

        if page.button(cx, ids!(blk_copy_id_btn)).clicked(actions) {
            cx.copy_to_clipboard("ws_01J9MAKEPADKIT");
            self.sync_settings_status(cx, ui, "Copied workspace ID ws_01J9MAKEPADKIT.");
            self.record_event(cx, ui, "Copied Workspace ID");
            return;
        }

        let name_field = page.kit_field(cx, ids!(blk_name_field));
        if let Some(val) = name_field.changed(actions) {
            self.draft.name = val;
            let _ = self.validate_settings(cx, ui);
            self.sync_settings_status(cx, ui, "Updated workspace name draft.");
        }

        let slug_field = page.kit_field(cx, ids!(blk_slug_field));
        if let Some(val) = slug_field.changed(actions) {
            if !slug_field.input().is_composing() {
                let norm = val.trim_start().replace(' ', "-").to_ascii_lowercase();
                let _ = slug_field.input().sync_external_text(cx, &norm);
                self.draft.slug = norm;
            } else {
                self.draft.slug = val;
            }
            let _ = self.validate_settings(cx, ui);
            self.sync_settings_status(cx, ui, "Normalized workspace handle.");
        }

        if let Some(id) = page
            .kit_select(cx, ids!(blk_region_select))
            .changed(actions)
        {
            self.draft.region_id = id;
            self.sync_settings_status(cx, ui, "Updated target data region.");
        }
        if let Some(id) = page
            .kit_select(cx, ids!(blk_channel_select))
            .changed(actions)
        {
            self.draft.channel_id = id;
            self.sync_settings_status(cx, ui, "Updated release channel.");
        }

        if let Some(all_on) = page
            .kit_check_box(cx, ids!(blk_all_alerts_cb))
            .changed(actions)
        {
            self.draft.sec_alerts = all_on;
            self.draft.bill_alerts = all_on;
            page.kit_check_box(cx, ids!(blk_sec_alerts_cb))
                .set_checked(cx, all_on);
            page.kit_check_box(cx, ids!(blk_bill_alerts_cb))
                .set_checked(cx, all_on);
            self.sync_settings_status(cx, ui, "Updated all notification scopes.");
        }
        for (cid, is_sec) in [
            (ids!(blk_sec_alerts_cb), true),
            (ids!(blk_bill_alerts_cb), false),
        ] {
            if let Some(checked) = page.kit_check_box(cx, cid).changed(actions) {
                if is_sec {
                    self.draft.sec_alerts = checked;
                } else {
                    self.draft.bill_alerts = checked;
                }
                let parent = match (self.draft.sec_alerts, self.draft.bill_alerts) {
                    (true, true) => CheckBoxState::Checked,
                    (false, false) => CheckBoxState::Unchecked,
                    _ => CheckBoxState::Mixed,
                };
                page.kit_check_box(cx, ids!(blk_all_alerts_cb))
                    .set_state(cx, parent);
                self.sync_settings_status(cx, ui, "Updated notification scope.");
            }
        }

        if let Some(sso) = page
            .kit_check_box(cx, ids!(blk_sso_ready_cb))
            .changed(actions)
        {
            self.draft.sso_ready = sso;
            if !sso && self.draft.two_fa {
                self.draft.two_fa = false;
                page.kit_switch(cx, ids!(blk_two_fa_sw))
                    .set_checked(cx, false);
                self.sync_settings_status(cx, ui, "SSO unenrolled; hardware 2FA turned off.");
            } else {
                self.sync_settings_status(
                    cx,
                    ui,
                    if sso {
                        "SSO enrolled. Hardware 2FA can now be enabled."
                    } else {
                        "Enroll SSO & hardware key before enabling 2FA."
                    },
                );
            }
        }

        if let Some(backups) = page.kit_switch(cx, ids!(blk_backups_sw)).changed(actions) {
            self.draft.backups = backups;
            self.sync_settings_status(cx, ui, "Updated daily backup schedule.");
        }

        if let Some(want_2fa) = page.kit_switch(cx, ids!(blk_two_fa_sw)).changed(actions) {
            if want_2fa && !self.draft.sso_ready {
                page.kit_switch(cx, ids!(blk_two_fa_sw))
                    .set_checked(cx, false);
                self.sync_settings_status(
                    cx,
                    ui,
                    "Blocked: check 'Hardware key & SSO enrolled' before enabling 2FA.",
                );
            } else {
                self.draft.two_fa = want_2fa;
                page.kit_switch(cx, ids!(blk_two_fa_sw))
                    .set_checked(cx, want_2fa);
                self.sync_settings_status(cx, ui, "Updated hardware 2FA policy.");
            }
        }

        if page.button(cx, ids!(blk_cancel_btn)).clicked(actions) {
            if self.draft == self.committed {
                let snap = self.committed.clone();
                self.apply_settings_snapshot_to_widgets(cx, ui, &snap);
                self.sync_settings_status(cx, ui, "No unsaved edits to discard.");
            } else {
                ui.kit_dialog(cx, ids!(blk_discard_dialog)).open(cx);
            }
        }

        if page.button(cx, ids!(blk_save_btn)).clicked(actions) {
            if !self.validate_settings(cx, ui) {
                if page.kit_field(cx, ids!(blk_name_field)).input().invalid() {
                    page.kit_field(cx, ids!(blk_name_field)).input().focus(cx);
                } else {
                    page.kit_field(cx, ids!(blk_slug_field)).input().focus(cx);
                }
                self.sync_settings_status(cx, ui, "Fix validation errors before saving.");
            } else if self.draft == self.committed {
                self.sync_settings_status(cx, ui, "No changes to save.");
            } else {
                let staged = format!(
                    "Staged: {} ({}) · region={} · channel={} · 2fa={}",
                    self.draft.name,
                    self.draft.slug,
                    self.draft.region_id,
                    self.draft.channel_id,
                    if self.draft.two_fa { "on" } else { "off" }
                );
                ui.label(cx, ids!(blk_dlg_summary)).set_text(cx, &staged);
                let _ = ui
                    .kit_select(cx, ids!(blk_dlg_rollout))
                    .restore_selected_id(cx, &self.committed.rollout_id);
                ui.kit_dialog(cx, ids!(blk_save_dialog)).open(cx);
            }
        }

        if ui
            .kit_dialog(cx, ids!(blk_discard_dialog))
            .confirmed(actions)
        {
            let snap = self.committed.clone();
            self.draft = snap.clone();
            self.apply_settings_snapshot_to_widgets(cx, ui, &snap);
            self.sync_settings_status(cx, ui, "Reverted all edits to last committed snapshot.");
            self.record_event(cx, ui, "Discarded Settings edits");
        }

        if ui.kit_dialog(cx, ids!(blk_save_dialog)).confirmed(actions) {
            let rollout = ui
                .kit_select(cx, ids!(blk_dlg_rollout))
                .selected_id()
                .unwrap_or_else(|| "immediate".to_owned());
            self.draft.rollout_id = rollout;
            self.committed = self.draft.clone();
            self.commit_seq += 1;
            self.sync_settings_status(cx, ui, "Applied workspace settings update.");
            self.record_event(cx, ui, format!("Committed#{}", self.commit_seq));
        }
    }
}
