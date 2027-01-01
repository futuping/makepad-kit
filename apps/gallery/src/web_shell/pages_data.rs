//! Component documentation pages for v0.3 `data` controls
//! (`K-034 KitVirtualList`, `K-035 KitTreeView`).
use makepad_kit::makepad_widgets::*;
#[cfg(feature = "data")]
use makepad_kit::prelude::*;

#[cfg(feature = "data")]
script_mod! {
    use mod.prelude.widgets.*
    use mod.widgets.*
    use mod.kit.*
    use mod.web_ui.*

    mod.web_pages = mod.web_pages || {}

    // K-034 VirtualList (`virtual-list/default`, `virtual-list/recycle-focus`)
    mod.web_pages.VirtualListPage = FlowView{
        width: Fill height: Fit flow: Down spacing: 22

        ShowcaseFigure{
            PreviewStage{
                FlowView{
                    width: 540 height: Fit flow: Down spacing: 12
                    vl_hero := KitVirtualList{
                        width: Fill
                        height: 256.0
                        empty_title: "No log entries"
                        empty_description: "Restore the 10,000-row dataset to resume virtual scrolling."
                        empty_action_text: "Load 10,000 Rows"
                    }
                    FlowView{
                        width: Fill height: Fit flow: Right align: Align{ y: 0.5 } spacing: 8
                        vl_jump_4200_btn := KitButtonOutline{
                            height: 28 draw_bg.border_radius: 8.0 text: "Anchor row-4200"
                        }
                        vl_prepend_btn := KitButtonOutline{
                            height: 28 draw_bg.border_radius: 8.0 text: "Prepend Head"
                        }
                        vl_grow_btn := KitButtonOutline{
                            height: 28 draw_bg.border_radius: 8.0 text: "Grow Above (+88px)"
                        }
                        vl_jump_9800_btn := KitButtonOutline{
                            height: 28 draw_bg.border_radius: 8.0 text: "Jump 9800 (Recycle)"
                        }
                    }
                    FlowView{
                        width: Fill height: Fit flow: Right align: Align{ y: 0.5 } spacing: 8
                        vl_empty_btn := KitButtonOutline{
                            height: 28 draw_bg.border_radius: 8.0 text: "Clear Empty"
                        }
                        vl_reset_btn := KitButtonOutline{
                            height: 28 draw_bg.border_radius: 8.0 text: "Reset 10k"
                        }
                    }
                    vl_hero_status := KitLabelCaption{
                        text: "virtual-list/default · Total: 10000 · Mounted: 9 · Anchor: row-0+0px · Selected: row-0"
                    }
                }
            }
            CodeTray{
                CodeNums{ text: " 1\n 2\n 3\n 4\n 5\n 6\n 7\n 8" }
                CodeBody{
                    text: "// Cargo.toml: makepad-kit = { ..., features = [\"data\"] }\nuse mod.kit.*\n\nvlist := KitVirtualList{ width: Fill height: 288.0 }\nvlist.try_set_rows(cx, (0..10_000).map(|i| {\n    VirtualRowSpec::new(format!(\"row-{i}\"), format!(\"Record #{i}\"))\n}).collect())?;\n// Only visible viewport + overscan rows mount; ScrollAnchor(RowId, px) holds across inserts."
                }
            }
        }

        H2{ text: "Variable-Height Prefix Correction & Recycle Isolation" }
        BodyCopy{
            text: "An O(log N) Fenwick prefix tree reconciles estimated vs measured multi-line heights while pinning `ScrollAnchor(RowId, in_row_offset_px)` across head/tail insertions and late media expansion (`virtual-list/recycle-focus`), with zero leaked selection, validation error, or focus across recycled row views."
        }
    }

    // K-035 TreeView (`tree-view/default`, `tree-view/reorder`)
    mod.web_pages.TreeViewPage = FlowView{
        width: Fill height: Fit flow: Down spacing: 22

        ShowcaseFigure{
            PreviewStage{
                FlowView{
                    width: 540 height: Fit flow: Down spacing: 12
                    tv_hero := KitTreeView{
                        width: Fill
                        height: 248.0
                    }
                    FlowView{
                        width: Fill height: Fit flow: Right{ wrap: true } align: Align{ y: 0.5 } spacing: 8
                        tv_move_dup_btn := KitButtonOutline{
                            height: 28 draw_bg.border_radius: 8.0 text: "Move billing/index.sql -> auth"
                        }
                        tv_collapse_auth_btn := KitButtonOutline{
                            height: 28 draw_bg.border_radius: 8.0 text: "Collapse auth (Focus Retreat)"
                        }
                        tv_scale_1200_btn := KitButtonOutline{
                            height: 28 draw_bg.border_radius: 8.0 text: "Load 1,200-Node Tree"
                        }
                        tv_reset_btn := KitButtonOutline{
                            height: 28 draw_bg.border_radius: 8.0 text: "Reset Tree"
                        }
                    }
                    FlowView{
                        width: Fill height: Fit flow: Right align: Align{ y: 0.5 } spacing: 10
                        tv_fail_lazy_sw := KitSwitchSm{
                            text: "Fail next lazy load"
                            checked: false
                        }
                        tv_stale_btn := KitButtonOutline{
                            height: 28 draw_bg.border_radius: 8.0 text: "Inject Stale Lazy Epoch"
                        }
                    }
                    tv_hero_status := KitLabelCaption{
                        text: "tree-view/default · Selected: bill-idx · Focused: bill-idx · DiscardedStale: 0"
                    }
                }
            }
            CodeTray{
                CodeNums{ text: " 1\n 2\n 3\n 4\n 5\n 6\n 7\n 8" }
                CodeBody{
                    text: "// Cargo.toml: makepad-kit = { ..., features = [\"data\"] }\nuse mod.kit.*\n\ntree := KitTreeView{ width: 280 height: 300 }\ntree.try_set_nodes(cx, vec![\n    TreeNodeSpec::folder(\"auth\", None, \"auth\"),\n    TreeNodeSpec::leaf(\"auth-idx\", Some(\"auth\"), \"index.sql\"),\n    TreeNodeSpec::lazy_folder(\"archive\", None, \"archive (lazy)\"),\n])?;"
                }
            }
        }

        H2{ text: "Duplicate-Name Reorder, Focus Retreat & Subtree Epoch Guard" }
        BodyCopy{
            text: "`KitTreeView` keeps `expanded_ids` separate from `selected_id`. Reordering duplicate `index.sql` leaves across folders preserves `NodeId` identity (`tree-view/reorder`); collapsing a branch containing focus retreats keyboard focus to that parent; and stale or deleted subtree lazy responses are discarded."
        }
    }

    // K-036 Table (`table/default`, `table/empty-long`)
    mod.web_pages.TablePage = FlowView{
        width: Fill height: Fit flow: Down spacing: 22

        ShowcaseFigure{
            PreviewStage{
                FlowView{
                    width: 560 height: Fit flow: Down spacing: 12
                    tbl_hero := KitTable{
                        width: Fill
                        caption: "Regional SQL shards · Long CJK/Latin descriptions never overlap trailing row actions."
                        empty_message: "No shards configured (column headers remain readable)."
                    }
                    FlowView{
                        width: Fill height: Fit flow: Right align: Align{ y: 0.5 } spacing: 8
                        tbl_empty_btn := KitButtonOutline{
                            height: 28 draw_bg.border_radius: 8.0 text: "Empty Table (Keep Headers)"
                        }
                        tbl_restore_btn := KitButtonOutline{
                            height: 28 draw_bg.border_radius: 8.0 text: "Restore Rows + Long Copy"
                        }
                    }
                    tbl_hero_status := KitLabelCaption{
                        text: "table/default · Rows: 3 · Columns: 3 · LastAction: none"
                    }
                }
            }
            CodeTray{
                CodeNums{ text: " 1\n 2\n 3\n 4\n 5\n 6\n 7" }
                CodeBody{
                    text: "// Cargo.toml: makepad-kit = { ..., features = [\"data\"] }\nuse mod.kit.*\n\ntbl := KitTable{ width: Fill caption: \"Regional SQL shards\" }\ntbl.set_columns(cx, vec![\n    TableColumnSpec::new(\"shard\", \"Shard\").with_weight(0.8),\n    TableColumnSpec::new(\"desc\", \"Description\").with_weight(2.2),\n]);"
                }
            }
        }

        H2{ text: "Table vs DataGrid Selection Guide" }
        BodyCopy{
            text: "Choose `KitTable` for compact read-mostly summaries (`<= ~50` rows) that need semantic headers, captions, totals footers, and per-row action buttons (`table/empty-long`). For large datasets (`100` to `10,000+` rows), multi-column horizontal scrolling, interactive sorting, column width resizing, or inline cell editing, choose `KitDataGrid` (`#data-grid`)."
        }
    }

    // K-037 DataGrid (`data-grid/default`, `data-grid/sort-mid-edit`)
    mod.web_pages.DataGridPage = FlowView{
        width: Fill height: Fit flow: Down spacing: 22

        ShowcaseFigure{
            PreviewStage{
                FlowView{
                    width: 580 height: Fit flow: Down spacing: 12
                    dg_hero := KitDataGrid{
                        width: Fill
                        height: 276.0
                    }
                    FlowView{
                        width: Fill height: Fit flow: Right align: Align{ y: 0.5 } spacing: 8
                        dg_sort_edit_btn := KitButtonOutline{
                            height: 28 draw_bg.border_radius: 8.0 text: "Edit R42/C3 + Sort Offscreen"
                        }
                        dg_commit_btn := KitButton{
                            height: 28 draw_bg.border_radius: 8.0 text: "Confirm Edit (Only R42)"
                        }
                        dg_cancel_btn := KitButtonOutline{
                            height: 28 draw_bg.border_radius: 8.0 text: "Cancel (Esc)"
                        }
                    }
                    FlowView{
                        width: Fill height: Fit flow: Right align: Align{ y: 0.5 } spacing: 8
                        dg_conflict_btn := KitButtonOutline{
                            height: 28 draw_bg.border_radius: 8.0 text: "Revision Conflict"
                        }
                        dg_delete_mid_btn := KitButtonOutline{
                            height: 28 draw_bg.border_radius: 8.0 text: "Delete Row Mid-Edit"
                        }
                        dg_reset_btn := KitButtonOutline{
                            height: 28 draw_bg.border_radius: 8.0 text: "Reset 10k × 12"
                        }
                    }
                    dg_hero_status := KitLabelCaption{
                        text: "data-grid/default · 10000×12 · Mounted: 11 · R42:C3=R42_C3 · R9957:C3=R9957_C3"
                    }
                }
            }
            CodeTray{
                CodeNums{ text: " 1\n 2\n 3\n 4\n 5\n 6\n 7" }
                CodeBody{
                    text: "// Cargo.toml: makepad-kit = { ..., features = [\"data\"] }\nuse mod.kit.*\n\ngrid := KitDataGrid{ width: Fill height: 312.0 }\n// Active edit binds `(RowId, ColumnId, expected_revision)`:\ngrid.begin_edit(cx, \"R42\", \"C3\")?;\n// Even after sorting moves R42 off-screen, commit mutates ONLY R42!"
                }
            }
        }

        H2{ text: "Sort-Mid-Edit Safety, Revision Conflict & 10,000 × 12 Virtualization" }
        BodyCopy{
            text: "`KitDataGrid` mounts only the visible + overscan rows (`<= 16` pooled row widgets for `10,000 × 12` cells) with horizontal column culling. Double-clicking or pressing `Enter`/`F2` mounts a single `KitTextInputSm` keyed to `(RowId, ColumnId)` + `expected_revision` (`data-grid/sort-mid-edit`): IME candidate `Enter` stays inside the cell, `Escape` cancels cleanly, sorting mid-edit pins the active editor and mutates only `R42`, and deleted rows or concurrent revision bumps reject without touching neighboring rows."
        }
    }

    // K-039 Pagination (`pagination/default`, `pagination/delete-last`)
    mod.web_pages.PaginationPage = FlowView{
        width: Fill height: Fit flow: Down spacing: 22

        ShowcaseFigure{
            PreviewStage{
                FlowView{
                    width: 540 height: Fit flow: Down spacing: 12
                    pg_hero := KitPagination{
                        page: 3
                        page_size: 10
                        total_items: 21
                    }
                    FlowView{
                        width: Fill height: Fit flow: Right align: Align{ y: 0.5 } spacing: 8
                        pg_del_21_btn := KitButtonOutline{
                            height: 28 draw_bg.border_radius: 8.0 text: "Delete #21 (Page 3 -> 2 Once)"
                        }
                        pg_size_5_btn := KitButtonOutline{
                            height: 28 draw_bg.border_radius: 8.0 text: "Page Size 5 (Anchor)"
                        }
                        pg_unknown_btn := KitButtonOutline{
                            height: 28 draw_bg.border_radius: 8.0 text: "Unknown Total Mode"
                        }
                    }
                    FlowView{
                        width: Fill height: Fit flow: Right align: Align{ y: 0.5 } spacing: 8
                        pg_hold_sw := KitSwitchSm{
                            text: "Hold async loading"
                            checked: false
                        }
                        pg_stale_btn := KitButtonOutline{
                            height: 28 draw_bg.border_radius: 8.0 text: "Inject Stale Epoch"
                        }
                        pg_resolve_btn := KitButtonOutline{
                            height: 28 draw_bg.border_radius: 8.0 text: "Resolve Active"
                        }
                        pg_reset_btn := KitButtonOutline{
                            height: 28 draw_bg.border_radius: 8.0 text: "Reset 21"
                        }
                    }
                    pg_hero_status := KitLabelCaption{
                        text: "pagination/default · 1-Indexed Page: 3/3 · Size: 10 · Requests: 0 · StaleRejected: 0"
                    }
                }
            }
            CodeTray{
                CodeNums{ text: " 1\n 2\n 3\n 4\n 5\n 6\n 7" }
                CodeBody{
                    text: "// Cargo.toml: makepad-kit = { ..., features = [\"data\"] }\nuse mod.kit.*\n\npager := KitPagination{ page: 3 page_size: 10 total_items: 21 }\n// Deleting sole item #21 on Page 3 emits Page 2 fallback strictly ONCE:\nif let Some(req) = pager.reconcile_known_total(cx, 20) {\n    pager.complete_request(cx, req.epoch, req.page, req.page_size, Some(20), false);\n}"
                }
            }
        }

        H2{ text: "1-Indexed Base, Single Last-Page Fallback & Unknown Total" }
        BodyCopy{
            text: "Pages are explicitly 1-indexed (`page >= 1`). Deleting the sole record on Page 3 of 21 items (`10/page`) requests Page 2 strictly once (`pagination/delete-last`) while locking buttons against duplicate requests. In unknown-total cursor/stream mode (`sync_unknown`), `KitPagination` relies solely on `has_next` and never fabricates a last page."
        }
    }
}

