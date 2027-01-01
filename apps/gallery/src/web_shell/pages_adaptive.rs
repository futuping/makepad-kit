//! Portal showcase pages for `v0.5` Batch `D1` (`adaptive` feature):
//! `K-049 KitDrawer` (`#drawer`) and `K-050 KitNavigationStack` (`#navigation-stack`).

use makepad_kit::makepad_widgets::*;
#[cfg(feature = "adaptive")]
use makepad_kit::prelude::*;

#[cfg(feature = "adaptive")]
script_mod! {
    use mod.prelude.widgets.*
    use mod.widgets.*
    use mod.kit.*
    use mod.web.*
    use mod.web_ui.*
    let wp = mod.web_palette

    mod.web_pages = mod.web_pages || {}

    mod.web_pages.DrawerPage = FlowView{
        width: Fill height: Fit flow: Down spacing: 20

        ShowcaseFigure{
            PreviewStage{
                FlowView{
                    width: Fill height: Fit flow: Down spacing: 12

                    FlowView{
                        width: Fill height: Fit flow: Right{ wrap: true } align: Align{ y: 0.5 } spacing: 8
                        drw_open_btn := KitButton{
                            height: 30 draw_bg.border_radius: 8.0 text: "Open Drawer"
                        }
                        drw_mode_wide_btn := KitButtonOutline{
                            height: 30 draw_bg.border_radius: 8.0 text: "Wide Docked (1280px)"
                        }
                        drw_mode_narrow_btn := KitButtonOutline{
                            height: 30 draw_bg.border_radius: 8.0 text: "Narrow Modal (390px)"
                        }
                        drw_side_right_btn := KitButtonOutline{
                            height: 30 draw_bg.border_radius: 8.0 text: "Side: Right"
                        }
                        drw_side_left_btn := KitButtonOutline{
                            height: 30 draw_bg.border_radius: 8.0 text: "Side: Left"
                        }
                        drw_side_bottom_btn := KitButtonOutline{
                            height: 30 draw_bg.border_radius: 8.0 text: "Side: Bottom"
                        }
                        drw_scroll_body_btn := KitButtonGhost{
                            height: 30 draw_bg.border_radius: 8.0 text: "Scroll Body +88px"
                        }
                        drw_close_btn := KitButtonGhost{
                            height: 30 draw_bg.border_radius: 8.0 text: "Close"
                        }
                    }

                    // Responsive Workspace Frame Hosting Inline Docked Drawer (or Modal Overlay on Narrow!)
                    RoundedView{
                        width: Fill height: Fit flow: Right spacing: 12
                        clip_x: false clip_y: false
                        padding: 14
                        draw_bg +: {
                            color_dither: 0.0
                            color: wp.muted_surface
                            border_color: wp.border
                            border_size: 1.0
                            border_radius: 12.0
                        }

                        FlowView{
                            width: Fill height: Fit flow: Down spacing: 8
                            KitLabelTitle{ text: "Primary Record Canvas · R812" }
                            KitLabelMuted{
                                width: Fill
                                text: "Switch between Wide Docked (1280px, 0 scrim locks) and Narrow Modal (390px, 1 scrim lock) while editing inside the drawer: live input text, cursor/selection range, and inner scroll position stay 100% intact."
                            }
                        }

                        drw_hero := KitDrawer{
                            title: "Record R812 Inspector"
                            description: "Live content instance preserved across Modal <-> Docked breakpoints."
                            dock_breakpoint_px: 900.0
                            viewport_width_override: 0.0
                            drawer_width: 304.0
                            drawer_height: 300.0
                            docked_min_height: 210.0
                            confirm_text: "Save R812"
                            cancel_text: "Cancel"
                            sheet +: {
                                body +: {
                                    drw_draft_input := KitTextInput{
                                        width: Fill
                                        a11y_name: "Drawer live draft note"
                                        text: "Shard Note R812 · Adaptive Draft"
                                    }
                                    drw_region_sel := KitSelect{
                                        width: Fill
                                        a11y_name: "Drawer shard tier"
                                        option_ids: ["hot", "warm", "archive"]
                                        options: ["Hot NVMe Tier", "Warm Object Tier", "Cold Archive"]
                                        selected_id: "hot"
                                    }
                                    KitLabelCaption{
                                        width: Fill
                                        text: "Scrollable body guard: dragging downward while inner scroll > 0 never accidentally swipe-closes a Bottom drawer."
                                    }
                                    View{ width: Fill height: 360.0 }
                                    View{ width: Fill height: 360.0 }
                                }
                            }
                        }
                    }

                    drw_status := KitLabelCaption{
                        width: Fill
                        text: "drawer/default · Open: true · Mode: Docked · ScrimLock: false · Draft: Shard Note R812 · Adaptive Draft"
                    }
                }
            }
            CodeTray{
                CodeNums{ text: " 1\n 2\n 3\n 4\n 5\n 6\n 7\n 8\n 9\n10\n11" }
                CodeBody{
                    text: "// Cargo.toml: makepad-kit = { ..., features = [\"adaptive\"] }\nuse mod.kit.*\n\ninspector_drawer := KitDrawer{\n    title: \"Record R812 Inspector\"\n    dock_breakpoint_px: 900.0\n    confirm_text: \"Save\"\n    cancel_text: \"Cancel\"\n    sheet +: {\n        body +: { draft := KitTextInput{ text: \"Live draft\" } }\n    }\n}"
                }
            }
        }

        H2{ text: "Modal <-> Docked & Swipe" }
        BodyCopy{
            text: "`KitDrawer` (`Right`), `KitDrawerLeft`, and `KitDrawerBottom` mount a single persistent `sheet` subtree across both presentations. Crossing `dock_breakpoint_px` first cancels any active swipe-close gesture depending on old geometry, releases or acquires strictly one scrim `sweep_lock`, clears the popup `DrawList2d` so zero ghost pixels remain, and preserves live `KitTextInput` drafts, selection ranges, focus, and vertical `body` scroll position."
        }
    }

    mod.web_pages.NavigationStackPage = FlowView{
        width: Fill height: Fit flow: Down spacing: 20

        ShowcaseFigure{
            PreviewStage{
                FlowView{
                    width: Fill height: Fit flow: Down spacing: 12

                    FlowView{
                        width: Fill height: Fit flow: Right{ wrap: true } align: Align{ y: 0.5 } spacing: 8
                        navs_jump_r812_btn := KitButtonOutline{
                            height: 28 draw_bg.border_radius: 8.0 text: "Scroll to R812"
                        }
                        navs_push_detail_btn := KitButton{
                            height: 28 draw_bg.border_radius: 8.0 text: "Open Detail ->"
                        }
                        navs_push_edit_btn := KitButtonOutline{
                            height: 28 draw_bg.border_radius: 8.0 text: "Open Edit ->"
                        }
                        navs_back_btn := KitButtonOutline{
                            height: 28 draw_bg.border_radius: 8.0 text: "<- Back"
                        }
                        navs_delete_r812_btn := KitButtonOutline{
                            height: 28 draw_bg.border_radius: 8.0 text: "Delete Selected"
                        }
                        navs_deeplink_btn := KitButtonOutline{
                            height: 28 draw_bg.border_radius: 8.0 text: "Deep-Link Edit R500"
                        }
                        navs_reset_btn := KitButtonGhost{
                            height: 28 draw_bg.border_radius: 8.0 text: "Reset 1,000 Rows"
                        }
                    }

                    navs_hero := KitNavigationStack{
                        width: Fill
                        height: 308.0
                        a11y_name: "Adaptive record navigation stack"
                        page_0_key: "list"
                        page_0_title: "Records (1,000)"
                        page_1_key: "detail"
                        page_1_title: "Record Detail"
                        page_2_key: "edit"
                        page_2_title: "Edit Record"

                        page_1 +: {
                            padding: Inset{ top: 8 bottom: 8 left: 4 right: 4 }
                            spacing: 10
                            navs_detail_label := KitLabelTitle{
                                text: "Detail · R812 (Streaming Shard #812)"
                            }
                            KitLabelMuted{
                                width: Fill
                                text: "Push to Edit and pop twice (`Back x 2`) to verify exact R812 scroll & selection restoration, or delete R812 here and pop once to verify automatic surviving-neighbor fallback (`R813`)."
                            }
                            navs_detail_to_edit_btn := KitButton{
                                height: 30 draw_bg.border_radius: 8.0 text: "Edit This Record ->"
                            }
                        }

                        page_2 +: {
                            padding: Inset{ top: 8 bottom: 8 left: 4 right: 4 }
                            spacing: 10
                            KitLabelTitle{ text: "Editing Record Payload" }
                            navs_edit_input := KitTextInput{
                                width: Fill
                                a11y_name: "Navigation stack edit payload"
                                text: "shard_id=R812; replicas=3; region=ap-east"
                            }
                            KitLabelCaption{
                                width: Fill
                                text: "Press `<- Back` twice to return to `Records (1,000)` anchored at the exact prior scroll offset."
                            }
                        }
                    }

                    navs_status := KitLabelCaption{
                        width: Fill
                        text: "navigation-stack/restore-scroll · Route: list · Depth: 1 · Selected: R812 · ScrollY: 27608 · Fallback: false"
                    }
                }
            }
            CodeTray{
                CodeNums{ text: " 1\n 2\n 3\n 4\n 5\n 6\n 7\n 8\n 9\n10" }
                CodeBody{
                    text: "// Cargo.toml: makepad-kit = { ..., features = [\"adaptive\"] }\nuse mod.kit.*\n\nnav := KitNavigationStack{\n    width: Fill height: 308.0\n    page_0_key: \"list\"   page_0_title: \"Records\"\n    page_1_key: \"detail\" page_1_title: \"Detail\"\n    page_2_key: \"edit\"   page_2_title: \"Edit\"\n}\n// Identity restore: R812 -> Detail -> Edit -> Back x 2 -> exact R812 scroll & selection!"
                }
            }
        }

        H2{ text: "Identity & Fallback" }
        BodyCopy{
            text: "`KitNavigationStack` keys each pushed page by stable `(route_key, params, instance_seq)` and snapshots `(selected_id, prev/next neighbors, scroll_anchor_id, scroll_y_px, focus_candidate_id)` before pushing child routes. Returning across multiple levels restores `R812` by identity (falling back to surviving neighbor `R813` if `R812` was deleted), reconstructs missing parent routes on deep links, suppresses same-epoch double-pops, and passes through legal exit gestures at the root page."
        }
    }
}

