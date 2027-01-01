//! Optional `overlays`, `workbench`, `adaptive`, `data`, and `rich-text` `shadcn/ui Base` pages (`v0.6`):
//! - `K-086 AlertDialog` (`overlays`), `K-087 DropdownMenu` (`overlays`), `K-088 HoverCard` (`overlays`)
//! - `K-089 Menubar` (`workbench`), `K-090 NavigationMenu` (`workbench`)
//! - `K-091 Carousel` (`adaptive`), `K-092 Sheet` (`adaptive`)
//! - `K-093 Chart` (`data`, `data-chart/default`)
//! - `K-094 Bubble` (`rich-text`), `K-095 Marker` (`rich-text`), `K-096 Message` (`rich-text`),
//!   `K-097 MessageScroller` (`rich-text`), `K-098 Trace` (`rich-text`)

use makepad_kit::makepad_widgets::*;
#[cfg(any(
    feature = "overlays",
    feature = "workbench",
    feature = "adaptive",
    feature = "data",
    feature = "rich-text"
))]
use makepad_kit::prelude::*;

mod overlays_ext_script {
    use makepad_kit::makepad_widgets::*;

    #[cfg(feature = "overlays")]
    script_mod! {
        use mod.prelude.widgets.*
        use mod.widgets.*
        use mod.kit.*
        use mod.web_ui.*

        mod.web_pages.ShadcnOverlayModals = FlowView{
            width: 0 height: 0
            shx_adlg_modal := KitAlertDialog{
                title: "Revoke production API token?"
                description: "Services authenticating with tok_live_98f2 will immediately fail until rotated. Backdrop click-away is disabled."
                action_text: "Revoke token"
                cancel_text: "Cancel"
                destructive: true
            }
        }

        mod.web_pages.AlertDialogPage = FlowView{
            width: Fill height: Fit flow: Down spacing: 22
            ShowcaseFigure{
                PreviewStage{
                    FlowView{
                        width: 440 height: Fit flow: Down spacing: 12
                        FlowView{
                            width: Fill height: Fit flow: Right align: Align{ y: 0.5 } spacing: 10
                            shx_adlg_open_btn := KitButtonDestructive{ text: "Revoke API Token" }
                        }
                        shx_adlg_status := KitLabelCaption{
                            text: "alert-dialog/default · Focuses Cancel first; blocks scrim click-away"
                        }
                    }
                }
                CodeTray{
                    CodeNums{ text: " 1\n 2\n 3\n 4\n 5\n 6\n 7" }
                    CodeBody{
                        text: "// Cargo.toml: makepad-kit = { ..., features = [\"overlays\"] }\nuse mod.kit.*\n\nKitAlertDialogDestructive{\n    title: \"Revoke production API token?\"\n    action_text: \"Revoke token\"\n}"
                    }
                }
            }
            H2{ text: "Non-Dismissable Backdrop & Safe Cancel Initial Focus" }
            BodyCopy{
                text: "Unlike `KitDialog`, `KitAlertDialog` absorbs backdrop clicks without dismissing, omits the top-right `×` close button, and places initial focus on `Cancel` so accidental `Enter` presses never trigger destructive actions."
            }
        }

        mod.web_pages.DropdownMenuPage = FlowView{
            width: Fill height: Fit flow: Down spacing: 22
            ShowcaseFigure{
                PreviewStage{
                    FlowView{
                        width: 440 height: Fit flow: Down spacing: 12
                        FlowView{
                            width: Fill height: Fit flow: Right align: Align{ y: 0.5 } spacing: 10
                            shx_ddm_hero := KitDropdownMenu{ text: "Workspace Actions" }
                        }
                        shx_ddm_status := KitLabelCaption{
                            text: "dropdown-menu/default · Action shortcuts, Checkbox items & Radio groups"
                        }
                    }
                }
                CodeTray{
                    CodeNums{ text: " 1\n 2\n 3\n 4\n 5" }
                    CodeBody{
                        text: "// Cargo.toml: makepad-kit = { ..., features = [\"overlays\"] }\nuse mod.kit.*\n\nKitDropdownMenu{ text: \"Workspace Actions\" }\n// Supports headers, separators, shortcuts, checkboxes & radio groups."
                    }
                }
            }
            H2{ text: "Checkable Items, Radio Groups & Edge Flip" }
            BodyCopy{
                text: "`KitDropdownMenu` floats in `OverlayTier::Popup` with `sweep_lock`, keyboard `ArrowUp`/`ArrowDown`/`Home`/`Escape` navigation, checkable items, mutually exclusive radio items, and 4-corner viewport clamping."
            }
        }

        mod.web_pages.HoverCardPage = FlowView{
            width: Fill height: Fit flow: Down spacing: 22
            ShowcaseFigure{
                PreviewStage{
                    FlowView{
                        width: 440 height: Fit flow: Down spacing: 12
                        FlowView{
                            width: Fill height: Fit flow: Right align: Align{ y: 0.5 } spacing: 6
                            KitLabelMuted{ text: "Maintained by" }
                            shx_hc_hero := KitHoverCard{ trigger_text: "@makepad-kit" }
                            KitLabelMuted{ text: "(hover or Tab-focus)" }
                        }
                        KitLabelCaption{
                            text: "hover-card/default · 180ms hover-intent open & pointer-crossing grace timer"
                        }
                    }
                }
                CodeTray{
                    CodeNums{ text: " 1\n 2\n 3\n 4\n 5\n 6" }
                    CodeBody{
                        text: "// Cargo.toml: makepad-kit = { ..., features = [\"overlays\"] }\nuse mod.kit.*\n\nKitHoverCard{\n    trigger_text: \"@makepad-kit\"\n    card_handle: \"@makepad-kit · Base UI\"\n}"
                    }
                }
            }
            H2{ text: "Hover-Intent & Pointer-Crossing Grace Window" }
            BodyCopy{
                text: "`KitHoverCard` delays opening briefly to prevent accidental flyovers and keeps the floating preview open while moving the cursor across the gap onto the card."
            }
        }
    }

