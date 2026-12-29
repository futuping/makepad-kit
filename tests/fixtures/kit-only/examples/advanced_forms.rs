//! Standalone external consumer exercising v0.2 `forms` controls (`K-013 KitTextArea`,
//! `K-014 KitPasswordInput`, `K-015 KitNumberInput`, `K-016 KitRadioGroup`,
//! `K-017 KitSlider`, `K-018 KitSearchInput`, `K-019 KitComboBox`, `K-020 KitForm`)
//! using only `makepad-kit` with `features = ["forms"]` (no `overlays` dependency required).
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
                window.inner_size: vec2(960, 960)
                pass.clear_color: mod.kit.palette.surface
                body +: {
                    flow: Down
                    padding: Inset{top: 14 left: 24 right: 24 bottom: 14}
                    spacing: 8

                    View{
                        width: Fill height: 32 flow: Right align: Align{y: 0.5} spacing: 12
                        KitLabelTitle{text: "Advanced Forms"}
                        KitDividerVertical{}
                        KitLabelCaption{text: "v0.2 K-013 .. K-020"}
                        View{width: Fill height: 1}
                        form_modal_btn := KitButtonOutline{text: "Form Modal"}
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

                    // K-015 NumberInput + K-016 RadioGroup + K-017 Slider
                    View{
                        width: Fill height: Fit flow: Right spacing: 20
                        clip_x: false clip_y: false

                        View{
                            width: 272 height: Fit flow: Down spacing: 8
                            clip_x: false clip_y: false
                            KitLabel{text: "Quota GiB (number-input/default)"}
                            num_default := KitNumberInput{
                                width: Fill
                                a11y_name: "Quota GiB"
                                has_min: true
                                min: -5.0
                                has_max: true
                                max: 10.0
                                step: 0.1
                                value: 0.0
                            }
                            num_disabled := KitNumberInput{
                                width: Fill
                                a11y_name: "Disabled quota"
                                value: 4.0
                                enabled: false
                            }
                        }

                        View{
                            width: 268 height: Fit flow: Down spacing: 8
                            clip_x: false clip_y: false
                            KitLabel{text: "Billing tier (radio-group/default)"}
                            rg_default := KitRadioGroup{
                                a11y_name: "Billing tier"
                                option_ids: ["tier-a", "tier-locked", "tier-b"]
                                options: ["Standard", "Legacy (Locked)", "Standard"]
                                disabled_ids: ["tier-locked"]
                                selected_id: "tier-a"
                            }
                            rg_all_disabled := KitRadioGroupHorizontal{
                                a11y_name: "Disabled residency"
                                option_ids: ["us", "eu"]
                                options: ["US", "EU"]
                                disabled_ids: ["us", "eu"]
                                selected_id: "us"
                            }
                        }

                        View{
                            width: Fill height: Fit flow: Down spacing: 10
                            clip_x: false clip_y: false
                            KitLabel{text: "Retention days (slider/default)"}
                            sl_default := KitSlider{
                                width: Fill
                                a11y_name: "Retention days"
                                min: 0.0
                                max: 100.0
                                step: 5.0
                                value: 20.0
                            }
                            sl_invalid := KitSlider{
                                width: Fill
                                a11y_name: "Invalid retention"
                                min: 0.0
                                max: 100.0
                                step: 5.0
                                value: 85.0
                                invalid: true
                            }
                            sl_disabled := KitSlider{
                                width: Fill
                                a11y_name: "Disabled retention"
                                min: 0.0
                                max: 100.0
                                step: 5.0
                                value: 50.0
                                enabled: false
                            }
                        }
                    }

                    KitDivider{}

                    // K-019 ComboBox: duplicate labels by stable ID, async B-before-A race, error+retry, modal 3-step Escape
                    View{
                        width: Fill height: Fit flow: Right spacing: 16 align: Align{y: 0.0}
                        clip_x: false clip_y: false

                        View{
                            width: 270 height: Fit flow: Down spacing: 6
                            clip_x: false clip_y: false
                            KitLabel{text: "Owner (combo-box/default)"}
                            cb_default := KitComboBox{
                                width: Fill
                                a11y_name: "Project owner"
                                option_ids: ["u7", "u9", "u-legacy", "u12"]
                                options: ["Lee", "Lee", "Legacy (Disabled)", "陈默"]
                                disabled_ids: ["u-legacy"]
                                selected_id: "u7"
                            }
                        }

                        View{
                            width: 310 height: Fit flow: Down spacing: 6
                            clip_x: false clip_y: false
                            KitLabel{text: "Async directory (combo-box/stale-results)"}
                            cb_async := KitComboBox{
                                width: Fill
                                a11y_name: "Async directory"
                                placeholder: "Search async members..."
                                async_mode: true
                            }
                            View{
                                width: Fill height: 28 flow: Right spacing: 6
                                clip_x: false clip_y: false
                                cb_race_btn := KitButtonOutline{
                                    height: 28
                                    draw_bg.border_radius: 8.0
                                    text: "Combo B<A"
                                }
                                cb_err_btn := KitButtonOutline{
                                    height: 28
                                    draw_bg.border_radius: 8.0
                                    text: "Combo Err"
                                }
                                cb_modal_btn := KitButtonOutline{
                                    height: 28
                                    draw_bg.border_radius: 8.0
                                    text: "Combo Modal"
                                }
                            }
                        }

                        View{
                            width: Fill height: Fit flow: Down spacing: 6
                            clip_x: false clip_y: false
                            KitLabel{text: "Invalid & Disabled"}
                            cb_invalid := KitComboBox{
                                width: Fill
                                a11y_name: "Invalid owner"
                                option_ids: ["missing"]
                                options: ["Unassigned"]
                                selected_id: "missing"
                                invalid: true
                            }
                            cb_disabled := KitComboBox{
                                width: Fill
                                a11y_name: "Disabled owner"
                                option_ids: ["locked"]
                                options: ["Locked root"]
                                selected_id: "locked"
                                enabled: false
                            }
                        }
                    }

                    KitDivider{}

                    // Non-sensitive observable telemetry for automated scenarios (zero plaintext)
                    View{
                        width: Fill height: 20 flow: Right align: Align{y: 0.5} spacing: 14
                        change_status := KitLabelCaption{text: "Changes: 0"}
                        submit_status := KitLabelCaption{text: "Submits: 0"}
                        echo_status := KitLabelCaption{text: "Echoes: 0"}
                        line_status := KitLabelCaption{text: "Lines: 1"}
                        sel_status := KitLabelCaption{text: "SelectedLen: 0"}
                    }
                    View{
                        width: Fill height: 20 flow: Right align: Align{y: 0.5} spacing: 14
                        pw_summary_status := KitLabelCaption{text: "PwSummary: empty"}
                        pw_mode_status := KitLabelCaption{text: "PwMode: Masked"}
                        pw_sel_status := KitLabelCaption{text: "PwSelLen: 0"}
                        srch_draft_status := KitLabelCaption{text: "SrchDrafts: 0"}
                        srch_query_status := KitLabelCaption{text: "SrchQueries: 0"}
                        srch_clear_status := KitLabelCaption{text: "SrchClears: 0"}
                        srch_epoch_status := KitLabelCaption{text: "SrchEpoch: 0"}
                        srch_submit_status := KitLabelCaption{text: "SrchSubmits: 0"}
                    }
                    View{
                        width: Fill height: 20 flow: Right align: Align{y: 0.5} spacing: 14
                        num_val_status := KitLabelCaption{text: "NumVal: 0"}
                        num_draft_status := KitLabelCaption{text: "NumDraft: 0"}
                        num_err_status := KitLabelCaption{text: "NumErr: none"}
                        rg_id_status := KitLabelCaption{text: "RgId: tier-a"}
                        sl_val_status := KitLabelCaption{text: "SlVal: 20"}
                        sl_disp_status := KitLabelCaption{text: "SlDisp: 20"}
                        sl_preview_status := KitLabelCaption{text: "SlPreviews: 0"}
                        sl_commit_status := KitLabelCaption{text: "SlCommits: 0"}
                        sl_cancel_status := KitLabelCaption{text: "SlCanceled: 0"}
                    }
                    View{
                        width: Fill height: 20 flow: Right align: Align{y: 0.5} spacing: 14
                        cb_id_status := KitLabelCaption{text: "CbId: u7"}
                        cb_async_status := KitLabelCaption{text: "CbAsyncState: Idle"}
                        cb_stale_status := KitLabelCaption{text: "CbStale: 0"}
                        cb_retry_status := KitLabelCaption{text: "CbRetries: 0"}
                        cb_clear_status := KitLabelCaption{text: "CbClears: 0"}
                        form_req_status := KitLabelCaption{text: "FormReqs: 0"}
                        form_commit_status := KitLabelCaption{text: "FormCommits: 1"}
                        form_stale_status := KitLabelCaption{text: "FormStale: 0"}
                        form_bad_status := KitLabelCaption{text: "FormFirstBad: none"}
                    }

                    cb_dialog := KitDialog{
                        title: "Assign modal reviewer"
                        confirm_text: "Assign"
                        cancel_text: "Cancel"
                        card +: {
                            body +: {
                                dlg_combo := KitComboBox{
                                    width: Fill
                                    a11y_name: "Modal reviewer"
                                    option_ids: ["r1", "r2"]
                                    options: ["李明 (Li Ming)", "王芳 (Wang Fang)"]
                                }
                            }
                        }
                    }

                    form_dialog := KitDialog{
                        title: "Create project (K-020 Form)"
                        description: "Scrollable form with focus-order validation, single in-flight lock, and zero-echo rollback."
                        dialog_width: 520.0
                        confirm_text: ""
                        cancel_text: ""
                        card +: {
                            width: 520
                            body +: {
                                spacing: 10
                                proj_form := KitForm{
                                    width: Fill
                                    a11y_name: "Create project form"
                                    submit_text: "Save project"
                                    submitting_text: "Saving..."
                                    cancel_text: "Discard form"
                                    body +: {
                                        height: 176
                                        clip_x: false
                                        clip_y: true
                                        scroll_bars: ScrollBars{ show_scroll_x: false show_scroll_y: true }

                                        fm_name := KitField{
                                            label: "Project name"
                                            required: true
                                            text: "Acme Cloud"
                                        }
                                        fm_slug := KitField{
                                            label: "Project handle (`taken` rejects)"
                                            required: true
                                            text: "acme-cloud"
                                        }
                                        fm_region := KitSelect{
                                            width: Fill
                                            a11y_name: "Form region"
                                            option_ids: ["us-east", "eu-legacy", "ap-tokyo"]
                                            options: ["US East", "EU Legacy (Deprecated)", "AP Tokyo"]
                                            disabled_ids: ["eu-legacy"]
                                            selected_id: "eu-legacy"
                                        }
                                        View{ width: Fill height: 110 }
                                        fm_quota := KitNumberInput{
                                            width: Fill
                                            a11y_name: "Form quota GiB"
                                            has_min: true
                                            min: 1.0
                                            has_max: true
                                            max: 100.0
                                            step: 5.0
                                            value: 25.0
                                        }
                                        fm_quota_err := KitFormErrorLabel{ visible: false text: "" }
                                    }
                                }
                                View{
                                    width: Fill height: 28 flow: Right spacing: 6
                                    clip_x: false clip_y: false
                                    fm_prep_offscreen_btn := KitButtonOutline{
                                        height: 28
                                        draw_bg.border_radius: 8.0
                                        text: "Prep Offscreen"
                                    }
                                    fm_hold_sw := KitSwitchSm{
                                        text: "Hold submit"
                                        checked: true
                                    }
                                    fm_reject_btn := KitButtonOutline{
                                        height: 28
                                        draw_bg.border_radius: 8.0
                                        text: "Reject+Stale"
                                    }
                                    fm_resolve_btn := KitButtonOutline{
                                        height: 28
                                        draw_bg.border_radius: 8.0
                                        text: "Resolve OK"
                                    }
                                }
                            }
                        }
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
    #[rust]
    sl_previews: usize,
    #[rust]
    sl_commits: usize,
    #[rust]
    sl_canceled: usize,
    #[rust]
    cb_stale: usize,
    #[rust]
    cb_retries: usize,
    #[rust]
    cb_clears: usize,
    #[rust]
    pending_dlg_combo_ime: bool,
    #[rust]
    form_seeded: bool,
    #[rust]
    form_reqs: usize,
    #[rust]
    form_commits: usize,
    #[rust]
    form_stale: usize,
    #[rust]
    form_first_bad: String,
    #[rust]
    form_pending_ticket: Option<FormSubmitTicket>,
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

        let num = self.ui.kit_number_input(cx, ids!(num_default));
        let num_val = num
            .value()
            .map_or_else(|| "none".to_owned(), |v| format!("{v}"));
        let num_err = match num.last_error() {
            None => "none",
            Some(NumberInputError::Empty) => "Empty",
            Some(NumberInputError::Incomplete) => "Incomplete",
            Some(NumberInputError::InvalidFormat) => "InvalidFormat",
            Some(NumberInputError::OutOfRange { .. }) => "OutOfRange",
        };
        self.ui
            .label(cx, ids!(num_val_status))
            .set_text(cx, &format!("NumVal: {num_val}"));
        self.ui
            .label(cx, ids!(num_draft_status))
            .set_text(cx, &format!("NumDraft: {}", num.draft()));
        self.ui
            .label(cx, ids!(num_err_status))
            .set_text(cx, &format!("NumErr: {num_err}"));

        let rg = self
            .ui
            .kit_radio_group(cx, ids!(rg_default))
            .selected_id()
            .unwrap_or_else(|| "none".to_owned());
        self.ui
            .label(cx, ids!(rg_id_status))
            .set_text(cx, &format!("RgId: {rg}"));

        let sl = self.ui.kit_slider(cx, ids!(sl_default));
        self.ui
            .label(cx, ids!(sl_val_status))
            .set_text(cx, &format!("SlVal: {}", sl.value()));
        self.ui
            .label(cx, ids!(sl_disp_status))
            .set_text(cx, &format!("SlDisp: {}", sl.display_value()));
        self.ui
            .label(cx, ids!(sl_preview_status))
            .set_text(cx, &format!("SlPreviews: {}", self.sl_previews));
        self.ui
            .label(cx, ids!(sl_commit_status))
            .set_text(cx, &format!("SlCommits: {}", self.sl_commits));
        self.ui
            .label(cx, ids!(sl_cancel_status))
            .set_text(cx, &format!("SlCanceled: {}", self.sl_canceled));

        let cb_id = self
            .ui
            .kit_combo_box(cx, ids!(cb_default))
            .selected_id()
            .unwrap_or_else(|| "none".to_owned());
        let cb_async = self.ui.kit_combo_box(cx, ids!(cb_async));
        let async_st = match cb_async.load_state() {
            ComboBoxLoadState::Idle => "Idle",
            ComboBoxLoadState::Loading { .. } => "Loading",
            ComboBoxLoadState::Error { .. } => "Error",
        };
        self.ui
            .label(cx, ids!(cb_id_status))
            .set_text(cx, &format!("CbId: {cb_id}"));
        self.ui
            .label(cx, ids!(cb_async_status))
            .set_text(cx, &format!("CbAsyncState: {async_st}"));
        self.ui
            .label(cx, ids!(cb_stale_status))
            .set_text(cx, &format!("CbStale: {}", self.cb_stale));
        self.ui
            .label(cx, ids!(cb_retry_status))
            .set_text(cx, &format!("CbRetries: {}", self.cb_retries));
        self.ui
            .label(cx, ids!(cb_clear_status))
            .set_text(cx, &format!("CbClears: {}", self.cb_clears));
        self.ui
            .label(cx, ids!(form_req_status))
            .set_text(cx, &format!("FormReqs: {}", self.form_reqs));
        self.ui
            .label(cx, ids!(form_commit_status))
            .set_text(cx, &format!("FormCommits: {}", self.form_commits));
        self.ui
            .label(cx, ids!(form_stale_status))
            .set_text(cx, &format!("FormStale: {}", self.form_stale));
        let bad = if self.form_first_bad.is_empty() {
            "none"
        } else {
            self.form_first_bad.as_str()
        };
        self.ui
            .label(cx, ids!(form_bad_status))
            .set_text(cx, &format!("FormFirstBad: {bad}"));
    }

    fn ensure_form_registered(&mut self, cx: &mut Cx) {
        if self.form_seeded {
            return;
        }
        self.form_seeded = true;
        self.form_commits = 1;
        let form = self.ui.kit_form(cx, ids!(proj_form));
        // Deliberately register `quota` first and `name` last to test focus-order validation!
        form.register_field(
            cx,
            "quota",
            ids!(fm_quota),
            Some(std::rc::Rc::new(|v, _| {
                let parsed = v.trim().parse::<f64>().ok()?;
                (!(1.0..=100.0).contains(&parsed)).then(|| "Quota 1..100 GiB required.".to_owned())
            })),
        );
        form.bind_error_label(cx, "quota", ids!(fm_quota_err));
        form.register_field(cx, "region", ids!(fm_region), None);
        form.register_field(
            cx,
            "slug",
            ids!(fm_slug),
            Some(std::rc::Rc::new(|v, _| {
                let ok = v.len() >= 3
                    && v.chars()
                        .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-');
                (!ok).then(|| "Use 3+ lowercase slug chars.".to_owned())
            })),
        );
        form.register_field(
            cx,
            "name",
            ids!(fm_name),
            Some(std::rc::Rc::new(|v, _| {
                v.trim()
                    .is_empty()
                    .then(|| "Project name is required.".to_owned())
            })),
        );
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
        self.ui
            .kit_number_input(cx, ids!(num_default))
            .set_value(cx, Some(0.0));
        let _ = self
            .ui
            .kit_radio_group(cx, ids!(rg_default))
            .set_selected_id(cx, "tier-a");
        self.ui.kit_slider(cx, ids!(sl_default)).set_value(cx, 20.0);
        let cb_def = self.ui.kit_combo_box(cx, ids!(cb_default));
        cb_def.close(cx);
        let _ = cb_def.set_selected_id(cx, "u7");
        let cb_as = self.ui.kit_combo_box(cx, ids!(cb_async));
        cb_as.close(cx);
        let _ = cb_as.restore_selected_id(cx, "", None);
        self.ui.kit_dialog(cx, ids!(cb_dialog)).close(cx);
        let form = self.ui.kit_form(cx, ids!(proj_form));
        let _ = cx.capture_actions(|cx| {
            let _ = form.cancel(cx);
        });
        self.ui.kit_dialog(cx, ids!(form_dialog)).close(cx);
        self.applying_programmatic = false;
        self.changes = 0;
        self.submits = 0;
        self.echoes = 0;
        self.srch_drafts = 0;
        self.srch_queries = 0;
        self.srch_clears = 0;
        self.srch_submits = 0;
        self.sl_previews = 0;
        self.sl_commits = 0;
        self.sl_canceled = 0;
        self.cb_stale = 0;
        self.cb_retries = 0;
        self.cb_clears = 0;
        self.form_reqs = 0;
        self.form_commits = 1;
        self.form_stale = 0;
        self.form_first_bad.clear();
        self.form_pending_ticket = None;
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
        self.ensure_form_registered(cx);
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

        let num = self.ui.kit_number_input(cx, ids!(num_default));
        if num.draft_changed(actions).is_some()
            || num.committed(actions).is_some()
            || num.rejected(actions).is_some()
        {
            self.refresh_status(cx);
        }

        if self
            .ui
            .kit_radio_group(cx, ids!(rg_default))
            .changed(actions)
            .is_some()
        {
            self.refresh_status(cx);
        }

        let sl = self.ui.kit_slider(cx, ids!(sl_default));
        let mut sl_updated = false;
        if sl.preview(actions).is_some() {
            self.sl_previews += 1;
            sl_updated = true;
        }
        if sl.committed(actions).is_some() {
            self.sl_commits += 1;
            sl_updated = true;
        }
        if sl.cancelled(actions).is_some() {
            self.sl_canceled += 1;
            sl_updated = true;
        }
        if sl_updated {
            self.refresh_status(cx);
        }

        let cb_def = self.ui.kit_combo_box(cx, ids!(cb_default));
        if cb_def.changed(actions).is_some() || cb_def.cleared(actions).is_some() {
            if cb_def.cleared(actions).is_some() {
                self.cb_clears += 1;
            }
            self.refresh_status(cx);
        }

        let cb_async = self.ui.kit_combo_box(cx, ids!(cb_async));
        if self.ui.button(cx, ids!(cb_race_btn)).clicked(actions) {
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
                    vec![
                        SelectOption::new("dir-u7", "Lee (Core)"),
                        SelectOption::new("dir-u9", "Lee (Ops)"),
                    ],
                );
                if cb_async
                    .apply_async_results(
                        cx,
                        &ticket_a,
                        vec![SelectOption::new("stale", "Stale Alpha")],
                    )
                    .is_err()
                {
                    self.cb_stale += 1;
                }
                if cb_async
                    .apply_async_error(cx, &ticket_a, "Stale timeout", true)
                    .is_err()
                {
                    self.cb_stale += 1;
                }
            }
            cb_async.close(cx);
            self.refresh_status(cx);
            return;
        }
        if self.ui.button(cx, ids!(cb_err_btn)).clicked(actions) {
            cb_async.close(cx);
            let mut ticket_opt = None;
            let _ = cx.capture_actions(|cx| {
                ticket_opt = cb_async.open(cx);
            });
            if let Some(ticket) = ticket_opt {
                let _ = cb_async.apply_async_error(cx, &ticket, "Directory timeout", true);
            }
            self.refresh_status(cx);
            return;
        }
        if self.ui.button(cx, ids!(cb_modal_btn)).clicked(actions) {
            self.ui.kit_dialog(cx, ids!(cb_dialog)).open(cx);
            let _ = self.ui.kit_combo_box(cx, ids!(dlg_combo)).open(cx);
            self.refresh_status(cx);
            return;
        }
        if let Some(retry_ticket) = cb_async.retry_requested(actions) {
            self.cb_retries += 1;
            let _ = cb_async.apply_async_results(
                cx,
                &retry_ticket,
                vec![
                    SelectOption::new("dir-u7", "Lee (Recovered)"),
                    SelectOption::new("dir-u12", "陈默 (Recovered)"),
                ],
            );
            self.refresh_status(cx);
            return;
        }
        if let Some(ticket) = cb_async.queried(actions) {
            let _ = cb_async.apply_async_results(
                cx,
                &ticket,
                vec![
                    SelectOption::new("dir-u7", "Lee (Core)"),
                    SelectOption::new("dir-u9", "Lee (Ops)"),
                ],
            );
            self.refresh_status(cx);
            return;
        }
        if cb_async.changed(actions).is_some() || cb_async.cleared(actions).is_some() {
            if cb_async.cleared(actions).is_some() {
                self.cb_clears += 1;
            }
            self.refresh_status(cx);
        }

        self.ensure_form_registered(cx);
        let proj_form = self.ui.kit_form(cx, ids!(proj_form));
        if self.ui.button(cx, ids!(form_modal_btn)).clicked(actions) {
            self.ui.kit_dialog(cx, ids!(form_dialog)).open(cx);
            self.refresh_status(cx);
            return;
        }
        if self
            .ui
            .button(cx, ids!(fm_prep_offscreen_btn))
            .clicked(actions)
        {
            self.applying_programmatic = true;
            self.ui
                .kit_field(cx, ids!(fm_name))
                .input()
                .set_text_reset(cx, "");
            self.ui.widget(cx, ids!(fm_quota)).set_text(cx, "-");
            self.ui
                .view(cx, ids!(proj_form.body))
                .set_scroll_pos(cx, dvec2(0.0, 240.0));
            self.ui.kit_number_input(cx, ids!(fm_quota)).focus(cx);
            self.applying_programmatic = false;
            self.refresh_status(cx);
            return;
        }
        if self.ui.button(cx, ids!(fm_reject_btn)).clicked(actions) {
            if let Some(ticket) = self.form_pending_ticket.take() {
                if let Ok(first_bad) = proj_form.complete_submit_failure(
                    cx,
                    &ticket,
                    Some("Handle conflict in organization.".to_owned()),
                    &[("slug".to_owned(), "Handle already taken.".to_owned())],
                ) {
                    self.form_first_bad = first_bad.unwrap_or_default();
                }
                // Immediately verify that a late duplicate response for `ticket` is rejected!
                if proj_form.complete_submit_success(cx, &ticket).is_err() {
                    self.form_stale += 1;
                }
                self.refresh_status(cx);
            }
            return;
        }
        if self.ui.button(cx, ids!(fm_resolve_btn)).clicked(actions) {
            if let Some(ticket) = self.form_pending_ticket.take() {
                if proj_form.complete_submit_success(cx, &ticket).is_ok() {
                    self.form_commits += 1;
                    self.form_first_bad.clear();
                }
                self.refresh_status(cx);
            }
            return;
        }
        if let Some(ticket) = proj_form.submitted(actions) {
            self.form_reqs += 1;
            self.form_first_bad.clear();
            if self.ui.kit_switch(cx, ids!(fm_hold_sw)).checked() {
                self.form_pending_ticket = Some(ticket);
            } else if proj_form.complete_submit_success(cx, &ticket).is_ok() {
                self.form_commits += 1;
            }
            self.refresh_status(cx);
            return;
        }
        if let Some((first_bad, _)) = proj_form.validation_failed(actions) {
            self.form_first_bad = first_bad;
            self.refresh_status(cx);
            return;
        }
        if proj_form.cancelled(actions).is_some() {
            self.form_pending_ticket = None;
            self.form_first_bad.clear();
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
                KeyCode::F6 => {
                    self.ui.kit_combo_box(cx, ids!(dlg_combo)).focus(cx);
                    self.pending_dlg_combo_ime = true;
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
        if self.pending_dlg_combo_ime && self.ui.kit_combo_box(cx, ids!(dlg_combo)).focused(cx) {
            self.pending_dlg_combo_ime = false;
            let preedit = Event::TextInput(TextInputEvent {
                input: "李".to_owned(),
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
        if matches!(
            event,
            Event::KeyUp(_) | Event::MouseUp(_) | Event::KeyFocus(_)
        ) {
            self.refresh_status(cx);
        }
    }
}
