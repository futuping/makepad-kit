//! Optional `forms`, `feedback`, `pickers`, and `dropzone` `shadcn/ui Base` pages (`v0.6`):
//! - `K-074 Accordion` (`forms`), `K-075 Collapsible` (`forms`), `K-076 InputGroup` (`forms`),
//!   `K-077 InputOtp` (`forms`), `K-078 NativeSelect` (`forms`), `K-079 Questionnaire` (`forms`),
//!   `K-080 Toggle` (`forms`), `K-081 ToggleGroup` (`forms`)
//! - `K-082 Avatar` (`feedback`), `K-083 Spinner` (`feedback`)
//! - `K-084 Calendar` (`pickers`)
//! - `K-085 Attachment` (`dropzone`)

use makepad_kit::makepad_widgets::*;
#[cfg(any(
    feature = "forms",
    feature = "feedback",
    feature = "pickers",
    feature = "dropzone"
))]
use makepad_kit::prelude::*;

mod forms_ext_script {
    use makepad_kit::makepad_widgets::*;

    #[cfg(feature = "forms")]
    script_mod! {
        use mod.prelude.widgets.*
        use mod.widgets.*
        use mod.kit.*
        use mod.web_ui.*

        mod.web_pages.AccordionPage = FlowView{
            width: Fill height: Fit flow: Down spacing: 22
            ShowcaseFigure{
                PreviewStage{
                    FlowView{
                        width: 480 height: Fit flow: Down spacing: 12
                        shx_acc_hero := KitAccordion{ width: Fill }
                        FlowView{
                            width: Fill height: Fit flow: Right align: Align{ y: 0.5 } spacing: 10
                            shx_acc_multi_sw := KitSwitchSm{ text: "Allow multiple open", checked: false }
                        }
                        shx_acc_status := KitLabelCaption{
                            text: "accordion/default · Mode: Single · Open: [item-1]"
                        }
                    }
                }
                CodeTray{
                    CodeNums{ text: " 1\n 2\n 3\n 4\n 5\n 6" }
                    CodeBody{
                        text: "// Cargo.toml: makepad-kit = { ..., features = [\"forms\"] }\nuse mod.kit.*\n\nKitAccordion{\n    width: Fill\n    multiple: false\n}"
                    }
                }
            }
            H2{ text: "Single, Multiple & Disabled Roving" }
            BodyCopy{
                text: "`KitAccordion` supports `Single` (collapsible or non-collapsible) and `Multiple` disclosure modes with `ArrowUp`/`ArrowDown`/`Home`/`End` keyboard roving that skips disabled sections."
            }
        }

        mod.web_pages.CollapsiblePage = FlowView{
            width: Fill height: Fit flow: Down spacing: 22
            ShowcaseFigure{
                PreviewStage{
                    FlowView{
                        width: 440 height: Fit flow: Down spacing: 12
                        shx_col_hero := KitCollapsible{
                            width: Fill
                            open: false
                            title: "@peduarte starred 3 repositories"
                            summary: "makepad/makepad (Pinned)"
                            col_body +: {
                                KitItemOutline{ title: "futuping/makepad-kit", meta: "Rust · WebGL2" }
                                KitItemOutline{ title: "shadcn-ui/ui", meta: "Design Reference" }
                            }
                        }
                        shx_col_status := KitLabelCaption{
                            text: "collapsible/default · Open: false · Echoes: 0"
                        }
                    }
                }
                CodeTray{
                    CodeNums{ text: " 1\n 2\n 3\n 4\n 5\n 6\n 7" }
                    CodeBody{
                        text: "// Cargo.toml: makepad-kit = { ..., features = [\"forms\"] }\nuse mod.kit.*\n\nKitCollapsible{\n    title: \"@peduarte starred 3 repositories\"\n    summary: \"makepad/makepad (Pinned)\"\n}"
                    }
                }
            }
            H2{ text: "Zero-Echo Programmatic Control" }
            BodyCopy{
                text: "`KitCollapsible` toggles child panels cleanly without unmounting inner state, and `set_open(cx, bool)` updates visibility with zero synthetic `Toggled` echoes."
            }
        }

        mod.web_pages.InputGroupPage = FlowView{
            width: Fill height: Fit flow: Down spacing: 22
            ShowcaseFigure{
                PreviewStage{
                    FlowView{
                        width: 460 height: Fit flow: Down spacing: 12
                        shx_ig_url := KitInputGroup{
                            width: Fill
                            prefix: "https://"
                            suffix: ".makepad.dev"
                            placeholder: "workspace"
                            value: "design-system"
                        }
                        shx_ig_search := KitInputGroup{
                            width: Fill
                            prefix: "USD $"
                            placeholder: "0.00"
                            value: "49.00"
                            button_text: "Apply"
                        }
                        shx_ig_status := KitLabelCaption{
                            text: "input-group/default · Unified 3px focus halo around prefix, input & action addon"
                        }
                    }
                }
                CodeTray{
                    CodeNums{ text: " 1\n 2\n 3\n 4\n 5\n 6\n 7\n 8" }
                    CodeBody{
                        text: "// Cargo.toml: makepad-kit = { ..., features = [\"forms\"] }\nuse mod.kit.*\n\nKitInputGroup{\n    prefix: \"https://\"\n    suffix: \".makepad.dev\"\n    placeholder: \"workspace\"\n}"
                    }
                }
            }
            H2{ text: "Composite Focus Ring & Addon Actions" }
            BodyCopy{
                text: "`KitInputGroup` wraps leading prefixes, `KitTextInput`, trailing unit suffixes, and inline action buttons inside one `DrawKitInputChrome` frame that lights up as a single `shadcn/ui` input group on focus."
            }
        }

        mod.web_pages.InputOtpPage = FlowView{
            width: Fill height: Fit flow: Down spacing: 22
            ShowcaseFigure{
                PreviewStage{
                    FlowView{
                        width: 460 height: Fit flow: Down spacing: 12
                        shx_otp_hero := KitInputOtp{
                            slot_count: 6
                            value: "482"
                        }
                        FlowView{
                            width: Fill height: Fit flow: Right align: Align{ y: 0.5 } spacing: 8
                            shx_otp_paste_btn := KitButtonOutline{
                                height: 28 draw_bg.border_radius: 8.0 text: "Paste '918-204'"
                            }
                            shx_otp_clear_btn := KitButtonOutline{
                                height: 28 draw_bg.border_radius: 8.0 text: "Clear"
                            }
                        }
                        shx_otp_status := KitLabelCaption{
                            text: "input-otp/default · Value: \"482\" (3/6 digits)"
                        }
                    }
                }
                CodeTray{
                    CodeNums{ text: " 1\n 2\n 3\n 4\n 5\n 6" }
                    CodeBody{
                        text: "// Cargo.toml: makepad-kit = { ..., features = [\"forms\"] }\nuse mod.kit.*\n\nKitInputOtp{\n    slot_count: 6\n}"
                    }
                }
            }
            H2{ text: "Separator-Stripping Paste & CJK IME Guard" }
            BodyCopy{
                text: "`KitInputOtp` strips hyphens and spaces when pasting multi-character verification codes (`\"918-204\" -> 918204`), ignores uncommitted IME preedit, and advances/rewinds slots smoothly on typing and `Backspace`."
            }
        }

        mod.web_pages.NativeSelectPage = FlowView{
            width: Fill height: Fit flow: Down spacing: 22
            ShowcaseFigure{
                PreviewStage{
                    FlowView{
                        width: 420 height: Fit flow: Down spacing: 12
                        shx_nsel_hero := KitNativeSelect{ width: 280.0 }
                        FlowView{
                            width: Fill height: Fit flow: Right align: Align{ y: 0.5 } spacing: 10
                            shx_nsel_sm := KitNativeSelectSm{ width: 204.0 }
                            KitNativeSelectSm{ width: 164.0, enabled: false }
                        }
                        shx_nsel_status := KitLabelCaption{
                            text: "native-select/default · Selected: in-progress · OptGroup menu & disabled guard"
                        }
                    }
                }
                CodeTray{
                    CodeNums{ text: " 1\n 2\n 3\n 4\n 5\n 6" }
                    CodeBody{
                        text: "// Cargo.toml: makepad-kit = { ..., features = [\"forms\"] }\nuse mod.kit.*\n\nKitNativeSelect{ width: 260.0 }\nKitNativeSelectSm{ width: 200.0 }\n// Grouped OptGroup popup & keyboard ArrowUp/ArrowDown stepping."
                    }
                }
            }
            H2{ text: "Grouped OptGroup Menu & Keyboard Stepping" }
            BodyCopy{
                text: "`KitNativeSelect` and `KitNativeSelectSm` render `shadcn/ui Base` `1px` input chrome, open an anchored `<optgroup>` menu on click (`Status` / `Archive`), skip disabled option IDs, and support instant `ArrowUp`/`ArrowDown` stepping."
            }
        }

        mod.web_pages.QuestionnairePage = FlowView{
            width: Fill height: Fit flow: Down spacing: 22
            ShowcaseFigure{
                PreviewStage{
                    FlowView{
                        width: 480 height: Fit flow: Down spacing: 12
                        shx_quest_hero := KitQuestionnaire{ width: Fill }
                        shx_quest_status := KitLabelCaption{
                            text: "questionnaire/default · Multi-step single-choice, multi-choice & freeform flow"
                        }
                    }
                }
                CodeTray{
                    CodeNums{ text: " 1\n 2\n 3\n 4\n 5" }
                    CodeBody{
                        text: "// Cargo.toml: makepad-kit = { ..., features = [\"forms\"] }\nuse mod.kit.*\n\nKitQuestionnaire{ width: Fill }\n// Back/Skip/Continue validation & answer summary rollup."
                    }
                }
            }
            H2{ text: "Guided Step Validation & Answer Preservation" }
            BodyCopy{
                text: "`KitQuestionnaire` validates required choices before advancing, preserves previously entered answers across `Back` navigation, supports optional `Skip`, and emits a structured summary on completion."
            }
        }

        mod.web_pages.TogglePage = FlowView{
            width: Fill height: Fit flow: Down spacing: 22
            ShowcaseFigure{
                PreviewStage{
                    FlowView{
                        width: 440 height: Fit flow: Down spacing: 12
                        FlowView{
                            width: Fill height: Fit flow: Right align: Align{ y: 0.5 } spacing: 8
                            shx_tog_bold := KitToggle{ text: "B · Bold", pressed: true }
                            shx_tog_italic := KitToggleOutline{ text: "I · Italic" }
                            shx_tog_sm := KitToggleSm{ text: "Sm" }
                            KitToggle{ text: "Disabled", enabled: false }
                        }
                        shx_tog_status := KitLabelCaption{
                            text: "toggle/default · Role::ToggleButton · Bold: true · Italic: false"
                        }
                    }
                }
                CodeTray{
                    CodeNums{ text: " 1\n 2\n 3\n 4\n 5\n 6" }
                    CodeBody{
                        text: "// Cargo.toml: makepad-kit = { ..., features = [\"forms\"] }\nuse mod.kit.*\n\nKitToggle{ text: \"Bold\", pressed: true }\nKitToggleOutline{ text: \"Italic\" }\nKitToggleSm{ text: \"Sm\" }"
                    }
                }
            }
            H2{ text: "Two-State Pressed Semantics" }
            BodyCopy{
                text: "`KitToggle` exposes `Role::ToggleButton` (`aria-pressed`) with `Default` and `Outline` variants across `Sm`/`Default`/`Lg` sizes and `:focus-visible` keyboard-only halos."
            }
        }

        mod.web_pages.ToggleGroupPage = FlowView{
            width: Fill height: Fit flow: Down spacing: 22
            ShowcaseFigure{
                PreviewStage{
                    FlowView{
                        width: 460 height: Fit flow: Down spacing: 12
                        FlowView{
                            width: Fill height: Fit flow: Right align: Align{ y: 0.5 } spacing: 12
                            shx_tg_align := KitToggleGroupOutline{}
                            shx_tg_multi := KitToggleGroup{ multiple: true }
                        }
                        shx_tg_status := KitLabelCaption{
                            text: "toggle-group/default · Single & Multiple roving ToggleButton clusters"
                        }
                    }
                }
                CodeTray{
                    CodeNums{ text: " 1\n 2\n 3\n 4\n 5" }
                    CodeBody{
                        text: "// Cargo.toml: makepad-kit = { ..., features = [\"forms\"] }\nuse mod.kit.*\n\nKitToggleGroupOutline{}\nKitToggleGroup{ multiple: true }"
                    }
                }
            }
            H2{ text: "Single & Multiple Segmented Toggles" }
            BodyCopy{
                text: "`KitToggleGroup` and `KitToggleGroupOutline` coordinate exclusive or multi-select toggle sets with `ArrowLeft`/`ArrowRight` roving focus."
            }
        }
    }

