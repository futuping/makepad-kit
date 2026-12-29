//! Documentation pages for optional `overlays` components (`K-021 KitPopover`, `K-022 KitContextMenu`).
use makepad_kit::prelude::*;

#[cfg(feature = "overlays")]
script_mod! {
    use mod.prelude.widgets.*
    use mod.widgets.*
    use mod.kit.*
    use mod.web.*
    use mod.web_ui.*
    let wp = mod.web_palette

    // K-021 Popover (`popover/default`, `popover/anchor-unmount`)
    mod.web_pages.PopoverPage = FlowView{
        width: Fill height: Fit flow: Down spacing: 22

        ShowcaseFigure{
            PreviewStage{
                FlowView{
                    width: 440 height: Fit flow: Down spacing: 12
                    FlowView{
                        width: Fill height: Fit flow: Right align: Align{ y: 0.5 } spacing: 10
                        pop_hero := KitPopover{
                            title: "Dimensions"
                            description: "Set the dimensions for the layer."
                            placement: KitPopoverPlacement.BottomStart
                            pop_hero_btn := KitButtonOutline{
                                text: "Open Popover"
                            }
                            panel +: {
                                body +: {
                                    pop_w_field := KitField{
                                        label: "Width"
                                        text: "100%"
                                    }
                                    pop_maxw_field := KitField{
                                        label: "Max. width"
                                        text: "320px"
                                    }
                                    FlowView{
                                        width: Fill height: Fit flow: Right align: Align{ x: 1.0 y: 0.5 } spacing: 8
                                        pop_apply_btn := KitButtonSm{
                                            text: "Apply"
                                        }
                                    }
                                }
                            }
                        }
                        pop_trap_btn := KitButtonSecondary{
                            text: "Background trap (0)"
                        }
                    }
                    pop_hero_status := KitLabelCaption{
                        text: "popover/default · Width: 100% · Max: 320px · LastClose: None"
                    }
                }
            }
            CodeTray{
                CodeNums{ text: " 1\n 2\n 3\n 4\n 5\n 6\n 7\n 8\n 9\n10\n11\n12" }
                CodeBody{
                    text: "// Cargo.toml: makepad-kit = { ..., features = [\"overlays\"] }\nuse mod.kit.*\n\ndimensions := KitPopover{\n    title: \"Dimensions\"\n    description: \"Set the dimensions for the layer.\"\n    KitButtonOutline{ text: \"Open Popover\" }\n    panel +: {\n        body +: {\n            KitField{ label: \"Width\" text: \"100%\" }\n        }\n    }\n}"
                }
            }
        }

        H2{ text: "4-Corner Flip & Scroll Tracking" }
        BodyCopy{
            text: "Popovers resolve post-layout coordinates, flip sides near window edges, follow scrolling anchors in real time, and auto-dismiss (`AnchorScrolledOut`) once the trigger scrolls completely out of its clipped viewport."
        }
        ShowcaseFigure{
            PreviewStage{
                FlowView{
                    width: 460 height: Fit flow: Down spacing: 10
                    RoundedView{
                        width: Fill height: 156
                        draw_bg +: {
                            color: wp.surface
                            border_color: wp.border
                            border_size: 1.0
                            border_radius: 10.0
                        }
                        pop_scroll_demo := ScrollYView{
                            width: Fill height: Fill flow: Down
                            padding: 12 spacing: 12
                            FlowView{
                                width: Fill height: Fit flow: Right spacing: 8
                                pop_corner_tl := KitPopover{
                                    title: "Top-Left Anchor"
                                    description: "Flips Top -> Bottom near viewport edge."
                                    placement: KitPopoverPlacement.TopStart
                                    KitButtonOutline{ height: 28 draw_bg.border_radius: 8.0 text: "Top-Left" }
                                    panel +: {
                                        body +: {
                                            KitLabelMuted{ text: "Scroll this box to watch live tracking." }
                                        }
                                    }
                                }
                                View{ width: Fill height: 1 }
                                pop_corner_tr := KitPopover{
                                    title: "Top-Right Anchor"
                                    description: "Clamps inboard against right edge."
                                    placement: KitPopoverPlacement.BottomEnd
                                    KitButtonOutline{ height: 28 draw_bg.border_radius: 8.0 text: "Top-Right" }
                                    panel +: {
                                        body +: {
                                            KitSwitchSm{ text: "Snap to grid" checked: true }
                                        }
                                    }
                                }
                            }
                            KitLabelCaption{
                                text: "Scroll down or click Jump +160px while a corner popover is open."
                            }
                            View{ width: Fill height: 190 }
                            KitLabelCaption{ text: "Bottom of scroll container." }
                        }
                    }
                    FlowView{
                        width: Fill height: Fit flow: Right align: Align{ y: 0.5 } spacing: 8
                        pop_scroll_jump_btn := KitButtonOutline{
                            height: 28
                            draw_bg.border_radius: 8.0
                            text: "Jump +160px"
                        }
                        pop_scroll_reset_btn := KitButtonGhost{
                            height: 28
                            draw_bg.border_radius: 8.0
                            text: "Reset scroll"
                        }
                        View{ width: Fill height: 1 }
                        pop_scroll_status := KitLabelCaption{
                            text: "Corner status: Ready"
                        }
                    }
                }
            }
            CodeTray{
                CodeNums{ text: " 1\n 2\n 3\n 4" }
                CodeBody{
                    text: "if let Some(reason) = pop.closed(actions) {\n    // OverlayCloseReason::{Escape, OutsidePointer, AnchorScrolledOut, AnchorUnmounted, ...}\n}"
                }
            }
        }

        H2{ text: "Anchor Unmount & Focus Return" }
        BodyCopy{
            text: "If an open popover's trigger or ancestor hides or unmounts (`popover/anchor-unmount`), `KitHost` immediately closes the floating card and releases its pointer lock so the window never freezes."
        }
        ShowcaseFigure{
            PreviewStage{
                FlowView{
                    width: 440 height: Fit flow: Down spacing: 10
                    FlowView{
                        width: Fill height: 34 flow: Right align: Align{ y: 0.5 } spacing: 10
                        pop_unmount_wrap := FlowView{
                            width: Fit height: Fit
                            pop_ephemeral := KitPopover{
                                title: "Ephemeral quota note"
                                description: "Unmounting the trigger cleans up locks immediately."
                                KitButtonSecondary{ text: "Ephemeral trigger" }
                                panel +: {
                                    body +: {
                                        KitTextInput{ width: Fill empty_text: "Focus inside popover..." }
                                        pop_ephemeral_delete_btn := KitButtonSm{
                                            text: "Delete anchor"
                                        }
                                    }
                                }
                            }
                        }
                        pop_toggle_mount_btn := KitButtonOutline{
                            height: 28
                            draw_bg.border_radius: 8.0
                            text: "Unmount trigger"
                        }
                    }
                    pop_unmount_status := KitLabelCaption{
                        text: "popover/anchor-unmount · Trigger: Mounted"
                    }
                }
            }
            CodeTray{
                CodeNums{ text: " 1\n 2" }
                CodeBody{
                    text: "// Hiding or dropping an ancestor auto-emits Closed(OverlayCloseReason::AnchorUnmounted)\nui.view(cx, ids!(anchor_row)).set_visible(cx, false);"
                }
            }
        }
    }

    // K-022 ContextMenu (`context-menu/default`, `context-menu/submenu-escape`)
    mod.web_pages.ContextMenuPage = FlowView{
        width: Fill height: Fit flow: Down spacing: 22

        ShowcaseFigure{
            PreviewStage{
                FlowView{
                    width: 460 height: Fit flow: Down spacing: 10
                    ctx_hero := KitContextMenu{
                        target_id: "workspace-canvas"
                        focusable_trigger: true
                        trigger_radius: 10.0
                        a11y_name: "Workspace canvas context menu"
                        RoundedView{
                            width: 460 height: 112
                            align: Center
                            flow: Down spacing: 6
                            draw_bg +: {
                                color: wp.surface
                                border_color: wp.border
                                border_size: 1.0
                                border_radius: 10.0
                            }
                            KitLabel{ text: "Right-click anywhere in this zone" }
                            KitLabelCaption{ text: "Or focus with Tab and press Shift+F10 / Enter" }
                        }
                    }
                    FlowView{
                        width: Fill height: Fit flow: Right align: Align{ y: 0.5 } spacing: 8
                        ctx_hero_open_btn := KitButtonOutline{
                            height: 28
                            draw_bg.border_radius: 8.0
                            text: "Open menu (Touch / A11y)"
                        }
                        View{ width: Fill height: 1 }
                        ctx_hero_status := KitLabelCaption{
                            text: "context-menu/default · Invocations: 0 · Last: None"
                        }
                    }
                }
            }
            CodeTray{
                CodeNums{ text: " 1\n 2\n 3\n 4\n 5\n 6\n 7\n 8\n 9\n10\n11" }
                CodeBody{
                    text: "// Cargo.toml: makepad-kit = { ..., features = [\"overlays\"] }\nctx.set_entries(cx, vec![\n    ContextMenuEntry::command(\"inspect\", \"Inspect quota\").with_shortcut(\"⌘I\"),\n    ContextMenuEntry::command(\"archive\", \"Archive (Locked)\").disabled(),\n    ContextMenuEntry::separator(),\n    ContextMenuEntry::submenu(\"share\", \"Share with team\", vec![\n        ContextMenuEntry::command(\"copy-link\", \"Copy invite link\"),\n    ]),\n    ContextMenuEntry::separator(),\n    ContextMenuEntry::command(\"delete\", \"Delete project\").destructive(),\n]);"
                }
            }
        }

        H2{ text: "Submenu Escape & Target Switching" }
        BodyCopy{
            text: "ArrowRight enters a submenu, ArrowLeft or a single Escape unwinds strictly one submenu level (`context-menu/submenu-escape`), and right-clicking directly from Row Alpha onto Row Beta binds the new target ID without reusing stale state."
        }
        ShowcaseFigure{
            PreviewStage{
                FlowView{
                    width: 460 height: Fit flow: Down spacing: 10
                    FlowView{
                        width: Fill height: Fit flow: Right spacing: 12
                        ctx_row_a := KitContextMenu{
                            target_id: "row-alpha"
                            focusable_trigger: true
                            trigger_radius: 10.0
                            a11y_name: "Row Alpha actions"
                            RoundedView{
                                width: 224 height: 64
                                padding: 12 flow: Down spacing: 4
                                draw_bg +: {
                                    color: wp.surface
                                    border_color: wp.border
                                    border_size: 1.0
                                    border_radius: 10.0
                                }
                                KitLabel{ text: "row-alpha · Core API" }
                                KitLabelCaption{ text: "Right-click or Shift+F10" }
                            }
                        }
                        ctx_row_b := KitContextMenu{
                            target_id: "row-beta"
                            focusable_trigger: true
                            trigger_radius: 10.0
                            a11y_name: "Row Beta actions"
                            RoundedView{
                                width: 224 height: 64
                                padding: 12 flow: Down spacing: 4
                                draw_bg +: {
                                    color: wp.surface
                                    border_color: wp.border
                                    border_size: 1.0
                                    border_radius: 10.0
                                }
                                KitLabel{ text: "row-beta · Edge Gateway" }
                                KitLabelCaption{ text: "Right-click or Shift+F10" }
                            }
                        }
                    }
                    FlowView{
                        width: Fill height: Fit flow: Right align: Align{ y: 0.5 } spacing: 8
                        ctx_open_a_btn := KitButtonOutline{
                            height: 28
                            draw_bg.border_radius: 8.0
                            text: "Actions: row-alpha"
                        }
                        ctx_open_b_btn := KitButtonOutline{
                            height: 28
                            draw_bg.border_radius: 8.0
                            text: "Actions: row-beta"
                        }
                        View{ width: Fill height: 1 }
                        ctx_rows_status := KitLabelCaption{
                            text: "Target: None · Command: None"
                        }
                    }
                }
            }
            CodeTray{
                CodeNums{ text: " 1\n 2\n 3\n 4" }
                CodeBody{
                    text: "if let Some((target_id, command_id)) = ctx.invoked(actions) {\n    // Guaranteed single execution per session with exact bound target_id\n}"
                }
            }
        }
    }
}

#[cfg(not(feature = "overlays"))]
script_mod! {
    use mod.prelude.widgets.*
    use mod.widgets.*

    mod.web_pages.PopoverPage = View{ visible: false }
    mod.web_pages.ContextMenuPage = View{ visible: false }
}