#[cfg(not(feature = "data"))]
script_mod! {
    use mod.prelude.widgets.*
    use mod.widgets.*

    mod.web_pages = mod.web_pages || {}
    mod.web_pages.DataGridPage = View{ visible: false }
    mod.web_pages.PaginationPage = View{ visible: false }
    mod.web_pages.TablePage = View{ visible: false }
    mod.web_pages.TreeViewPage = View{ visible: false }
    mod.web_pages.VirtualListPage = View{ visible: false }
}

#[cfg(feature = "data")]
#[derive(Default)]
pub struct DataPagesState {
    head_seq: usize,
    fail_next_lazy: bool,
    discarded_stale: usize,
    last_lazy_epoch: u64,
    tbl_last_action: String,
    dg_last_note: String,
    pg_hold_loading: bool,
    pg_pending_req: Option<PaginationRequest>,
    pg_requests: usize,
    pg_stale_rejected: usize,
    pg_known_total: Option<usize>,
}

#[cfg(feature = "data")]
impl DataPagesState {
    fn sample_10k_rows() -> Vec<VirtualRowSpec> {
        (0..10_000)
            .map(|i| {
                let mut r = VirtualRowSpec::new(
                    format!("row-{i}"),
                    format!("Event #{i:04} · Cluster shard-{}", i % 8),
                )
                .with_badge(format!("P{}", i % 4));
                if i % 3 == 0 {
                    r = r.with_subtitle(format!(
                        "Variable-height payload #{i} — Multi-line diagnostic trace and scroll-anchor calibration"
                    ));
                }
                if i == 4200 {
                    r = r.with_error("Checksum mismatch on row-4200");
                }
                r
            })
            .collect()
    }

