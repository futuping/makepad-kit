//! Interactive demo state initialization and action handlers for resident core,
//! `forms`, `overlays`, and `feedback` component pages.

use super::{catalog::PageId, PortalState};
use makepad_kit::prelude::*;

impl PortalState {
    #[cfg(feature = "forms")]
    pub(crate) fn init_forms_group(&mut self, cx: &mut Cx, ui: &WidgetRef) {
        self.applying_cb_programmatic = true;
        let cb_hero = ui.kit_combo_box(cx, ids!(cb_hero));
        let _ = cb_hero.set_options(
            cx,
            vec![
                SelectOption::new("u7", "Lee"),
                SelectOption::new("u9", "Lee"),
                SelectOption::disabled("u-legacy", "Legacy Owner (Disabled)"),
                SelectOption::new("u12", "Morgan Chen"),
                SelectOption::new("u15", "Priya Nair"),
            ],
        );
        let _ = cb_hero.set_selected_id(cx, "u7");
        let cb_async = ui.kit_combo_box(cx, ids!(cb_async));
        let _ = cb_async.set_options(cx, Self::sample_async_combo_members(""));
        self.applying_cb_programmatic = false;
        self.form_hero_commits = 1;
        self.init_forms_demo(cx, ui);
    }

    #[cfg(feature = "overlays")]
    pub(crate) fn init_overlays_group(&mut self, cx: &mut Cx, ui: &WidgetRef) {
        self.pop_trigger_mounted = true;
        let entries = Self::sample_portal_context_entries();
        ui.kit_context_menu(cx, ids!(ctx_hero))
            .set_entries(cx, entries.clone());
        ui.kit_context_menu(cx, ids!(ctx_row_a))
            .set_entries(cx, entries.clone());
        ui.kit_context_menu(cx, ids!(ctx_row_b))
            .set_entries(cx, entries);
    }

    #[cfg(feature = "feedback")]
    pub(crate) fn init_feedback_group(&mut self, cx: &mut Cx, ui: &WidgetRef) {
        let filter_w = ui.widget(cx, ids!(empty_filter_input));
        ui.kit_empty_state(cx, ids!(empty_hero))
            .set_focus_return_target(&filter_w);
    }

    pub(crate) fn handle_resident_page_actions(
        &mut self,
        cx: &mut Cx,
        ui: &WidgetRef,
        page: PageId,
        actions: &Actions,
    ) -> bool {
        match page {
            PageId::Introduction => {
                let container = ui.widget(cx, ids!(page_intro));
                if container
                    .button(cx, ids!(intro_try_components))
                    .clicked(actions)
                {
                    self.navigate_to(cx, ui, PageId::Button);
                    return true;
                }
                if container
                    .button(cx, ids!(intro_try_settings))
                    .clicked(actions)
                {
                    self.navigate_to(cx, ui, PageId::WorkspaceSettings);
                    return true;
                }
                false
            }
            PageId::Button => {
                let container = ui.widget(cx, ids!(page_button));
                for (btn_id, name) in [
                    (ids!(btn_hero_outline), "Button (Outline)"),
                    (ids!(btn_hero_icon), "Submit Icon"),
                    (ids!(btn_default), "Default"),
                    (ids!(btn_secondary), "Secondary"),
                    (ids!(btn_outline), "Outline"),
                    (ids!(btn_ghost), "Ghost"),
                    (ids!(btn_destructive), "Destructive"),
                    (ids!(btn_link), "Link"),
                    (ids!(btn_xs), "Extra Small"),
                    (ids!(btn_sm), "Small"),
                    (ids!(btn_md), "Default (32px)"),
                    (ids!(btn_lg), "Large"),
                ] {
                    if container.button(cx, btn_id).clicked(actions) {
                        self.record_event(cx, ui, format!("Clicked {name}"));
                        return true;
                    }
                }
                false
            }
            PageId::IconButton => {
                let container = ui.widget(cx, ids!(page_icon_button));
                for (btn_id, name) in [
                    (ids!(ib_default), "IconButton Default"),
                    (ids!(ib_secondary), "IconButton Secondary"),
                    (ids!(ib_outline), "IconButton Outline"),
                    (ids!(ib_ghost), "IconButton Ghost"),
                    (ids!(ib_destructive), "IconButton Destructive"),
                    (ids!(ib_xs), "IconButton 24px"),
                    (ids!(ib_sm), "IconButton 28px"),
                    (ids!(ib_md), "IconButton 32px"),
                    (ids!(ib_lg), "IconButton 36px"),
                    (ids!(ib_tipped), "Search IconButton"),
                ] {
                    if container.button(cx, btn_id).clicked(actions) {
                        self.record_event(cx, ui, format!("Clicked {name}"));
                        return true;
                    }
                }
                false
            }
            PageId::Tooltip => {
                let container = ui.widget(cx, ids!(page_tooltip));
                for (btn_id, name) in [
                    (ids!(tip_top_btn), "Tooltip Top"),
                    (ids!(tip_bottom_btn), "Tooltip Bottom"),
                    (ids!(tip_right_btn), "Tooltip Right"),
                ] {
                    if container.button(cx, btn_id).clicked(actions) {
                        self.record_event(cx, ui, format!("Clicked {name}"));
                        return true;
                    }
                }
                false
            }
            PageId::Dialog => {
                let container = ui.widget(cx, ids!(page_dialog));
                if container.button(cx, ids!(dlg_open_btn)).clicked(actions) {
                    ui.kit_dialog(cx, ids!(rollout_dialog)).open(cx);
                    self.record_event(cx, ui, "Opened Rollout Dialog");
                    return true;
                }
                if container.button(cx, ids!(dlg_danger_btn)).clicked(actions) {
                    ui.kit_dialog(cx, ids!(danger_dialog)).open(cx);
                    self.record_event(cx, ui, "Opened Destructive Dialog");
                    return true;
                }
                if ui.kit_dialog(cx, ids!(rollout_dialog)).confirmed(actions) {
                    self.record_event(cx, ui, "Confirmed Rollout");
                    return true;
                }
                if ui.kit_dialog(cx, ids!(danger_dialog)).confirmed(actions) {
                    self.record_event(cx, ui, "Confirmed Delete");
                    return true;
                }
                false
            }
            PageId::Select => {
                let container = ui.widget(cx, ids!(page_select));
                if container.button(cx, ids!(sel_reorder_btn)).clicked(actions) {
                    self.select_reversed = !self.select_reversed;
                    let mut opts = vec![
                        SelectOption::new("us-east", "US East (Virginia)"),
                        SelectOption::disabled("gov-restricted", "GovCloud (Unsupported)"),
                        SelectOption::new("eu-central", "EU Central (Frankfurt)"),
                        SelectOption::new("ap-tokyo", "AP Northeast (Tokyo)"),
                    ];
                    if self.select_reversed {
                        opts.reverse();
                    }
                    container
                        .kit_select(cx, ids!(sel_default))
                        .set_options(cx, opts);
                    self.record_event(cx, ui, "Reordered Select options (ID preserved)");
                    return true;
                }
                if let Some(id) = container.kit_select(cx, ids!(sel_default)).changed(actions) {
                    self.record_event(cx, ui, format!("Selected {id}"));
                    return true;
                }
                false
            }
            PageId::Field => {
                let container = ui.widget(cx, ids!(page_field));
                let fld_req = container.kit_field(cx, ids!(fld_required));
                if let Some(val) = fld_req.changed(actions) {
                    if !fld_req.input().is_composing() {
                        let norm = val.trim_start().replace(' ', "-").to_ascii_lowercase();
                        let _ = fld_req.input().sync_external_text(cx, &norm);
                        let err = if !norm.is_empty() && norm.len() < 3 {
                            "Enter at least 3 characters."
                        } else {
                            ""
                        };
                        fld_req.set_error(cx, err);
                        self.record_event(cx, ui, format!("Slug -> {norm}"));
                    }
                    return true;
                }
                false
            }
            _ => false,
        }
    }