    #[cfg(not(feature = "forms"))]
    script_mod! {
        use mod.prelude.widgets.*
        use mod.widgets.*
        mod.web_pages.AccordionPage = View{ visible: false }
        mod.web_pages.CollapsiblePage = View{ visible: false }
        mod.web_pages.InputGroupPage = View{ visible: false }
        mod.web_pages.InputOtpPage = View{ visible: false }
        mod.web_pages.NativeSelectPage = View{ visible: false }
        mod.web_pages.QuestionnairePage = View{ visible: false }
        mod.web_pages.TogglePage = View{ visible: false }
        mod.web_pages.ToggleGroupPage = View{ visible: false }
    }
}

mod feedback_ext_script {
    use makepad_kit::makepad_widgets::*;

    #[cfg(feature = "feedback")]
    script_mod! {
        use mod.prelude.widgets.*
        use mod.widgets.*
        use mod.kit.*
        use mod.web_ui.*

        mod.web_pages.AvatarPage = FlowView{
            width: Fill height: Fit flow: Down spacing: 22
            ShowcaseFigure{
                PreviewStage{
                    FlowView{
                        width: 460 height: Fit flow: Down spacing: 14
                        FlowView{
                            width: Fill height: Fit flow: Right align: Align{ y: 0.5 } spacing: 14
                            KitAvatarSm{ name: "shadcn" }
                            KitAvatar{ name: "Claire Lee", status: "online" }
                            KitAvatarLg{ name: "Sofia Davis", status: "busy" }
                            KitAvatarSquare{ name: "Makepad Kit" }
                            KitAvatarGroup{
                                KitAvatar{ name: "Alice Wong", ring: true }
                                KitAvatar{ name: "Bob Chen", ring: true }
                                KitAvatar{ name: "+4", initials_override: "+4", ring: true }
                            }
                        }
                        KitLabelCaption{
                            text: "avatar/default · Grapheme-safe initials fallback, presence dots & AvatarGroup ring stack"
                        }
                    }
                }
                CodeTray{
                    CodeNums{ text: " 1\n 2\n 3\n 4\n 5\n 6" }
                    CodeBody{
                        text: "// Cargo.toml: makepad-kit = { ..., features = [\"feedback\"] }\nuse mod.kit.*\n\nKitAvatar{ name: \"Claire Lee\", status: \"online\" }\nKitAvatarLg{ name: \"Sofia Davis\", status: \"busy\" }\nKitAvatarGroup{ KitAvatar{ name: \"Alice\", ring: true } ... }"
                    }
                }
            }
            H2{ text: "Grapheme-Safe Initials & Presence Badges" }
            BodyCopy{
                text: "`KitAvatar` extracts initials cleanly (`\"Claire Lee\" -> \"CL\"`, `\"Sofia Davis\" -> \"SD\"`), renders circular or rounded-square discs with cutout status dots, and stacks cleanly inside `KitAvatarGroup`."
            }
        }

        mod.web_pages.SpinnerPage = FlowView{
            width: Fill height: Fit flow: Down spacing: 22
            ShowcaseFigure{
                PreviewStage{
                    FlowView{
                        width: 440 height: Fit flow: Down spacing: 14
                        FlowView{
                            width: Fill height: Fit flow: Right align: Align{ y: 0.5 } spacing: 16
                            shx_spin_sm := KitSpinnerSm{}
                            shx_spin_md := KitSpinner{}
                            shx_spin_lg := KitSpinnerLg{}
                            shx_spin_reduce_sw := KitSwitchSm{
                                text: "Reduced motion (0 NextFrame wakeups)"
                                checked: false
                            }
                        }
                        shx_spin_status := KitLabelCaption{
                            text: "spinner/default · 12px / 16px / 24px SDF arc · Reduced motion: false"
                        }
                    }
                }
                CodeTray{
                    CodeNums{ text: " 1\n 2\n 3\n 4\n 5\n 6" }
                    CodeBody{
                        text: "// Cargo.toml: makepad-kit = { ..., features = [\"feedback\"] }\nuse mod.kit.*\n\nKitSpinnerSm{}\nKitSpinner{}\nKitSpinnerLg{ reduced_motion: false }"
                    }
                }
            }
            H2{ text: "Reduced-Motion Idle Guarantee" }
            BodyCopy{
                text: "When `reduced_motion: true`, `KitSpinner` renders a crisp static `270°` progress arc and schedules zero `NextFrame` timers so idle CPU/GPU usage drops to zero."
            }
        }
    }

