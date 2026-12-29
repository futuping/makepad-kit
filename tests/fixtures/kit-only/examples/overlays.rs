//! External consumer scenario for v0.1 Batch D (`KitHost`, `K-010 Select`,
//! `K-011 Tooltip`, `K-012 Dialog`), depending only on `makepad-kit`.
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
                window.inner_size: vec2(780, 560)
                pass.clear_color: mod.kit.palette.surface
                body +: {
                    width: Fill
                    height: Fill
                    flow: Down
                    padding: Inset{top: 4 bottom: 16 left: 20 right: 6}
                    spacing: 16
                    show_bg: true
                    draw_bg.color: mod.kit.palette.surface

                    // Top edge row (y = 4) for Top -> Bottom tooltip flip and Right -> Left flip
                    View{
                        width: Fill height: 34 flow: Right align: Align{y: 0.5} spacing: 10
                        top_tip := KitTooltip{
                            text: "Pinned near top edge"
                            placement: KitTooltipSide.Top
                            top_edge_btn := KitButtonOutline{
                                text: "Top anchor"
                            }
                        }
                        theme_btn := KitButtonOutline{
                            text: "Toggle theme"
                        }
                        hide_anchor_btn := KitButtonOutline{
                            text: "Hide target"
                        }
                        vanish_tip := KitTooltip{
                            text: "Ephemeral anchor tip"
                            placement: KitTooltipSide.Bottom
                            vanish_btn := KitButtonSecondary{
                                text: "Ephemeral target"
                            }
                        }
                        View{width: Fill height: 1}
                        right_tip := KitTooltip{
                            text: "Pinned near right window edge"
                            placement: KitTooltipSide.Right
                            right_edge_btn := KitIconButtonOutline{
                                a11y_name: "Right anchor"
                                draw_icon.svg: mod.kit.icons.info
                            }
                        }
                    }

                    KitDivider{}

                    // K-010 Select: stable ID across option reorder + disabled option rejection
                    View{
                        width: Fill height: Fit flow: Down spacing: 10
                        KitLabelTitle{text: "Select & Option Reorder"}
                        View{
                            width: Fill height: 36 flow: Right align: Align{y: 0.5} spacing: 12
                            region_select := KitSelect{
                                width: 230
                                a11y_name: "Primary region"
                                placeholder: "Choose region"
                                option_ids: ["us-east", "gov-restricted", "eu-central", "ap-tokyo"]
                                options: ["US East", "GovCloud (Unsupported)", "EU Central", "AP Tokyo"]
                                disabled_ids: ["gov-restricted"]
                                selected_id: "us-east"
                            }
                            reorder_btn := KitButtonOutline{
                                text: "Reorder options"
                            }
                            compact_select := KitSelectSm{
                                width: 150
                                a11y_name: "Channel"
                                option_ids: ["stable", "beta"]
                                options: ["Stable", "Beta"]
                                selected_id: "stable"
                            }
                            disabled_select := KitSelect{
                                width: 140
                                a11y_name: "Archived tier"
                                enabled: false
                                option_ids: ["legacy"]
                                options: ["Legacy"]
                                selected_id: "legacy"
                            }
                        }
                    }

                    KitDivider{}

                    // K-012 Dialog + click-through trap button positioned outside the centered 420px card
                    View{
                        width: Fill height: Fit flow: Down spacing: 10
                        KitLabelTitle{text: "Modal Dialog & Backdrop Trap"}
                        View{
                            width: Fill height: 40 flow: Right align: Align{y: 0.5} spacing: 14
                            under_trap_btn := KitButtonSecondary{
                                width: 130
                                text: "Underneath trap"
                            }
                            open_dialog_btn := KitButton{
                                text: "Open dialog"
                            }
                        }
                    }

                    View{width: Fill height: 242}

                    // Bottom edge row for Bottom -> Top tooltip flip
                    View{
                        width: Fill height: 34 flow: Right align: Align{y: 0.5} spacing: 14
                        bottom_tip := KitTooltip{
                            text: "Pinned near bottom edge"
                            placement: KitTooltipSide.Bottom
                            bottom_edge_btn := KitButtonOutline{
                                text: "Bottom anchor"
                            }
                        }
                        KitDividerVertical{}
                        region_status := KitLabel{text: "Region: us-east"}
                        KitDividerVertical{}
                        order_status := KitLabelMuted{text: "Order: Forward"}
                        KitDividerVertical{}
                        dialog_status := KitLabelMuted{text: "Dialog: Closed"}
                        KitDividerVertical{}
                        trap_status := KitLabel{text: "Trap clicks: 0"}
                    }

                    settings_dialog := KitDialog{
                        title: "Environment rollout"
                        description: "Verify modal Tab trapping and two-step Escape unwinding."
                        confirm_text: "Save dialog"
                        cancel_text: "Cancel"
                        card +: {
                            body +: {
                                dlg_env_select := KitSelect{
                                    width: Fill
                                    a11y_name: "Dialog environment"
                                    option_ids: ["staging", "legacy-disabled", "production"]
                                    options: ["Staging", "Legacy (Unsupported)", "Production"]
                                    disabled_ids: ["legacy-disabled"]
                                    selected_id: "staging"
                                }
                                dlg_note_input := KitTextInput{
                                    width: Fill
                                    a11y_name: "Rollout note"
                                    empty_text: "Optional rollout note"
                                }
                                dlg_locked_btn := KitButton{
                                    text: "Locked approval"
                                    enabled: false
                                }
                            }
                        }
                    }

                    // Single unified overlay host per window (second duplicate host intentionally absent;
                    // deduplication is locked in unit tests).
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
    reordered: bool,
    #[rust]
    target_hidden: bool,
    #[rust]
    trap_clicks: usize,
    #[rust]
    selected_region: String,
    #[rust]
    dialog_state: String,
}

