//! End-to-end v0.3 `Data Workbench` Block (`blocks/data-workbench`,
//! `features = ["forms", "overlays", "feedback", "workbench", "data", "dock"]`)
//! composing `KitTreeView`, duplicate-named `KitTabs`, a `10,000 × 12` editable `KitDataGrid`,
//! unified `CommandId` execution across `KitToolbar` / `KitContextMenu` / `KitCommandPalette` /
//! keyboard shortcuts, `KitShortcutRecorder` conflict recovery, `10,000`-item virtualized
//! `KitComboBox`, `10,000`-row `KitVirtualList`, and `KitDockLayout` degraded plugin recovery.
use makepad_kit::makepad_widgets::*;
#[cfg(all(
    feature = "forms",
    feature = "overlays",
    feature = "feedback",
    feature = "workbench",
    feature = "data",
    feature = "dock"
))]
use makepad_kit::prelude::*;
#[cfg(all(
    feature = "forms",
    feature = "overlays",
    feature = "feedback",
    feature = "workbench",
    feature = "data",
    feature = "dock"
))]
use std::collections::BTreeMap;

#[cfg(all(
    feature = "forms",
    feature = "overlays",
    feature = "feedback",
    feature = "workbench",
    feature = "data",
    feature = "dock"
))]
script_mod! {
    use mod.prelude.widgets.*
    use mod.widgets.*
    use mod.kit.*
    use mod.web.*
    use mod.web_ui.*
    let wp = mod.web_palette

    mod.web_pages = mod.web_pages || {}

    mod.web_pages.DataWorkbenchPage = FlowView{
        width: Fill height: Fit flow: Down spacing: 20

        ShowcaseFigure{
            // Block Chrome Header Bar
            FlowView{
                width: Fill height: 44 flow: Right align: Align{ y: 0.5 }
                padding: Inset{ left: 16 right: 14 top: 0 bottom: 0 } spacing: 8
                KitIcon{ draw_icon.svg: mod.kit.icons.settings }
                H3{ text: "data-workbench-01" }
                KitBadge{ text: "10k × 12 Grid" }
                KitBadgeSecondary{ text: "10k Virtual Combo" }
                View{ width: Fill height: 1 }
                dw_export_badge := KitBadgeOutline{ text: "Exports: 0" }
                dw_active_pill := KitLabelCaption{ text: "Tab: leaf_east · Row: R42" }
            }

            // Live Interactive Data Workbench Surface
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

                // Breadcrumb + Unified Command Toolbar
                dw_breadcrumb := KitBreadcrumb{ width: Fill }
                dw_toolbar := KitToolbar{
                    width: Fill
                    window_id: "portal-win"
                    target_id: "leaf_east:R42"
                }

                // 10,000-Item Virtualized ComboBox + Unified Command Controls
                FlowView{
                    width: Fill height: Fit flow: Right{ wrap: true } align: Align{ y: 0.5 } spacing: 8
                    dw_shard_combo := KitComboBox{
                        width: 248
                        a11y_name: "Jump to row in 10k grid"
                        placeholder: "Jump to row (10,000 virtualized)..."
                    }
                    dw_lock_export_sw := KitSwitchSm{
                        text: "Disable Export Cmd"
                        checked: false
                    }
                    dw_open_palette_btn := KitButtonOutline{
                        height: 28 draw_bg.border_radius: 8.0 text: "Palette"
                    }
                    dw_fire_hotkey_btn := KitButtonOutline{
                        height: 28 draw_bg.border_radius: 8.0 text: "Fire Cmd+E"
                    }
                    dw_open_ctx_btn := KitButtonOutline{
                        height: 28 draw_bg.border_radius: 8.0 text: "Context Menu"
                    }
                }

                // Left TreeView + Center Duplicate-Title Tabs & 10,000 × 12 DataGrid
                FlowView{
                    width: Fill height: Fit flow: Right align: Align{ y: 0.0 } spacing: 12
                    dw_tree := KitTreeView{
                        width: 172
                        height: 294
                    }

                    FlowView{
                        width: Fill height: Fit flow: Down spacing: 8
                        dw_tabs := KitTabs{
                            width: Fill
                            empty_action_text: "Reopen query.sql"
                        }
                        dw_empty_tabs := KitEmptyState{
                            visible: false
                            kind_code: 0
                            title: "All SQL tabs closed"
                            description: "Select `query.sql` from `us-east` or `eu-central` in the left schema tree."
                            action_text: "Reopen us-east/query.sql"
                        }
                        dw_grid_ctx := KitContextMenu{
                            width: Fill
                            target_id: "leaf_east:R42"
                            dw_grid := KitDataGrid{
                                width: Fill
                                height: 224
                            }
                        }
                        FlowView{
                            width: Fill height: Fit flow: Right align: Align{ y: 0.5 } spacing: 8
                            dw_widen_col_btn := KitButtonOutline{
                                height: 26 draw_bg.border_radius: 7.0 text: "Resize C2 +24px"
                            }
                            dw_open_both_dup_btn := KitButtonOutline{
                                height: 26 draw_bg.border_radius: 7.0 text: "Open 2nd query.sql"
                            }
                        }
                        FlowView{
                            width: Fill height: Fit flow: Right align: Align{ x: 1.0 y: 0.5 }
                            dw_pager := KitPagination{
                                page: 1
                                page_size: 25
                                total_items: 10000
                            }
                        }
                    }
                }

                KitDivider{}

                // v0.3 General Detail Fields (swapped to InspectorPanel in v0.4) + ShortcutRecorder Conflict Gate
                FlowView{
                    width: Fill height: Fit flow: Right align: Align{ y: 0.0 } spacing: 14
                    FlowView{
                        width: Fill height: Fit flow: Down spacing: 6
                        dw_detail_field := KitField{
                            width: Fill
                            label: "Selected Cell Value (C3 · Regional Note)"
                            placeholder: "Edit selected row C3..."
                            description: "Follows stable `(TabId, RowId)` across duplicate tab names & theme switches."
                        }
                    }
                    FlowView{
                        width: Fill height: Fit flow: Down spacing: 6
                        dw_recorder := KitShortcutRecorder{
                            width: Fill
                            label: "Export Row Shortcut"
                        }
                        FlowView{
                            width: Fill height: Fit flow: Right align: Align{ y: 0.5 } spacing: 6
                            dw_sim_conflict_cancel_btn := KitButtonOutline{
                                height: 26 draw_bg.border_radius: 7.0 text: "Record Conflict + Cancel"
                            }
                            KitLabelCaption{
                                width: Fill
                                text: "Conflict cancel preserves original ⌘E."
                            }
                        }
                    }
                }

                KitDivider{}

                // Bottom DockLayout Persistence & Missing-Plugin Recovery + 10,000-Row VirtualList Audit Stream
                dw_dock := KitDockLayout{
                    width: Fill
                    height: 214.0
                    window_id: "portal-win"
                    panel_1_id: "editor"
                    panel_1: FlowView{
                        width: Fill height: Fill flow: Down spacing: 6
                        KitLabel{ width: Fill text: "Core SQL Workspace (`editor`)" }
                        dw_dock_sql_input := KitTextInput{
                            width: Fill
                            a11y_name: "Workbench primary SQL buffer"
                            text: "SELECT row_id, rank, note FROM regional_shard WHERE active = true;"
                        }
                        KitLabelCaption{
                            width: Fill
                            text: "Remains visible when `profiler_plugin` is uninstalled on reopen."
                        }
                    }
                    panel_2_id: "audit"
                    panel_2: FlowView{
                        width: Fill height: Fill flow: Down
                        dw_vlist := KitVirtualList{
                            width: Fill
                            height: Fill
                        }
                    }
                }

                FlowView{
                    width: Fill height: Fit flow: Right{ wrap: true } align: Align{ y: 0.5 } spacing: 8
                    dw_dock_save_btn := KitButtonOutline{
                        height: 26 draw_bg.border_radius: 7.0 text: "Save Layout"
                    }
                    dw_dock_reopen_btn := KitButtonOutline{
                        height: 26 draw_bg.border_radius: 7.0 text: "Close & Reopen"
                    }
                    dw_dock_rm_plugin_btn := KitButtonOutline{
                        height: 26 draw_bg.border_radius: 7.0 text: "Delete Plugin & Recover"
                    }
                    dw_dock_reset_btn := KitButtonOutline{
                        height: 26 draw_bg.border_radius: 7.0 text: "Reset Workspace Default"
                    }
                }

                dw_cmd_diag := KitLabelCaption{
                    width: Fill
                    text: "Unified Cmd (cmd.export_row) · Count: 0 · LastVia: none · Target: leaf_east:R42 · Window: portal-win"
                }
                dw_pool_diag := KitLabelCaption{
                    width: Fill
                    text: "10k Pool · GridMounted: 8 · AuditMounted: 6 · ComboMounted: 0 · ColC2: 116px · DockPrimary: true"
                }
            }
        }

        H2{ text: "Unified Command Bus & 10,000-Row Virtualization Contract" }
        BodyCopy{
            text: "`Data Workbench` verifies all v0.3 integration invariants in one live surface: selecting duplicate `query.sql` leaves opens distinct `TabId` buffers (`leaf_east` vs `leaf_eu`); `KitToolbar`, `KitContextMenu`, `KitCommandPalette`, and `⌘E` all emit the exact same `CommandInvoke { command_id, target_id, window_id }` and halt when disabled; `KitShortcutRecorder` conflict cancellation preserves `⌘E`; `KitDockLayout` preserves the core `editor` workspace when `profiler_plugin` is removed; and `KitDataGrid` (`10k × 12`), `KitVirtualList` (`10k`), and `KitComboBox` (`10k`) each mount fewer than 20 rows."
        }

        dw_toaster := KitToast{
            max_visible: 3
        }
    }

    mod.web_pages.DataWorkbenchModals = View{
        width: 0 height: 0
        clip_x: false clip_y: false

        dw_cmd_palette := KitCommandPalette{}
    }
}

