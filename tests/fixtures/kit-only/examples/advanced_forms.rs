//! Standalone external consumer exercising v0.2 `forms` controls (`K-013 KitTextArea`,
//! `K-014 KitPasswordInput`, `K-018 KitSearchInput`) using only `makepad-kit` with
//! `features = ["forms"]`.
pub use makepad_kit::makepad_widgets;
use makepad_kit::makepad_widgets::makepad_draw::text::selection::{Cursor, Selection};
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
                window.inner_size: vec2(840, 720)
                pass.clear_color: mod.kit.palette.surface
                body +: {
                    flow: Down
                    padding: Inset{top: 18 left: 24 right: 24 bottom: 18}
                    spacing: 12

                    View{
                        width: Fill height: 34 flow: Right align: Align{y: 0.5} spacing: 12
                        KitLabelTitle{text: "Advanced Forms"}
                        KitDividerVertical{}
                        KitLabelCaption{text: "v0.2 K-013 · K-014 · K-018"}
                        View{width: Fill height: 1}
                        reset_btn := KitButtonGhost{text: "Reset"}
                        toggle_theme := KitButtonOutline{text: "Toggle theme"}
                    }

                    KitDivider{}

                    // K-013 TextArea: default multi-line editor + IME / shortcut harness
                    View{
                        width: Fill height: Fit flow: Right spacing: 20
                        clip_x: false clip_y: false
                        View{
                            width: 350 height: Fit flow: Down spacing: 8
                            clip_x: false clip_y: false
                            KitLabel{text: "Release notes (text-area/default)"}
                            ta_default := KitTextArea{
                                width: Fill
                                min_rows: 3
                                a11y_name: "Release notes"
                                empty_text: "Enter multi-line release notes..."
                            }
                            View{
                                width: Fill height: 28 flow: Right align: Align{y: 0.5} spacing: 8
                                clip_x: false clip_y: false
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
                            clip_x: false clip_y: false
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

                    // K-014 PasswordInput + K-018 SearchInput
                    View{
                        width: Fill height: Fit flow: Right spacing: 20
                        clip_x: false clip_y: false
                        View{
                            width: 380 height: Fit flow: Down spacing: 8
                            clip_x: false clip_y: false
                            KitLabel{text: "API secret (password-input/default)"}
                            pw_default := KitPasswordInput{
                                width: Fill
                                a11y_name: "API secret"
                                empty_text: "Enter synthetic token..."
                            }
                            View{
                                width: Fill height: 32 flow: Right align: Align{y: 0.5} spacing: 8
                                clip_x: false clip_y: false
                                pw_emoji_sel_btn := KitButtonOutline{
                                    height: 28
                                    draw_bg.border_radius: 8.0
                                    text: "Select PW Emoji"
                                }
                                pw_invalid := KitPasswordInput{
                                    width: Fill
                                    a11y_name: "Invalid secret"
                                    text: "sample_err"
                                    invalid: true
                                }
                            }
                            pw_disabled := KitPasswordInput{
                                width: Fill
                                a11y_name: "Disabled secret"
                                text: "revoked_01"
                                enabled: false
                            }
                        }

                        View{
                            width: Fill height: Fit flow: Down spacing: 8
                            clip_x: false clip_y: false
                            KitLabel{text: "Member search (search-input/default)"}
                            srch_default := KitSearchInput{
                                width: Fill
                                a11y_name: "Member search"
                                empty_text: "Search members..."
                            }
                            View{
                                width: Fill height: 32 flow: Right align: Align{y: 0.5} spacing: 8
                                clip_x: false clip_y: false
                                srch_ime_btn := KitButtonOutline{
                                    height: 28
                                    draw_bg.border_radius: 8.0
                                    text: "Search IME"
                                }
                                srch_invalid := KitSearchInput{
                                    width: Fill
                                    a11y_name: "Invalid search"
                                    text: "owner:["
                                    invalid: true
                                }
                            }
                            srch_disabled := KitSearchInput{
                                width: Fill
                                a11y_name: "Disabled search"
                                text: "status:archived"
                                enabled: false
                            }
                        }
                    }

                    KitDivider{}

                    // Non-sensitive observable telemetry for automated scenarios (zero plaintext)
                    View{
                        width: Fill height: 22 flow: Right align: Align{y: 0.5} spacing: 14
                        change_status := KitLabelCaption{text: "Changes: 0"}
                        submit_status := KitLabelCaption{text: "Submits: 0"}
                        echo_status := KitLabelCaption{text: "Echoes: 0"}
                        line_status := KitLabelCaption{text: "Lines: 1"}
                        sel_status := KitLabelCaption{text: "SelectedLen: 0"}
                    }
                    View{
                        width: Fill height: 22 flow: Right align: Align{y: 0.5} spacing: 14
                        pw_summary_status := KitLabelCaption{text: "PwSummary: empty"}
                        pw_mode_status := KitLabelCaption{text: "PwMode: Masked"}
                        pw_sel_status := KitLabelCaption{text: "PwSelLen: 0"}
                        srch_draft_status := KitLabelCaption{text: "SrchDrafts: 0"}
                        srch_query_status := KitLabelCaption{text: "SrchQueries: 0"}
                        srch_clear_status := KitLabelCaption{text: "SrchClears: 0"}
                        srch_epoch_status := KitLabelCaption{text: "SrchEpoch: 0"}
                        srch_submit_status := KitLabelCaption{text: "SrchSubmits: 0"}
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
    #[rust]
    pending_srch_ime_preedit: bool,
    #[rust]
    srch_drafts: usize,
    #[rust]
    srch_queries: usize,
    #[rust]
    srch_clears: usize,
    #[rust]
    srch_submits: usize,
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

        let pw = self.ui.kit_password_input(cx, ids!(pw_default));
        let pw_mode = if pw.is_revealed() {
            "Revealed"
        } else {
            "Masked"
        };
        let pw_sel_chars = pw.selected_text().chars().count();
        self.ui
            .label(cx, ids!(pw_summary_status))
            .set_text(cx, &format!("PwSummary: {}", pw.redacted_summary()));
        self.ui
            .label(cx, ids!(pw_mode_status))
            .set_text(cx, &format!("PwMode: {pw_mode}"));
        self.ui
            .label(cx, ids!(pw_sel_status))
            .set_text(cx, &format!("PwSelLen: {pw_sel_chars}"));

        let srch = self.ui.kit_search_input(cx, ids!(srch_default));
        self.ui
            .label(cx, ids!(srch_draft_status))
            .set_text(cx, &format!("SrchDrafts: {}", self.srch_drafts));
        self.ui
            .label(cx, ids!(srch_query_status))
            .set_text(cx, &format!("SrchQueries: {}", self.srch_queries));
        self.ui
            .label(cx, ids!(srch_clear_status))
            .set_text(cx, &format!("SrchClears: {}", self.srch_clears));
        self.ui
            .label(cx, ids!(srch_epoch_status))
            .set_text(cx, &format!("SrchEpoch: {}", srch.query_epoch()));
        self.ui
            .label(cx, ids!(srch_submit_status))
            .set_text(cx, &format!("SrchSubmits: {}", self.srch_submits));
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
        self.ui
            .kit_password_input(cx, ids!(pw_default))
            .set_text_reset(cx, "");
        self.ui
            .kit_password_input(cx, ids!(pw_invalid))
            .set_revealed(cx, false);
        self.ui
            .kit_search_input(cx, ids!(srch_default))
            .set_text_reset(cx, "");
        self.applying_programmatic = false;
        self.changes = 0;
        self.submits = 0;
        self.echoes = 0;
        self.srch_drafts = 0;
        self.srch_queries = 0;
        self.srch_clears = 0;
        self.srch_submits = 0;
        self.refresh_status(cx);
    }

    fn select_pw_emoji(&mut self, cx: &mut Cx) {
        let pw = self.ui.kit_password_input(cx, ids!(pw_default));
        let txt = self.ui.widget(cx, ids!(pw_default)).text();
        if let Some(start) = txt.find("👩‍💻") {
            let end = start + "👩‍💻".len();
            pw.focus(cx);
            pw.set_selection(
                cx,
                Selection {
                    anchor: Cursor {
                        index: start,
                        prefer_next_row: false,
                    },
                    cursor: Cursor {
                        index: end,
                        prefer_next_row: false,
                    },
                },
            );
        }
        self.refresh_status(cx);
    }

    fn start_srch_ime_preedit(&mut self, cx: &mut Cx) {
        self.ui.kit_search_input(cx, ids!(srch_default)).focus(cx);
        self.pending_srch_ime_preedit = true;
    }

    fn inject_srch_ime_preedit(&mut self, cx: &mut Cx) {
        let preedit = Event::TextInput(TextInputEvent {
            input: "项目".to_owned(),
            replace_last: true,
            was_paste: false,
            composition: None,
            full_state_sync: None,
            replace_range: None,
        });
        let acts = cx.capture_actions(|cx| {
            self.ui.handle_event(cx, &preedit, &mut Scope::empty());
        });
        self.handle_actions(cx, &acts);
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
        if self.ui.button(cx, ids!(pw_emoji_sel_btn)).clicked(actions) {
            self.select_pw_emoji(cx);
            return;
        }
        if self.ui.button(cx, ids!(srch_ime_btn)).clicked(actions) {
            self.start_srch_ime_preedit(cx);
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

        let pw = self.ui.kit_password_input(cx, ids!(pw_default));
        if pw.changed(actions).is_some() || pw.visibility_changed(actions).is_some() {
            self.refresh_status(cx);
        }

        let srch = self.ui.kit_search_input(cx, ids!(srch_default));
        let mut srch_updated = false;
        if srch.draft_changed(actions).is_some() {
            self.srch_drafts += 1;
            srch_updated = true;
        }
        if srch.queried(actions).is_some() {
            self.srch_queries += 1;
            srch_updated = true;
        }
        if srch.cleared(actions).is_some() {
            self.srch_clears += 1;
            srch_updated = true;
        }
        if srch.submitted(actions).is_some() {
            self.srch_submits += 1;
            srch_updated = true;
        }
        if srch_updated {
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
                KeyCode::F4 => {
                    self.select_pw_emoji(cx);
                    return;
                }
                KeyCode::F5 => {
                    self.start_srch_ime_preedit(cx);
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
        if self.pending_srch_ime_preedit
            && self.ui.kit_search_input(cx, ids!(srch_default)).focused(cx)
        {
            self.pending_srch_ime_preedit = false;
            self.inject_srch_ime_preedit(cx);
        }
        if matches!(
            event,
            Event::KeyUp(_) | Event::MouseUp(_) | Event::KeyFocus(_)
        ) {
            self.refresh_status(cx);
        }
    }
}