#[cfg(not(feature = "adaptive"))]
script_mod! {
    use mod.prelude.widgets.*
    use mod.widgets.*
    mod.web_pages = mod.web_pages || {}
    mod.web_pages.DrawerPage = View{ visible: false }
    mod.web_pages.NavigationStackPage = View{ visible: false }
}

#[cfg(feature = "adaptive")]
#[derive(Default)]
pub struct AdaptivePagesState {
    pop_epoch: u64,
    pending_drawer_sync: Option<String>,
}

#[cfg(feature = "adaptive")]
impl AdaptivePagesState {
    fn seed_1000_items() -> Vec<NavListItem> {
        (0..1_000)
            .map(|i| {
                NavListItem::new(format!("R{i}"), format!("Streaming Shard #{i}"))
                    .with_subtitle(if i % 2 == 0 { "Healthy" } else { "Rebalancing" })
            })
            .collect()
    }

    pub fn init(&mut self, cx: &mut Cx, ui: &WidgetRef) {
        self.pop_epoch = 100;
        let drw = ui.kit_drawer(cx, ids!(drw_hero));
        drw.set_viewport_width_override(cx, 0.0);
        drw.open(cx);

        let nav = ui.kit_navigation_stack(cx, ids!(navs_hero));
        nav.set_list_items(cx, Self::seed_1000_items());
        let _ = nav.scroll_to_and_select(cx, "R812");

        self.sync_drawer_status(cx, ui, "Ready (Auto Responsive)");
        self.sync_nav_status(cx, ui, "Anchored at R812");
    }