    #[cfg(feature = "overlays")]
    pub(crate) fn sample_portal_context_entries() -> Vec<ContextMenuEntry> {
        vec![
            ContextMenuEntry::section_label("Project actions"),
            ContextMenuEntry::command("inspect", "Inspect quota").with_shortcut("⌘I"),
            ContextMenuEntry::command("duplicate", "Duplicate target").with_shortcut("⌘D"),
            ContextMenuEntry::command("archive-locked", "Archive (Locked)").disabled(),
            ContextMenuEntry::separator(),
            ContextMenuEntry::submenu(
                "share",
                "Share with team",
                vec![
                    ContextMenuEntry::command("copy-link", "Copy invite link"),
                    ContextMenuEntry::separator(),
                    ContextMenuEntry::command("scim-locked", "SCIM sync (Enterprise)").disabled(),
                    ContextMenuEntry::submenu(
                        "export",
                        "Export snapshot",
                        vec![
                            ContextMenuEntry::command("export-json", "Export JSON"),
                            ContextMenuEntry::command("export-csv", "Export CSV"),
                        ],
                    ),
                ],
            ),
            ContextMenuEntry::separator(),
            ContextMenuEntry::command("delete", "Delete project").destructive(),
        ]
    }

    #[cfg(feature = "overlays")]
    pub(crate) fn handle_overlays_page_actions(
        &mut self,
        cx: &mut Cx,
        ui: &WidgetRef,
        actions: &Actions,
    ) -> bool {
        let pop_page = ui.widget(cx, ids!(page_popover));
        let pop_hero = pop_page.kit_popover(cx, ids!(pop_hero));
        if pop_page.button(cx, ids!(pop_apply_btn)).clicked(actions) {
            let w = pop_page.kit_field(cx, ids!(pop_w_field)).text();
            let mw = pop_page.kit_field(cx, ids!(pop_maxw_field)).text();
            pop_hero.close(cx);
            pop_page.label(cx, ids!(pop_hero_status)).set_text(
                cx,
                &format!("popover/default · Width: {w} · Max: {mw} · LastClose: Apply"),
            );
            self.record_event(cx, ui, format!("Applied Popover ({w})"));
            return true;
        }
        if let Some(reason) = pop_hero.closed(actions) {
            let w = pop_page.kit_field(cx, ids!(pop_w_field)).text();
            let mw = pop_page.kit_field(cx, ids!(pop_maxw_field)).text();
            pop_page.label(cx, ids!(pop_hero_status)).set_text(
                cx,
                &format!("popover/default · Width: {w} · Max: {mw} · LastClose: {reason:?}"),
            );
            self.record_event(cx, ui, format!("Popover closed ({reason:?})"));
            return true;
        }
        if pop_page.button(cx, ids!(pop_trap_btn)).clicked(actions) {
            self.pop_trap_clicks += 1;
            pop_page
                .button(cx, ids!(pop_trap_btn))
                .set_text(cx, &format!("Background trap ({})", self.pop_trap_clicks));
            self.record_event(cx, ui, format!("Trap click #{}", self.pop_trap_clicks));
            return true;
        }

        if pop_page
            .button(cx, ids!(pop_scroll_jump_btn))
            .clicked(actions)
        {
            pop_page
                .view(cx, ids!(pop_scroll_demo))
                .set_scroll_pos(cx, dvec2(0.0, 160.0));
            pop_page
                .label(cx, ids!(pop_scroll_status))
                .set_text(cx, "Scrolled +160px");
            return true;
        }
        if pop_page
            .button(cx, ids!(pop_scroll_reset_btn))
            .clicked(actions)
        {
            pop_page
                .view(cx, ids!(pop_scroll_demo))
                .set_scroll_pos(cx, dvec2(0.0, 0.0));
            pop_page
                .label(cx, ids!(pop_scroll_status))
                .set_text(cx, "Scroll reset to 0px");
            return true;
        }
        for (cid, label) in [
            (ids!(pop_corner_tl), "Top-Left"),
            (ids!(pop_corner_tr), "Top-Right"),
        ] {
            if let Some(reason) = pop_page.kit_popover(cx, cid).closed(actions) {
                pop_page
                    .label(cx, ids!(pop_scroll_status))
                    .set_text(cx, &format!("{label} closed: {reason:?}"));
                return true;
            }
        }

        if pop_page
            .button(cx, ids!(pop_ephemeral_delete_btn))
            .clicked(actions)
        {
            self.pop_trigger_mounted = false;
            pop_page
                .view(cx, ids!(pop_unmount_wrap))
                .set_visible(cx, false);
            pop_page
                .button(cx, ids!(pop_toggle_mount_btn))
                .set_text(cx, "Remount trigger");
            return true;
        }
        if pop_page
            .button(cx, ids!(pop_toggle_mount_btn))
            .clicked(actions)
        {
            self.pop_trigger_mounted = !self.pop_trigger_mounted;
            pop_page
                .view(cx, ids!(pop_unmount_wrap))
                .set_visible(cx, self.pop_trigger_mounted);
            pop_page.button(cx, ids!(pop_toggle_mount_btn)).set_text(
                cx,
                if self.pop_trigger_mounted {
                    "Unmount trigger"
                } else {
                    "Remount trigger"
                },
            );
            pop_page.label(cx, ids!(pop_unmount_status)).set_text(
                cx,
                if self.pop_trigger_mounted {
                    "popover/anchor-unmount · Trigger: Mounted"
                } else {
                    "popover/anchor-unmount · Trigger: Unmounted"
                },
            );
            return true;
        }
        if let Some(reason) = pop_page
            .kit_popover(cx, ids!(pop_ephemeral))
            .closed(actions)
        {
            pop_page
                .label(cx, ids!(pop_unmount_status))
                .set_text(cx, &format!("popover/anchor-unmount · Closed: {reason:?}"));
            self.record_event(cx, ui, format!("Ephemeral Popover -> {reason:?}"));
            return true;
        }

        let ctx_page = ui.widget(cx, ids!(page_context_menu));
        let ctx_hero = ctx_page.kit_context_menu(cx, ids!(ctx_hero));
        if ctx_page
            .button(cx, ids!(ctx_hero_open_btn))
            .clicked(actions)
        {
            ctx_hero.open(cx);
            self.record_event(cx, ui, "Opened ContextMenu");
            return true;
        }
        if let Some((target_id, command_id)) = ctx_hero.invoked(actions) {
            self.ctx_hero_invocations += 1;
            ctx_page.label(cx, ids!(ctx_hero_status)).set_text(
                cx,
                &format!(
                    "context-menu/default · Invocations: {} · Last: {target_id}:{command_id}",
                    self.ctx_hero_invocations
                ),
            );
            self.record_event(cx, ui, format!("ContextMenu {target_id} -> {command_id}"));
            return true;
        }
        if let Some((target_id, reason)) = ctx_hero.dismissed(actions) {
            ctx_page.label(cx, ids!(ctx_hero_status)).set_text(
                cx,
                &format!(
                    "context-menu/default · Invocations: {} · Dismissed({target_id}, {reason:?})",
                    self.ctx_hero_invocations
                ),
            );
            return true;
        }

        let ctx_a = ctx_page.kit_context_menu(cx, ids!(ctx_row_a));
        let ctx_b = ctx_page.kit_context_menu(cx, ids!(ctx_row_b));
        if ctx_page.button(cx, ids!(ctx_open_a_btn)).clicked(actions) {
            ctx_a.open(cx);
            return true;
        }
        if ctx_page.button(cx, ids!(ctx_open_b_btn)).clicked(actions) {
            ctx_b.open(cx);
            return true;
        }
        for ctx_ref in [&ctx_a, &ctx_b] {
            if let Some(tid) = ctx_ref.opened(actions) {
                ctx_page
                    .label(cx, ids!(ctx_rows_status))
                    .set_text(cx, &format!("Opened target: {tid:?}"));
                return true;
            }
            if let Some((tid, cmd)) = ctx_ref.invoked(actions) {
                ctx_page
                    .label(cx, ids!(ctx_rows_status))
                    .set_text(cx, &format!("Target: {tid} · Command: {cmd}"));
                self.record_event(cx, ui, format!("{tid} -> {cmd}"));
                return true;
            }
        }
        false
    }

