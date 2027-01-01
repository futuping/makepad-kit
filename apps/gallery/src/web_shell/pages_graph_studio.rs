//! End-to-end v0.4 `Graph Studio` Block (`blocks/graph-studio`,
//! `features = ["forms", "feedback", "workbench", "graph", "inspector", "rich-text"]`)
//! composing `KitNodeGraph`, `KitMiniMap`, `KitGraphControls`, searchable node list (`KitSearchInput`),
//! `KitInlineRename`, `KitInspectorPanel` (`KitPropertyGrid`), `KitMarkdownView`, operation log,
//! and a reversible host-owned undo/redo stack with live canonical serialization parity proof.
use makepad_kit::makepad_widgets::*;
#[cfg(all(
    feature = "forms",
    feature = "feedback",
    feature = "workbench",
    feature = "graph",
    feature = "inspector",
    feature = "rich-text"
))]
use makepad_kit::prelude::*;

#[cfg(all(
    feature = "forms",
    feature = "feedback",
    feature = "workbench",
    feature = "graph",
    feature = "inspector",
    feature = "rich-text"
))]
script_mod! {
    use mod.prelude.widgets.*
    use mod.widgets.*
    use mod.kit.*
    use mod.web.*
    use mod.web_ui.*
    let wp = mod.web_palette

    mod.web_pages = mod.web_pages || {}

    mod.web_pages.GraphStudioPage = FlowView{
        width: Fill height: Fit flow: Down spacing: 20

        ShowcaseFigure{
            // Block Chrome Header Bar
            FlowView{
                width: Fill height: 44 flow: Right align: Align{ y: 0.5 }
                padding: Inset{ left: 16 right: 14 top: 0 bottom: 0 } spacing: 8
                KitIcon{ draw_icon.svg: mod.kit.icons.settings }
                H3{ text: "graph-studio-01" }
                KitBadge{ text: "v0.4 Experimental" }
                gs_undo_badge := KitBadgeSecondary{ text: "Undo: 0" }
                gs_parity_badge := KitBadgeOutline{ text: "Roundtrip: MATCH" }
                View{ width: Fill height: 1 }
                gs_rev_pill := KitLabelCaption{ text: "Rev: 1 · Nodes: 6 · Edges: 5" }
            }

            // Live Interactive Graph Studio Surface
            RoundedView{
                width: Fill height: Fit flow: Down
                clip_x: false clip_y: false
                padding: Inset{ top: 18 bottom: 18 left: 18 right: 18 } spacing: 12
                draw_bg +: {
                    color_dither: 0.0
                    color: wp.surface
                    border_color: wp.border
                    border_size: 1.0
                    border_radius: 16.0
                }

                // Top Studio Command Bar
                FlowView{
                    width: Fill height: Fit flow: Right{ wrap: true } align: Align{ y: 0.5 } spacing: 8
                    gs_controls := KitGraphControls{
                        listen_shortcuts: false
                        a11y_name: "Graph Studio viewport controls"
                    }
                    gs_additive_sw := KitSwitchSm{
                        text: "Multi-Select"
                        checked: false
                    }
                    gs_connect_btn := KitButtonOutline{
                        height: 28 draw_bg.border_radius: 8.0 text: "Connect metrics->scale"
                    }
                    gs_cycle_btn := KitButtonOutline{
                        height: 28 draw_bg.border_radius: 8.0 text: "Try Cycle (Reject)"
                    }
                    gs_undo_btn := KitButtonOutline{
                        height: 28 draw_bg.border_radius: 8.0 text: "Undo"
                    }
                    gs_redo_btn := KitButtonOutline{
                        height: 28 draw_bg.border_radius: 8.0 text: "Redo"
                    }
                    gs_reset_btn := KitButtonGhost{
                        height: 28 draw_bg.border_radius: 8.0 text: "Reset Studio"
                    }
                }

                // Upper Workspace: Left Searchable Node List + Center NodeGraph + Side MiniMap
                FlowView{
                    width: Fill height: 328 flow: Right spacing: 12

                    FlowView{
                        width: 196 height: Fill flow: Down spacing: 6
                        gs_search := KitSearchInput{
                            width: Fill
                            a11y_name: "Search studio nodes"
                            empty_text: "Search nodes (Normalize)..."
                        }
                        gs_node_0 := KitButtonOutline{
                            width: Fill height: 28 draw_bg.border_radius: 8.0 text: "Node 0"
                        }
                        gs_node_1 := KitButtonOutline{
                            width: Fill height: 28 draw_bg.border_radius: 8.0 text: "Node 1"
                        }
                        gs_node_2 := KitButtonOutline{
                            width: Fill height: 28 draw_bg.border_radius: 8.0 text: "Node 2"
                        }
                        gs_node_3 := KitButtonOutline{
                            width: Fill height: 28 draw_bg.border_radius: 8.0 text: "Node 3"
                        }
                        gs_node_4 := KitButtonOutline{
                            width: Fill height: 28 draw_bg.border_radius: 8.0 text: "Node 4"
                        }
                        gs_node_5 := KitButtonOutline{
                            width: Fill height: 28 draw_bg.border_radius: 8.0 text: "Node 5"
                        }
                        gs_minimap := KitMiniMap{
                            width: Fill
                            height: 82
                            a11y_name: "Graph Studio overview minimap"
                        }
                    }

                    gs_graph := KitNodeGraph{
                        width: Fill
                        height: Fill
                        wheel_pan_only_when_focused: true
                        a11y_name: "Graph Studio main DAG canvas"
                    }
                }

                // Active Selection InlineRename Row
                FlowView{
                    width: Fill height: Fit flow: Right align: Align{ y: 0.5 } spacing: 10
                    KitLabelMuted{ text: "Selected Title:" }
                    gs_rename := KitInlineRename{
                        width: 320
                        target_id: "n-norm"
                        text: "Feature Normalize"
                        a11y_name: "Rename selected graph node"
                    }
                    gs_rename_trigger_btn := KitButtonOutline{
                        height: 28 draw_bg.border_radius: 8.0 text: "Rename Selected"
                    }
                }

                // Lower Workspace: Left InspectorPanel (PropertyGrid) + Right MarkdownView
                FlowView{
                    width: Fill height: Fit flow: Right align: Align{ y: 0.0 } spacing: 12
                    gs_inspector := KitInspectorPanel{
                        width: 324
                        a11y_name: "Selected node property inspector"
                    }
                    gs_markdown := KitMarkdownView{
                        width: Fill
                        a11y_name: "Selected operator documentation"
                    }
                }

                gs_log_status := KitLabelCaption{
                    width: Fill
                    text: "blocks/graph-studio · Ready · Undo: 0 · Redo: 0 · Parity: true"
                }
            }
        }

        H2{ text: "Host-Owned DAG, Hyperedges, Cycle Guard & Step-by-Step Undo Parity" }
        BodyCopy{
            text: "`Graph Studio` unites all eight v0.4 components (`KitCanvasViewport`, `KitNodeGraph`, `KitMiniMap`, `KitGraphControls`, `KitInlineRename`, `KitPropertyGrid`, `KitInspectorPanel`, and `KitMarkdownView`) with `KitSearchInput` over a deterministic host-owned `GraphStudioWorkspace`. Duplicate-named nodes (`n-norm` and `n-norm-b`, both titled `Feature Normalize`), long operator titles, multi-branch hyperedge fanout (`he-events-fanout`, saving 0 synthetic business nodes), and `CycleDetected` rejection (`n-sink.feedback -> n-norm.in_rows`, 0 history entries) roundtrip byte-for-byte back to the initial serialized snapshot across step-by-step undo."
        }
    }
}

