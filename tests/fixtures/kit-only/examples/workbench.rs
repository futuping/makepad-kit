//! Standalone dual-window Data Workbench external consumer (`B6`,
//! `required-features = ["forms", "overlays", "feedback", "workbench", "data", "dock"]`).
//!
//! Exercises:
//! 1. Left `KitTreeView` leaf selection -> opens two duplicate-named `"query.sql"` `KitTabs`
//!    (`leaf_east` & `leaf_eu`), edits `10,000 × 12` `KitDataGrid` (`R42/C3`), resizes column
//!    `C2`, and switches Light/Dark/Light themes while keeping selection, edits, and focus bound
//!    to stable `(TabId, RowId)`.
//! 2. Unified `CommandId` (`cmd.export_row`) triggered from `KitToolbar`, `KitContextMenu`,
//!    `KitCommandPalette`, and keyboard shortcut (`⌘E` / `Ctrl+E`) — 4 identical
//!    `(command_id, target_id, window_id)` invocations when enabled, 0 when disabled; plus
//!    `KitShortcutRecorder` conflict recording + cancel preserving the original `⌘E` binding.
//! 3. `KitDockLayout` save -> close -> reopen -> delete plugin (`profiler_plugin`) -> degraded
//!    recovery preserving core `editor`, workspace-local reset leaving Window B's 3-pane split
//!    untouched, and cross-window popup menu + `Escape` isolation.
//! 4. `10,000`-option virtualized `KitComboBox`, `10,000`-row variable-height `KitVirtualList`,
//!    and deterministic 5-round Release GPU benchmark mode (`KIT_BENCH_10K=1`).
pub use makepad_kit::makepad_widgets;
use makepad_kit::prelude::*;
use std::{collections::BTreeMap, time::Instant};

kit_app_main!(App);

script_mod! {
    use mod.prelude.widgets.*
    use mod.kit.*

    startup() do #(App::script_component(vm)){
        ui: Root{
            main_window := Window{
                window.title: "Makepad Kit — Data Workbench (Window A)"
                window.inner_size: vec2(1180, 780)
                pass.clear_color: mod.kit.palette.surface
                body +: {
                    padding: 14
                    flow: Down
                    spacing: 8
                    clip_x: false
                    clip_y: false

                    // Top Chrome Row
                    View{
                        width: Fill height: Fit flow: Right align: Align{ y: 0.5 } spacing: 8
                        clip_x: false clip_y: false
                        KitLabelTitle{ text: "Data Workbench · Window A" }
                        wb_breadcrumb := KitBreadcrumb{ width: 320 }
                        View{ width: Fill height: 1 }
                        wb_export_badge := KitBadgeOutline{ text: "Exports: 0" }
                        wb_main_select := KitSelect{
                            width: 126
                            a11y_name: "Primary region"
                            option_ids: ["us-east", "eu-central"]
                            options: ["US East", "EU Central"]
                            selected_id: "us-east"
                        }
                        toggle_theme := KitButtonOutline{ height: 28 draw_bg.border_radius: 8.0 text: "Toggle theme" }
                    }

                    // Unified Command Toolbar + 10k Virtualized ComboBox + Test Triggers
                    View{
                        width: Fill height: Fit flow: Right align: Align{ y: 0.5 } spacing: 8
                        clip_x: false clip_y: false
                        wb_toolbar := KitToolbar{
                            width: 340
                            window_id: "main-win"
                            target_id: "leaf_east:R42"
                        }
                        wb_combo := KitComboBox{
                            width: 220
                            a11y_name: "Jump to 10k row"
                            placeholder: "Jump to row (10,000)..."
                        }
                        wb_disable_cmd_sw := KitSwitchSm{
                            text: "Disable Export"
                            checked: false
                        }
                        wb_open_palette_btn := KitButtonOutline{
                            height: 28 draw_bg.border_radius: 8.0 text: "Open Palette"
                        }
                        wb_open_ctx_btn := KitButtonOutline{
                            height: 28 draw_bg.border_radius: 8.0 text: "Open Context"
                        }
                        wb_fire_hotkey_btn := KitButtonOutline{
                            height: 28 draw_bg.border_radius: 8.0 text: "Fire Hotkey"
                        }
                    }

                    // Main 3-Pane Body: Left TreeView | Center Duplicate Tabs + 10k×12 DataGrid | Right Detail + Recorder
                    View{
                        width: Fill height: 304 flow: Right spacing: 10
                        clip_x: false clip_y: false

                        wb_tree := KitTreeView{
                            width: 184
                            height: Fill
                        }

                        View{
                            width: Fill height: Fill flow: Down spacing: 6
                            clip_x: false clip_y: false
                            View{
                                width: Fill height: Fit flow: Right align: Align{ y: 0.5 } spacing: 6
                                clip_x: false clip_y: false
                                wb_tabs := KitTabs{
                                    width: Fill
                                    empty_action_text: "Reopen query.sql"
                                }
                                wb_open_dup_btn := KitButtonOutline{
                                    height: 26 draw_bg.border_radius: 7.0 text: "Open EU query.sql"
                                }
                                wb_edit_r42_btn := KitButtonOutline{
                                    height: 26 draw_bg.border_radius: 7.0 text: "Edit R42/C3"
                                }
                                wb_resize_c2_btn := KitButtonOutline{
                                    height: 26 draw_bg.border_radius: 7.0 text: "Widen C2"
                                }
                            }
                            wb_ctx := KitContextMenu{
                                width: Fill
                                target_id: "leaf_east:R42"
                                wb_grid := KitDataGrid{
                                    width: Fill
                                    height: 232
                                }
                            }
                            View{
                                width: Fill height: Fit flow: Right align: Align{ y: 0.5 } spacing: 8
                                clip_x: false clip_y: false
                                wb_grid_status := KitLabelCaption{
                                    text: "Tab: leaf_east · Sel: R42:C3 · R42Val: US_R42_C3 · ColC2: 116"
                                }
                                View{ width: Fill height: 1 }
                                wb_pager := KitPagination{
                                    page: 1
                                    page_size: 25
                                    total_items: 10000
                                }
                            }
                        }

                        View{
                            width: 262 height: Fill flow: Down spacing: 8
                            clip_x: false clip_y: false
                            wb_detail_field := KitField{
                                width: Fill
                                label: "Selected C3 Value"
                                placeholder: "Regional note..."
                            }
                            wb_recorder := KitShortcutRecorder{
                                width: Fill
                                label: "Export Row Hotkey"
                            }
                            wb_conflict_cancel_btn := KitButtonOutline{
                                height: 26 draw_bg.border_radius: 7.0 text: "Conflict + Cancel"
                            }
                            KitLabelCaption{
                                width: Fill
                                text: "Window A & B menus, Escape & Dock layouts stay strictly isolated."
                            }
                        }
                    }

                    // Bottom DockLayout + 10,000-Row Variable-Height VirtualList
                    View{
                        width: Fill height: Fit flow: Right align: Align{ y: 0.5 } spacing: 6
                        clip_x: false clip_y: false
                        wb_dock_save_btn := KitButtonOutline{
                            height: 26 draw_bg.border_radius: 7.0 text: "Save Dock"
                        }
                        wb_dock_reopen_btn := KitButtonOutline{
                            height: 26 draw_bg.border_radius: 7.0 text: "Reopen Dock"
                        }
                        wb_dock_rm_plug_btn := KitButtonOutline{
                            height: 26 draw_bg.border_radius: 7.0 text: "Remove Plugin"
                        }
                        wb_dock_reset_a_btn := KitButtonOutline{
                            height: 26 draw_bg.border_radius: 7.0 text: "Reset Win A Dock"
                        }
                        wb_split_b_btn := KitButtonOutline{
                            height: 26 draw_bg.border_radius: 7.0 text: "Split Win B"
                        }
                        View{ width: Fill height: 1 }
                        wb_pool_status := KitLabelCaption{
                            text: "Pool: grid=8 vlist=6 combo=0"
                        }
                    }

                    wb_dock_a := KitDockLayout{
                        width: Fill
                        height: 252
                        window_id: "main-win"
                        a11y_name: "Primary workbench dock"
                        panel_0_id: "editor"
                        panel_0: View{
                            width: Fill height: Fill flow: Down spacing: 6
                            clip_x: false clip_y: false
                            KitLabel{ text: "Core SQL Workspace (`editor` · Guaranteed Primary)" }
                            wb_sql_input := KitTextInput{
                                width: Fill
                                a11y_name: "Primary SQL buffer"
                                text: "SELECT row_id, rank, note FROM regional_shard WHERE active = true;"
                            }
                        }
                        panel_1_id: "audit"
                        panel_1: View{
                            width: Fill height: Fill flow: Down
                            wb_vlist := KitVirtualList{
                                width: Fill
                                height: Fill
                            }
                        }
                    }

                    wb_cmd_status := KitLabelCaption{
                        text: "Cmd: count=0 same4=false via=none target=leaf_east:R42 win=main-win"
                    }
                    wb_iso_status := KitLabelCaption{
                        text: "Iso: dockA=2 primA=true rawA=false dockB=2 menuA=false menuB=false"
                    }

                    wb_palette := KitCommandPalette{}
                    wb_toaster := KitToast{ max_visible: 3 }
                    host_a := KitHost{}
                }
            }

            aux_window := Window{
                window.title: "Makepad Kit — Data Workbench (Window B)"
                window.inner_size: vec2(620, 420)
                pass.clear_color: mod.kit.palette.surface
                body +: {
                    aux_body := View{
                        width: Fill height: Fill
                        padding: 14
                        flow: Down
                        spacing: 8
                        clip_x: false
                        clip_y: false

                        View{
                            width: Fill height: Fit flow: Right align: Align{ y: 0.5 } spacing: 8
                            clip_x: false clip_y: false
                            KitLabelTitle{ text: "Secondary Workbench · Window B" }
                            View{ width: Fill height: 1 }
                            wb_aux_select := KitSelect{
                                width: 180
                                a11y_name: "Secondary region"
                                option_ids: ["us-east", "eu-central", "ap-tokyo"]
                                options: ["US East", "EU Central", "AP Tokyo"]
                                selected_id: "us-east"
                            }
                        }
                        wb_aux_status := KitLabelCaption{
                            text: "Aux: groups=2 menuB=false"
                        }
                        wb_dock_b := KitDockLayout{
                            width: Fill
                            height: 310
                            window_id: "aux-win"
                            a11y_name: "Secondary workbench dock"
                        }

                        host_b := KitHost{}
                    }
                }
            }
        }
    }
}