#[cfg(not(all(
    feature = "forms",
    feature = "overlays",
    feature = "feedback",
    feature = "workbench",
    feature = "data",
    feature = "dock"
)))]
script_mod! {
    use mod.prelude.widgets.*
    use mod.widgets.*

    mod.web_pages = mod.web_pages || {}
    mod.web_pages.DataWorkbenchPage = View{ visible: false }
    mod.web_pages.DataWorkbenchModals = View{ visible: false }
}

#[cfg(all(
    feature = "forms",
    feature = "overlays",
    feature = "feedback",
    feature = "workbench",
    feature = "data",
    feature = "dock"
))]
#[derive(Clone, Debug)]
struct TabBufferState {
    selected_row: String,
    selected_col: String,
    col_c2_width: f64,
    edits_c3: BTreeMap<String, String>,
}

#[cfg(all(
    feature = "forms",
    feature = "overlays",
    feature = "feedback",
    feature = "workbench",
    feature = "data",
    feature = "dock"
))]
impl TabBufferState {
    fn new(default_row: &str) -> Self {
        Self {
            selected_row: default_row.to_owned(),
            selected_col: "C3".to_owned(),
            col_c2_width: 116.0,
            edits_c3: BTreeMap::new(),
        }
    }
}

#[cfg(all(
    feature = "forms",
    feature = "overlays",
    feature = "feedback",
    feature = "workbench",
    feature = "data",
    feature = "dock"
))]
pub struct DataWorkbenchBlockState {
    open_tabs: Vec<String>,
    active_tab: Option<String>,
    buffers: BTreeMap<String, TabBufferState>,
    export_enabled: bool,
    export_count: usize,
    last_via: String,
    last_target: String,
    last_window: String,
    saved_dock_json: String,
    plugin_installed: bool,
    applying_programmatic: bool,
    toast_seq: usize,
    last_pool_tuple: Option<(usize, usize, usize, i64, bool)>,
}

