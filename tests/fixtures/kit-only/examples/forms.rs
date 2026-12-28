//! Standalone external consumer exercising Batch B (`KitTextInput`, `KitField`)
//! and Batch C (`KitCheckBox`, `KitSwitch`) using only `makepad-kit`.
pub use makepad_kit::makepad_widgets;
use makepad_kit::prelude::*;

app_main!(App);

const LONG_ERROR: &str =
    "用户名已被占用，请改用仅包含小写字母、数字和连字符的唯一名称，且不少于三个字符。";

script_mod! {
    use mod.prelude.widgets.*
    use mod.widgets.*
    use mod.kit.*

    startup() do #(App::script_component(vm)){
        ui: Root{
            main_window := Window{
                window.title: "Kit v0.1 forms fixture"
                window.inner_size: vec2(780, 740)
                pass.clear_color: mod.kit.palette.surface
                body +: {
                    flow: Down
                    padding: Inset{top: 22 left: 28 right: 28 bottom: 22}
                    spacing: 14

                    View{
                        width: Fill height: 36 flow: Right align: Align{y: 0.5} spacing: 12
                        KitLabelTitle{text: "Form Controls"}
                        KitDividerVertical{}
                        KitLabelCaption{text: "v0.1 Batch B & C"}
                        View{width: Fill height: 1}
                        toggle_error := KitButtonGhost{text: "Toggle error"}
                        reset_btn := KitButtonGhost{text: "Reset form"}
                        toggle_theme := KitButtonOutline{text: "Toggle theme"}
                    }

                    KitDivider{}

                    // K-006 TextInput: Small (28), Default (32), Large (36), invalid and disabled
                    View{
                        width: Fill height: Fit flow: Right spacing: 12 align: Align{y: 0.5}
                        size_sm := KitTextInputSm{
                            width: 122
                            a11y_name: "Small input"
                            empty_text: "Small 28px"
                        }
                        size_md := KitTextInput{
                            width: 134
                            a11y_name: "Default input"
                            empty_text: "Default 32px"
                        }
                        size_lg := KitTextInputLg{
                            width: 136
                            a11y_name: "Large input"
                            empty_text: "Large 36px"
                        }
                        invalid_input := KitTextInput{
                            width: 122
                            a11y_name: "Invalid input"
                            text: "bad..host"
                            invalid: true
                        }
                        disabled_input := KitTextInput{
                            width: Fill
                            a11y_name: "Disabled input"
                            text: "locked-token"
                            enabled: false
                        }
                    }

                    // Controlled write-back & IME ReturnKey guard harness
                    View{
                        width: Fill height: Fit flow: Right spacing: 12 align: Align{y: 0.5}
                        controlled_input := KitTextInput{
                            width: Fill
                            a11y_name: "Controlled handle"
                            empty_text: "F2 normalizes spaces, F3 starts IME preedit"
                        }
                        normalize_btn := KitButtonOutline{text: "Normalize"}
                        ime_btn := KitButtonOutline{text: "IME preedit"}
                    }

                    KitDivider{text: "FIELDS · 表单字段"}

                    // K-009 Field: narrow wrapping error column + label-click & disabled column
                    View{
                        width: Fill height: Fit flow: Right spacing: 24
                        View{
                            width: 240 height: Fit flow: Down
                            slug_field := KitField{
                                label: "Workspace slug"
                                placeholder: "acme-team"
                                required: true
                                description: "Shown in public workspace URLs."
                                error: #(LONG_ERROR)
                            }
                        }
                        View{
                            width: Fill height: Fit flow: Down spacing: 14
                            note_field := KitField{
                                label: "Release note"
                                placeholder: "v0.1 Batch B"
                                description: "Click the label above to focus its input."
                            }
                            locked_field := KitField{
                                label: "Organization ID"
                                text: "org_01J9KIT"
                                description: "Managed by enterprise SSO."
                                enabled: false
                            }
                        }
                    }

                    KitDivider{}

                    // K-007 CheckBox & K-008 Switch: tri-state, Space/Enter parity & controlled rollback
                    KitDivider{text: "TOGGLES · 选择与开关"}
                    View{
                        width: Fill height: Fit flow: Right spacing: 24
                        View{
                            width: 350 height: Fit flow: Down spacing: 12
                            cb_unchecked := KitCheckBox{
                                text: "Accept terms"
                            }
                            cb_checked := KitCheckBox{
                                text: "Weekly digest"
                                checked: true
                            }
                            cb_mixed := KitCheckBox{
                                text: "Select all scopes"
                                indeterminate: true
                            }
                            cb_rollback := KitCheckBox{
                                text: "Mandatory audit log"
                                checked: true
                            }
                            cb_disabled := KitCheckBox{
                                text: "Archived consent"
                                checked: true
                                enabled: false
                            }
                        }
                        View{
                            width: Fill height: Fit flow: Down spacing: 12
                            sw_default := KitSwitch{
                                text: "Airplane mode"
                            }
                            sw_small := KitSwitchSm{
                                text: "Compact mode"
                                checked: true
                            }
                            allow_2fa := KitCheckBox{
                                text: "Key enrolled"
                            }
                            sw_rejected := KitSwitch{
                                text: "Require hardware key"
                                controlled: true
                            }
                            sw_disabled := KitSwitch{
                                text: "Managed SSO"
                                checked: true
                                enabled: false
                            }
                        }
                    }

                    KitDivider{}

                    View{
                        width: Fill height: 28 flow: Right align: Align{y: 0.5} spacing: 16
                        change_status := KitLabel{text: "Changes: 0"}
                        KitDividerVertical{}
                        submit_status := KitLabel{text: "Submits: 0"}
                        KitDividerVertical{}
                        selection_status := KitLabelMuted{text: "Selected: "}
                        KitDividerVertical{}
                        toggle_status := KitLabelMuted{text: "Toggle: Idle"}
                    }

                    layers := OverlayLayers{}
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
    last_submit: String,
    #[rust]
    show_error: bool,
    #[rust]
    pending_ime_preedit: bool,
    #[rust]
    last_toggle: String,
}

impl App {
    fn refresh_status(&self, cx: &mut Cx) {
        self.ui
            .label(cx, ids!(change_status))
            .set_text(cx, &format!("Changes: {}", self.changes));
        let submit_text = if self.submits == 0 {
            "Submits: 0".to_owned()
        } else {
            format!("Submits: {} · {}", self.submits, self.last_submit)
        };
        self.ui
            .label(cx, ids!(submit_status))
            .set_text(cx, &submit_text);
        let selected = self
            .ui
            .kit_text_input(cx, ids!(controlled_input))
            .selected_text();
        self.ui
            .label(cx, ids!(selection_status))
            .set_text(cx, &format!("Selected: {selected}"));
        let toggle_text = if self.last_toggle.is_empty() {
            "Toggle: Idle".to_owned()
        } else {
            format!("Toggle: {}", self.last_toggle)
        };
        self.ui
            .label(cx, ids!(toggle_status))
            .set_text(cx, &toggle_text);
    }

    fn normalize_controlled(&self, cx: &mut Cx) {
        let widget = self.ui.widget(cx, ids!(controlled_input));
        let normalized = widget.text().replace(' ', "_");
        widget.set_text(cx, &normalized);
        self.refresh_status(cx);
    }

    fn inject_ime_preedit(&mut self, cx: &mut Cx) {
        let preedit = Event::TextInput(TextInputEvent {
            input: "nihao".to_owned(),
            replace_last: true,
            was_paste: false,
            composition: None,
            full_state_sync: None,
            replace_range: None,
        });
        self.ui.handle_event(cx, &preedit, &mut Scope::empty());
        self.match_event(cx, &preedit);
    }

    fn start_ime_preedit(&mut self, cx: &mut Cx) {
        let input = self.ui.kit_text_input(cx, ids!(controlled_input));
        input.set_text_reset(cx, "");
        if input.focused(cx) {
            self.pending_ime_preedit = false;
            self.inject_ime_preedit(cx);
        } else {
            self.pending_ime_preedit = true;
            input.focus(cx);
        }
    }
}

impl MatchEvent for App {
    fn handle_startup(&mut self, cx: &mut Cx) {
        self.show_error = true;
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
        if self.ui.button(cx, ids!(toggle_error)).clicked(actions) {
            self.show_error = !self.show_error;
            let err = if self.show_error { LONG_ERROR } else { "" };
            self.ui.kit_field(cx, ids!(slug_field)).set_error(cx, err);
            return;
        }
        if self.ui.button(cx, ids!(reset_btn)).clicked(actions) {
            self.changes = 0;
            self.submits = 0;
            self.last_submit.clear();
            self.last_toggle.clear();
            self.show_error = true;
            self.ui
                .kit_text_input(cx, ids!(controlled_input))
                .set_text_reset(cx, "");
            let slug = self.ui.kit_field(cx, ids!(slug_field));
            slug.input().set_text_reset(cx, "");
            slug.set_error(cx, LONG_ERROR);
            self.ui
                .kit_field(cx, ids!(note_field))
                .input()
                .set_text_reset(cx, "");
            self.ui
                .kit_check_box(cx, ids!(cb_unchecked))
                .set_checked(cx, false);
            self.ui
                .kit_check_box(cx, ids!(cb_checked))
                .set_checked(cx, true);
            self.ui
                .kit_check_box(cx, ids!(cb_mixed))
                .set_state(cx, CheckBoxState::Mixed);
            self.ui
                .kit_check_box(cx, ids!(cb_rollback))
                .set_checked(cx, true);
            self.ui
                .kit_check_box(cx, ids!(allow_2fa))
                .set_checked(cx, false);
            self.ui
                .kit_switch(cx, ids!(sw_default))
                .set_checked(cx, false);
            self.ui.kit_switch(cx, ids!(sw_small)).set_checked(cx, true);
            self.ui
                .kit_switch(cx, ids!(sw_rejected))
                .set_checked(cx, false);
            self.refresh_status(cx);
            return;
        }
        if self.ui.button(cx, ids!(normalize_btn)).clicked(actions) {
            self.normalize_controlled(cx);
            return;
        }
        if self.ui.button(cx, ids!(ime_btn)).clicked(actions) {
            self.start_ime_preedit(cx);
            return;
        }

        let controlled = self.ui.kit_text_input(cx, ids!(controlled_input));
        if controlled.changed(actions).is_some() {
            self.changes += 1;
            self.refresh_status(cx);
        }
        if let Some((submitted, _)) = controlled.returned(actions) {
            self.submits += 1;
            self.last_submit = submitted;
            self.refresh_status(cx);
        }

        for (id, label) in [
            (ids!(cb_unchecked), "Accept terms"),
            (ids!(cb_checked), "Weekly digest"),
            (ids!(cb_mixed), "Select all scopes"),
            (ids!(allow_2fa), "Key enrolled"),
            (ids!(cb_disabled), "Archived consent"),
        ] {
            if let Some(next) = self.ui.kit_check_box(cx, id).changed(actions) {
                self.last_toggle = format!("{label}={next}");
                self.refresh_status(cx);
            }
        }

        // Application-driven rollback on an uncontrolled CheckBox: refuse unchecking mandatory audit log.
        let rollback_cb = self.ui.kit_check_box(cx, ids!(cb_rollback));
        if let Some(next) = rollback_cb.changed(actions) {
            if !next {
                rollback_cb.set_checked(cx, true);
                self.last_toggle = "RolledBack:audit".to_owned();
            } else {
                self.last_toggle = "Accepted:audit".to_owned();
            }
            self.refresh_status(cx);
        }

        for (id, label) in [
            (ids!(sw_default), "Airplane mode"),
            (ids!(sw_small), "Compact mode"),
            (ids!(sw_disabled), "Managed SSO"),
        ] {
            if let Some(next) = self.ui.kit_switch(cx, id).changed(actions) {
                self.last_toggle = format!("{label}={next}");
                self.refresh_status(cx);
            }
        }

        // Strict controlled Switch: only accept turning on when Key enrolled is checked.
        let sw_rejected = self.ui.kit_switch(cx, ids!(sw_rejected));
        if let Some(next) = sw_rejected.changed(actions) {
            let key_enrolled = self.ui.kit_check_box(cx, ids!(allow_2fa)).checked();
            if next && !key_enrolled {
                self.last_toggle = "Rejected:2FA".to_owned();
            } else {
                sw_rejected.set_checked(cx, next);
                self.last_toggle = format!("Accepted:2FA={next}");
            }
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
                    self.normalize_controlled(cx);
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
        if self.pending_ime_preedit
            && self
                .ui
                .kit_text_input(cx, ids!(controlled_input))
                .focused(cx)
        {
            self.pending_ime_preedit = false;
            self.inject_ime_preedit(cx);
        }
        if matches!(event, Event::KeyUp(_) | Event::MouseUp(_)) {
            self.refresh_status(cx);
        }
    }
}