    #[cfg(not(feature = "feedback"))]
    script_mod! {
        use mod.prelude.widgets.*
        use mod.widgets.*
        mod.web_pages.AvatarPage = View{ visible: false }
        mod.web_pages.SpinnerPage = View{ visible: false }
    }
}

mod calendar_script {
    use makepad_kit::makepad_widgets::*;

    #[cfg(feature = "pickers")]
    script_mod! {
        use mod.prelude.widgets.*
        use mod.widgets.*
        use mod.kit.*
        use mod.web_ui.*

        mod.web_pages.CalendarPage = FlowView{
            width: Fill height: Fit flow: Down spacing: 22
            ShowcaseFigure{
                PreviewStage{
                    FlowView{
                        width: 580 height: Fit flow: Down spacing: 12
                        FlowView{
                            width: Fill height: Fit flow: Right spacing: 14
                            shx_cal_single := KitCalendar{}
                            shx_cal_range := KitCalendarRange{}
                        }
                        FlowView{
                            width: Fill height: Fit flow: Right align: Align{ y: 0.5 } spacing: 10
                            shx_cal_mon_sw := KitSwitchSm{ text: "Monday first (ISO-8601)", checked: false }
                        }
                        shx_cal_status := KitLabelCaption{
                            text: "calendar/default · Single: 2027-01-15 · Range: 2027-01-10 .. 2027-01-18"
                        }
                    }
                }
                CodeTray{
                    CodeNums{ text: " 1\n 2\n 3\n 4\n 5" }
                    CodeBody{
                        text: "// Cargo.toml: makepad-kit = { ..., features = [\"pickers\"] }\nuse mod.kit.*\n\nKitCalendar{}\nKitCalendarRange{ monday_first: true }"
                    }
                }
            }
            H2{ text: "Leap-Year Civil Math & Range Selection" }
            BodyCopy{
                text: "`KitCalendar` and `KitCalendarRange` render an inline `6×7` month grid powered by Howard Hinnant's integer proleptic Gregorian algorithm (`CalendarDate`), supporting single dates, two-click ascending ranges, `WeekStart`, and keyboard arrow navigation."
            }
        }
    }

