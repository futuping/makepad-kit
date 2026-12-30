//! Standalone external consumer for `v0.5` Batch `D1` (`--features adaptive` solo!):
//! `K-049 KitDrawer` (`drawer/default`, `drawer/resize-open`) and
//! `K-050 KitNavigationStack` (`navigation-stack/default`, `navigation-stack/restore-scroll`).

pub use makepad_kit::makepad_widgets;
use makepad_kit::prelude::*;

kit_app_main!(App);

script_mod! {
    use mod.prelude.widgets.*
    use mod.kit.*

    startup() do #(App::script_component(vm)){
        ui: Root{
            main_window := Window{
                window.title: "Makepad Kit — Adaptive Controls (v0.5 D1)"
                window.inner_size: vec2(1140, 740)
                pass.clear_color: mod.kit.palette.surface
                body +: {
                    padding: 16
                    flow: Down
                    spacing: 10
                    clip_x: false
                    clip_y: false

                    // Top Chrome Row
                    View{
                        width: Fill height: Fit flow: Right align: Align{ y: 0.5 } spacing: 8
                        clip_x: false clip_y: false
                        KitLabelTitle{ text: "Adaptive Drawer & Navigation Stack · v0.5 D1" }
                        View{ width: Fill height: 1 }
                        toggle_theme := KitButtonOutline{
                            height: 28 draw_bg.border_radius: 8.0 text: "Toggle theme"
                        }
                    }

                    // Control Triggers Row
                    View{
                        width: Fill height: Fit flow: Right{ wrap: true } align: Align{ y: 0.5 } spacing: 8
                        clip_x: false clip_y: false
                        open_drawer_btn := KitButton{
                            height: 28 draw_bg.border_radius: 8.0 text: "Open Drawer"
                        }
                        to_narrow_btn := KitButtonOutline{
                            height: 28 draw_bg.border_radius: 8.0 text: "Narrow 390px"
                        }
                        to_wide_btn := KitButtonOutline{
                            height: 28 draw_bg.border_radius: 8.0 text: "Wide 1280px"
                        }
                        side_bottom_btn := KitButtonOutline{
                            height: 28 draw_bg.border_radius: 8.0 text: "Side Bottom"
                        }
                        side_right_btn := KitButtonOutline{
                            height: 28 draw_bg.border_radius: 8.0 text: "Side Right"
                        }
                        scroll_body_btn := KitButtonOutline{
                            height: 28 draw_bg.border_radius: 8.0 text: "Scroll Body 92"
                        }
                        jump_r812_btn := KitButtonOutline{
                            height: 28 draw_bg.border_radius: 8.0 text: "Jump R812"
                        }
                        push_detail_btn := KitButtonOutline{
                            height: 28 draw_bg.border_radius: 8.0 text: "Push Detail"
                        }
                        push_edit_btn := KitButtonOutline{
                            height: 28 draw_bg.border_radius: 8.0 text: "Push Edit"
                        }
                        del_r812_btn := KitButtonOutline{
                            height: 28 draw_bg.border_radius: 8.0 text: "Delete R812"
                        }
                        deeplink_btn := KitButtonOutline{
                            height: 28 draw_bg.border_radius: 8.0 text: "Deep-Link R500"
                        }
                        restore_btn := KitButtonGhost{
                            height: 28 draw_bg.border_radius: 8.0 text: "Restore All"
                        }
                    }

                    // Main Adaptive Body: NavigationStack + Inline/Modal Drawer
                    View{
                        width: Fill height: 460 flow: Right spacing: 12
                        clip_x: false clip_y: false

                        nav_stack := KitNavigationStack{
                            width: Fill
                            height: Fill
                            a11y_name: "Records navigation stack"
                            page_0_key: "list"
                            page_0_title: "Records (1,000)"
                            page_1_key: "detail"
                            page_1_title: "Record Detail"
                            page_2_key: "edit"
                            page_2_title: "Edit Record"

                            page_1 +: {
                                padding: 8
                                spacing: 10
                                detail_title := KitLabelTitle{ text: "Detail · R812" }
                                KitLabelMuted{
                                    width: Fill
                                    text: "Stable route parameters preserve identity across multi-level push/pop and surviving-neighbor deletion fallback."
                                }
                                detail_edit_btn := KitButton{
                                    height: 30 draw_bg.border_radius: 8.0 text: "Edit Selected ->"
                                }
                            }

                            page_2 +: {
                                padding: 8
                                spacing: 10
                                KitLabelTitle{ text: "Edit Record Payload" }
                                edit_payload := KitTextInput{
                                    width: Fill
                                    a11y_name: "Stack edit payload"
                                    text: "record_id=R812; tier=nvme"
                                }
                            }
                        }

                        drawer := KitDrawer{
                            title: "Record R812 Inspector"
                            description: "Live draft, selection & scroll survive narrow Modal <-> wide Docked switches."
                            dock_breakpoint_px: 900.0
                            viewport_width_override: 1280.0
                            drawer_width: 340.0
                            drawer_height: 320.0
                            docked_min_height: 420.0
                            confirm_text: "Save"
                            cancel_text: "Cancel"

                            sheet +: {
                                body +: {
                                    drawer_draft := KitTextInput{
                                        width: Fill
                                        a11y_name: "Drawer live draft"
                                        text: "草稿 Draft R812"
                                    }
                                    drawer_tier := KitSelect{
                                        width: Fill
                                        a11y_name: "Drawer tier select"
                                        option_ids: ["hot", "warm", "cold"]
                                        options: ["Hot NVMe", "Warm SSD", "Cold Object"]
                                        selected_id: "hot"
                                    }
                                    KitLabelMuted{
                                        width: Fill
                                        text: "Inner scrollable content: dragging downward while scroll > 0 will not accidentally swipe-close the bottom sheet."
                                    }
                                    View{ width: Fill height: 220.0 }
                                    View{ width: Fill height: 220.0 }
                                }
                            }
                        }
                    }

                    drawer_status := KitLabelCaption{
                        width: Fill
                        text: "Drawer: pending"
                    }
                    nav_status := KitLabelCaption{
                        width: Fill
                        text: "Nav: pending"
                    }
                    echo_status := KitLabelCaption{
                        width: Fill
                        text: "Echoes: 0"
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
    applying_programmatic: bool,
    #[rust]
    echoes: usize,
    #[rust]
    last_drawer_action: String,
    #[rust]
    last_deeplink: String,
}

impl App {
    fn seed_items() -> Vec<NavListItem> {
        (0..1_000)
            .map(|i| {
                NavListItem::new(format!("R{i}"), format!("流式分片记录 Shard #{i}"))
                    .with_subtitle(if i % 2 == 0 { "Active" } else { "Standby" })
            })
            .collect()
    }

    fn init_demo(&mut self, cx: &mut Cx) {
        self.applying_programmatic = true;
        self.last_drawer_action = "Ready".to_owned();
        self.last_deeplink = "none".to_owned();

        let nav = self.ui.kit_navigation_stack(cx, ids!(nav_stack));
        nav.set_list_items(cx, Self::seed_items());
        let _ = nav.scroll_to_and_select(cx, "R812");

        let _ = self
            .ui
            .kit_text_input(cx, ids!(drawer_draft))
            .sync_external_text(cx, "草稿 Draft R812");
        let drw = self.ui.kit_drawer(cx, ids!(drawer));
        drw.set_side(cx, DrawerSide::Right);
        drw.set_viewport_width_override(cx, 1280.0);
        drw.open(cx);
        drw.set_body_scroll_y(cx, 0.0);

        self.applying_programmatic = false;
        self.sync_status(cx);
    }

    fn sync_status(&mut self, cx: &mut Cx) {
        let drw = self.ui.kit_drawer(cx, ids!(drawer));
        let draft = self.ui.kit_text_input(cx, ids!(drawer_draft)).text();
        let sy = drw.body_scroll_pos(cx).y;
        let global_lock = cx.sweep_lock_area().is_some();
        self.ui.label(cx, ids!(drawer_status)).set_text(
            cx,
            &format!(
                "Drawer: open={} mode={:?} side={:?} lock={} global_lock={global_lock} scroll={:.0} draft={draft} last={}",
                drw.is_open(),
                drw.mode(),
                drw.side(),
                drw.holds_scrim_lock(),
                sy,
                self.last_drawer_action
            ),
        );

        let nav = self.ui.kit_navigation_stack(cx, ids!(nav_stack));
        let sel = nav.selected_list_id().unwrap_or_else(|| "none".to_owned());
        self.ui
            .label(cx, ids!(detail_title))
            .set_text(cx, &format!("Detail · {sel}"));
        self.ui.label(cx, ids!(nav_status)).set_text(
            cx,
            &format!(
                "Nav: route={} depth={} sel={sel} scroll={:.0} fallback={} deeplink={}",
                nav.active_route_key(),
                nav.depth(),
                nav.list_scroll_y(),
                nav.last_used_deleted_fallback(),
                self.last_deeplink
            ),
        );
        self.ui
            .label(cx, ids!(echo_status))
            .set_text(cx, &format!("Echoes: {}", self.echoes));
    }
}

impl MatchEvent for App {
    fn handle_actions(&mut self, cx: &mut Cx, actions: &Actions) {
        let drw = self.ui.kit_drawer(cx, ids!(drawer));
        let nav = self.ui.kit_navigation_stack(cx, ids!(nav_stack));
        let draft_inp = self.ui.kit_text_input(cx, ids!(drawer_draft));

        if self.applying_programmatic {
            if drw.confirmed(actions)
                || drw.cancelled(actions)
                || drw.dismissed(actions).is_some()
                || draft_inp.changed(actions).is_some()
                || nav.list_record_selected(actions).is_some()
                || nav.list_record_activated(actions).is_some()
            {
                self.echoes += 1;
            }
            return;
        }

        if self.ui.button(cx, ids!(toggle_theme)).clicked(actions) {
            let next = if base_theme(cx) == BaseTheme::Light {
                BaseTheme::Dark
            } else {
                BaseTheme::Light
            };
            set_base_theme(cx, next);
            cx.request_style_reload();
            return;
        }

        if self.ui.button(cx, ids!(open_drawer_btn)).clicked(actions) {
            drw.open(cx);
            self.last_drawer_action = "Opened".to_owned();
            self.sync_status(cx);
            return;
        }
        if self.ui.button(cx, ids!(to_narrow_btn)).clicked(actions) {
            drw.set_viewport_width_override(cx, 390.0);
            self.last_drawer_action = "Viewport390".to_owned();
            self.sync_status(cx);
            return;
        }
        if self.ui.button(cx, ids!(to_wide_btn)).clicked(actions) {
            drw.set_viewport_width_override(cx, 1280.0);
            self.last_drawer_action = "Viewport1280".to_owned();
            self.sync_status(cx);
            return;
        }
        if self.ui.button(cx, ids!(side_bottom_btn)).clicked(actions) {
            drw.set_side(cx, DrawerSide::Bottom);
            self.last_drawer_action = "SideBottom".to_owned();
            self.sync_status(cx);
            return;
        }
        if self.ui.button(cx, ids!(side_right_btn)).clicked(actions) {
            drw.set_side(cx, DrawerSide::Right);
            self.last_drawer_action = "SideRight".to_owned();
            self.sync_status(cx);
            return;
        }
        if self.ui.button(cx, ids!(scroll_body_btn)).clicked(actions) {
            drw.set_body_scroll_y(cx, 92.0);
            self.last_drawer_action = "Scrolled92".to_owned();
            self.sync_status(cx);
            return;
        }

        if self.ui.button(cx, ids!(jump_r812_btn)).clicked(actions) {
            self.applying_programmatic = true;
            let _ = nav.scroll_to_and_select(cx, "R812");
            self.applying_programmatic = false;
            self.sync_status(cx);
            return;
        }
        if self.ui.button(cx, ids!(push_detail_btn)).clicked(actions) {
            let sel = nav.selected_list_id().unwrap_or_else(|| "R812".to_owned());
            let _ = nav.push(
                cx,
                NavRouteEntry::new("detail", format!("Detail {sel}")).with_param("id", &sel),
            );
            self.sync_status(cx);
            return;
        }
        if self.ui.button(cx, ids!(push_edit_btn)).clicked(actions)
            || self.ui.button(cx, ids!(detail_edit_btn)).clicked(actions)
        {
            let sel = nav.selected_list_id().unwrap_or_else(|| "R812".to_owned());
            if nav.active_route_key() == "list" {
                let _ = nav.push(
                    cx,
                    NavRouteEntry::new("detail", format!("Detail {sel}")).with_param("id", &sel),
                );
            }
            let _ = nav.push(
                cx,
                NavRouteEntry::new("edit", format!("Edit {sel}")).with_param("id", &sel),
            );
            self.sync_status(cx);
            return;
        }
        if self.ui.button(cx, ids!(del_r812_btn)).clicked(actions) {
            self.applying_programmatic = true;
            let _ = nav.delete_list_item(cx, "R812");
            self.applying_programmatic = false;
            self.sync_status(cx);
            return;
        }
        if self.ui.button(cx, ids!(deeplink_btn)).clicked(actions) {
            if let Some(rep) = nav.open_deep_link(
                cx,
                vec![
                    NavRouteEntry::new("edit", "Edit R500").with_param("id", "R500"),
                    NavRouteEntry::new("missing_plugin_page", "Unknown"),
                ],
                vec![NavRouteEntry::new("detail", "Detail R500").with_param("id", "R500")],
            ) {
                self.last_deeplink = rep.recovered_missing_ancestors.join("+");
            }
            self.sync_status(cx);
            return;
        }
        if self.ui.button(cx, ids!(restore_btn)).clicked(actions) {
            self.applying_programmatic = true;
            let _ = nav.open_deep_link(cx, vec![], vec![]);
            self.applying_programmatic = false;
            self.init_demo(cx);
            return;
        }

        if draft_inp.changed(actions).is_some() {
            self.sync_status(cx);
            return;
        }
        if drw.confirmed(actions) {
            self.last_drawer_action = "Confirmed".to_owned();
            self.sync_status(cx);
            return;
        }
        if drw.cancelled(actions) {
            self.last_drawer_action = "Cancelled".to_owned();
            self.sync_status(cx);
            return;
        }
        if let Some(reason) = drw.dismissed(actions) {
            self.last_drawer_action = format!("Dismissed({reason:?})");
            self.sync_status(cx);
            return;
        }
        if drw.mode_changed(actions).is_some()
            || nav.pushed(actions).is_some()
            || nav.popped(actions).is_some()
            || nav.list_record_selected(actions).is_some()
        {
            self.sync_status(cx);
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
        if !self.seeded && matches!(event, Event::Startup | Event::Draw(_)) {
            self.seeded = true;
            self.init_demo(cx);
        }
        if let Event::KeyDown(ke) = event {
            if !ke.is_repeat {
                match ke.key_code {
                    KeyCode::F6 => {
                        self.ui
                            .kit_drawer(cx, ids!(drawer))
                            .set_viewport_width_override(cx, 390.0);
                        self.last_drawer_action = "Resize390".to_owned();
                        self.sync_status(cx);
                        return;
                    }
                    KeyCode::F7 => {
                        self.ui
                            .kit_drawer(cx, ids!(drawer))
                            .set_viewport_width_override(cx, 1280.0);
                        self.last_drawer_action = "Resize1280".to_owned();
                        self.sync_status(cx);
                        return;
                    }
                    _ => {}
                }
            }
        }
        self.ui.handle_event(cx, event, &mut Scope::empty());
        self.match_event(cx, event);
        if matches!(event, Event::Draw(_)) && self.seeded {
            self.sync_status(cx);
        }
    }
}
