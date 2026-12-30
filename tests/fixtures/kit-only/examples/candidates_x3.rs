//! Standalone external consumer for Candidate Batch `X3` (`--features candidates,graph`):
//! - `K-062 EdgeEditor` (`edge-editor/default`, `edge-editor/cancel-bend`)
//! - `K-063 TreeSelect` (`tree-select/default`, `tree-select/filter-parent`)
//! - `K-064 Kanban` (`kanban/default`, `kanban/reject-move`)

pub use makepad_kit::makepad_widgets;
use makepad_kit::prelude::*;

kit_app_main!(App);

script_mod! {
    use mod.prelude.widgets.*
    use mod.kit.*

    startup() do #(App::script_component(vm)){
        ui: Root{
            main_window := Window{
                window.title: "Makepad Kit — Candidate Experiments X3 (EdgeEditor · TreeSelect · Kanban)"
                window.inner_size: vec2(1200, 780)
                pass.clear_color: mod.kit.palette.surface
                body +: {
                    padding: 16
                    flow: Down
                    spacing: 10
                    clip_x: false
                    clip_y: false

                    View{
                        width: Fill height: Fit flow: Right align: Align{ y: 0.5 } spacing: 8
                        clip_x: false clip_y: false
                        KitLabelTitle{ text: "Candidate Experiments X3 · K-062 EdgeEditor / K-063 TreeSelect / K-064 Kanban" }
                        View{ width: Fill height: 1 }
                        toggle_theme := KitButtonOutline{
                            height: 28 draw_bg.border_radius: 8.0 text: "Toggle theme"
                        }
                    }

                    View{
                        width: Fill height: Fit flow: Right{ wrap: true } spacing: 6
                        clip_x: false clip_y: false
                        edge_drag100_btn := KitButtonOutline{ height: 28 draw_bg.border_radius: 8.0 text: "Edge 100-Move Tx" }
                        edge_cancel_btn := KitButtonOutline{ height: 28 draw_bg.border_radius: 8.0 text: "Edge Cancel Mid-Drag" }
                        edge_zoom_btn := KitButtonOutline{ height: 28 draw_bg.border_radius: 8.0 text: "Edge Zoom Parity" }
                        edge_undo_btn := KitButtonOutline{ height: 28 draw_bg.border_radius: 8.0 text: "Edge Undo" }
                        tree_open_btn := KitButtonOutline{ height: 28 draw_bg.border_radius: 8.0 text: "Open TreeSelect" }
                        tree_dup_btn := KitButtonOutline{ height: 28 draw_bg.border_radius: 8.0 text: "Filter prod + Highlight EU" }
                        tree_esc_btn := KitButtonOutline{ height: 28 draw_bg.border_radius: 8.0 text: "Cancel & Restore US" }
                        tree_commit_eu_btn := KitButtonOutline{ height: 28 draw_bg.border_radius: 8.0 text: "Commit EU prod" }
                        kb_move_done_btn := KitButtonOutline{ height: 28 draw_bg.border_radius: 8.0 text: "Move to Empty Done" }
                        kb_failures_btn := KitButtonOutline{ height: 28 draw_bg.border_radius: 8.0 text: "Verify 4 Rollbacks" }
                        reset_x3_btn := KitButtonGhost{ height: 28 draw_bg.border_radius: 8.0 text: "Reset X3" }
                    }

                    View{
                        width: Fill height: Fit flow: Right spacing: 14
                        clip_x: false clip_y: false

                        RoundedView{
                            width: 575 height: Fit flow: Down padding: 12 spacing: 8
                            clip_x: false clip_y: false
                            draw_bg +: {
                                color_dither: 0.0
                                color: mod.kit.palette.popover
                                border_color: mod.kit.palette.popover_stroke
                                border_size: 1.0
                                border_radius: 12.0
                            }
                            KitLabel{ width: Fill text: "K-062 EdgeEditor · Multi-Segment Waypoints, Zoom Parity & 1-Commit Undo" }
                            edge_exp := KitEdgeEditorExperiment{
                                width: Fill
                                height: 210.0
                            }
                            edge_status := KitLabelCaption{ width: Fill text: "EdgeEditor: pending" }
                        }

                        RoundedView{
                            width: Fill height: Fit flow: Down padding: 12 spacing: 8
                            clip_x: false clip_y: false
                            draw_bg +: {
                                color_dither: 0.0
                                color: mod.kit.palette.popover
                                border_color: mod.kit.palette.popover_stroke
                                border_size: 1.0
                                border_radius: 12.0
                            }
                            KitLabel{ width: Fill text: "K-063 TreeSelect · Ancestor Filter, Highlight vs Commit & Focus Restore" }
                            tree_filter_in := KitTextInput{
                                width: Fill
                                inner.empty_text: "Filter hierarchy (e.g. prod)..."
                                a11y_name: "TreeSelect hierarchy filter"
                            }
                            tree_rows_lbl := KitLabelCaption{ width: Fill text: "" }
                            tree_status := KitLabelCaption{ width: Fill text: "TreeSelect: pending" }
                        }
                    }

                    RoundedView{
                        width: Fill height: Fit flow: Down padding: 12 spacing: 8
                        clip_x: false clip_y: false
                        draw_bg +: {
                            color_dither: 0.0
                            color: mod.kit.palette.popover
                            border_color: mod.kit.palette.popover_stroke
                            border_size: 1.0
                            border_radius: 12.0
                        }
                        KitLabel{ width: Fill text: "K-064 Kanban · Unified Pointer/Keyboard MoveIntent & Lossless Failure Rollback" }
                        kanban_cols_lbl := KitLabelCaption{ width: Fill text: "" }
                        kanban_status := KitLabelCaption{ width: Fill text: "Kanban: pending" }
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
    edge_zoom_parity: bool,
    #[rust]
    edge_cancel_clean: bool,
    #[rust]
    tree_sel: Option<TreeSelectModel>,
    #[rust]
    tree_stale_guarded: bool,
    #[rust]
    kanban: Option<KanbanBoardModel>,
    #[rust]
    kanban_intent_parity: bool,
    #[rust]
    kanban_rollbacks_clean: bool,
}

impl App {
    fn init_x3(&mut self, cx: &mut Cx) {
        self.edge_zoom_parity = false;
        self.edge_cancel_clean = false;
        if let Some(mut ee) = self
            .ui
            .widget(cx, ids!(edge_exp))
            .borrow_mut::<KitEdgeEditorExperiment>()
        {
            *ee.editor_mut() = EdgeEditorModel::default();
            ee.set_zoom(cx, 1.0);
        }

        let mut ts = TreeSelectModel::sample_cloud_hierarchy();
        let ep1 = ts.begin_async_expand("ap-lazy");
        let ep2 = ts.begin_async_expand("ap-lazy");
        let stale_ignored = !ts.resolve_async_children(
            ep1,
            vec![TreeSelectNodeSpec {
                id: "ap/stale".to_owned(),
                parent_id: Some("ap-lazy".to_owned()),
                label: "stale".to_owned(),
                selectable: true,
                disabled: false,
                lazy_children: false,
            }],
        );
        let fresh_ok = ts.resolve_async_children(
            ep2,
            vec![TreeSelectNodeSpec {
                id: "ap/tokyo-prod".to_owned(),
                parent_id: Some("ap-lazy".to_owned()),
                label: "prod".to_owned(),
                selectable: true,
                disabled: false,
                lazy_children: false,
            }],
        );
        self.tree_stale_guarded = stale_ignored && fresh_ok;
        self.tree_sel = Some(ts);
        self.ui
            .kit_text_input(cx, ids!(tree_filter_in))
            .set_text(cx, "");

        self.kanban = Some(KanbanBoardModel::sample_board());
        self.kanban_intent_parity = false;
        self.kanban_rollbacks_clean = false;
        self.sync_ui(cx);
    }

    fn sync_ui(&self, cx: &mut Cx) {
        if let Some(mut ee) = self
            .ui
            .widget(cx, ids!(edge_exp))
            .borrow_mut::<KitEdgeEditorExperiment>()
        {
            let z = ee.zoom();
            let ed = ee.editor_mut();
            let bends = ed.edges().first().map_or(0, |e| e.bends.len());
            let b0 = ed
                .edges()
                .first()
                .and_then(|e| e.bends.first())
                .copied()
                .unwrap_or(EdgePoint::new(0.0, 0.0));
            let undo = ed.undo_depth();
            drop(ee);
            self.ui.label(cx, ids!(edge_status)).set_text(
                cx,
                &format!(
                    "EdgeEditor: zoom={z:.2} bends={bends} b0=({:.0},{:.0}) undo={undo} zoom_parity={} cancel_clean={}",
                    b0.x, b0.y, self.edge_zoom_parity, self.edge_cancel_clean
                ),
            );
        }

        if let Some(ref ts) = self.tree_sel {
            let rows = ts.visible_rows();
            let txt = rows
                .iter()
                .map(|r| {
                    let indent = "  ".repeat(r.depth);
                    let flag = if r.disabled {
                        " [disabled]"
                    } else if r.is_ancestor_only_match {
                        " [ancestor]"
                    } else {
                        ""
                    };
                    format!("{indent}{} ({}){flag}", r.label, r.id)
                })
                .collect::<Vec<_>>()
                .join("\n");
            self.ui.label(cx, ids!(tree_rows_lbl)).set_text(cx, &txt);
            self.ui.label(cx, ids!(tree_status)).set_text(
                cx,
                &format!(
                    "TreeSelect: open={} committed={:?} highlighted={:?} rows={} stale_guarded={}",
                    ts.is_open(),
                    ts.committed_id(),
                    ts.highlighted_id(),
                    rows.len(),
                    self.tree_stale_guarded
                ),
            );
        }

        if let Some(ref kb) = self.kanban {
            let summary = kb
                .columns()
                .iter()
                .map(|c| {
                    let cards = c
                        .cards
                        .iter()
                        .map(|k| format!("{}({})", k.id, k.title))
                        .collect::<Vec<_>>()
                        .join(", ");
                    format!("{} [{}]: [{}]", c.title, c.id, cards)
                })
                .collect::<Vec<_>>()
                .join("  ||  ");
            self.ui
                .label(cx, ids!(kanban_cols_lbl))
                .set_text(cx, &summary);
            self.ui.label(cx, ids!(kanban_status)).set_text(
                cx,
                &format!(
                    "Kanban: rev={} cols={} done_cards={} intent_parity={} rollbacks_clean={}",
                    kb.revision(),
                    kb.columns().len(),
                    kb.columns()
                        .iter()
                        .find(|c| c.id == "done")
                        .map_or(0, |c| c.cards.len()),
                    self.kanban_intent_parity,
                    self.kanban_rollbacks_clean
                ),
            );
        }
    }

    fn handle_actions(&mut self, cx: &mut Cx, actions: &Actions) {
        if self.ui.button(cx, ids!(toggle_theme)).clicked(actions) {
            let next = match base_theme(cx) {
                BaseTheme::Dark => BaseTheme::Light,
                _ => BaseTheme::Dark,
            };
            set_base_theme(cx, next);
            cx.request_style_reload();
            return;
        }
        if self.ui.button(cx, ids!(reset_x3_btn)).clicked(actions) {
            self.init_x3(cx);
            return;
        }
        if self.ui.button(cx, ids!(edge_drag100_btn)).clicked(actions) {
            if let Some(mut ee) = self
                .ui
                .widget(cx, ids!(edge_exp))
                .borrow_mut::<KitEdgeEditorExperiment>()
            {
                let ed = ee.editor_mut();
                let _ = ed.begin_drag_bend("e-ingest-norm", 0);
                for i in 1..=100 {
                    let _ = ed.update_drag_bend((i as f64 * 0.4, i as f64 * 0.2));
                }
                let _ = ed.commit_drag_bend();
                ee.redraw(cx);
            }
            self.sync_ui(cx);
            return;
        }
        if self.ui.button(cx, ids!(edge_cancel_btn)).clicked(actions) {
            if let Some(mut ee) = self
                .ui
                .widget(cx, ids!(edge_exp))
                .borrow_mut::<KitEdgeEditorExperiment>()
            {
                let ed = ee.editor_mut();
                let before = ed.edges().to_vec();
                let undo_before = ed.undo_depth();
                let _ = ed.begin_drag_bend("e-ingest-norm", 1);
                let _ = ed.update_drag_bend((88.0, -66.0));
                let cancelled = ed.cancel_drag();
                self.edge_cancel_clean =
                    cancelled && ed.edges() == before.as_slice() && ed.undo_depth() == undo_before;
                ee.redraw(cx);
            }
            self.sync_ui(cx);
            return;
        }
        if self.ui.button(cx, ids!(edge_zoom_btn)).clicked(actions) {
            if let Some(mut ee) = self
                .ui
                .widget(cx, ids!(edge_exp))
                .borrow_mut::<KitEdgeEditorExperiment>()
            {
                let pan = ee.pan();
                let mut all_ok = true;
                let ed = ee.editor_mut();
                let b0 = ed.edges()[0].bends[0];
                for z in [0.5, 1.0, 2.5] {
                    let sp = b0.to_screen(pan, z);
                    if ed.hit_test_screen("e-ingest-norm", sp, pan, z, 9.0, 6.0)
                        != Some(EdgeHitResult::BendHandle { bend_index: 0 })
                    {
                        all_ok = false;
                    }
                }
                self.edge_zoom_parity = all_ok;
                ee.set_zoom(cx, 1.25);
            }
            self.sync_ui(cx);
            return;
        }
        if self.ui.button(cx, ids!(edge_undo_btn)).clicked(actions) {
            if let Some(mut ee) = self
                .ui
                .widget(cx, ids!(edge_exp))
                .borrow_mut::<KitEdgeEditorExperiment>()
            {
                let _ = ee.editor_mut().undo();
                ee.redraw(cx);
            }
            self.sync_ui(cx);
            return;
        }
        if self.ui.button(cx, ids!(tree_open_btn)).clicked(actions) {
            if let Some(ref mut ts) = self.tree_sel {
                ts.open_popup("tree_open_btn");
            }
            self.sync_ui(cx);
            return;
        }
        if self.ui.button(cx, ids!(tree_dup_btn)).clicked(actions) {
            if let Some(ref mut ts) = self.tree_sel {
                ts.open_popup("tree_open_btn");
                ts.set_filter("prod");
                let _ = ts.set_highlighted("eu-central/prod");
            }
            self.ui
                .kit_text_input(cx, ids!(tree_filter_in))
                .set_text(cx, "prod");
            self.sync_ui(cx);
            return;
        }
        if self.ui.button(cx, ids!(tree_esc_btn)).clicked(actions) {
            if let Some(ref mut ts) = self.tree_sel {
                let _ = ts.cancel_and_restore();
            }
            self.ui
                .kit_text_input(cx, ids!(tree_filter_in))
                .set_text(cx, "");
            self.ui.button(cx, ids!(tree_open_btn)).set_key_focus(cx);
            self.sync_ui(cx);
            return;
        }
        if self
            .ui
            .button(cx, ids!(tree_commit_eu_btn))
            .clicked(actions)
        {
            if let Some(ref mut ts) = self.tree_sel {
                let _ = ts.set_highlighted("eu-central/prod");
                let _ = ts.commit_highlighted();
            }
            self.sync_ui(cx);
            return;
        }
        if self.ui.button(cx, ids!(kb_move_done_btn)).clicked(actions) {
            if let Some(ref mut kb) = self.kanban {
                let _ = kb.begin_pointer_drag("card-101");
                let p_intent = kb.finish_pointer_drop(Some(("done", None))).unwrap();
                let k_intent = kb
                    .build_keyboard_move_intent("card-101", "done", None)
                    .unwrap();
                self.kanban_intent_parity = p_intent == k_intent;
                let _ = kb.apply_move_intent(&k_intent, true);
            }
            self.sync_ui(cx);
            return;
        }
        if self.ui.button(cx, ids!(kb_failures_btn)).clicked(actions) {
            if let Some(ref mut kb) = self.kanban {
                let snap = kb.clone();
                // 1. Out-of-bounds:
                let _ = kb.begin_pointer_drag("card-102");
                let r1 = kb.finish_pointer_drop(None).is_err() && kb.columns() == snap.columns();
                // 2. Host reject:
                let i2 = kb
                    .build_keyboard_move_intent("card-102", "doing", Some("card-201"))
                    .unwrap();
                let r2 =
                    kb.apply_move_intent(&i2, false).is_err() && kb.columns() == snap.columns();
                // 3. Revision/sort change mid-drag:
                let _ = kb.begin_pointer_drag("card-102");
                kb.sort_column_by_id("todo");
                let i3 = kb.finish_pointer_drop(Some(("doing", None))).unwrap();
                let r3 = matches!(
                    kb.apply_move_intent(&i3, true),
                    Err(KanbanMoveReject::RevisionChanged { .. })
                );
                // 4. Missing target column:
                let i4 = KanbanMoveIntent {
                    card_id: "card-102".to_owned(),
                    from_col_id: "todo".to_owned(),
                    to_col_id: "deleted-col-xyz".to_owned(),
                    before_card_id: None,
                    expected_revision: kb.revision(),
                };
                let before_c0 = kb.columns()[0].cards.clone();
                let r4 =
                    kb.apply_move_intent(&i4, true).is_err() && kb.columns()[0].cards == before_c0;
                self.kanban_rollbacks_clean = r1 && r2 && r3 && r4;
            }
            self.sync_ui(cx);
            return;
        }
        if let Some(q) = self
            .ui
            .kit_text_input(cx, ids!(tree_filter_in))
            .changed(actions)
        {
            if let Some(ref mut ts) = self.tree_sel {
                ts.set_filter(q);
            }
            self.sync_ui(cx);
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
        if !self.seeded {
            self.seeded = true;
            self.init_x3(cx);
        }
        let actions = cx.capture_actions(|cx| {
            self.ui.handle_event(cx, event, &mut Scope::empty());
        });
        if !actions.is_empty() {
            self.handle_actions(cx, &actions);
        }
    }
}