#[cfg(all(
    feature = "forms",
    feature = "overlays",
    feature = "feedback",
    feature = "workbench",
    feature = "data",
    feature = "dock"
))]
impl Default for DataWorkbenchBlockState {
    fn default() -> Self {
        let mut buffers = BTreeMap::new();
        buffers.insert("leaf_east".to_owned(), TabBufferState::new("R42"));
        buffers.insert("leaf_eu".to_owned(), TabBufferState::new("R7"));
        buffers.insert("leaf_schema".to_owned(), TabBufferState::new("R0"));
        Self {
            open_tabs: vec!["leaf_east".to_owned()],
            active_tab: Some("leaf_east".to_owned()),
            buffers,
            export_enabled: true,
            export_count: 0,
            last_via: "none".to_owned(),
            last_target: "leaf_east:R42".to_owned(),
            last_window: "portal-win".to_owned(),
            saved_dock_json: String::new(),
            plugin_installed: true,
            applying_programmatic: false,
            toast_seq: 0,
            last_pool_tuple: None,
        }
    }
}

#[cfg(all(
    feature = "forms",
    feature = "overlays",
    feature = "feedback",
    feature = "workbench",
    feature = "data",
    feature = "dock"
))]
impl DataWorkbenchBlockState {
    fn tree_nodes() -> Vec<TreeNodeSpec> {
        vec![
            TreeNodeSpec::folder("dir_east", None, "us-east").with_badge("2"),
            TreeNodeSpec::leaf("leaf_east", Some("dir_east"), "query.sql"),
            TreeNodeSpec::leaf("leaf_schema", Some("dir_east"), "schema.sql"),
            TreeNodeSpec::folder("dir_eu", None, "eu-central").with_badge("1"),
            TreeNodeSpec::leaf("leaf_eu", Some("dir_eu"), "query.sql"),
        ]
    }