    #[cfg(not(feature = "overlays"))]
    script_mod! {
        use mod.prelude.widgets.*
        use mod.widgets.*
        mod.web_pages.ShadcnOverlayModals = View{ visible: false }
        mod.web_pages.AlertDialogPage = View{ visible: false }
        mod.web_pages.DropdownMenuPage = View{ visible: false }
        mod.web_pages.HoverCardPage = View{ visible: false }
    }
}

mod workbench_ext_script {
    use makepad_kit::makepad_widgets::*;

    #[cfg(feature = "workbench")]
    script_mod! {
        use mod.prelude.widgets.*
        use mod.widgets.*
        use mod.kit.*
        use mod.web_ui.*

        mod.web_pages.MenubarPage = FlowView{
            width: Fill height: Fit flow: Down spacing: 22
            ShowcaseFigure{
                PreviewStage{
                    FlowView{
                        width: 460 height: Fit flow: Down spacing: 12
                        shx_mbar_hero := KitMenubar{}
                        shx_mbar_status := KitLabelCaption{
                            text: "menubar/default · Click File/Edit/View/Profiles; hover across menus while open"
                        }
                    }
                }
                CodeTray{
                    CodeNums{ text: " 1\n 2\n 3\n 4\n 5" }
                    CodeBody{
                        text: "// Cargo.toml: makepad-kit = { ..., features = [\"workbench\"] }\nuse mod.kit.*\n\nKitMenubar{}\n// Desktop horizontal menubar with ArrowLeft/ArrowRight & hover switching."
                    }
                }
            }
            H2{ text: "Cross-Menu Hover & Keyboard Switching" }
            BodyCopy{
                text: "Once any top-level menu in `KitMenubar` is open, moving the pointer or pressing `ArrowLeft`/`ArrowRight` switches adjacent menus immediately without extra clicks."
            }
        }

        mod.web_pages.NavigationMenuPage = FlowView{
            width: Fill height: Fit flow: Down spacing: 22
            ShowcaseFigure{
                PreviewStage{
                    FlowView{
                        width: 500 height: Fit flow: Down spacing: 12
                        shx_navm_hero := KitNavigationMenu{}
                        shx_navm_status := KitLabelCaption{
                            text: "navigation-menu/default · 2-column rich link preview popover"
                        }
                    }
                }
                CodeTray{
                    CodeNums{ text: " 1\n 2\n 3\n 4\n 5" }
                    CodeBody{
                        text: "// Cargo.toml: makepad-kit = { ..., features = [\"workbench\"] }\nuse mod.kit.*\n\nKitNavigationMenu{}\n// Multi-column link cards + direct action items."
                    }
                }
            }
            H2{ text: "Multi-Column Link Preview Cards" }
            BodyCopy{
                text: "`KitNavigationMenu` pairs top-level header triggers with 2-column rich link cards and direct navigation items, closing cleanly on selection or `Escape`."
            }
        }
    }

