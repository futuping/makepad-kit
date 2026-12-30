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
                        width: Fill height: Fit flow: Right align: Align{ y: 0.5 } spacing: 8
                        tv_move_dup_btn := KitButtonOutline{
                            height: 28 draw_bg.border_radius: 8.0 text: "Move billing/index.sql -> auth"
                        }
                        tv_collapse_auth_btn := KitButtonOutline{
                            height: 28 draw_bg.border_radius: 8.0 text: "Collapse auth (Focus Retreat)"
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
}

#[cfg(not(feature = "data"))]
script_mod! {
    use mod.prelude.widgets.*
    use mod.widgets.*

    mod.web_pages = mod.web_pages || {}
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
                        "Variable-height payload #{i} — 变高多行日志与滚动锚点校准"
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

    pub fn init(&mut self, cx: &mut Cx, ui: &WidgetRef) {
        let vl = ui.kit_virtual_list(cx, ids!(vl_hero));
        let _ = vl.try_set_rows(cx, Self::sample_10k_rows());
        let _ = vl.set_selected_id(cx, Some("row-0"));

        let tv = ui.kit_tree_view(cx, ids!(tv_hero));
        let _ = tv.try_set_nodes(cx, Self::sample_tree_nodes());
        let _ = tv.expand_node(cx, "svc-auth");
        let _ = tv.expand_node(cx, "svc-billing");
        let _ = tv.set_selected_id(cx, Some("bill-idx"));
        let _ = tv.set_focused_id(cx, Some("bill-idx"));
    }

    fn refresh_labels(&self, cx: &mut Cx, ui: &WidgetRef) {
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

        let tv = ui.kit_tree_view(cx, ids!(tv_hero));
        ui.label(cx, ids!(tv_hero_status)).set_text(
            cx,
            &format!(
                "tree-view/reorder · Selected: {} · Focused: {} · DiscardedStale: {}",
                tv.selected_id().unwrap_or_else(|| "none".to_owned()),
                tv.focused_id().unwrap_or_else(|| "none".to_owned()),
                self.discarded_stale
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
            self.refresh_labels(cx, ui);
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
            self.refresh_labels(cx, ui);
            return Some(format!("Prepended {hid} (ScrollAnchor preserved)"));
        }
        if ui.button(cx, ids!(vl_grow_btn)).clicked(actions) {
            let _ = vl.record_measured_height(cx, "row-4195", 132.0);
            self.refresh_labels(cx, ui);
            return Some("Expanded row-4195 to 132px above anchor".to_owned());
        }
        if ui.button(cx, ids!(vl_jump_9800_btn)).clicked(actions) {
            let _ = vl.scroll_to_row_offset(cx, "row-9800", 0.0);
            self.refresh_labels(cx, ui);
            return Some("Recycled rows at row-9800 (zero state leak)".to_owned());
        }
        if ui.button(cx, ids!(vl_empty_btn)).clicked(actions) {
            let _ = vl.try_set_rows(cx, Vec::new());
            self.refresh_labels(cx, ui);
            return Some("Cleared VirtualList to empty state".to_owned());
        }
        if ui.button(cx, ids!(vl_reset_btn)).clicked(actions) || vl.empty_action_requested(actions)
        {
            self.head_seq = 0;
            let _ = vl.try_set_rows(cx, Self::sample_10k_rows());
            let _ = vl.set_selected_id(cx, Some("row-0"));
            let _ = vl.scroll_to(cx, 0.0);
            self.refresh_labels(cx, ui);
            return Some("Restored 10,000 VirtualList rows".to_owned());
        }
        if let Some(sel) = vl.selected(actions) {
            self.refresh_labels(cx, ui);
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
            self.refresh_labels(cx, ui);
            return Some("Moved billing/index.sql (bill-idx) into auth".to_owned());
        }
        if ui.button(cx, ids!(tv_collapse_auth_btn)).clicked(actions) {
            let _ = tv.collapse_node(cx, "svc-auth");
            self.refresh_labels(cx, ui);
            return Some("Collapsed auth (focus retreated to parent)".to_owned());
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
            self.refresh_labels(cx, ui);
            return Some("Discarded stale lazy subtree response".to_owned());
        }
        if ui.button(cx, ids!(tv_reset_btn)).clicked(actions) {
            self.head_seq = 0;
            let _ = tv.try_set_nodes(cx, Self::sample_tree_nodes());
            let _ = tv.expand_node(cx, "svc-auth");
            let _ = tv.expand_node(cx, "svc-billing");
            let _ = tv.set_selected_id(cx, Some("bill-idx"));
            let _ = tv.set_focused_id(cx, Some("bill-idx"));
            self.refresh_labels(cx, ui);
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
                self.refresh_labels(cx, ui);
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
            self.refresh_labels(cx, ui);
            return Some(format!("Loaded lazy children for {nid} (epoch {ep})"));
        }
        if let Some(sel) = tv.selected(actions) {
            self.refresh_labels(cx, ui);
            return Some(format!("TreeView selected {sel}"));
        }

        None
    }
}
