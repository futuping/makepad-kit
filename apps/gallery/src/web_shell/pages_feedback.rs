//! Documentation pages for optional `feedback` components (`K-023 KitToast`,
//! `K-024 KitAlert`, `K-025 KitBadge`, `K-026 KitProgress`).
use makepad_kit::prelude::*;

#[cfg(feature = "feedback")]
script_mod! {
    use mod.prelude.widgets.*
    use mod.widgets.*
    use mod.kit.*
    use mod.web.*
    use mod.web_ui.*

    // K-024 Alert (`alert/default`, `alert/narrow-action`)
    mod.web_pages.AlertPage = FlowView{
        width: Fill height: Fit flow: Down spacing: 22

        ShowcaseFigure{
            PreviewStage{
                FlowView{
                    width: 480 height: Fit flow: Down spacing: 10
                    alert_hero_info := KitAlertInfo{
                        title: "Scheduled maintenance window"
                        description: "Read-only replica failover runs Sunday at 02:00 UTC with zero downtime."
                    }
                    alert_hero_success := KitAlertSuccess{
                        title: "Project workspace provisioned"
                        description: "All regional TLS certificates and audit sinks are active."
                        action_text: "View audit log"
                        dismissable: true
                    }
                    alert_hero_warn := KitAlertWarning{
                        title: "Storage quota at 85%"
                        description: "Automatic log compaction will trigger at 90% capacity."
                    }
                    alert_hero_err := KitAlertDestructive{
                        title: "Deployment health check failed"
                        description: "Canary instances returned HTTP 503; traffic remains pinned to v1.4."
                        action_text: "Retry check"
                    }
                    FlowView{
                        width: Fill height: Fit flow: Right align: Align{ y: 0.5 } spacing: 8
                        alert_restore_btn := KitButtonOutline{
                            height: 28
                            draw_bg.border_radius: 8.0
                            text: "Restore dismissed"
                        }
                    }
                    alert_hero_status := KitLabelCaption{
                        text: "alert/default · Role::Status (Polite) vs Role::Alert (Assertive) · Actions: 0"
                    }
                }
            }
            CodeTray{
                CodeNums{ text: " 1\n 2\n 3\n 4\n 5\n 6\n 7\n 8\n 9\n10\n11" }
                CodeBody{
                    text: "// Cargo.toml: makepad-kit = { ..., features = [\"feedback\"] }\nuse mod.kit.*\n\nKitAlertSuccess{\n    title: \"Project workspace provisioned\"\n    description: \"All regional TLS certificates and audit sinks are active.\"\n    action_text: \"View audit log\"\n    dismissable: true\n}\nKitAlertDestructive{ title: \"Deployment health check failed\" ... }"
                }
            }
        }

        H2{ text: "Narrow Viewport & 200% Font Wrap" }
        BodyCopy{
            text: "When constrained to a narrow container (`< 360px`) or scaled up to `200%` font size (`alert/narrow-action`), `KitAlert` automatically wraps its action row beneath the body copy so actions never clip or overlap long CJK/Latin translations."
        }
        ShowcaseFigure{
            PreviewStage{
                FlowView{
                    width: 460 height: Fit flow: Down spacing: 12
                    FlowView{
                        width: 268 height: Fit flow: Down
                        alert_narrow := KitAlertWarning{
                            title: "Storage quota approaching limit"
                            description: "In narrow viewports and 200% text scale, long descriptions wrap cleanly while keeping action buttons reachable."
                            action_text: "Upgrade quota"
                            dismissable: true
                        }
                    }
                    FlowView{
                        width: Fill height: Fit flow: Right align: Align{ y: 0.5 } spacing: 10
                        alert_200_sw := KitSwitchSm{
                            text: "200% font scale"
                            checked: false
                        }
                        alert_narrow_reset_btn := KitButtonOutline{
                            height: 28
                            draw_bg.border_radius: 8.0
                            text: "Restore alert"
                        }
                    }
                    alert_narrow_status := KitLabelCaption{
                        text: "alert/narrow-action · Wrapped: true · Scale: 100%"
                    }
                }
            }
            CodeTray{
                CodeNums{ text: " 1\n 2\n 3\n 4\n 5\n 6" }
                CodeBody{
                    text: "KitAlertWarning{\n    title: \"Storage quota approaching limit\"\n    description: \"In narrow viewports and 200% text scale, action buttons wrap cleanly.\"\n    action_text: \"Upgrade quota\"\n    font_scale: 2.0\n}"
                }
            }
        }
    }

    // K-025 Badge (`badge/default`, `badge/overflow`)
    mod.web_pages.BadgePage = FlowView{
        width: Fill height: Fit flow: Down spacing: 22

        ShowcaseFigure{
            PreviewStage{
                FlowView{
                    width: 460 height: Fit flow: Down spacing: 12
                    FlowView{
                        width: Fill height: Fit flow: Right align: Align{ y: 0.5 } spacing: 8
                        KitBadge{ text: "Default" }
                        KitBadgeSecondary{ text: "Secondary" }
                        KitBadgeOutline{ text: "Outline" }
                        KitBadgeDestructive{ text: "Destructive" }
                        badge_interactive_btn := KitBadgeButton{
                            text: "Plan: Pro (Click)"
                        }
                    }
                    badge_hero_status := KitLabelCaption{
                        text: "badge/default · Static badges skip Tab; KitBadgeButton clicks: 0"
                    }
                }
            }
            CodeTray{
                CodeNums{ text: " 1\n 2\n 3\n 4\n 5\n 6\n 7" }
                CodeBody{
                    text: "// Cargo.toml: makepad-kit = { ..., features = [\"feedback\"] }\nuse mod.kit.*\n\nKitBadge{ text: \"Default\" }\nKitBadgeSecondary{ text: \"Secondary\" }\nKitBadgeOutline{ text: \"Outline\" }\nKitBadgeDestructive{ text: \"Destructive\" }"
                }
            }
        }

        H2{ text: "Zero Policy, Overflow Cap & Ellipsis" }
        BodyCopy{
            text: "Numeric badges (`badge/overflow`) support `ShowZero` vs `HideZero` and cap visual counts at `max_count` (`99+`) while exposing the exact count (`100`) to screen readers. Long status labels truncate cleanly with `…` while preserving full accessible text."
        }
        ShowcaseFigure{
            PreviewStage{
                FlowView{
                    width: 460 height: Fit flow: Down spacing: 12
                    FlowView{
                        width: Fill height: Fit flow: Right align: Align{ y: 0.5 } spacing: 8
                        badge_count := KitBadgeDestructive{
                            has_count: true
                            count: 100
                            max_count: 99
                            a11y_prefix: "Unread alerts"
                        }
                        badge_long := KitBadgeOutline{
                            max_width: 156.0
                            text: "Enterprise Multi-Region Failover Active"
                        }
                    }
                    FlowView{
                        width: Fill height: Fit flow: Right align: Align{ y: 0.5 } spacing: 8
                        badge_set_0_btn := KitButtonOutline{
                            height: 28
                            draw_bg.border_radius: 8.0
                            text: "Count = 0"
                        }
                        badge_set_99_btn := KitButtonOutline{
                            height: 28
                            draw_bg.border_radius: 8.0
                            text: "Count = 99"
                        }
                        badge_set_100_btn := KitButtonOutline{
                            height: 28
                            draw_bg.border_radius: 8.0
                            text: "Count = 100"
                        }
                        badge_hide_zero_sw := KitSwitchSm{
                            text: "Hide zero"
                            checked: false
                        }
                    }
                    badge_overflow_status := KitLabelCaption{
                        text: "badge/overflow · Visual: \"99+\" · Accessible: \"Unread alerts: 100\""
                    }
                }
            }
            CodeTray{
                CodeNums{ text: " 1\n 2\n 3\n 4\n 5\n 6" }
                CodeBody{
                    text: "KitBadgeDestructive{\n    has_count: true\n    count: 100\n    max_count: 99\n    a11y_prefix: \"Unread alerts\" // Visual: \"99+\", a11y name: \"Unread alerts: 100\"\n}"
                }
            }
        }
    }

    // K-026 Progress (`progress/default`, `progress/reduced-motion`)
    mod.web_pages.ProgressPage = FlowView{
        width: Fill height: Fit flow: Down spacing: 22

        ShowcaseFigure{
            PreviewStage{
                FlowView{
                    width: 440 height: Fit flow: Down spacing: 12
                    prog_hero := KitProgress{
                        width: Fill
                        label: "Provisioning cluster"
                        show_value: true
                        value: 40.0
                    }
                    FlowView{
                        width: Fill height: Fit flow: Right align: Align{ y: 0.5 } spacing: 8
                        prog_indet_btn := KitButtonOutline{
                            height: 28
                            draw_bg.border_radius: 8.0
                            text: "Indeterminate"
                        }
                        prog_40_btn := KitButtonOutline{
                            height: 28
                            draw_bg.border_radius: 8.0
                            text: "40%"
                        }
                        prog_100_btn := KitButtonOutline{
                            height: 28
                            draw_bg.border_radius: 8.0
                            text: "100%"
                        }
                    }
                    prog_hero_status := KitLabelCaption{
                        text: "progress/default · Mode: Determinate(40%) · Complete: false"
                    }
                }
            }
            CodeTray{
                CodeNums{ text: " 1\n 2\n 3\n 4\n 5\n 6\n 7\n 8" }
                CodeBody{
                    text: "// Cargo.toml: makepad-kit = { ..., features = [\"feedback\"] }\nuse mod.kit.*\n\nKitProgress{\n    width: Fill\n    label: \"Provisioning cluster\"\n    show_value: true\n    value: 40.0\n}"
                }
            }
        }

        H2{ text: "Reduced Motion & Zero-Span Guard" }
        BodyCopy{
            text: "Enabling `reduced_motion: true` (`progress/reduced-motion`), completing to `100%`, or hiding the widget immediately stops continuous `NextFrame` redraws. Equal bounds (`min == max`) clamp cleanly without division-by-zero `NaN`."
        }
        ShowcaseFigure{
            PreviewStage{
                FlowView{
                    width: 440 height: Fit flow: Down spacing: 12
                    prog_rm := KitProgress{
                        width: Fill
                        label: "Background index sync"
                        show_value: true
                        indeterminate: true
                        reduced_motion: true
                    }
                    FlowView{
                        width: Fill height: Fit flow: Right align: Align{ y: 0.5 } spacing: 10
                        prog_rm_sw := KitSwitchSm{
                            text: "Reduced motion (static bar, 0 redraw loop)"
                            checked: true
                        }
                    }
                    prog_rm_status := KitLabelCaption{
                        text: "progress/reduced-motion · ContinuousRedraw: false"
                    }
                }
            }
            CodeTray{
                CodeNums{ text: " 1\n 2\n 3\n 4\n 5" }
                CodeBody{
                    text: "KitProgress{\n    label: \"Background index sync\"\n    indeterminate: true\n    reduced_motion: true // Renders static indicator; halts NextFrame loop\n}"
                }
            }
        }
    }

    // K-023 Toast (`toast/default`, `toast/pause-queue`)
    mod.web_pages.ToastPage = FlowView{
        width: Fill height: Fit flow: Down spacing: 22

        ShowcaseFigure{
            PreviewStage{
                FlowView{
                    width: 460 height: Fit flow: Down spacing: 12
                    toast_focus_probe := KitTextInput{
                        width: 320
                        a11y_name: "Toast focus preservation input"
                        empty_text: "Focus here, then trigger toasts (zero focus theft)..."
                    }
                    FlowView{
                        width: Fill height: Fit flow: Right align: Align{ y: 0.5 } spacing: 8
                        toast_success_btn := KitButton{
                            height: 28
                            draw_bg.border_radius: 8.0
                            text: "Show Success Toast"
                        }
                        toast_err_btn := KitButtonOutline{
                            height: 28
                            draw_bg.border_radius: 8.0
                            text: "Show Error + Undo"
                        }
                        toast_dedup_btn := KitButtonOutline{
                            height: 28
                            draw_bg.border_radius: 8.0
                            text: "Update Same ID"
                        }
                    }
                    toast_hero_status := KitLabelCaption{
                        text: "toast/default · Visible: 0 · Queued: 0 · Actions: 0"
                    }
                }
            }
            CodeTray{
                CodeNums{ text: " 1\n 2\n 3\n 4\n 5\n 6\n 7\n 8\n 9" }
                CodeBody{
                    text: "// Cargo.toml: makepad-kit = { ..., features = [\"feedback\"] }\nuse mod.kit.*\n\ntoaster := KitToast{ max_visible: 3 }\n// In handle_actions (never steals focus from active input):\ntoaster.show(cx, ToastSpec::new(\"deploy-1\", \"Project created\")\n    .with_tone(ToastTone::Success)\n    .with_action(\"Undo\"));"
                }
            }
        }

        H2{ text: "Overflow Queue, Hover Pause & Clear" }
        BodyCopy{
            text: "Concurrent bursts above `max_visible` wait in a FIFO queue (`toast/pause-queue`) without losing countdown budget. Hovering any toast card or tabbing into its Action/Close buttons pauses timers and resumes remaining duration on leave."
        }
        ShowcaseFigure{
            PreviewStage{
                FlowView{
                    width: 460 height: Fit flow: Down spacing: 12
                    FlowView{
                        width: Fill height: Fit flow: Right align: Align{ y: 0.5 } spacing: 8
                        toast_burst_btn := KitButtonOutline{
                            height: 28
                            draw_bg.border_radius: 8.0
                            text: "Enqueue 5 Toasts"
                        }
                        toast_step_btn := KitButtonOutline{
                            height: 28
                            draw_bg.border_radius: 8.0
                            text: "Advance +2s"
                        }
                        toast_clear_btn := KitButtonGhost{
                            height: 28
                            draw_bg.border_radius: 8.0
                            text: "Clear all"
                        }
                    }
                    toast_queue_status := KitLabelCaption{
                        text: "toast/pause-queue · Paused: false · Dismissed: 0"
                    }
                }
            }
            CodeTray{
                CodeNums{ text: " 1\n 2\n 3\n 4" }
                CodeBody{
                    text: "// Deterministic time advance for virtual-clock / integration tests:\nlet expired_ids = toaster.advance_time_ms(cx, 2_000);\n// Clean teardown on unmount / window close:\ntoaster.teardown(cx);"
                }
            }
        }

        portal_toaster := KitToast{
            max_visible: 3
        }
    }

    // K-038 EmptyState (`empty-state/default`, `empty-state/filtered-empty`)
    mod.web_pages.EmptyStatePage = FlowView{
        width: Fill height: Fit flow: Down spacing: 22

        ShowcaseFigure{
            PreviewStage{
                FlowView{
                    width: 500 height: Fit flow: Down spacing: 12
                    empty_filter_input := KitTextInput{
                        width: Fill
                        a11y_name: "Empty state filter query"
                        text: "region:mars-west-9"
                    }
                    empty_hero := KitEmptyStateFiltered{
                        width: Fill
                    }
                    FlowView{
                        width: Fill height: Fit flow: Right align: Align{ y: 0.5 } spacing: 8
                        empty_mode_init_btn := KitButtonOutline{
                            height: 28 draw_bg.border_radius: 8.0 text: "Initial Empty"
                        }
                        empty_mode_filt_btn := KitButtonOutline{
                            height: 28 draw_bg.border_radius: 8.0 text: "Filtered Empty"
                        }
                        empty_mode_perm_btn := KitButtonOutline{
                            height: 28 draw_bg.border_radius: 8.0 text: "No Permission (0 CTA)"
                        }
                        empty_mode_err_btn := KitButtonOutline{
                            height: 28 draw_bg.border_radius: 8.0 text: "Error + Retry"
                        }
                    }
                    FlowView{
                        width: Fill height: Fit flow: Right align: Align{ y: 0.5 } spacing: 10
                        empty_loading_sw := KitSwitchSm{
                            text: "Loading anti-flash (suppress 'No data')"
                            checked: false
                        }
                    }
                    empty_hero_status := KitLabelCaption{
                        text: "empty-state/filtered-empty · Mode: FilteredEmpty · Loading: false · Actions: 0"
                    }
                }
            }
            CodeTray{
                CodeNums{ text: " 1\n 2\n 3\n 4\n 5\n 6\n 7" }
                CodeBody{
                    text: "// Cargo.toml: makepad-kit = { ..., features = [\"feedback\"] }\nuse mod.kit.*\n\nempty := KitEmptyStateFiltered{ width: Fill }\nempty.set_focus_return_target(&filter_input);\n// `NoPermission` hides unauthorized CTAs; `loading: true` suppresses premature 'No data' flash."
                }
            }
        }

        H2{ text: "Permission Gate, Loading Anti-Flash & Clear-Filter Focus Return" }
        BodyCopy{
            text: "`KitEmptyState` distinguishes `InitialEmpty`, `FilteredEmpty`, `NoPermission`, and `Error`. In `NoPermission`, unauthorized creation/mutation buttons are strictly suppressed; while `loading: true`, empty copy and buttons stay suppressed so 'No data' never flashes; and activating `Clear filter` (`empty-state/filtered-empty`) fires once and returns keyboard focus to the registered filter input."
        }
    }
}

#[cfg(not(feature = "feedback"))]
script_mod! {
    use mod.prelude.widgets.*
    use mod.widgets.*

    mod.web_pages.AlertPage = View{ visible: false }
    mod.web_pages.BadgePage = View{ visible: false }
    mod.web_pages.EmptyStatePage = View{ visible: false }
    mod.web_pages.ProgressPage = View{ visible: false }
    mod.web_pages.ToastPage = View{ visible: false }
}