    #[cfg(not(feature = "workbench"))]
    script_mod! {
        use mod.prelude.widgets.*
        use mod.widgets.*
        mod.web_pages.MenubarPage = View{ visible: false }
        mod.web_pages.NavigationMenuPage = View{ visible: false }
    }
}

mod adaptive_ext_script {
    use makepad_kit::makepad_widgets::*;

    #[cfg(feature = "adaptive")]
    script_mod! {
        use mod.prelude.widgets.*
        use mod.widgets.*
        use mod.kit.*
        use mod.web_ui.*

        mod.web_pages.ShadcnAdaptiveModals = FlowView{
            width: 0 height: 0
            shx_sheet_modal := KitSheet{
                title: "Edit workspace profile"
                description: "Slide-over sheet preserves live input drafts across Top/Right/Bottom/Left sides."
                confirm_text: "Save changes"
                cancel_text: "Close"
                panel +: {
                    body +: {
                        shx_sheet_name := KitField{
                            label: "Display name"
                            input +: { text: "Acme · Makepad Kit" }
                        }
                        shx_sheet_handle := KitField{
                            label: "Handle"
                            input +: { text: "@futuping" }
                        }
                    }
                }
            }
        }

        mod.web_pages.CarouselPage = FlowView{
            width: Fill height: Fit flow: Down spacing: 22
            ShowcaseFigure{
                PreviewStage{
                    FlowView{
                        width: 520 height: Fit flow: Down spacing: 12
                        shx_car_hero := KitCarousel{ width: Fill }
                        FlowView{
                            width: Fill height: Fit flow: Right align: Align{ y: 0.5 } spacing: 10
                            shx_car_loop_sw := KitSwitchSm{ text: "Loop wrap around", checked: false }
                        }
                        shx_car_status := KitLabelCaption{
                            text: "carousel/default · Slide 1 of 5 · Drag, click ‹/› or press ArrowLeft/ArrowRight"
                        }
                    }
                }
                CodeTray{
                    CodeNums{ text: " 1\n 2\n 3\n 4\n 5" }
                    CodeBody{
                        text: "// Cargo.toml: makepad-kit = { ..., features = [\"adaptive\"] }\nuse mod.kit.*\n\nKitCarousel{ width: Fill, loop_slides: true }"
                    }
                }
            }
            H2{ text: "Swipe Thresholds, Pagination Pills & Keyboard Stepping" }
            BodyCopy{
                text: "`KitCarousel` supports pointer swipe gestures (`36px` commit threshold), circular `‹`/`›` controls, clickable pill indicators, and bounded or looping wraparound."
            }
        }

        mod.web_pages.SheetPage = FlowView{
            width: Fill height: Fit flow: Down spacing: 22
            ShowcaseFigure{
                PreviewStage{
                    FlowView{
                        width: 480 height: Fit flow: Down spacing: 12
                        FlowView{
                            width: Fill height: Fit flow: Right align: Align{ y: 0.5 } spacing: 8
                            shx_sheet_right_btn := KitButton{ text: "Open Right" }
                            shx_sheet_left_btn := KitButtonOutline{ text: "Left" }
                            shx_sheet_top_btn := KitButtonOutline{ text: "Top" }
                            shx_sheet_bottom_btn := KitButtonOutline{ text: "Bottom" }
                        }
                        shx_sheet_status := KitLabelCaption{
                            text: "sheet/default · 4-edge modal Sheet with Tab trap & opener focus restore"
                        }
                    }
                }
                CodeTray{
                    CodeNums{ text: " 1\n 2\n 3\n 4\n 5\n 6" }
                    CodeBody{
                        text: "// Cargo.toml: makepad-kit = { ..., features = [\"adaptive\"] }\nuse mod.kit.*\n\nKitSheet{ side: mod.kit.KitSheetSide.Right, title: \"Edit profile\" }\nKitSheetLeft{ ... }\nKitSheetBottom{ ... }"
                    }
                }
            }
            H2{ text: "Four-Side Edge Alignment & Live Draft Continuity" }
            BodyCopy{
                text: "`KitSheet` extends Dialog to anchor flush against the `Top`, `Right`, `Bottom`, or `Left` viewport edge while trapping `Tab` focus and preserving inner field drafts."
            }
        }
    }