#[derive(Clone, Debug)]
struct TabBuf {
    selected_row: String,
    selected_col: String,
    col_c2_width: f64,
    edits_c3: BTreeMap<String, String>,
}

impl TabBuf {
    fn new(default_row: &str) -> Self {
        Self {
            selected_row: default_row.to_owned(),
            selected_col: "C3".to_owned(),
            col_c2_width: 116.0,
            edits_c3: BTreeMap::new(),
        }
    }
}

#[derive(Default)]
struct Bench10kRunner {
    enabled: bool,
    next_frame: NextFrame,
    phase: usize, // 0=warmup, 1=vlist 5x60, 2=datagrid 5x60, 3=done
    step_in_phase: usize,
    last_tick: Option<Instant>,
    last_draw_ms: f64,
    vlist_rounds: [Vec<f64>; 5],
    vlist_draw_rounds: [Vec<f64>; 5],
    grid_rounds: [Vec<f64>; 5],
    grid_draw_rounds: [Vec<f64>; 5],
    vlist_max_mounted: usize,
    grid_max_mounted: usize,
}

#[derive(Script, ScriptHook)]
pub struct App {
    #[live]
    ui: WidgetRef,
    #[rust]
    seeded: bool,
    #[rust]
    open_tabs: Vec<String>,
    #[rust]
    active_tab: Option<String>,
    #[rust]
    buffers: BTreeMap<String, TabBuf>,
    #[rust]
    export_enabled: bool,
    #[rust]
    export_history: Vec<(String, String, String, String)>,
    #[rust]
    saved_dock_a: String,
    #[rust]
    raw_preserved_a: bool,
    #[rust]
    applying_programmatic: bool,
    #[rust]
    toast_seq: usize,
    #[rust]
    last_post_draw_diag: Option<(usize, usize, usize, bool, bool, usize, bool, bool, usize)>,
    #[rust]
    bench: Bench10kRunner,
}

impl App {
    fn tree_nodes() -> Vec<TreeNodeSpec> {
        vec![
            TreeNodeSpec::folder("dir_east", None, "us-east").with_badge("2"),
            TreeNodeSpec::leaf("leaf_east", Some("dir_east"), "query.sql"),
            TreeNodeSpec::leaf("leaf_schema", Some("dir_east"), "schema.sql"),
            TreeNodeSpec::folder("dir_eu", None, "eu-central").with_badge("1"),
            TreeNodeSpec::leaf("leaf_eu", Some("dir_eu"), "query.sql"),
        ]
    }