#[cfg(not(all(
    feature = "forms",
    feature = "feedback",
    feature = "workbench",
    feature = "graph",
    feature = "inspector",
    feature = "rich-text"
)))]
script_mod! {
    use mod.prelude.widgets.*
    use mod.widgets.*
    mod.web_pages = mod.web_pages || {}
    mod.web_pages.GraphStudioPage = View{ visible: false }
}

#[cfg(all(
    feature = "forms",
    feature = "feedback",
    feature = "workbench",
    feature = "graph",
    feature = "inspector",
    feature = "rich-text"
))]
#[derive(Default)]
pub struct GraphStudioBlockState {
    ws: GraphStudioWorkspace,
    initial_serialized: String,
    visible_row_ids: Vec<String>,
    additive_select: bool,
    applying_programmatic: bool,
}

#[cfg(all(
    feature = "forms",
    feature = "feedback",
    feature = "workbench",
    feature = "graph",
    feature = "inspector",
    feature = "rich-text"
))]
fn truncate_halfwidth(text: &str, max_units: usize) -> String {
    let mut used = 0usize;
    let mut out = String::new();
    for ch in text.chars() {
        let w = if ch as u32 > 0x7f { 2 } else { 1 };
        if used + w > max_units {
            out.push('…');
            return out;
        }
        used += w;
        out.push(ch);
    }
    out
}

