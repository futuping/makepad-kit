//! Documentation pages for optional `forms` components (`K-013`..`K-020`).
use makepad_kit::prelude::*;

#[cfg(feature = "forms")]
script_mod! {
    use mod.prelude.widgets.*
    use mod.widgets.*
    use mod.kit.*
    use mod.web.*
    use mod.web_ui.*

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
                        text: "示例 口令👩‍💻01"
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
                        empty_text: "Search members (e.g. Lee, 陈默, Infra)..."
                    }
                    srch_hero_matches := KitLabelMuted{
                        width: Fill
                        text: "Matches (4): Lee (u7) · Lee (u9) · 陈默 (u12) · Priya Nair (u15)"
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
                        a11y_name: "Bilingual release notes"
                        text: "支持中文拼音回车落词 👩‍💻\nPlain Enter inserts a newline; Cmd/Ctrl+Enter submits once."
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
                        text: "只读合规条款：可选中复制，不可编辑。\nRead-only compliance notice: selectable, non-editable."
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
}

#[cfg(not(feature = "forms"))]
script_mod! {
    use mod.prelude.widgets.*
    use mod.widgets.*

    mod.web_pages.PasswordInputPage = View{ visible: false }
    mod.web_pages.SearchInputPage = View{ visible: false }
    mod.web_pages.TextareaPage = View{ visible: false }
}