    #[cfg(feature = "feedback")]
    pub(crate) fn handle_feedback_page_actions(
        &mut self,
        cx: &mut Cx,
        ui: &WidgetRef,
        actions: &Actions,
    ) -> bool {
        let alert_ok = ui.kit_alert(cx, ids!(alert_hero_success));
        let alert_err = ui.kit_alert(cx, ids!(alert_hero_err));
        if ui.button(cx, ids!(alert_restore_btn)).clicked(actions) {
            ui.widget(cx, ids!(alert_hero_success))
                .set_visible(cx, true);
            ui.label(cx, ids!(alert_hero_status)).set_text(
                cx,
                &format!(
                    "alert/default · Restored · Actions: {}",
                    self.alert_hero_actions
                ),
            );
            return true;
        }
        if alert_ok.action_clicked(actions) || alert_err.action_clicked(actions) {
            self.alert_hero_actions += 1;
            ui.label(cx, ids!(alert_hero_status)).set_text(
                cx,
                &format!(
                    "alert/default · Role::Status vs Role::Alert · Actions: {}",
                    self.alert_hero_actions
                ),
            );
            self.record_event(cx, ui, format!("Alert action #{}", self.alert_hero_actions));
            return true;
        }
        if alert_ok.dismissed(actions) {
            ui.label(cx, ids!(alert_hero_status)).set_text(
                cx,
                &format!(
                    "alert/default · Dismissed success alert · Actions: {}",
                    self.alert_hero_actions
                ),
            );
            self.record_event(cx, ui, "Dismissed Alert");
            return true;
        }

        let alert_narrow = ui.kit_alert(cx, ids!(alert_narrow));
        if let Some(scale_200) = ui.kit_switch(cx, ids!(alert_200_sw)).changed(actions) {
            let scale = if scale_200 { 2.0 } else { 1.0 };
            alert_narrow.set_font_scale(cx, scale);
            ui.label(cx, ids!(alert_narrow_status)).set_text(
                cx,
                &format!(
                    "alert/narrow-action · Wrapped: true · Scale: {}%",
                    (scale * 100.0) as u32
                ),
            );
            self.record_event(
                cx,
                ui,
                format!("Alert font scale -> {}%", (scale * 100.0) as u32),
            );
            return true;
        }
        if ui.button(cx, ids!(alert_narrow_reset_btn)).clicked(actions) {
            ui.widget(cx, ids!(alert_narrow)).set_visible(cx, true);
            return true;
        }
        if alert_narrow.action_clicked(actions) {
            self.record_event(cx, ui, "Clicked wrapped narrow Alert action");
            return true;
        }

        let badge_btn = ui.kit_badge(cx, ids!(badge_interactive_btn));
        if badge_btn.clicked(actions) {
            self.badge_btn_clicks += 1;
            ui.label(cx, ids!(badge_hero_status)).set_text(
                cx,
                &format!(
                    "badge/default · Static badges skip Tab; KitBadgeButton clicks: {}",
                    self.badge_btn_clicks
                ),
            );
            self.record_event(
                cx,
                ui,
                format!("BadgeButton click #{}", self.badge_btn_clicks),
            );
            return true;
        }
        let badge_count = ui.kit_badge(cx, ids!(badge_count));
        let mut badge_changed = false;
        if ui.button(cx, ids!(badge_set_0_btn)).clicked(actions) {
            badge_count.set_count(cx, 0);
            badge_changed = true;
        }
        if ui.button(cx, ids!(badge_set_99_btn)).clicked(actions) {
            badge_count.set_count(cx, 99);
            badge_changed = true;
        }
        if ui.button(cx, ids!(badge_set_100_btn)).clicked(actions) {
            badge_count.set_count(cx, 100);
            badge_changed = true;
        }
        if let Some(hide_zero) = ui.kit_switch(cx, ids!(badge_hide_zero_sw)).changed(actions) {
            badge_count.set_zero_policy(
                cx,
                if hide_zero {
                    BadgeZeroPolicy::HideZero
                } else {
                    BadgeZeroPolicy::ShowZero
                },
            );
            badge_changed = true;
        }
        if badge_changed {
            if let Some(d) = badge_count.display() {
                ui.label(cx, ids!(badge_overflow_status)).set_text(
                    cx,
                    &format!(
                        "badge/overflow · Visible: {} · Visual: {:?} · Accessible: {:?}",
                        d.visible, d.visual_text, d.a11y_label
                    ),
                );
            }
            return true;
        }

        let prog_hero = ui.kit_progress(cx, ids!(prog_hero));
        if ui.button(cx, ids!(prog_indet_btn)).clicked(actions) {
            prog_hero.set_indeterminate(cx, true);
            ui.label(cx, ids!(prog_hero_status)).set_text(
                cx,
                "progress/default · Mode: Indeterminate · Complete: false",
            );
            self.record_event(cx, ui, "Progress -> Indeterminate");
            return true;
        }
        if ui.button(cx, ids!(prog_40_btn)).clicked(actions) {
            prog_hero.set_value(cx, 40.0);
            ui.label(cx, ids!(prog_hero_status)).set_text(
                cx,
                "progress/default · Mode: Determinate(40%) · Complete: false",
            );
            self.record_event(cx, ui, "Progress -> 40%");
            return true;
        }
        if ui.button(cx, ids!(prog_100_btn)).clicked(actions) {
            prog_hero.set_value(cx, 100.0);
            ui.label(cx, ids!(prog_hero_status)).set_text(
                cx,
                "progress/default · Mode: Determinate(100%) · Complete: true",
            );
            self.record_event(cx, ui, "Progress -> 100% (complete)");
            return true;
        }

        let prog_rm = ui.kit_progress(cx, ids!(prog_rm));
        if let Some(rm) = ui.kit_switch(cx, ids!(prog_rm_sw)).changed(actions) {
            prog_rm.set_reduced_motion(cx, rm);
            ui.label(cx, ids!(prog_rm_status)).set_text(
                cx,
                &format!("progress/reduced-motion · ContinuousRedraw: {}", !rm),
            );
            return true;
        }

        let toaster = ui.kit_toast(cx, ids!(portal_toaster));
        let mut toast_touched = false;
        if ui.button(cx, ids!(toast_success_btn)).clicked(actions) {
            self.toast_seq += 1;
            let _ = toaster.show(
                cx,
                ToastSpec::new("toast-project", "Project workspace created")
                    .with_tone(ToastTone::Success)
                    .with_description(format!("Revision #{} committed locally.", self.toast_seq)),
            );
            toast_touched = true;
            self.record_event(cx, ui, "Enqueued Success Toast (focus preserved)");
        }
        if ui.button(cx, ids!(toast_err_btn)).clicked(actions) {
            self.toast_seq += 1;
            let _ = toaster.show(
                cx,
                ToastSpec::new(
                    format!("toast-err-{}", self.toast_seq),
                    "Deploy rollback available",
                )
                .with_tone(ToastTone::Destructive)
                .with_description("Canary metrics exceeded threshold.")
                .with_action("Undo"),
            );
            toast_touched = true;
            self.record_event(cx, ui, "Enqueued Destructive Toast with Undo");
        }
        if ui.button(cx, ids!(toast_dedup_btn)).clicked(actions) {
            self.toast_seq += 1;
            let _ = toaster.show(
                cx,
                ToastSpec::new(
                    "toast-project",
                    format!("Project updated (v{})", self.toast_seq),
                )
                .with_tone(ToastTone::Info)
                .with_description("Deduplicated in place by stable ID `toast-project`."),
            );
            toast_touched = true;
            self.record_event(cx, ui, "Deduplicated Toast `toast-project`");
        }
        if ui.button(cx, ids!(toast_burst_btn)).clicked(actions) {
            for i in 1..=5 {
                self.toast_seq += 1;
                let _ = toaster.show(
                    cx,
                    ToastSpec::new(
                        format!("burst-{}-{i}", self.toast_seq),
                        format!("Queued job #{i}"),
                    )
                    .with_tone(if i % 2 == 0 {
                        ToastTone::Info
                    } else {
                        ToastTone::Success
                    })
                    .with_duration_ms(4_000),
                );
            }
            toast_touched = true;
            self.record_event(cx, ui, "Enqueued 5 concurrent Toasts (3 visible + 2 FIFO)");
        }
        if ui.button(cx, ids!(toast_step_btn)).clicked(actions) {
            let _ = toaster.advance_time_ms(cx, 2_000);
            toast_touched = true;
        }
        if ui.button(cx, ids!(toast_clear_btn)).clicked(actions) {
            let _ = toaster.clear_all(cx);
            toast_touched = true;
        }
        if let Some(id) = toaster.action_clicked(actions) {
            self.toast_actions += 1;
            toast_touched = true;
            self.record_event(cx, ui, format!("Toast Action Undo ({id})"));
        }
        let dismissed = toaster.dismissed(actions);
        if !dismissed.is_empty() {
            self.toast_dismissed += dismissed.len();
            toast_touched = true;
        }
        if toast_touched {
            ui.label(cx, ids!(toast_hero_status)).set_text(
                cx,
                &format!(
                    "toast/default · Visible: {} · Queued: {} · Actions: {}",
                    toaster.visible_count(),
                    toaster.pending_count(),
                    self.toast_actions
                ),
            );
            ui.label(cx, ids!(toast_queue_status)).set_text(
                cx,
                &format!(
                    "toast/pause-queue · Paused: {} · Dismissed: {}",
                    toaster.is_paused(),
                    self.toast_dismissed
                ),
            );
            return true;
        }

        let empty = ui.kit_empty_state(cx, ids!(empty_hero));
        let mut empty_changed = false;
        if ui.button(cx, ids!(empty_mode_init_btn)).clicked(actions) {
            empty.set_kind(cx, EmptyStateKind::InitialEmpty);
            empty_changed = true;
        }
        if ui.button(cx, ids!(empty_mode_filt_btn)).clicked(actions) {
            empty.set_kind(cx, EmptyStateKind::FilteredEmpty);
            empty_changed = true;
        }
        if ui.button(cx, ids!(empty_mode_perm_btn)).clicked(actions) {
            empty.set_kind(cx, EmptyStateKind::NoPermission);
            empty_changed = true;
        }
        if ui.button(cx, ids!(empty_mode_err_btn)).clicked(actions) {
            empty.set_kind(cx, EmptyStateKind::Error);
            empty_changed = true;
        }
        if let Some(ld) = ui.kit_switch(cx, ids!(empty_loading_sw)).changed(actions) {
            empty.set_loading(cx, ld);
            empty_changed = true;
        }
        if let Some(intent) = empty.action_triggered(actions) {
            self.empty_actions += 1;
            if intent == EmptyStateActionIntent::ClearFilter {
                let _ = ui
                    .kit_text_input(cx, ids!(empty_filter_input))
                    .sync_external_text(cx, "");
            }
            empty_changed = true;
            self.record_event(cx, ui, format!("EmptyState -> {intent:?}"));
        }
        if empty_changed {
            ui.label(cx, ids!(empty_hero_status)).set_text(
                cx,
                &format!(
                    "empty-state/filtered-empty · Mode: {:?} · Loading: {} · Actions: {}",
                    empty.kind(),
                    empty.is_loading(),
                    self.empty_actions
                ),
            );
            return true;
        }
        false
    }