    #[cfg(not(feature = "adaptive"))]
    script_mod! {
        use mod.prelude.widgets.*
        use mod.widgets.*
        mod.web_pages.ShadcnAdaptiveModals = View{ visible: false }
        mod.web_pages.CarouselPage = View{ visible: false }
        mod.web_pages.SheetPage = View{ visible: false }
    }
}

mod chart_script {
    use makepad_kit::makepad_widgets::*;

    #[cfg(feature = "data")]
    script_mod! {
        use mod.prelude.widgets.*
        use mod.widgets.*
        use mod.kit.*
        use mod.web_ui.*

        mod.web_pages.ChartPage = FlowView{
            width: Fill height: Fit flow: Down spacing: 22
            ShowcaseFigure{
                PreviewStage{
                    FlowView{
                        width: 540 height: Fit flow: Down spacing: 12
                        shx_chart_hero := KitChart{ width: Fill }
                        FlowView{
                            width: Fill height: Fit flow: Right align: Align{ y: 0.5 } spacing: 8
                            shx_chart_bar_btn := KitButtonOutline{ height: 28 draw_bg.border_radius: 8.0 text: "Bar" }
                            shx_chart_line_btn := KitButtonOutline{ height: 28 draw_bg.border_radius: 8.0 text: "Line" }
                            shx_chart_area_btn := KitButtonOutline{ height: 28 draw_bg.border_radius: 8.0 text: "Area" }
                        }
                        shx_chart_status := KitLabelCaption{
                            text: "data-chart/default · Hover bars/points for readout; click legend to toggle series"
                        }
                    }
                }
                CodeTray{
                    CodeNums{ text: " 1\n 2\n 3\n 4\n 5\n 6" }
                    CodeBody{
                        text: "// Cargo.toml: makepad-kit = { ..., features = [\"data\"] }\nuse mod.kit.*\n\nKitChart{ width: Fill }\nKitChartLine{ width: Fill }\nKitChartArea{ width: Fill }"
                    }
                }
            }
            H2{ text: "Semantic Chart Palette & Interactive Crosshair" }
            BodyCopy{
                text: "`KitChart` renders multi-series `Bar`, `Line`, and gradient `Area` plots using `mod.kit.palette.chart_1..5`, complete with pointer hover readouts, clickable series legend toggles (minimum 1 active), and screen-reader summaries."
            }
        }
    }

    #[cfg(not(feature = "data"))]
    script_mod! {
        use mod.prelude.widgets.*
        use mod.widgets.*
        mod.web_pages.ChartPage = View{ visible: false }
    }
}

mod conversation_script {
    use makepad_kit::makepad_widgets::*;

