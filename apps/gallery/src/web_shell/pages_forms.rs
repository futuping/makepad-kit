//! Documentation pages for optional `forms` components (`K-013`..`K-020`).
use makepad_kit::prelude::*;

#[cfg(feature = "forms")]
script_mod! {
    use mod.prelude.widgets.*
    use mod.widgets.*
    use mod.kit.*
    use mod.web.*
    use mod.web_ui.*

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

    mod.web_pages.TextareaPage = View{ visible: false }
}