    #[cfg(feature = "forms")]
    pub(crate) fn handle_forms_page_actions(
        &mut self,
        cx: &mut Cx,
        ui: &WidgetRef,
        actions: &Actions,
    ) -> bool {
        let ta_hero = ui.kit_text_area(cx, ids!(ta_hero));
        if ui.button(cx, ids!(ta_norm_btn)).clicked(actions) {
            let trimmed = ta_hero
                .text()
                .lines()
                .map(str::trim_end)
                .collect::<Vec<_>>()
                .join("\n");
            let _ = ta_hero.sync_external_text(cx, &trimmed);
            let lines = trimmed.split('\n').count();
            ui.label(cx, ids!(ta_hero_status)).set_text(
                cx,
                &format!(
                    "text-area/default · Lines: {lines} · Submits: {}",
                    self.ta_hero_submits
                ),
            );
            self.record_event(cx, ui, "Normalized Textarea lines");
            return true;
        }
        if let Some(val) = ta_hero.changed(actions) {
            let lines = val.split('\n').count();
            ui.label(cx, ids!(ta_hero_status)).set_text(
                cx,
                &format!(
                    "text-area/default · Lines: {lines} · Submits: {}",
                    self.ta_hero_submits
                ),
            );
            return true;
        }
        if ta_hero.submitted(actions).is_some() {
            self.ta_hero_submits += 1;
            let lines = ta_hero.text().split('\n').count();
            ui.label(cx, ids!(ta_hero_status)).set_text(
                cx,
                &format!(
                    "text-area/default · Lines: {lines} · Submits: {}",
                    self.ta_hero_submits
                ),
            );
            self.record_event(cx, ui, format!("Textarea Submit #{}", self.ta_hero_submits));
            return true;
        }

        let ta_ime = ui.kit_text_area(cx, ids!(ta_ime));
        if let Some(on) = ui.kit_switch(cx, ids!(ta_shortcut_sw)).changed(actions) {
            ta_ime.set_submit_on_shortcut(on);
            self.record_event(
                cx,
                ui,
                if on {
                    "Textarea shortcut enabled"
                } else {
                    "Textarea shortcut disabled"
                },
            );
            return true;
        }
        if ta_ime.changed(actions).is_some() {
            if self.applying_ta_programmatic {
                self.ta_ime_echoes += 1;
            } else {
                self.ta_ime_changes += 1;
            }
            ui.label(cx, ids!(ta_ime_counts)).set_text(
                cx,
                &format!(
                    "Changes: {} · Submits: {} · Echoes: {}",
                    self.ta_ime_changes, self.ta_ime_submits, self.ta_ime_echoes
                ),
            );
            return true;
        }
        if ta_ime.submitted(actions).is_some() {
            self.ta_ime_submits += 1;
            ui.label(cx, ids!(ta_ime_counts)).set_text(
                cx,
                &format!(
                    "Changes: {} · Submits: {} · Echoes: {}",
                    self.ta_ime_changes, self.ta_ime_submits, self.ta_ime_echoes
                ),
            );
            self.record_event(
                cx,
                ui,
                format!("IME Textarea Submit #{}", self.ta_ime_submits),
            );
            return true;
        }

        let pw_hero = ui.kit_password_input(cx, ids!(pw_hero));
        if ui.button(cx, ids!(pw_seed_btn)).clicked(actions) {
            pw_hero.set_text_reset(cx, "synthetic_sample_01");
            self.update_pw_hero_status(cx, ui);
            self.record_event(cx, ui, "Seeded masked synthetic password sample");
            return true;
        }
        if pw_hero.changed(actions).is_some() {
            self.update_pw_hero_status(cx, ui);
            return true;
        }
        if let Some(revealed) = pw_hero.visibility_changed(actions) {
            self.pw_hero_toggles += 1;
            self.update_pw_hero_status(cx, ui);
            self.record_event(
                cx,
                ui,
                if revealed {
                    "Password visibility -> Revealed"
                } else {
                    "Password visibility -> Masked"
                },
            );
            return true;
        }

        let pw_sel = ui.kit_password_input(cx, ids!(pw_reveal_sel));
        if ui.button(cx, ids!(pw_select_emoji_btn)).clicked(actions) {
            let txt = ui.widget(cx, ids!(pw_reveal_sel)).text();
            if let Some(start) = txt.find("👩‍💻") {
                let end = start + "👩‍💻".len();
                pw_sel.focus(cx);
                pw_sel.set_selection(
                    cx,
                    makepad_kit::makepad_widgets::makepad_draw::text::selection::Selection {
                        anchor:
                            makepad_kit::makepad_widgets::makepad_draw::text::selection::Cursor {
                                index: start,
                                prefer_next_row: false,
                            },
                        cursor:
                            makepad_kit::makepad_widgets::makepad_draw::text::selection::Cursor {
                                index: end,
                                prefer_next_row: false,
                            },
                    },
                );
            }
            self.update_pw_sel_status(cx, ui);
            self.record_event(cx, ui, "Selected ZWJ Emoji span in PasswordInput");
            return true;
        }
        if ui.button(cx, ids!(pw_reset_btn)).clicked(actions) {
            pw_sel.set_text_reset(cx, "Demo 👩‍💻01");
            self.update_pw_sel_status(cx, ui);
            self.record_event(cx, ui, "Reset PasswordInput specimen (Masked)");
            return true;
        }
        if pw_sel.changed(actions).is_some() || pw_sel.visibility_changed(actions).is_some() {
            self.update_pw_sel_status(cx, ui);
            return true;
        }

        let srch_hero = ui.kit_search_input(cx, ids!(srch_hero));
        if let Some((epoch, query)) = srch_hero.queried(actions) {
            self.update_srch_hero_matches(cx, ui, epoch, &query);
            self.record_event(cx, ui, format!("SearchInput Query epoch#{epoch}"));
            return true;
        }
        if let Some(epoch) = srch_hero.cleared(actions) {
            self.update_srch_hero_matches(cx, ui, epoch, "");
            self.record_event(cx, ui, format!("SearchInput Cleared epoch#{epoch}"));
            return true;
        }

        let srch_ime = ui.kit_search_input(cx, ids!(srch_ime));
        if ui.button(cx, ids!(srch_preedit_btn)).clicked(actions) {
            srch_ime.focus(cx);
            self.pending_srch_ime_sim = Some(true);
            return true;
        }
        if ui.button(cx, ids!(srch_commit_btn)).clicked(actions) {
            srch_ime.focus(cx);
            self.pending_srch_ime_sim = Some(false);
            return true;
        }
        if ui.button(cx, ids!(srch_stale_btn)).clicked(actions) {
            let stale_epoch = srch_ime.query_epoch().saturating_sub(1);
            if stale_epoch < srch_ime.query_epoch() || srch_ime.query_epoch() == 0 {
                self.srch_ime_ignored_stale += 1;
            }
            self.update_srch_ime_status(cx, ui);
            self.record_event(cx, ui, "Ignored stale async search response");
            return true;
        }
        let mut srch_ime_touched = false;
        if srch_ime.draft_changed(actions).is_some() {
            self.srch_ime_drafts += 1;
            srch_ime_touched = true;
        }
        if srch_ime.queried(actions).is_some() {
            self.srch_ime_queries += 1;
            srch_ime_touched = true;
        }
        if srch_ime.cleared(actions).is_some() {
            self.srch_ime_clears += 1;
            srch_ime_touched = true;
        }
        if srch_ime_touched {
            self.update_srch_ime_status(cx, ui);
            return true;
        }

        let num_hero = ui.kit_number_input(cx, ids!(num_hero));
        if ui.button(cx, ids!(num_add_ten_btn)).clicked(actions) {
            for _ in 0..10 {
                let _ = num_hero.step_by(cx, 1);
            }
            ui.label(cx, ids!(num_hero_status)).set_text(
                cx,
                &format!(
                    "number-input/default · Committed: {} · Draft: {:?}",
                    num_hero
                        .value()
                        .map_or("None".to_owned(), |v| format!("{v}")),
                    num_hero.draft()
                ),
            );
            self.record_event(cx, ui, format!("Stepped +0.1×10 -> {}", num_hero.draft()));
            return true;
        }
        if num_hero.draft_changed(actions).is_some()
            || num_hero.committed(actions).is_some()
            || num_hero.rejected(actions).is_some()
        {
            let status_tag = if let Some(err) = num_hero.last_error() {
                format!("Rejected ({})", err.message())
            } else {
                format!(
                    "Committed: {}",
                    num_hero
                        .value()
                        .map_or("None".to_owned(), |v| format!("{v}"))
                )
            };
            ui.label(cx, ids!(num_hero_status)).set_text(
                cx,
                &format!(
                    "number-input/default · {status_tag} · Draft: {:?}",
                    num_hero.draft()
                ),
            );
            return true;
        }

        let num_partial = ui.kit_number_input(cx, ids!(num_partial));
        if ui.button(cx, ids!(num_minus_draft_btn)).clicked(actions) {
            ui.widget(cx, ids!(num_partial)).set_text(cx, "-");
            ui.label(cx, ids!(num_partial_status)).set_text(
                cx,
                &format!(
                    "Committed: {} · Draft: {:?} · Status: Incomplete draft",
                    num_partial
                        .value()
                        .map_or("None".to_owned(), |v| format!("{v}")),
                    num_partial.draft()
                ),
            );
            self.record_event(cx, ui, "Entered partial '-' draft (committed intact)");
            return true;
        }
        if ui.button(cx, ids!(num_revert_btn)).clicked(actions) {
            num_partial.revert_draft(cx);
            ui.label(cx, ids!(num_partial_status)).set_text(
                cx,
                &format!(
                    "Committed: {} · Draft: {:?} · Status: Reverted",
                    num_partial
                        .value()
                        .map_or("None".to_owned(), |v| format!("{v}")),
                    num_partial.draft()
                ),
            );
            self.record_event(cx, ui, "Reverted NumberInput draft");
            return true;
        }
        if num_partial.draft_changed(actions).is_some()
            || num_partial.committed(actions).is_some()
            || num_partial.rejected(actions).is_some()
        {
            let st = match num_partial.last_error() {
                Some(e) => e.message(),
                None => "OK".to_owned(),
            };
            ui.label(cx, ids!(num_partial_status)).set_text(
                cx,
                &format!(
                    "Committed: {} · Draft: {:?} · Status: {st}",
                    num_partial
                        .value()
                        .map_or("None".to_owned(), |v| format!("{v}")),
                    num_partial.draft()
                ),
            );
            return true;
        }

        let rg_hero = ui.kit_radio_group(cx, ids!(rg_hero));
        if let Some(id) = rg_hero.changed(actions) {
            ui.label(cx, ids!(rg_hero_status))
                .set_text(cx, &format!("radio-group/default · SelectedId: {id:?}"));
            self.record_event(cx, ui, format!("RadioGroup -> {id}"));
            return true;
        }

        let rg_dup = ui.kit_radio_group(cx, ids!(rg_dup));
        if ui.button(cx, ids!(rg_drop_active_btn)).clicked(actions) {
            let cur = rg_dup.selected_id();
            let all_opts = vec![
                SelectOption::new("seat-u7", "Lee (Team Member)"),
                SelectOption::disabled("seat-locked", "Archived Seat (Disabled)"),
                SelectOption::new("seat-u9", "Lee (Team Member)"),
            ];
            let filtered: Vec<SelectOption> = all_opts
                .into_iter()
                .filter(|o| Some(o.id.as_str()) != cur.as_deref())
                .collect();
            self.applying_rg_programmatic = true;
            rg_dup.set_options(cx, filtered);
            self.applying_rg_programmatic = false;
            ui.label(cx, ids!(rg_dup_status)).set_text(
                cx,
                &format!(
                    "ID: {:?} · Echoes: {}",
                    rg_dup.selected_id().unwrap_or_else(|| "None".to_owned()),
                    self.rg_dup_echoes
                ),
            );
            self.record_event(cx, ui, "Removed active RadioGroup option (Echoes: 0)");
            return true;
        }
        if ui.button(cx, ids!(rg_restore_opts_btn)).clicked(actions) {
            self.applying_rg_programmatic = true;
            rg_dup.set_options(
                cx,
                vec![
                    SelectOption::new("seat-u7", "Lee (Team Member)"),
                    SelectOption::disabled("seat-locked", "Archived Seat (Disabled)"),
                    SelectOption::new("seat-u9", "Lee (Team Member)"),
                ],
            );
            let _ = rg_dup.set_selected_id(cx, "seat-u7");
            self.applying_rg_programmatic = false;
            ui.label(cx, ids!(rg_dup_status)).set_text(
                cx,
                &format!("ID: \"seat-u7\" · Echoes: {}", self.rg_dup_echoes),
            );
            return true;
        }
        if let Some(id) = rg_dup.changed(actions) {
            if self.applying_rg_programmatic {
                self.rg_dup_echoes += 1;
            }
            ui.label(cx, ids!(rg_dup_status))
                .set_text(cx, &format!("ID: {id:?} · Echoes: {}", self.rg_dup_echoes));
            self.record_event(cx, ui, format!("Selected seat {id}"));
            return true;
        }

        let sl_hero = ui.kit_slider(cx, ids!(sl_hero));
        let mut sl_hero_touched = false;
        if sl_hero.preview(actions).is_some() {
            self.sl_hero_previews += 1;
            sl_hero_touched = true;
        }
        if let Some(c) = sl_hero.committed(actions) {
            self.sl_hero_commits += 1;
            sl_hero_touched = true;
            self.record_event(cx, ui, format!("Slider committed {c}"));
        }
        if sl_hero.cancelled(actions).is_some() {
            self.sl_hero_canceled += 1;
            sl_hero_touched = true;
        }
        if sl_hero_touched {
            ui.label(cx, ids!(sl_hero_val))
                .set_text(cx, &format!("{} days", sl_hero.display_value()));
            ui.label(cx, ids!(sl_hero_status)).set_text(
                cx,
                &format!(
                    "slider/default · Previews: {} · Commits: {} · Canceled: {}",
                    self.sl_hero_previews, self.sl_hero_commits, self.sl_hero_canceled
                ),
            );
            return true;
        }

        let sl_tx = ui.kit_slider(cx, ids!(sl_tx));
        let mut sl_tx_touched = false;
        if sl_tx.preview(actions).is_some() {
            sl_tx_touched = true;
        }
        if sl_tx.committed(actions).is_some() {
            self.sl_tx_commits += 1;
            sl_tx_touched = true;
        }
        if sl_tx.cancelled(actions).is_some() {
            self.sl_tx_canceled += 1;
            sl_tx_touched = true;
        }
        if sl_tx_touched {
            ui.label(cx, ids!(sl_tx_status)).set_text(
                cx,
                &format!(
                    "Display: {} · Committed: {} · Commits: {} · Canceled: {}",
                    sl_tx.display_value(),
                    sl_tx.value(),
                    self.sl_tx_commits,
                    self.sl_tx_canceled
                ),
            );
            return true;
        }

        let cb_hero = ui.kit_combo_box(cx, ids!(cb_hero));
        if let Some(ctrl_on) = ui.kit_switch(cx, ids!(cb_ctrl_sw)).changed(actions) {
            cb_hero.set_controlled(ctrl_on);
            self.update_cb_hero_status(cx, ui, None);
            return true;
        }
        if ui.button(cx, ids!(cb_legacy_btn)).clicked(actions) {
            self.applying_cb_programmatic = true;
            let _ = cb_hero.restore_selected_id(cx, "u-legacy", None);
            self.applying_cb_programmatic = false;
            self.update_cb_hero_status(cx, ui, Some("Rolled back u-legacy"));
            self.record_event(cx, ui, "Rolled back disabled u-legacy (Echoes: 0)");
            return true;
        }
        if let Some(id) = cb_hero.changed(actions) {
            if self.applying_cb_programmatic {
                self.cb_hero_echoes += 1;
            } else if cb_hero.controlled() {
                if id == "u9" {
                    self.update_cb_hero_status(cx, ui, Some("Host rejected u9"));
                    self.record_event(cx, ui, "Rejected u9 (kept current owner)");
                    return true;
                }
                self.applying_cb_programmatic = true;
                if id.is_empty() {
                    let _ = cb_hero.restore_selected_id(cx, "", None);
                } else {
                    let _ = cb_hero.set_selected_id(cx, &id);
                }
                self.applying_cb_programmatic = false;
            }
            self.update_cb_hero_status(cx, ui, None);
            self.record_event(cx, ui, format!("Combobox -> {id:?}"));
            return true;
        }
        if cb_hero.cleared(actions).is_some() {
            self.update_cb_hero_status(cx, ui, None);
            return true;
        }

        let cb_async = ui.kit_combo_box(cx, ids!(cb_async));
        if ui.button(cx, ids!(cb_sim_ba_btn)).clicked(actions) {
            cb_async.close(cx);
            let mut ticket_a_opt = None;
            let mut ticket_b_opt = None;
            let _ = cx.capture_actions(|cx| {
                ticket_a_opt = cb_async.query_by_user(cx, "al");
                ticket_b_opt = cb_async.query_by_user(cx, "Lee");
            });
            if let (Some(ticket_a), Some(ticket_b)) = (ticket_a_opt, ticket_b_opt) {
                let _ = cb_async.apply_async_results(
                    cx,
                    &ticket_b,
                    Self::sample_async_combo_members("lee"),
                );
                if cb_async
                    .apply_async_results(
                        cx,
                        &ticket_a,
                        vec![SelectOption::new("stale-a", "Stale Alpha")],
                    )
                    .is_err()
                {
                    self.cb_async_ignored_stale += 1;
                }
                if cb_async
                    .apply_async_error(cx, &ticket_a, "Stale A timeout", true)
                    .is_err()
                {
                    self.cb_async_ignored_stale += 1;
                }
            }
            self.update_cb_async_status(cx, ui);
            self.record_event(cx, ui, "Resolved B first; rejected late A result & error");
            return true;
        }
        if ui.button(cx, ids!(cb_sim_err_btn)).clicked(actions) {
            cb_async.close(cx);
            let mut ticket_opt = None;
            let _ = cx.capture_actions(|cx| {
                ticket_opt = cb_async.open(cx);
            });
            if let Some(ticket) = ticket_opt {
                let _ =
                    cb_async.apply_async_error(cx, &ticket, "Directory lookup timed out.", true);
            }
            self.update_cb_async_status(cx, ui);
            self.record_event(cx, ui, "Injected retryable Combobox error");
            return true;
        }
        if ui.button(cx, ids!(cb_sim_empty_btn)).clicked(actions) {
            cb_async.close(cx);
            let mut ticket_opt = None;
            let _ = cx.capture_actions(|cx| {
                ticket_opt = cb_async.open(cx);
            });
            if let Some(ticket) = ticket_opt {
                let _ = cb_async.apply_async_results(cx, &ticket, Vec::new());
            }
            self.update_cb_async_status(cx, ui);
            self.record_event(cx, ui, "Applied empty Combobox dataset");
            return true;
        }
        if let Some(retry_ticket) = cb_async.retry_requested(actions) {
            self.cb_async_retries += 1;
            let _ = cb_async.apply_async_results(
                cx,
                &retry_ticket,
                Self::sample_async_combo_members(&retry_ticket.query_text),
            );
            self.update_cb_async_status(cx, ui);
            self.record_event(cx, ui, format!("Combobox Retry #{}", self.cb_async_retries));
            return true;
        }
        if let Some(ticket) = cb_async.queried(actions) {
            let _ = cb_async.apply_async_results(
                cx,
                &ticket,
                Self::sample_async_combo_members(&ticket.query_text),
            );
            self.update_cb_async_status(cx, ui);
            return true;
        }
        if cb_async.changed(actions).is_some() || cb_async.cleared(actions).is_some() {
            self.update_cb_async_status(cx, ui);
            return true;
        }

        let form_hero = ui.kit_form(cx, ids!(form_hero));
        if ui.button(cx, ids!(form_offscreen_err_btn)).clicked(actions) {
            ui.kit_field(cx, ids!(form_name))
                .input()
                .set_text_reset(cx, "");
            ui.view(cx, ids!(form_hero.body))
                .set_scroll_pos(cx, dvec2(0.0, 260.0));
            ui.kit_number_input(cx, ids!(form_quota)).focus(cx);
            self.update_form_hero_status(cx, ui, Some("Cleared top Name & scrolled to bottom"));
            self.record_event(cx, ui, "Prepared off-screen first-invalid Name");
            return true;
        }
        if ui.button(cx, ids!(form_resolve_ok_btn)).clicked(actions) {
            if let Some(ticket) = self.form_hero_pending_ticket.take() {
                if form_hero.complete_submit_success(cx, &ticket).is_ok() {
                    self.form_hero_commits += 1;
                    self.update_form_hero_status(cx, ui, Some("Resolved in-flight submit"));
                    self.record_event(cx, ui, format!("Form Committed#{}", self.form_hero_commits));
                }
            }
            return true;
        }
        if let Some(ticket) = form_hero.submitted(actions) {
            self.form_hero_requests += 1;
            let hold = ui.kit_switch(cx, ids!(form_hold_sw)).checked();
            if hold {
                self.form_hero_pending_ticket = Some(ticket);
                self.update_form_hero_status(cx, ui, Some("In-flight (locked)"));
                self.record_event(cx, ui, "Form Submit in-flight (click Resolve OK)");
            } else {
                let _ = form_hero.complete_submit_success(cx, &ticket);
                self.form_hero_commits += 1;
                self.update_form_hero_status(cx, ui, Some("Saved"));
                self.record_event(cx, ui, format!("Form Committed#{}", self.form_hero_commits));
            }
            return true;
        }
        if let Some((first_bad, _)) = form_hero.validation_failed(actions) {
            self.update_form_hero_status(
                cx,
                ui,
                Some(&format!("Scrolled & focused first invalid `{first_bad}`")),
            );
            self.record_event(cx, ui, format!("Form first invalid -> {first_bad}"));
            return true;
        }
        if form_hero.cancelled(actions).is_some() {
            self.form_hero_pending_ticket = None;
            self.update_form_hero_status(
                cx,
                ui,
                Some("Rolled back committed snapshot (eu-legacy & u-legacy)"),
            );
            self.record_event(cx, ui, "Form Cancelled (Echoes: 0)");
            return true;
        }
        if form_hero.field_changed(actions).is_some() {
            self.update_form_hero_status(cx, ui, None);
            return true;
        }

        let form_reject = ui.kit_form(cx, ids!(form_reject));
        if ui.button(cx, ids!(form_sim_stale_btn)).clicked(actions) {
            let fake_ticket = self
                .form_reject_last_ticket
                .clone()
                .unwrap_or(FormSubmitTicket {
                    form_epoch: 0,
                    submit_seq: 0,
                    draft_revision: 0,
                    values: std::collections::BTreeMap::new(),
                });
            if form_reject
                .complete_submit_success(cx, &fake_ticket)
                .is_err()
            {
                self.form_reject_ignored_stale += 1;
            }
            self.update_form_reject_status(cx, ui, "Rejected stale response (draft intact)");
            self.record_event(cx, ui, "Rejected stale FormSubmitTicket");
            return true;
        }
        if let Some(ticket) = form_reject.submitted(actions) {
            self.form_reject_requests += 1;
            self.form_reject_last_ticket = Some(ticket.clone());
            let slug = ticket.values.get("slug").map(String::as_str).unwrap_or("");
            if slug == "taken" {
                let _ = form_reject.complete_submit_failure(
                    cx,
                    &ticket,
                    Some("Handle conflict in organization.".to_owned()),
                    &[(
                        "slug".to_owned(),
                        "Handle `taken` is already reserved.".to_owned(),
                    )],
                );
                self.update_form_reject_status(cx, ui, "Server rejected `taken` (draft preserved)");
                self.record_event(cx, ui, "Form server reject preserved draft");
            } else {
                let _ = form_reject.complete_submit_success(cx, &ticket);
                self.update_form_reject_status(cx, ui, "Accepted unique handle");
                self.record_event(cx, ui, format!("Form accepted `{slug}`"));
            }
            return true;
        }
        if form_reject.validation_failed(actions).is_some()
            || form_reject.cancelled(actions).is_some()
            || form_reject.field_changed(actions).is_some()
        {
            self.update_form_reject_status(cx, ui, "Updated");
            return true;
        }
        false
    }