    #[cfg(feature = "rich-text")]
    script_mod! {
        use mod.prelude.widgets.*
        use mod.widgets.*
        use mod.kit.*
        use mod.web_ui.*

        mod.web_pages.BubblePage = FlowView{
            width: Fill height: Fit flow: Down spacing: 22
            ShowcaseFigure{
                PreviewStage{
                    FlowView{
                        width: 500 height: Fit flow: Down spacing: 14
                        KitBubbleUser{
                            text: "Can we ship all 90 Makepad Kit components in pure Rust + WebGL2?"
                        }
                        KitBubble{
                            text: "Yes — every control uses device-pixel-snapped Euclidean SDF shaders, sub-3ms selection, and zero-echo state machines."
                        }
                        KitLabelCaption{
                            text: "bubble/default · User & Assistant speech surfaces with interactive reaction pills"
                        }
                    }
                }
                CodeTray{
                    CodeNums{ text: " 1\n 2\n 3\n 4\n 5" }
                    CodeBody{
                        text: "// Cargo.toml: makepad-kit = { ..., features = [\"rich-text\"] }\nuse mod.kit.*\n\nKitBubbleUser{ text: \"Question\" }\nKitBubble{ text: \"Assistant reply\" }"
                    }
                }
            }
            H2{ text: "Directional Alignment & Reaction Counters" }
            BodyCopy{
                text: "`KitBubble` and `KitBubbleUser` pair conversational surface contrast with live toggleable reaction pills."
            }
        }

        mod.web_pages.MarkerPage = FlowView{
            width: Fill height: Fit flow: Down spacing: 22
            ShowcaseFigure{
                PreviewStage{
                    FlowView{
                        width: 500 height: Fit flow: Down spacing: 10
                        KitMarker{ text: "Today · 03:30 AM" }
                        KitMarkerInfo{ text: "Model switched to Rust WebGL2 pipeline" }
                        KitMarkerSuccess{ text: "All 90 components & 5 blocks verified" }
                        KitMarkerWarning{ text: "Rate limit at 80% capacity" }
                        KitMarkerDestructive{ text: "Connection interrupted — reconnected" }
                        KitLabelCaption{
                            text: "marker/default · Default, Info, Success, Warning & Destructive timeline markers"
                        }
                    }
                }
                CodeTray{
                    CodeNums{ text: " 1\n 2\n 3\n 4\n 5\n 6" }
                    CodeBody{
                        text: "// Cargo.toml: makepad-kit = { ..., features = [\"rich-text\"] }\nuse mod.kit.*\n\nKitMarker{ text: \"Today · 03:30 AM\" }\nKitMarkerSuccess{ text: \"Deployment verified\" }"
                    }
                }
            }
            H2{ text: "Timeline & Checkpoint Dividers" }
            BodyCopy{
                text: "`KitMarker` renders centered pill checkpoints flanked by `1px` hairline rules across 5 semantic tones."
            }
        }

        mod.web_pages.MessagePage = FlowView{
            width: Fill height: Fit flow: Down spacing: 22
            ShowcaseFigure{
                PreviewStage{
                    FlowView{
                        width: 520 height: Fit flow: Down spacing: 14
                        KitMessage{
                            author: "Makepad Agent"
                            timestamp: "03:32 AM"
                            text: "Symmetric 18px Euclidean corners, 1-click code copy, and exact Find-in-Page Geist spans are active."
                        }
                        KitLabelCaption{
                            text: "message/default · Avatar initials + author/timestamp + Copy & Retry actions"
                        }
                    }
                }
                CodeTray{
                    CodeNums{ text: " 1\n 2\n 3\n 4\n 5\n 6\n 7" }
                    CodeBody{
                        text: "// Cargo.toml: makepad-kit = { ..., features = [\"rich-text\"] }\nuse mod.kit.*\n\nKitMessage{\n    author: \"Makepad Agent\"\n    timestamp: \"03:32 AM\"\n    text: \"Turn body with Copy & Retry actions.\"\n}"
                    }
                }
            }
            H2{ text: "Complete Turn Chrome" }
            BodyCopy{
                text: "`KitMessage` composes avatar initials, author metadata, message body, and clipboard `Copy` / `Retry` footer actions."
            }
        }

        mod.web_pages.MessageScrollerPage = FlowView{
            width: Fill height: Fit flow: Down spacing: 22
            ShowcaseFigure{
                PreviewStage{
                    FlowView{
                        width: 540 height: Fit flow: Down spacing: 10
                        shx_msc_hero := KitMessageScroller{ width: Fill }
                        shx_msc_status := KitLabelCaption{
                            text: "message-scroller/default · Auto-follows bottom; scroll up then stream to see unread pill"
                        }
                    }
                }
                CodeTray{
                    CodeNums{ text: " 1\n 2\n 3\n 4\n 5" }
                    CodeBody{
                        text: "// Cargo.toml: makepad-kit = { ..., features = [\"rich-text\"] }\nuse mod.kit.*\n\nKitMessageScroller{ width: Fill }\n// Stick-to-bottom streaming, scroll-up detach & history prepend."
                    }
                }
            }
            H2{ text: "Streaming Auto-Follow & Detach Protection" }
            BodyCopy{
                text: "`KitMessageScroller` auto-follows new streamed chunks while at the bottom, detaches cleanly when the reader scrolls up to inspect earlier turns, and reveals a `↓ Jump to latest (N)` pill."
            }
        }

        mod.web_pages.TracePage = FlowView{
            width: Fill height: Fit flow: Down spacing: 22
            ShowcaseFigure{
                PreviewStage{
                    FlowView{
                        width: 540 height: Fit flow: Down spacing: 10
                        shx_trc_hero := KitTrace{ width: Fill }
                        shx_trc_status := KitLabelCaption{
                            text: "trace/default · Click any step row to expand/collapse execution details"
                        }
                    }
                }
                CodeTray{
                    CodeNums{ text: " 1\n 2\n 3\n 4\n 5" }
                    CodeBody{
                        text: "// Cargo.toml: makepad-kit = { ..., features = [\"rich-text\"] }\nuse mod.kit.*\n\nKitTrace{ width: Fill }\n// Reasoning & tool-call timeline with latency rollup."
                    }
                }
            }
            H2{ text: "Collapsible Reasoning & Tool Execution Tree" }
            BodyCopy{
                text: "`KitTrace` displays multi-step reasoning, tool invocations, status dots, and per-step / total `ms` latency badges along a vertical timeline rail."
            }
        }
    }

