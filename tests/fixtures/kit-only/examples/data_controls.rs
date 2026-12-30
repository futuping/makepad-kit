//! Standalone external consumer exercising `makepad-kit` `data` controls solo
//! (`--no-default-features --features data`: `K-034 KitVirtualList` and `K-035 KitTreeView`).
pub use makepad_kit::makepad_widgets;
use makepad_kit::prelude::*;

kit_app_main!(App);

script_mod! {
    use mod.prelude.widgets.*
    use mod.kit.*

    startup() do #(App::script_component(vm)){
        ui: Root{
            main_window := Window{
                window.title: "Makepad Kit — Data Controls Fixture (B3)"
                window.inner_size: vec2(960, 720)
                pass.clear_color: mod.kit.palette.surface
                body +: {
                    padding: 18
                    flow: Down
                    spacing: 10
                    clip_x: false
                    clip_y: false

                    View{
                        width: Fill height: Fit flow: Right align: Align{ y: 0.5 } spacing: 8
                        clip_x: false clip_y: false
                        KitLabelTitle{ text: "Data Controls Fixture (B3 · VirtualList & TreeView)" }
                        View{ width: Fill height: 1 }
                        reset_btn := KitButtonOutline{ text: "Reset" }
                        toggle_theme := KitButtonOutline{ text: "Toggle theme" }
                    }

                    // Telemetry status row
                    View{
                        width: Fill height: Fit flow: Right align: Align{ y: 0.5 } spacing: 12
                        clip_x: false clip_y: false
                        vl_status := KitLabelCaption{ text: "VL: total=10000 mounted=0 anc=row-0+0 sel=row-0" }
                        tv_status := KitLabelCaption{ text: "TV: sel=bill-idx foc=bill-idx stale=0" }
                        echo_status := KitLabelCaption{ text: "Echoes: 0" }
                    }

                    KitDivider{}

                    // Action bar for deterministic 10k VirtualList & TreeView operations
                    View{
                        width: Fill height: Fit flow: Right align: Align{ y: 0.5 } spacing: 8
                        clip_x: false clip_y: false
                        vl_end_btn := KitButtonOutline{
                            height: 28 draw_bg.border_radius: 8.0 text: "VL End"
                        }
                        vl_top_btn := KitButtonOutline{
                            height: 28 draw_bg.border_radius: 8.0 text: "VL Top"
                        }
                        vl_anchor_btn := KitButtonOutline{
                            height: 28 draw_bg.border_radius: 8.0 text: "Anchor 4200"
                        }
                        vl_mutate_btn := KitButtonOutline{
                            height: 28 draw_bg.border_radius: 8.0 text: "Insert+Grow"
                        }
                        vl_recycle_btn := KitButtonOutline{
                            height: 28 draw_bg.border_radius: 8.0 text: "Recycle 9800"
                        }
                        vl_clear_btn := KitButtonOutline{
                            height: 28 draw_bg.border_radius: 8.0 text: "Clear VL"
                        }
                    }

                    View{
                        width: Fill height: Fit flow: Right align: Align{ y: 0.5 } spacing: 8
                        clip_x: false clip_y: false
                        tv_reorder_btn := KitButtonOutline{
                            height: 28 draw_bg.border_radius: 8.0 text: "Reorder Dup"
                        }
                        tv_collapse_btn := KitButtonOutline{
                            height: 28 draw_bg.border_radius: 8.0 text: "Collapse Auth"
                        }
                        tv_fail_sw := KitSwitchSm{
                            text: "Fail lazy"
                            checked: false
                        }
                        tv_stale_btn := KitButtonOutline{
                            height: 28 draw_bg.border_radius: 8.0 text: "Send Stale"
                        }
                    }

                    // Main side-by-side TreeView (left) + 10k VirtualList (right) + disabled checks
                    View{
                        width: Fill height: Fit flow: Right spacing: 14
                        clip_x: false clip_y: false

                        tv_main := KitTreeView{
                            width: 320
                            height: 360
                            a11y_name: "Project files tree"
                        }

                        vl_main := KitVirtualList{
                            width: 590
                            height: 360
                            a11y_name: "Event log virtual list"
                            empty_title: "No events"
                            empty_description: "Click below to reload 10,000 rows."
                            empty_action_text: "Reload 10k"
                        }
                    }

                    View{
                        width: Fill height: Fit flow: Right spacing: 14
                        clip_x: false clip_y: false
                        tv_disabled := KitTreeView{
                            width: 320
                            height: 76
                            enabled: false
                            a11y_name: "Disabled tree"
                        }
                        vl_disabled := KitVirtualList{
                            width: 590
                            height: 76
                            enabled: false
                            a11y_name: "Disabled virtual list"
                        }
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
    fail_lazy: bool,
    #[rust]
    stale_discarded: usize,
    #[rust]
    last_lazy_epoch: u64,
    #[rust]
    insert_seq: usize,
}

impl App {
    fn build_10k_rows() -> Vec<VirtualRowSpec> {
        (0..10_000)
            .map(|i| {
                let mut spec = VirtualRowSpec::new(
                    format!("row-{i}"),
                    format!("Record #{i:04} · Cluster shard-{}", i % 8),
                )
                .with_badge(format!("P{}", i % 4));
                if i % 4 == 0 {
                    spec = spec.with_subtitle(format!(
                        "Variable-height detail #{i} — 变高日志行与前缀高度修正"
                    ));
                }
                if i == 4200 {
                    spec = spec.with_error("Quota exceeded on row-4200");
                }
                spec
            })
            .collect()
    }

    fn build_tree_nodes() -> Vec<TreeNodeSpec> {
        vec![
            TreeNodeSpec::folder("svc-auth", None, "auth").with_badge("2"),
            TreeNodeSpec::leaf("auth-idx", Some("svc-auth"), "index.sql"),
            TreeNodeSpec::leaf("auth-cfg", Some("svc-auth"), "schema.toml"),
            TreeNodeSpec::folder("svc-billing", None, "billing").with_badge("2"),
            TreeNodeSpec::leaf("bill-idx", Some("svc-billing"), "index.sql"),
            TreeNodeSpec::leaf("bill-led", Some("svc-billing"), "ledger.sql"),
            TreeNodeSpec::lazy_folder("svc-archive", None, "archive (lazy)"),
        ]
    }

    fn reset_all(&mut self, cx: &mut Cx) {
        self.applying_programmatic = true;
        self.echoes = 0;
        self.fail_lazy = false;
        self.stale_discarded = 0;
        self.last_lazy_epoch = 0;
        self.insert_seq = 0;

        self.ui
            .kit_switch(cx, ids!(tv_fail_sw))
            .set_checked(cx, false);

        let vl = self.ui.kit_virtual_list(cx, ids!(vl_main));
        vl.try_set_rows(cx, Self::build_10k_rows()).unwrap();
        let _ = vl.set_selected_id(cx, Some("row-0"));
        let _ = vl.scroll_to(cx, 0.0);

        let vl_dis = self.ui.kit_virtual_list(cx, ids!(vl_disabled));
        let _ = vl_dis.try_set_rows(cx, vec![VirtualRowSpec::new("d-0", "Locked Row #0")]);

        let tv = self.ui.kit_tree_view(cx, ids!(tv_main));
        tv.try_set_nodes(cx, Self::build_tree_nodes()).unwrap();
        let _ = tv.expand_node(cx, "svc-auth");
        let _ = tv.expand_node(cx, "svc-billing");
        let _ = tv.set_selected_id(cx, Some("bill-idx"));
        let _ = tv.set_focused_id(cx, Some("bill-idx"));

        let tv_dis = self.ui.kit_tree_view(cx, ids!(tv_disabled));
        let _ = tv_dis.try_set_nodes(cx, vec![TreeNodeSpec::leaf("dl-0", None, "Locked Leaf")]);

        self.applying_programmatic = false;
        self.sync_status(cx);
    }

    fn sync_status(&self, cx: &mut Cx) {
        let vl = self.ui.kit_virtual_list(cx, ids!(vl_main));
        let anc = vl.anchor().map_or_else(
            || "none".to_owned(),
            |a| format!("{}+{:.0}", a.row_id, a.in_row_offset_px),
        );
        self.ui.label(cx, ids!(vl_status)).set_text(
            cx,
            &format!(
                "VL: total={} mounted={} anc={} sel={}",
                vl.total_row_count(),
                vl.mounted_row_count(),
                anc,
                vl.selected_id().unwrap_or_else(|| "none".to_owned())
            ),
        );

        let tv = self.ui.kit_tree_view(cx, ids!(tv_main));
        self.ui.label(cx, ids!(tv_status)).set_text(
            cx,
            &format!(
                "TV: sel={} foc={} stale={}",
                tv.selected_id().unwrap_or_else(|| "none".to_owned()),
                tv.focused_id().unwrap_or_else(|| "none".to_owned()),
                self.stale_discarded
            ),
        );
        self.ui
            .label(cx, ids!(echo_status))
            .set_text(cx, &format!("Echoes: {}", self.echoes));
    }
}

impl MatchEvent for App {
    fn handle_actions(&mut self, cx: &mut Cx, actions: &Actions) {
        if self.applying_programmatic {
            if self
                .ui
                .kit_virtual_list(cx, ids!(vl_main))
                .selected(actions)
                .is_some()
                || self
                    .ui
                    .kit_tree_view(cx, ids!(tv_main))
                    .selected(actions)
                    .is_some()
            {
                self.echoes += 1;
            }
            return;
        }

        if self.ui.button(cx, ids!(reset_btn)).clicked(actions) {
            let check_acts = cx.capture_actions(|cx| {
                self.reset_all(cx);
            });
            if self
                .ui
                .kit_virtual_list(cx, ids!(vl_main))
                .selected(&check_acts)
                .is_some()
                || self
                    .ui
                    .kit_tree_view(cx, ids!(tv_main))
                    .selected(&check_acts)
                    .is_some()
            {
                self.echoes += 1;
            }
            self.sync_status(cx);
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

        let vl = self.ui.kit_virtual_list(cx, ids!(vl_main));
        if self.ui.button(cx, ids!(vl_end_btn)).clicked(actions) {
            let max_y = vl.max_scroll_y_px();
            let _ = vl.scroll_to(cx, max_y);
            self.sync_status(cx);
            return;
        }
        if self.ui.button(cx, ids!(vl_top_btn)).clicked(actions) {
            let _ = vl.scroll_to(cx, 0.0);
            self.sync_status(cx);
            return;
        }
        if self.ui.button(cx, ids!(vl_anchor_btn)).clicked(actions) {
            let _ = vl.set_selected_id(cx, Some("row-4200"));
            let _ = vl.set_focused_id(cx, Some("row-4200"));
            let _ = vl.scroll_to_row_offset(cx, "row-4200", 12.0);
            self.sync_status(cx);
            return;
        }
        if self.ui.button(cx, ids!(vl_mutate_btn)).clicked(actions) {
            self.insert_seq += 1;
            let s = self.insert_seq;
            vl.try_insert_rows(
                cx,
                0,
                vec![
                    VirtualRowSpec::new(format!("head-{s}"), format!("Head #{s}"))
                        .with_estimated_height(70.0),
                ],
            )
            .unwrap();
            let tail_at = vl.total_row_count();
            vl.try_insert_rows(
                cx,
                tail_at,
                vec![VirtualRowSpec::new(
                    format!("tail-{s}"),
                    format!("Tail #{s}"),
                )],
            )
            .unwrap();
            let _ = vl.record_measured_height(cx, "row-4192", 144.0);
            self.sync_status(cx);
            return;
        }
        if self.ui.button(cx, ids!(vl_recycle_btn)).clicked(actions) {
            let _ = vl.scroll_to_row_offset(cx, "row-9800", 0.0);
            self.sync_status(cx);
            return;
        }
        if self.ui.button(cx, ids!(vl_clear_btn)).clicked(actions) {
            let _ = vl.try_set_rows(cx, Vec::new());
            self.sync_status(cx);
            return;
        }
        if vl.empty_action_requested(actions) {
            vl.try_set_rows(cx, Self::build_10k_rows()).unwrap();
            let _ = vl.set_selected_id(cx, Some("row-0"));
            self.sync_status(cx);
            return;
        }
        if vl.selected(actions).is_some() {
            self.sync_status(cx);
            return;
        }

        let tv = self.ui.kit_tree_view(cx, ids!(tv_main));
        if let Some(f) = self.ui.kit_switch(cx, ids!(tv_fail_sw)).changed(actions) {
            self.fail_lazy = f;
            return;
        }
        if self.ui.button(cx, ids!(tv_reorder_btn)).clicked(actions) {
            tv.move_node(cx, "bill-idx", Some("svc-auth"), 0).unwrap();
            self.sync_status(cx);
            return;
        }
        if self.ui.button(cx, ids!(tv_collapse_btn)).clicked(actions) {
            let _ = tv.collapse_node(cx, "svc-auth");
            self.sync_status(cx);
            return;
        }
        if self.ui.button(cx, ids!(tv_stale_btn)).clicked(actions) {
            let bad_ep = self.last_lazy_epoch.wrapping_add(500).max(500);
            if let Ok(false) = tv.resolve_lazy_children(
                cx,
                "svc-archive",
                bad_ep,
                Ok(vec![TreeNodeSpec::leaf("stale", None, "stale.sql")]),
            ) {
                self.stale_discarded += 1;
            }
            self.sync_status(cx);
            return;
        }
        if let Some((nid, ep)) = tv.load_children_requested(actions) {
            self.last_lazy_epoch = ep;
            if self.fail_lazy {
                self.fail_lazy = false;
                self.ui
                    .kit_switch(cx, ids!(tv_fail_sw))
                    .set_checked(cx, false);
                let _ = tv.resolve_lazy_children(cx, &nid, ep, Err("Network timeout".to_owned()));
            } else {
                let _ = tv.resolve_lazy_children(
                    cx,
                    &nid,
                    ep,
                    Ok(vec![TreeNodeSpec::leaf(
                        "arch-2026",
                        None,
                        "2026_orders.parquet",
                    )]),
                );
            }
            self.sync_status(cx);
            return;
        }
        if tv.selected(actions).is_some() {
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
            self.reset_all(cx);
        }
        if let Event::KeyDown(ke) = event {
            if !ke.is_repeat && ke.key_code == KeyCode::F3 {
                let next = if base_theme(cx) == BaseTheme::Light {
                    BaseTheme::Dark
                } else {
                    BaseTheme::Light
                };
                set_base_theme(cx, next);
                cx.request_style_reload();
                return;
            }
        }
        self.match_event(cx, event);
        self.ui.handle_event(cx, event, &mut Scope::empty());
        self.sync_status(cx);
    }
}