    pub fn handle_event(&mut self, cx: &mut Cx, ui: &WidgetRef, event: &Event) {
        if let Event::WindowGeomChange(geom) = event {
            let drw = ui.kit_drawer(cx, ids!(drw_hero));
            drw.set_viewport_width_override(cx, 0.0);
            if geom.new_geom.inner_size.x > 0.0 {
                // Re-apply measured geom width after clearing any manual button override:
                ui.widget(cx, ids!(drw_hero))
                    .handle_event(cx, event, &mut Scope::empty());
            }
            self.sync_drawer_status(
                cx,
                ui,
                &format!("Viewport {:.0}px", geom.new_geom.inner_size.x),
            );
        }
        if matches!(event, Event::Draw(_)) {
            if let Some(note_copy) = self.pending_drawer_sync.take() {
                self.render_drawer_status(cx, ui, &note_copy);
            }
        }
    }

    pub fn close_overlays(&self, cx: &mut Cx, ui: &WidgetRef) {
        let drw = ui.kit_drawer(cx, ids!(drw_hero));
        if drw.mode() == DrawerPresentationMode::Modal && drw.is_open() {
            drw.close(cx);
        }
    }

    fn render_drawer_status(&self, cx: &mut Cx, ui: &WidgetRef, note: &str) {
        let drw = ui.kit_drawer(cx, ids!(drw_hero));
        let draft = ui.kit_text_input(cx, ids!(drw_draft_input)).text();
        let sy = drw.body_scroll_pos(cx).y;
        ui.label(cx, ids!(drw_status)).set_text(
            cx,
            &format!(
                "drawer/resize-open · {note} · Open: {} · Mode: {:?} · Side: {:?} · ScrimLock: {} · ScrollY: {:.0} · Draft: {draft}",
                drw.is_open(),
                drw.mode(),
                drw.side(),
                drw.holds_scrim_lock(),
                sy
            ),
        );
    }