impl App {
    fn region_options(reordered: bool) -> Vec<SelectOption> {
        if reordered {
            vec![
                SelectOption::new("sa-east", "South America"),
                SelectOption::new("ap-tokyo", "AP Tokyo"),
                SelectOption::new("eu-central", "EU Central"),
                SelectOption::disabled("gov-restricted", "GovCloud (Unsupported)"),
                SelectOption::new("us-east", "US East"),
            ]
        } else {
            vec![
                SelectOption::new("us-east", "US East"),
                SelectOption::disabled("gov-restricted", "GovCloud (Unsupported)"),
                SelectOption::new("eu-central", "EU Central"),
                SelectOption::new("ap-tokyo", "AP Tokyo"),
            ]
        }
    }

    fn refresh_status(&self, cx: &mut Cx) {
        let region = if self.selected_region.is_empty() {
            "us-east"
        } else {
            self.selected_region.as_str()
        };
        let dialog = if self.dialog_state.is_empty() {
            "Closed"
        } else {
            self.dialog_state.as_str()
        };
        let order = if self.reordered {
            "Reordered"
        } else {
            "Forward"
        };
        self.ui
            .label(cx, ids!(region_status))
            .set_text(cx, &format!("Region: {region}"));
        self.ui
            .label(cx, ids!(order_status))
            .set_text(cx, &format!("Order: {order}"));
        self.ui
            .label(cx, ids!(dialog_status))
            .set_text(cx, &format!("Dialog: {dialog}"));
        self.ui
            .label(cx, ids!(trap_status))
            .set_text(cx, &format!("Trap clicks: {}", self.trap_clicks));
    }
}

impl MatchEvent for App {
    fn handle_startup(&mut self, cx: &mut Cx) {
        self.selected_region = "us-east".to_owned();
        self.dialog_state = "Closed".to_owned();
        self.refresh_status(cx);
    }

    fn handle_actions(&mut self, cx: &mut Cx, actions: &Actions) {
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

        if self.ui.button(cx, ids!(hide_anchor_btn)).clicked(actions) {
            self.target_hidden = !self.target_hidden;
            self.ui
                .widget(cx, ids!(vanish_btn))
                .set_visible(cx, !self.target_hidden);
            return;
        }

        if self.ui.button(cx, ids!(reorder_btn)).clicked(actions) {
            self.reordered = !self.reordered;
            self.ui
                .kit_select(cx, ids!(region_select))
                .set_options(cx, Self::region_options(self.reordered));
            if let Some(cur) = self.ui.kit_select(cx, ids!(region_select)).selected_id() {
                self.selected_region = cur;
            }
            self.refresh_status(cx);
        }

        if let Some(id) = self.ui.kit_select(cx, ids!(region_select)).changed(actions) {
            self.selected_region = id;
            self.refresh_status(cx);
        }

        if self.ui.button(cx, ids!(under_trap_btn)).clicked(actions) {
            self.trap_clicks += 1;
            self.refresh_status(cx);
        }

        if self.ui.button(cx, ids!(open_dialog_btn)).clicked(actions) {
            self.ui.kit_dialog(cx, ids!(settings_dialog)).open(cx);
            self.dialog_state = "Open".to_owned();
            self.refresh_status(cx);
        }

        let dlg = self.ui.kit_dialog(cx, ids!(settings_dialog));
        if dlg.confirmed(actions) {
            let env = self
                .ui
                .kit_select(cx, ids!(dlg_env_select))
                .selected_id()
                .unwrap_or_default();
            self.dialog_state = format!("Saved:{env}");
            self.refresh_status(cx);
        } else if dlg.cancelled(actions) {
            self.dialog_state = "Cancelled".to_owned();
            self.refresh_status(cx);
        } else if dlg.dismissed(actions) {
            self.dialog_state = "Dismissed".to_owned();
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
        if let Event::KeyDown(key) = event {
            if key.key_code == KeyCode::F4 && !key.is_repeat {
                self.target_hidden = !self.target_hidden;
                self.ui
                    .widget(cx, ids!(vanish_btn))
                    .set_visible(cx, !self.target_hidden);
                return;
            }
        }
        self.ui.handle_event(cx, event, &mut Scope::empty());
        self.match_event(cx, event);
    }
}