    fn tab_title(id: &str) -> &'static str {
        match id {
            "leaf_east" | "leaf_eu" => "query.sql",
            "leaf_schema" => "schema.sql",
            _ => "buffer.sql",
        }
    }

    fn grid_cols(c2_w: f64) -> Vec<GridColumnSpec> {
        (0..12)
            .map(|c| {
                let title = match c {
                    0 => "Row ID".to_owned(),
                    1 => "Rank".to_owned(),
                    2 => "Service".to_owned(),
                    3 => "Note (C3)".to_owned(),
                    _ => format!("Metric C{c}"),
                };
                let w = match c {
                    0 => 82.0,
                    1 => 86.0,
                    2 => c2_w,
                    3 => 156.0,
                    _ => 100.0,
                };
                let s = GridColumnSpec::new(format!("C{c}"), title, w);
                if c == 0 {
                    s.read_only()
                } else {
                    s
                }
            })
            .collect()
    }

    fn grid_rows(tab_id: &str, edits_c3: &BTreeMap<String, String>) -> Vec<GridRowSpec> {
        let pfx = if tab_id == "leaf_eu" { "EU" } else { "US" };
        (0..10_000)
            .map(|r| {
                let rid = format!("R{r}");
                let c3 = edits_c3.get(&rid).cloned().unwrap_or_else(|| {
                    if r % 17 == 0 {
                        format!("{pfx}_{rid}_长文本多语言吞吐压测记录")
                    } else {
                        format!("{pfx}_{rid}_C3")
                    }
                });
                let cells = (0..12)
                    .map(|c| match c {
                        0 => rid.clone(),
                        1 => format!("{:05}", 10_000 - r),
                        2 => format!("{pfx}-svc-{}", r % 16),
                        3 => c3.clone(),
                        _ => format!("{pfx}_{rid}_C{c}"),
                    })
                    .collect();
                GridRowSpec::new(rid, cells)
            })
            .collect()
    }

    fn audit_10k_rows() -> Vec<VirtualRowSpec> {
        (0..10_000)
            .map(|i| {
                let mut r = VirtualRowSpec::new(
                    format!("audit-{i}"),
                    format!("Audit #{i:04} · Shard {}", i % 16),
                )
                .with_badge(if i % 2 == 0 { "OK" } else { "SYNC" });
                if i % 3 == 0 {
                    r = r.with_subtitle(format!(
                        "Variable-height trace #{i} — 万行变高日志虚拟滚动与池化复用"
                    ));
                }
                r
            })
            .collect()
    }

    fn combo_10k_options() -> Vec<SelectOption> {
        (0..10_000)
            .map(|i| SelectOption::new(format!("R{i}"), format!("R{i} · Shard #{}", i % 16)))
            .collect()
    }

    fn dock_panels(include_plugin: bool) -> Vec<DockPanelSpec> {
        let mut v = vec![
            DockPanelSpec::new("editor", "SQL Editor").pinned_primary(),
            DockPanelSpec::new("audit", "10k Audit Log"),
            DockPanelSpec::new("plan", "Query Plan").with_subtitle("Index plan (`plan`)."),
        ];
        if include_plugin {
            v.push(
                DockPanelSpec::new("profiler_plugin", "Profiler Plugin")
                    .with_subtitle("Optional plugin (`profiler_plugin`)."),
            );
        }
        v
    }

    fn dock_default_tree(include_plugin: bool) -> DockNode {
        let right = if include_plugin {
            vec!["audit", "plan", "profiler_plugin"]
        } else {
            vec!["audit", "plan"]
        };
        DockNode::split(
            DockAxis::Horizontal,
            0.46,
            DockNode::tabs(vec!["editor"], "editor"),
            DockNode::tabs(right, "audit"),
        )
    }

    fn build_commands(export_enabled: bool, chord: Option<ShortcutChord>) -> Vec<CommandSpec> {
        let mut exp = CommandSpec::new("cmd.export_row", "Export Row").with_group("Data");
        if let Some(c) = chord {
            exp = exp.with_shortcut(c);
        }
        if !export_enabled {
            exp = exp.disabled("Disabled by host lock");
        }
        let pal_ch = ShortcutChord::primary_shift_char('p').unwrap();
        vec![
            exp,
            CommandSpec::new("cmd.open_palette", "Command Palette")
                .with_group("Workbench")
                .with_shortcut(pal_ch),
            CommandSpec::new("cmd.resize_c2", "Widen C2").with_group("Grid"),
        ]
    }

    fn context_entries(export_enabled: bool) -> Vec<ContextMenuEntry> {
        let mut exp = ContextMenuEntry::command("cmd.export_row", "Export Row").with_shortcut("⌘E");
        if !export_enabled {
            exp = exp.disabled();
        }
        vec![
            ContextMenuEntry::section_label("Row Actions"),
            exp,
            ContextMenuEntry::separator(),
            ContextMenuEntry::command("cmd.resize_c2", "Widen C2"),
        ]
    }

    fn target_id(&self) -> String {
        let tid = self.active_tab.as_deref().unwrap_or("none");
        let rid = self
            .buffers
            .get(tid)
            .map_or("R0", |b| b.selected_row.as_str());
        format!("{tid}:{rid}")
    }

    fn init_all(&mut self, cx: &mut Cx) {
        self.open_tabs = vec!["leaf_east".to_owned()];
        self.active_tab = Some("leaf_east".to_owned());
        self.buffers
            .insert("leaf_east".to_owned(), TabBuf::new("R42"));
        self.buffers.insert("leaf_eu".to_owned(), TabBuf::new("R7"));
        self.buffers
            .insert("leaf_schema".to_owned(), TabBuf::new("R0"));
        self.export_enabled = true;

        let exp_ch = ShortcutChord::primary_char('e').unwrap();
        let cmds = Self::build_commands(true, Some(exp_ch));

        let pal = self.ui.kit_command_palette(cx, ids!(wb_palette));
        pal.set_platform_style(cx, PlatformStyle::Apple);
        pal.set_commands(cx, cmds.clone());
        let reg = pal.registry();

        let srec = self.ui.kit_shortcut_recorder(cx, ids!(wb_recorder));
        srec.set_platform_style(cx, PlatformStyle::Apple);
        srec.set_registry(Some(reg));
        srec.set_bindings(cx, "cmd.export_row", Some(exp_ch), Some(exp_ch));

        let mut tb_reg = CommandRegistry::new();
        tb_reg.set_commands(cmds);
        self.ui
            .kit_toolbar(cx, ids!(wb_toolbar))
            .set_commands_and_entries(
                cx,
                tb_reg,
                vec![
                    ToolbarEntry::primary("cmd.export_row"),
                    ToolbarEntry::separator(),
                    ToolbarEntry::secondary("cmd.resize_c2", 1),
                ],
            );

        self.ui
            .kit_context_menu(cx, ids!(wb_ctx))
            .set_entries(cx, Self::context_entries(true));

        let tv = self.ui.kit_tree_view(cx, ids!(wb_tree));
        let _ = tv.try_set_nodes(cx, Self::tree_nodes());
        let _ = tv.expand_node(cx, "dir_east");
        let _ = tv.expand_node(cx, "dir_eu");
        let _ = tv.set_selected_id(cx, Some("leaf_east"));

        self.applying_programmatic = true;
        let cb = self.ui.kit_combo_box(cx, ids!(wb_combo));
        let _ = cb.set_options(cx, Self::combo_10k_options());
        let _ = cb.set_selected_id(cx, "R42");
        self.applying_programmatic = false;

        let vl = self.ui.kit_virtual_list(cx, ids!(wb_vlist));
        let _ = vl.try_set_rows(cx, Self::audit_10k_rows());

        let dock_a = self.ui.kit_dock_layout(cx, ids!(wb_dock_a));
        dock_a.configure(
            cx,
            Self::dock_panels(true),
            "editor",
            Self::dock_default_tree(true),
        );
        self.saved_dock_a = dock_a.to_json_pretty();

        let dock_b = self.ui.kit_dock_layout(cx, ids!(wb_dock_b));
        dock_b.configure(
            cx,
            Self::dock_panels(false),
            "editor",
            Self::dock_default_tree(false),
        );

        self.sync_tabs_and_grid(cx, true);

        if std::env::var_os("KIT_BENCH_10K").is_some() {
            self.bench.enabled = true;
            self.bench.next_frame = cx.new_next_frame();
        }
    }

    fn sync_command_bus(&self, cx: &mut Cx) {
        let cur_ch = self.ui.kit_shortcut_recorder(cx, ids!(wb_recorder)).chord();
        let cmds = Self::build_commands(self.export_enabled, cur_ch);
        let pal = self.ui.kit_command_palette(cx, ids!(wb_palette));
        pal.set_commands(cx, cmds.clone());
        let reg = pal.registry();
        self.ui
            .kit_shortcut_recorder(cx, ids!(wb_recorder))
            .set_registry(Some(reg));

        let mut tb_reg = CommandRegistry::new();
        tb_reg.set_commands(cmds);
        self.ui
            .kit_toolbar(cx, ids!(wb_toolbar))
            .set_registry(cx, tb_reg);
        self.ui
            .kit_context_menu(cx, ids!(wb_ctx))
            .set_entries(cx, Self::context_entries(self.export_enabled));
    }

    fn sync_tabs_and_grid(&mut self, cx: &mut Cx, rebuild: bool) {
        let specs: Vec<TabSpec> = self
            .open_tabs
            .iter()
            .map(|id| {
                let dirty = self.buffers.get(id).is_some_and(|b| !b.edits_c3.is_empty());
                TabSpec::new(id.clone(), Self::tab_title(id))
                    .closable(true)
                    .dirty(dirty)
            })
            .collect();
        let tabs = self.ui.kit_tabs(cx, ids!(wb_tabs));
        tabs.set_tabs(cx, specs);
        let _ = tabs.set_active_id(cx, self.active_tab.as_deref());

        if let Some(tid) = self.active_tab.clone() {
            let region = if tid == "leaf_eu" {
                "eu-central"
            } else {
                "us-east"
            };
            self.ui
                .kit_breadcrumb(cx, ids!(wb_breadcrumb))
                .set_segments(
                    cx,
                    vec![
                        BreadcrumbSegment::new("ws", "workspace"),
                        BreadcrumbSegment::new(region, region),
                        BreadcrumbSegment::new(&tid, Self::tab_title(&tid)),
                    ],
                );
            let buf = self
                .buffers
                .entry(tid.clone())
                .or_insert_with(|| TabBuf::new("R42"))
                .clone();
            let dg = self.ui.kit_data_grid(cx, ids!(wb_grid));
            if rebuild {
                let _ = dg.try_set_columns(cx, Self::grid_cols(buf.col_c2_width));
                let _ = dg.try_set_rows(cx, Self::grid_rows(&tid, &buf.edits_c3));
            }
            let _ = dg.select_cell(cx, &buf.selected_row, &buf.selected_col);
            if let Ok(rn) = buf
                .selected_row
                .strip_prefix('R')
                .unwrap_or("0")
                .parse::<usize>()
            {
                let _ = dg.scroll_to(cx, 0.0, (rn.saturating_sub(2) as f64) * 34.0);
                self.ui.kit_pagination(cx, ids!(wb_pager)).sync_known(
                    cx,
                    (rn / 25) + 1,
                    25,
                    10_000,
                );
            }
        }
        self.sync_status(cx);
    }

    fn sync_status(&mut self, cx: &mut Cx) {
        let target = self.target_id();
        self.ui
            .kit_toolbar(cx, ids!(wb_toolbar))
            .set_context(cx, "main-win", &target);
        self.ui
            .kit_context_menu(cx, ids!(wb_ctx))
            .set_target_id(cx, &target);

        let tid = self.active_tab.as_deref().unwrap_or("none");
        let (sel_row, sel_col, c2_w) =
            self.buffers
                .get(tid)
                .map_or(("R0".to_owned(), "C3".to_owned(), 116.0), |b| {
                    (
                        b.selected_row.clone(),
                        b.selected_col.clone(),
                        b.col_c2_width,
                    )
                });
        let dg = self.ui.kit_data_grid(cx, ids!(wb_grid));
        let r42_val = dg.cell_value("R42", "C3").unwrap_or_default();
        let cur_val = dg.cell_value(&sel_row, "C3").unwrap_or_default();

        self.applying_programmatic = true;
        let _ = self
            .ui
            .kit_field(cx, ids!(wb_detail_field))
            .input()
            .sync_external_text(cx, &cur_val);
        let _ = self
            .ui
            .kit_combo_box(cx, ids!(wb_combo))
            .set_selected_id(cx, &sel_row);
        self.applying_programmatic = false;

        self.ui.label(cx, ids!(wb_grid_status)).set_text(
            cx,
            &format!(
                "Tab: {tid} · Sel: {sel_row}:{sel_col} · R42Val: {r42_val} · ColC2: {c2_w:.0}"
            ),
        );

        let count = self.export_history.len();
        self.ui
            .kit_badge(cx, ids!(wb_export_badge))
            .set_text(cx, &format!("Exports: {count}"));
        let same4 = count >= 4 && {
            let tail = &self.export_history[count - 4..];
            let first = (&tail[0].0, &tail[0].1, &tail[0].2);
            tail.iter().all(|x| (&x.0, &x.1, &x.2) == first)
        };
        let (last_t, last_w, last_via) = self
            .export_history
            .last()
            .map_or((target.as_str(), "main-win", "none"), |(_, t, w, v)| {
                (t.as_str(), w.as_str(), v.as_str())
            });
        self.ui.label(cx, ids!(wb_cmd_status)).set_text(
            cx,
            &format!(
                "Cmd: count={count} same4={same4} via={last_via} target={last_t} win={last_w}"
            ),
        );

        let dock_a = self.ui.kit_dock_layout(cx, ids!(wb_dock_a));
        let ga = dock_a.groups();
        let prim_a = ga.iter().any(|g| g.tabs.iter().any(|t| t == "editor"));
        let dock_b = self.ui.kit_dock_layout(cx, ids!(wb_dock_b));
        let gb = dock_b.groups();
        let host_a = self.ui.widget(cx, ids!(host_a)).as_kit_host();
        let host_b = self.ui.widget(cx, ids!(host_b)).as_kit_host();
        let menu_a = host_a.has_open_menu(cx);
        let menu_b = host_b.has_open_menu(cx);

        self.ui.label(cx, ids!(wb_iso_status)).set_text(
            cx,
            &format!(
                "Iso: dockA={} primA={prim_a} rawA={} dockB={} menuA={menu_a} menuB={menu_b}",
                ga.len(),
                self.raw_preserved_a,
                gb.len()
            ),
        );
        self.ui
            .label(cx, ids!(wb_aux_status))
            .set_text(cx, &format!("Aux: groups={} menuB={menu_b}", gb.len()));

        let gm = dg.mounted_row_count();
        let vm = self
            .ui
            .kit_virtual_list(cx, ids!(wb_vlist))
            .mounted_row_count();
        let cm = host_a.open_combo_mounted_row_count();
        self.ui
            .label(cx, ids!(wb_pool_status))
            .set_text(cx, &format!("Pool: grid={gm} vlist={vm} combo={cm}"));
    }

    fn dispatch_command(&mut self, cx: &mut Cx, inv: CommandInvoke, via: &str) {
        match inv.command_id.as_str() {
            "cmd.export_row" => {
                if !self.export_enabled {
                    return;
                }
                self.export_history.push((
                    inv.command_id.clone(),
                    inv.target_id.clone(),
                    inv.window_id.clone(),
                    via.to_owned(),
                ));
                self.toast_seq += 1;
                let _ = self.ui.kit_toast(cx, ids!(wb_toaster)).show(
                    cx,
                    ToastSpec::new(
                        format!("exp-{}", self.toast_seq),
                        format!("Exported {} via {via}", inv.target_id),
                    )
                    .with_tone(ToastTone::Success),
                );
                self.sync_status(cx);
            }
            "cmd.resize_c2" => {
                if let Some(tid) = self.active_tab.clone() {
                    let nw = {
                        let b = self
                            .buffers
                            .entry(tid)
                            .or_insert_with(|| TabBuf::new("R42"));
                        b.col_c2_width = (b.col_c2_width + 24.0).min(240.0);
                        b.col_c2_width
                    };
                    let _ = self
                        .ui
                        .kit_data_grid(cx, ids!(wb_grid))
                        .resize_column(cx, "C2", nw);
                    self.sync_status(cx);
                }
            }
            "cmd.open_palette" => {
                let target = self.target_id();
                self.ui
                    .kit_command_palette(cx, ids!(wb_palette))
                    .open(cx, "main-win", &target);
            }
            _ => {}
        }
    }

    fn open_or_activate_tab(&mut self, cx: &mut Cx, tab_id: &str) {
        if !self.open_tabs.iter().any(|t| t == tab_id) {
            self.open_tabs.push(tab_id.to_owned());
        }
        self.active_tab = Some(tab_id.to_owned());
        let _ = self
            .ui
            .kit_tree_view(cx, ids!(wb_tree))
            .set_selected_id(cx, Some(tab_id));
        self.sync_tabs_and_grid(cx, true);
    }

    fn percentile(samples: &[f64], p: f64) -> f64 {
        if samples.is_empty() {
            return 0.0;
        }
        let mut sorted = samples.to_vec();
        sorted.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        let idx = (((sorted.len() - 1) as f64) * p).round() as usize;
        sorted[idx.min(sorted.len() - 1)]
    }

    fn step_bench_10k(&mut self, cx: &mut Cx) {
        let now = Instant::now();
        let dt_ms = self
            .bench
            .last_tick
            .map_or(0.0, |prev| now.duration_since(prev).as_secs_f64() * 1000.0);
        self.bench.last_tick = Some(now);

        let vl = self.ui.kit_virtual_list(cx, ids!(wb_vlist));
        let dg = self.ui.kit_data_grid(cx, ids!(wb_grid));
        self.bench.vlist_max_mounted = self.bench.vlist_max_mounted.max(vl.mounted_row_count());
        self.bench.grid_max_mounted = self.bench.grid_max_mounted.max(dg.mounted_row_count());

        const FRAMES_PER_ROUND: usize = 60;
        match self.bench.phase {
            0 => {
                // 20 warm-up frames
                self.bench.step_in_phase += 1;
                let _ = vl.scroll_to(cx, (self.bench.step_in_phase as f64) * 420.0);
                let _ = dg.scroll_to(cx, 0.0, (self.bench.step_in_phase as f64) * 420.0);
                if self.bench.step_in_phase >= 20 {
                    let _ = vl.scroll_to(cx, 0.0);
                    let _ = dg.scroll_to(cx, 0.0, 0.0);
                    self.bench.phase = 1;
                    self.bench.step_in_phase = 0;
                    self.bench.last_tick = None;
                }
                self.bench.next_frame = cx.new_next_frame();
            }
            1 => {
                // 5 rounds × 60 frames: 10,000-row variable-height `KitVirtualList`
                let idx = self.bench.step_in_phase;
                if idx > 0 {
                    let r = (idx - 1) / FRAMES_PER_ROUND;
                    if r < 5 && dt_ms > 0.0 {
                        self.bench.vlist_rounds[r].push(dt_ms);
                        self.bench.vlist_draw_rounds[r].push(self.bench.last_draw_ms);
                    }
                }
                if idx >= 5 * FRAMES_PER_ROUND {
                    self.bench.phase = 2;
                    self.bench.step_in_phase = 0;
                    self.bench.last_tick = None;
                    let _ = dg.begin_edit(cx, "R42", "C3");
                    let _ = dg.update_edit_draft(cx, "OFFSCREEN_BENCH_R42");
                } else {
                    let f = idx % FRAMES_PER_ROUND;
                    let t = if f < 30 {
                        (f as f64) / 29.0
                    } else {
                        ((59 - f) as f64) / 29.0
                    };
                    let y = t * 310_000.0;
                    let _ = vl.scroll_to(cx, y);
                    if f == 15 {
                        let _ = vl.record_measured_height(cx, "audit-4200", 132.0);
                    }
                    self.bench.step_in_phase += 1;
                }
                self.bench.next_frame = cx.new_next_frame();
            }
            2 => {
                // 5 rounds × 60 frames: 10,000 × 12 `KitDataGrid` (with offscreen pinned edit + sort + long CJK)
                let idx = self.bench.step_in_phase;
                if idx > 0 {
                    let r = (idx - 1) / FRAMES_PER_ROUND;
                    if r < 5 && dt_ms > 0.0 {
                        self.bench.grid_rounds[r].push(dt_ms);
                        self.bench.grid_draw_rounds[r].push(self.bench.last_draw_ms);
                    }
                }
                if idx >= 5 * FRAMES_PER_ROUND {
                    let _ = dg.cancel_edit(cx);
                    self.bench.phase = 3;
                    println!("[BENCH_10K_REPORT_BEGIN]");
                    for r in 0..5 {
                        let s = &self.bench.vlist_rounds[r];
                        let d = &self.bench.vlist_draw_rounds[r];
                        println!(
                            "VirtualList_10k Round {}: frames={} Frame_P50={:.3}ms Frame_P95={:.3}ms Frame_P99={:.3}ms Frame_Max={:.3}ms DrawPass_P50={:.3}ms DrawPass_P95={:.3}ms DrawPass_P99={:.3}ms DrawPass_Max={:.3}ms MaxMounted={}",
                            r + 1,
                            s.len(),
                            Self::percentile(s, 0.50),
                            Self::percentile(s, 0.95),
                            Self::percentile(s, 0.99),
                            Self::percentile(s, 1.00),
                            Self::percentile(d, 0.50),
                            Self::percentile(d, 0.95),
                            Self::percentile(d, 0.99),
                            Self::percentile(d, 1.00),
                            self.bench.vlist_max_mounted
                        );
                    }
                    for r in 0..5 {
                        let s = &self.bench.grid_rounds[r];
                        let d = &self.bench.grid_draw_rounds[r];
                        println!(
                            "DataGrid_10kx12 Round {}: frames={} Frame_P50={:.3}ms Frame_P95={:.3}ms Frame_P99={:.3}ms Frame_Max={:.3}ms DrawPass_P50={:.3}ms DrawPass_P95={:.3}ms DrawPass_P99={:.3}ms DrawPass_Max={:.3}ms MaxMounted={}",
                            r + 1,
                            s.len(),
                            Self::percentile(s, 0.50),
                            Self::percentile(s, 0.95),
                            Self::percentile(s, 0.99),
                            Self::percentile(s, 1.00),
                            Self::percentile(d, 0.50),
                            Self::percentile(d, 0.95),
                            Self::percentile(d, 0.99),
                            Self::percentile(d, 1.00),
                            self.bench.grid_max_mounted
                        );
                    }
                    println!("[BENCH_10K_REPORT_END]");
                    cx.quit();
                } else {
                    let f = idx % FRAMES_PER_ROUND;
                    if f == 10 {
                        let _ = dg.sort_by(cx, "C1", GridSortDirection::Ascending);
                    } else if f == 40 {
                        let _ = dg.sort_by(cx, "C1", GridSortDirection::None);
                    }
                    let t = if f < 30 {
                        (f as f64) / 29.0
                    } else {
                        ((59 - f) as f64) / 29.0
                    };
                    let sx = if f % 2 == 0 { 180.0 } else { 0.0 };
                    let sy = t * 335_000.0;
                    let _ = dg.scroll_to(cx, sx, sy);
                    self.bench.step_in_phase += 1;
                    self.bench.next_frame = cx.new_next_frame();
                }
            }
            _ => {}
        }
    }
}