    fn sync_drawer_status(&mut self, cx: &mut Cx, ui: &WidgetRef, note: &str) {
        self.render_drawer_status(cx, ui, note);
        self.pending_drawer_sync = Some(note.to_owned());
    }

    fn sync_nav_status(&self, cx: &mut Cx, ui: &WidgetRef, note: &str) {
        let nav = ui.kit_navigation_stack(cx, ids!(navs_hero));
        let sel = nav.selected_list_id().unwrap_or_else(|| "none".to_owned());
        ui.label(cx, ids!(navs_detail_label))
            .set_text(cx, &format!("Detail · {sel} (Streaming Shard)"));
        ui.label(cx, ids!(navs_status)).set_text(
            cx,
            &format!(
                "navigation-stack/restore-scroll · {note} · Route: {} · Depth: {} · Selected: {sel} · ScrollY: {:.0} · Fallback: {}",
                nav.active_route_key(),
                nav.depth(),
                nav.list_scroll_y(),
                nav.last_used_deleted_fallback()
            ),
        );
    }

    pub fn handle_actions(
        &mut self,
        cx: &mut Cx,
        ui: &WidgetRef,
        actions: &Actions,
    ) -> Option<String> {
        let drw = ui.kit_drawer(cx, ids!(drw_hero));
        if ui.button(cx, ids!(drw_open_btn)).clicked(actions) {
            drw.open(cx);
            self.sync_drawer_status(cx, ui, "Opened drawer");
            return Some("Opened KitDrawer".to_owned());
        }
        if ui.button(cx, ids!(drw_close_btn)).clicked(actions) {
            drw.close(cx);
            self.sync_drawer_status(cx, ui, "Closed drawer");
            return Some("Closed KitDrawer".to_owned());
        }
        if ui.button(cx, ids!(drw_mode_wide_btn)).clicked(actions) {
            drw.set_viewport_width_override(cx, 1280.0);
            if !drw.is_open() {
                drw.open(cx);
            }
            self.sync_drawer_status(cx, ui, "Switched to Wide Docked (1280px)");
            return Some("Drawer -> Wide Docked (0 scrim locks)".to_owned());
        }
        if ui.button(cx, ids!(drw_mode_narrow_btn)).clicked(actions) {
            drw.set_viewport_width_override(cx, 390.0);
            if !drw.is_open() {
                drw.open(cx);
            }
            self.sync_drawer_status(cx, ui, "Switched to Narrow Modal (390px)");
            return Some("Drawer -> Narrow Modal (1 scrim lock)".to_owned());
        }
        if ui.button(cx, ids!(drw_side_right_btn)).clicked(actions) {
            drw.set_side(cx, DrawerSide::Right);
            self.sync_drawer_status(cx, ui, "Side -> Right");
            return Some("Drawer side: Right".to_owned());
        }
        if ui.button(cx, ids!(drw_side_left_btn)).clicked(actions) {
            drw.set_side(cx, DrawerSide::Left);
            self.sync_drawer_status(cx, ui, "Side -> Left");
            return Some("Drawer side: Left".to_owned());
        }
        if ui.button(cx, ids!(drw_side_bottom_btn)).clicked(actions) {
            drw.set_side(cx, DrawerSide::Bottom);
            self.sync_drawer_status(cx, ui, "Side -> Bottom");
            return Some("Drawer side: Bottom".to_owned());
        }
        if ui.button(cx, ids!(drw_scroll_body_btn)).clicked(actions) {
            let next_y = drw.body_scroll_pos(cx).y + 88.0;
            drw.set_body_scroll_y(cx, next_y);
            self.sync_drawer_status(cx, ui, "Scrolled inner body");
            return Some("Scrolled Drawer inner body".to_owned());
        }
        if ui
            .kit_text_input(cx, ids!(drw_draft_input))
            .changed(actions)
            .is_some()
        {
            self.sync_drawer_status(cx, ui, "Edited live draft");
            return Some("Updated Drawer live draft".to_owned());
        }
        if drw.confirmed(actions) {
            self.sync_drawer_status(cx, ui, "Confirmed Save");
            return Some("Confirmed KitDrawer".to_owned());
        }
        if drw.cancelled(actions) {
            self.sync_drawer_status(cx, ui, "Cancelled");
            return Some("Cancelled KitDrawer".to_owned());
        }
        if let Some(reason) = drw.dismissed(actions) {
            self.sync_drawer_status(cx, ui, &format!("Dismissed ({reason:?})"));
            return Some(format!("Dismissed KitDrawer ({reason:?})"));
        }

        // K-050 NavigationStack controls:
        let nav = ui.kit_navigation_stack(cx, ids!(navs_hero));
        if ui.button(cx, ids!(navs_jump_r812_btn)).clicked(actions) {
            let _ = nav.scroll_to_and_select(cx, "R812");
            self.sync_nav_status(cx, ui, "Scrolled to R812");
            return Some("Scrolled NavigationStack to R812".to_owned());
        }
        if ui.button(cx, ids!(navs_push_detail_btn)).clicked(actions) {
            let sel = nav.selected_list_id().unwrap_or_else(|| "R812".to_owned());
            let _ = nav.push(
                cx,
                NavRouteEntry::new("detail", format!("Detail {sel}")).with_param("id", &sel),
            );
            self.sync_nav_status(cx, ui, &format!("Pushed Detail ({sel})"));
            return Some(format!("Pushed Detail ({sel})"));
        }
        if ui.button(cx, ids!(navs_push_edit_btn)).clicked(actions)
            || ui
                .button(cx, ids!(navs_detail_to_edit_btn))
                .clicked(actions)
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
            let _ = ui
                .kit_text_input(cx, ids!(navs_edit_input))
                .sync_external_text(cx, &format!("shard_id={sel}; replicas=3; region=ap-east"));
            self.sync_nav_status(cx, ui, &format!("Pushed Edit ({sel})"));
            return Some(format!("Pushed Edit ({sel})"));
        }
        if ui.button(cx, ids!(navs_back_btn)).clicked(actions) {
            self.pop_epoch += 1;
            let _ = nav.pop_with_epoch(cx, self.pop_epoch, None);
            self.sync_nav_status(cx, ui, "Popped 1 route");
            return Some("Popped NavigationStack".to_owned());
        }
        if ui.button(cx, ids!(navs_delete_r812_btn)).clicked(actions) {
            let sel = nav.selected_list_id().unwrap_or_else(|| "R812".to_owned());
            let _ = nav.delete_list_item(cx, &sel);
            self.sync_nav_status(cx, ui, &format!("Deleted {sel}"));
            return Some(format!("Deleted {sel} from NavigationStack"));
        }
        if ui.button(cx, ids!(navs_deeplink_btn)).clicked(actions) {
            let rep = nav.open_deep_link(
                cx,
                vec![
                    NavRouteEntry::new("edit", "Edit R500").with_param("id", "R500"),
                    NavRouteEntry::new("unknown_plugin_route", "Ghost"),
                ],
                vec![NavRouteEntry::new("detail", "Detail R500").with_param("id", "R500")],
            );
            let _ = ui
                .kit_text_input(cx, ids!(navs_edit_input))
                .sync_external_text(cx, "shard_id=R500; deep_link_recovered=true");
            let ancestors = rep
                .map(|r| r.recovered_missing_ancestors)
                .unwrap_or_default();
            self.sync_nav_status(cx, ui, &format!("Deep-link recovered {ancestors:?}"));
            return Some("Recovered missing deep-link parent routes".to_owned());
        }
        if ui.button(cx, ids!(navs_reset_btn)).clicked(actions) {
            let _ = nav.open_deep_link(cx, vec![], vec![]);
            nav.set_list_items(cx, Self::seed_1000_items());
            let _ = nav.scroll_to_and_select(cx, "R812");
            self.sync_nav_status(cx, ui, "Reset 1,000 rows at R812");
            return Some("Reset NavigationStack to R812".to_owned());
        }
        if let Some(sel) = nav.list_record_selected(actions) {
            self.sync_nav_status(cx, ui, &format!("Selected {sel}"));
            return Some(format!("Selected {sel}"));
        }
        if let Some(sel) = nav.list_record_activated(actions) {
            let _ = nav.push(
                cx,
                NavRouteEntry::new("detail", format!("Detail {sel}")).with_param("id", &sel),
            );
            self.sync_nav_status(cx, ui, &format!("Activated Detail ({sel})"));
            return Some(format!("Activated {sel}"));
        }
        if nav.popped(actions).is_some() {
            self.sync_nav_status(cx, ui, "Restored previous route");
            return Some("Restored previous route".to_owned());
        }

        None
    }
}
