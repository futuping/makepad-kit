//! Documentation pages Part A: Introduction, Installation, Workspace Settings Block,
//! Button, Checkbox, Dialog, Divider and Field.
use makepad_kit::prelude::*;

script_mod! {
    use mod.prelude.widgets.*
    use mod.widgets.*
    use mod.kit.*
    use mod.web.*
    use mod.web_ui.*
    let wp = mod.web_palette

    mod.web_pages = {}

    // 1. Introduction (Getting Started)
    mod.web_pages.IntroPage = FlowView{
        width: Fill height: Fit flow: Down spacing: 24

        ShowcaseFigure{
            PreviewStage{
                flow: Down spacing: 18 padding: Inset{top: 44 bottom: 44 left: 36 right: 36}
                FlowView{
                    width: Fill height: Fit flow: Right align: Center spacing: 10
                    intro_try_components := KitButton{ text: "Browse Components" }
                    intro_try_settings := KitButtonOutline{ text: "Open Settings Block" }
                    intro_count_pill := KitButtonSecondary{ text: "GPU Controls" }
                }
                FlowView{
                    width: 420 height: Fit flow: Right align: Center spacing: 16
                    KitCheckBox{ text: "shadcn/ui Base tokens" checked: true }
                    KitSwitchSm{ text: "60fps WebGL2" checked: true }
                }
            }
            CodeTray{
                CodeNums{ text: " 1\n 2\n 3\n 4\n 5\n 6" }
                CodeBody{
                    text: "pub use makepad_kit::makepad_widgets;\nuse makepad_kit::prelude::*;\n\nkit_app_main!(App); // Bundles Geist & Lucide assets for Native + WebGL2\n\nKitButton{ text: \"Browse Components\" }"
                }
            }
        }

        H2{ text: "Design Principles" }
        BodyCopy{
            text: "Makepad Kit is not a DOM wrapper. Every control renders directly on the GPU via Makepad's shader pipeline (Metal, Vulkan, Direct3D 11 and WebGL2), while matching shadcn/ui Base computed metrics, neutral oklch/lab palettes, 3px focus halos and ARIA semantics."
        }

        FlowView{
            width: Fill height: Fit flow: Right spacing: 14
            RoundedView{
                width: Fill height: Fit flow: Down padding: 18 spacing: 6
                clip_x: false clip_y: false
                draw_bg +: { color_dither: 0.0 color: wp.surface border_color: wp.border border_size: 1.0 border_radius: 12.0 }
                H3{ text: "Exact Token Parity" }
                BodyCopy{ text: "99.7% pixel match against frozen shadcn/ui Base references with Geist typography and 24×24 Lucide stroke icons." }
            }
            RoundedView{
                width: Fill height: Fit flow: Down padding: 18 spacing: 6
                clip_x: false clip_y: false
                draw_bg +: { color_dither: 0.0 color: wp.surface border_color: wp.border border_size: 1.0 border_radius: 12.0 }
                H3{ text: "Echo-Free State" }
                BodyCopy{ text: "Programmatic set_text, set_checked and restore_selected_id never fire spurious Changed actions or clobber undo stacks." }
            }
        }

        H2{ text: "Component Matrix" }
        BodyCopy{
            text: "Select any component from the left sidebar or press Cmd+K / Ctrl+K to jump directly to interactive previews and copyable Makepad script_mod! snippets."
        }
        CodeBox{
            CodeNums{ text: " 1\n 2\n 3\n 4" }
            CodeBody{
                text: "Foundation & Actions : KitButton · KitIconButton · KitLabel · KitIcon\nLayout & Containers  : KitDivider · KitDividerVertical\nInputs & Forms       : KitTextInput · KitTextArea (forms) · KitField · KitCheckBox · KitSwitch · KitSelect\nOverlays & Host      : KitTooltip · KitDialog · KitHost"
            }
        }
    }

    // 2. Installation (Getting Started)
    mod.web_pages.InstallPage = FlowView{
        width: Fill height: Fit flow: Down spacing: 20

        H2{ text: "1. Add Cargo Dependency" }
        BodyCopy{
            text: "Pin makepad-kit in your Cargo.toml with default-features = false so your workspace shares the exact tested Makepad revision."
        }
        CodeBox{
            CodeNums{ text: " 1\n 2" }
            CodeBody{
                text: "[dependencies]\nmakepad-kit = { git = \"https://github.com/futuping/makepad-kit.git\", default-features = false }"
            }
        }

        H2{ text: "2. Register Scripts & Font Assets" }
        BodyCopy{
            text: "Re-export makepad_widgets at the crate root, invoke kit_app_main!(App) so cargo-makepad packages all four Geist font strikes, and register makepad_widgets -> makepad_kit -> your app module on every reload."
        }
        CodeBox{
            CodeNums{ text: " 1\n 2\n 3\n 4\n 5\n 6\n 7\n 8\n 9\n10\n11\n12\n13" }
            CodeBody{
                text: "pub use makepad_kit::makepad_widgets;\nuse makepad_kit::prelude::*;\n\nkit_app_main!(App);\n\nimpl AppMain for App {\n    fn script_mod(vm: &mut ScriptVm) -> ScriptValue {\n        if !vm.is_reload() {\n            set_base_theme(vm.cx_mut(), BaseTheme::Light);\n        }\n        makepad_widgets::script_mod(vm);\n        makepad_kit::script_mod(vm);\n        self::script_mod(vm)\n    }\n}"
            }
        }

        H2{ text: "3. Mount Per-Window KitHost" }
        BodyCopy{
            text: "Place a single zero-footprint KitHost{} as the last child of Window.body to host the window's unified popup menu layer and tooltip layer."
        }
        CodeBox{
            CodeNums{ text: " 1\n 2\n 3\n 4\n 5\n 6\n 7" }
            CodeBody{
                text: "main_window := Window{\n    pass.clear_color: mod.kit.palette.surface\n    body +: {\n        // Your views and KitDialog definitions...\n        host := KitHost{}\n    }\n}"
            }
        }

        H2{ text: "4. Build Static WebAssembly Bundle" }
        BodyCopy{
            text: "Produce a single-threaded Wasm/WebGL2 bundle requiring no COOP/COEP headers (ready for GitHub Pages, Cloudflare Pages or any static CDN)."
        }
        CodeBox{
            CodeNums{ text: " 1\n 2" }
            CodeBody{
                text: "nix develop --command ./scripts/build-web\nnix develop --command python3 -m http.server 8080 --directory target/web-dist"
            }
        }
    }

    // 3. Workspace Settings (shadcn Blocks Demo)
    mod.web_pages.SettingsPage = FlowView{
        width: Fill height: Fit flow: Down spacing: 20

        // shadcn Block Toolbar + Framed Application Preview
        ShowcaseFigure{
            // Block Chrome Header Bar
            FlowView{
                width: Fill height: 44 flow: Right align: Align{y: 0.5}
                padding: Inset{left: 16 right: 14 top: 0 bottom: 0} spacing: 10
                KitIcon{ draw_icon.svg: mod.kit.icons.settings }
                H3{ text: "workspace-settings-01" }
                SecondaryPill{
                    blk_state_badge := KitLabelCaption{ text: "State: Saved" }
                }
                blk_sync_icon := KitIcon{
                    a11y_name: "Settings synced"
                    draw_icon.svg: mod.kit.icons.check
                }
                View{ width: Fill height: 1 }
                KitTooltip{
                    text: "Copy workspace ID (ws_01J9MAKEPADKIT)"
                    placement: KitTooltipSide.Bottom
                    blk_copy_id_btn := KitIconButtonOutline{
                        width: 28
                        height: 28
                        draw_bg.border_radius: 8.0
                        a11y_name: "Copy workspace ID"
                        draw_icon.svg: mod.kit.icons.copy
                    }
                }
                blk_echo_label := KitLabelCaption{ text: "Echoes: 0" }
            }

            // Live Interactive Workspace Settings Surface
            RoundedView{
                width: Fill height: Fit flow: Down
                clip_x: false clip_y: false
                padding: Inset{top: 24 bottom: 22 left: 24 right: 24} spacing: 16
                draw_bg +: {
                    color_dither: 0.0
                    color: wp.surface
                    border_color: wp.border
                    border_size: 1.0
                    border_radius: 16.0
                }

                FlowView{
                    width: Fill height: Fit flow: Right spacing: 16
                    blk_name_field := KitField{
                        width: Fill
                        label: "Workspace name"
                        placeholder: "Acme Design"
                        required: true
                        description: "Visible across member invites and audit exports."
                    }
                    blk_slug_field := KitField{
                        width: Fill
                        label: "Workspace handle"
                        placeholder: "acme-design"
                        required: true
                        description: "Spaces normalize to hyphens while keeping cursor and undo."
                    }
                }

                FlowView{
                    width: Fill height: 32 flow: Right spacing: 12 align: Align{y: 0.5}
                    KitLabelMuted{ text: "Workspace ID" }
                    blk_id_readonly := KitTextInputSm{
                        width: 170
                        a11y_name: "Workspace ID"
                        is_read_only: true
                    }
                    KitDividerVertical{}
                    blk_locked_plan_btn := KitButtonGhost{
                        height: 28
                        text: "Enterprise plan locked"
                        enabled: false
                    }
                }

                KitDivider{ text: "Regional & Release" }

                FlowView{
                    width: Fill height: Fit flow: Right spacing: 16
                    FlowView{
                        width: Fill height: Fit flow: Down spacing: 6
                        KitLabel{ text: "Primary data region" }
                        blk_region_select := KitSelect{
                            width: Fill
                            a11y_name: "Primary data region"
                            placeholder: "Choose region..."
                            option_ids: ["us-east", "eu-central", "ap-tokyo", "eu-legacy"]
                            options: ["US East (Virginia)", "EU Central (Frankfurt)", "AP Northeast (Tokyo)", "EU Legacy (Deprecated)"]
                            disabled_ids: ["eu-legacy"]
                            selected_id: "eu-legacy"
                        }
                        KitLabelCaption{
                            width: Fill
                            text: "EU Legacy stays grandfathered until migrated; Cancel restores it."
                        }
                    }
                    FlowView{
                        width: Fill height: Fit flow: Down spacing: 6
                        KitLabel{ text: "Release channel" }
                        blk_channel_select := KitSelectSm{
                            width: Fill
                            a11y_name: "Release channel"
                            placeholder: "Select channel"
                            option_ids: ["stable", "beta", "nightly-locked"]
                            options: ["Stable", "Beta", "Nightly (Unsupported)"]
                            disabled_ids: ["nightly-locked"]
                            selected_id: "stable"
                        }
                        KitLabelCaption{
                            width: Fill
                            text: "Disabled options remain visible for context but cannot commit."
                        }
                    }
                }

                KitDivider{ text: "Security & Notifications" }

                FlowView{
                    width: Fill height: Fit flow: Right spacing: 20
                    FlowView{
                        width: Fill height: Fit flow: Down spacing: 10
                        blk_all_alerts_cb := KitCheckBox{
                            text: "All notification scopes"
                            indeterminate: true
                        }
                        FlowView{
                            width: Fill height: Fit flow: Down
                            padding: Inset{left: 20} spacing: 8
                            blk_sec_alerts_cb := KitCheckBox{
                                text: "Security advisories"
                                checked: true
                            }
                            blk_bill_alerts_cb := KitCheckBox{
                                text: "Billing threshold"
                                checked: false
                            }
                        }
                        blk_sso_ready_cb := KitCheckBox{
                            text: "Hardware key & SSO enrolled"
                            checked: false
                        }
                    }
                    FlowView{
                        width: Fill height: Fit flow: Down spacing: 12
                        blk_backups_sw := KitSwitch{
                            width: Fill
                            text: "Automatic daily backups"
                            checked: true
                            label_before: true
                        }
                        blk_two_fa_sw := KitSwitch{
                            width: Fill
                            text: "Enforce hardware 2FA"
                            checked: false
                            controlled: true
                            label_before: true
                        }
                        blk_status_note := KitLabelCaption{
                            width: Fill
                            text: "Ready. Enroll SSO & hardware key before enabling 2FA."
                        }
                    }
                }

                KitDivider{}

                FlowView{
                    width: Fill height: 36 flow: Right spacing: 10 align: Align{y: 0.5}
                    blk_committed_summary := KitLabelMuted{
                        width: Fill
                        max_lines: 1
                        text_overflow: TextOverflow.Ellipsis
                        text: "Committed#1: Acme Design | acme-design | eu-legacy | stable"
                    }
                    blk_cancel_btn := KitButtonOutline{ text: "Cancel" }
                    blk_save_btn := KitButton{ text: "Save changes" }
                }
            }

            CodeTray{
                CodeNums{ text: " 1\n 2\n 3\n 4" }
                CodeBody{
                    text: "// Every Cancel / Escape / Keep-editing path leaves Committed#N untouched.\n// Controlled 2FA switch rejects activation until `Hardware key & SSO enrolled` is checked.\nself.ui.kit_select(cx, ids!(blk_region_select)).restore_selected_id(cx, &saved.region_id);\nself.ui.kit_dialog(cx, ids!(blk_save_dialog)).open(cx);"
                }
            }
        }
    }

    // 4. Button (K-004)
    mod.web_pages.ButtonPage = FlowView{
        width: Fill height: Fit flow: Down spacing: 22

        // Hero Preview + Code (matching ui.shadcn.com/docs/components/base/button)
        ShowcaseFigure{
            PreviewStage{
                spacing: 8
                btn_hero_outline := KitButtonOutline{ text: "Button" }
                btn_hero_icon := KitIconButtonOutline{
                    a11y_name: "Submit"
                    draw_icon.svg: mod.kit.icons.chevron_right
                }
            }
            CodeTray{
                CodeNums{ text: " 1\n 2\n 3\n 4\n 5\n 6" }
                CodeBody{
                    text: "use mod.kit.*\n\nView{\n    flow: Right spacing: 8 align: Center\n    KitButtonOutline{ text: \"Button\" }\n    KitIconButtonOutline{ a11y_name: \"Submit\" draw_icon.svg: mod.kit.icons.chevron_right }\n}"
                }
            }
        }

        H2{ text: "Variants" }
        BodyCopy{ text: "Use the six built-in surface recipes to communicate action hierarchy." }
        ShowcaseFigure{
            PreviewStage{
                spacing: 10
                btn_default := KitButton{ text: "Default" }
                btn_secondary := KitButtonSecondary{ text: "Secondary" }
                btn_outline := KitButtonOutline{ text: "Outline" }
                btn_ghost := KitButtonGhost{ text: "Ghost" }
                btn_destructive := KitButtonDestructive{ text: "Destructive" }
                btn_link := KitButtonLink{ text: "Link" }
            }
            CodeTray{
                CodeNums{ text: " 1\n 2\n 3\n 4\n 5\n 6" }
                CodeBody{
                    text: "KitButton{ text: \"Default\" }\nKitButtonSecondary{ text: \"Secondary\" }\nKitButtonOutline{ text: \"Outline\" }\nKitButtonGhost{ text: \"Ghost\" }\nKitButtonDestructive{ text: \"Destructive\" }\nKitButtonLink{ text: \"Link\" }"
                }
            }
        }

        H2{ text: "Size" }
        BodyCopy{ text: "Four height steps (24, 28, 32, 36 logical px) matching shadcn/ui Base button sizing." }
        ShowcaseFigure{
            PreviewStage{
                spacing: 12
                btn_xs := KitButtonXs{ text: "Extra Small" }
                btn_sm := KitButtonSm{ text: "Small" }
                btn_md := KitButton{ text: "Default" }
                btn_lg := KitButtonLg{ text: "Large" }
            }
            CodeTray{
                CodeNums{ text: " 1\n 2\n 3\n 4" }
                CodeBody{
                    text: "KitButtonXs{ text: \"Extra Small\" } // 24px, radius 8\nKitButtonSm{ text: \"Small\" }       // 28px, radius 8\nKitButton{ text: \"Default\" }       // 32px, radius 10\nKitButtonLg{ text: \"Large\" }       // 36px, radius 10"
                }
            }
        }

        H2{ text: "Disabled" }
        BodyCopy{ text: "Disabled buttons render at 50% opacity, emit zero actions and are skipped by Tab / Shift+Tab." }
        ShowcaseFigure{
            PreviewStage{
                spacing: 12
                btn_disabled := KitButton{ text: "Disabled" enabled: false }
                KitButtonOutline{ text: "Outline Disabled" enabled: false }
            }
            CodeTray{
                CodeNums{ text: " 1\n 2" }
                CodeBody{
                    text: "KitButton{ text: \"Disabled\" enabled: false }\nKitButtonOutline{ text: \"Outline Disabled\" enabled: false }"
                }
            }
        }
    }

    // 5. Checkbox (K-007)
    mod.web_pages.CheckboxPage = FlowView{
        width: Fill height: Fit flow: Down spacing: 22

        ShowcaseFigure{
            PreviewStage{
                flow: Down align: Align{x: 0.5 y: 0.5} spacing: 14
                cb_default := KitCheckBox{ text: "Accept terms and conditions" }
                cb_checked := KitCheckBox{ text: "Send weekly release digest" checked: true }
            }
            CodeTray{
                CodeNums{ text: " 1\n 2" }
                CodeBody{
                    text: "KitCheckBox{ text: \"Accept terms and conditions\" }\nKitCheckBox{ text: \"Send weekly release digest\" checked: true }"
                }
            }
        }

        H2{ text: "Indeterminate & Controlled" }
        BodyCopy{ text: "Supports Toggle::Mixed for partial selections and controlled: true to gate visual updates until approved by application state." }
        ShowcaseFigure{
            PreviewStage{
                flow: Down align: Align{x: 0.5 y: 0.5} spacing: 14
                cb_mixed := KitCheckBox{ text: "Select all workspace scopes (Mixed)" indeterminate: true }
                cb_controlled := KitCheckBox{ text: "Locked audit retention (Controlled)" checked: true controlled: true }
                cb_disabled := KitCheckBox{ text: "Enterprise SOC2 compliance (Disabled)" checked: true enabled: false }
            }
            CodeTray{
                CodeNums{ text: " 1\n 2\n 3" }
                CodeBody{
                    text: "KitCheckBox{ text: \"Select all workspace scopes\" indeterminate: true }\nKitCheckBox{ text: \"Locked audit retention\" checked: true controlled: true }\nKitCheckBox{ text: \"Enterprise SOC2 compliance\" checked: true enabled: false }"
                }
            }
        }
    }

    // 6. Dialog (K-012)
    mod.web_pages.DialogPage = FlowView{
        width: Fill height: Fit flow: Down spacing: 22

        ShowcaseFigure{
            PreviewStage{
                spacing: 12
                dlg_open_btn := KitButtonOutline{ text: "Open Rollout Dialog" }
                dlg_danger_btn := KitButtonDestructive{ text: "Delete Environment" }
            }
            CodeTray{
                CodeNums{ text: " 1\n 2\n 3\n 4\n 5\n 6\n 7" }
                CodeBody{
                    text: "rollout_dialog := KitDialog{\n    title: \"Configure rollout\"\n    description: \"Escape unwinds an open Select menu first, then closes the modal.\"\n    confirm_text: \"Save rollout\"\n    cancel_text: \"Cancel\"\n}\nself.ui.kit_dialog(cx, ids!(rollout_dialog)).open(cx);"
                }
            }
        }

        H2{ text: "Focus Trap & Escape Stack" }
        BodyCopy{ text: "KitDialog captures the opener before borrowing, confines Tab/Shift+Tab to registered NavStop controls inside the modal, blocks backdrop click-through, and yields Escape to active IME composition and nested KitSelect popups first." }
        CodeBox{
            CodeNums{ text: " 1\n 2\n 3\n 4\n 5" }
            CodeBody{
                text: "if self.ui.kit_dialog(cx, ids!(danger_dialog)).confirmed(actions) {\n    // Confirmed destructive action\n} else if self.ui.kit_dialog(cx, ids!(danger_dialog)).canceled(actions) {\n    // Canceled via Cancel button, Close (x), Escape or scrim click\n}"
            }
        }
    }

    // 7. Divider (K-003)
    mod.web_pages.DividerPage = FlowView{
        width: Fill height: Fit flow: Down spacing: 22

        ShowcaseFigure{
            PreviewStage{
                View{
                    width: 380 height: Fit flow: Down spacing: 12
                    KitLabelTitle{ text: "Makepad Primitives" }
                    KitLabelMuted{ text: "An open-source GPU-rendered Rust component suite." }
                    KitDivider{}
                    View{
                        width: Fill height: 20 flow: Right spacing: 16 align: Align{y: 0.5}
                        KitLabel{ text: "Blog" }
                        KitDividerVertical{}
                        KitLabel{ text: "Docs" }
                        KitDividerVertical{}
                        KitLabel{ text: "Source" }
                    }
                }
            }
            CodeTray{
                CodeNums{ text: " 1\n 2\n 3\n 4\n 5\n 6\n 7" }
                CodeBody{
                    text: "KitLabelTitle{ text: \"Makepad Primitives\" }\nKitDivider{}\nView{\n    height: 20 flow: Right spacing: 16\n    KitLabel{ text: \"Blog\" } KitDividerVertical{} KitLabel{ text: \"Docs\" }\n}"
                }
            }
        }

        H2{ text: "With Inline Label" }
        BodyCopy{ text: "Pass text to split a horizontal hairline into two device-pixel-snapped segments flanking a 12px muted caption." }
        ShowcaseFigure{
            PreviewStage{
                View{
                    width: 380 height: Fit flow: Down spacing: 14
                    KitDivider{ text: "OR CONTINUE WITH" }
                    KitDivider{ text: "OR · 或" }
                }
            }
            CodeTray{
                CodeNums{ text: " 1\n 2" }
                CodeBody{
                    text: "KitDivider{ text: \"OR CONTINUE WITH\" }\nKitDivider{ text: \"OR · 或\" }"
                }
            }
        }
    }

    // 8. Field (K-009)
    mod.web_pages.FieldPage = FlowView{
        width: Fill height: Fit flow: Down spacing: 22

        ShowcaseFigure{
            PreviewStage{
                FlowView{
                    width: 380 height: Fit flow: Down spacing: 16
                    fld_default := KitField{
                        label: "Display name"
                        placeholder: "Ada Lovelace"
                        description: "Shown on commits and workspace activity."
                    }
                    fld_required := KitField{
                        label: "Workspace slug"
                        placeholder: "acme-design"
                        required: true
                        description: "Spaces normalize to hyphens while keeping selection and undo."
                    }
                }
            }
            CodeTray{
                CodeNums{ text: " 1\n 2\n 3\n 4\n 5\n 6" }
                CodeBody{
                    text: "KitField{\n    label: \"Workspace slug\"\n    placeholder: \"acme-design\"\n    required: true\n    description: \"Spaces normalize to hyphens while keeping selection and undo.\"\n}"
                }
            }
        }

        H2{ text: "Validation Error & Disabled" }
        BodyCopy{ text: "Long multi-line validation messages wrap downward without squeezing the 32px input box, while wiring ARIA labelled_by, described_by and error_message." }
        ShowcaseFigure{
            PreviewStage{
                FlowView{
                    width: 380 height: Fit flow: Down spacing: 16
                    fld_error := KitField{
                        label: "Webhook endpoint"
                        placeholder: "https://hooks.acme.dev"
                        text: "http://internal"
                        required: true
                        error: "Must use HTTPS with a public hostname; long validation messages wrap cleanly below."
                    }
                    fld_disabled := KitField{
                        label: "Organization ID"
                        text: "org_01J9MAKEPAD"
                        description: "Managed by your enterprise identity provider."
                        enabled: false
                    }
                }
            }
            CodeTray{
                CodeNums{ text: " 1\n 2\n 3\n 4\n 5\n 6" }
                CodeBody{
                    text: "KitField{\n    label: \"Webhook endpoint\"\n    text: \"http://internal\"\n    required: true\n    error: \"Must use HTTPS with a public hostname.\"\n}"
                }
            }
        }
    }
}
