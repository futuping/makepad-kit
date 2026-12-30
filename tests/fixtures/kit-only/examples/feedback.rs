//! Standalone external consumer exercising v0.2 `feedback` controls (`K-023 KitToast`,
//! `K-024 KitAlert`, `K-025 KitBadge`, `K-026 KitProgress`) using only `makepad-kit`
//! with `features = ["feedback"]` (independent of `forms` and `overlays`).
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
                window.title: "Kit feedback fixture (K-023..K-026, K-038)"
                window.inner_size: vec2(920, 880)
                pass.clear_color: mod.kit.palette.surface
                body +: {
                    flow: Down
                    padding: Inset{ top: 16 left: 22 right: 22 bottom: 16 }
                    spacing: 10
                    clip_x: false
                    clip_y: false

                    View{
                        width: Fill height: 32 flow: Right align: Align{ y: 0.5 } spacing: 10
                        clip_x: false clip_y: false
                        KitLabelTitle{ text: "Feedback Controls" }
                        KitDividerVertical{}
                        KitLabelCaption{ text: "v0.2 K-023 .. K-026" }
                        View{ width: Fill height: 1 }
                        reset_btn := KitButtonGhost{ text: "Reset" }
                        toggle_theme := KitButtonOutline{ text: "Toggle theme" }
                    }

                    KitDivider{}

                    // K-025 Badge: static non-Tab pills, 0 Show/Hide, 99 vs 100 ("99+" / exact "100"), ellipsis, interactive button badge
                    View{
                        width: Fill height: Fit flow: Down spacing: 8
                        clip_x: false clip_y: false
                        KitLabel{ text: "Badges (badge/default · badge/overflow)" }
                        View{
                            width: Fill height: 28 flow: Right align: Align{ y: 0.5 } spacing: 8
                            clip_x: false clip_y: false
                            b_def := KitBadge{ text: "Active" }
                            b_sec := KitBadgeSecondary{ text: "Staging" }
                            b_out := KitBadgeOutline{ text: "Read-only" }
                            b_zero_show := KitBadgeSecondary{
                                has_count: true
                                count: 0
                                hide_zero: false
                                a11y_prefix: "Queue"
                            }
                            b_zero_hide := KitBadge{
                                has_count: true
                                count: 0
                                hide_zero: true
                                a11y_prefix: "HiddenZero"
                            }
                            b_99 := KitBadge{
                                has_count: true
                                count: 99
                                max_count: 99
                                a11y_prefix: "Jobs"
                            }
                            b_over := KitBadgeDestructive{
                                has_count: true
                                count: 100
                                max_count: 99
                                a11y_prefix: "Unread"
                            }
                            b_ellipsis := KitBadgeOutline{
                                max_width: 132.0
                                text: "Enterprise Multi-Region Failover Active"
                            }
                            b_action := KitBadgeButton{
                                text: "Plan: Pro"
                            }
                            b_disabled := KitBadgeButton{
                                text: "Locked Plan"
                                enabled: false
                            }
                        }
                    }

                    KitDivider{}

                    // K-024 Alert: 4 semantic tones (non-color-only) + narrow/200%-font wrapped action
                    View{
                        width: Fill height: Fit flow: Right spacing: 18 align: Align{ y: 0.0 }
                        clip_x: false clip_y: false

                        View{
                            width: 490 height: Fit flow: Down spacing: 8
                            clip_x: false clip_y: false
                            KitLabel{ text: "Alerts (alert/default)" }
                            al_info := KitAlertInfo{
                                title: "Replica snapshot scheduled"
                                description: "Sunday 02:00 UTC maintenance window."
                            }
                            al_ok := KitAlertSuccess{
                                title: "Workspace provisioned"
                                description: "Regional TLS certificates active."
                                action_text: "Audit log"
                                dismissable: true
                            }
                            al_warn := KitAlertWarning{
                                title: "Quota at 85%"
                                description: "Compaction runs automatically at 90%."
                            }
                            al_err := KitAlertDestructive{
                                title: "Health check failed"
                                description: "Canary returned HTTP 503."
                                action_text: "Retry check"
                            }
                        }

                        View{
                            width: Fill height: Fit flow: Down spacing: 8
                            clip_x: false clip_y: false
                            KitLabel{ text: "Narrow & 200% Wrap (alert/narrow-action)" }
                            View{
                                width: 268 height: Fit flow: Down
                                clip_x: false clip_y: false
                                al_narrow := KitAlertWarning{
                                    title: "存储配额即将达到上限"
                                    description: "窄窗长中文与放大字号下操作自动换行保持可触达。"
                                    action_text: "立即扩容"
                                    dismissable: true
                                }
                            }
                            scale_200_sw := KitSwitchSm{
                                text: "200% font scale"
                                checked: false
                            }
                        }
                    }

                    KitDivider{}

                    // K-023 Toast controls & focus-preservation input (placed on LEFT so
                    // buttons never overlap the bottom-right floating 356px Toast stack)
                    // + K-026 Progress on RIGHT
                    View{
                        width: Fill height: Fit flow: Right spacing: 20 align: Align{ y: 0.0 }
                        clip_x: false clip_y: false

                        View{
                            width: 440 height: Fit flow: Down spacing: 8
                            clip_x: false clip_y: false
                            KitLabel{ text: "Toast Queue (toast/default · toast/pause-queue)" }
                            focus_editor := KitTextInput{
                                width: Fill
                                a11y_name: "Focus preservation input"
                                text: "Editor keeps focus"
                            }
                            View{
                                width: Fill height: Fit flow: Right{ wrap: true } align: Align{ y: 0.5 } spacing: 6
                                clip_x: false clip_y: false
                                toast_burst_btn := KitButtonOutline{
                                    height: 28
                                    draw_bg.border_radius: 8.0
                                    text: "Burst 4"
                                }
                                toast_dedup_btn := KitButtonOutline{
                                    height: 28
                                    draw_bg.border_radius: 8.0
                                    text: "Dedup t1"
                                }
                                toast_tick_btn := KitButtonOutline{
                                    height: 28
                                    draw_bg.border_radius: 8.0
                                    text: "Tick +400ms"
                                }
                                toast_race_btn := KitButtonOutline{
                                    height: 28
                                    draw_bg.border_radius: 8.0
                                    text: "Race Close+Tick"
                                }
                                auto_timer_sw := KitSwitchSm{
                                    text: "Auto timer"
                                    checked: true
                                }
                            }
                        }

                        View{
                            width: Fill height: Fit flow: Down spacing: 8
                            clip_x: false clip_y: false
                            KitLabel{ text: "Progress (progress/default · progress/reduced-motion)" }
                            prog_main := KitProgress{
                                width: Fill
                                label: "Cluster rollout"
                                show_value: true
                                indeterminate: true
                            }
                            prog_zero_span := KitProgress{
                                width: Fill
                                a11y_name: "Zero span progress"
                                min: 50.0
                                max: 50.0
                                value: 50.0
                            }
                            View{
                                width: Fill height: 28 flow: Right align: Align{ y: 0.5 } spacing: 6
                                clip_x: false clip_y: false
                                prog_40_btn := KitButtonOutline{
                                    height: 28
                                    draw_bg.border_radius: 8.0
                                    text: "Set 40%"
                                }
                                prog_100_btn := KitButtonOutline{
                                    height: 28
                                    draw_bg.border_radius: 8.0
                                    text: "Set 100%"
                                }
                                prog_retry_btn := KitButtonOutline{
                                    height: 28
                                    draw_bg.border_radius: 8.0
                                    text: "Retry Indet"
                                }
                                reduced_motion_sw := KitSwitchSm{
                                    text: "Reduced motion"
                                    checked: false
                                }
                            }
                        }
                    }

                    KitDivider{}

                    // K-038 EmptyState: 4 modes, loading anti-flash, NoPermission zero-CTA, ClearFilter focus return
                    View{
                        width: Fill height: Fit flow: Right spacing: 16 align: Align{ y: 0.5 }
                        clip_x: false clip_y: false
                        empty_main := KitEmptyStateFiltered{
                            width: 520
                        }
                        View{
                            width: Fill height: Fit flow: Down spacing: 6
                            clip_x: false clip_y: false
                            KitLabel{ text: "EmptyState (empty-state/default · filtered-empty)" }
                            View{
                                width: Fill height: Fit flow: Right{ wrap: true } spacing: 6
                                clip_x: false clip_y: false
                                es_load_btn := KitButtonOutline{
                                    height: 28 draw_bg.border_radius: 8.0 text: "ES Loading"
                                }
                                es_noperm_btn := KitButtonOutline{
                                    height: 28 draw_bg.border_radius: 8.0 text: "ES NoPerm"
                                }
                                es_filt_btn := KitButtonOutline{
                                    height: 28 draw_bg.border_radius: 8.0 text: "ES Filtered"
                                }
                                es_err_btn := KitButtonOutline{
                                    height: 28 draw_bg.border_radius: 8.0 text: "ES Error"
                                }
                            }
                            empty_status := KitLabelCaption{ text: "EmptyMode: FilteredEmpty · Load: false · Acts: 0" }
                        }
                    }

                    KitDivider{}

                    View{
                        width: Fill height: 20 flow: Right align: Align{ y: 0.5 } spacing: 14
                        badge_clicks_status := KitLabelCaption{ text: "BadgeClicks: 0" }
                        alert_act_status := KitLabelCaption{ text: "AlertActs: 0" }
                        alert_dis_status := KitLabelCaption{ text: "AlertDismiss: 0" }
                        alert_wrap_status := KitLabelCaption{ text: "NarrowWrapped: true" }
                        prog_mode_status := KitLabelCaption{ text: "ProgMode: Indet" }
                    }
                    View{
                        width: Fill height: 20 flow: Right align: Align{ y: 0.5 } spacing: 14
                        toast_vis_status := KitLabelCaption{ text: "ToastVis: 0" }
                        toast_pend_status := KitLabelCaption{ text: "ToastPend: 0" }
                        toast_pause_status := KitLabelCaption{ text: "ToastPaused: false" }
                        toast_rem_status := KitLabelCaption{ text: "ToastT1Ms: none" }
                        toast_dis_status := KitLabelCaption{ text: "ToastRemoved: 0" }
                        toast_act_status := KitLabelCaption{ text: "ToastActs: 0" }
                        toast_timer_status := KitLabelCaption{ text: "ToastTimer: false" }
                    }

                    toaster := KitToast{
                        max_visible: 2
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
    badge_clicks: usize,
    #[rust]
    alert_acts: usize,
    #[rust]
    alert_dismiss: usize,
    #[rust]
    toast_removed: usize,
    #[rust]
    toast_acts: usize,
    #[rust]
    empty_acts: usize,
}

impl App {
    fn refresh_status(&mut self, cx: &mut Cx) {
        self.ui
            .label(cx, ids!(badge_clicks_status))
            .set_text(cx, &format!("BadgeClicks: {}", self.badge_clicks));
        self.ui
            .label(cx, ids!(alert_act_status))
            .set_text(cx, &format!("AlertActs: {}", self.alert_acts));
        self.ui
            .label(cx, ids!(alert_dis_status))
            .set_text(cx, &format!("AlertDismiss: {}", self.alert_dismiss));
        let wrapped = self.ui.kit_alert(cx, ids!(al_narrow)).is_action_wrapped();
        self.ui
            .label(cx, ids!(alert_wrap_status))
            .set_text(cx, &format!("NarrowWrapped: {wrapped}"));

        let prog = self.ui.kit_progress(cx, ids!(prog_main));
        let prog_mode = if prog.is_indeterminate() {
            if prog.is_reduced_motion() {
                "IndetRM".to_owned()
            } else {
                "Indet".to_owned()
            }
        } else {
            format!("Det({})", prog.value().unwrap_or(0.0) as u32)
        };
        self.ui
            .label(cx, ids!(prog_mode_status))
            .set_text(cx, &format!("ProgMode: {prog_mode}"));

        let toaster = self.ui.kit_toast(cx, ids!(toaster));
        self.ui
            .label(cx, ids!(toast_vis_status))
            .set_text(cx, &format!("ToastVis: {}", toaster.visible_count()));
        self.ui
            .label(cx, ids!(toast_pend_status))
            .set_text(cx, &format!("ToastPend: {}", toaster.pending_count()));
        self.ui
            .label(cx, ids!(toast_pause_status))
            .set_text(cx, &format!("ToastPaused: {}", toaster.is_paused()));
        let t1_ms = toaster
            .remaining_ms("t1")
            .map_or_else(|| "none".to_owned(), |ms| ms.to_string());
        self.ui
            .label(cx, ids!(toast_rem_status))
            .set_text(cx, &format!("ToastT1Ms: {t1_ms}"));
        self.ui
            .label(cx, ids!(toast_dis_status))
            .set_text(cx, &format!("ToastRemoved: {}", self.toast_removed));
        self.ui
            .label(cx, ids!(toast_act_status))
            .set_text(cx, &format!("ToastActs: {}", self.toast_acts));
        self.ui
            .label(cx, ids!(toast_timer_status))
            .set_text(cx, &format!("ToastTimer: {}", toaster.is_timer_active()));

        let es = self.ui.kit_empty_state(cx, ids!(empty_main));
        self.ui.label(cx, ids!(empty_status)).set_text(
            cx,
            &format!(
                "EmptyMode: {:?} · Load: {} · Acts: {}",
                es.kind(),
                es.is_loading(),
                self.empty_acts
            ),
        );
    }

    fn enqueue_burst(&mut self, cx: &mut Cx) {
        let toaster = self.ui.kit_toast(cx, ids!(toaster));
        let _ = toaster.show(
            cx,
            ToastSpec::new("t1", "Project created")
                .with_tone(ToastTone::Success)
                .with_description("Workspace acme-cloud ready.")
                .with_action("Undo")
                .with_duration_ms(1_000),
        );
        let _ = toaster.show(
            cx,
            ToastSpec::new("t2", "Quota at 85%")
                .with_tone(ToastTone::Warning)
                .with_duration_ms(2_000),
        );
        let _ = toaster.show(
            cx,
            ToastSpec::new("t3", "Queued replica #3")
                .with_tone(ToastTone::Info)
                .with_duration_ms(1_500),
        );
        let _ = toaster.show(
            cx,
            ToastSpec::new("t4", "Queued replica #4")
                .with_tone(ToastTone::Destructive)
                .with_duration_ms(1_500),
        );
        self.refresh_status(cx);
    }

    fn reset_all(&mut self, cx: &mut Cx) {
        self.badge_clicks = 0;
        self.alert_acts = 0;
        self.alert_dismiss = 0;
        self.toast_removed = 0;
        self.toast_acts = 0;
        self.ui.widget(cx, ids!(al_ok)).set_visible(cx, true);
        self.ui.widget(cx, ids!(al_narrow)).set_visible(cx, true);
        self.ui
            .kit_alert(cx, ids!(al_narrow))
            .set_font_scale(cx, 1.0);
        self.ui
            .kit_switch(cx, ids!(scale_200_sw))
            .set_checked(cx, false);
        let prog = self.ui.kit_progress(cx, ids!(prog_main));
        prog.set_reduced_motion(cx, false);
        prog.set_value(cx, 40.0);
        self.ui
            .kit_switch(cx, ids!(reduced_motion_sw))
            .set_checked(cx, false);
        self.ui
            .kit_switch(cx, ids!(auto_timer_sw))
            .set_checked(cx, true);
        let toaster = self.ui.kit_toast(cx, ids!(toaster));
        toaster.set_auto_timer(cx, true);
        toaster.teardown(cx);
        self.empty_acts = 0;
        let es = self.ui.kit_empty_state(cx, ids!(empty_main));
        es.set_loading(cx, false);
        es.set_kind(cx, EmptyStateKind::FilteredEmpty);
        let focus_ed = self.ui.widget(cx, ids!(focus_editor));
        es.set_focus_return_target(&focus_ed);
        self.refresh_status(cx);
    }
}

impl MatchEvent for App {
    fn handle_startup(&mut self, cx: &mut Cx) {
        let focus_ed = self.ui.widget(cx, ids!(focus_editor));
        self.ui
            .kit_empty_state(cx, ids!(empty_main))
            .set_focus_return_target(&focus_ed);
        self.refresh_status(cx);
    }

    fn handle_actions(&mut self, cx: &mut Cx, actions: &Actions) {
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
        if self.ui.button(cx, ids!(reset_btn)).clicked(actions) {
            self.reset_all(cx);
            return;
        }

        if self.ui.kit_badge(cx, ids!(b_action)).clicked(actions) {
            self.badge_clicks += 1;
            self.refresh_status(cx);
            return;
        }

        let al_ok = self.ui.kit_alert(cx, ids!(al_ok));
        let al_err = self.ui.kit_alert(cx, ids!(al_err));
        let al_narrow = self.ui.kit_alert(cx, ids!(al_narrow));
        if al_ok.action_clicked(actions)
            || al_err.action_clicked(actions)
            || al_narrow.action_clicked(actions)
        {
            self.alert_acts += 1;
            self.refresh_status(cx);
            return;
        }
        if al_ok.dismissed(actions) || al_narrow.dismissed(actions) {
            self.alert_dismiss += 1;
            self.refresh_status(cx);
            return;
        }
        if let Some(s200) = self.ui.kit_switch(cx, ids!(scale_200_sw)).changed(actions) {
            al_narrow.set_font_scale(cx, if s200 { 2.0 } else { 1.0 });
            self.refresh_status(cx);
            return;
        }

        let prog = self.ui.kit_progress(cx, ids!(prog_main));
        if self.ui.button(cx, ids!(prog_40_btn)).clicked(actions) {
            prog.set_value(cx, 40.0);
            self.refresh_status(cx);
            return;
        }
        if self.ui.button(cx, ids!(prog_100_btn)).clicked(actions) {
            prog.set_value(cx, 100.0);
            self.refresh_status(cx);
            return;
        }
        if self.ui.button(cx, ids!(prog_retry_btn)).clicked(actions) {
            prog.set_indeterminate(cx, true);
            self.refresh_status(cx);
            return;
        }
        if let Some(rm) = self
            .ui
            .kit_switch(cx, ids!(reduced_motion_sw))
            .changed(actions)
        {
            prog.set_reduced_motion(cx, rm);
            self.refresh_status(cx);
            return;
        }

        let toaster = self.ui.kit_toast(cx, ids!(toaster));
        if let Some(auto_on) = self.ui.kit_switch(cx, ids!(auto_timer_sw)).changed(actions) {
            toaster.set_auto_timer(cx, auto_on);
            self.refresh_status(cx);
            return;
        }
        if self.ui.button(cx, ids!(toast_burst_btn)).clicked(actions) {
            self.enqueue_burst(cx);
            return;
        }
        if self.ui.button(cx, ids!(toast_dedup_btn)).clicked(actions) {
            let _ = toaster.show(
                cx,
                ToastSpec::new("t1", "Project created (dedup)")
                    .with_tone(ToastTone::Success)
                    .with_action("Undo")
                    .with_duration_ms(1_000),
            );
            self.refresh_status(cx);
            return;
        }
        if self.ui.button(cx, ids!(toast_tick_btn)).clicked(actions) {
            let tick_acts = cx.capture_actions(|cx| {
                let _ = toaster.advance_time_ms(cx, 400);
            });
            self.toast_removed += toaster.dismissed(&tick_acts).len();
            self.refresh_status(cx);
            return;
        }
        if self.ui.button(cx, ids!(toast_race_btn)).clicked(actions) {
            // Same-frame user close + timeout advance MUST remove `t1` strictly once!
            let race_acts = cx.capture_actions(|cx| {
                let _ = toaster.dismiss(cx, "t1");
                let _ = toaster.advance_time_ms(cx, 600);
            });
            self.toast_removed += toaster.dismissed(&race_acts).len();
            self.refresh_status(cx);
            return;
        }
        if toaster.action_clicked(actions).is_some() {
            self.toast_acts += 1;
        }
        let dis = toaster.dismissed(actions);
        if !dis.is_empty() {
            self.toast_removed += dis.len();
            self.refresh_status(cx);
            return;
        }

        let es = self.ui.kit_empty_state(cx, ids!(empty_main));
        if self.ui.button(cx, ids!(es_load_btn)).clicked(actions) {
            es.set_loading(cx, true);
            self.refresh_status(cx);
            return;
        }
        if self.ui.button(cx, ids!(es_noperm_btn)).clicked(actions) {
            es.set_loading(cx, false);
            es.set_kind(cx, EmptyStateKind::NoPermission);
            self.refresh_status(cx);
            return;
        }
        if self.ui.button(cx, ids!(es_filt_btn)).clicked(actions) {
            es.set_loading(cx, false);
            es.set_kind(cx, EmptyStateKind::FilteredEmpty);
            self.refresh_status(cx);
            return;
        }
        if self.ui.button(cx, ids!(es_err_btn)).clicked(actions) {
            es.set_loading(cx, false);
            es.set_kind(cx, EmptyStateKind::Error);
            self.refresh_status(cx);
            return;
        }
        if es.action_triggered(actions).is_some() {
            self.empty_acts += 1;
            self.refresh_status(cx);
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
            key_code: KeyCode::F2,
            ..
        }) = event
        {
            // Trigger burst while keeping focus on `focus_editor` without clicking a button!
            self.enqueue_burst(cx);
            return;
        }
        self.ui.handle_event(cx, event, &mut Scope::empty());
        self.match_event(cx, event);
        if matches!(
            event,
            Event::MouseMove(_)
                | Event::MouseUp(_)
                | Event::KeyUp(_)
                | Event::KeyFocus(_)
                | Event::Timer(_)
        ) {
            self.refresh_status(cx);
        }
    }
}