#[cfg(all(
    feature = "forms",
    feature = "feedback",
    feature = "workbench",
    feature = "graph",
    feature = "inspector",
    feature = "rich-text"
))]
impl GraphStudioBlockState {
    pub fn init(&mut self, cx: &mut Cx, ui: &WidgetRef) {
        self.ws = GraphStudioWorkspace::new_c4_seed();
        self.initial_serialized = self.ws.canonical_serialize();
        self.additive_select = false;
        self.applying_programmatic = true;
        ui.kit_switch(cx, ids!(gs_additive_sw))
            .set_checked(cx, false);
        ui.kit_search_input(cx, ids!(gs_search)).set_text(cx, "");
        ui.kit_inspector_panel(cx, ids!(gs_inspector))
            .set_descriptors(cx, self.ws.descriptors().to_vec());
        let ng = ui.kit_node_graph(cx, ids!(gs_graph));
        ng.set_additive_mode(false);
        let _ = ng.set_document(cx, self.ws.document().clone());
        ng.set_default_camera(CanvasCameraState::new(224.0, 152.0, 0.66));
        ng.set_camera(cx, CanvasCameraState::new(224.0, 152.0, 0.66));
        self.applying_programmatic = false;
        self.sync_all(cx, ui, true);
    }

    fn node_btn_ids() -> [&'static [LiveId]; 6] {
        [
            ids!(gs_node_0),
            ids!(gs_node_1),
            ids!(gs_node_2),
            ids!(gs_node_3),
            ids!(gs_node_4),
            ids!(gs_node_5),
        ]
    }

    fn sync_all(&mut self, cx: &mut Cx, ui: &WidgetRef, sync_graph_doc: bool) {
        self.applying_programmatic = true;
        let ng = ui.kit_node_graph(cx, ids!(gs_graph));
        if sync_graph_doc {
            let _ = ng.set_document(cx, self.ws.document().clone());
        }
        ng.set_selected_nodes(cx, self.ws.selected_ids().iter().cloned());
        ui.kit_graph_controls(cx, ids!(gs_controls))
            .sync_from_node_graph(cx, &ng);
        ui.kit_mini_map(cx, ids!(gs_minimap))
            .sync_from_node_graph(cx, &ng);

        // Searchable node list buttons:
        let rows = self.ws.filtered_node_rows();
        self.visible_row_ids.clear();
        let btns = Self::node_btn_ids();
        for (slot_idx, btn_id) in btns.iter().enumerate() {
            let btn = ui.button(cx, btn_id);
            if let Some(row) = rows.get(slot_idx) {
                self.visible_row_ids.push(row.node_id.clone());
                let mark = if row.selected { "● " } else { "" };
                let short_title = truncate_halfwidth(&row.title, 15);
                btn.set_visible(cx, true);
                btn.set_text(cx, &format!("{mark}[{}] {short_title}", row.badge));
            } else {
                btn.set_visible(cx, false);
            }
        }

        // Primary selected node -> `KitInlineRename`:
        let rename = ui.kit_inline_rename(cx, ids!(gs_rename));
        if let Some(primary) = self.ws.primary_selected_node() {
            rename.set_disabled(cx, false);
            rename.bind_target(
                cx,
                primary.id.clone(),
                primary.title.clone(),
                self.ws.document().revision,
            );
            ui.button(cx, ids!(gs_rename_trigger_btn))
                .set_disabled(cx, false);
        } else {
            let _ = rename.notify_target_deleted(cx, &rename.committed_name());
            rename.bind_target(cx, "", "(Select a node to rename)", 1);
            rename.set_disabled(cx, true);
            ui.button(cx, ids!(gs_rename_trigger_btn))
                .set_disabled(cx, true);
        }

        // Selected property snapshots -> `KitInspectorPanel`:
        ui.kit_inspector_panel(cx, ids!(gs_inspector))
            .force_set_targets(cx, self.ws.selected_property_snapshots());

        // Contextual Markdown -> `KitMarkdownView`:
        ui.kit_markdown_view(cx, ids!(gs_markdown))
            .set_markdown(cx, &self.ws.markdown_for_selection());

        // Undo / Redo & Roundtrip Parity Badges:
        let undo_d = self.ws.undo_depth();
        let redo_d = self.ws.redo_depth();
        let parity = self.ws.canonical_serialize() == self.initial_serialized;
        ui.button(cx, ids!(gs_undo_btn))
            .set_disabled(cx, undo_d == 0);
        ui.button(cx, ids!(gs_redo_btn))
            .set_disabled(cx, redo_d == 0);
        ui.kit_badge(cx, ids!(gs_undo_badge))
            .set_text(cx, &format!("Undo: {undo_d}"));
        ui.kit_badge(cx, ids!(gs_parity_badge)).set_text(
            cx,
            if parity {
                "Roundtrip: MATCH"
            } else {
                "Roundtrip: DIRTY"
            },
        );
        ui.label(cx, ids!(gs_rev_pill)).set_text(
            cx,
            &format!(
                "Rev: {} · Nodes: {} · Edges: {}",
                self.ws.document().revision,
                self.ws.document().nodes.len(),
                self.ws.document().edges.len()
            ),
        );
        ui.label(cx, ids!(gs_log_status)).set_text(
            cx,
            &format!(
                "blocks/graph-studio · {} · Sel: {:?} · Undo: {undo_d} · Redo: {redo_d} · Parity: {parity}",
                self.ws.last_log(),
                self.ws.selected_ids()
            ),
        );
        self.applying_programmatic = false;
    }