    #[cfg(not(feature = "rich-text"))]
    script_mod! {
        use mod.prelude.widgets.*
        use mod.widgets.*
        mod.web_pages.BubblePage = View{ visible: false }
        mod.web_pages.MarkerPage = View{ visible: false }
        mod.web_pages.MessagePage = View{ visible: false }
        mod.web_pages.MessageScrollerPage = View{ visible: false }
        mod.web_pages.TracePage = View{ visible: false }
    }
}

pub fn register_scripts(vm: &mut ScriptVm) {
    overlays_ext_script::script_mod(vm);
    workbench_ext_script::script_mod(vm);
    adaptive_ext_script::script_mod(vm);
    chart_script::script_mod(vm);
    conversation_script::script_mod(vm);
}

#[derive(Default)]
pub(crate) struct ShadcnOverlaysDataState;

impl ShadcnOverlaysDataState {
    pub(crate) fn close_overlays(&mut self, cx: &mut Cx, ui: &WidgetRef) {
        let _ = (&mut *cx, ui);
        #[cfg(feature = "overlays")]
        {
            ui.kit_alert_dialog(cx, ids!(shx_adlg_modal)).close(cx);
            if let Some(mut inner) = ui.kit_dropdown_menu(cx, ids!(shx_ddm_hero)).borrow_mut() {
                inner.close_menu(cx, false);
            }
            ui.kit_hover_card(cx, ids!(shx_hc_hero)).set_open(cx, false);
        }
        #[cfg(feature = "workbench")]
        {
            ui.kit_menubar(cx, ids!(shx_mbar_hero)).close(cx);
            ui.kit_navigation_menu(cx, ids!(shx_navm_hero)).close(cx);
        }
        #[cfg(feature = "adaptive")]
        ui.kit_sheet(cx, ids!(shx_sheet_modal)).close(cx);
    }