    fn tab_title_for(tab_id: &str) -> &'static str {
        match tab_id {
            "leaf_east" | "leaf_eu" => "query.sql",
            "leaf_schema" => "schema.sql",
            _ => "buffer.sql",
        }
    }

    fn breadcrumb_for(tab_id: &str) -> Vec<BreadcrumbSegment> {
        let (region, file) = match tab_id {
            "leaf_eu" => ("eu-central", "query.sql"),
            "leaf_schema" => ("us-east", "schema.sql"),
            _ => ("us-east", "query.sql"),
        };
        vec![
            BreadcrumbSegment::new("ws", "workspace"),
            BreadcrumbSegment::new("metrics", "metrics"),
            BreadcrumbSegment::new(region, region),
            BreadcrumbSegment::new(tab_id, file),
        ]
    }

    fn grid_columns(c2_width: f64) -> Vec<GridColumnSpec> {
        (0..12)
            .map(|c| {
                let title = match c {
                    0 => "Row ID".to_owned(),
                    1 => "Rank".to_owned(),
                    2 => "Service".to_owned(),
                    3 => "Regional Note (C3)".to_owned(),
                    _ => format!("Metric C{c}"),
                };
                let w = match c {
                    0 => 82.0,
                    1 => 86.0,
                    2 => c2_width,
                    3 => 158.0,
                    _ => 102.0,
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

    fn grid_rows_for(tab_id: &str, edits_c3: &BTreeMap<String, String>) -> Vec<GridRowSpec> {
        let prefix = match tab_id {
            "leaf_eu" => "EU",
            "leaf_schema" => "DDL",
            _ => "US",
        };
        (0..10_000)
            .map(|r| {
                let rid = format!("R{r}");
                let c3 = edits_c3
                    .get(&rid)
                    .cloned()
                    .unwrap_or_else(|| format!("{prefix}_{rid}_C3"));
                let cells = (0..12)
                    .map(|c| match c {
                        0 => rid.clone(),
                        1 => format!("{}", 10_000 - r),
                        2 => format!("{prefix}-svc-{}", r % 16),
                        3 => c3.clone(),
                        _ => format!("{prefix}_{rid}_C{c}"),
                    })
                    .collect();
                GridRowSpec::new(rid, cells)
            })
            .collect()
    }

    fn sample_10k_audit_rows() -> Vec<VirtualRowSpec> {
        (0..10_000)
            .map(|i| {
                let mut row = VirtualRowSpec::new(
                    format!("audit-{i}"),
                    format!("Audit #{i:04} · Shard {}", i % 16),
                )
                .with_badge(if i % 2 == 0 { "OK" } else { "SYNC" });
                if i % 4 == 0 {
                    row = row.with_subtitle(format!(
                        "Checkpoint #{i} — Variable-height log row with pooled virtual recycling"
                    ));
                }
                row
            })
            .collect()
    }

    fn sample_10k_combo_options() -> Vec<SelectOption> {
        (0..10_000)
            .map(|i| SelectOption::new(format!("R{i}"), format!("R{i} · Shard #{}", i % 16)))
            .collect()
    }

    fn dock_panels(include_plugin: bool) -> Vec<DockPanelSpec> {
        let mut panels = vec![
            DockPanelSpec::new("editor", "SQL Workspace").pinned_primary(),
            DockPanelSpec::new("audit", "10k Audit Log"),
            DockPanelSpec::new("summary", "Query Plan")
                .with_subtitle("Execution plan & index scan telemetry (`summary`)."),
        ];
        if include_plugin {
            panels.push(
                DockPanelSpec::new("profiler_plugin", "Profiler Plugin")
                    .with_subtitle("Optional third-party flamegraph plugin (`profiler_plugin`)."),
            );
        }
        panels
    }

    fn default_dock_tree(include_plugin: bool) -> DockNode {
        let right_tabs = if include_plugin {
            vec!["audit", "summary", "profiler_plugin"]
        } else {
            vec!["audit", "summary"]
        };
        DockNode::split(
            DockAxis::Horizontal,
            0.52,
            DockNode::tabs(vec!["editor"], "editor"),
            DockNode::tabs(right_tabs, "audit"),
        )
    }

    fn build_commands(
        export_enabled: bool,
        export_chord: Option<ShortcutChord>,
    ) -> Vec<CommandSpec> {
        let mut export_cmd =
            CommandSpec::new("cmd.export_row", "Export Row").with_group("Data Actions");
        if let Some(ch) = export_chord {
            export_cmd = export_cmd.with_shortcut(ch);
        }
        if !export_enabled {
            export_cmd = export_cmd.disabled("Disabled by policy lock");
        }
        let pal_ch = ShortcutChord::primary_shift_char('p').unwrap();
        vec![
            export_cmd,
            CommandSpec::new("cmd.open_palette", "Command Palette")
                .with_group("Workbench")
                .with_shortcut(pal_ch),
            CommandSpec::new("cmd.resize_c2", "Widen Service Column").with_group("Grid"),
            CommandSpec::new("cmd.save_dock", "Save Dock Layout").with_group("Workspace"),
        ]
    }

    fn context_entries(export_enabled: bool) -> Vec<ContextMenuEntry> {
        let mut exp = ContextMenuEntry::command("cmd.export_row", "Export Row").with_shortcut("⌘E");
        if !export_enabled {
            exp = exp.disabled();
        }
        vec![
            ContextMenuEntry::section_label("Record Actions"),
            exp,
            ContextMenuEntry::separator(),
            ContextMenuEntry::command("cmd.resize_c2", "Widen Service Column"),
        ]
    }

    fn current_target_id(&self) -> String {
        let tid = self.active_tab.as_deref().unwrap_or("none");
        let row = self
            .buffers
            .get(tid)
            .map_or("R0", |b| b.selected_row.as_str());
        format!("{tid}:{row}")
    }

    pub fn init(&mut self, cx: &mut Cx, ui: &WidgetRef) {
        let export_ch = ShortcutChord::primary_char('e').unwrap();
        let cmds = Self::build_commands(true, Some(export_ch));

        let pal = ui.kit_command_palette(cx, ids!(dw_cmd_palette));
        pal.set_platform_style(cx, PlatformStyle::Apple);
        pal.set_commands(cx, cmds.clone());
        let reg_rc = pal.registry();

        let srec = ui.kit_shortcut_recorder(cx, ids!(dw_recorder));
        srec.set_platform_style(cx, PlatformStyle::Apple);
        srec.set_registry(Some(reg_rc));
        srec.set_bindings(cx, "cmd.export_row", Some(export_ch), Some(export_ch));

        let mut tb_reg = CommandRegistry::new();
        tb_reg.set_commands(cmds);
        ui.kit_toolbar(cx, ids!(dw_toolbar))
            .set_commands_and_entries(
                cx,
                tb_reg,
                vec![
                    ToolbarEntry::primary("cmd.export_row"),
                    ToolbarEntry::separator(),
                    ToolbarEntry::secondary("cmd.resize_c2", 1),
                    ToolbarEntry::secondary("cmd.save_dock", 2),
                ],
            );

        ui.kit_context_menu(cx, ids!(dw_grid_ctx))
            .set_entries(cx, Self::context_entries(true));

        let tv = ui.kit_tree_view(cx, ids!(dw_tree));
        let _ = tv.try_set_nodes(cx, Self::tree_nodes());
        let _ = tv.expand_node(cx, "dir_east");
        let _ = tv.expand_node(cx, "dir_eu");
        let _ = tv.set_selected_id(cx, Some("leaf_east"));

        let cb = ui.kit_combo_box(cx, ids!(dw_shard_combo));
        self.applying_programmatic = true;
        let _ = cb.set_options(cx, Self::sample_10k_combo_options());
        let _ = cb.set_selected_id(cx, "R42");
        self.applying_programmatic = false;

        let vl = ui.kit_virtual_list(cx, ids!(dw_vlist));
        let _ = vl.try_set_rows(cx, Self::sample_10k_audit_rows());

        let dock = ui.kit_dock_layout(cx, ids!(dw_dock));
        dock.configure(
            cx,
            Self::dock_panels(true),
            "editor",
            Self::default_dock_tree(true),
        );
        self.saved_dock_json = dock.to_json_pretty();

        self.sync_tabs_and_grid(cx, ui, true);
    }

    pub fn is_capturing_keys(&self, cx: &mut Cx, ui: &WidgetRef) -> bool {
        ui.kit_command_palette(cx, ids!(dw_cmd_palette)).is_open()
            || ui
                .kit_shortcut_recorder(cx, ids!(dw_recorder))
                .is_capturing()
    }

    pub fn handle_key_event(
        &mut self,
        cx: &mut Cx,
        ui: &WidgetRef,
        event: &Event,
    ) -> Option<String> {
        let Event::KeyDown(ke) = event else {
            return None;
        };
        if ke.is_repeat {
            return None;
        }
        let rec_capturing = ui
            .kit_shortcut_recorder(cx, ids!(dw_recorder))
            .is_capturing();
        let target = self.current_target_id();
        let pal = ui.kit_command_palette(cx, ids!(dw_cmd_palette));
        if let Some(Ok(inv)) =
            pal.resolve_key_shortcut(cx, event, "portal-win", &target, rec_capturing)
        {
            return Some(self.execute_command(cx, ui, inv, "shortcut"));
        }
        None
    }

    fn sync_command_state(&self, cx: &mut Cx, ui: &WidgetRef) {
        let cur_chord = ui.kit_shortcut_recorder(cx, ids!(dw_recorder)).chord();
        let cmds = Self::build_commands(self.export_enabled, cur_chord);

        let pal = ui.kit_command_palette(cx, ids!(dw_cmd_palette));
        pal.set_commands(cx, cmds.clone());
        let reg_rc = pal.registry();
        ui.kit_shortcut_recorder(cx, ids!(dw_recorder))
            .set_registry(Some(reg_rc));

        let mut tb_reg = CommandRegistry::new();
        tb_reg.set_commands(cmds);
        let tb = ui.kit_toolbar(cx, ids!(dw_toolbar));
        tb.set_registry(cx, tb_reg);

        ui.kit_context_menu(cx, ids!(dw_grid_ctx))
            .set_entries(cx, Self::context_entries(self.export_enabled));
    }

    fn sync_tabs_and_grid(&mut self, cx: &mut Cx, ui: &WidgetRef, rebuild_rows: bool) {
        let tabs_ref = ui.kit_tabs(cx, ids!(dw_tabs));
        let specs: Vec<TabSpec> = self
            .open_tabs
            .iter()
            .map(|id| {
                let dirty = self.buffers.get(id).is_some_and(|b| !b.edits_c3.is_empty());
                TabSpec::new(id.clone(), Self::tab_title_for(id))
                    .closable(true)
                    .dirty(dirty)
            })
            .collect();
        tabs_ref.set_tabs(cx, specs);
        let _ = tabs_ref.set_active_id(cx, self.active_tab.as_deref());

        let has_tab = self.active_tab.is_some();
        ui.widget(cx, ids!(dw_empty_tabs)).set_visible(cx, !has_tab);
        ui.widget(cx, ids!(dw_grid_ctx)).set_visible(cx, has_tab);

        if let Some(tid) = self.active_tab.clone() {
            ui.kit_breadcrumb(cx, ids!(dw_breadcrumb))
                .set_segments(cx, Self::breadcrumb_for(&tid));
            let buf = self
                .buffers
                .entry(tid.clone())
                .or_insert_with(|| TabBufferState::new("R42"))
                .clone();
            let dg = ui.kit_data_grid(cx, ids!(dw_grid));
            if rebuild_rows {
                let _ = dg.try_set_columns(cx, Self::grid_columns(buf.col_c2_width));
                let _ = dg.try_set_rows(cx, Self::grid_rows_for(&tid, &buf.edits_c3));
            }
            let _ = dg.select_cell(cx, &buf.selected_row, &buf.selected_col);
            if let Ok(row_num) = buf
                .selected_row
                .strip_prefix('R')
                .unwrap_or("0")
                .parse::<usize>()
            {
                let target_y = (row_num.saturating_sub(2) as f64) * 34.0;
                let _ = dg.scroll_to(cx, 0.0, target_y);
                let page = (row_num / 25) + 1;
                ui.kit_pagination(cx, ids!(dw_pager))
                    .sync_known(cx, page, 25, 10_000);
            }
        }
        self.sync_target_and_labels(cx, ui);
    }

    fn sync_target_and_labels(&mut self, cx: &mut Cx, ui: &WidgetRef) {
        let target = self.current_target_id();
        ui.kit_toolbar(cx, ids!(dw_toolbar))
            .set_context(cx, "portal-win", &target);
        ui.kit_context_menu(cx, ids!(dw_grid_ctx))
            .set_target_id(cx, &target);

        let tid = self.active_tab.as_deref().unwrap_or("none");
        let (sel_row, c2_w) = self
            .buffers
            .get(tid)
            .map_or(("none".to_owned(), 116.0), |b| {
                (b.selected_row.clone(), b.col_c2_width)
            });

        let c3_val = ui
            .kit_data_grid(cx, ids!(dw_grid))
            .cell_value(&sel_row, "C3")
            .unwrap_or_default();
        self.applying_programmatic = true;
        let _ = ui
            .kit_field(cx, ids!(dw_detail_field))
            .input()
            .sync_external_text(cx, &c3_val);
        if sel_row.starts_with('R') {
            let _ = ui
                .kit_combo_box(cx, ids!(dw_shard_combo))
                .set_selected_id(cx, &sel_row);
        }
        self.applying_programmatic = false;

        ui.kit_badge(cx, ids!(dw_export_badge))
            .set_text(cx, &format!("Exports: {}", self.export_count));
        ui.label(cx, ids!(dw_active_pill))
            .set_text(cx, &format!("Tab: {tid} · Row: {sel_row}"));
        ui.label(cx, ids!(dw_cmd_diag)).set_text(
            cx,
            &format!(
                "Unified Cmd (cmd.export_row) · Count: {} · LastVia: {} · Target: {} · Window: {}",
                self.export_count, self.last_via, self.last_target, self.last_window
            ),
        );

        let grid_mounted = ui.kit_data_grid(cx, ids!(dw_grid)).mounted_row_count();
        let audit_mounted = ui.kit_virtual_list(cx, ids!(dw_vlist)).mounted_row_count();
        let combo_mounted = ui
            .widget(cx, ids!(host))
            .as_kit_host()
            .open_combo_mounted_row_count();
        let dock_prim = ui
            .kit_dock_layout(cx, ids!(dw_dock))
            .groups()
            .iter()
            .any(|g| g.tabs.iter().any(|t| t == "editor"));
        ui.label(cx, ids!(dw_pool_diag)).set_text(
            cx,
            &format!(
                "10k Pool · GridMounted: {grid_mounted} · AuditMounted: {audit_mounted} · ComboMounted: {combo_mounted} · ColC2: {:.0}px · DockPrimary: {dock_prim}",
                c2_w
            ),
        );
    }

    fn open_or_activate_tab(&mut self, cx: &mut Cx, ui: &WidgetRef, tab_id: &str) {
        if !self.open_tabs.iter().any(|t| t == tab_id) {
            self.open_tabs.push(tab_id.to_owned());
        }
        self.active_tab = Some(tab_id.to_owned());
        let _ = ui
            .kit_tree_view(cx, ids!(dw_tree))
            .set_selected_id(cx, Some(tab_id));
        self.sync_tabs_and_grid(cx, ui, true);
    }

    fn execute_command(
        &mut self,
        cx: &mut Cx,
        ui: &WidgetRef,
        inv: CommandInvoke,
        via: &str,
    ) -> String {
        match inv.command_id.as_str() {
            "cmd.export_row" => {
                if !self.export_enabled {
                    return "Export blocked (disabled)".to_owned();
                }
                self.export_count += 1;
                self.last_via = via.to_owned();
                self.last_target = inv.target_id.clone();
                self.last_window = inv.window_id.clone();
                self.toast_seq += 1;
                let _ = ui.kit_toast(cx, ids!(dw_toaster)).show(
                    cx,
                    ToastSpec::new(
                        format!("dw-exp-{}", self.toast_seq),
                        format!("Exported {} via {via}", inv.target_id),
                    )
                    .with_tone(ToastTone::Success),
                );
                self.sync_target_and_labels(cx, ui);
                format!(
                    "Invoked {} via {via} -> {} ({})",
                    inv.command_id, inv.target_id, inv.window_id
                )
            }
            "cmd.resize_c2" => {
                if let Some(tid) = self.active_tab.clone() {
                    let next_w = {
                        let b = self
                            .buffers
                            .entry(tid)
                            .or_insert_with(|| TabBufferState::new("R42"));
                        b.col_c2_width = (b.col_c2_width + 24.0).min(240.0);
                        b.col_c2_width
                    };
                    let _ = ui
                        .kit_data_grid(cx, ids!(dw_grid))
                        .resize_column(cx, "C2", next_w);
                    self.sync_target_and_labels(cx, ui);
                }
                "Widened column C2 (+24px)".to_owned()
            }
            "cmd.save_dock" => {
                self.saved_dock_json = ui.kit_dock_layout(cx, ids!(dw_dock)).to_json_pretty();
                self.sync_target_and_labels(cx, ui);
                "Saved schema:1 Dock snapshot".to_owned()
            }
            "cmd.open_palette" => {
                let target = self.current_target_id();
                ui.kit_command_palette(cx, ids!(dw_cmd_palette))
                    .open(cx, "portal-win", &target);
                "Opened Command Palette".to_owned()
            }
            _ => format!("Executed {}", inv.command_id),
        }
    }

    pub fn close_overlays(&self, cx: &mut Cx, ui: &WidgetRef) {
        ui.kit_combo_box(cx, ids!(dw_shard_combo)).close(cx);
        ui.kit_context_menu(cx, ids!(dw_grid_ctx)).close(cx);
        ui.kit_command_palette(cx, ids!(dw_cmd_palette)).close(cx);
        let _ = ui.kit_toast(cx, ids!(dw_toaster)).clear_all(cx);
    }

    pub fn post_draw_sync(&mut self, cx: &mut Cx, ui: &WidgetRef) {
        let tid = self.active_tab.as_deref().unwrap_or("none");
        let c2_w = self.buffers.get(tid).map_or(116.0, |b| b.col_c2_width);
        let grid_mounted = ui.kit_data_grid(cx, ids!(dw_grid)).mounted_row_count();
        let audit_mounted = ui.kit_virtual_list(cx, ids!(dw_vlist)).mounted_row_count();
        let combo_mounted = ui
            .widget(cx, ids!(host))
            .as_kit_host()
            .open_combo_mounted_row_count();
        let dock_prim = ui
            .kit_dock_layout(cx, ids!(dw_dock))
            .groups()
            .iter()
            .any(|g| g.tabs.iter().any(|t| t == "editor"));
        let snap = (
            grid_mounted,
            audit_mounted,
            combo_mounted,
            c2_w.round() as i64,
            dock_prim,
        );
        if self.last_pool_tuple != Some(snap) {
            self.last_pool_tuple = Some(snap);
            ui.label(cx, ids!(dw_pool_diag)).set_text(
                cx,
                &format!(
                    "10k Pool · GridMounted: {grid_mounted} · AuditMounted: {audit_mounted} · ComboMounted: {combo_mounted} · ColC2: {:.0}px · DockPrimary: {dock_prim}",
                    c2_w
                ),
            );
        }
    }

    pub fn handle_actions(
        &mut self,
        cx: &mut Cx,
        ui: &WidgetRef,
        actions: &Actions,
    ) -> Option<String> {
        let _ = ui.kit_toast(cx, ids!(dw_toaster));

        // 1. Tree leaf selection -> open duplicate-title `query.sql` tabs (`leaf_east` / `leaf_eu`)
        if let Some(node_id) = ui.kit_tree_view(cx, ids!(dw_tree)).selected(actions) {
            if matches!(node_id.as_str(), "leaf_east" | "leaf_eu" | "leaf_schema") {
                self.open_or_activate_tab(cx, ui, &node_id);
                return Some(format!("Opened tree leaf `{node_id}`"));
            }
        }
        if ui.button(cx, ids!(dw_open_both_dup_btn)).clicked(actions) {
            if !self.open_tabs.iter().any(|t| t == "leaf_east") {
                self.open_tabs.push("leaf_east".to_owned());
            }
            self.open_or_activate_tab(cx, ui, "leaf_eu");
            return Some("Opened second duplicate `query.sql` tab (`leaf_eu`)".to_owned());
        }

        // 2. Tabs switch & close + EmptyState reopen
        let tabs = ui.kit_tabs(cx, ids!(dw_tabs));
        if let Some(tid) = tabs.activated(actions) {
            self.active_tab = Some(tid.clone());
            let _ = ui
                .kit_tree_view(cx, ids!(dw_tree))
                .set_selected_id(cx, Some(&tid));
            self.sync_tabs_and_grid(cx, ui, true);
            return Some(format!("Activated tab `{tid}`"));
        }
        if let Some(outcome) = tabs.closed(actions) {
            self.open_tabs.retain(|t| t != &outcome.closed_id);
            self.active_tab = outcome.next_active_id;
            self.sync_tabs_and_grid(cx, ui, true);
            return Some(format!("Closed tab `{}`", outcome.closed_id));
        }
        if tabs.empty_action_requested(actions)
            || ui
                .kit_empty_state(cx, ids!(dw_empty_tabs))
                .action_triggered(actions)
                .is_some()
        {
            self.open_or_activate_tab(cx, ui, "leaf_east");
            return Some("Reopened `leaf_east` (`us-east/query.sql`)".to_owned());
        }

        // 3. 10,000 × 12 DataGrid cell select, cell edit commit, and column resize
        let dg = ui.kit_data_grid(cx, ids!(dw_grid));
        if let Some(sel) = dg.cell_selected(actions) {
            if let Some(tid) = self.active_tab.clone() {
                let b = self
                    .buffers
                    .entry(tid)
                    .or_insert_with(|| TabBufferState::new("R42"));
                b.selected_row = sel.row_id;
                b.selected_col = sel.col_id;
            }
            self.sync_target_and_labels(cx, ui);
            return Some("Selected DataGrid cell".to_owned());
        }
        if let Some(commit) = dg.cell_committed(actions) {
            if let Some(tid) = self.active_tab.clone() {
                if commit.key.col_id == "C3" {
                    self.buffers
                        .entry(tid)
                        .or_insert_with(|| TabBufferState::new("R42"))
                        .edits_c3
                        .insert(commit.key.row_id.clone(), commit.new_value.clone());
                }
            }
            self.sync_tabs_and_grid(cx, ui, false);
            return Some(format!(
                "Committed {}:{} = {}",
                commit.key.row_id, commit.key.col_id, commit.new_value
            ));
        }
        if let Some((col_id, w)) = dg.column_resized(actions) {
            if col_id == "C2" {
                if let Some(tid) = self.active_tab.clone() {
                    self.buffers
                        .entry(tid)
                        .or_insert_with(|| TabBufferState::new("R42"))
                        .col_c2_width = w;
                }
            }
            self.sync_target_and_labels(cx, ui);
            return Some(format!("Resized column {col_id} to {w:.0}px"));
        }
        if ui.button(cx, ids!(dw_widen_col_btn)).clicked(actions) {
            let target = self.current_target_id();
            return Some(self.execute_command(
                cx,
                ui,
                CommandInvoke {
                    command_id: "cmd.resize_c2".to_owned(),
                    target_id: target,
                    window_id: "portal-win".to_owned(),
                },
                "button",
            ));
        }

        // Detail field edit -> updates active tab's selected row `C3`!
        let detail = ui.kit_field(cx, ids!(dw_detail_field));
        if let Some(val) = detail.changed(actions) {
            if !self.applying_programmatic && !detail.input().is_composing() {
                if let Some(tid) = self.active_tab.clone() {
                    let sel_row = self
                        .buffers
                        .get(&tid)
                        .map_or_else(|| "R42".to_owned(), |b| b.selected_row.clone());
                    self.buffers
                        .entry(tid)
                        .or_insert_with(|| TabBufferState::new("R42"))
                        .edits_c3
                        .insert(sel_row.clone(), val.clone());
                    let next_rev = cx.redraw_id.max(2);
                    let _ = dg.update_row_external(cx, &sel_row, "C3", &val, next_rev);
                    self.sync_tabs_and_grid(cx, ui, false);
                    return Some(format!("Updated {sel_row}:C3 via detail field"));
                }
            }
        }

        // 4. 10,000-item Virtualized ComboBox & Pagination
        let cb = ui.kit_combo_box(cx, ids!(dw_shard_combo));
        if cb.opened(actions) || cb.dismissed(actions) {
            self.sync_target_and_labels(cx, ui);
            return Some("Toggled 10,000-option virtualized ComboBox".to_owned());
        }
        if let Some(row_id) = cb.changed(actions) {
            if !self.applying_programmatic && row_id.starts_with('R') {
                if let Some(tid) = self.active_tab.clone() {
                    self.buffers
                        .entry(tid)
                        .or_insert_with(|| TabBufferState::new("R42"))
                        .selected_row = row_id.clone();
                    self.sync_tabs_and_grid(cx, ui, false);
                    return Some(format!("Jumped to `{row_id}` via 10k virtual ComboBox"));
                }
            }
        }
        let pager = ui.kit_pagination(cx, ids!(dw_pager));
        if let Some(req) = pager.page_requested(actions) {
            let _ =
                pager.complete_request(cx, req.epoch, req.page, req.page_size, Some(10_000), false);
            let row_id = format!("R{}", (req.page.saturating_sub(1) * 25).min(9_999));
            if let Some(tid) = self.active_tab.clone() {
                self.buffers
                    .entry(tid)
                    .or_insert_with(|| TabBufferState::new("R42"))
                    .selected_row = row_id;
                self.sync_tabs_and_grid(cx, ui, false);
            }
            return Some(format!("Paged DataGrid to page {}", req.page));
        }

        // 5. Unified Command Bus (Toolbar + ContextMenu + CommandPalette + Shortcut + Disable Gate)
        if let Some(disabled) = ui.kit_switch(cx, ids!(dw_lock_export_sw)).changed(actions) {
            self.export_enabled = !disabled;
            self.sync_command_state(cx, ui);
            self.sync_target_and_labels(cx, ui);
            return Some(format!("cmd.export_row enabled={}", self.export_enabled));
        }
        if ui.button(cx, ids!(dw_open_palette_btn)).clicked(actions) {
            let target = self.current_target_id();
            ui.kit_command_palette(cx, ids!(dw_cmd_palette))
                .open(cx, "portal-win", &target);
            return Some("Opened Workbench CommandPalette".to_owned());
        }
        if ui.button(cx, ids!(dw_open_ctx_btn)).clicked(actions) {
            ui.kit_context_menu(cx, ids!(dw_grid_ctx)).open(cx);
            return Some("Opened DataGrid ContextMenu".to_owned());
        }
        if ui.button(cx, ids!(dw_fire_hotkey_btn)).clicked(actions) {
            let cur_ch = ui
                .kit_shortcut_recorder(cx, ids!(dw_recorder))
                .chord()
                .unwrap_or_else(|| ShortcutChord::primary_char('e').unwrap());
            let target = self.current_target_id();
            let rec_active = ui
                .kit_shortcut_recorder(cx, ids!(dw_recorder))
                .is_capturing();
            let res = ui
                .kit_command_palette(cx, ids!(dw_cmd_palette))
                .registry()
                .resolve_shortcut(cur_ch, "portal-win", &target, false, false, rec_active);
            return match res {
                Ok(inv) => Some(self.execute_command(cx, ui, inv, "shortcut")),
                Err(rej) => {
                    self.sync_target_and_labels(cx, ui);
                    Some(format!("Shortcut blocked: {rej:?}"))
                }
            };
        }
        if let Some(inv) = ui.kit_toolbar(cx, ids!(dw_toolbar)).invoked(actions) {
            return Some(self.execute_command(cx, ui, inv, "toolbar"));
        }
        if let Some((tid, cid)) = ui.kit_context_menu(cx, ids!(dw_grid_ctx)).invoked(actions) {
            return Some(self.execute_command(
                cx,
                ui,
                CommandInvoke {
                    command_id: cid,
                    target_id: tid,
                    window_id: "portal-win".to_owned(),
                },
                "context-menu",
            ));
        }
        if let Some(inv) = ui
            .kit_command_palette(cx, ids!(dw_cmd_palette))
            .invoked(actions)
        {
            return Some(self.execute_command(cx, ui, inv, "command-palette"));
        }

        // 6. ShortcutRecorder conflict + cancel keeps original binding!
        let srec = ui.kit_shortcut_recorder(cx, ids!(dw_recorder));
        if ui
            .button(cx, ids!(dw_sim_conflict_cancel_btn))
            .clicked(actions)
        {
            srec.start_recording(cx);
            let conflict_ev = Event::KeyDown(KeyEvent {
                key_code: KeyCode::KeyP,
                is_repeat: false,
                modifiers: KeyModifiers {
                    logo: true,
                    shift: true,
                    ..Default::default()
                },
                time: 0.0,
            });
            let _ = cx.capture_actions(|cx| {
                ui.widget(cx, ids!(dw_recorder)).handle_event(
                    cx,
                    &conflict_ev,
                    &mut Scope::empty(),
                );
            });
            let esc_ev = Event::KeyDown(KeyEvent {
                key_code: KeyCode::Escape,
                is_repeat: false,
                modifiers: KeyModifiers::default(),
                time: 0.1,
            });
            let _ = cx.capture_actions(|cx| {
                ui.widget(cx, ids!(dw_recorder))
                    .handle_event(cx, &esc_ev, &mut Scope::empty());
            });
            self.sync_command_state(cx, ui);
            self.sync_target_and_labels(cx, ui);
            return Some(format!(
                "Recorded conflict ⇧⌘P then cancelled -> preserved {}",
                srec.display_text()
            ));
        }
        if let Some(new_ch) = srec.changed(actions) {
            let _ = ui
                .kit_command_palette(cx, ids!(dw_cmd_palette))
                .set_command_shortcut(cx, "cmd.export_row", new_ch);
            self.sync_command_state(cx, ui);
            self.sync_target_and_labels(cx, ui);
            return Some(format!(
                "Updated export shortcut -> {}",
                srec.display_text()
            ));
        }

        // 7. DockLayout save, close & reopen, missing-plugin recovery & workspace-local reset
        let dock = ui.kit_dock_layout(cx, ids!(dw_dock));
        if ui.button(cx, ids!(dw_dock_save_btn)).clicked(actions) {
            self.saved_dock_json = dock.to_json_pretty();
            self.sync_target_and_labels(cx, ui);
            return Some("Saved schema:1 DockLayout JSON".to_owned());
        }
        if ui.button(cx, ids!(dw_dock_reopen_btn)).clicked(actions) {
            let _ = dock.restore_from_json(cx, &self.saved_dock_json);
            self.sync_target_and_labels(cx, ui);
            return Some("Closed & reopened saved DockLayout snapshot".to_owned());
        }
        if ui.button(cx, ids!(dw_dock_rm_plugin_btn)).clicked(actions) {
            // Ensure saved snapshot mentions `profiler_plugin` as active, then uninstall `profiler_plugin`!
            let snap_with_plugin = r#"{
  "schema": 1,
  "root": {
    "axis": "horizontal",
    "ratio": 0.52,
    "first": { "tabs": ["editor"], "active": "editor" },
    "second": {
      "axis": "vertical",
      "ratio": 0.55,
      "first": { "tabs": ["audit", "summary"], "active": "audit" },
      "second": { "tabs": ["profiler_plugin"], "active": "profiler_plugin" }
    }
  }
}"#;
            self.plugin_installed = false;
            dock.set_panels(cx, Self::dock_panels(false), "editor");
            let _ = dock.restore_from_json(cx, snap_with_plugin);
            self.sync_target_and_labels(cx, ui);
            return Some("Uninstalled `profiler_plugin` & recovered core `editor`".to_owned());
        }
        if ui.button(cx, ids!(dw_dock_reset_btn)).clicked(actions) {
            self.plugin_installed = true;
            dock.configure(
                cx,
                Self::dock_panels(true),
                "editor",
                Self::default_dock_tree(true),
            );
            self.saved_dock_json = dock.reset_to_default(cx);
            self.sync_target_and_labels(cx, ui);
            return Some("Reset active workspace DockLayout to default".to_owned());
        }
        if let Some(json) = dock.layout_changed(actions) {
            self.saved_dock_json = json;
            self.sync_target_and_labels(cx, ui);
            return Some("Updated DockLayout".to_owned());
        }
        None
    }
}
