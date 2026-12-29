//! Standalone external consumer exercising v0.2 `forms` controls (`K-013 KitTextArea`)
//! using only `makepad-kit` with `features = ["forms"]`.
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
                window.title: "Kit v0.2 advanced forms fixture"
                window.inner_size: vec2(780, 640)
                pass.clear_color: mod.kit.palette.surface
                body +: {
                    flow: Down
                    padding: Inset{top: 22 left: 28 right: 28 bottom: 22}
                    spacing: 14

                    View{
                        width: Fill height: 36 flow: Right align: Align{y: 0.5} spacing: 12
                        KitLabelTitle{text: "Advanced Forms"}
                        KitDividerVertical{}
                        KitLabelCaption{text: "v0.2 K-013 TextArea"}
                        View{width: Fill height: 1}
                        reset_btn := KitButtonGhost{text: "Reset"}
                        toggle_theme := KitButtonOutline{text: "Toggle theme"}
                    }

                    KitDivider{}

                    // K-013 TextArea: default multi-line editor + IME / shortcut harness
                    View{
                        width: Fill height: Fit flow: Right spacing: 20
                        View{
                            width: 350 height: Fit flow: Down spacing: 8
                            KitLabel{text: "Release notes (text-area/default)"}
                            ta_default := KitTextArea{
                                width: Fill
                                min_rows: 3
                                a11y_name: "Release notes"
                                empty_text: "Enter multi-line release notes..."
                            }
                            View{
                                width: Fill height: 28 flow: Right align: Align{y: 0.5} spacing: 8
                                normalize_btn := KitButtonOutline{
                                    height: 28
                                    draw_bg.border_radius: 8.0
                                    text: "Normalize"
                                }
                                ime_btn := KitButtonOutline{
                                    height: 28
                                    draw_bg.border_radius: 8.0
                                    text: "IME preedit"
                                }
                                shortcut_sw := KitSwitchSm{
                                    text: "Shortcut submit"
                                    checked: true
                                }
                            }
                        }

                        View{
                            width: Fill height: Fit flow: Down spacing: 10
                            KitLabel{text: "Invalid, Read-only & Disabled"}
                            ta_invalid := KitTextArea{
                                width: Fill
                                min_rows: 2
                                a11y_name: "Invalid mitigation"
                                text: "Missing rollback steps"
                                invalid: true
                            }
                            ta_readonly := KitTextArea{
                                width: Fill
                                min_rows: 2
                                a11y_name: "Read-only policy"
                                text: "只读条款首行\nRead-only line 2"
                                is_read_only: true
                            }
                            ta_disabled := KitTextArea{
                                width: Fill
                                min_rows: 2
                                a11y_name: "Disabled notes"
                                text: "Locked archive"
                                enabled: false
                            }
                        }
                    }

                    KitDivider{}

                    // Non-sensitive observable telemetry for automated scenarios
                    View{
                        width: Fill height: 28 flow: Right align: Align{y: 0.5} spacing: 16
                        change_status := KitLabelCaption{text: "Changes: 0"}
                        submit_status := KitLabelCaption{text: "Submits: 0"}
                        echo_status := KitLabelCaption{text: "Echoes: 0"}
                        line_status := KitLabelCaption{text: "Lines: 1"}
                        sel_status := KitLabelCaption{text: "SelectedLen: 0"}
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
    changes: usize,
    #[rust]
    submits: usize,
    #[rust]
    echoes: usize,
    #[rust]
    applying_programmatic: bool,
    #[rust]
    pending_ime_preedit: bool,
}

impl App {
    fn refresh_status(&mut self, cx: &mut Cx) {
        let ta = self.ui.kit_text_area(cx, ids!(ta_default));
        let txt = ta.text();
        let line_count = if txt.is_empty() {
            1
        } else {
            txt.split('\n').count()
        };
        let sel_chars = ta.selected_text().chars().count();
        self.ui
            .label(cx, ids!(change_status))
            .set_text(cx, &format!("Changes: {}", self.changes));
        self.ui
            .label(cx, ids!(submit_status))
            .set_text(cx, &format!("Submits: {}", self.submits));
        self.ui
            .label(cx, ids!(echo_status))
            .set_text(cx, &format!("Echoes: {}", self.echoes));
        self.ui
            .label(cx, ids!(line_status))
            .set_text(cx, &format!("Lines: {line_count}"));
        self.ui
            .label(cx, ids!(sel_status))
            .set_text(cx, &format!("SelectedLen: {sel_chars}"));
    }

    fn normalize_notes(&mut self, cx: &mut Cx) {
        let ta = self.ui.kit_text_area(cx, ids!(ta_default));
        let current = ta.text();
        let normalized = current.replace(' ', "_");
        self.applying_programmatic = true;
        let _ = ta.sync_external_text(cx, &normalized);
        self.applying_programmatic = false;
        self.refresh_status(cx);
    }

    fn start_ime_preedit(&mut self, cx: &mut Cx) {
        let ta = self.ui.kit_text_area(cx, ids!(ta_default));
        ta.focus(cx);
        self.pending_ime_preedit = true;
    }

    fn inject_ime_preedit(&mut self, cx: &mut Cx) {
        let preedit = Event::TextInput(TextInputEvent {
            input: "甲乙".to_owned(),
            replace_last: true,
            was_paste: false,
            composition: None,
            full_state_sync: None,
            replace_range: None,
        });
        self.ui.handle_event(cx, &preedit, &mut Scope::empty());
        self.refresh_status(cx);
    }

    fn reset_all(&mut self, cx: &mut Cx) {
        self.applying_programmatic = true;
        let ta = self.ui.kit_text_area(cx, ids!(ta_default));
        ta.set_text_reset(cx, "");
        ta.set_submit_on_shortcut(true);
        self.ui
            .kit_switch(cx, ids!(shortcut_sw))
            .set_checked(cx, true);
        self.applying_programmatic = false;
        self.changes = 0;
        self.submits = 0;
        self.echoes = 0;
        self.refresh_status(cx);
    }
}

impl MatchEvent for App {
    fn handle_startup(&mut self, cx: &mut Cx) {
        self.refresh_status(cx);
    }

    fn handle_actions(&mut self, cx: &mut Cx, actions: &Actions) {
        if self.applying_programmatic {
            self.echoes += 1;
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
        if self.ui.button(cx, ids!(reset_btn)).clicked(actions) {
            self.reset_all(cx);
            return;
        }
        if self.ui.button(cx, ids!(normalize_btn)).clicked(actions) {
            self.normalize_notes(cx);
            return;
        }
        if self.ui.button(cx, ids!(ime_btn)).clicked(actions) {
            self.start_ime_preedit(cx);
            return;
        }
        if let Some(on) = self.ui.kit_switch(cx, ids!(shortcut_sw)).changed(actions) {
            self.ui
                .kit_text_area(cx, ids!(ta_default))
                .set_submit_on_shortcut(on);
            self.refresh_status(cx);
            return;
        }

        let ta = self.ui.kit_text_area(cx, ids!(ta_default));
        if ta.changed(actions).is_some() {
            self.changes += 1;
            self.refresh_status(cx);
        }
        if ta.submitted(actions).is_some() {
            self.submits += 1;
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
        if let Event::KeyDown(KeyEvent { key_code, .. }) = event {
            match key_code {
                KeyCode::F2 => {
                    self.normalize_notes(cx);
                    return;
                }
                KeyCode::F3 => {
                    self.start_ime_preedit(cx);
                    return;
                }
                _ => {}
            }
        }
        self.ui.handle_event(cx, event, &mut Scope::empty());
        self.match_event(cx, event);
        if self.pending_ime_preedit && self.ui.kit_text_area(cx, ids!(ta_default)).focused(cx) {
            self.pending_ime_preedit = false;
            self.inject_ime_preedit(cx);
        }
        if matches!(event, Event::KeyUp(_) | Event::MouseUp(_)) {
            self.refresh_status(cx);
        }
    }
}
