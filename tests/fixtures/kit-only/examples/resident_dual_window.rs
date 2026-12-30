//! Resident `K-001`..`K-012` Visual, Fractional-DPI, Outer Halo/Popup Shadow & Dual-Window Audit (`Q`).
//! Uses ONLY resident default `makepad-kit` (`default-features = false`, zero optional features).

pub use makepad_kit::makepad_widgets;
use makepad_kit::prelude::*;

kit_app_main!(App);

script_mod! {
    use mod.prelude.widgets.*
    use mod.kit.*

    startup() do #(App::script_component(vm)){
        ui: Root{
            win_a := Window{
                window.title: "Makepad Kit — Resident Visual & Dual-Window Audit A (Q)"
                window.inner_size: vec2(820, 640)
                pass.clear_color: mod.kit.palette.surface
                body +: {
                    padding: 18
                    flow: Down
                    spacing: 12
                    clip_x: false
                    clip_y: false

                    View{
                        width: Fill height: Fit flow: Right{ wrap: true } align: Align{ y: 0.5 } spacing: 10
                        clip_x: false clip_y: false
                        KitLabelTitle{ text: "Resident Audit Q · Window A" }
                        vr_q := KitDividerVertical{ height: 18.0 }
                        KitIcon{ draw_icon.svg: mod.kit.icons.check a11y_name: "Audit verified" }
                        toggle_theme := KitButtonOutline{
                            height: 28 draw_bg.border_radius: 8.0 text: "Toggle theme"
                        }
                    }

                    hr_q := KitDivider{}

                    // Group 1 + 3 probe strip with generous breathing room around each control
                    // so 3px outer focus halos (`[-3..size+3]`) and popup `shadow-md` can be
                    // sampled directly against pure `surface` pixels on all 4 sides!
                    View{
                        width: Fill height: Fit flow: Right{ wrap: true } align: Align{ y: 0.5 } spacing: 16
                        padding: Inset{ top: 6.0 bottom: 6.0 left: 6.0 right: 6.0 }
                        clip_x: false clip_y: false

                        focus_probe_icon_btn := KitIconButtonOutline{
                            a11y_name: "Focus probe icon"
                            draw_icon.svg: mod.kit.icons.settings
                        }
                        cb_probe := KitCheckBox{
                            text: "Audit scope (Prüfung)"
                        }
                        sw_probe := KitSwitch{
                            text: "Live sync"
                        }
                        sel_a := KitSelect{
                            width: 190.0
                            a11y_name: "Window A region"
                        }
                        tip_wrap := KitTooltip{
                            placement: KitTooltipSide.Bottom
                            text: "多语种提示翻转与双帧零跳动校验 · Multiline tooltip wrap & 45° diamond arrow check"
                            tip_anchor_btn := KitButtonOutline{
                                height: 28 draw_bg.border_radius: 8.0 text: "Hover tip"
                            }
                        }
                        open_dlg_a_btn := KitButton{
                            height: 28 draw_bg.border_radius: 8.0 text: "Open Dialog A"
                        }
                    }

                    // Group 2: Field + long translated multi-line error + label_before Switch
                    q_field := KitField{
                        width: Fill
                        label: "Deployment identifier · 部署标识符"
                        required: true
                        error: "长译文错误校验：标识符仅允许小写字母与连字符，窄至 320px 时自动折行且不压缩 32px 编辑框 (Ungültiger Bezeichner im schmalen Fenster)."
                        input +: {
                            empty_text: "prod-cluster-01"
                        }
                    }

                    sw_before_q := KitSwitch{
                        width: Fill
                        label_before: true
                        checked: true
                        text: "右侧胶囊不越界 · Capsule stays inside right padding at 320px"
                    }

                    q_status_a := KitLabelCaption{
                        width: Fill
                        text: "WinA: ready"
                    }

                    dlg_a := KitDialog{
                        title: "Window A Rollout Confirmation"
                        description: "Bottom input 3px focus halo must remain unclipped above footer tray."
                        confirm_text: "Confirm"
                        cancel_text: "Cancel"
                        card +: {
                            body +: {
                                spacing: 12.0
                                dlg_sel_a := KitSelect{
                                    width: Fill
                                    a11y_name: "Modal target region"
                                }
                                dlg_bottom_input := KitTextInput{
                                    width: Fill
                                    a11y_name: "Bottom halo input"
                                    empty_text: "Bottom focus ring check..."
                                }
                            }
                        }
                    }

                    host_a := KitHost{}
                }
            }

            win_b := Window{
                window.title: "Makepad Kit — Resident Dual-Window Audit B (Q)"
                window.inner_size: vec2(520, 360)
                pass.clear_color: mod.kit.palette.surface
                body +: {
                    padding: 18
                    flow: Down
                    spacing: 12
                    clip_x: false
                    clip_y: false

                    KitLabelTitle{ text: "Resident Audit Q · Window B (Independent Host)" }
                    KitDivider{}

                    View{
                        width: Fill height: Fit flow: Right align: Align{ y: 0.5 } spacing: 12
                        clip_x: false clip_y: false
                        ping_b_btn := KitButtonOutline{
                            height: 32 text: "Ping Window B"
                        }
                        sel_b := KitSelect{
                            width: 190.0
                            a11y_name: "Window B channel"
                        }
                    }

                    q_status_b := KitLabelCaption{
                        width: Fill
                        text: "WinBPings: 0 · Channel: stable"
                    }

                    host_b := KitHost{}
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
    win_b_pings: usize,
    #[rust]
    win_b_channel: String,
}

impl App {
    fn init_demo(&mut self, cx: &mut Cx) {
        self.win_b_pings = 0;
        self.win_b_channel = "stable".to_owned();

        let opts_a = vec![
            SelectOption::new("us-east", "US East (Primary)"),
            SelectOption::new("eu-central", "EU Central (Failover)"),
            SelectOption::disabled("gov-locked", "GovCloud (Restricted)"),
        ];
        let sel_a = self.ui.kit_select(cx, ids!(sel_a));
        sel_a.set_options(cx, opts_a.clone());
        let _ = sel_a.set_selected_id(cx, "us-east");

        let dlg_sel = self.ui.kit_select(cx, ids!(dlg_sel_a));
        dlg_sel.set_options(cx, opts_a);
        let _ = dlg_sel.set_selected_id(cx, "us-east");

        let opts_b = vec![
            SelectOption::new("stable", "Stable Channel"),
            SelectOption::new("canary", "Canary Channel"),
        ];
        let sel_b = self.ui.kit_select(cx, ids!(sel_b));
        sel_b.set_options(cx, opts_b);
        let _ = sel_b.set_selected_id(cx, "stable");

        self.sync_status(cx);
    }

    fn sync_status(&self, cx: &mut Cx) {
        let reg_a = self
            .ui
            .kit_select(cx, ids!(sel_a))
            .selected_id()
            .unwrap_or_else(|| "none".to_owned());
        self.ui
            .label(cx, ids!(q_status_a))
            .set_text(cx, &format!("WinA: region={reg_a}"));
        self.ui.label(cx, ids!(q_status_b)).set_text(
            cx,
            &format!(
                "WinBPings: {} · Channel: {}",
                self.win_b_pings, self.win_b_channel
            ),
        );
    }

    fn handle_actions(&mut self, cx: &mut Cx, actions: &Actions) {
        if self.ui.button(cx, ids!(toggle_theme)).clicked(actions) {
            let next = match base_theme(cx) {
                BaseTheme::Dark => BaseTheme::Light,
                _ => BaseTheme::Dark,
            };
            set_base_theme(cx, next);
            cx.request_style_reload();
            return;
        }
        if self.ui.button(cx, ids!(open_dlg_a_btn)).clicked(actions) {
            self.ui.kit_dialog(cx, ids!(dlg_a)).open(cx);
            return;
        }
        if self.ui.kit_dialog(cx, ids!(dlg_a)).cancelled(actions)
            || self.ui.kit_dialog(cx, ids!(dlg_a)).confirmed(actions)
        {
            self.ui.kit_dialog(cx, ids!(dlg_a)).close(cx);
            return;
        }
        if self.ui.button(cx, ids!(ping_b_btn)).clicked(actions) {
            self.win_b_pings += 1;
            self.sync_status(cx);
            return;
        }
        if let Some(ch) = self.ui.kit_select(cx, ids!(sel_b)).changed(actions) {
            self.win_b_channel = ch;
            self.sync_status(cx);
            return;
        }
        if self
            .ui
            .kit_select(cx, ids!(sel_a))
            .changed(actions)
            .is_some()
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
            self.init_demo(cx);
        }
        let actions = cx.capture_actions(|cx| {
            self.ui.handle_event(cx, event, &mut Scope::empty());
        });
        if !actions.is_empty() {
            self.handle_actions(cx, &actions);
        }
    }
}
