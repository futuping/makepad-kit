//! Standalone external consumer scenario for v0.2 Batch A4 (`overlays` feature:
//! `K-021 KitPopover` and `K-022 KitContextMenu`), depending only on `makepad-kit`.
pub use makepad_kit::makepad_widgets;
use makepad_kit::prelude::*;

kit_app_main!(App);

script_mod! {
    use mod.prelude.widgets.*
    use mod.widgets.*
    use mod.kit.*

    startup() do #(App::script_component(vm)){
        ui: Root{
            main_window := Window{
                window.title: "Makepad Kit — Advanced Overlays (A4)"
                window.inner_size: vec2(880, 660)
                pass.clear_color: mod.kit.palette.surface
                body +: {
                    width: Fill
                    height: Fill
                    flow: Down
                    padding: 18
                    spacing: 14
                    show_bg: true
                    draw_bg.color: mod.kit.palette.surface
                    clip_x: false
                    clip_y: false

                    // Top bar: Reset, Toggle Theme, Background Click-Through Trap, Scroll & Unmount controls
                    View{
                        width: Fill height: 34 flow: Right align: Align{ y: 0.5 } spacing: 10
                        clip_x: false clip_y: false
                        reset_btn := KitButtonOutline{ text: "Reset" }
                        toggle_theme := KitButtonOutline{ text: "Toggle theme" }
                        trap_btn := KitButtonSecondary{ text: "Underneath trap" }
                        scroll_step_btn := KitButtonOutline{ text: "Scroll +40" }
                        scroll_out_btn := KitButtonOutline{ text: "Scroll out" }
                        unmount_btn := KitButtonOutline{ text: "Unmount ephemeral" }
                    }

                    KitDivider{}

                    // K-021 Popover: 4-corner scrollable viewport + ephemeral anchor
                    View{
                        width: Fill height: Fit flow: Down spacing: 8
                        clip_x: false clip_y: false
                        KitLabelTitle{ text: "Popover · 4-Corner Flip, Scroll & Unmount" }
                        RoundedView{
                            width: Fill height: 196
                            draw_bg +: {
                                color: mod.kit.palette.surface
                                border_color: mod.kit.palette.border
                                border_size: 1.0
                                border_radius: 10.0
                            }
                            corner_scroll := View{
                                width: Fill height: Fill flow: Down
                                padding: 10 spacing: 12
                                clip_x: true clip_y: true
                                scroll_bars: ScrollBars{ show_scroll_x: false show_scroll_y: true }

                                View{
                                    width: Fill height: 34 flow: Right align: Align{ y: 0.5 } spacing: 10
                                    clip_x: false clip_y: false
                                    tl_pop := KitPopover{
                                        title: "Dimensions"
                                        description: "Set the dimensions for the layer."
                                        placement: KitPopoverPlacement.TopStart
                                        tl_open_btn := KitButtonOutline{ text: "TL Popover" }
                                        panel +: {
                                            body +: {
                                                tl_locked_btn := KitButton{ text: "Locked" enabled: false }
                                                tl_width_field := KitField{
                                                    label: "Width"
                                                    text: "100%"
                                                }
                                                tl_apply_btn := KitButtonSm{ text: "Apply dimensions" }
                                            }
                                        }
                                    }
                                    View{ width: Fill height: 1 }
                                    tr_pop := KitPopover{
                                        title: "Right-edge layer"
                                        description: "Flips inboard near right viewport edge."
                                        placement: KitPopoverPlacement.RightStart
                                        tr_open_btn := KitButtonOutline{ text: "TR Popover" }
                                        panel +: {
                                            body +: {
                                                tr_snap_sw := KitSwitchSm{ text: "Snap to pixel grid" checked: true }
                                            }
                                        }
                                    }
                                }

                                View{ width: Fill height: 56 }

                                ephemeral_row := View{
                                    width: Fill height: 34 flow: Right align: Align{ y: 0.5 } spacing: 10
                                    clip_x: false clip_y: false
                                    bl_pop := KitPopover{
                                        title: "Bottom-left quota"
                                        description: "Follows scroll and closes when clipped out."
                                        placement: KitPopoverPlacement.BottomStart
                                        bl_open_btn := KitButtonOutline{ text: "BL Popover" }
                                        panel +: {
                                            body +: {
                                                bl_note := KitTextInput{ width: Fill a11y_name: "Quota note" text: "64 GiB" }
                                            }
                                        }
                                    }
                                    ephemeral_pop := KitPopover{
                                        title: "Ephemeral anchor"
                                        description: "Auto-closes on ancestor unmount."
                                        placement: KitPopoverPlacement.BottomCenter
                                        ephemeral_open_btn := KitButtonSecondary{ text: "Ephemeral Popover" }
                                        panel +: {
                                            body +: {
                                                KitLabelMuted{ text: "Hiding ephemeral_row releases lock." }
                                                ephemeral_self_delete_btn := KitButtonSm{ text: "Delete anchor row" }
                                            }
                                        }
                                    }
                                    View{ width: Fill height: 1 }
                                    br_pop := KitPopover{
                                        title: "Bottom-right filter"
                                        placement: KitPopoverPlacement.BottomEnd
                                        br_open_btn := KitButtonOutline{ text: "BR Popover" }
                                        panel +: {
                                            body +: {
                                                br_close_btn := KitButtonSm{ text: "Done" }
                                            }
                                        }
                                    }
                                }

                                View{ width: Fill height: 360 }
                            }
                        }
                    }

                    KitDivider{}

                    // K-022 ContextMenu: Multi-target right-click, Shift+F10, and nested submenus
                    View{
                        width: Fill height: Fit flow: Down spacing: 10
                        clip_x: false clip_y: false
                        KitLabelTitle{ text: "ContextMenu · Nested Submenus & Target Isolation" }
                        View{
                            width: Fill height: Fit flow: Right spacing: 24
                            clip_x: false clip_y: false
                            ctx_alpha := KitContextMenu{
                                target_id: "proj-alpha"
                                focusable_trigger: true
                                trigger_radius: 10.0
                                a11y_name: "Project Alpha context target"
                                RoundedView{
                                    width: 320 height: 76
                                    padding: 14 flow: Down spacing: 4
                                    draw_bg +: {
                                        color: mod.kit.palette.surface
                                        border_color: mod.kit.palette.border
                                        border_size: 1.0
                                        border_radius: 10.0
                                    }
                                    KitLabel{ text: "proj-alpha · Core Billing" }
                                    KitLabelCaption{ text: "Right-click or focus + Shift+F10" }
                                }
                            }
                            ctx_beta := KitContextMenu{
                                target_id: "proj-beta"
                                focusable_trigger: true
                                trigger_radius: 10.0
                                a11y_name: "Project Beta context target"
                                RoundedView{
                                    width: 320 height: 76
                                    padding: 14 flow: Down spacing: 4
                                    draw_bg +: {
                                        color: mod.kit.palette.surface
                                        border_color: mod.kit.palette.border
                                        border_size: 1.0
                                        border_radius: 10.0
                                    }
                                    KitLabel{ text: "proj-beta · Edge Telemetry" }
                                    KitLabelCaption{ text: "Right-click or focus + Shift+F10" }
                                }
                            }
                        }
                        View{
                            width: Fill height: 32 flow: Right align: Align{ y: 0.5 } spacing: 10
                            clip_x: false clip_y: false
                            open_alpha_btn := KitButtonOutline{ text: "Open Alpha menu" }
                            open_beta_btn := KitButtonOutline{ text: "Open Beta menu" }
                        }
                    }

                    View{ width: Fill height: Fill }

                    // Status bar read by `tests/scenarios/advanced_overlays.py`
                    View{
                        width: Fill height: 28 flow: Right align: Align{ y: 0.5 } spacing: 12
                        pop_status := KitLabel{ text: "Popover: Closed · LastReason: None" }
                        KitDividerVertical{}
                        ctx_status := KitLabel{ text: "Context: None · Invokes: 0" }
                        KitDividerVertical{}
                        trap_status := KitLabel{ text: "Trap clicks: 0" }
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
    seeded: bool,
    #[rust]
    dark: bool,
    #[rust]
    mounted: bool,
    #[rust]
    trap_clicks: usize,
    #[rust]
    ctx_invokes: usize,
}

impl App {
    fn sample_entries() -> Vec<ContextMenuEntry> {
        vec![
            ContextMenuEntry::section_label("Project commands"),
            ContextMenuEntry::command("inspect", "Inspect quota").with_shortcut("⌘I"),
            ContextMenuEntry::command("archive-locked", "Archive (Unsupported)").disabled(),
            ContextMenuEntry::separator(),
            ContextMenuEntry::submenu(
                "share",
                "Share with team",
                vec![
                    ContextMenuEntry::command("copy-link", "Copy invite link"),
                    ContextMenuEntry::separator(),
                    ContextMenuEntry::command("scim-locked", "SCIM sync (Locked)").disabled(),
                    ContextMenuEntry::submenu(
                        "export",
                        "Export snapshot",
                        vec![
                            ContextMenuEntry::command("export-json", "Export JSON"),
                            ContextMenuEntry::command("export-csv", "Export CSV"),
                        ],
                    ),
                ],
            ),
            ContextMenuEntry::separator(),
            ContextMenuEntry::command("delete", "Delete project").destructive(),
        ]
    }

    fn ensure_seeded(&mut self, cx: &mut Cx) {
        if self.seeded {
            return;
        }
        self.seeded = true;
        self.mounted = true;
        let entries = Self::sample_entries();
        self.ui
            .kit_context_menu(cx, ids!(ctx_alpha))
            .set_entries(cx, entries.clone());
        self.ui
            .kit_context_menu(cx, ids!(ctx_beta))
            .set_entries(cx, entries);
    }
}

impl MatchEvent for App {
    fn handle_startup(&mut self, cx: &mut Cx) {
        self.ensure_seeded(cx);
    }

    fn handle_actions(&mut self, cx: &mut Cx, actions: &Actions) {
        self.ensure_seeded(cx);

        if self.ui.button(cx, ids!(reset_btn)).clicked(actions) {
            self.mounted = true;
            self.trap_clicks = 0;
            self.ctx_invokes = 0;
            self.ui.view(cx, ids!(ephemeral_row)).set_visible(cx, true);
            self.ui
                .view(cx, ids!(corner_scroll))
                .set_scroll_pos(cx, dvec2(0.0, 0.0));
            for pid in [
                ids!(tl_pop),
                ids!(tr_pop),
                ids!(bl_pop),
                ids!(br_pop),
                ids!(ephemeral_pop),
            ] {
                self.ui.kit_popover(cx, pid).close(cx);
            }
            self.ui.kit_context_menu(cx, ids!(ctx_alpha)).close(cx);
            self.ui
                .button(cx, ids!(unmount_btn))
                .set_text(cx, "Unmount ephemeral");
            self.ui
                .label(cx, ids!(pop_status))
                .set_text(cx, "Popover: Closed · LastReason: None");
            self.ui
                .label(cx, ids!(ctx_status))
                .set_text(cx, "Context: None · Invokes: 0");
            self.ui
                .label(cx, ids!(trap_status))
                .set_text(cx, "Trap clicks: 0");
            return;
        }

        if self.ui.button(cx, ids!(toggle_theme)).clicked(actions) {
            self.dark = !self.dark;
            set_base_theme(
                cx,
                if self.dark {
                    BaseTheme::Dark
                } else {
                    BaseTheme::Light
                },
            );
            cx.request_style_reload();
            return;
        }

        if self.ui.button(cx, ids!(trap_btn)).clicked(actions) {
            self.trap_clicks += 1;
            self.ui
                .label(cx, ids!(trap_status))
                .set_text(cx, &format!("Trap clicks: {}", self.trap_clicks));
            return;
        }

        if self.ui.button(cx, ids!(scroll_step_btn)).clicked(actions) {
            self.ui
                .view(cx, ids!(corner_scroll))
                .set_scroll_pos(cx, dvec2(0.0, 40.0));
            return;
        }

        if self.ui.button(cx, ids!(scroll_out_btn)).clicked(actions) {
            self.ui
                .view(cx, ids!(corner_scroll))
                .set_scroll_pos(cx, dvec2(0.0, 260.0));
            return;
        }

        if self
            .ui
            .button(cx, ids!(ephemeral_self_delete_btn))
            .clicked(actions)
        {
            self.mounted = false;
            self.ui.view(cx, ids!(ephemeral_row)).set_visible(cx, false);
            self.ui
                .button(cx, ids!(unmount_btn))
                .set_text(cx, "Remount ephemeral");
            return;
        }

        if self.ui.button(cx, ids!(unmount_btn)).clicked(actions) {
            self.mounted = !self.mounted;
            self.ui
                .view(cx, ids!(ephemeral_row))
                .set_visible(cx, self.mounted);
            self.ui.button(cx, ids!(unmount_btn)).set_text(
                cx,
                if self.mounted {
                    "Unmount ephemeral"
                } else {
                    "Remount ephemeral"
                },
            );
            return;
        }

        if self.ui.button(cx, ids!(tl_apply_btn)).clicked(actions) {
            let w = self.ui.kit_field(cx, ids!(tl_width_field)).text();
            self.ui.kit_popover(cx, ids!(tl_pop)).close(cx);
            self.ui.label(cx, ids!(pop_status)).set_text(
                cx,
                &format!("Popover: Applied({w}) · LastReason: Programmatic"),
            );
            return;
        }

        if self.ui.button(cx, ids!(br_close_btn)).clicked(actions) {
            self.ui.kit_popover(cx, ids!(br_pop)).close(cx);
        }

        for (pid, name) in [
            (ids!(tl_pop), "TL"),
            (ids!(tr_pop), "TR"),
            (ids!(bl_pop), "BL"),
            (ids!(br_pop), "BR"),
            (ids!(ephemeral_pop), "Ephemeral"),
        ] {
            let pop = self.ui.kit_popover(cx, pid);
            if pop.opened(actions) {
                self.ui
                    .label(cx, ids!(pop_status))
                    .set_text(cx, &format!("Popover: Open({name}) · LastReason: None"));
            }
            if let Some(reason) = pop.closed(actions) {
                self.ui.label(cx, ids!(pop_status)).set_text(
                    cx,
                    &format!("Popover: Closed({name}) · LastReason: {reason:?}"),
                );
            }
        }

        let ctx_alpha = self.ui.kit_context_menu(cx, ids!(ctx_alpha));
        let ctx_beta = self.ui.kit_context_menu(cx, ids!(ctx_beta));
        if self.ui.button(cx, ids!(open_alpha_btn)).clicked(actions) {
            ctx_alpha.open(cx);
        }
        if self.ui.button(cx, ids!(open_beta_btn)).clicked(actions) {
            ctx_beta.open(cx);
        }
        for ctx in [&ctx_alpha, &ctx_beta] {
            if let Some(tid) = ctx.opened(actions) {
                self.ui.label(cx, ids!(ctx_status)).set_text(
                    cx,
                    &format!("Context: Open({tid}) · Invokes: {}", self.ctx_invokes),
                );
            }
            if let Some((tid, cmd)) = ctx.invoked(actions) {
                self.ctx_invokes += 1;
                self.ui.label(cx, ids!(ctx_status)).set_text(
                    cx,
                    &format!("Context: {tid}:{cmd} · Invokes: {}", self.ctx_invokes),
                );
            }
            if let Some((tid, reason)) = ctx.dismissed(actions) {
                self.ui.label(cx, ids!(ctx_status)).set_text(
                    cx,
                    &format!(
                        "Context: Dismissed({tid},{reason:?}) · Invokes: {}",
                        self.ctx_invokes
                    ),
                );
            }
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
        self::script_mod(vm)
    }

    fn handle_event(&mut self, cx: &mut Cx, event: &Event) {
        self.match_event(cx, event);
        self.ui.handle_event(cx, event, &mut Scope::empty());
    }
}