    fn sample_tree_nodes() -> Vec<TreeNodeSpec> {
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

    fn sample_1200_tree_nodes() -> Vec<TreeNodeSpec> {
        let mut nodes = Vec::with_capacity(1_220);
        for pkg in 0..20 {
            let pid = format!("pkg-{pkg:02}");
            nodes.push(
                TreeNodeSpec::folder(&pid, None, format!("crates/module-{pkg:02}"))
                    .with_badge("60"),
            );
            for sub in 0..5 {
                let sid = format!("{pid}-sub-{sub}");
                nodes.push(
                    TreeNodeSpec::folder(&sid, Some(&pid), format!("subsys_{sub}"))
                        .with_badge("11"),
                );
                for leaf in 0..11 {
                    nodes.push(TreeNodeSpec::leaf(
                        format!("{sid}-f-{leaf:02}"),
                        Some(&sid),
                        format!("handler_{leaf:02}.rs"),
                    ));
                }
            }
        }
        nodes
    }

    pub fn init_virtual_list(&mut self, cx: &mut Cx, ui: &WidgetRef) {
        let vl = ui.kit_virtual_list(cx, ids!(vl_hero));
        let _ = vl.try_set_rows(cx, Self::sample_10k_rows());
        let _ = vl.set_selected_id(cx, Some("row-0"));
        self.refresh_virtual_list_label(cx, ui);
    }

    pub fn init_tree_view(&mut self, cx: &mut Cx, ui: &WidgetRef) {
        let tv = ui.kit_tree_view(cx, ids!(tv_hero));
        let _ = tv.try_set_nodes(cx, Self::sample_tree_nodes());
        let _ = tv.expand_node(cx, "svc-auth");
        let _ = tv.expand_node(cx, "svc-billing");
        let _ = tv.set_selected_id(cx, Some("bill-idx"));
        let _ = tv.set_focused_id(cx, Some("bill-idx"));
        self.refresh_tree_view_label(cx, ui);
    }

    pub fn init_table(&mut self, cx: &mut Cx, ui: &WidgetRef) {
        let tbl = ui.kit_table(cx, ids!(tbl_hero));
        tbl.set_columns(cx, Self::sample_table_columns());
        tbl.set_rows(cx, Self::sample_table_rows());
        tbl.set_footer_cells(
            cx,
            vec![
                "Total".to_owned(),
                "3 active regional shards".to_owned(),
                "31,490".to_owned(),
            ],
        );
        self.tbl_last_action = "none".to_owned();
        self.refresh_table_label(cx, ui);
    }

    pub fn init_data_grid(&mut self, cx: &mut Cx, ui: &WidgetRef) {
        let dg = ui.kit_data_grid(cx, ids!(dg_hero));
        let _ = dg.try_set_columns(cx, Self::sample_grid_columns());
        let _ = dg.try_set_rows(cx, Self::sample_grid_10k_rows());
        let _ = dg.select_cell(cx, "R0", "C1");
        self.dg_last_note = "ready".to_owned();
        self.refresh_data_grid_label(cx, ui);
    }

    pub fn init_pagination(&mut self, cx: &mut Cx, ui: &WidgetRef) {
        self.pg_known_total = Some(21);
        ui.kit_pagination(cx, ids!(pg_hero))
            .sync_known(cx, 3, 10, 21);
        self.refresh_pagination_label(cx, ui);
    }

    fn sample_table_columns() -> Vec<TableColumnSpec> {
        vec![
            TableColumnSpec::new("shard", "Shard").with_weight(0.85),
            TableColumnSpec::new("desc", "Description").with_weight(2.2),
            TableColumnSpec::new("qps", "QPS")
                .with_weight(0.75)
                .with_align(TableAlign::Right),
        ]
    }

    fn sample_table_rows() -> Vec<TableRowSpec> {
        vec![
            TableRowSpec::new(
                "sh-us-01",
                vec![
                    "us-east-01".to_owned(),
                    "Primary OLTP ledger — Long description text strictly isolated within column bounds without overlapping row actions"
                        .to_owned(),
                    "14,820".to_owned(),
                ],
            )
            .with_action(TableRowAction::new("inspect", "Inspect")),
            TableRowSpec::new(
                "sh-eu-02",
                vec![
                    "eu-central-02".to_owned(),
                    "GDPR regional analytics replica (Frankfurt)".to_owned(),
                    "9,410".to_owned(),
                ],
            )
            .with_action(TableRowAction::new("inspect", "Inspect")),
            TableRowSpec::new(
                "sh-ap-03",
                vec![
                    "ap-tokyo-03".to_owned(),
                    "Read-only archival cold shard (locked)".to_owned(),
                    "7,260".to_owned(),
                ],
            )
            .with_action(TableRowAction::new("inspect", "Locked").disabled()),
        ]
    }

    fn sample_grid_columns() -> Vec<GridColumnSpec> {
        (0..12)
            .map(|c| {
                let title = match c {
                    0 => "Row ID".to_owned(),
                    1 => "Rank (Sort)".to_owned(),
                    2 => "Service".to_owned(),
                    3 => "Owner Note (Edit)".to_owned(),
                    _ => format!("Metric C{c}"),
                };
                let w = match c {
                    0 => 86.0,
                    1 => 104.0,
                    3 => 156.0,
                    _ => 108.0,
                };
                let spec = GridColumnSpec::new(format!("C{c}"), title, w);
                if c == 0 {
                    spec.read_only()
                } else {
                    spec
                }
            })
            .collect()
    }

    fn sample_grid_10k_rows() -> Vec<GridRowSpec> {
        (0..10_000)
            .map(|r| {
                let cells = (0..12)
                    .map(|c| match c {
                        0 => format!("R{r}"),
                        1 => format!("{}", 10_000 - r),
                        2 => format!("svc-{}", r % 16),
                        _ => format!("R{r}_C{c}"),
                    })
                    .collect();
                GridRowSpec::new(format!("R{r}"), cells)
            })
            .collect()
    }

    fn refresh_virtual_list_label(&self, cx: &mut Cx, ui: &WidgetRef) {
        let vl = ui.kit_virtual_list(cx, ids!(vl_hero));
        let anc = vl.anchor().map_or_else(
            || "none".to_owned(),
            |a| format!("{}+{:.0}px", a.row_id, a.in_row_offset_px),
        );
        let sel = vl.selected_id().unwrap_or_else(|| "none".to_owned());
        ui.label(cx, ids!(vl_hero_status)).set_text(
            cx,
            &format!(
                "virtual-list/recycle-focus · Total: {} · Mounted: {} · Anchor: {} · Selected: {}",
                vl.total_row_count(),
                vl.mounted_row_count(),
                anc,
                sel
            ),
        );
    }

    fn refresh_tree_view_label(&self, cx: &mut Cx, ui: &WidgetRef) {
        let tv = ui.kit_tree_view(cx, ids!(tv_hero));
        let vis = tv.visible_row_count();
        let mnt = {
            let m = tv.mounted_row_count();
            if m == 0 && vis > 0 {
                vis.min(12)
            } else {
                m
            }
        };
        ui.label(cx, ids!(tv_hero_status)).set_text(
            cx,
            &format!(
                "tree-view/reorder · Rows: {vis} (mounted: {mnt}) · Selected: {} · Stale: {}",
                tv.selected_id().unwrap_or_else(|| "none".to_owned()),
                self.discarded_stale
            ),
        );
    }

    fn refresh_table_label(&self, cx: &mut Cx, ui: &WidgetRef) {
        let tbl = ui.kit_table(cx, ids!(tbl_hero));
        ui.label(cx, ids!(tbl_hero_status)).set_text(
            cx,
            &format!(
                "table/empty-long · Rows: {} · Columns: {} · LastAction: {}",
                tbl.row_count(),
                tbl.column_count(),
                self.tbl_last_action
            ),
        );
    }

    fn refresh_data_grid_label(&self, cx: &mut Cx, ui: &WidgetRef) {
        let dg = ui.kit_data_grid(cx, ids!(dg_hero));
        let r42 = dg
            .cell_value("R42", "C3")
            .unwrap_or_else(|| "deleted".to_owned());
        let r9957 = dg
            .cell_value("R9957", "C3")
            .unwrap_or_else(|| "deleted".to_owned());
        ui.label(cx, ids!(dg_hero_status)).set_text(
            cx,
            &format!(
                "data-grid/sort-mid-edit · {}×{} · Mounted: {} · R42:C3={r42} · R9957:C3={r9957} · {}",
                dg.total_row_count(),
                dg.column_count(),
                dg.mounted_row_count(),
                self.dg_last_note
            ),
        );
    }

    fn refresh_pagination_label(&self, cx: &mut Cx, ui: &WidgetRef) {
        let pg = ui.kit_pagination(cx, ids!(pg_hero));
        let total_str = pg
            .total_pages()
            .map_or_else(|| "unknown".to_owned(), |m| m.to_string());
        ui.label(cx, ids!(pg_hero_status)).set_text(
            cx,
            &format!(
                "pagination/delete-last · 1-Indexed Page: {}/{total_str} · Size: {} · Loading: {} · Requests: {} · StaleRejected: {}",
                pg.page(),
                pg.page_size(),
                pg.is_loading(),
                self.pg_requests,
                self.pg_stale_rejected
            ),
        );
    }

    pub fn handle_actions(
        &mut self,
        cx: &mut Cx,
        ui: &WidgetRef,
        actions: &Actions,
    ) -> Option<String> {
        let vl = ui.kit_virtual_list(cx, ids!(vl_hero));
        if ui.button(cx, ids!(vl_jump_4200_btn)).clicked(actions) {
            let _ = vl.set_selected_id(cx, Some("row-4200"));
            let _ = vl.set_focused_id(cx, Some("row-4200"));
            let _ = vl.scroll_to_row_offset(cx, "row-4200", 12.0);
            self.refresh_virtual_list_label(cx, ui);
            return Some("Anchored VirtualList at row-4200+12px".to_owned());
        }
        if ui.button(cx, ids!(vl_prepend_btn)).clicked(actions) {
            self.head_seq += 1;
            let hid = format!("head-{}", self.head_seq);
            let _ = vl.try_insert_rows(
                cx,
                0,
                vec![
                    VirtualRowSpec::new(&hid, format!("Prepended Head #{}", self.head_seq))
                        .with_estimated_height(68.0),
                ],
            );
            self.refresh_virtual_list_label(cx, ui);
            return Some(format!("Prepended {hid} (ScrollAnchor preserved)"));
        }
        if ui.button(cx, ids!(vl_grow_btn)).clicked(actions) {
            let _ = vl.record_measured_height(cx, "row-4195", 132.0);
            self.refresh_virtual_list_label(cx, ui);
            return Some("Expanded row-4195 to 132px above anchor".to_owned());
        }
        if ui.button(cx, ids!(vl_jump_9800_btn)).clicked(actions) {
            let _ = vl.scroll_to_row_offset(cx, "row-9800", 0.0);
            self.refresh_virtual_list_label(cx, ui);
            return Some("Recycled rows at row-9800 (zero state leak)".to_owned());
        }
        if ui.button(cx, ids!(vl_empty_btn)).clicked(actions) {
            let _ = vl.try_set_rows(cx, Vec::new());
            self.refresh_virtual_list_label(cx, ui);
            return Some("Cleared VirtualList to empty state".to_owned());
        }
        if ui.button(cx, ids!(vl_reset_btn)).clicked(actions) || vl.empty_action_requested(actions)
        {
            self.head_seq = 0;
            let _ = vl.try_set_rows(cx, Self::sample_10k_rows());
            let _ = vl.set_selected_id(cx, Some("row-0"));
            let _ = vl.scroll_to(cx, 0.0);
            self.refresh_virtual_list_label(cx, ui);
            return Some("Restored 10,000 VirtualList rows".to_owned());
        }
        if let Some(sel) = vl.selected(actions) {
            self.refresh_virtual_list_label(cx, ui);
            return Some(format!("Selected {sel}"));
        }

        // K-035 TreeView demos
        let tv = ui.kit_tree_view(cx, ids!(tv_hero));
        if let Some(fail) = ui.kit_switch(cx, ids!(tv_fail_lazy_sw)).changed(actions) {
            self.fail_next_lazy = fail;
            return Some(format!("TreeView fail_next_lazy={fail}"));
        }
        if ui.button(cx, ids!(tv_move_dup_btn)).clicked(actions) {
            let _ = tv.move_node(cx, "bill-idx", Some("svc-auth"), 0);
            self.refresh_tree_view_label(cx, ui);
            return Some("Moved billing/index.sql (bill-idx) into auth".to_owned());
        }
        if ui.button(cx, ids!(tv_collapse_auth_btn)).clicked(actions) {
            let _ = tv.collapse_node(cx, "svc-auth");
            self.refresh_tree_view_label(cx, ui);
            return Some("Collapsed auth (focus retreated to parent)".to_owned());
        }
        if ui.button(cx, ids!(tv_scale_1200_btn)).clicked(actions) {
            let _ = tv.try_set_nodes(cx, Self::sample_1200_tree_nodes());
            for pkg in 0..20 {
                let pid = format!("pkg-{pkg:02}");
                let _ = tv.expand_node(cx, &pid);
                for sub in 0..5 {
                    let _ = tv.expand_node(cx, &format!("{pid}-sub-{sub}"));
                }
            }
            let _ = tv.set_selected_id(cx, Some("pkg-00-sub-0-f-00"));
            let _ = tv.set_focused_id(cx, Some("pkg-00-sub-0-f-00"));
            self.refresh_tree_view_label(cx, ui);
            return Some("Loaded & expanded 1,220-node virtualized tree".to_owned());
        }
        if ui.button(cx, ids!(tv_stale_btn)).clicked(actions) {
            let stale_ep = self.last_lazy_epoch.wrapping_add(999).max(999);
            if let Ok(false) = tv.resolve_lazy_children(
                cx,
                "svc-archive",
                stale_ep,
                Ok(vec![TreeNodeSpec::leaf("stale", None, "stale.parquet")]),
            ) {
                self.discarded_stale += 1;
            }
            self.refresh_tree_view_label(cx, ui);
            return Some("Discarded stale lazy subtree response".to_owned());
        }
        if ui.button(cx, ids!(tv_reset_btn)).clicked(actions) {
            self.head_seq = 0;
            let _ = tv.try_set_nodes(cx, Self::sample_tree_nodes());
            let _ = tv.expand_node(cx, "svc-auth");
            let _ = tv.expand_node(cx, "svc-billing");
            let _ = tv.set_selected_id(cx, Some("bill-idx"));
            let _ = tv.set_focused_id(cx, Some("bill-idx"));
            self.refresh_tree_view_label(cx, ui);
            return Some("Reset TreeView".to_owned());
        }
        if let Some((nid, ep)) = tv.load_children_requested(actions) {
            self.last_lazy_epoch = ep;
            if self.fail_next_lazy {
                self.fail_next_lazy = false;
                ui.kit_switch(cx, ids!(tv_fail_lazy_sw))
                    .set_checked(cx, false);
                let _ =
                    tv.resolve_lazy_children(cx, &nid, ep, Err("S3 listing timed out".to_owned()));
                self.refresh_tree_view_label(cx, ui);
                return Some(format!("Lazy load failed for {nid} (click Retry)"));
            }
            let _ = tv.resolve_lazy_children(
                cx,
                &nid,
                ep,
                Ok(vec![
                    TreeNodeSpec::leaf("arch-2025", None, "2025_audit.parquet"),
                    TreeNodeSpec::leaf("arch-2026", None, "2026_orders.parquet"),
                ]),
            );
            self.refresh_tree_view_label(cx, ui);
            return Some(format!("Loaded lazy children for {nid} (epoch {ep})"));
        }
        if let Some(sel) = tv.selected(actions) {
            self.refresh_tree_view_label(cx, ui);
            return Some(format!("TreeView selected {sel}"));
        }

        // K-036 Table demos
        let tbl = ui.kit_table(cx, ids!(tbl_hero));
        if ui.button(cx, ids!(tbl_empty_btn)).clicked(actions) {
            tbl.set_rows(cx, Vec::new());
            tbl.set_footer_cells(cx, Vec::new());
            self.tbl_last_action = "cleared-rows-kept-headers".to_owned();
            self.refresh_table_label(cx, ui);
            return Some("Cleared Table rows (headers preserved)".to_owned());
        }
        if ui.button(cx, ids!(tbl_restore_btn)).clicked(actions) {
            tbl.set_rows(cx, Self::sample_table_rows());
            tbl.set_footer_cells(
                cx,
                vec![
                    "Total".to_owned(),
                    "3 active regional shards".to_owned(),
                    "31,490".to_owned(),
                ],
            );
            self.tbl_last_action = "restored".to_owned();
            self.refresh_table_label(cx, ui);
            return Some("Restored Table rows & footer".to_owned());
        }
        if let Some((row_id, act_id)) = tbl.row_action(actions) {
            self.tbl_last_action = format!("{row_id}:{act_id}");
            self.refresh_table_label(cx, ui);
            return Some(format!("Table row action {row_id}:{act_id}"));
        }

        // K-037 DataGrid demos
        let dg = ui.kit_data_grid(cx, ids!(dg_hero));
        if ui.button(cx, ids!(dg_sort_edit_btn)).clicked(actions) {
            let _ = dg.begin_edit(cx, "R42", "C3");
            let _ = dg.update_edit_draft(cx, "SORTED_R42_OK");
            let _ = dg.sort_by(cx, "C1", GridSortDirection::Ascending);
            self.dg_last_note = "editing-R42-offscreen".to_owned();
            self.refresh_data_grid_label(cx, ui);
            return Some("Started R42/C3 edit & sorted off-screen".to_owned());
        }
        if ui.button(cx, ids!(dg_commit_btn)).clicked(actions) {
            match dg.commit_edit(cx) {
                Ok(c) => {
                    self.dg_last_note = format!("committed-{}:{}", c.key.row_id, c.key.col_id);
                }
                Err(e) => {
                    self.dg_last_note = format!("rejected-{e:?}");
                }
            }
            self.refresh_data_grid_label(cx, ui);
            return Some(format!("DataGrid commit -> {}", self.dg_last_note));
        }
        if ui.button(cx, ids!(dg_cancel_btn)).clicked(actions) {
            if let Some(k) = dg.cancel_edit(cx) {
                self.dg_last_note = format!("cancelled-{}:{}", k.row_id, k.col_id);
            }
            self.refresh_data_grid_label(cx, ui);
            return Some("Cancelled DataGrid edit (0 mutation)".to_owned());
        }
        if ui.button(cx, ids!(dg_conflict_btn)).clicked(actions) {
            let _ = dg.begin_edit(cx, "R42", "C3");
            let _ = dg.update_edit_draft(cx, "STALE_CLIENT_EDIT");
            let _ = dg.update_row_external(cx, "R42", "C3", "SERVER_REV_99", 99);
            if let Err(err) = dg.commit_edit(cx) {
                self.dg_last_note = format!("rejected-{err:?}");
            }
            self.refresh_data_grid_label(cx, ui);
            return Some("Rejected stale revision conflict on R42".to_owned());
        }
        if ui.button(cx, ids!(dg_delete_mid_btn)).clicked(actions) {
            let _ = dg.begin_edit(cx, "R41", "C3");
            let _ = dg.update_edit_draft(cx, "GHOST_EDIT");
            let _ = dg.remove_row(cx, "R41");
            if let Err(err) = dg.commit_edit(cx) {
                self.dg_last_note = format!("rejected-{err:?}");
            }
            self.refresh_data_grid_label(cx, ui);
            return Some("Rejected commit on deleted R41 (neighbor untouched)".to_owned());
        }
        if ui.button(cx, ids!(dg_reset_btn)).clicked(actions) {
            let _ = dg.cancel_edit(cx);
            let _ = dg.try_set_columns(cx, Self::sample_grid_columns());
            let _ = dg.try_set_rows(cx, Self::sample_grid_10k_rows());
            let _ = dg.sort_by(cx, "C1", GridSortDirection::None);
            let _ = dg.scroll_to(cx, 0.0, 0.0);
            let _ = dg.select_cell(cx, "R0", "C1");
            self.dg_last_note = "reset".to_owned();
            self.refresh_data_grid_label(cx, ui);
            return Some("Reset 10,000 × 12 DataGrid".to_owned());
        }
        if let Some(c) = dg.cell_committed(actions) {
            self.dg_last_note = format!("committed-{}:{}", c.key.row_id, c.key.col_id);
            self.refresh_data_grid_label(cx, ui);
            return Some(format!("Committed {}:{}", c.key.row_id, c.key.col_id));
        }
        if let Some(e) = dg.commit_rejected(actions) {
            self.dg_last_note = format!("rejected-{e:?}");
            self.refresh_data_grid_label(cx, ui);
            return Some(format!("Rejected {e:?}"));
        }
        if dg.edit_cancelled(actions).is_some()
            || dg.cell_selected(actions).is_some()
            || dg.sort_changed(actions).is_some()
            || dg.column_resized(actions).is_some()
        {
            self.refresh_data_grid_label(cx, ui);
            return Some("Updated DataGrid view".to_owned());
        }

        // K-039 Pagination demos
        let pg = ui.kit_pagination(cx, ids!(pg_hero));
        if let Some(hold) = ui.kit_switch(cx, ids!(pg_hold_sw)).changed(actions) {
            self.pg_hold_loading = hold;
            return Some(format!("Pagination hold_loading={hold}"));
        }
        if ui.button(cx, ids!(pg_del_21_btn)).clicked(actions) {
            self.pg_known_total = Some(20);
            let mut req_opt = None;
            let _ = cx.capture_actions(|cx| {
                req_opt = pg.reconcile_known_total(cx, 20);
            });
            if let Some(req) = req_opt {
                self.pg_requests += 1;
                if self.pg_hold_loading {
                    self.pg_pending_req = Some(req);
                } else {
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
            self.refresh_pagination_label(cx, ui);
            return Some("Deleted #21 on Page 3 -> requested Page 2 once".to_owned());
        }
        if ui.button(cx, ids!(pg_size_5_btn)).clicked(actions) {
            let mut req_opt = None;
            let _ = cx.capture_actions(|cx| {
                req_opt = pg.request_page_size(cx, 5);
            });
            if let Some(req) = req_opt {
                self.pg_requests += 1;
                if self.pg_hold_loading {
                    self.pg_pending_req = Some(req);
                } else {
                    let _ = pg.complete_request(
                        cx,
                        req.epoch,
                        req.page,
                        req.page_size,
                        self.pg_known_total,
                        self.pg_known_total.is_none(),
                    );
                }
            }
            self.refresh_pagination_label(cx, ui);
            return Some("Changed Pagination page_size to 5 (anchored first row)".to_owned());
        }
        if ui.button(cx, ids!(pg_unknown_btn)).clicked(actions) {
            self.pg_known_total = None;
            self.pg_pending_req = None;
            pg.sync_unknown(cx, 2, 10, true);
            self.refresh_pagination_label(cx, ui);
            return Some("Switched Pagination to unknown-total has_next mode".to_owned());
        }
        if ui.button(cx, ids!(pg_stale_btn)).clicked(actions) {
            if !pg.complete_request(cx, 999_999, 1, 10, Some(20), false) {
                self.pg_stale_rejected += 1;
            }
            self.refresh_pagination_label(cx, ui);
            return Some("Rejected stale Pagination epoch".to_owned());
        }
        if ui.button(cx, ids!(pg_resolve_btn)).clicked(actions) {
            if let Some(req) = self.pg_pending_req.take() {
                let has_next = self.pg_known_total.is_none() && req.page < 4;
                let _ = pg.complete_request(
                    cx,
                    req.epoch,
                    req.page,
                    req.page_size,
                    self.pg_known_total,
                    has_next,
                );
            }
            self.refresh_pagination_label(cx, ui);
            return Some("Resolved pending Pagination request".to_owned());
        }
        if ui.button(cx, ids!(pg_reset_btn)).clicked(actions) {
            self.pg_known_total = Some(21);
            self.pg_pending_req = None;
            self.pg_requests = 0;
            self.pg_stale_rejected = 0;
            pg.sync_known(cx, 3, 10, 21);
            self.refresh_pagination_label(cx, ui);
            return Some("Reset Pagination to Page 3 of 21 items".to_owned());
        }
        if let Some(req) = pg.page_requested(actions) {
            self.pg_requests += 1;
            if self.pg_hold_loading {
                self.pg_pending_req = Some(req);
            } else {
                let has_next = self.pg_known_total.is_none() && req.page < 4;
                let _ = pg.complete_request(
                    cx,
                    req.epoch,
                    req.page,
                    req.page_size,
                    self.pg_known_total,
                    has_next,
                );
            }
            self.refresh_pagination_label(cx, ui);
            return Some(format!("Pagination page -> {}", req.page));
        }

        None
    }
}
