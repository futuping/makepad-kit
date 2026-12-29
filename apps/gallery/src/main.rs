pub use makepad_kit::makepad_widgets;
use makepad_kit::prelude::*;
mod specimen;
mod story;
use story::{StoryKind, STORIES};

kit_app_main!(App);

script_mod! {
    use mod.prelude.widgets.*
    use mod.widgets.*
    use mod.kit.*
    let p = mod.kit.palette
    let Copy = Label{
        padding: 0
        draw_text +: {color: p.muted text_style: mod.kit.regular{font_size: 10.5}}
    }
    let Heading = Copy{draw_text +: {color: p.foreground text_style: mod.kit.semibold{font_size: 12.0}}}
    let Hairline = SolidView{width: Fill height: 1 draw_bg.color: p.border}
    let Box = RoundedView{
        width: Fill height: Fit
        flow: Down
        draw_bg +: {color: p.surface border_color: p.border border_size: 1.0 border_radius: 12.0}
    }
    let ExampleRow = View{
        width: Fill height: 96
        flow: Right align: Center spacing: 12
    }
    // Center each example independently. A fractional text advance in an
    // earlier button must not change where its neighbors rasterize.
    let VariantCell = mod.specimens.Cell{}
    let TitleBar = View{
        width: Fill height: 42 flow: Right
        align: Align{y: 0.5}
    }
    let SectionTitle = Heading{draw_text.text_style.font_size: 21.0}
    startup() do #(App::script_component(vm)){
        ui: Root{
            main_window := Window{
                window.title: "Makepad Kit"
                window.inner_size: vec2(1060, 800)
                pass.clear_color: p.surface
                body +: {
                    flow: Down
                    View{
                        width: Fill height: 64
                        flow: Right align: Align{y: 0.5} padding: Inset{left: 32 right: 32} spacing: 14
                        View{
                            width: 24 height: 24 show_bg: true
                            draw_bg +: {
                                color: uniform(p.foreground)
                                pixel: fn() {
                                    let s = Sdf2d.viewport(self.pos*self.rect_size)
                                    s.move_to(2.,20.) s.line_to(13.,4.)
                                    s.move_to(11.,20.) s.line_to(22.,4.)
                                    s.stroke(self.color, 2.8)
                                    return s.result
                                }
                            }
                        }
                        Heading{text: "Makepad Kit" draw_text.text_style.font_size: 13.5}
                        Copy{text: "/"}
                        Copy{text: "Gallery"}
                        View{width: Fill height: 1}
                        group_name := Copy{text: "Foundation & Actions"}
                        theme_toggle := KitButtonOutline{text: "Dark"}
                    }
                    Hairline{}
                    gallery_scroll := ScrollXYView{
                        width: Fill height: Fill flow: Down align: Align{x: 0.5}
                        padding: Inset{top: 38 left: 20 right: 20 bottom: 32}
                        View{
                            width: 786 height: Fit flow: Down

                            // Group 1: Foundation & Actions — K-004 Button (kept at M0 coordinates)
                            Heading{text: "Button" draw_text.text_style.font_size: 25.5}
                            View{height: 8 width: Fill}
                            Copy{text: "Choose a variant or size to inspect its Makepad script and test activation." draw_text.text_style.font_size: 12.0}
                            View{height: 22 width: Fill}
                            TitleBar{
                                Heading{text: "Variants"}
                                View{width: Fill height: 1}
                                Copy{text: "Foundation & Actions · 6 styles"}
                            }
                            Box{
                                ExampleRow{
                                    spacing: 0
                                    VariantCell{default_btn := KitButton{text: "Default"}}
                                    VariantCell{secondary_btn := KitButtonSecondary{text: "Secondary"}}
                                    VariantCell{outline_btn := KitButtonOutline{text: "Outline"}}
                                    VariantCell{ghost_btn := KitButtonGhost{text: "Ghost"}}
                                    VariantCell{destructive_btn := KitButtonDestructive{text: "Destructive"}}
                                    VariantCell{link_btn := KitButtonLink{text: "Link"}}
                                }
                            }
                            View{height: 14 width: Fill}
                            View{
                                width: Fill height: Fit flow: Right spacing: 16
                                View{
                                    width: Fill height: Fit flow: Down
                                    TitleBar{ Heading{text: "Sizes"} }
                                    Box{
                                        ExampleRow{
                                            xs_btn := KitButtonXs{text: "Extra Small"}
                                            sm_btn := KitButtonSm{text: "Small"}
                                            md_btn := KitButton{text: "Medium"}
                                            lg_btn := KitButtonLg{text: "Large"}
                                        }
                                    }
                                }
                                View{
                                    width: 239 height: Fit flow: Down
                                    TitleBar{Heading{text: "Disabled"}}
                                    Box{
                                        ExampleRow{ VariantCell{ disabled_btn := KitButton{text: "Disabled" enabled: false} } }
                                    }
                                }
                            }

                            // Group 1: Foundation & Actions — K-005 IconButton
                            View{height: 40 width: Fill}
                            SectionTitle{text: "IconButton"}
                            View{height: 6 width: Fill}
                            Copy{text: "Square icon-only actions with explicit accessible names and non-overwriting tooltips." draw_text.text_style.font_size: 11.25}
                            View{height: 16 width: Fill}
                            TitleBar{
                                Heading{text: "Surface variants"}
                                View{width: Fill height: 1}
                                Copy{text: "icon-button/default · 5 styles"}
                            }
                            Box{
                                ExampleRow{
                                    spacing: 16
                                    icon_default_btn := KitIconButton{
                                        a11y_name: "Create item"
                                        draw_icon.svg: mod.kit.icons.plus
                                    }
                                    icon_secondary_btn := KitIconButtonSecondary{
                                        a11y_name: "Copy item"
                                        draw_icon.svg: mod.kit.icons.copy
                                    }
                                    icon_outline_btn := KitIconButtonOutline{
                                        a11y_name: "Open settings"
                                        draw_icon.svg: mod.kit.icons.settings
                                    }
                                    icon_ghost_btn := KitIconButtonGhost{
                                        a11y_name: "Close panel"
                                        draw_icon.svg: mod.kit.icons.close
                                    }
                                    icon_destructive_btn := KitIconButtonDestructive{
                                        a11y_name: "Delete item"
                                        draw_icon.svg: mod.kit.icons.trash
                                    }
                                }
                            }
                            View{height: 14 width: Fill}
                            View{
                                width: Fill height: Fit flow: Right spacing: 16
                                View{
                                    width: Fill height: Fit flow: Down
                                    TitleBar{
                                        Heading{text: "Sizes"}
                                        View{width: Fill height: 1}
                                        Copy{text: "24 · 28 · 32 · 36 px"}
                                    }
                                    Box{
                                        ExampleRow{
                                            spacing: 14
                                            icon_xs_btn := KitIconButtonXs{
                                                a11y_name: "Add tag"
                                                draw_icon.svg: mod.kit.icons.plus
                                            }
                                            icon_sm_btn := KitIconButtonSm{
                                                a11y_name: "Confirm edit"
                                                draw_icon.svg: mod.kit.icons.check
                                            }
                                            icon_md_btn := KitIconButton{
                                                a11y_name: "Next item"
                                                draw_icon.svg: mod.kit.icons.chevron_right
                                            }
                                            icon_lg_btn := KitIconButtonLg{
                                                a11y_name: "More info"
                                                draw_icon.svg: mod.kit.icons.info
                                            }
                                        }
                                    }
                                }
                                View{
                                    width: 280 height: Fit flow: Down
                                    TitleBar{
                                        Heading{text: "Tooltip & Disabled"}
                                        View{width: Fill height: 1}
                                        Copy{text: "a11y name"}
                                    }
                                    Box{
                                        ExampleRow{
                                            spacing: 18
                                            KitTooltip{
                                                text: "Shortcut: Cmd+K"
                                                icon_tipped_btn := KitIconButtonOutline{
                                                    a11y_name: "Search workspace"
                                                    draw_icon.svg: mod.kit.icons.search
                                                }
                                            }
                                            icon_disabled_btn := KitIconButton{
                                                a11y_name: "Locked action"
                                                enabled: false
                                                draw_icon.svg: mod.kit.icons.plus
                                            }
                                        }
                                    }
                                }
                            }

                            // Group 1: Foundation & Actions — K-001 Label
                            View{height: 40 width: Fill}
                            SectionTitle{text: "Label"}
                            View{height: 6 width: Fill}
                            Copy{text: "Geist typography with CJK fallback, shared typographic baselines and accessible single-line truncation." draw_text.text_style.font_size: 11.25}
                            View{height: 16 width: Fill}
                            TitleBar{
                                Heading{text: "Hierarchy"}
                                View{width: Fill height: 1}
                                Copy{text: "label/default · 4 presets"}
                            }
                            Box{
                                View{
                                    width: Fill height: Fit flow: Right align: Align{y: 0.5}
                                    padding: Inset{top: 24 bottom: 24 left: 24 right: 24} spacing: 28
                                    label_title := KitLabelTitle{text: "Notifications"}
                                    label_default := KitLabel{text: "Email address"}
                                    label_muted := KitLabelMuted{text: "Used for workspace alerts."}
                                    label_caption := KitLabelCaption{text: "Updated 2m ago"}
                                }
                            }
                            View{height: 14 width: Fill}
                            View{
                                width: Fill height: Fit flow: Right spacing: 16
                                View{
                                    width: Fill height: Fit flow: Down
                                    TitleBar{
                                        Heading{text: "Baseline consistency"}
                                        View{width: Fill height: 1}
                                        Copy{text: "EN · 中文 · mixed · empty"}
                                    }
                                    Box{
                                        View{
                                            width: Fill height: 84 flow: Right
                                            align: Align{x: 0.0 y: 0.0}
                                            padding: Inset{top: 34 left: 24 right: 24 bottom: 20}
                                            spacing: 18
                                            label_base_en := KitLabel{text: "Typography & Qgp"}
                                            label_base_zh := KitLabel{text: "中文排版基线一致"}
                                            label_base_mix := KitLabel{text: "Kit v0.1 混合"}
                                            label_base_empty := KitLabel{text: ""}
                                        }
                                    }
                                }
                                View{
                                    width: 266 height: Fit flow: Down
                                    TitleBar{
                                        Heading{text: "Single-line ellipsis"}
                                        View{width: Fill height: 1}
                                        Copy{text: "label/ellipsis"}
                                    }
                                    Box{
                                        View{
                                            width: Fill height: 84 flow: Down
                                            padding: Inset{top: 20 left: 24 right: 24 bottom: 16}
                                            spacing: 10
                                            label_ellipsis_zh := KitLabel{
                                                width: 210
                                                max_lines: 1
                                                text_overflow: TextOverflow.Ellipsis
                                                text: "中文长标题在受限宽度容器内单行省略但无障碍语义树仍保留完整原文说明"
                                            }
                                            label_ellipsis_en := KitLabelMuted{
                                                width: 210
                                                max_lines: 1
                                                text_overflow: TextOverflow.Ellipsis
                                                text: "Long workspace heading truncated with an ellipsis while retaining its full accessible name"
                                            }
                                        }
                                    }
                                }
                            }

                            // Group 1: Foundation & Actions — K-002 Icon
                            View{height: 40 width: Fill}
                            SectionTitle{text: "Icon"}
                            View{height: 6 width: Fill}
                            Copy{width: Fill text: "24×24 Lucide stroke icons. Decorative icons hide from assistive trees; missing SVGs show a placeholder." draw_text.text_style.font_size: 11.25}
                            View{height: 16 width: Fill}
                            View{
                                width: Fill height: Fit flow: Right spacing: 16
                                View{
                                    width: Fill height: Fit flow: Down
                                    TitleBar{
                                        Heading{text: "Sizes & Muted"}
                                        View{width: Fill height: 1}
                                        Copy{text: "icon/default · 12–20 px"}
                                    }
                                    Box{
                                        ExampleRow{
                                            spacing: 22
                                            icon_xs := KitIconXs{draw_icon.svg: mod.kit.icons.search}
                                            icon_sm := KitIconSm{draw_icon.svg: mod.kit.icons.search}
                                            icon_default := KitIcon{draw_icon.svg: mod.kit.icons.search}
                                            icon_lg := KitIconLg{draw_icon.svg: mod.kit.icons.search}
                                            icon_muted := KitIconMuted{draw_icon.svg: mod.kit.icons.settings}
                                        }
                                    }
                                }
                                View{
                                    width: 320 height: Fit flow: Down
                                    TitleBar{
                                        Heading{text: "Named & Missing fallback"}
                                        View{width: Fill height: 1}
                                        Copy{text: "icon/missing"}
                                    }
                                    Box{
                                        ExampleRow{
                                            spacing: 22
                                            icon_named := KitIcon{
                                                a11y_name: "Sync complete"
                                                draw_icon.svg: mod.kit.icons.check
                                            }
                                            icon_missing_decorative := KitIcon{}
                                            icon_missing_named := KitIconLg{
                                                a11y_name: "Missing glyph"
                                            }
                                        }
                                    }
                                }
                            }

                            // Group 2: Layout & Containers — K-003 Divider
                            View{height: 44 width: Fill}
                            TitleBar{
                                SectionTitle{text: "Divider"}
                                View{width: Fill height: 1}
                                Copy{text: "Layout & Containers · divider/default"}
                            }
                            Copy{text: "Device-pixel-snapped 1px separators across horizontal, labelled and vertical flex containers." draw_text.text_style.font_size: 11.25}
                            View{height: 16 width: Fill}
                            View{
                                width: Fill height: Fit flow: Right spacing: 16
                                View{
                                    width: Fill height: Fit flow: Down
                                    TitleBar{Heading{text: "Horizontal & Labelled"}}
                                    Box{
                                        View{
                                            width: Fill height: 120 flow: Down
                                            padding: Inset{top: 18 bottom: 18 left: 24 right: 24}
                                            spacing: 12
                                            KitLabel{text: "Workspace general"}
                                            divider_horizontal := KitDivider{}
                                            KitLabelMuted{text: "Continue with another method"}
                                            divider_labelled := KitDivider{text: "OR · 或"}
                                        }
                                    }
                                }
                                View{
                                    width: 300 height: Fit flow: Down
                                    TitleBar{
                                        Heading{text: "Vertical"}
                                        View{width: Fill height: 1}
                                        Copy{text: "divider/vertical"}
                                    }
                                    Box{
                                        View{
                                            width: Fill height: 120 flow: Right
                                            align: Align{x: 0.5 y: 0.5}
                                            padding: Inset{top: 36 bottom: 36 left: 20 right: 20}
                                            spacing: 16
                                            KitLabel{text: "Overview"}
                                            divider_vertical_a := KitDividerVertical{}
                                            KitLabel{text: "Tokens"}
                                            divider_vertical_b := KitDividerVertical{}
                                            KitLabelMuted{text: "125%"}
                                        }
                                    }
                                }
                            }
                            // Group 3: Inputs & Forms — K-006 TextInput
                            View{height: 44 width: Fill}
                            TitleBar{
                                SectionTitle{text: "TextInput"}
                                View{width: Fill height: 1}
                                Copy{text: "Inputs & Forms · text-input/default"}
                            }
                            Copy{width: Fill text: "IME-safe single-line inputs that preserve selection and undo history across controlled external write-backs." draw_text.text_style.font_size: 11.25}
                            View{height: 16 width: Fill}
                            View{
                                width: Fill height: Fit flow: Right spacing: 16
                                View{
                                    width: Fill height: Fit flow: Down
                                    TitleBar{
                                        Heading{text: "Sizes"}
                                        View{width: Fill height: 1}
                                        Copy{text: "28 · 32 · 36 px"}
                                    }
                                    Box{
                                        View{
                                            width: Fill height: Fit flow: Down
                                            padding: Inset{top: 18 bottom: 18 left: 24 right: 24}
                                            spacing: 12
                                            input_sm := KitTextInputSm{
                                                a11y_name: "Filter tokens"
                                                empty_text: "Filter tokens..."
                                            }
                                            input_default := KitTextInput{
                                                a11y_name: "Primary email"
                                                empty_text: "name@example.com"
                                            }
                                            input_lg := KitTextInputLg{
                                                a11y_name: "Project title"
                                                empty_text: "Project title"
                                            }
                                        }
                                    }
                                }
                                View{
                                    width: 340 height: Fit flow: Down
                                    TitleBar{
                                        Heading{text: "Invalid, Read-only & Disabled"}
                                        View{width: Fill height: 1}
                                        Copy{text: "states"}
                                    }
                                    Box{
                                        View{
                                            width: Fill height: Fit flow: Down
                                            padding: Inset{top: 18 bottom: 18 left: 24 right: 24}
                                            spacing: 12
                                            input_invalid := KitTextInput{
                                                a11y_name: "Invalid address"
                                                text: "bad..address"
                                                invalid: true
                                            }
                                            input_readonly := KitTextInput{
                                                a11y_name: "API key"
                                                text: "pk_live_01J9KIT"
                                                is_read_only: true
                                            }
                                            input_disabled := KitTextInput{
                                                a11y_name: "Archived email"
                                                text: "readonly@acme.dev"
                                                enabled: false
                                            }
                                        }
                                    }
                                }
                            }

                            // Group 3: Inputs & Forms — K-009 Field
                            View{height: 40 width: Fill}
                            TitleBar{
                                SectionTitle{text: "Field"}
                                View{width: Fill height: 1}
                                Copy{text: "Inputs & Forms · field/default"}
                            }
                            Copy{width: Fill text: "Accessible label, required state, helper copy and downward-wrapping validation errors that never squeeze the 32px input." draw_text.text_style.font_size: 11.25}
                            View{height: 16 width: Fill}
                            View{
                                width: Fill height: Fit flow: Right spacing: 16
                                View{
                                    width: Fill height: Fit flow: Down
                                    TitleBar{
                                        Heading{text: "Default & Controlled slug"}
                                        View{width: Fill height: 1}
                                        Copy{text: "field/required"}
                                    }
                                    Box{
                                        View{
                                            width: Fill height: Fit flow: Down
                                            padding: Inset{top: 18 bottom: 18 left: 24 right: 24}
                                            spacing: 16
                                            field_default := KitField{
                                                label: "Display name"
                                                placeholder: "Ada Lovelace"
                                                description: "Shown on commits and workspace activity."
                                            }
                                            field_required := KitField{
                                                label: "Workspace slug"
                                                placeholder: "acme-design"
                                                required: true
                                                description: "Spaces normalize to hyphens while keeping selection and undo."
                                            }
                                        }
                                    }
                                }
                                View{
                                    width: 340 height: Fit flow: Down
                                    TitleBar{
                                        Heading{text: "Wrapping error & Disabled"}
                                        View{width: Fill height: 1}
                                        Copy{text: "field/error"}
                                    }
                                    Box{
                                        View{
                                            width: Fill height: Fit flow: Down
                                            padding: Inset{top: 18 bottom: 18 left: 24 right: 24}
                                            spacing: 16
                                            field_error := KitField{
                                                label: "Webhook endpoint"
                                                placeholder: "https://hooks.acme.dev"
                                                text: "http://internal"
                                                required: true
                                                error: "必须使用 HTTPS 协议并提供公网域名，长错误文案向下换行而不挤压 32px 输入框。"
                                            }
                                            field_disabled := KitField{
                                                label: "Organization ID"
                                                text: "org_01J9MAKEPAD"
                                                description: "Managed by your enterprise identity provider."
                                                enabled: false
                                            }
                                        }
                                    }
                                }
                            }
                            // Group 3: Inputs & Forms — K-007 CheckBox & K-008 Switch
                            View{height: 40 width: Fill}
                            View{
                                width: Fill height: Fit flow: Right spacing: 16
                                View{
                                    width: Fill height: Fit flow: Down
                                    TitleBar{
                                        SectionTitle{text: "CheckBox"}
                                        View{width: Fill height: 1}
                                        Copy{text: "check-box/default · tri-state"}
                                    }
                                    Copy{width: Fill text: "Off, On and Mixed states with Space activation and controlled rollback." draw_text.text_style.font_size: 11.25}
                                    View{height: 14 width: Fill}
                                    Box{
                                        View{
                                            width: Fill height: Fit flow: Down
                                            padding: Inset{top: 20 bottom: 20 left: 24 right: 24}
                                            spacing: 14
                                            cb_default := KitCheckBox{
                                                text: "Accept terms and conditions"
                                            }
                                            cb_checked := KitCheckBox{
                                                text: "Send release digest"
                                                checked: true
                                            }
                                            cb_mixed := KitCheckBox{
                                                text: "Select all workspace scopes"
                                                indeterminate: true
                                            }
                                            cb_controlled := KitCheckBox{
                                                text: "Locked audit retention"
                                                checked: true
                                                controlled: true
                                            }
                                            cb_disabled := KitCheckBox{
                                                text: "Enterprise compliance"
                                                checked: true
                                                enabled: false
                                            }
                                        }
                                    }
                                }
                                View{
                                    width: 372 height: Fit flow: Down
                                    TitleBar{
                                        SectionTitle{text: "Switch"}
                                        View{width: Fill height: 1}
                                        Copy{text: "switch/default · 32×18 & 24×14"}
                                    }
                                    Copy{width: Fill text: "Click, drag, Space and Enter parity with controlled value rejection." draw_text.text_style.font_size: 11.25}
                                    View{height: 14 width: Fill}
                                    Box{
                                        View{
                                            width: Fill height: Fit flow: Down
                                            padding: Inset{top: 20 bottom: 20 left: 24 right: 24}
                                            spacing: 14
                                            sw_default := KitSwitch{
                                                text: "Airplane mode"
                                            }
                                            sw_checked := KitSwitch{
                                                width: Fill
                                                text: "Automatic backups"
                                                checked: true
                                                label_before: true
                                            }
                                            sw_sm := KitSwitchSm{
                                                text: "Compact telemetry"
                                                checked: true
                                            }
                                            sw_controlled := KitSwitch{
                                                text: "Hardware 2FA required"
                                                controlled: true
                                            }
                                            sw_disabled := KitSwitch{
                                                text: "Enforced SSO"
                                                checked: true
                                                enabled: false
                                            }
                                        }
                                    }
                                }
                            }

                            // Group 3: Inputs & Forms — K-010 Select
                            View{height: 40 width: Fill}
                            SectionTitle{text: "Select"}
                            View{height: 6 width: Fill}
                            Copy{text: "Stable option IDs preserved across reordering, non-committable disabled options and Escape focus restoration." draw_text.text_style.font_size: 11.25}
                            View{height: 16 width: Fill}
                            View{
                                width: Fill height: Fit flow: Right spacing: 18
                                View{
                                    width: 384 height: Fit flow: Down
                                    TitleBar{
                                        Heading{text: "Stable ID & Reorder"}
                                        View{width: Fill height: 1}
                                        Copy{text: "select/default"}
                                    }
                                    Box{
                                        View{
                                            width: Fill height: Fit flow: Down padding: 20 spacing: 12
                                            View{
                                                width: Fill height: Fit flow: Right spacing: 10 align: Align{y: 0.5}
                                                select_default := KitSelect{
                                                    width: 210
                                                    a11y_name: "Deployment region"
                                                    placeholder: "Select region"
                                                    option_ids: ["us-east", "gov-restricted", "eu-central", "ap-tokyo"]
                                                    options: ["US East (Virginia)", "GovCloud (Unsupported)", "EU Central (Frankfurt)", "AP Northeast (Tokyo)"]
                                                    disabled_ids: ["gov-restricted"]
                                                    selected_id: "us-east"
                                                }
                                                select_reorder_btn := KitButtonOutline{
                                                    height: 28
                                                    text: "Reorder regions"
                                                }
                                            }
                                            select_sm := KitSelectSm{
                                                width: 210
                                                a11y_name: "Release channel"
                                                placeholder: "Select channel"
                                                option_ids: ["stable", "beta", "nightly-locked"]
                                                options: ["Stable", "Beta", "Nightly (Locked)"]
                                                disabled_ids: ["nightly-locked"]
                                                selected_id: "stable"
                                            }
                                        }
                                    }
                                }
                                View{
                                    width: 384 height: Fit flow: Down
                                    TitleBar{
                                        Heading{text: "Validation & Disabled"}
                                        View{width: Fill height: 1}
                                        Copy{text: "invalid & tab skip"}
                                    }
                                    Box{
                                        View{
                                            width: Fill height: Fit flow: Down padding: 20 spacing: 12
                                            select_invalid := KitSelect{
                                                width: Fill
                                                a11y_name: "Missing runtime"
                                                placeholder: "Choose runtime..."
                                                invalid: true
                                                option_ids: ["node-22", "rust-stable"]
                                                options: ["Node.js 22 LTS", "Rust Stable"]
                                            }
                                            select_disabled := KitSelect{
                                                width: Fill
                                                a11y_name: "Locked tier"
                                                enabled: false
                                                option_ids: ["enterprise"]
                                                options: ["Enterprise Dedicated"]
                                                selected_id: "enterprise"
                                            }
                                        }
                                    }
                                }
                            }

                            // Group 4: Overlays & Menus — K-011 Tooltip & K-012 Dialog
                            View{height: 44 width: Fill}
                            KitDivider{text: "Overlays & Menus"}
                            View{height: 28 width: Fill}
                            View{
                                width: Fill height: Fit flow: Right spacing: 18
                                View{
                                    width: 384 height: Fit flow: Down
                                    SectionTitle{text: "Tooltip"}
                                    View{height: 6 width: Fill}
                                    Copy{
                                        width: Fill
                                        text: "Hover or keyboard-focus bubbles with automatic edge flipping."
                                        draw_text.text_style.font_size: 11.25
                                    }
                                    View{height: 16 width: Fill}
                                    TitleBar{
                                        Heading{text: "Placements"}
                                        View{width: Fill height: 1}
                                        Copy{text: "tooltip/default"}
                                    }
                                    Box{
                                        ExampleRow{
                                            spacing: 10
                                            KitTooltip{
                                                text: "Revealed on hover or keyboard focus"
                                                placement: KitTooltipSide.Top
                                                tooltip_default_btn := KitButtonOutline{
                                                    text: "Hover or focus"
                                                }
                                            }
                                            KitTooltip{
                                                text: "Flips upward near viewport bottom"
                                                placement: KitTooltipSide.Bottom
                                                tooltip_bottom_btn := KitButtonSecondary{
                                                    text: "Bottom flip"
                                                }
                                            }
                                            KitTooltip{
                                                text: "Clamps inboard near window edge"
                                                placement: KitTooltipSide.Right
                                                tooltip_side_btn := KitButtonGhost{
                                                    text: "Right edge"
                                                }
                                            }
                                        }
                                    }
                                }
                                View{
                                    width: 384 height: Fit flow: Down
                                    SectionTitle{text: "Dialog"}
                                    View{height: 6 width: Fill}
                                    Copy{
                                        width: Fill
                                        text: "Modal Tab trap, nested Select Escape unwinding and zero click-through."
                                        draw_text.text_style.font_size: 11.25
                                    }
                                    View{height: 16 width: Fill}
                                    TitleBar{
                                        Heading{text: "Modal & Destructive"}
                                        View{width: Fill height: 1}
                                        Copy{text: "dialog/default"}
                                    }
                                    Box{
                                        ExampleRow{
                                            spacing: 12
                                            dialog_open_btn := KitButton{
                                                text: "Open rollout dialog"
                                            }
                                            dialog_danger_btn := KitButtonDestructive{
                                                text: "Delete environment"
                                            }
                                        }
                                    }
                                }
                            }
                            View{height: 12 width: Fill}
                        }
                    }
                    Hairline{}
                    View{
                        width: Fill height: Fit flow: Down align: Align{x: 0.5}
                        padding: Inset{top: 10 bottom: 14 left: 20 right: 20}
                        View{
                            width: 786 height: Fit flow: Down
                            View{
                                width: Fill height: 28 flow: Right align: Align{y: 0.5}
                                Heading{text: "Inspector"}
                                View{width: Fill height: 1}
                                story_id := Copy{text: "button/default"}
                            }
                            Box{
                                View{
                                    width: Fill height: 52 flow: Right padding: Inset{left: 22 right: 18}
                                    spacing: 10 align: Align{y: 0.5}
                                    snippet := Copy{
                                        width: Fill
                                        max_lines: 1
                                        text_overflow: TextOverflow.Ellipsis
                                        text: "KitButton{}"
                                        draw_text +: {color: p.foreground text_style: theme.font_code{font_size: 10.5}}
                                    }
                                    next_story := KitButtonGhost{text: "Next story"}
                                    copy_code := KitButtonOutline{text: "Copy code"}
                                }
                                Hairline{}
                                View{
                                    width: Fill height: 44 flow: Right padding: Inset{left: 22 right: 18}
                                    spacing: 16 align: Align{y: 0.5}
                                    Copy{text: "Last click"}
                                    activity := Copy{text: "No events" draw_text.color: p.foreground}
                                    View{width: Fill height: 1}
                                    reset := KitButtonGhost{text: "Reset"}
                                }
                            }
                        }
                    }
                    rollout_dialog := KitDialog{
                        title: "Configure rollout"
                        description: "Press Escape inside the open Select menu to return here first; press Escape again to close the dialog."
                        confirm_text: "Save rollout"
                        cancel_text: "Cancel"
                        card +: {
                            body +: {
                                dlg_region_select := KitSelect{
                                    width: Fill
                                    a11y_name: "Rollout target"
                                    option_ids: ["us-east", "gov-locked", "eu-central"]
                                    options: ["US East (Primary)", "GovCloud (Unsupported)", "EU Central (Failover)"]
                                    disabled_ids: ["gov-locked"]
                                    selected_id: "us-east"
                                }
                                dlg_note_input := KitTextInput{
                                    width: Fill
                                    a11y_name: "Release note"
                                    empty_text: "Deployment summary..."
                                }
                            }
                        }
                    }
                    danger_dialog := KitDialog{
                        title: "Delete staging environment?"
                        description: "All preview deployments and logs will be permanently removed."
                        destructive: true
                        confirm_text: "Delete environment"
                        cancel_text: "Cancel"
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
    current: usize,
    #[rust]
    clicks: usize,
    #[rust]
    regions_reversed: bool,
}
impl App {
    fn update(&self, cx: &mut Cx) {
        let sample = &STORIES[self.current];
        self.ui
            .label(cx, ids!(group_name))
            .set_text(cx, sample.group.title());
        self.ui.label(cx, ids!(story_id)).set_text(cx, sample.id);
        self.ui
            .label(cx, ids!(snippet))
            .set_text(cx, &sample.snippet());
        let label = if self.clicks == 0 {
            "No events".to_owned()
        } else {
            format!("{} · {}", sample.label, self.clicks)
        };
        self.ui.label(cx, ids!(activity)).set_text(cx, &label);
        self.ui
            .button(cx, ids!(copy_code))
            .set_text(cx, "Copy code");
        let next = if base_theme(cx) == BaseTheme::Light {
            "Dark"
        } else {
            "Light"
        };
        self.ui.button(cx, ids!(theme_toggle)).set_text(cx, next);
    }

    fn default_region_options(reversed: bool) -> Vec<SelectOption> {
        let mut opts = vec![
            SelectOption::new("us-east", "US East (Virginia)"),
            SelectOption::disabled("gov-restricted", "GovCloud (Unsupported)"),
            SelectOption::new("eu-central", "EU Central (Frankfurt)"),
            SelectOption::new("ap-tokyo", "AP Northeast (Tokyo)"),
        ];
        if reversed {
            opts.reverse();
        }
        opts
    }

    fn reset_forms(&mut self, cx: &mut Cx) {
        self.regions_reversed = false;
        self.ui
            .kit_select(cx, ids!(select_default))
            .set_options(cx, Self::default_region_options(false));
        self.ui.kit_dialog(cx, ids!(rollout_dialog)).close(cx);
        self.ui.kit_dialog(cx, ids!(danger_dialog)).close(cx);
        for story in STORIES {
            let Some(widget) = story.widget else {
                continue;
            };
            match story.kind {
                StoryKind::TextInput { value, .. } => {
                    self.ui.kit_text_input(cx, widget).set_text_reset(cx, value);
                }
                StoryKind::Field { value, error, .. } => {
                    let field = self.ui.kit_field(cx, widget);
                    field.input().set_text_reset(cx, value);
                    field.set_error(cx, error);
                }
                StoryKind::CheckBox { state, .. } => {
                    self.ui.kit_check_box(cx, widget).set_state(cx, state);
                }
                StoryKind::Switch { checked, .. } => {
                    self.ui.kit_switch(cx, widget).set_checked(cx, checked);
                }
                StoryKind::Select { selected_id, .. } => {
                    let _ = self
                        .ui
                        .kit_select(cx, widget)
                        .set_selected_id(cx, selected_id);
                }
                _ => {}
            }
        }
    }

    fn story_activated(&mut self, cx: &mut Cx, actions: &Actions) -> Option<usize> {
        for (index, story) in STORIES.iter().enumerate() {
            let Some(widget) = story.widget else {
                continue;
            };
            match story.kind {
                StoryKind::Button { .. }
                | StoryKind::IconButton { .. }
                | StoryKind::Tooltip { .. } => {
                    if self.ui.button(cx, widget).clicked(actions) {
                        if story.id == "select/reorder" {
                            self.regions_reversed = !self.regions_reversed;
                            self.ui.kit_select(cx, ids!(select_default)).set_options(
                                cx,
                                Self::default_region_options(self.regions_reversed),
                            );
                        }
                        return Some(index);
                    }
                }
                StoryKind::Dialog { destructive } => {
                    if self.ui.button(cx, widget).clicked(actions) {
                        if destructive {
                            self.ui.kit_dialog(cx, ids!(danger_dialog)).open(cx);
                        } else {
                            self.ui.kit_dialog(cx, ids!(rollout_dialog)).open(cx);
                        }
                        return Some(index);
                    }
                }
                StoryKind::TextInput { .. } => {
                    let input = self.ui.kit_text_input(cx, widget);
                    if input.changed(actions).is_some() || input.returned(actions).is_some() {
                        return Some(index);
                    }
                }
                StoryKind::Field { .. } => {
                    let field = self.ui.kit_field(cx, widget);
                    if let Some(val) = field.changed(actions) {
                        if story.id == "field/required" && !field.input().is_composing() {
                            let normalized =
                                val.trim_start().replace(' ', "-").to_ascii_lowercase();
                            let _ = field.input().sync_external_text(cx, &normalized);
                            let err = if !normalized.is_empty() && normalized.len() < 3 {
                                "至少输入 3 个字符。"
                            } else {
                                ""
                            };
                            field.set_error(cx, err);
                        }
                        return Some(index);
                    }
                    if field.returned(actions).is_some() {
                        return Some(index);
                    }
                }
                StoryKind::CheckBox { .. }
                    if self.ui.kit_check_box(cx, widget).changed(actions).is_some() =>
                {
                    return Some(index);
                }
                StoryKind::Switch { .. }
                    if self.ui.kit_switch(cx, widget).changed(actions).is_some() =>
                {
                    return Some(index);
                }
                StoryKind::Select { .. }
                    if self.ui.kit_select(cx, widget).changed(actions).is_some() =>
                {
                    return Some(index);
                }
                _ => {}
            }
        }
        None
    }
}

impl MatchEvent for App {
    fn handle_startup(&mut self, cx: &mut Cx) {
        self.update(cx);
    }
    fn handle_actions(&mut self, cx: &mut Cx, actions: &Actions) {
        if self.ui.button(cx, ids!(theme_toggle)).clicked(actions) {
            let next = if base_theme(cx) == BaseTheme::Light {
                BaseTheme::Dark
            } else {
                BaseTheme::Light
            };
            set_base_theme(cx, next);
            cx.request_style_reload();
        } else if self.ui.button(cx, ids!(next_story)).clicked(actions) {
            self.current = (self.current + 1) % STORIES.len();
            self.update(cx);
        } else if self.ui.button(cx, ids!(copy_code)).clicked(actions) {
            cx.copy_to_clipboard(&STORIES[self.current].snippet());
            self.ui.button(cx, ids!(copy_code)).set_text(cx, "Copied");
        } else if self.ui.button(cx, ids!(reset)).clicked(actions) {
            self.current = 0;
            self.clicks = 0;
            self.reset_forms(cx);
            self.ui
                .view(cx, ids!(gallery_scroll))
                .set_scroll_pos(cx, dvec2(0.0, 0.0));
            self.update(cx);
        } else if let Some(index) = self.story_activated(cx, actions) {
            self.current = index;
            self.clicks += 1;
            self.update(cx);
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
        specimen::script_mod(vm);
        self::script_mod(vm)
    }
    fn handle_event(&mut self, cx: &mut Cx, event: &Event) {
        self.ui.handle_event(cx, event, &mut Scope::empty());
        self.match_event(cx, event);
        if matches!(event, Event::LiveEdit) {
            self.update(cx);
        }
    }
}
