//! Documentation pages Part B: Icon, Icon Button, Input, Label, Select, Switch and Tooltip.
use makepad_kit::prelude::*;

script_mod! {
    use mod.prelude.widgets.*
    use mod.widgets.*
    use mod.kit.*
    use mod.web.*
    use mod.web_ui.*

    // 9. Icon (K-002)
    mod.web_pages.IconPage = FlowView{
        width: Fill height: Fit flow: Down spacing: 22

        ShowcaseFigure{
            PreviewStage{
                spacing: 22
                KitIconXs{ draw_icon.svg: mod.kit.icons.search }
                KitIconSm{ draw_icon.svg: mod.kit.icons.settings }
                KitIcon{ draw_icon.svg: mod.kit.icons.copy }
                KitIconLg{ draw_icon.svg: mod.kit.icons.plus }
                KitIconMuted{ draw_icon.svg: mod.kit.icons.info }
            }
            CodeTray{
                CodeNums{ text: " 1\n 2\n 3\n 4\n 5" }
                CodeBody{
                    text: "KitIconXs{ draw_icon.svg: mod.kit.icons.search }     // 12px\nKitIconSm{ draw_icon.svg: mod.kit.icons.settings }   // 14px\nKitIcon{ draw_icon.svg: mod.kit.icons.copy }         // 16px\nKitIconLg{ draw_icon.svg: mod.kit.icons.plus }       // 20px\nKitIconMuted{ draw_icon.svg: mod.kit.icons.info }    // 16px muted"
                }
            }
        }

        H2{ text: "Accessible Image vs Missing SVG Fallback" }
        BodyCopy{ text: "Decorative icons hide from assistive trees automatically. Providing a11y_name exposes Role::Image, and missing SVG paths render a crisp rounded slash placeholder." }
        ShowcaseFigure{
            PreviewStage{
                spacing: 24
                KitIcon{ a11y_name: "Sync verified" draw_icon.svg: mod.kit.icons.check }
                KitIcon{}
                KitIconLg{ a11y_name: "Missing glyph" }
            }
            CodeTray{
                CodeNums{ text: " 1\n 2\n 3" }
                CodeBody{
                    text: "KitIcon{ a11y_name: \"Sync verified\" draw_icon.svg: mod.kit.icons.check }\nKitIcon{} // Missing SVG keeps 16×16 layout slot\nKitIconLg{ a11y_name: \"Missing glyph\" }"
                }
            }
        }
    }

    // 10. Icon Button (K-005)
    mod.web_pages.IconButtonPage = FlowView{
        width: Fill height: Fit flow: Down spacing: 22

        ShowcaseFigure{
            PreviewStage{
                spacing: 12
                ib_default := KitIconButton{ a11y_name: "Create item" draw_icon.svg: mod.kit.icons.plus }
                ib_secondary := KitIconButtonSecondary{ a11y_name: "Copy item" draw_icon.svg: mod.kit.icons.copy }
                ib_outline := KitIconButtonOutline{ a11y_name: "Open settings" draw_icon.svg: mod.kit.icons.settings }
                ib_ghost := KitIconButtonGhost{ a11y_name: "Close panel" draw_icon.svg: mod.kit.icons.close }
                ib_destructive := KitIconButtonDestructive{ a11y_name: "Delete item" draw_icon.svg: mod.kit.icons.trash }
            }
            CodeTray{
                CodeNums{ text: " 1\n 2\n 3\n 4\n 5" }
                CodeBody{
                    text: "KitIconButton{ a11y_name: \"Create item\" draw_icon.svg: mod.kit.icons.plus }\nKitIconButtonSecondary{ a11y_name: \"Copy item\" draw_icon.svg: mod.kit.icons.copy }\nKitIconButtonOutline{ a11y_name: \"Open settings\" draw_icon.svg: mod.kit.icons.settings }\nKitIconButtonGhost{ a11y_name: \"Close panel\" draw_icon.svg: mod.kit.icons.close }\nKitIconButtonDestructive{ a11y_name: \"Delete item\" draw_icon.svg: mod.kit.icons.trash }"
                }
            }
        }

        H2{ text: "Sizes & Non-Overwriting Tooltip" }
        BodyCopy{ text: "Four square sizes (24, 28, 32, 36px). Wrapping an IconButton in KitTooltip adds an accessible description without overwriting its primary a11y_name." }
        ShowcaseFigure{
            PreviewStage{
                spacing: 14
                ib_xs := KitIconButtonXs{ a11y_name: "Add tag" draw_icon.svg: mod.kit.icons.plus }
                ib_sm := KitIconButtonSm{ a11y_name: "Confirm" draw_icon.svg: mod.kit.icons.check }
                ib_md := KitIconButton{ a11y_name: "Next" draw_icon.svg: mod.kit.icons.chevron_right }
                ib_lg := KitIconButtonLg{ a11y_name: "Details" draw_icon.svg: mod.kit.icons.info }
                KitTooltip{
                    text: "Shortcut: Cmd+K"
                    ib_tipped := KitIconButtonOutline{
                        a11y_name: "Search workspace"
                        draw_icon.svg: mod.kit.icons.search
                    }
                }
                KitIconButton{ a11y_name: "Locked" enabled: false draw_icon.svg: mod.kit.icons.plus }
            }
            CodeTray{
                CodeNums{ text: " 1\n 2\n 3\n 4" }
                CodeBody{
                    text: "KitTooltip{\n    text: \"Shortcut: Cmd+K\"\n    KitIconButtonOutline{ a11y_name: \"Search workspace\" draw_icon.svg: mod.kit.icons.search }\n}"
                }
            }
        }
    }

    // 11. Input (K-006)
    mod.web_pages.InputPage = FlowView{
        width: Fill height: Fit flow: Down spacing: 22

        ShowcaseFigure{
            PreviewStage{
                FlowView{
                    width: 340 height: Fit flow: Down spacing: 12
                    inp_sm := KitTextInputSm{ a11y_name: "Filter tokens" empty_text: "Filter tokens (28px)..." }
                    inp_default := KitTextInput{ a11y_name: "Email" empty_text: "Email (32px)" }
                    inp_lg := KitTextInputLg{ a11y_name: "Project title" empty_text: "Project title (36px)" }
                }
            }
            CodeTray{
                CodeNums{ text: " 1\n 2\n 3" }
                CodeBody{
                    text: "KitTextInputSm{ a11y_name: \"Filter tokens\" empty_text: \"Filter tokens...\" }\nKitTextInput{ a11y_name: \"Email\" empty_text: \"Email\" }\nKitTextInputLg{ a11y_name: \"Project title\" empty_text: \"Project title\" }"
                }
            }
        }

        H2{ text: "Invalid, Read-only & Disabled" }
        BodyCopy{ text: "Invalid inputs render the destructive border and 3px ring. Read-only inputs allow selection and copying while rejecting edits." }
        ShowcaseFigure{
            PreviewStage{
                FlowView{
                    width: 340 height: Fit flow: Down spacing: 12
                    inp_invalid := KitTextInput{ a11y_name: "Invalid address" text: "bad..address" invalid: true }
                    inp_readonly := KitTextInput{ a11y_name: "Public API key" text: "pk_live_01J9MAKEPADKIT" is_read_only: true }
                    inp_disabled := KitTextInput{ a11y_name: "Archived email" text: "archived@acme.dev" enabled: false }
                }
            }
            CodeTray{
                CodeNums{ text: " 1\n 2\n 3" }
                CodeBody{
                    text: "KitTextInput{ a11y_name: \"Invalid address\" text: \"bad..address\" invalid: true }\nKitTextInput{ a11y_name: \"Public API key\" text: \"pk_live_01J9MAKEPADKIT\" is_read_only: true }\nKitTextInput{ a11y_name: \"Archived email\" text: \"archived@acme.dev\" enabled: false }"
                }
            }
        }
    }

    // 12. Label (K-001)
    mod.web_pages.LabelPage = FlowView{
        width: Fill height: Fit flow: Down spacing: 22

        ShowcaseFigure{
            PreviewStage{
                View{
                    width: 360 height: Fit flow: Down spacing: 10
                    KitLabelTitle{ text: "Notifications" }
                    KitLabel{ text: "Email address" }
                    KitLabelMuted{ text: "Used for workspace alerts and security notices." }
                    KitLabelCaption{ text: "Updated 2m ago" }
                }
            }
            CodeTray{
                CodeNums{ text: " 1\n 2\n 3\n 4" }
                CodeBody{
                    text: "KitLabelTitle{ text: \"Notifications\" }    // 16px SemiBold\nKitLabel{ text: \"Email address\" }         // 14px Medium\nKitLabelMuted{ text: \"Used for alerts.\" } // 14px Regular muted\nKitLabelCaption{ text: \"Updated 2m ago\" } // 12px Regular muted"
                }
            }
        }

        H2{ text: "Cross-Script Baseline & Single-Line Ellipsis" }
        BodyCopy{ text: "Disabling ink-box centering aligns Latin, CJK fallback and empty strings on the same baseline, while Ellipsis truncation keeps the full accessible string." }
        ShowcaseFigure{
            PreviewStage{
                flow: Down spacing: 16
                View{
                    width: Fit height: Fit flow: Right spacing: 18
                    KitLabel{ text: "Typography & Qgp" }
                    KitLabel{ text: "Baseline Aligned" }
                    KitLabel{ text: "Kit v0.6 Metrics" }
                }
                KitLabelMuted{
                    width: 260
                    max_lines: 1
                    text_overflow: TextOverflow.Ellipsis
                    text: "Long workspace heading truncated with an ellipsis while retaining its full accessible name"
                }
            }
            CodeTray{
                CodeNums{ text: " 1\n 2" }
                CodeBody{
                    text: "KitLabel{ text: \"Typography & Qgp\" }  KitLabel{ text: \"Baseline Aligned\" }\nKitLabelMuted{ width: 260 max_lines: 1 text_overflow: TextOverflow.Ellipsis text: \"...\" }"
                }
            }
        }
    }

    // 13. Select (K-010)
    mod.web_pages.SelectPage = FlowView{
        width: Fill height: Fit flow: Down spacing: 22

        ShowcaseFigure{
            PreviewStage{
                spacing: 10
                sel_default := KitSelect{
                    width: 220
                    a11y_name: "Deployment region"
                    placeholder: "Select region"
                    option_ids: ["us-east", "gov-restricted", "eu-central", "ap-tokyo"]
                    options: ["US East (Virginia)", "GovCloud (Unsupported)", "EU Central (Frankfurt)", "AP Northeast (Tokyo)"]
                    disabled_ids: ["gov-restricted"]
                    selected_id: "us-east"
                }
                sel_reorder_btn := KitButtonOutline{
                    height: 28
                    draw_bg.border_radius: 8.0
                    text: "Reorder options"
                }
            }
            CodeTray{
                CodeNums{ text: " 1\n 2\n 3\n 4\n 5\n 6\n 7" }
                CodeBody{
                    text: "KitSelect{\n    width: 220\n    option_ids: [\"us-east\", \"gov-restricted\", \"eu-central\", \"ap-tokyo\"]\n    options: [\"US East (Virginia)\", \"GovCloud (Unsupported)\", \"EU Central\", \"AP Northeast\"]\n    disabled_ids: [\"gov-restricted\"]\n    selected_id: \"us-east\"\n}"
                }
            }
        }

        H2{ text: "Compact, Invalid & Disabled" }
        BodyCopy{ text: "KitSelectSm renders a 28px trigger. Invalid triggers show destructive rings, and tall option lists automatically clamp and scroll inside short viewports." }
        ShowcaseFigure{
            PreviewStage{
                FlowView{
                    width: 320 height: Fit flow: Down spacing: 12
                    sel_sm := KitSelectSm{
                        width: Fill
                        a11y_name: "Release channel"
                        option_ids: ["stable", "beta", "nightly-locked"]
                        options: ["Stable", "Beta", "Nightly (Locked)"]
                        disabled_ids: ["nightly-locked"]
                        selected_id: "stable"
                    }
                    sel_invalid := KitSelect{
                        width: Fill
                        a11y_name: "Missing runtime"
                        placeholder: "Choose runtime..."
                        invalid: true
                        option_ids: ["rust-stable", "node-22"]
                        options: ["Rust Stable", "Node.js 22 LTS"]
                    }
                    KitSelect{
                        width: Fill
                        a11y_name: "Locked tier"
                        enabled: false
                        option_ids: ["enterprise"]
                        options: ["Enterprise Dedicated"]
                        selected_id: "enterprise"
                    }
                }
            }
            CodeTray{
                CodeNums{ text: " 1\n 2\n 3" }
                CodeBody{
                    text: "KitSelectSm{ selected_id: \"stable\" ... }\nKitSelect{ placeholder: \"Choose runtime...\" invalid: true ... }\nKitSelect{ selected_id: \"enterprise\" enabled: false ... }"
                }
            }
        }
    }

    // 14. Switch (K-008)
    mod.web_pages.SwitchPage = FlowView{
        width: Fill height: Fit flow: Down spacing: 22

        ShowcaseFigure{
            PreviewStage{
                FlowView{
                    width: 320 height: Fit flow: Down spacing: 14
                    sw_default := KitSwitch{ text: "Airplane Mode" }
                    sw_right := KitSwitch{
                        width: Fill
                        text: "Automatic backups"
                        checked: true
                        label_before: true
                    }
                    sw_sm := KitSwitchSm{ text: "Compact telemetry (24×14)" checked: true }
                }
            }
            CodeTray{
                CodeNums{ text: " 1\n 2\n 3" }
                CodeBody{
                    text: "KitSwitch{ text: \"Airplane Mode\" }\nKitSwitch{ width: Fill text: \"Automatic backups\" checked: true label_before: true }\nKitSwitchSm{ text: \"Compact telemetry\" checked: true }"
                }
            }
        }

        H2{ text: "Controlled Gate & Disabled" }
        BodyCopy{ text: "With controlled: true, pointer clicks, thumb drags, Space and Enter emit Changed(bool) without flipping the thumb unless confirmed by set_checked." }
        ShowcaseFigure{
            PreviewStage{
                FlowView{
                    width: 320 height: Fit flow: Down spacing: 14
                    sw_controlled := KitSwitch{ text: "Hardware 2FA required (Controlled)" controlled: true }
                    KitSwitch{ text: "Enforced SSO (Disabled)" checked: true enabled: false }
                }
            }
            CodeTray{
                CodeNums{ text: " 1\n 2" }
                CodeBody{
                    text: "KitSwitch{ text: \"Hardware 2FA required\" controlled: true }\nKitSwitch{ text: \"Enforced SSO\" checked: true enabled: false }"
                }
            }
        }
    }

    // 15. Tooltip (K-011)
    mod.web_pages.TooltipPage = FlowView{
        width: Fill height: Fit flow: Down spacing: 22

        ShowcaseFigure{
            PreviewStage{
                spacing: 10
                KitTooltip{
                    text: "Placed left of anchor; flips right near edge"
                    placement: KitTooltipSide.Left
                    tip_left_btn := KitButtonOutline{ text: "Left" }
                }
                KitTooltip{
                    text: "Revealed on hover or keyboard focus"
                    placement: KitTooltipSide.Top
                    tip_top_btn := KitButtonOutline{ text: "Top" }
                }
                KitTooltip{
                    text: "Placed below anchor; flips upward near bottom edge"
                    placement: KitTooltipSide.Bottom
                    tip_bottom_btn := KitButtonOutline{ text: "Bottom" }
                }
                KitTooltip{
                    text: "Clamps inboard near viewport edges"
                    placement: KitTooltipSide.Right
                    tip_right_btn := KitButtonOutline{ text: "Right" }
                }
            }
            CodeTray{
                CodeNums{ text: " 1\n 2\n 3\n 4\n 5" }
                CodeBody{
                    text: "KitTooltip{\n    text: \"Revealed on hover or keyboard focus\"\n    placement: KitTooltipSide.Top\n    KitButtonOutline{ text: \"Top\" }\n}"
                }
            }
        }

        H2{ text: "Multi-line Wrapping & Non-Sticky Pointer Clicks" }
        BodyCopy{ text: "Tooltips wrap cleanly up to 260px, dismiss immediately on pointer click release so focus bubbles never stick, and clear on the same frame if an anchor hides." }
        ShowcaseFigure{
            PreviewStage{
                KitTooltip{
                    text: "Long explanations wrap across multiple lines inside the 260px tooltip bubble while preserving crisp 12px Geist typography."
                    placement: KitTooltipSide.Top
                    KitButtonSecondary{ text: "Hover for multi-line tooltip" }
                }
            }
            CodeTray{
                CodeNums{ text: " 1\n 2\n 3\n 4" }
                CodeBody{
                    text: "KitTooltip{\n    text: \"Long explanations wrap across multiple lines inside the 260px tooltip bubble...\"\n    KitButtonSecondary{ text: \"Hover for multi-line tooltip\" }\n}"
                }
            }
        }
    }
}