    #[cfg(feature = "forms")]
    fn update_pw_hero_status(&self, cx: &mut Cx, ui: &WidgetRef) {
        let pw = ui.kit_password_input(cx, ids!(pw_hero));
        let mode = if pw.is_revealed() {
            "Revealed"
        } else {
            "Masked"
        };
        ui.label(cx, ids!(pw_hero_status)).set_text(
            cx,
            &format!(
                "password-input/default · Summary: {} · {mode} · Toggles: {}",
                pw.redacted_summary(),
                self.pw_hero_toggles
            ),
        );
    }

    #[cfg(feature = "forms")]
    fn update_pw_sel_status(&self, cx: &mut Cx, ui: &WidgetRef) {
        let pw = ui.kit_password_input(cx, ids!(pw_reveal_sel));
        let mode = if pw.is_revealed() {
            "Revealed"
        } else {
            "Masked"
        };
        let sel_chars = pw.selected_text().chars().count();
        ui.label(cx, ids!(pw_sel_status)).set_text(
            cx,
            &format!(
                "Summary: {} · {mode} · SelectedChars: {sel_chars}",
                pw.redacted_summary()
            ),
        );
    }

    #[cfg(feature = "forms")]
    fn update_srch_hero_matches(&self, cx: &mut Cx, ui: &WidgetRef, epoch: u64, query: &str) {
        const MEMBERS: &[&str] = &[
            "Lee (u7 · Core)",
            "Lee (u9 · Security)",
            "Morgan Chen (u12 · Infra)",
            "Priya Nair (u15 · Design)",
        ];
        let q = query.trim().to_lowercase();
        let hits: Vec<&str> = MEMBERS
            .iter()
            .copied()
            .filter(|m| q.is_empty() || m.to_lowercase().contains(&q))
            .collect();
        let list_str = if hits.is_empty() {
            "Matches (0): No members matched.".to_owned()
        } else {
            format!("Matches ({}): {}", hits.len(), hits.join(" · "))
        };
        ui.label(cx, ids!(srch_hero_matches))
            .set_text(cx, &list_str);
        ui.label(cx, ids!(srch_hero_status)).set_text(
            cx,
            &format!(
                "search-input/default · Epoch: {epoch} · ActiveQuery: {:?}",
                query.trim()
            ),
        );
    }

