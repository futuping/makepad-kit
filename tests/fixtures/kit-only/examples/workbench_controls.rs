//! Standalone external consumer exercising `makepad-kit` `workbench` controls
//! (`K-031 KitCommandPalette`, `K-032 KitShortcutRecorder`).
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
                window.inner_size: vec2(920, 700)
                pass.clear_color: mod.kit.palette.surface
                body +: {
                    padding: 20
                    flow: Down
                    spacing: 14
                    clip_x: false
                    clip_y: false

                    View{
                        width: Fill height: Fit flow: Right align: Align{ y: 0.5 } spacing: 10
                        clip_x: false clip_y: false
                        KitLabelTitle{ text: "Workbench Command & Shortcut Fixture" }
                        View{ width: Fill height: 1 }
                        reset_btn := KitButtonOutline{ text: "Reset" }
                        toggle_theme := KitButtonOutline{ text: "Toggle theme" }
                    }

                    // Status telemetry bar (read via makepad-remote semantics)
                    View{
                        width: Fill height: Fit flow: Right align: Align{ y: 0.5 } spacing: 12
                        clip_x: false clip_y: false
                        invoked_status := KitLabelCaption{ text: "Invoked: none (0)" }
                        win_a_status := KitLabelCaption{ text: "WinASaves: 0" }
                        win_b_status := KitLabelCaption{ text: "WinBSaves: 0" }
                        reject_status := KitLabelCaption{ text: "Reject: none" }
                        rec_changes_status := KitLabelCaption{ text: "RecChanges: 0" }
                        echo_status := KitLabelCaption{ text: "Echoes: 0" }
                    }

                    KitDivider{}

                    // Section 1: CommandPalette & Per-Window Scope / TextEditor Priority
                    KitLabel{ text: "K-031 CommandPalette & Per-Window Shortcut Scope" }
                    View{
                        width: Fill height: Fit flow: Right align: Align{ y: 0.5 } spacing: 8
                        clip_x: false clip_y: false
                        open_a_btn := KitButton{ text: "Open win-a" }
                        open_b_btn := KitButtonOutline{ text: "Open win-b" }
                        ctx_sw := KitSwitchSm{
                            text: "Active window: win-b"
                            checked: false
                        }
                        std_style_sw := KitSwitchSm{
                            text: "Standard labels"
                            checked: false
                        }
                    }

                    inline_editor := KitTextInput{
                        width: 440
                        a11y_name: "Inline record editor"
                        text: "Order #42 — CJK 中文备注"
                    }

                    KitDivider{}

                    // Section 2: ShortcutRecorder (Active, Conflict/Clear/Reset, Disabled)
                    KitLabel{ text: "K-032 ShortcutRecorder" }
                    View{
                        width: 560 height: Fit flow: Down spacing: 10
                        clip_x: false clip_y: false
                        rec_palette := KitShortcutRecorder{
                            width: Fill
                            command_id: "workbench.palette"
                            label: "Open Command Palette"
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
                            label: "Purge Audit (Locked)"
                            a11y_name: "Disabled purge shortcut"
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
    invoked_count: usize,
    #[rust]
    win_a_saves: usize,
    #[rust]
    win_b_saves: usize,
    #[rust]
    rec_changes: usize,
    #[rust]
    echoes: usize,
    #[rust]
    applying_programmatic: bool,
    #[rust]
    last_invoked: String,
    #[rust]
    last_reject: String,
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

    fn reset_all(&mut self, cx: &mut Cx) {
        self.applying_programmatic = true;
        self.active_win_b = false;
        self.save_locked = false;
        self.invoked_count = 0;
        self.win_a_saves = 0;
        self.win_b_saves = 0;
        self.rec_changes = 0;
        self.echoes = 0;
        self.last_invoked = "none".to_owned();
        self.last_reject = "none".to_owned();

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
        rec_exp.set_registry(Some(reg));
        rec_exp.set_bindings(cx, "data.export", Some(export_ch), Some(export_ch));

        let rec_dis = self.ui.kit_shortcut_recorder(cx, ids!(rec_disabled));
        rec_dis.set_platform_style(cx, PlatformStyle::Apple);

        self.ui.kit_switch(cx, ids!(ctx_sw)).set_checked(cx, false);
        self.ui
            .kit_switch(cx, ids!(std_style_sw))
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
        if let Some(std_style) = self.ui.kit_switch(cx, ids!(std_style_sw)).changed(actions) {
            let style = if std_style {
                PlatformStyle::Standard
            } else {
                PlatformStyle::Apple
            };
            pal.set_platform_style(cx, style);
            self.ui
                .kit_shortcut_recorder(cx, ids!(rec_palette))
                .set_platform_style(cx, style);
            self.ui
                .kit_shortcut_recorder(cx, ids!(rec_export))
                .set_platform_style(cx, style);
            self.ui
                .kit_shortcut_recorder(cx, ids!(rec_disabled))
                .set_platform_style(cx, style);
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

        // Test harness keys:
        // - F2 toggles `file.save` enabled/disabled even while CommandPalette is open!
        // - F3 toggles Light/Dark theme even while CommandPalette is open!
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

        // Resolve window-level shortcuts BEFORE widget event dispatch ONLY when palette is closed:
        // Note: if any `KitShortcutRecorder` is capturing, `resolve_key_shortcut` returns
        // `Err(BlockedByRecorder)` so `⌘S` NEVER triggers Save while recording!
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
                    // Record that Save was blocked, then forward event so recorder captures it!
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
    }
}