    #[cfg(not(feature = "pickers"))]
    script_mod! {
        use mod.prelude.widgets.*
        use mod.widgets.*
        mod.web_pages.CalendarPage = View{ visible: false }
    }
}

mod attachment_script {
    use makepad_kit::makepad_widgets::*;

    #[cfg(feature = "dropzone")]
    script_mod! {
        use mod.prelude.widgets.*
        use mod.widgets.*
        use mod.kit.*
        use mod.web_ui.*

        mod.web_pages.AttachmentPage = FlowView{
            width: Fill height: Fit flow: Down spacing: 22
            ShowcaseFigure{
                PreviewStage{
                    FlowView{
                        width: 440 height: Fit flow: Down spacing: 10
                        shx_att_ready := KitAttachment{
                            width: Fill
                            file_id: "design-tokens"
                            filename: "shadcn-base-tokens.json"
                            ext_badge: "JSON"
                            byte_size: 48290
                        }
                        shx_att_up := KitAttachment{
                            width: Fill
                            file_id: "wasm-bundle"
                            filename: "makepad_kit_web_bg.wasm"
                            ext_badge: "WASM"
                            byte_size: 3842560
                            phase_code: 1
                            progress_pct: 68
                        }
                        shx_att_err := KitAttachment{
                            width: Fill
                            file_id: "trace-log"
                            filename: "capture-uncompressed.raw"
                            ext_badge: "RAW"
                            byte_size: 18450944
                            phase_code: 2
                        }
                        shx_att_status := KitLabelCaption{
                            text: "attachment/default · Ready, Uploading (68%), and Failed (Click to retry)"
                        }
                    }
                }
                CodeTray{
                    CodeNums{ text: " 1\n 2\n 3\n 4\n 5\n 6\n 7" }
                    CodeBody{
                        text: "// Cargo.toml: makepad-kit = { ..., features = [\"dropzone\"] }\nuse mod.kit.*\n\nKitAttachment{\n    filename: \"shadcn-base-tokens.json\"\n    ext_badge: \"JSON\"\n    byte_size: 48290\n}"
                    }
                }
            }
            H2{ text: "Upload Progress, Retry & Remove Actions" }
            BodyCopy{
                text: "`KitAttachment` and `KitAttachmentChip` format byte counts (`B`/`KB`/`MB`/`GB`) and expose distinct `Opened`, `RetryRequested`, and `Removed` actions for chat composers and forms."
            }
        }
    }