    #[cfg(feature = "forms")]
    pub(crate) fn sample_async_combo_members(query: &str) -> Vec<SelectOption> {
        let all = [
            SelectOption::new("dir-u7", "Lee (Core Platform)"),
            SelectOption::new("dir-u9", "Lee (Security Ops)"),
            SelectOption::new("dir-u12", "Morgan Chen (Infra)"),
            SelectOption::new("dir-u15", "Priya Nair"),
            SelectOption::disabled("dir-archived", "Archived Bot (Disabled)"),
        ];
        let needle = query.trim().to_lowercase();
        if needle.is_empty() {
            return all.to_vec();
        }
        all.into_iter()
            .filter(|o| o.label.to_lowercase().contains(&needle))
            .collect()
    }

    #[cfg(feature = "forms")]
    fn update_cb_hero_status(&self, cx: &mut Cx, ui: &WidgetRef, note: Option<&str>) {
        let cb = ui.kit_combo_box(cx, ids!(cb_hero));
        let suffix = note.map_or_else(String::new, |n| format!(" · {n}"));
        ui.label(cx, ids!(cb_hero_status)).set_text(
            cx,
            &format!(
                "combo-box/default · Selected: {:?} ({:?}) · Echoes: {}{suffix}",
                cb.selected_id(),
                cb.selected_label(),
                self.cb_hero_echoes
            ),
        );
    }