    pub fn handle_key_event(
        &mut self,
        cx: &mut Cx,
        ui: &WidgetRef,
        event: &Event,
    ) -> Option<String> {
        if let Event::KeyDown(ke) = event {
            if !ke.is_repeat
                && ke.key_code == KeyCode::KeyZ
                && (ke.modifiers.logo || ke.modifiers.control)
                && !ui.kit_inline_rename(cx, ids!(gs_rename)).is_editing()
                && !ui.kit_search_input(cx, ids!(gs_search)).focused(cx)
            {
                let res = if ke.modifiers.shift {
                    self.ws.redo()
                } else {
                    self.ws.undo()
                };
                if let Some(msg) = res {
                    self.sync_all(cx, ui, true);
                    return Some(msg);
                }
            }
        }
        None
    }

    pub fn handle_actions(
        &mut self,
        cx: &mut Cx,
        ui: &WidgetRef,
        actions: &Actions,
    ) -> Option<String> {
        if self.applying_programmatic {
            return None;
        }

        let ng = ui.kit_node_graph(cx, ids!(gs_graph));
        let ctrls = ui.kit_graph_controls(cx, ids!(gs_controls));
        let mm = ui.kit_mini_map(cx, ids!(gs_minimap));

        if ctrls.sync_node_graph_actions(cx, actions, &ng).is_some() {
            mm.sync_viewport_only_from_node_graph(cx, &ng);
            return Some("Graph Studio viewport updated".to_owned());
        }
        if mm.sync_node_graph_actions(cx, actions, &ng) {
            ctrls.sync_from_node_graph(cx, &ng);
            return Some("Graph Studio minimap navigated".to_owned());
        }

        if let Some(checked) = ui.kit_switch(cx, ids!(gs_additive_sw)).changed(actions) {
            self.additive_select = checked;
            ng.set_additive_mode(checked);
            return Some(format!("Graph Studio multi-select: {checked}"));
        }

        let srch = ui.kit_search_input(cx, ids!(gs_search));
        if let Some(q) = srch
            .draft_changed(actions)
            .or_else(|| srch.queried(actions).map(|(_, q)| q))
        {
            self.ws.set_search_query(q);
            self.sync_all(cx, ui, false);
            return Some("Filtered Graph Studio node list".to_owned());
        }
        if srch.cleared(actions).is_some() {
            self.ws.set_search_query("");
            self.sync_all(cx, ui, false);
            return Some("Cleared Graph Studio node search".to_owned());
        }

        for (slot_idx, btn_id) in Self::node_btn_ids().iter().enumerate() {
            if ui.button(cx, btn_id).clicked(actions) {
                if let Some(nid) = self.visible_row_ids.get(slot_idx).cloned() {
                    self.ws.toggle_select_node(&nid, self.additive_select);
                    if let Some(n) = self.ws.document().node(&nid) {
                        ng.center_on_world(cx, n.rect().center());
                    }
                    self.sync_all(cx, ui, false);
                    return Some(format!("Selected node `{nid}`"));
                }
            }
        }

        if ui.button(cx, ids!(gs_connect_btn)).clicked(actions) {
            match self.ws.apply_connect(
                GraphEndpoint::new("n-source", "metrics"),
                GraphEndpoint::new("n-norm", "in_scale"),
                None,
            ) {
                Ok(eid) => {
                    self.sync_all(cx, ui, true);
                    return Some(format!("Connected `{eid}`"));
                }
                Err(reason) => {
                    ui.label(cx, ids!(gs_log_status)).set_text(
                        cx,
                        &format!(
                            "blocks/graph-studio · Connect rejected: {reason:?} · Undo: {}",
                            self.ws.undo_depth()
                        ),
                    );
                    return Some(format!("Connect rejected: {reason:?}"));
                }
            }
        }

        if ui.button(cx, ids!(gs_cycle_btn)).clicked(actions) {
            let res = self.ws.apply_connect(
                GraphEndpoint::new("n-sink", "feedback"),
                GraphEndpoint::new("n-norm", "in_rows"),
                None,
            );
            ui.label(cx, ids!(gs_log_status)).set_text(
                cx,
                &format!(
                    "blocks/graph-studio · Cycle check: {res:?} (0 history written) · Undo: {}",
                    self.ws.undo_depth()
                ),
            );
            return Some(format!("Cycle rejected ({res:?}, 0 history)"));
        }

        if ui.button(cx, ids!(gs_undo_btn)).clicked(actions) {
            if let Some(msg) = self.ws.undo() {
                self.sync_all(cx, ui, true);
                return Some(msg);
            }
        }
        if ui.button(cx, ids!(gs_redo_btn)).clicked(actions) {
            if let Some(msg) = self.ws.redo() {
                self.sync_all(cx, ui, true);
                return Some(msg);
            }
        }
        if ui.button(cx, ids!(gs_reset_btn)).clicked(actions) {
            self.init(cx, ui);
            return Some("Reset Graph Studio to initial seed DAG".to_owned());
        }

        // Canvas interactions (`SelectionChanged`, `MoveCommitRequested`, `ConnectCommitRequested`, `ConnectRejected`):
        if let Some(sel) = ng.selection_changed(actions) {
            self.ws.set_selection(sel);
            self.sync_all(cx, ui, false);
            return Some("Updated Graph Studio selection".to_owned());
        }
        if let Some(commit) = ng.move_commit_requested(actions) {
            if self.ws.apply_move_commit(&commit).is_ok() {
                let _ = ng.accept_move(cx, commit.tx_id, self.ws.document().clone());
                self.sync_all(cx, ui, false);
                return Some("Committed multi-node drag".to_owned());
            }
        }
        if let Some(commit) = ng.connect_commit_requested(actions) {
            if let Ok(eid) = self.ws.apply_connect_commit(&commit) {
                self.sync_all(cx, ui, true);
                return Some(format!("Connected `{eid}`"));
            }
        }
        if let Some((_, _, reason)) = ng.connect_rejected(actions) {
            ui.label(cx, ids!(gs_log_status)).set_text(
                cx,
                &format!(
                    "blocks/graph-studio · Connection rejected: {reason:?} (0 history) · Undo: {}",
                    self.ws.undo_depth()
                ),
            );
            return Some(format!("Connection rejected: {reason:?}"));
        }

        // InlineRename:
        let rename = ui.kit_inline_rename(cx, ids!(gs_rename));
        if ui.button(cx, ids!(gs_rename_trigger_btn)).clicked(actions) {
            let _ = rename.start_edit(cx);
            return Some("Started Graph Studio node rename".to_owned());
        }
        if let Some(ticket) = rename.commit_requested(actions) {
            match self
                .ws
                .apply_rename(&ticket.target_id, &ticket.proposed_name)
            {
                Ok(new_rev) => {
                    let _ = rename.accept_commit(cx, &ticket, &ticket.proposed_name, new_rev);
                    self.sync_all(cx, ui, true);
                    return Some(format!("Renamed `{}`", ticket.target_id));
                }
                Err(msg) => {
                    let _ = rename.reject_commit(cx, &ticket, msg);
                    return Some(format!("Rename rejected: {msg}"));
                }
            }
        }

        // InspectorPanel batch property edits:
        let insp = ui.kit_inspector_panel(cx, ids!(gs_inspector));
        if let Some(ticket) = insp.validation_requested(actions) {
            for patch in &ticket.patches {
                let _ = self.ws.apply_property_patch(patch);
            }
            let updated_snaps = self.ws.selected_property_snapshots();
            let _ = insp.complete_validation(cx, &ticket, Ok(updated_snaps));
            self.sync_all(cx, ui, true);
            return Some("Committed batch property edit".to_owned());
        }

        // MarkdownView link/copy intents:
        let md = ui.kit_markdown_view(cx, ids!(gs_markdown));
        if let Some((_, url, _)) = md.link_activated(actions) {
            ui.label(cx, ids!(gs_log_status)).set_text(
                cx,
                &format!("blocks/graph-studio · Host handled Markdown link `{url}`"),
            );
            return Some(format!("Markdown link intent `{url}`"));
        }
        if let Some((_, lang, code)) = md.code_copied(actions) {
            return Some(format!("Copied {lang} snippet ({} bytes)", code.len()));
        }

        None
    }
}