    pub(crate) fn handle_actions(
        &mut self,
        cx: &mut Cx,
        ui: &WidgetRef,
        actions: &Actions,
    ) -> Option<String> {
        let _ = (&mut *cx, ui, actions);

        #[cfg(feature = "overlays")]
        {
            if ui.button(cx, ids!(shx_adlg_open_btn)).clicked(actions) {
                ui.kit_alert_dialog(cx, ids!(shx_adlg_modal)).open(cx);
                return Some("Opened AlertDialog".to_owned());
            }
            if ui
                .kit_alert_dialog(cx, ids!(shx_adlg_modal))
                .confirmed(actions)
            {
                ui.label(cx, ids!(shx_adlg_status)).set_text(
                    cx,
                    "alert-dialog/default · Confirmed: Production token revoked",
                );
                return Some("AlertDialog confirmed".to_owned());
            }
            if ui
                .kit_alert_dialog(cx, ids!(shx_adlg_modal))
                .cancelled(actions)
            {
                ui.label(cx, ids!(shx_adlg_status)).set_text(
                    cx,
                    "alert-dialog/default · Cancelled safely (focus restored to trigger)",
                );
                return Some("AlertDialog cancelled".to_owned());
            }
            if let Some(act) = ui.kit_dropdown_menu(cx, ids!(shx_ddm_hero)).action(actions) {
                ui.label(cx, ids!(shx_ddm_status))
                    .set_text(cx, &format!("dropdown-menu/default · Event: {act:?}"));
                return Some(format!("DropdownMenu: {act:?}"));
            }
        }

        #[cfg(feature = "workbench")]
        {
            if let Some(act) = ui.kit_menubar(cx, ids!(shx_mbar_hero)).action(actions) {
                ui.label(cx, ids!(shx_mbar_status))
                    .set_text(cx, &format!("menubar/default · {act:?}"));
                return Some(format!("Menubar: {act:?}"));
            }
            if let Some((sec, link)) = ui
                .kit_navigation_menu(cx, ids!(shx_navm_hero))
                .navigated(actions)
            {
                ui.label(cx, ids!(shx_navm_status)).set_text(
                    cx,
                    &format!("navigation-menu/default · Navigated: {sec} -> #{link}"),
                );
                return Some(format!("NavigationMenu: {link}"));
            }
        }

        #[cfg(feature = "adaptive")]
        {
            if let Some(lp) = ui.kit_switch(cx, ids!(shx_car_loop_sw)).changed(actions) {
                ui.kit_carousel(cx, ids!(shx_car_hero))
                    .set_loop_slides(cx, lp);
                return Some(format!("Carousel loop: {lp}"));
            }
            if let Some(idx) = ui.kit_carousel(cx, ids!(shx_car_hero)).changed(actions) {
                ui.label(cx, ids!(shx_car_status))
                    .set_text(cx, &format!("carousel/default · Slide {} of 5", idx + 1));
                return Some(format!("Carousel slide {}", idx + 1));
            }
            for (btn_id, side) in [
                (ids!(shx_sheet_right_btn), KitSheetSide::Right),
                (ids!(shx_sheet_left_btn), KitSheetSide::Left),
                (ids!(shx_sheet_top_btn), KitSheetSide::Top),
                (ids!(shx_sheet_bottom_btn), KitSheetSide::Bottom),
            ] {
                if ui.button(cx, btn_id).clicked(actions) {
                    ui.kit_sheet(cx, ids!(shx_sheet_modal))
                        .open_on_side(cx, side);
                    return Some(format!("Sheet opened: {side:?}"));
                }
            }
            if let Some(act) = ui.kit_sheet(cx, ids!(shx_sheet_modal)).action(actions) {
                ui.label(cx, ids!(shx_sheet_status))
                    .set_text(cx, &format!("sheet/default · Last event: {act:?}"));
                return Some(format!("Sheet: {act:?}"));
            }
        }

        #[cfg(feature = "data")]
        {
            for (btn_id, kind) in [
                (ids!(shx_chart_bar_btn), ChartKind::Bar),
                (ids!(shx_chart_line_btn), ChartKind::Line),
                (ids!(shx_chart_area_btn), ChartKind::Area),
            ] {
                if ui.button(cx, btn_id).clicked(actions) {
                    ui.kit_chart(cx, ids!(shx_chart_hero)).set_kind(cx, kind);
                    ui.label(cx, ids!(shx_chart_status)).set_text(
                        cx,
                        &format!("data-chart/default · Active chart type: {kind:?}"),
                    );
                    return Some(format!("Chart: {kind:?}"));
                }
            }
            if let Some(act) = ui.kit_chart(cx, ids!(shx_chart_hero)).action(actions) {
                if matches!(act, KitChartAction::SeriesToggled { .. }) {
                    ui.label(cx, ids!(shx_chart_status))
                        .set_text(cx, &format!("data-chart/default · {act:?}"));
                    return Some(format!("Chart: {act:?}"));
                }
            }
        }

        #[cfg(feature = "rich-text")]
        {
            if let Some(act) = ui
                .kit_message_scroller(cx, ids!(shx_msc_hero))
                .action(actions)
            {
                ui.label(cx, ids!(shx_msc_status))
                    .set_text(cx, &format!("message-scroller/default · {act:?}"));
                return Some(format!("MessageScroller: {act:?}"));
            }
            if let Some(step) = ui.kit_trace(cx, ids!(shx_trc_hero)).toggled(actions) {
                ui.label(cx, ids!(shx_trc_status))
                    .set_text(cx, &format!("trace/default · Toggled step: {step}"));
                return Some(format!("Trace toggled: {step}"));
            }
        }

        None
    }
}