    #[cfg(not(feature = "dropzone"))]
    script_mod! {
        use mod.prelude.widgets.*
        use mod.widgets.*
        mod.web_pages.AttachmentPage = View{ visible: false }
    }
}

pub fn register_scripts(vm: &mut ScriptVm) {
    forms_ext_script::script_mod(vm);
    feedback_ext_script::script_mod(vm);
    calendar_script::script_mod(vm);
    attachment_script::script_mod(vm);
}

#[derive(Default)]
pub(crate) struct ShadcnFormsFeedbackState;

impl ShadcnFormsFeedbackState {
    pub(crate) fn handle_actions(
        &mut self,
        cx: &mut Cx,
        ui: &WidgetRef,
        actions: &Actions,
    ) -> Option<String> {
        let _ = (&mut *cx, ui, actions);

        #[cfg(feature = "forms")]
        {
            if let Some(multi) = ui.kit_switch(cx, ids!(shx_acc_multi_sw)).changed(actions) {
                let mode = if multi {
                    AccordionMode::Multiple
                } else {
                    AccordionMode::Single
                };
                ui.kit_accordion(cx, ids!(shx_acc_hero))
                    .set_mode(cx, mode, true);
                ui.label(cx, ids!(shx_acc_status))
                    .set_text(cx, &format!("accordion/default · Mode: {mode:?}"));
                return Some(format!("Accordion mode: {mode:?}"));
            }
            if let Some(ids) = ui.kit_accordion(cx, ids!(shx_acc_hero)).changed(actions) {
                ui.label(cx, ids!(shx_acc_status))
                    .set_text(cx, &format!("accordion/default · Open: {ids:?}"));
                return Some(format!("Accordion open: {}", ids.join(",")));
            }
            if let Some(open) = ui.kit_collapsible(cx, ids!(shx_col_hero)).toggled(actions) {
                ui.label(cx, ids!(shx_col_status)).set_text(
                    cx,
                    &format!("collapsible/default · Open: {open} · Echoes: 0"),
                );
                return Some(format!("Collapsible: {open}"));
            }
            if let Some(val) = ui
                .kit_input_group(cx, ids!(shx_ig_search))
                .addon_clicked(actions)
            {
                ui.label(cx, ids!(shx_ig_status)).set_text(
                    cx,
                    &format!("input-group/default · Applied amount: USD ${val}"),
                );
                return Some(format!("InputGroup Apply: ${val}"));
            }
            if ui.button(cx, ids!(shx_otp_paste_btn)).clicked(actions) {
                ui.kit_input_otp(cx, ids!(shx_otp_hero))
                    .set_value(cx, "918-204");
                ui.label(cx, ids!(shx_otp_status)).set_text(
                    cx,
                    "input-otp/default · Pasted \"918-204\" -> \"918204\" (Complete, Echoes: 0)",
                );
                return Some("OTP pasted 918204".to_owned());
            }
            if ui.button(cx, ids!(shx_otp_clear_btn)).clicked(actions) {
                ui.kit_input_otp(cx, ids!(shx_otp_hero)).set_value(cx, "");
                ui.label(cx, ids!(shx_otp_status))
                    .set_text(cx, "input-otp/default · Cleared (0/6 digits)");
                return Some("OTP cleared".to_owned());
            }
            if let Some(code) = ui.kit_input_otp(cx, ids!(shx_otp_hero)).completed(actions) {
                ui.label(cx, ids!(shx_otp_status)).set_text(
                    cx,
                    &format!("input-otp/default · Verified 6-digit code: {code}"),
                );
                return Some(format!("OTP completed: {code}"));
            }
            if let Some(val) = ui.kit_input_otp(cx, ids!(shx_otp_hero)).changed(actions) {
                ui.label(cx, ids!(shx_otp_status)).set_text(
                    cx,
                    &format!(
                        "input-otp/default · Value: {:?} ({}/6 digits)",
                        val,
                        val.len()
                    ),
                );
                return Some(format!("OTP: {val}"));
            }
            if let Some(id) = ui
                .kit_native_select(cx, ids!(shx_nsel_hero))
                .changed(actions)
                .or_else(|| ui.kit_native_select(cx, ids!(shx_nsel_sm)).changed(actions))
            {
                ui.label(cx, ids!(shx_nsel_status))
                    .set_text(cx, &format!("native-select/default · Selected: {id}"));
                return Some(format!("NativeSelect: {id}"));
            }
            if let Some(summary) = ui
                .kit_questionnaire(cx, ids!(shx_quest_hero))
                .completed(actions)
            {
                ui.label(cx, ids!(shx_quest_status)).set_text(
                    cx,
                    &format!(
                        "questionnaire/default · Submitted ({} chars)",
                        summary.len()
                    ),
                );
                return Some("Questionnaire submitted".to_owned());
            }
            if ui
                .kit_toggle(cx, ids!(shx_tog_bold))
                .toggled(actions)
                .is_some()
                || ui
                    .kit_toggle(cx, ids!(shx_tog_italic))
                    .toggled(actions)
                    .is_some()
                || ui
                    .kit_toggle(cx, ids!(shx_tog_sm))
                    .toggled(actions)
                    .is_some()
            {
                let b = ui.kit_toggle(cx, ids!(shx_tog_bold)).is_pressed();
                let i = ui.kit_toggle(cx, ids!(shx_tog_italic)).is_pressed();
                ui.label(cx, ids!(shx_tog_status))
                    .set_text(cx, &format!("toggle/default · Bold: {b} · Italic: {i}"));
                return Some(format!("Toggle B:{b} I:{i}"));
            }
            if let Some(ids) = ui
                .kit_toggle_group(cx, ids!(shx_tg_align))
                .changed(actions)
                .or_else(|| ui.kit_toggle_group(cx, ids!(shx_tg_multi)).changed(actions))
            {
                ui.label(cx, ids!(shx_tg_status))
                    .set_text(cx, &format!("toggle-group/default · Selected: {ids:?}"));
                return Some(format!("ToggleGroup: {}", ids.join(",")));
            }
        }

        #[cfg(feature = "feedback")]
        if let Some(red) = ui.kit_switch(cx, ids!(shx_spin_reduce_sw)).changed(actions) {
            ui.kit_spinner(cx, ids!(shx_spin_sm))
                .set_reduced_motion(cx, red);
            ui.kit_spinner(cx, ids!(shx_spin_md))
                .set_reduced_motion(cx, red);
            ui.kit_spinner(cx, ids!(shx_spin_lg))
                .set_reduced_motion(cx, red);
            ui.label(cx, ids!(shx_spin_status)).set_text(
                cx,
                &format!("spinner/default · 12px / 16px / 24px SDF arc · Reduced motion: {red}"),
            );
            return Some(format!("Spinner reduced_motion: {red}"));
        }

        #[cfg(feature = "pickers")]
        {
            if let Some(mon) = ui.kit_switch(cx, ids!(shx_cal_mon_sw)).changed(actions) {
                ui.kit_calendar(cx, ids!(shx_cal_single))
                    .set_monday_first(cx, mon);
                ui.kit_calendar(cx, ids!(shx_cal_range))
                    .set_monday_first(cx, mon);
                return Some(format!("Calendar monday_first: {mon}"));
            }
            if let Some(d) = ui.kit_calendar(cx, ids!(shx_cal_single)).selected(actions) {
                ui.label(cx, ids!(shx_cal_status))
                    .set_text(cx, &format!("calendar/default · Selected date: {d}"));
                return Some(format!("Calendar: {d}"));
            }
            if let Some(r) = ui
                .kit_calendar(cx, ids!(shx_cal_range))
                .range_changed(actions)
            {
                ui.label(cx, ids!(shx_cal_status)).set_text(
                    cx,
                    &format!("calendar/default · Range: {} .. {}", r.start, r.end),
                );
                return Some(format!("Calendar range: {}..{}", r.start, r.end));
            }
        }

        #[cfg(feature = "dropzone")]
        for att_id in [ids!(shx_att_ready), ids!(shx_att_up), ids!(shx_att_err)] {
            if let Some(act) = ui.kit_attachment(cx, att_id).action(actions) {
                if matches!(act, KitAttachmentAction::RetryRequested(_)) {
                    ui.kit_attachment(cx, ids!(shx_att_err))
                        .set_phase(cx, AttachmentPhase::Ready);
                }
                ui.label(cx, ids!(shx_att_status))
                    .set_text(cx, &format!("attachment/default · Action: {act:?}"));
                return Some(format!("Attachment: {act:?}"));
            }
        }

        None
    }
}