impl MatchEvent for App {
    fn handle_actions(&mut self, cx: &mut Cx, actions: &Actions) {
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

        // 1. Tree leaf selection & duplicate-named `"query.sql"` tabs (`leaf_east` & `leaf_eu`)
        if let Some(nid) = self.ui.kit_tree_view(cx, ids!(wb_tree)).selected(actions) {
            if matches!(nid.as_str(), "leaf_east" | "leaf_eu" | "leaf_schema") {
                self.open_or_activate_tab(cx, &nid);
                return;
            }
        }
        if self.ui.button(cx, ids!(wb_open_dup_btn)).clicked(actions) {
            if !self.open_tabs.iter().any(|t| t == "leaf_east") {
                self.open_tabs.push("leaf_east".to_owned());
            }
            self.open_or_activate_tab(cx, "leaf_eu");
            return;
        }
        let tabs = self.ui.kit_tabs(cx, ids!(wb_tabs));
        if let Some(tid) = tabs.activated(actions) {
            self.active_tab = Some(tid.clone());
            let _ = self
                .ui
                .kit_tree_view(cx, ids!(wb_tree))
                .set_selected_id(cx, Some(&tid));
            self.sync_tabs_and_grid(cx, true);
            return;
        }
        if let Some(out) = tabs.closed(actions) {
            self.open_tabs.retain(|t| t != &out.closed_id);
            self.active_tab = out.next_active_id;
            self.sync_tabs_and_grid(cx, true);
            return;
        }
        if tabs.empty_action_requested(actions) {
            self.open_or_activate_tab(cx, "leaf_east");
            return;
        }

        // 2. DataGrid edit, column resize, detail field sync & 10k virtual ComboBox
        let dg = self.ui.kit_data_grid(cx, ids!(wb_grid));
        if self.ui.button(cx, ids!(wb_edit_r42_btn)).clicked(actions) {
            self.open_or_activate_tab(cx, "leaf_east");
            let _ = dg.begin_edit(cx, "R42", "C3");
            let _ = dg.update_edit_draft(cx, "EDITED_EAST_R42");
            if let Ok(c) = dg.commit_edit(cx) {
                self.buffers
                    .entry("leaf_east".to_owned())
                    .or_insert_with(|| TabBuf::new("R42"))
                    .edits_c3
                    .insert(c.key.row_id, c.new_value);
            }
            self.sync_tabs_and_grid(cx, false);
            return;
        }
        if self.ui.button(cx, ids!(wb_resize_c2_btn)).clicked(actions) {
            let target = self.target_id();
            self.dispatch_command(
                cx,
                CommandInvoke {
                    command_id: "cmd.resize_c2".to_owned(),
                    target_id: target,
                    window_id: "main-win".to_owned(),
                },
                "button",
            );
            return;
        }
        if let Some(sel) = dg.cell_selected(actions) {
            if let Some(tid) = self.active_tab.clone() {
                let b = self
                    .buffers
                    .entry(tid)
                    .or_insert_with(|| TabBuf::new("R42"));
                b.selected_row = sel.row_id;
                b.selected_col = sel.col_id;
            }
            self.sync_status(cx);
            return;
        }
        if let Some(c) = dg.cell_committed(actions) {
            if let Some(tid) = self.active_tab.clone() {
                if c.key.col_id == "C3" {
                    self.buffers
                        .entry(tid)
                        .or_insert_with(|| TabBuf::new("R42"))
                        .edits_c3
                        .insert(c.key.row_id, c.new_value);
                }
            }
            self.sync_tabs_and_grid(cx, false);
            return;
        }
        let detail = self.ui.kit_field(cx, ids!(wb_detail_field));
        if let Some(val) = detail.changed(actions) {
            if !self.applying_programmatic && !detail.input().is_composing() {
                if let Some(tid) = self.active_tab.clone() {
                    let sel_row = self
                        .buffers
                        .get(&tid)
                        .map_or_else(|| "R42".to_owned(), |b| b.selected_row.clone());
                    self.buffers
                        .entry(tid)
                        .or_insert_with(|| TabBuf::new("R42"))
                        .edits_c3
                        .insert(sel_row.clone(), val.clone());
                    let _ = dg.update_row_external(cx, &sel_row, "C3", &val, cx.redraw_id.max(2));
                    self.sync_tabs_and_grid(cx, false);
                    return;
                }
            }
        }
        let cb = self.ui.kit_combo_box(cx, ids!(wb_combo));
        if cb.opened(actions) || cb.dismissed(actions) {
            self.sync_status(cx);
            return;
        }
        if let Some(rid) = cb.changed(actions) {
            if !self.applying_programmatic && rid.starts_with('R') {
                if let Some(tid) = self.active_tab.clone() {
                    self.buffers
                        .entry(tid)
                        .or_insert_with(|| TabBuf::new("R42"))
                        .selected_row = rid;
                    self.sync_tabs_and_grid(cx, false);
                    return;
                }
            }
        }

        // 3. Unified Command Bus across Toolbar, ContextMenu, CommandPalette & Hotkey
        if let Some(dis) = self
            .ui
            .kit_switch(cx, ids!(wb_disable_cmd_sw))
            .changed(actions)
        {
            self.export_enabled = !dis;
            self.sync_command_bus(cx);
            self.sync_status(cx);
            return;
        }
        if self
            .ui
            .button(cx, ids!(wb_open_palette_btn))
            .clicked(actions)
        {
            let target = self.target_id();
            self.ui
                .kit_command_palette(cx, ids!(wb_palette))
                .open(cx, "main-win", &target);
            return;
        }
        if self.ui.button(cx, ids!(wb_open_ctx_btn)).clicked(actions) {
            self.ui.kit_context_menu(cx, ids!(wb_ctx)).open(cx);
            return;
        }
        if self
            .ui
            .button(cx, ids!(wb_fire_hotkey_btn))
            .clicked(actions)
        {
            let cur_ch = self
                .ui
                .kit_shortcut_recorder(cx, ids!(wb_recorder))
                .chord()
                .unwrap_or_else(|| ShortcutChord::primary_char('e').unwrap());
            let target = self.target_id();
            let rec_cap = self
                .ui
                .kit_shortcut_recorder(cx, ids!(wb_recorder))
                .is_capturing();
            if let Ok(inv) = self
                .ui
                .kit_command_palette(cx, ids!(wb_palette))
                .registry()
                .resolve_shortcut(cur_ch, "main-win", &target, false, false, rec_cap)
            {
                self.dispatch_command(cx, inv, "shortcut");
            }
            self.sync_status(cx);
            return;
        }
        if let Some(inv) = self.ui.kit_toolbar(cx, ids!(wb_toolbar)).invoked(actions) {
            self.dispatch_command(cx, inv, "toolbar");
            return;
        }
        if let Some((tid, cid)) = self.ui.kit_context_menu(cx, ids!(wb_ctx)).invoked(actions) {
            self.dispatch_command(
                cx,
                CommandInvoke {
                    command_id: cid,
                    target_id: tid,
                    window_id: "main-win".to_owned(),
                },
                "context-menu",
            );
            return;
        }
        if let Some(inv) = self
            .ui
            .kit_command_palette(cx, ids!(wb_palette))
            .invoked(actions)
        {
            self.dispatch_command(cx, inv, "command-palette");
            return;
        }

        // 4. ShortcutRecorder conflict recording + cancel -> preserves original ⌘E!
        let srec = self.ui.kit_shortcut_recorder(cx, ids!(wb_recorder));
        if self
            .ui
            .button(cx, ids!(wb_conflict_cancel_btn))
            .clicked(actions)
        {
            srec.start_recording(cx);
            let conf_ev = Event::KeyDown(KeyEvent {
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
                self.ui.widget(cx, ids!(wb_recorder)).handle_event(
                    cx,
                    &conf_ev,
                    &mut Scope::empty(),
                );
            });
            assert!(
                srec.pending_conflict().is_some(),
                "expected Shift+Cmd+P conflict with Command Palette"
            );
            srec.cancel_recording(cx);
            self.sync_command_bus(cx);
            self.sync_status(cx);
            return;
        }
        if let Some(ch) = srec.changed(actions) {
            let _ = self
                .ui
                .kit_command_palette(cx, ids!(wb_palette))
                .set_command_shortcut(cx, "cmd.export_row", ch);
            self.sync_command_bus(cx);
            self.sync_status(cx);
            return;
        }

        // 5. DockLayout Save/Reopen/MissingPlugin/LocalReset across Window A & Window B
        let dock_a = self.ui.kit_dock_layout(cx, ids!(wb_dock_a));
        let dock_b = self.ui.kit_dock_layout(cx, ids!(wb_dock_b));
        if self.ui.button(cx, ids!(wb_split_b_btn)).clicked(actions) {
            let _ = dock_b.move_panel(cx, "plan", "root.1", DockDropZone::Bottom, 0.42);
            self.sync_status(cx);
            return;
        }
        if self.ui.button(cx, ids!(wb_dock_save_btn)).clicked(actions) {
            let _ = dock_a.move_panel(cx, "plan", "root.1", DockDropZone::Bottom, 0.42);
            self.saved_dock_a = dock_a.to_json_pretty();
            self.raw_preserved_a = false;
            self.sync_status(cx);
            return;
        }
        if self
            .ui
            .button(cx, ids!(wb_dock_reopen_btn))
            .clicked(actions)
        {
            let rep = dock_a.restore_from_json(cx, &self.saved_dock_a);
            self.raw_preserved_a = rep.unrecovered_raw_snapshot.is_some();
            self.sync_status(cx);
            return;
        }
        if self
            .ui
            .button(cx, ids!(wb_dock_rm_plug_btn))
            .clicked(actions)
        {
            // Uninstall `profiler_plugin` and restore saved layout that contained `profiler_plugin`!
            dock_a.set_panels(cx, Self::dock_panels(false), "editor");
            let rep = dock_a.restore_from_json(cx, &self.saved_dock_a);
            self.raw_preserved_a = rep.unrecovered_raw_snapshot.is_some();
            self.sync_status(cx);
            return;
        }
        if self
            .ui
            .button(cx, ids!(wb_dock_reset_a_btn))
            .clicked(actions)
        {
            dock_a.configure(
                cx,
                Self::dock_panels(true),
                "editor",
                Self::dock_default_tree(true),
            );
            self.saved_dock_a = dock_a.reset_to_default(cx);
            self.raw_preserved_a = false;
            self.sync_status(cx);
            return;
        }
        if let Some(json) = dock_a.layout_changed(actions) {
            self.saved_dock_a = json;
            self.sync_status(cx);
            return;
        }
        if dock_b.layout_changed(actions).is_some() {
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
            self.init_all(cx);
        }
        if let Event::KeyDown(ke) = event {
            if !ke.is_repeat {
                let live_win_id = |cx: &Cx, win_ref: &WindowRef| -> Option<WindowId> {
                    let idx = win_ref.borrow()?.window_index();
                    (0..16)
                        .map(|g| WindowId(idx, g))
                        .find(|&wid| cx.windows.is_valid(wid))
                };
                match ke.key_code {
                    KeyCode::F8 => {
                        self.ui.kit_select(cx, ids!(wb_main_select)).open(cx);
                        self.ui.kit_select(cx, ids!(wb_aux_select)).open(cx);
                        self.sync_status(cx);
                        return;
                    }
                    KeyCode::F9 | KeyCode::F10 => {
                        let target_win = if ke.key_code == KeyCode::F9 {
                            self.ui.window(cx, ids!(aux_window))
                        } else {
                            self.ui.window(cx, ids!(main_window))
                        };
                        if let Some(wid) = live_win_id(cx, &target_win) {
                            let focus_ev = Event::WindowGotFocus(wid);
                            for hook in cx.event_hooks.clone() {
                                hook(cx, &focus_ev);
                            }
                            self.ui.handle_event(cx, &focus_ev, &mut Scope::empty());
                        }
                        let esc_kd = Event::KeyDown(KeyEvent {
                            key_code: KeyCode::Escape,
                            is_repeat: false,
                            modifiers: KeyModifiers::default(),
                            time: ke.time + 0.01,
                        });
                        let esc_ku = Event::KeyUp(KeyEvent {
                            key_code: KeyCode::Escape,
                            is_repeat: false,
                            modifiers: KeyModifiers::default(),
                            time: ke.time + 0.02,
                        });
                        for hook in cx.event_hooks.clone() {
                            hook(cx, &esc_kd);
                        }
                        self.ui.handle_event(cx, &esc_kd, &mut Scope::empty());
                        for hook in cx.event_hooks.clone() {
                            hook(cx, &esc_ku);
                        }
                        self.ui.handle_event(cx, &esc_ku, &mut Scope::empty());
                        self.sync_status(cx);
                        return;
                    }
                    _ => {}
                }
            }
        }
        if self.bench.enabled && self.bench.next_frame.is_event(event).is_some() {
            self.step_bench_10k(cx);
        }
        let draw_t0 = (self.bench.enabled && matches!(event, Event::Draw(_))).then(Instant::now);
        self.ui.handle_event(cx, event, &mut Scope::empty());
        if let Some(t0) = draw_t0 {
            self.bench.last_draw_ms = t0.elapsed().as_secs_f64() * 1000.0;
        }
        self.match_event(cx, event);
        if matches!(event, Event::Draw(_)) && self.seeded && !self.bench.enabled {
            // Post-draw check: only update status labels when live mounted/overlay state changed
            // so `makepad-remote settled` converges immediately without busy redraw loops!
            let gm = self.ui.kit_data_grid(cx, ids!(wb_grid)).mounted_row_count();
            let vm = self
                .ui
                .kit_virtual_list(cx, ids!(wb_vlist))
                .mounted_row_count();
            let host_a = self.ui.widget(cx, ids!(host_a)).as_kit_host();
            let host_b = self.ui.widget(cx, ids!(host_b)).as_kit_host();
            let cm = host_a.open_combo_mounted_row_count();
            let menu_a = host_a.has_open_menu(cx);
            let menu_b = host_b.has_open_menu(cx);
            let ga = self.ui.kit_dock_layout(cx, ids!(wb_dock_a)).groups();
            let prim_a = ga.iter().any(|g| g.tabs.iter().any(|t| t == "editor"));
            let gb = self.ui.kit_dock_layout(cx, ids!(wb_dock_b)).groups();
            let snap = (
                gm,
                vm,
                cm,
                menu_a,
                menu_b,
                ga.len(),
                prim_a,
                self.raw_preserved_a,
                gb.len(),
            );
            if self.last_post_draw_diag != Some(snap) {
                self.last_post_draw_diag = Some(snap);
                self.ui
                    .label(cx, ids!(wb_pool_status))
                    .set_text(cx, &format!("Pool: grid={gm} vlist={vm} combo={cm}"));
                self.ui.label(cx, ids!(wb_iso_status)).set_text(
                    cx,
                    &format!(
                        "Iso: dockA={} primA={prim_a} rawA={} dockB={} menuA={menu_a} menuB={menu_b}",
                        ga.len(),
                        self.raw_preserved_a,
                        gb.len()
                    ),
                );
                self.ui
                    .label(cx, ids!(wb_aux_status))
                    .set_text(cx, &format!("Aux: groups={} menuB={menu_b}", gb.len()));
            }
        }
    }
}
