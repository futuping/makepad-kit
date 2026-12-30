//! Standalone external consumer exercising `makepad-kit` `workbench` controls
//! (`K-027 KitToolbar`, `K-028 KitTabs`, `K-029 KitSidebar`, `K-030 KitSplitPane`,
//! `K-031 KitCommandPalette`, `K-032 KitShortcutRecorder`, `K-033 KitBreadcrumb`).
pub use makepad_kit::makepad_widgets;
use makepad_kit::prelude::*;

kit_app_main!(App);

script_mod! {
    use mod.prelude.widgets.*
    use mod.kit.*

    startup() do #(App::script_component(vm)){
        ui: Root{
            main_window := Window{
                window.title: "Makepad Kit — Workbench Controls Fixture"
                window.inner_size: vec2(960, 780)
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
                        KitLabelTitle{ text: "Workbench Controls Fixture (B1 + B2)" }
                        View{ width: Fill height: 1 }
                        reset_btn := KitButtonOutline{ text: "Reset" }
                        toggle_theme := KitButtonOutline{ text: "Toggle theme" }
                    }

                    // Status telemetry bar (read via makepad-remote semantics)
                    View{
                        width: Fill height: Fit flow: Right align: Align{ y: 0.5 } spacing: 10
                        clip_x: false clip_y: false
                        invoked_status := KitLabelCaption{ text: "Invoked: none (0)" }
                        win_a_status := KitLabelCaption{ text: "WinASaves: 0" }
                        win_b_status := KitLabelCaption{ text: "WinBSaves: 0" }
                        reject_status := KitLabelCaption{ text: "Reject: none" }
                        rec_changes_status := KitLabelCaption{ text: "RecChanges: 0" }
                        echo_status := KitLabelCaption{ text: "Echoes: 0" }
                    }
                    View{
                        width: Fill height: Fit flow: Right align: Align{ y: 0.5 } spacing: 10
                        clip_x: false clip_y: false
                        tb_status := KitLabelCaption{ text: "TB: 4/0" }
                        tabs_status := KitLabelCaption{ text: "Tab: tab-2 (3)" }
                        sb_status := KitLabelCaption{ text: "SB: orders (false)" }
                        sp_status := KitLabelCaption{ text: "SP: 0.40 (240/360) c=0" }
                        bc_status := KitLabelCaption{ text: "BC: none (true)" }
                    }

                    KitDivider{}

                    // Row 1: K-027 Toolbar + K-033 Breadcrumb
                    View{
                        width: Fill height: Fit flow: Right align: Align{ y: 0.5 } spacing: 8
                        clip_x: false clip_y: false
                        tb_main := KitToolbar{
                            width: 440
                            window_id: "win-a"
                            target_id: "table-orders"
                        }
                        tb_narrow_sw := KitSwitchSm{
                            text: "Narrow TB"
                            checked: false
                        }
                        bc_main := KitBreadcrumb{
                            width: 340
                        }
                    }

                    // Row 2: K-028 Tabs + controls
                    View{
                        width: Fill height: Fit flow: Right align: Align{ y: 0.5 } spacing: 8
                        clip_x: false clip_y: false
                        tabs_main := KitTabs{
                            controlled_close: true
                            empty_action_text: "+ New Tab"
                        }
                        reject_dirty_sw := KitSwitchSm{
                            text: "Reject dirty"
                            checked: false
                        }
                        sb_del_btn := KitButtonOutline{
                            height: 28 draw_bg.border_radius: 8.0 text: "Delete SB sel"
                        }
                        sp_tight_sw := KitSwitchSm{
                            text: "Tight mins"
                            checked: false
                        }
                    }

                    // Row 3: K-030 SplitPane containing K-029 Sidebar (first) + B1 Controls (second)
                    sp_main := KitSplitPane{
                        width: 608
                        height: 460
                        ratio: 0.40
                        default_ratio: 0.40
                        min_first_px: 180.0
                        min_second_px: 220.0

                        first: View{
                            width: Fill height: Fill flow: Down
                            clip_x: false clip_y: false
                            sb_main := KitSidebar{
                                header_title: "Datasets"
                            }
                        }

                        second: View{
                            width: Fill height: Fill flow: Down spacing: 10
                            padding: Inset{ left: 10.0 right: 4.0 top: 4.0 bottom: 4.0 }
                            clip_x: false clip_y: false

                            View{
                                width: Fill height: Fit flow: Right align: Align{ y: 0.5 } spacing: 8
                                clip_x: false clip_y: false
                                open_a_btn := KitButton{ text: "Open win-a" }
                                open_b_btn := KitButtonOutline{ text: "Open win-b" }
                                ctx_sw := KitSwitchSm{
                                    text: "Active window: win-b"
                                    checked: false
                                }
                            }

                            inline_editor := KitTextInput{
                                width: Fill
                                a11y_name: "Inline record editor"
                                text: "Order #42 — CJK 中文备注"
                            }

                            rec_palette := KitShortcutRecorder{
                                width: Fill
                                command_id: "workbench.palette"
                                label: "Palette"
                                a11y_name: "Open Command Palette shortcut"
                            }
                            rec_export := KitShortcutRecorder{
                                width: Fill
                                command_id: "data.export"
                                label: "Export CSV"
                                a11y_name: "Export CSV shortcut"
                            }
                            rec_disabled := KitShortcutRecorder{
                                width: Fill
                                enabled: false
                                command_id: "data.purge"
                                label: "Purge (Locked)"
                                a11y_name: "Disabled purge shortcut"
                            }
                        }
                    }

                    cmd_palette := KitCommandPalette{
                        placeholder: "Type a command or search (e.g. Save, Export, 导出)…"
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
    active_win_b: bool,
    #[rust]
    save_locked: bool,
    #[rust]
    reject_dirty_close: bool,
    #[rust]
    invoked_count: usize,
    #[rust]
    win_a_saves: usize,
    #[rust]
    win_b_saves: usize,
    #[rust]
    rec_changes: usize,
    #[rust]
    sp_commits: usize,
    #[rust]
    echoes: usize,
    #[rust]
    applying_programmatic: bool,
    #[rust]
    last_invoked: String,
    #[rust]
    last_reject: String,
    #[rust]
    bc_last_nav: String,
}

impl App {
    fn sample_commands() -> Vec<CommandSpec> {
        let save_ch = ShortcutChord::primary_char('s').unwrap();
        let export_ch = ShortcutChord::primary_shift_char('e').unwrap();
        let pal_ch = ShortcutChord::primary_shift_char('p').unwrap();
        let sel_all_ch = ShortcutChord::primary_char('a').unwrap();
        vec![
            CommandSpec::new("file.save", "Save Record (保存记录)")
                .with_group("File")
                .with_keywords("commit persist write 保存")
                .with_shortcut(save_ch)
                .allow_while_editing(true),
            CommandSpec::new("data.export", "Export CSV (导出表格)")
                .with_group("Data")
                .with_keywords("download csv table 导出")
                .with_shortcut(export_ch),
            CommandSpec::new("panel.select_all", "Select All Rows")
                .with_group("Data")
                .with_scope(CommandScope::Panel)
                .with_shortcut(sel_all_ch),
            CommandSpec::new("data.purge", "Purge Audit Trail")
                .with_group("Data")
                .disabled("Read-only view"),
            CommandSpec::new("workbench.palette", "Open Command Palette")
                .with_group("Workbench")
                .with_scope(CommandScope::Global)
                .with_shortcut(pal_ch),
        ]
    }

    fn default_tabs() -> Vec<TabSpec> {
        vec![
            TabSpec::new("tab-1", "query.sql").closable(true),
            TabSpec::new("tab-2", "query.sql")
                .closable(true)
                .dirty(true),
            TabSpec::new("tab-3", "schema.sql").closable(true),
        ]
    }

    fn default_sidebar() -> Vec<SidebarGroup> {
        vec![
            SidebarGroup::new(
                "datasets",
                "Datasets",
                vec![
                    SidebarItem::new("overview", "Overview", WorkbenchIcon::Folder),
                    SidebarItem::new("orders", "Orders", WorkbenchIcon::File).with_badge("42"),
                ],
            )
            .with_fallback("overview"),
            SidebarGroup::new(
                "admin",
                "Admin",
                vec![SidebarItem::new("audit", "Audit", WorkbenchIcon::Info)],
            ),
        ]
    }

    fn long_breadcrumbs() -> Vec<BreadcrumbSegment> {
        (0..20)
            .map(|i| {
                let label = if i == 0 {
                    "Root".to_owned()
                } else if i == 19 {
                    "orders.parquet".to_owned()
                } else if i % 6 == 3 {
                    "配置中心 — 生产集群".to_owned()
                } else {
                    format!("dir-{i}")
                };
                BreadcrumbSegment::new(format!("seg-{i}"), label)
            })
            .collect()
    }

    fn reset_all(&mut self, cx: &mut Cx) {
        self.applying_programmatic = true;
        self.active_win_b = false;
        self.save_locked = false;
        self.reject_dirty_close = false;
        self.invoked_count = 0;
        self.win_a_saves = 0;
        self.win_b_saves = 0;
        self.rec_changes = 0;
        self.sp_commits = 0;
        self.echoes = 0;
        self.last_invoked = "none".to_owned();
        self.last_reject = "none".to_owned();
        self.bc_last_nav = "none".to_owned();

        let save_ch = ShortcutChord::primary_char('s').unwrap();
        let export_ch = ShortcutChord::primary_shift_char('e').unwrap();
        let pal_ch = ShortcutChord::primary_shift_char('p').unwrap();

        let pal = self.ui.kit_command_palette(cx, ids!(cmd_palette));
        pal.close(cx);
        pal.set_platform_style(cx, PlatformStyle::Apple);
        pal.set_commands(cx, Self::sample_commands());
        pal.bind_window_shortcut("win-a", save_ch, "file.save", "table-orders");
        pal.bind_window_shortcut("win-b", save_ch, "file.save", "table-audit");
        let reg = pal.registry();

        let rec_pal = self.ui.kit_shortcut_recorder(cx, ids!(rec_palette));
        rec_pal.cancel_recording(cx);
        rec_pal.set_platform_style(cx, PlatformStyle::Apple);
        rec_pal.set_registry(Some(reg.clone()));
        rec_pal.set_bindings(cx, "workbench.palette", Some(pal_ch), Some(pal_ch));

        let rec_exp = self.ui.kit_shortcut_recorder(cx, ids!(rec_export));
        rec_exp.cancel_recording(cx);
        rec_exp.set_platform_style(cx, PlatformStyle::Apple);
        rec_exp.set_registry(Some(reg.clone()));
        rec_exp.set_bindings(cx, "data.export", Some(export_ch), Some(export_ch));

        self.ui
            .kit_shortcut_recorder(cx, ids!(rec_disabled))
            .set_platform_style(cx, PlatformStyle::Apple);

        // B2 controls
        let mut tb_reg = CommandRegistry::new();
        tb_reg.set_commands(vec![
            CommandSpec::new("file.save", "Save"),
            CommandSpec::new("data.export", "Export CSV"),
            CommandSpec::new("panel.select_all", "Select All"),
            CommandSpec::new("data.purge", "Purge").disabled("Read-only view"),
        ]);
        let tb = self.ui.kit_toolbar(cx, ids!(tb_main));
        tb.set_width_limit(cx, Some(440.0));
        tb.set_commands_and_entries(
            cx,
            tb_reg,
            vec![
                ToolbarEntry::primary("file.save"),
                ToolbarEntry::separator(),
                ToolbarEntry::secondary("data.export", 1),
                ToolbarEntry::secondary("panel.select_all", 2),
                ToolbarEntry::secondary("data.purge", 3),
            ],
        );

        let tabs = self.ui.kit_tabs(cx, ids!(tabs_main));
        tabs.set_tabs(cx, Self::default_tabs());
        let _ = tabs.set_active_id(cx, Some("tab-2"));

        let sb = self.ui.kit_sidebar(cx, ids!(sb_main));
        sb.set_collapsed(cx, false);
        sb.set_groups(cx, Self::default_sidebar());
        let _ = sb.set_selected_id(cx, Some("orders"));

        let sp = self.ui.kit_split_pane(cx, ids!(sp_main));
        sp.set_constraints(cx, 180.0, 220.0);
        sp.set_ratio(cx, 0.40);

        let bc = self.ui.kit_breadcrumb(cx, ids!(bc_main));
        bc.set_width_limit(cx, Some(340.0));
        bc.set_segments(cx, Self::long_breadcrumbs());

        self.ui.kit_switch(cx, ids!(ctx_sw)).set_checked(cx, false);
        self.ui
            .kit_switch(cx, ids!(tb_narrow_sw))
            .set_checked(cx, false);
        self.ui
            .kit_switch(cx, ids!(reject_dirty_sw))
            .set_checked(cx, false);
        self.ui
            .kit_switch(cx, ids!(sp_tight_sw))
            .set_checked(cx, false);
        self.ui
            .kit_text_input(cx, ids!(inline_editor))
            .set_text_reset(cx, "Order #42 — CJK 中文备注");

        self.applying_programmatic = false;
        self.sync_status(cx);
    }

    fn sync_status(&self, cx: &mut Cx) {
        self.ui.label(cx, ids!(invoked_status)).set_text(
            cx,
            &format!("Invoked: {} ({})", self.last_invoked, self.invoked_count),
        );
        self.ui
            .label(cx, ids!(win_a_status))
            .set_text(cx, &format!("WinASaves: {}", self.win_a_saves));
        self.ui
            .label(cx, ids!(win_b_status))
            .set_text(cx, &format!("WinBSaves: {}", self.win_b_saves));
        self.ui
            .label(cx, ids!(reject_status))
            .set_text(cx, &format!("Reject: {}", self.last_reject));
        self.ui
            .label(cx, ids!(rec_changes_status))
            .set_text(cx, &format!("RecChanges: {}", self.rec_changes));
        self.ui
            .label(cx, ids!(echo_status))
            .set_text(cx, &format!("Echoes: {}", self.echoes));

        let tb = self.ui.kit_toolbar(cx, ids!(tb_main));
        self.ui.label(cx, ids!(tb_status)).set_text(
            cx,
            &format!(
                "TB: {}/{}",
                tb.inline_command_ids().len(),
                tb.overflow_command_ids().len()
            ),
        );
        let tabs = self.ui.kit_tabs(cx, ids!(tabs_main));
        self.ui.label(cx, ids!(tabs_status)).set_text(
            cx,
            &format!(
                "Tab: {} ({})",
                tabs.active_id().unwrap_or_else(|| "empty".to_owned()),
                tabs.tab_ids().len()
            ),
        );
        let sb = self.ui.kit_sidebar(cx, ids!(sb_main));
        self.ui.label(cx, ids!(sb_status)).set_text(
            cx,
            &format!(
                "SB: {} ({})",
                sb.selected_id().unwrap_or_else(|| "none".to_owned()),
                sb.is_collapsed()
            ),
        );
        let sp = self.ui.kit_split_pane(cx, ids!(sp_main));
        let (fpx, spx) = sp.last_layout().map_or((240, 360), |l| {
            (l.first_px.round() as i32, l.second_px.round() as i32)
        });
        self.ui.label(cx, ids!(sp_status)).set_text(
            cx,
            &format!(
                "SP: {:.2} ({fpx}/{spx}) c={}",
                sp.active_ratio(),
                self.sp_commits
            ),
        );
        let bc = self.ui.kit_breadcrumb(cx, ids!(bc_main));
        self.ui.label(cx, ids!(bc_status)).set_text(
            cx,
            &format!(
                "BC: {} ({})",
                self.bc_last_nav,
                bc.has_collapsed_ancestors()
            ),
        );
    }

    fn record_invoke(&mut self, cx: &mut Cx, inv: CommandInvoke) {
        if inv.command_id == "workbench.palette" {
            let (wid, tid) = self.active_context();
            self.ui
                .kit_command_palette(cx, ids!(cmd_palette))
                .open(cx, wid, tid);
        }
        self.invoked_count += 1;
        if inv.command_id == "file.save" {
            if inv.window_id == "win-a" {
                self.win_a_saves += 1;
            } else if inv.window_id == "win-b" {
                self.win_b_saves += 1;
            }
        }
        self.last_invoked = format!("{}@{}:{}", inv.command_id, inv.window_id, inv.target_id);
        self.sync_status(cx);
    }

    fn record_reject(&mut self, cx: &mut Cx, rej: CommandReject) {
        self.last_reject = match rej {
            CommandReject::Disabled { command_id, .. } => format!("Disabled({command_id})"),
            CommandReject::Hidden(id) => format!("Hidden({id})"),
            CommandReject::UnknownCommand(id) => format!("Unknown({id})"),
            CommandReject::BlockedByIme => "BlockedByIme".to_owned(),
            CommandReject::BlockedByRecorder => "BlockedByRecorder".to_owned(),
            CommandReject::YieldedToTextEditor => "YieldedToTextEditor".to_owned(),
            CommandReject::NoMatchingShortcut => "NoMatchingShortcut".to_owned(),
        };
        self.sync_status(cx);
    }

    fn active_context(&self) -> (&'static str, &'static str) {
        if self.active_win_b {
            ("win-b", "table-audit")
        } else {
            ("win-a", "table-orders")
        }
    }
}

impl MatchEvent for App {
    fn handle_actions(&mut self, cx: &mut Cx, actions: &Actions) {
        if self.applying_programmatic {
            if self
                .ui
                .kit_shortcut_recorder(cx, ids!(rec_palette))
                .changed(actions)
                .is_some()
                || self
                    .ui
                    .kit_shortcut_recorder(cx, ids!(rec_export))
                    .changed(actions)
                    .is_some()
                || self
                    .ui
                    .kit_tabs(cx, ids!(tabs_main))
                    .activated(actions)
                    .is_some()
                || self
                    .ui
                    .kit_sidebar(cx, ids!(sb_main))
                    .selected(actions)
                    .is_some()
                || self
                    .ui
                    .kit_split_pane(cx, ids!(sp_main))
                    .committed(actions)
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
                .kit_shortcut_recorder(cx, ids!(rec_palette))
                .changed(&check_acts)
                .is_some()
                || self
                    .ui
                    .kit_shortcut_recorder(cx, ids!(rec_export))
                    .changed(&check_acts)
                    .is_some()
                || self
                    .ui
                    .kit_tabs(cx, ids!(tabs_main))
                    .activated(&check_acts)
                    .is_some()
                || self
                    .ui
                    .kit_sidebar(cx, ids!(sb_main))
                    .selected(&check_acts)
                    .is_some()
                || self
                    .ui
                    .kit_split_pane(cx, ids!(sp_main))
                    .committed(&check_acts)
                    .is_some()
            {
                self.echoes += 1;
                self.sync_status(cx);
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

        // B2 controls
        let tb = self.ui.kit_toolbar(cx, ids!(tb_main));
        if let Some(narrow) = self.ui.kit_switch(cx, ids!(tb_narrow_sw)).changed(actions) {
            tb.set_width_limit(cx, Some(if narrow { 104.0 } else { 440.0 }));
            self.sync_status(cx);
            return;
        }
        if let Some(inv) = tb.invoked(actions) {
            self.record_invoke(cx, inv);
            return;
        }
        if let Some(rej) = tb.rejected(actions) {
            self.record_reject(cx, rej);
            return;
        }

        let tabs = self.ui.kit_tabs(cx, ids!(tabs_main));
        if let Some(rej_dirty) = self
            .ui
            .kit_switch(cx, ids!(reject_dirty_sw))
            .changed(actions)
        {
            self.reject_dirty_close = rej_dirty;
            self.sync_status(cx);
            return;
        }
        if tabs.empty_action_requested(actions) {
            tabs.set_tabs(
                cx,
                vec![TabSpec::new("tab-new", "new_query.sql").closable(true)],
            );
            self.sync_status(cx);
            return;
        }
        if let Some(close_id) = tabs.close_requested(actions) {
            if self.reject_dirty_close && close_id == "tab-2" {
                self.last_reject = "DirtyTabCloseRejected".to_owned();
                self.sync_status(cx);
                return;
            }
            let _ = tabs.confirm_close(cx, &close_id);
            self.sync_status(cx);
            return;
        }
        if tabs.activated(actions).is_some() || tabs.reordered(actions).is_some() {
            self.sync_status(cx);
            return;
        }

        let sb = self.ui.kit_sidebar(cx, ids!(sb_main));
        if self.ui.button(cx, ids!(sb_del_btn)).clicked(actions) {
            if let Some(cur) = sb.selected_id() {
                let _ = sb.remove_item(cx, &cur);
                self.sync_status(cx);
            }
            return;
        }
        if sb.selected(actions).is_some() || sb.collapsed_changed(actions).is_some() {
            self.sync_status(cx);
            return;
        }

        let sp = self.ui.kit_split_pane(cx, ids!(sp_main));
        if let Some(tight) = self.ui.kit_switch(cx, ids!(sp_tight_sw)).changed(actions) {
            if tight {
                sp.set_constraints(cx, 400.0, 320.0);
            } else {
                sp.set_constraints(cx, 180.0, 220.0);
            }
            self.sync_status(cx);
            return;
        }
        if sp.committed(actions).is_some() {
            self.sp_commits += 1;
            self.sync_status(cx);
            return;
        }
        if sp.preview_changed(actions).is_some() || sp.cancelled(actions) {
            self.sync_status(cx);
            return;
        }

        let bc = self.ui.kit_breadcrumb(cx, ids!(bc_main));
        if let Some(nav_id) = bc.navigated(actions) {
            self.bc_last_nav = nav_id;
            self.sync_status(cx);
            return;
        }

        // B1 controls
        let pal = self.ui.kit_command_palette(cx, ids!(cmd_palette));
        if self.ui.button(cx, ids!(open_a_btn)).clicked(actions) {
            pal.open(cx, "win-a", "table-orders");
            return;
        }
        if self.ui.button(cx, ids!(open_b_btn)).clicked(actions) {
            pal.open(cx, "win-b", "table-audit");
            return;
        }
        if let Some(win_b) = self.ui.kit_switch(cx, ids!(ctx_sw)).changed(actions) {
            self.active_win_b = win_b;
            return;
        }
        if let Some(inv) = pal.invoked(actions) {
            self.record_invoke(cx, inv);
            return;
        }
        if let Some(rej) = pal.rejected(actions) {
            self.record_reject(cx, rej);
            return;
        }

        let rec_pal = self.ui.kit_shortcut_recorder(cx, ids!(rec_palette));
        let rec_exp = self.ui.kit_shortcut_recorder(cx, ids!(rec_export));
        if let Some(ch) = rec_pal.changed(actions) {
            self.rec_changes += 1;
            let _ = pal.set_command_shortcut(cx, "workbench.palette", ch);
            let reg = pal.registry();
            rec_pal.set_registry(Some(reg.clone()));
            rec_exp.set_registry(Some(reg));
            self.sync_status(cx);
            return;
        }
        if let Some(ch) = rec_exp.changed(actions) {
            self.rec_changes += 1;
            let _ = pal.set_command_shortcut(cx, "data.export", ch);
            let reg = pal.registry();
            rec_pal.set_registry(Some(reg.clone()));
            rec_exp.set_registry(Some(reg));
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
        if !self.seeded && matches!(event, Event::Startup) {
            self.seeded = true;
            self.reset_all(cx);
        }

        if let Event::KeyDown(ke) = event {
            if !ke.is_repeat && ke.key_code == KeyCode::F2 {
                self.save_locked = !self.save_locked;
                let pal = self.ui.kit_command_palette(cx, ids!(cmd_palette));
                let _ = pal.set_command_enabled(
                    cx,
                    "file.save",
                    !self.save_locked,
                    self.save_locked.then(|| "Sync in progress".to_owned()),
                );
                let reg = pal.registry();
                self.ui
                    .kit_shortcut_recorder(cx, ids!(rec_palette))
                    .set_registry(Some(reg.clone()));
                self.ui
                    .kit_shortcut_recorder(cx, ids!(rec_export))
                    .set_registry(Some(reg));
                return;
            }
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

        let rec_active = self
            .ui
            .kit_shortcut_recorder(cx, ids!(rec_palette))
            .is_capturing()
            || self
                .ui
                .kit_shortcut_recorder(cx, ids!(rec_export))
                .is_capturing();
        let pal = self.ui.kit_command_palette(cx, ids!(cmd_palette));
        let (wid, tid) = self.active_context();
        if let Some(res) = pal.resolve_key_shortcut(cx, event, wid, tid, rec_active) {
            match res {
                Ok(inv) => {
                    self.record_invoke(cx, inv);
                    return;
                }
                Err(CommandReject::BlockedByRecorder) => {
                    self.record_reject(cx, CommandReject::BlockedByRecorder);
                }
                Err(CommandReject::NoMatchingShortcut) => {}
                Err(other) => {
                    self.record_reject(cx, other);
                }
            }
        }

        self.match_event(cx, event);
        self.ui.handle_event(cx, event, &mut Scope::empty());
        // Keep SplitPane live layout readout synced after first draw
        if matches!(event, Event::NextFrame(_)) {
            self.sync_status(cx);
        }
    }
}
