//! Standalone external consumer exercising `makepad-kit` `data` controls solo
//! (`--no-default-features --features data`: `K-034 KitVirtualList`, `K-035 KitTreeView`,
//! `K-036 KitTable`, `K-037 KitDataGrid`, and `K-039 KitPagination`).
pub use makepad_kit::makepad_widgets;
use makepad_kit::prelude::*;

kit_app_main!(App);

script_mod! {
    use mod.prelude.widgets.*
    use mod.kit.*

    startup() do #(App::script_component(vm)){
        ui: Root{
            main_window := Window{
                window.title: "Makepad Kit — Data Controls Fixture (B3 & B4)"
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
                        KitLabelTitle{ text: "Data Controls Fixture (B3 & B4)" }
                        View{ width: Fill height: 1 }
                        switch_stage_btn := KitButtonOutline{ text: "Switch B4" }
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

                    // Stage B3: VirtualList + TreeView
                    stage_b3 := View{
                        width: Fill height: Fit flow: Down spacing: 10
                        clip_x: false clip_y: false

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
                    }

                    // Stage B4: Table + 10,000 × 12 DataGrid + Pagination
                    stage_b4 := View{
                        visible: false
                        width: Fill height: Fit flow: Down spacing: 8
                        clip_x: false clip_y: false

                        View{
                            width: Fill height: Fit flow: Right align: Align{ y: 0.5 } spacing: 10
                            clip_x: false clip_y: false
                            tbl_status := KitLabelCaption{ text: "TBL: rows=2 cols=3 act=none" }
                            dg_status := KitLabelCaption{ text: "DG: 10000x12 mounted=0 R42=R42_C3 R9957=R9957_C3 note=ready" }
                            pg_status := KitLabelCaption{ text: "PG: p=3/3 ps=10 reqs=0 stale=0" }
                        }

                        View{
                            width: Fill height: Fit flow: Right align: Align{ y: 0.5 } spacing: 6
                            clip_x: false clip_y: false
                            tbl_empty_btn := KitButtonOutline{
                                height: 28 draw_bg.border_radius: 8.0 text: "TBL Empty"
                            }
                            tbl_fill_btn := KitButtonOutline{
                                height: 28 draw_bg.border_radius: 8.0 text: "TBL Fill"
                            }
                            dg_sort_edit_btn := KitButtonOutline{
                                height: 28 draw_bg.border_radius: 8.0 text: "DG SortMidEdit"
                            }
                            dg_commit_btn := KitButton{
                                height: 28 draw_bg.border_radius: 8.0 text: "DG Commit"
                            }
                            dg_cancel_btn := KitButtonOutline{
                                height: 28 draw_bg.border_radius: 8.0 text: "DG Cancel"
                            }
                            dg_conflict_btn := KitButtonOutline{
                                height: 28 draw_bg.border_radius: 8.0 text: "DG Conflict"
                            }
                            dg_del_mid_btn := KitButtonOutline{
                                height: 28 draw_bg.border_radius: 8.0 text: "DG DelMid"
                            }
                            pg_del21_btn := KitButtonOutline{
                                height: 28 draw_bg.border_radius: 8.0 text: "PG Del21"
                            }
                            pg_unk_btn := KitButtonOutline{
                                height: 28 draw_bg.border_radius: 8.0 text: "PG Unknown"
                            }
                        }

                        tbl_main := KitTable{
                            width: Fill
                            caption: "Regional shards (Table vs DataGrid: use DataGrid below for 10,000 × 12)"
                            empty_message: "No shards configured (headers preserved)."
                            a11y_name: "Regional shards table"
                        }

                        dg_main := KitDataGrid{
                            width: Fill
                            height: 222
                            a11y_name: "Orders 10k data grid"
                        }

                        View{
                            width: Fill height: Fit flow: Right align: Align{ y: 0.5 } spacing: 14
                            clip_x: false clip_y: false
                            pg_main := KitPagination{
                                page: 3
                                page_size: 10
                                total_items: 21
                                a11y_name: "Shard pages"
                            }
                            View{ width: Fill height: 1 }
                            dg_disabled := KitDataGrid{
                                width: 240
                                height: 72
                                enabled: false
                                a11y_name: "Disabled grid"
                            }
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
    #[rust]
    show_b4: bool,
    #[rust]
    tbl_last_act: String,
    #[rust]
    dg_note: String,
    #[rust]
    pg_reqs: usize,
    #[rust]
    pg_stale: usize,
    #[rust]
    pg_known_total: Option<usize>,
}

impl App {
    fn build_table_cols() -> Vec<TableColumnSpec> {
        vec![
            TableColumnSpec::new("shard", "Shard").with_weight(0.8),
            TableColumnSpec::new("desc", "Description").with_weight(2.2),
            TableColumnSpec::new("qps", "QPS")
                .with_weight(0.75)
                .with_align(TableAlign::Right),
        ]
    }

    fn build_table_rows() -> Vec<TableRowSpec> {
        vec![
            TableRowSpec::new(
                "sh-01",
                vec![
                    "us-east-01".to_owned(),
                    "Primary analytics shard — 超长多语言描述文本严格截断在列内绝不覆盖右侧按钮"
                        .to_owned(),
                    "14,820".to_owned(),
                ],
            )
            .with_action(TableRowAction::new("inspect", "Inspect")),
            TableRowSpec::new(
                "sh-02",
                vec![
                    "ap-tokyo-02".to_owned(),
                    "Archival cold replica (locked)".to_owned(),
                    "7,260".to_owned(),
                ],
            )
            .with_action(TableRowAction::new("inspect", "Locked").disabled()),
        ]
    }

    fn build_10k_grid_cols() -> Vec<GridColumnSpec> {
        (0..12)
            .map(|c| {
                let title = match c {
                    0 => "Row ID".to_owned(),
                    1 => "Rank".to_owned(),
                    2 => "Service".to_owned(),
                    3 => "Owner Note".to_owned(),
                    _ => format!("Col {c}"),
                };
                let spec = GridColumnSpec::new(format!("C{c}"), title, 112.0);
                if c == 0 {
                    spec.read_only()
                } else {
                    spec
                }
            })
            .collect()
    }

    fn build_10k_grid_rows() -> Vec<GridRowSpec> {
        (0..10_000)
            .map(|r| {
                let cells = (0..12)
                    .map(|c| match c {
                        0 => format!("R{r}"),
                        1 => format!("{}", 10_000 - r),
                        _ => format!("R{r}_C{c}"),
                    })
                    .collect();
                GridRowSpec::new(format!("R{r}"), cells)
            })
            .collect()
    }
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

        // B4 controls
        self.tbl_last_act = "none".to_owned();
        self.dg_note = "ready".to_owned();
        self.pg_reqs = 0;
        self.pg_stale = 0;
        self.pg_known_total = Some(21);

        let tbl = self.ui.kit_table(cx, ids!(tbl_main));
        tbl.set_columns(cx, Self::build_table_cols());
        tbl.set_rows(cx, Self::build_table_rows());
        tbl.set_footer_cells(
            cx,
            vec![
                "Total".to_owned(),
                "2 shards".to_owned(),
                "22,080".to_owned(),
            ],
        );

        let dg = self.ui.kit_data_grid(cx, ids!(dg_main));
        let _ = dg.cancel_edit(cx);
        dg.try_set_columns(cx, Self::build_10k_grid_cols()).unwrap();
        dg.try_set_rows(cx, Self::build_10k_grid_rows()).unwrap();
        let _ = dg.sort_by(cx, "C1", GridSortDirection::None);
        let _ = dg.scroll_to(cx, 0.0, 0.0);
        let _ = dg.select_cell(cx, "R0", "C1");

        let dg_dis = self.ui.kit_data_grid(cx, ids!(dg_disabled));
        dg_dis
            .try_set_columns(cx, vec![GridColumnSpec::new("C0", "Locked", 120.0)])
            .unwrap();
        dg_dis
            .try_set_rows(cx, vec![GridRowSpec::new("D0", vec!["Locked".to_owned()])])
            .unwrap();

        self.ui
            .kit_pagination(cx, ids!(pg_main))
            .sync_known(cx, 3, 10, 21);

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

        let tbl = self.ui.kit_table(cx, ids!(tbl_main));
        self.ui.label(cx, ids!(tbl_status)).set_text(
            cx,
            &format!(
                "TBL: rows={} cols={} act={}",
                tbl.row_count(),
                tbl.column_count(),
                self.tbl_last_act
            ),
        );

        let dg = self.ui.kit_data_grid(cx, ids!(dg_main));
        let r42 = dg
            .cell_value("R42", "C3")
            .unwrap_or_else(|| "del".to_owned());
        let r9957 = dg
            .cell_value("R9957", "C3")
            .unwrap_or_else(|| "del".to_owned());
        self.ui.label(cx, ids!(dg_status)).set_text(
            cx,
            &format!(
                "DG: {}x{} mounted={} R42={r42} R9957={r9957} note={}",
                dg.total_row_count(),
                dg.column_count(),
                dg.mounted_row_count(),
                self.dg_note
            ),
        );

        let pg = self.ui.kit_pagination(cx, ids!(pg_main));
        let tot = pg
            .total_pages()
            .map_or_else(|| "unk".to_owned(), |n| n.to_string());
        self.ui.label(cx, ids!(pg_status)).set_text(
            cx,
            &format!(
                "PG: p={}/{tot} ps={} reqs={} stale={}",
                pg.page(),
                pg.page_size(),
                self.pg_reqs,
                self.pg_stale
            ),
        );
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
                || self
                    .ui
                    .kit_pagination(cx, ids!(pg_main))
                    .page_requested(actions)
                    .is_some()
            {
                self.echoes += 1;
            }
            return;
        }

        if self.ui.button(cx, ids!(switch_stage_btn)).clicked(actions) {
            self.show_b4 = !self.show_b4;
            self.ui
                .view(cx, ids!(stage_b3))
                .set_visible(cx, !self.show_b4);
            self.ui
                .view(cx, ids!(stage_b4))
                .set_visible(cx, self.show_b4);
            self.ui.button(cx, ids!(switch_stage_btn)).set_text(
                cx,
                if self.show_b4 {
                    "Switch B3"
                } else {
                    "Switch B4"
                },
            );
            self.sync_status(cx);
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
            return;
        }

        // B4 actions: KitTable, KitDataGrid, KitPagination
        let tbl = self.ui.kit_table(cx, ids!(tbl_main));
        if self.ui.button(cx, ids!(tbl_empty_btn)).clicked(actions) {
            tbl.set_rows(cx, Vec::new());
            tbl.set_footer_cells(cx, Vec::new());
            self.tbl_last_act = "empty".to_owned();
            self.sync_status(cx);
            return;
        }
        if self.ui.button(cx, ids!(tbl_fill_btn)).clicked(actions) {
            tbl.set_rows(cx, Self::build_table_rows());
            tbl.set_footer_cells(
                cx,
                vec![
                    "Total".to_owned(),
                    "2 shards".to_owned(),
                    "22,080".to_owned(),
                ],
            );
            self.tbl_last_act = "filled".to_owned();
            self.sync_status(cx);
            return;
        }
        if let Some((rid, aid)) = tbl.row_action(actions) {
            self.tbl_last_act = format!("{rid}:{aid}");
            self.sync_status(cx);
            return;
        }

        let dg = self.ui.kit_data_grid(cx, ids!(dg_main));
        if self.ui.button(cx, ids!(dg_sort_edit_btn)).clicked(actions) {
            let _ = dg.begin_edit(cx, "R42", "C3");
            let _ = dg.update_edit_draft(cx, "SORTED_R42_OK");
            let _ = dg.sort_by(cx, "C1", GridSortDirection::Ascending);
            self.dg_note = "offscreen_edit".to_owned();
            self.sync_status(cx);
            return;
        }
        if self.ui.button(cx, ids!(dg_commit_btn)).clicked(actions) {
            match dg.commit_edit(cx) {
                Ok(c) => self.dg_note = format!("ok_{}:{}", c.key.row_id, c.key.col_id),
                Err(e) => self.dg_note = format!("err_{e:?}"),
            }
            self.sync_status(cx);
            return;
        }
        if self.ui.button(cx, ids!(dg_cancel_btn)).clicked(actions) {
            if dg.cancel_edit(cx).is_some() {
                self.dg_note = "cancelled".to_owned();
            }
            self.sync_status(cx);
            return;
        }
        if self.ui.button(cx, ids!(dg_conflict_btn)).clicked(actions) {
            let _ = dg.begin_edit(cx, "R42", "C3");
            let _ = dg.update_edit_draft(cx, "STALE_CLIENT");
            let _ = dg.update_row_external(cx, "R42", "C3", "SERVER_V8", 8);
            if dg.commit_edit(cx).is_err() {
                self.dg_note = "rev_conflict".to_owned();
            }
            self.sync_status(cx);
            return;
        }
        if self.ui.button(cx, ids!(dg_del_mid_btn)).clicked(actions) {
            let _ = dg.begin_edit(cx, "R41", "C3");
            let _ = dg.update_edit_draft(cx, "DELETED_ROW_EDIT");
            let _ = dg.remove_row(cx, "R41");
            if dg.commit_edit(cx).is_err() {
                self.dg_note = "row_deleted".to_owned();
            }
            self.sync_status(cx);
            return;
        }
        if let Some(c) = dg.cell_committed(actions) {
            self.dg_note = format!("ok_{}:{}", c.key.row_id, c.key.col_id);
            self.sync_status(cx);
            return;
        }
        if dg.edit_cancelled(actions).is_some()
            || dg.commit_rejected(actions).is_some()
            || dg.cell_selected(actions).is_some()
            || dg.sort_changed(actions).is_some()
            || dg.column_resized(actions).is_some()
        {
            self.sync_status(cx);
            return;
        }

        let pg = self.ui.kit_pagination(cx, ids!(pg_main));
        if self.ui.button(cx, ids!(pg_del21_btn)).clicked(actions) {
            self.pg_known_total = Some(20);
            let sub_acts = cx.capture_actions(|cx| {
                let _ = pg.reconcile_known_total(cx, 20);
                // Second reconcile call while loading MUST emit 0 duplicate requests!
                let _ = pg.reconcile_known_total(cx, 20);
            });
            for act in sub_acts.filter_widget_actions_cast::<KitPaginationAction>(
                self.ui.widget(cx, ids!(pg_main)).widget_uid(),
            ) {
                if let KitPaginationAction::PageRequested(req) = act {
                    self.pg_reqs += 1;
                    if !pg.complete_request(cx, req.epoch + 99, 1, 10, Some(20), false) {
                        self.pg_stale += 1;
                    }
                    let _ = pg.complete_request(
                        cx,
                        req.epoch,
                        req.page,
                        req.page_size,
                        Some(20),
                        false,
                    );
                }
            }
            self.sync_status(cx);
            return;
        }
        if self.ui.button(cx, ids!(pg_unk_btn)).clicked(actions) {
            self.pg_known_total = None;
            self.applying_programmatic = true;
            pg.sync_unknown(cx, 2, 10, true);
            self.applying_programmatic = false;
            self.sync_status(cx);
            return;
        }
        if let Some(req) = pg.page_requested(actions) {
            self.pg_reqs += 1;
            let has_next = self.pg_known_total.is_none() && req.page < 4;
            let _ = pg.complete_request(
                cx,
                req.epoch,
                req.page,
                req.page_size,
                self.pg_known_total,
                has_next,
            );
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
