//! Documentation pages for optional `forms` components (`K-013`..`K-020`).
use makepad_kit::prelude::*;

#[cfg(feature = "forms")]
script_mod! {
    use mod.prelude.widgets.*
    use mod.widgets.*
    use mod.kit.*
    use mod.web.*
    use mod.web_ui.*

    // K-015 NumberInput (`number-input/default`, `number-input/partial-decimal`)
    mod.web_pages.NumberInputPage = FlowView{
        width: Fill height: Fit flow: Down spacing: 22

        ShowcaseFigure{
            PreviewStage{
                FlowView{
                    width: 400 height: Fit flow: Down spacing: 10
                    num_hero := KitNumberInput{
                        width: Fill
                        a11y_name: "Storage quota GiB"
                        has_min: true
                        min: -5.0
                        has_max: true
                        max: 10.0
                        step: 0.1
                        value: 0.0
                    }
                    FlowView{
                        width: Fill height: Fit flow: Right align: Align{ y: 0.5 } spacing: 8
                        num_hero_status := KitLabelCaption{
                            text: "number-input/default · Committed: 0 · Draft: \"0\""
                        }
                        View{ width: Fill height: 1 }
                        num_add_ten_btn := KitButtonOutline{
                            height: 28
                            draw_bg.border_radius: 8.0
                            text: "+0.1 × 10"
                        }
                    }
                }
            }
            CodeTray{
                CodeNums{ text: " 1\n 2\n 3\n 4\n 5\n 6\n 7\n 8\n 9\n10" }
                CodeBody{
                    text: "// Cargo.toml: makepad-kit = { ..., features = [\"forms\"] }\nuse mod.kit.*\n\nquota := KitNumberInput{\n    width: 280\n    a11y_name: \"Storage quota GiB\"\n    has_min: true min: -5.0\n    has_max: true max: 10.0\n    step: 0.1 value: 0.0\n}"
                }
            }
        }

        H2{ text: "Decimal & Partial Drafts" }
        BodyCopy{
            text: "Intermediate tokens (`-`, `0.`, empty string) remain freely editable in `draft` (`number-input/partial-decimal`) without corrupting the last committed value. Pressing Enter or blurring validates range and finiteness; pressing Escape reverts an invalid draft cleanly."
        }
        ShowcaseFigure{
            PreviewStage{
                FlowView{
                    width: 400 height: Fit flow: Down spacing: 10
                    num_partial := KitNumberInput{
                        width: Fill
                        a11y_name: "Retry backoff seconds"
                        has_min: true
                        min: -10.0
                        has_max: true
                        max: 30.0
                        step: 0.5
                        value: 2.5
                    }
                    FlowView{
                        width: Fill height: Fit flow: Right align: Align{ y: 0.5 } spacing: 8
                        num_minus_draft_btn := KitButtonOutline{
                            height: 28
                            draw_bg.border_radius: 8.0
                            text: "Draft \"-\""
                        }
                        num_revert_btn := KitButtonGhost{
                            height: 28
                            draw_bg.border_radius: 8.0
                            text: "Revert"
                        }
                        View{ width: Fill height: 1 }
                        num_partial_status := KitLabelCaption{
                            text: "Committed: 2.5 · Draft: \"2.5\" · Status: OK"
                        }
                    }
                }
            }
            CodeTray{
                CodeNums{ text: " 1\n 2\n 3\n 4\n 5\n 6" }
                CodeBody{
                    text: "if let Some(val) = num.committed(actions) {\n    // Exact decimal fixed-point value\n}\nif let Some(err) = num.rejected(actions) {\n    // `num.value()` still holds the prior valid number\n}"
                }
            }
        }

        H2{ text: "Controlled & Bounds" }
        BodyCopy{
            text: "Controlled number inputs emit `Committed` intents without mutating until accepted by the host. Disabled and read-only states lock steppers automatically."
        }
        ShowcaseFigure{
            PreviewStage{
                FlowView{
                    width: 400 height: Fit flow: Down spacing: 12
                    num_readonly := KitNumberInput{
                        width: Fill
                        a11y_name: "Pinned protocol version"
                        value: 3.0
                        is_read_only: true
                    }
                    num_disabled := KitNumberInput{
                        width: Fill
                        a11y_name: "Locked shard count"
                        value: 16.0
                        enabled: false
                    }
                }
            }
            CodeTray{
                CodeNums{ text: " 1\n 2" }
                CodeBody{
                    text: "KitNumberInput{ a11y_name: \"Pinned protocol version\" value: 3.0 is_read_only: true }\nKitNumberInput{ a11y_name: \"Locked shard count\" value: 16.0 enabled: false }"
                }
            }
        }
    }

    // K-016 RadioGroup (`radio-group/default`, `radio-group/skip-disabled`)
    mod.web_pages.RadioGroupPage = FlowView{
        width: Fill height: Fit flow: Down spacing: 22

        ShowcaseFigure{
            PreviewStage{
                FlowView{
                    width: 420 height: Fit flow: Down spacing: 12
                    rg_hero := KitRadioGroup{
                        a11y_name: "Compute tier"
                        option_ids: ["starter", "legacy-locked", "enterprise"]
                        options: ["Starter (Shared vCPU)", "Legacy v1 (Unsupported)", "Enterprise (Dedicated)"]
                        disabled_ids: ["legacy-locked"]
                        selected_id: "starter"
                    }
                    rg_hero_status := KitLabelCaption{
                        text: "radio-group/default · SelectedId: \"starter\""
                    }
                }
            }
            CodeTray{
                CodeNums{ text: " 1\n 2\n 3\n 4\n 5\n 6\n 7" }
                CodeBody{
                    text: "plan := KitRadioGroup{\n    a11y_name: \"Compute tier\"\n    option_ids: [\"starter\", \"legacy-locked\", \"enterprise\"]\n    options: [\"Starter (Shared vCPU)\", \"Legacy v1 (Unsupported)\", \"Enterprise (Dedicated)\"]\n    disabled_ids: [\"legacy-locked\"]\n    selected_id: \"starter\"\n}"
                }
            }
        }

        H2{ text: "Disabled Skip & Duplicate Labels" }
        BodyCopy{
            text: "The group registers a single roving Tab stop (`radio-group/skip-disabled`). Arrow keys wrap across enabled items while skipping disabled options, and duplicate display labels remain uniquely addressable by `option.id`. Removing the active option reconciles cleanly with zero echo actions."
        }
        ShowcaseFigure{
            PreviewStage{
                FlowView{
                    width: 420 height: Fit flow: Down spacing: 12
                    rg_dup := KitRadioGroup{
                        a11y_name: "Owner seat"
                        option_ids: ["seat-u7", "seat-locked", "seat-u9"]
                        options: ["Lee (Team Member)", "Archived Seat (Disabled)", "Lee (Team Member)"]
                        disabled_ids: ["seat-locked"]
                        selected_id: "seat-u7"
                    }
                    FlowView{
                        width: Fill height: Fit flow: Right align: Align{ y: 0.5 } spacing: 8
                        rg_drop_active_btn := KitButtonOutline{
                            height: 28
                            draw_bg.border_radius: 8.0
                            text: "Remove selected option"
                        }
                        rg_restore_opts_btn := KitButtonGhost{
                            height: 28
                            draw_bg.border_radius: 8.0
                            text: "Restore all"
                        }
                        View{ width: Fill height: 1 }
                        rg_dup_status := KitLabelCaption{
                            text: "ID: \"seat-u7\" · Echoes: 0"
                        }
                    }
                }
            }
            CodeTray{
                CodeNums{ text: " 1\n 2\n 3\n 4" }
                CodeBody{
                    text: "// Removing the currently selected option falls back to None with 0 Changed echoes:\nrg.set_options(cx, remaining_options);"
                }
            }
        }

        H2{ text: "Horizontal & Disabled" }
        BodyCopy{
            text: "Horizontal groups lay out inline with 16px gaps. Groups where all items are disabled register zero Tab stops so keyboard traversal never deadlocks."
        }
        ShowcaseFigure{
            PreviewStage{
                FlowView{
                    width: 420 height: Fit flow: Down spacing: 14
                    rg_horiz := KitRadioGroupHorizontal{
                        a11y_name: "Density"
                        option_ids: ["compact", "default", "comfortable"]
                        options: ["Compact", "Default", "Comfortable"]
                        selected_id: "default"
                    }
                    rg_all_disabled := KitRadioGroupHorizontal{
                        a11y_name: "Locked residency"
                        option_ids: ["us", "eu"]
                        options: ["US Only", "EU Only"]
                        disabled_ids: ["us", "eu"]
                        selected_id: "us"
                    }
                }
            }
            CodeTray{
                CodeNums{ text: " 1\n 2" }
                CodeBody{
                    text: "KitRadioGroupHorizontal{ option_ids: [\"compact\", \"default\", \"comfortable\"] ... }\nKitRadioGroupHorizontal{ disabled_ids: [\"us\", \"eu\"] ... }"
                }
            }
        }
    }

    // K-017 Slider (`slider/default`, `slider/cancel-drag`)
    mod.web_pages.SliderPage = FlowView{
        width: Fill height: Fit flow: Down spacing: 22

        ShowcaseFigure{
            PreviewStage{
                FlowView{
                    width: 400 height: Fit flow: Down spacing: 10
                    FlowView{
                        width: Fill height: Fit flow: Right align: Align{ y: 0.5 }
                        KitLabel{ text: "Audit retention (days)" }
                        View{ width: Fill height: 1 }
                        sl_hero_val := KitLabelMuted{ text: "30 days" }
                    }
                    sl_hero := KitSlider{
                        width: Fill
                        a11y_name: "Audit retention days"
                        min: 0.0
                        max: 90.0
                        step: 5.0
                        value: 30.0
                    }
                    sl_hero_status := KitLabelCaption{
                        text: "slider/default · Previews: 0 · Commits: 0 · Canceled: 0"
                    }
                }
            }
            CodeTray{
                CodeNums{ text: " 1\n 2\n 3\n 4\n 5\n 6\n 7" }
                CodeBody{
                    text: "retention := KitSlider{\n    width: 320\n    a11y_name: \"Audit retention days\"\n    min: 0.0 max: 90.0\n    step: 5.0 value: 30.0\n}"
                }
            }
        }

        H2{ text: "Single-Commit Drag & Escape" }
        BodyCopy{
            text: "Dragging across 100 pointer moves (`slider/cancel-drag`) updates live `Preview` values while recording zero intermediate commits; releasing commits once, and pressing Escape mid-drag restores the initial value."
        }
        ShowcaseFigure{
            PreviewStage{
                FlowView{
                    width: 400 height: Fit flow: Down spacing: 10
                    sl_tx := KitSlider{
                        width: Fill
                        a11y_name: "Concurrency limit"
                        min: 0.0
                        max: 100.0
                        step: 10.0
                        value: 40.0
                    }
                    sl_tx_status := KitLabelCaption{
                        text: "Display: 40 · Committed: 40 · Commits: 0 · Canceled: 0"
                    }
                }
            }
            CodeTray{
                CodeNums{ text: " 1\n 2\n 3\n 4\n 5\n 6" }
                CodeBody{
                    text: "if let Some(p) = sl.preview(actions) { /* live preview */ }\nif let Some(c) = sl.committed(actions) { /* single history entry */ }\nif let Some(orig) = sl.cancelled(actions) { /* Escape restored orig */ }"
                }
            }
        }

        H2{ text: "Controlled & Degenerate Bounds" }
        BodyCopy{
            text: "Sliders share one quantization rule across track fill, thumb center, and ARIA `RangeValue`, remaining finite even when `min == max` or disabled."
        }
        ShowcaseFigure{
            PreviewStage{
                FlowView{
                    width: 400 height: Fit flow: Down spacing: 12
                    sl_invalid := KitSlider{
                        width: Fill
                        a11y_name: "Over-budget allocation"
                        min: 0.0
                        max: 100.0
                        step: 5.0
                        value: 85.0
                        invalid: true
                    }
                    sl_disabled := KitSlider{
                        width: Fill
                        a11y_name: "Locked baseline"
                        min: 0.0
                        max: 100.0
                        step: 5.0
                        value: 50.0
                        enabled: false
                    }
                }
            }
            CodeTray{
                CodeNums{ text: " 1\n 2" }
                CodeBody{
                    text: "KitSlider{ a11y_name: \"Over-budget allocation\" value: 85.0 invalid: true }\nKitSlider{ a11y_name: \"Locked baseline\" value: 50.0 enabled: false }"
                }
            }
        }
    }

    // K-014 PasswordInput (`password-input/default`, `password-input/reveal-selection`)
    mod.web_pages.PasswordInputPage = FlowView{
        width: Fill height: Fit flow: Down spacing: 22

        ShowcaseFigure{
            PreviewStage{
                FlowView{
                    width: 400 height: Fit flow: Down spacing: 10
                    pw_hero := KitPasswordInput{
                        width: Fill
                        a11y_name: "Synthetic API token"
                        empty_text: "Enter synthetic sample token..."
                    }
                    FlowView{
                        width: Fill height: Fit flow: Right align: Align{ y: 0.5 } spacing: 8
                        pw_hero_status := KitLabelCaption{
                            text: "password-input/default · Summary: empty · Masked · Toggles: 0"
                        }
                        View{ width: Fill height: 1 }
                        pw_seed_btn := KitButtonOutline{
                            height: 28
                            draw_bg.border_radius: 8.0
                            text: "Seed sample"
                        }
                    }
                }
            }
            CodeTray{
                CodeNums{ text: " 1\n 2\n 3\n 4\n 5\n 6\n 7" }
                CodeBody{
                    text: "// Cargo.toml: makepad-kit = { ..., features = [\"forms\"] }\nuse mod.kit.*\n\napi_key := KitPasswordInput{\n    width: 320\n    a11y_name: \"Synthetic API token\"\n    empty_text: \"Enter synthetic sample token...\"\n}"
                }
            }
        }

        H2{ text: "Reveal & Selection" }
        BodyCopy{
            text: "Toggling Show password / Hide password (`password-input/reveal-selection`) preserves the active UTF-8 selection across CJK, spaces, and multi-codepoint ZWJ Emoji while keeping keyboard focus inside the field. Double-clicking masked bullets selects the entire value without leaking internal word boundaries, and moving focus outside automatically re-masks (`mask_on_blur: true`)."
        }
        ShowcaseFigure{
            PreviewStage{
                FlowView{
                    width: 400 height: Fit flow: Down spacing: 10
                    pw_reveal_sel := KitPasswordInput{
                        width: Fill
                        a11y_name: "Synthetic passphrase"
                        text: "Demo 👩‍💻01"
                    }
                    FlowView{
                        width: Fill height: Fit flow: Right align: Align{ y: 0.5 } spacing: 8
                        pw_select_emoji_btn := KitButtonOutline{
                            height: 28
                            draw_bg.border_radius: 8.0
                            text: "Select Emoji span"
                        }
                        pw_reset_btn := KitButtonGhost{
                            height: 28
                            draw_bg.border_radius: 8.0
                            text: "Reset"
                        }
                        View{ width: Fill height: 1 }
                        pw_sel_status := KitLabelCaption{
                            text: "Summary: •••••••• · Masked · SelectedChars: 0"
                        }
                    }
                }
            }
            CodeTray{
                CodeNums{ text: " 1\n 2\n 3\n 4\n 5\n 6" }
                CodeBody{
                    text: "let pw = self.ui.kit_password_input(cx, ids!(pw_reveal_sel));\nif let Some(revealed) = pw.visibility_changed(actions) {\n    // Never emit plaintext in telemetry or logs:\n    let summary = pw.redacted_summary();\n    let _ = (revealed, summary);\n}"
                }
            }
        }

        H2{ text: "Invalid & Read-only" }
        BodyCopy{
            text: "Invalid password inputs render the destructive border and 3px ring while staying masked by default. Disabled password inputs re-mask automatically and skip Tab stops."
        }
        ShowcaseFigure{
            PreviewStage{
                FlowView{
                    width: 400 height: Fit flow: Down spacing: 12
                    pw_invalid := KitPasswordInput{
                        width: Fill
                        a11y_name: "Expired token"
                        text: "sample_00"
                        invalid: true
                    }
                    pw_readonly := KitPasswordInput{
                        width: Fill
                        a11y_name: "Pinned digest"
                        text: "digest_demo_01"
                        is_read_only: true
                    }
                    pw_disabled := KitPasswordInput{
                        width: Fill
                        a11y_name: "Revoked secret"
                        text: "revoked_demo"
                        enabled: false
                    }
                }
            }
            CodeTray{
                CodeNums{ text: " 1\n 2\n 3" }
                CodeBody{
                    text: "KitPasswordInput{ a11y_name: \"Expired token\" invalid: true ... }\nKitPasswordInput{ a11y_name: \"Pinned digest\" is_read_only: true ... }\nKitPasswordInput{ a11y_name: \"Revoked secret\" enabled: false ... }"
                }
            }
        }
    }

    // K-018 SearchInput (`search-input/default`, `search-input/clear-composing`)
    mod.web_pages.SearchInputPage = FlowView{
        width: Fill height: Fit flow: Down spacing: 22

        ShowcaseFigure{
            PreviewStage{
                FlowView{
                    width: 420 height: Fit flow: Down spacing: 10
                    srch_hero := KitSearchInput{
                        width: Fill
                        a11y_name: "Search workspace members"
                        empty_text: "Search members (e.g. Lee, Morgan, Infra)..."
                    }
                    srch_hero_matches := KitLabelMuted{
                        width: Fill
                        text: "Matches (4): Lee (u7) · Lee (u9) · Morgan Chen (u12) · Priya Nair (u15)"
                    }
                    srch_hero_status := KitLabelCaption{
                        text: "search-input/default · Epoch: 0 · ActiveQuery: \"\""
                    }
                }
            }
            CodeTray{
                CodeNums{ text: " 1\n 2\n 3\n 4\n 5\n 6\n 7" }
                CodeBody{
                    text: "// Cargo.toml: makepad-kit = { ..., features = [\"forms\"] }\nuse mod.kit.*\n\nmember_search := KitSearchInput{\n    width: 320\n    a11y_name: \"Search workspace members\"\n    empty_text: \"Search members...\"\n}"
                }
            }
        }

        H2{ text: "IME & Epoch Invalidation" }
        BodyCopy{
            text: "During CJK IME composition (`search-input/clear-composing`), `DraftChanged` updates immediately while `Query` waits until candidate confirmation. Clicking Clear (`×`) or pressing standalone Escape clears the input, retains keyboard focus for immediate re-typing, and increments `epoch` so older in-flight responses are discarded."
        }
        ShowcaseFigure{
            PreviewStage{
                FlowView{
                    width: 420 height: Fit flow: Down spacing: 10
                    srch_ime := KitSearchInput{
                        width: Fill
                        a11y_name: "IME member filter"
                        empty_text: "Filter by name or role..."
                    }
                    FlowView{
                        width: Fill height: Fit flow: Right align: Align{ y: 0.5 } spacing: 8
                        srch_preedit_btn := KitButtonOutline{
                            height: 28
                            draw_bg.border_radius: 8.0
                            text: "Simulate IME preedit"
                        }
                        srch_commit_btn := KitButtonOutline{
                            height: 28
                            draw_bg.border_radius: 8.0
                            text: "Commit candidate"
                        }
                        srch_stale_btn := KitButtonGhost{
                            height: 28
                            draw_bg.border_radius: 8.0
                            text: "Deliver stale epoch"
                        }
                    }
                    srch_ime_status := KitLabelCaption{
                        text: "Drafts: 0 · Queries: 0 · Clears: 0 · Epoch: 0 · IgnoredStale: 0"
                    }
                }
            }
            CodeTray{
                CodeNums{ text: " 1\n 2\n 3\n 4\n 5\n 6\n 7\n 8" }
                CodeBody{
                    text: "let search = self.ui.kit_search_input(cx, ids!(srch_ime));\nif let Some((epoch, query)) = search.queried(actions) {\n    // Only accept async responses where resp.epoch == search.query_epoch()\n}\nif let Some(new_epoch) = search.cleared(actions) {\n    // Focus stays inside `search`; any response < new_epoch is stale\n}"
                }
            }
        }

        H2{ text: "Invalid & Disabled" }
        BodyCopy{
            text: "Read-only and disabled search inputs hide the clear button so non-editable queries cannot be cleared accidentally."
        }
        ShowcaseFigure{
            PreviewStage{
                FlowView{
                    width: 420 height: Fit flow: Down spacing: 12
                    srch_invalid := KitSearchInput{
                        width: Fill
                        a11y_name: "Syntax-checked query"
                        text: "owner:["
                        invalid: true
                    }
                    srch_readonly := KitSearchInput{
                        width: Fill
                        a11y_name: "Locked audit filter"
                        text: "env:production"
                        is_read_only: true
                    }
                    srch_disabled := KitSearchInput{
                        width: Fill
                        a11y_name: "Offline index"
                        text: "status:active"
                        enabled: false
                    }
                }
            }
            CodeTray{
                CodeNums{ text: " 1\n 2\n 3" }
                CodeBody{
                    text: "KitSearchInput{ a11y_name: \"Syntax-checked query\" invalid: true ... }\nKitSearchInput{ a11y_name: \"Locked audit filter\" is_read_only: true ... }\nKitSearchInput{ a11y_name: \"Offline index\" enabled: false ... }"
                }
            }
        }
    }

    // K-013 Textarea (`text-area/default`, `text-area/ime-enter`)
    mod.web_pages.TextareaPage = FlowView{
        width: Fill height: Fit flow: Down spacing: 22

        ShowcaseFigure{
            PreviewStage{
                FlowView{
                    width: 420 height: Fit flow: Down spacing: 10
                    ta_hero := KitTextArea{
                        width: Fill
                        min_rows: 3
                        a11y_name: "Release summary"
                        empty_text: "Describe rollout scope (Cmd/Ctrl+Enter submits)..."
                    }
                    FlowView{
                        width: Fill height: Fit flow: Right align: Align{ y: 0.5 } spacing: 8
                        ta_hero_status := KitLabelCaption{
                            text: "text-area/default · Lines: 1 · Submits: 0"
                        }
                        View{ width: Fill height: 1 }
                        ta_norm_btn := KitButtonOutline{
                            height: 28
                            draw_bg.border_radius: 8.0
                            text: "Trim trailing spaces"
                        }
                    }
                }
            }
            CodeTray{
                CodeNums{ text: " 1\n 2\n 3\n 4\n 5\n 6\n 7\n 8" }
                CodeBody{
                    text: "// Cargo.toml: makepad-kit = { ..., features = [\"forms\"] }\nuse mod.kit.*\n\nnotes := KitTextArea{\n    width: 380\n    min_rows: 3\n    a11y_name: \"Release summary\"\n    empty_text: \"Describe rollout scope...\"\n}"
                }
            }
        }

        H2{ text: "IME & Shortcut Submit" }
        BodyCopy{
            text: "Active CJK IME candidate confirmation (`text-area/ime-enter`) never inserts stray newlines or submits prematurely. Plain Enter inserts `\\n`, while Cmd+Enter (macOS) / Ctrl+Enter (Linux, Windows, Web) emits a single submission intent and suppresses held key-repeats."
        }
        ShowcaseFigure{
            PreviewStage{
                FlowView{
                    width: 420 height: Fit flow: Down spacing: 10
                    ta_ime := KitTextArea{
                        width: Fill
                        min_rows: 4
                        a11y_name: "Release notes draft"
                        text: "Release notes draft 👩‍💻\nPlain Enter inserts a newline; Cmd/Ctrl+Enter submits once."
                    }
                    FlowView{
                        width: Fill height: Fit flow: Right align: Align{ y: 0.5 } spacing: 12
                        ta_shortcut_sw := KitSwitchSm{
                            text: "Cmd/Ctrl+Enter submits"
                            checked: true
                        }
                        View{ width: Fill height: 1 }
                        ta_ime_counts := KitLabelCaption{
                            text: "Changes: 0 · Submits: 0 · Echoes: 0"
                        }
                    }
                }
            }
            CodeTray{
                CodeNums{ text: " 1\n 2\n 3\n 4\n 5\n 6\n 7" }
                CodeBody{
                    text: "let notes = self.ui.kit_text_area(cx, ids!(ta_ime));\nif let Some(draft) = notes.changed(actions) {\n    // Plain Enter inserts '\\n'; active IME Enter only commits preedit\n}\nif let Some((submitted, _mods)) = notes.submitted(actions) {\n    // Explicit Cmd/Ctrl+Enter fires once (key-repeat suppressed)\n}"
                }
            }
        }

        H2{ text: "Invalid, Read-only & Disabled" }
        BodyCopy{
            text: "Invalid textareas render the destructive border and 3px ring. Read-only textareas allow multi-line selection and copying while rejecting edits and shortcut submissions; disabled textareas are skipped by Tab navigation."
        }
        ShowcaseFigure{
            PreviewStage{
                FlowView{
                    width: 420 height: Fit flow: Down spacing: 12
                    ta_invalid := KitTextArea{
                        width: Fill
                        min_rows: 2
                        a11y_name: "Missing rollback plan"
                        text: "Incomplete mitigation steps"
                        invalid: true
                    }
                    ta_readonly := KitTextArea{
                        width: Fill
                        min_rows: 2
                        a11y_name: "Audit policy"
                        text: "Read-only compliance notice: selectable and copyable, non-editable.\nAll audit snapshots are retained for 90 days."
                        is_read_only: true
                    }
                    ta_disabled := KitTextArea{
                        width: Fill
                        min_rows: 2
                        a11y_name: "Archived notes"
                        text: "Archived release notes (skipped by Tab)"
                        enabled: false
                    }
                }
            }
            CodeTray{
                CodeNums{ text: " 1\n 2\n 3" }
                CodeBody{
                    text: "KitTextArea{ a11y_name: \"Missing rollback plan\" invalid: true ... }\nKitTextArea{ a11y_name: \"Audit policy\" is_read_only: true ... }\nKitTextArea{ a11y_name: \"Archived notes\" enabled: false ... }"
                }
            }
        }
    }

    // K-019 Combobox (`combo-box/default`, `combo-box/stale-results`)
    mod.web_pages.ComboboxPage = FlowView{
        width: Fill height: Fit flow: Down spacing: 22

        ShowcaseFigure{
            PreviewStage{
                FlowView{
                    width: 440 height: Fit flow: Down spacing: 10
                    cb_hero := KitComboBox{
                        width: 320
                        a11y_name: "Project owner"
                        placeholder: "Search members..."
                    }
                    FlowView{
                        width: Fill height: Fit flow: Right align: Align{ y: 0.5 } spacing: 10
                        cb_ctrl_sw := KitSwitchSm{
                            text: "Controlled (reject u9)"
                            checked: false
                        }
                        cb_legacy_btn := KitButtonOutline{
                            height: 28
                            draw_bg.border_radius: 8.0
                            text: "Rollback u-legacy"
                        }
                    }
                    cb_hero_status := KitLabelCaption{
                        text: "combo-box/default · Selected: Some(\"u7\") (\"Lee\") · Echoes: 0"
                    }
                }
            }
            CodeTray{
                CodeNums{ text: " 1\n 2\n 3\n 4\n 5\n 6\n 7\n 8\n 9" }
                CodeBody{
                    text: "// Cargo.toml: makepad-kit = { ..., features = [\"forms\"] }\nuse mod.kit.*\n\nowner := KitComboBox{\n    width: 280\n    a11y_name: \"Project owner\"\n    option_ids: [\"u7\", \"u9\", \"u12\"]\n    options: [\"Lee\", \"Lee\", \"Morgan Chen\"]\n}"
                }
            }
        }

        H2{ text: "Async Race & Error Retry" }
        BodyCopy{
            text: "Every async query mints a `(instance_epoch, query_seq, query_text)` ticket (`combo-box/stale-results`). Out-of-order responses (`B` before `A`), stale errors, and stragglers arriving after clear or close are discarded without mutating options or reopening dismissed popups."
        }
        ShowcaseFigure{
            PreviewStage{
                FlowView{
                    width: 440 height: Fit flow: Down spacing: 10
                    cb_async := KitComboBox{
                        width: 320
                        a11y_name: "Async member directory"
                        placeholder: "Type or simulate async queue..."
                        async_mode: true
                    }
                    FlowView{
                        width: Fill height: Fit flow: Right align: Align{ y: 0.5 } spacing: 8
                        cb_sim_ba_btn := KitButtonOutline{
                            height: 28
                            draw_bg.border_radius: 8.0
                            text: "Simulate B before A"
                        }
                        cb_sim_err_btn := KitButtonOutline{
                            height: 28
                            draw_bg.border_radius: 8.0
                            text: "Error + Retry"
                        }
                        cb_sim_empty_btn := KitButtonOutline{
                            height: 28
                            draw_bg.border_radius: 8.0
                            text: "Empty result"
                        }
                    }
                    cb_async_status := KitLabelCaption{
                        text: "combo-box/stale-results · Epoch: 1 · State: Idle · IgnoredStale: 0 · Retries: 0"
                    }
                }
            }
            CodeTray{
                CodeNums{ text: " 1\n 2\n 3\n 4\n 5\n 6\n 7" }
                CodeBody{
                    text: "let dir = self.ui.kit_combo_box(cx, ids!(cb_async));\nif let Some(ticket) = dir.queried(actions) {\n    // Late responses with older `query_seq` or `instance_epoch` return `Err(Stale...)`\n    let _ = dir.apply_async_results(cx, &ticket, results);\n}\nif let Some(retry_ticket) = dir.retry_requested(actions) {\n    let _ = dir.apply_async_results(cx, &retry_ticket, recovered_results);\n}"
                }
            }
        }

        H2{ text: "Invalid & Disabled" }
        BodyCopy{
            text: "Invalid comboboxes display the destructive border and 3px ring. Disabled comboboxes suppress popup expansion, hide the clear action, and are skipped by Tab/Shift+Tab."
        }
        ShowcaseFigure{
            PreviewStage{
                FlowView{
                    width: 420 height: Fit flow: Down spacing: 12
                    cb_invalid := KitComboBox{
                        width: 320
                        a11y_name: "Missing project owner"
                        option_ids: ["unassigned"]
                        options: ["Unassigned (Required)"]
                        selected_id: "unassigned"
                        invalid: true
                    }
                    cb_disabled := KitComboBox{
                        width: 320
                        a11y_name: "Locked organization owner"
                        option_ids: ["org-root"]
                        options: ["Organization Root (Locked)"]
                        selected_id: "org-root"
                        enabled: false
                    }
                }
            }
            CodeTray{
                CodeNums{ text: " 1\n 2" }
                CodeBody{
                    text: "KitComboBox{ a11y_name: \"Missing project owner\" invalid: true ... }\nKitComboBox{ a11y_name: \"Locked organization owner\" enabled: false ... }"
                }
            }
        }
    }

    // K-020 Form (`form/default`, `form/reject-submit`)
    mod.web_pages.FormPage = FlowView{
        width: Fill height: Fit flow: Down spacing: 22

        ShowcaseFigure{
            PreviewStage{
                FlowView{
                    width: 460 height: Fit flow: Down spacing: 10
                    form_hero := KitForm{
                        width: Fill
                        a11y_name: "Project configuration form"
                        submit_text: "Save project"
                        submitting_text: "Saving..."
                        cancel_text: "Cancel"
                        body +: {
                            height: 264
                            clip_x: false
                            clip_y: true
                            scroll_bars: ScrollBars{ show_scroll_x: false show_scroll_y: true }

                            form_name := KitField{
                                label: "Project name"
                                required: true
                                text: "Acme Cloud"
                                description: "Displayed across billing and audit exports."
                            }
                            form_slug := KitField{
                                label: "Project handle"
                                required: true
                                text: "acme-cloud"
                                description: "3+ lowercase letters, digits, or hyphens."
                            }
                            FlowView{
                                width: Fill height: Fit flow: Down spacing: 6
                                KitLabel{ text: "Primary region (grandfathered eu-legacy)" }
                                form_region := KitSelect{
                                    width: Fill
                                    a11y_name: "Primary region"
                                    option_ids: ["us-east", "eu-legacy", "ap-tokyo"]
                                    options: ["US East (Virginia)", "EU Legacy (Deprecated)", "AP Tokyo"]
                                    disabled_ids: ["eu-legacy"]
                                    selected_id: "eu-legacy"
                                }
                            }
                            FlowView{
                                width: Fill height: Fit flow: Down spacing: 6
                                KitLabel{ text: "Project owner" }
                                form_owner := KitComboBox{
                                    width: Fill
                                    a11y_name: "Project owner"
                                    option_ids: ["u7", "u9", "u-legacy", "u12"]
                                    options: ["Lee", "Lee", "Legacy Owner (Disabled)", "Morgan Chen"]
                                    disabled_ids: ["u-legacy"]
                                    selected_id: "u-legacy"
                                }
                                form_owner_err := KitFormErrorLabel{ visible: false text: "" }
                            }
                            FlowView{
                                width: Fill height: Fit flow: Down spacing: 6
                                KitLabel{ text: "Storage quota (1..500 GiB)" }
                                form_quota := KitNumberInput{
                                    width: Fill
                                    a11y_name: "Storage quota GiB"
                                    has_min: true
                                    min: 1.0
                                    has_max: true
                                    max: 500.0
                                    step: 5.0
                                    value: 50.0
                                }
                                form_quota_err := KitFormErrorLabel{ visible: false text: "" }
                            }
                        }
                    }
                    FlowView{
                        width: Fill height: Fit flow: Right align: Align{ y: 0.5 } spacing: 8
                        form_offscreen_err_btn := KitButtonOutline{
                            height: 28
                            draw_bg.border_radius: 8.0
                            text: "Off-screen Name Error"
                        }
                        form_hold_sw := KitSwitchSm{
                            text: "Hold in-flight"
                            checked: false
                        }
                        form_resolve_ok_btn := KitButtonOutline{
                            height: 28
                            draw_bg.border_radius: 8.0
                            text: "Resolve OK"
                        }
                    }
                    form_hero_status := KitLabelCaption{
                        text: "form/default · Clean · Committed#1 · Requests: 0 · Echoes: 0"
                    }
                }
            }
            CodeTray{
                CodeNums{ text: " 1\n 2\n 3\n 4\n 5\n 6\n 7\n 8\n 9\n10" }
                CodeBody{
                    text: "// Cargo.toml: makepad-kit = { ..., features = [\"forms\"] }\nuse mod.kit.*\n\nform_hero := KitForm{\n    a11y_name: \"Project configuration form\"\n    submit_text: \"Save project\"\n    cancel_text: \"Cancel\"\n    body +: { form_name := KitField{ label: \"Project name\" required: true } }\n}\n// Cancel rolls back even grandfathered disabled IDs (`eu-legacy`) with Echoes: 0."
                }
            }
        }

        H2{ text: "In-Flight Lock & Server Reject" }
        BodyCopy{
            text: "Rapid Enter presses or double-clicking Save emit strictly one `FormSubmitTicket` (`form/reject-submit`) while `is_submitting() == true`. When the server rejects a submission, 100% of live drafts are preserved, an accessible `Role::Alert` banner and field error are shown, and any late response from an older revision or cancelled epoch is discarded."
        }
        ShowcaseFigure{
            PreviewStage{
                FlowView{
                    width: 460 height: Fit flow: Down spacing: 10
                    form_reject := KitForm{
                        width: Fill
                        a11y_name: "Server conflict rehearsal form"
                        submit_text: "Submit handle"
                        submitting_text: "Submitting..."
                        cancel_text: "Rollback"
                        body +: {
                            form_rej_slug := KitField{
                                label: "Reserved handle (`taken` triggers server conflict)"
                                required: true
                                text: "taken"
                            }
                            form_rej_note := KitField{
                                label: "Audit note (draft preserved on error)"
                                text: "Keep my unsaved draft intact"
                            }
                        }
                    }
                    FlowView{
                        width: Fill height: Fit flow: Right align: Align{ y: 0.5 } spacing: 8
                        form_sim_stale_btn := KitButtonOutline{
                            height: 28
                            draw_bg.border_radius: 8.0
                            text: "Simulate Stale Response"
                        }
                    }
                    form_reject_status := KitLabelCaption{
                        text: "form/reject-submit · Ready · Requests: 0 · IgnoredStale: 0"
                    }
                }
            }
            CodeTray{
                CodeNums{ text: " 1\n 2\n 3\n 4\n 5\n 6\n 7" }
                CodeBody{
                    text: "if let Some(ticket) = form.submitted(actions) {\n    // Server error preserves live drafts and focuses first invalid field:\n    let _ = form.complete_submit_failure(\n        cx, &ticket,\n        Some(\"Handle conflict in organization.\".to_owned()),\n        &[(\"slug\".to_owned(), \"Handle already taken.\".to_owned())],\n    );\n}"
                }
            }
        }

        H2{ text: "Disabled" }
        BodyCopy{
            text: "Setting `enabled: false` marks `Role::Form` disabled, locks footer Submit and Cancel actions, and blocks Enter-key submission."
        }
        ShowcaseFigure{
            PreviewStage{
                FlowView{
                    width: 420 height: Fit flow: Down spacing: 10
                    form_disabled := KitForm{
                        width: Fill
                        enabled: false
                        a11y_name: "Archived project form"
                        submit_text: "Archived"
                        cancel_text: "Cancel"
                        body +: {
                            KitField{
                                label: "Archived project"
                                text: "Read-only historical snapshot"
                                enabled: false
                            }
                        }
                    }
                }
            }
            CodeTray{
                CodeNums{ text: " 1" }
                CodeBody{
                    text: "KitForm{ a11y_name: \"Archived project form\" enabled: false ... }"
                }
            }
        }
    }
}

#[cfg(not(feature = "forms"))]
script_mod! {
    use mod.prelude.widgets.*
    use mod.widgets.*

    mod.web_pages.ComboboxPage = View{ visible: false }
    mod.web_pages.FormPage = View{ visible: false }
    mod.web_pages.NumberInputPage = View{ visible: false }
    mod.web_pages.PasswordInputPage = View{ visible: false }
    mod.web_pages.RadioGroupPage = View{ visible: false }
    mod.web_pages.SearchInputPage = View{ visible: false }
    mod.web_pages.SliderPage = View{ visible: false }
    mod.web_pages.TextareaPage = View{ visible: false }
}