    #[cfg(feature = "forms")]
    fn init_forms_demo(&self, cx: &mut Cx, ui: &WidgetRef) {
        let form_hero = ui.kit_form(cx, ids!(form_hero));
        // Deliberately register `quota` first and `name` last to prove visual focus-order sorting!
        form_hero.register_field(
            cx,
            "quota",
            ids!(form_quota),
            Some(std::rc::Rc::new(|v, _| {
                let parsed = v.trim().parse::<f64>().ok()?;
                (!(1.0..=500.0).contains(&parsed))
                    .then(|| "Quota must be between 1 and 500 GiB.".to_owned())
            })),
        );
        form_hero.bind_error_label(cx, "quota", ids!(form_quota_err));
        form_hero.register_field(
            cx,
            "owner",
            ids!(form_owner),
            Some(std::rc::Rc::new(|v, _| {
                v.trim()
                    .is_empty()
                    .then(|| "Select a project owner.".to_owned())
            })),
        );
        form_hero.bind_error_label(cx, "owner", ids!(form_owner_err));
        form_hero.register_field(cx, "region", ids!(form_region), None);
        form_hero.register_field(
            cx,
            "slug",
            ids!(form_slug),
            Some(std::rc::Rc::new(|v, _| {
                let ok = v.len() >= 3
                    && v.chars()
                        .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-');
                (!ok).then(|| "Use 3+ lowercase letters, digits, or hyphens.".to_owned())
            })),
        );
        form_hero.register_field(
            cx,
            "name",
            ids!(form_name),
            Some(std::rc::Rc::new(|v, _| {
                v.trim()
                    .is_empty()
                    .then(|| "Project name is required.".to_owned())
            })),
        );

        let form_reject = ui.kit_form(cx, ids!(form_reject));
        form_reject.register_field(
            cx,
            "slug",
            ids!(form_rej_slug),
            Some(std::rc::Rc::new(|v, _| {
                let ok = v.len() >= 3
                    && v.chars()
                        .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-');
                (!ok).then(|| "Use 3+ lowercase letters, digits, or hyphens.".to_owned())
            })),
        );
        form_reject.register_field(cx, "note", ids!(form_rej_note), None);
    }

    #[cfg(feature = "forms")]
    fn update_form_hero_status(&self, cx: &mut Cx, ui: &WidgetRef, note: Option<&str>) {
        let form = ui.kit_form(cx, ids!(form_hero));
        let state_tag = if form.is_submitting() {
            "Submitting"
        } else if form.is_dirty() {
            "Dirty"
        } else {
            "Clean"
        };
        let suffix = note.map_or_else(String::new, |n| format!(" · {n}"));
        ui.label(cx, ids!(form_hero_status)).set_text(
            cx,
            &format!(
                "form/default · {state_tag} · Committed#{} · Requests: {} · Echoes: {}{suffix}",
                self.form_hero_commits, self.form_hero_requests, self.form_hero_echoes
            ),
        );
    }

    #[cfg(feature = "forms")]
    fn update_form_reject_status(&self, cx: &mut Cx, ui: &WidgetRef, note: &str) {
        ui.label(cx, ids!(form_reject_status)).set_text(
            cx,
            &format!(
                "form/reject-submit · {note} · Requests: {} · IgnoredStale: {}",
                self.form_reject_requests, self.form_reject_ignored_stale
            ),
        );
    }

    #[cfg(feature = "forms")]
    fn update_cb_async_status(&self, cx: &mut Cx, ui: &WidgetRef) {
        let cb = ui.kit_combo_box(cx, ids!(cb_async));
        let st = match cb.load_state() {
            ComboBoxLoadState::Idle => "Idle".to_owned(),
            ComboBoxLoadState::Loading { .. } => "Loading".to_owned(),
            ComboBoxLoadState::Error { message, .. } => format!("Error({message})"),
        };
        ui.label(cx, ids!(cb_async_status)).set_text(
            cx,
            &format!(
                "combo-box/stale-results · Epoch: {} · State: {st} · IgnoredStale: {} · Retries: {}",
                cb.instance_epoch(),
                self.cb_async_ignored_stale,
                self.cb_async_retries
            ),
        );
    }

    #[cfg(feature = "forms")]
    pub(crate) fn update_srch_ime_status(&self, cx: &mut Cx, ui: &WidgetRef) {
        let epoch = ui.kit_search_input(cx, ids!(srch_ime)).query_epoch();
        ui.label(cx, ids!(srch_ime_status)).set_text(
            cx,
            &format!(
                "Drafts: {} · Queries: {} · Clears: {} · Epoch: {epoch} · IgnoredStale: {}",
                self.srch_ime_drafts,
                self.srch_ime_queries,
                self.srch_ime_clears,
                self.srch_ime_ignored_stale
            ),
        );
    }
}
