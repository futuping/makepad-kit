//! Documentation pages and interactive state for optional `workbench` components
//! (`K-031 KitCommandPalette`, `K-032 KitShortcutRecorder`).
use makepad_kit::prelude::*;

#[cfg(feature = "workbench")]
script_mod! {
    use mod.prelude.widgets.*
    use mod.widgets.*
    use mod.kit.*
    use mod.web.*
    use mod.web_ui.*

    // K-031 CommandPalette (`command-palette/default`, `command-palette/scope-conflict`)
    mod.web_pages.CommandPalettePage = FlowView{
        width: Fill height: Fit flow: Down spacing: 22

        ShowcaseFigure{
            PreviewStage{
                FlowView{
                    width: 480 height: Fit flow: Down spacing: 12
                    FlowView{
                        width: Fill height: Fit flow: Right align: Align{ y: 0.5 } spacing: 8
                        cpal_open_a_btn := KitButton{
                            text: "Open Palette (win-a)"
                        }
                        cpal_open_b_btn := KitButtonOutline{
                            text: "Open Palette (win-b)"
                        }
                        cpal_platform_sw := KitSwitchSm{
                            text: "Windows/Linux labels"
                            checked: false
                        }
                    }
                    cpal_hero_status := KitLabelCaption{
                        text: "command-palette/default · Press ⇧⌘P or click Open · Invoked: none (0)"
                    }
                }
            }
            CodeTray{
                CodeNums{ text: " 1\n 2\n 3\n 4\n 5\n 6\n 7\n 8\n 9" }
                CodeBody{
                    text: "// Cargo.toml: makepad-kit = { ..., features = [\"workbench\"] }\nuse mod.kit.*\n\npalette := KitCommandPalette{\n    placeholder: \"Type a command or search…\"\n}\n// Open scoped to the active window and target entity:\npalette.open(cx, \"win-a\", \"table-orders\");\n// Emits unified CommandInvoke { command_id, target_id, window_id }"
                }
            }
        }

        H2{ text: "Window Scope, Text-Editor Priority & Disabled Guard" }
        BodyCopy{
            text: "Two windows can bind the same `⌘S` / `Ctrl+S` shortcut to distinct targets (`win-a -> table-orders` vs `win-b -> table-audit`). When focus sits inside a text input, `Panel`-scoped commands yield to the editor while `TextEditor` / `Window` commands remain active. Disabling a command after it is highlighted blocks execution without closing the palette."
        }
        ShowcaseFigure{
            PreviewStage{
                FlowView{
                    width: 480 height: Fit flow: Down spacing: 12
                    cpal_editor_inp := KitTextInput{
                        width: Fill
                        a11y_name: "Scope test editor"
                        text: "Focus here: Panel delete yields to editor; Save stays active"
                    }
                    FlowView{
                        width: Fill height: Fit flow: Right align: Align{ y: 0.5 } spacing: 8
                        cpal_fire_save_a_btn := KitButtonOutline{
                            height: 28
                            draw_bg.border_radius: 8.0
                            text: "Trigger Cmd+S in win-a"
                        }
                        cpal_fire_save_b_btn := KitButtonOutline{
                            height: 28
                            draw_bg.border_radius: 8.0
                            text: "Trigger Cmd+S in win-b"
                        }
                        cpal_lock_save_sw := KitSwitchSm{
                            text: "Disable Save Record"
                            checked: false
                        }
                    }
                    cpal_scope_status := KitLabelCaption{
                        text: "command-palette/scope-conflict · win-a: 0 · win-b: 0 · Rejected: none"
                    }
                }
            }
            CodeTray{
                CodeNums{ text: " 1\n 2\n 3\n 4\n 5" }
                CodeBody{
                    text: "palette.bind_window_shortcut(\"win-a\", save_chord, \"file.save\", \"table-orders\");\npalette.bind_window_shortcut(\"win-b\", save_chord, \"file.save\", \"table-audit\");\nif let Some(res) = palette.resolve_key_shortcut(cx, event, win_id, target_id, recorder.is_capturing()) {\n    // Ok(CommandInvoke) or Err(CommandReject)\n}"
                }
            }
        }
    }

    // K-032 ShortcutRecorder (`shortcut-recorder/default`, `shortcut-recorder/record-cancel`)
    mod.web_pages.ShortcutRecorderPage = FlowView{
        width: Fill height: Fit flow: Down spacing: 22

        ShowcaseFigure{
            PreviewStage{
                FlowView{
                    width: 480 height: Fit flow: Down spacing: 12
                    srec_hero := KitShortcutRecorder{
                        width: Fill
                        command_id: "workbench.palette"
                        label: "Open Command Palette"
                        a11y_name: "Open Command Palette shortcut"
                    }
                    FlowView{
                        width: Fill height: Fit flow: Right align: Align{ y: 0.5 } spacing: 10
                        srec_platform_sw := KitSwitchSm{
                            text: "Standard (Ctrl+Shift)"
                            checked: false
                        }
                        srec_disabled_sw := KitSwitchSm{
                            text: "Disabled"
                            checked: false
                        }
                    }
                    srec_hero_status := KitLabelCaption{
                        text: "shortcut-recorder/default · Binding: ⇧⌘P · Changes: 0"
                    }
                }
            }
            CodeTray{
                CodeNums{ text: " 1\n 2\n 3\n 4\n 5\n 6\n 7" }
                CodeBody{
                    text: "// Cargo.toml: makepad-kit = { ..., features = [\"workbench\"] }\nuse mod.kit.*\n\nrecorder := KitShortcutRecorder{\n    command_id: \"workbench.palette\"\n    label: \"Open Command Palette\"\n}"
                }
            }
        }

        H2{ text: "Conflict Resolution, Cancel, Clear & Default" }
        BodyCopy{
            text: "While `KitShortcutRecorder` is actively recording (`shortcut-recorder/record-cancel`), pressing `⌘S` / `Ctrl+S` never fires the underlying Save command (`Saves: 0`). Instead, it flags the conflict with `Save Record` and lets the user choose `Override`, `Retry`, or `Cancel` (`Escape` or blur)."
        }
        ShowcaseFigure{
            PreviewStage{
                FlowView{
                    width: 480 height: Fit flow: Down spacing: 12
                    srec_conflict := KitShortcutRecorder{
                        width: Fill
                        command_id: "data.export"
                        label: "Export CSV"
                        a11y_name: "Export CSV shortcut"
                    }
                    FlowView{
                        width: Fill height: Fit flow: Right align: Align{ y: 0.5 } spacing: 8
                        srec_sim_save_btn := KitButtonOutline{
                            height: 28
                            draw_bg.border_radius: 8.0
                            text: "Record & press Cmd+S"
                        }
                        srec_sim_bare_btn := KitButtonOutline{
                            height: 28
                            draw_bg.border_radius: 8.0
                            text: "Test bare 'K'"
                        }
                    }
                    srec_conflict_status := KitLabelCaption{
                        text: "shortcut-recorder/record-cancel · Export: ⇧⌘E · Accidental Saves: 0"
                    }
                }
            }
            CodeTray{
                CodeNums{ text: " 1\n 2\n 3\n 4\n 5\n 6" }
                CodeBody{
                    text: "recorder.set_registry(Some(palette.registry()));\nif let Some(conflict) = recorder.conflict_detected(actions) {\n    // Inline Override / Retry / Cancel actions remain host-auditable\n}\nif let Some(new_chord) = recorder.changed(actions) { /* Option<ShortcutChord> */ }"
                }
            }
        }
    }

    mod.web_pages.WorkbenchModals = FlowView{
        width: 0 height: 0
        wb_cmd_palette := KitCommandPalette{
            placeholder: "Type a command or search (e.g. Save, Export, 保存)…"
        }
    }
}

#[cfg(not(feature = "workbench"))]
script_mod! {
    use mod.prelude.widgets.*
    use mod.widgets.*

    mod.web_pages.CommandPalettePage = View{ visible: false }
    mod.web_pages.ShortcutRecorderPage = View{ visible: false }
    mod.web_pages.WorkbenchModals = View{ visible: false }
}

#[cfg(feature = "workbench")]
#[derive(Default)]
pub struct WorkbenchPagesState {
    invoked_total: usize,
    win_a_saves: usize,
    win_b_saves: usize,
    accidental_saves: usize,
    last_invoked: String,
    last_rejected: String,
    hero_changes: usize,
}

#[cfg(feature = "workbench")]
impl WorkbenchPagesState {
    pub fn sample_commands() -> Vec<CommandSpec> {
        let save_ch = ShortcutChord::primary_char('s').unwrap();
        let export_ch = ShortcutChord::primary_shift_char('e').unwrap();
        let pal_ch = ShortcutChord::primary_shift_char('p').unwrap();
        let del_ch = ShortcutChord::primary_char('d').unwrap();
        vec![
            CommandSpec::new("file.save", "Save Record (保存记录)")
                .with_group("File")
                .with_keywords("commit persist write 保存 存储")
                .with_shortcut(save_ch)
                .allow_while_editing(true),
            CommandSpec::new("file.reload", "Reload Snapshot (重新加载)")
                .with_group("File")
                .with_keywords("refresh revert 刷新"),
            CommandSpec::new("data.export", "Export CSV (导出表格)")
                .with_group("Data")
                .with_keywords("download table csv 导出")
                .with_shortcut(export_ch),
            CommandSpec::new("panel.duplicate", "Duplicate Selected Row")
                .with_group("Data")
                .with_scope(CommandScope::Panel)
                .with_shortcut(del_ch),
            CommandSpec::new("data.purge", "Purge Audit Trail")
                .with_group("Data")
                .disabled("Admin role required"),
            CommandSpec::new("workbench.palette", "Open Command Palette")
                .with_group("Workbench")
                .with_scope(CommandScope::Global)
                .with_shortcut(pal_ch),
        ]
    }

    pub fn init(&mut self, cx: &mut Cx, ui: &WidgetRef) {
        let save_ch = ShortcutChord::primary_char('s').unwrap();
        let export_ch = ShortcutChord::primary_shift_char('e').unwrap();
        let pal_ch = ShortcutChord::primary_shift_char('p').unwrap();

        let pal = ui.kit_command_palette(cx, ids!(wb_cmd_palette));
        pal.set_platform_style(cx, PlatformStyle::Apple);
        pal.set_commands(cx, Self::sample_commands());
        pal.bind_window_shortcut("win-a", save_ch, "file.save", "table-orders");
        pal.bind_window_shortcut("win-b", save_ch, "file.save", "table-audit");
        let reg = pal.registry();

        let srec_hero = ui.kit_shortcut_recorder(cx, ids!(srec_hero));
        srec_hero.set_platform_style(cx, PlatformStyle::Apple);
        srec_hero.set_registry(Some(reg.clone()));
        srec_hero.set_bindings(cx, "workbench.palette", Some(pal_ch), Some(pal_ch));

        let srec_conf = ui.kit_shortcut_recorder(cx, ids!(srec_conflict));
        srec_conf.set_platform_style(cx, PlatformStyle::Apple);
        srec_conf.set_registry(Some(reg));
        srec_conf.set_bindings(cx, "data.export", Some(export_ch), Some(export_ch));

        self.last_invoked = "none".to_owned();
        self.last_rejected = "none".to_owned();
    }

    pub fn is_capturing_keys(&self, cx: &mut Cx, ui: &WidgetRef) -> bool {
        ui.kit_command_palette(cx, ids!(wb_cmd_palette)).is_open()
            || ui.kit_shortcut_recorder(cx, ids!(srec_hero)).is_capturing()
            || ui
                .kit_shortcut_recorder(cx, ids!(srec_conflict))
                .is_capturing()
    }

    pub fn handle_key_event(&mut self, cx: &mut Cx, ui: &WidgetRef, event: &Event) -> bool {
        let Event::KeyDown(ke) = event else {
            return false;
        };
        if ke.is_repeat {
            return false;
        }
        // `⇧⌘P` / `Ctrl+Shift+P` opens the workbench command palette when not recording!
        let rec_active = ui.kit_shortcut_recorder(cx, ids!(srec_hero)).is_capturing()
            || ui
                .kit_shortcut_recorder(cx, ids!(srec_conflict))
                .is_capturing();
        if rec_active {
            // Confirm `⌘S` during active recording does NOT trigger accidental save!
            if ke.key_code == KeyCode::KeyS && (ke.modifiers.logo || ke.modifiers.control) {
                let pal = ui.kit_command_palette(cx, ids!(wb_cmd_palette));
                if let Some(Ok(_)) =
                    pal.resolve_key_shortcut(cx, event, "win-a", "table-orders", true)
                {
                    self.accidental_saves += 1;
                }
                self.refresh_labels(cx, ui);
            }
            return false;
        }
        if ke.key_code == KeyCode::KeyP
            && ke.modifiers.shift
            && (ke.modifiers.logo || ke.modifiers.control)
        {
            let pal = ui.kit_command_palette(cx, ids!(wb_cmd_palette));
            if !pal.is_open() {
                pal.open(cx, "win-a", "table-orders");
                return true;
            }
        }
        false
    }

    fn refresh_labels(&self, cx: &mut Cx, ui: &WidgetRef) {
        ui.label(cx, ids!(cpal_hero_status)).set_text(
            cx,
            &format!(
                "command-palette/default · Invoked: {} ({})",
                self.last_invoked, self.invoked_total
            ),
        );
        ui.label(cx, ids!(cpal_scope_status)).set_text(
            cx,
            &format!(
                "command-palette/scope-conflict · win-a: {} · win-b: {} · Rejected: {}",
                self.win_a_saves, self.win_b_saves, self.last_rejected
            ),
        );
        let hero_txt = ui.kit_shortcut_recorder(cx, ids!(srec_hero)).display_text();
        ui.label(cx, ids!(srec_hero_status)).set_text(
            cx,
            &format!(
                "shortcut-recorder/default · Binding: {} · Changes: {}",
                hero_txt, self.hero_changes
            ),
        );
        let conf_txt = ui
            .kit_shortcut_recorder(cx, ids!(srec_conflict))
            .display_text();
        ui.label(cx, ids!(srec_conflict_status)).set_text(
            cx,
            &format!(
                "shortcut-recorder/record-cancel · Export: {} · Accidental Saves: {}",
                conf_txt, self.accidental_saves
            ),
        );
    }

    pub fn handle_actions(
        &mut self,
        cx: &mut Cx,
        ui: &WidgetRef,
        actions: &Actions,
    ) -> Option<String> {
        let pal = ui.kit_command_palette(cx, ids!(wb_cmd_palette));

        if ui.button(cx, ids!(cpal_open_a_btn)).clicked(actions) {
            pal.open(cx, "win-a", "table-orders");
            return Some("Opened CommandPalette (win-a)".to_owned());
        }
        if ui.button(cx, ids!(cpal_open_b_btn)).clicked(actions) {
            pal.open(cx, "win-b", "table-audit");
            return Some("Opened CommandPalette (win-b)".to_owned());
        }
        if let Some(std_labels) = ui.kit_switch(cx, ids!(cpal_platform_sw)).changed(actions) {
            let style = if std_labels {
                PlatformStyle::Standard
            } else {
                PlatformStyle::Apple
            };
            pal.set_platform_style(cx, style);
            self.refresh_labels(cx, ui);
            return Some(format!("Palette labels -> {style:?}"));
        }
        if let Some(locked) = ui.kit_switch(cx, ids!(cpal_lock_save_sw)).changed(actions) {
            let _ = pal.set_command_enabled(
                cx,
                "file.save",
                !locked,
                locked.then(|| "Locked by host".to_owned()),
            );
            let srec_hero = ui.kit_shortcut_recorder(cx, ids!(srec_hero));
            let srec_conf = ui.kit_shortcut_recorder(cx, ids!(srec_conflict));
            let reg = pal.registry();
            srec_hero.set_registry(Some(reg.clone()));
            srec_conf.set_registry(Some(reg));
            self.refresh_labels(cx, ui);
            return Some(format!("Save Record enabled={}", !locked));
        }
        if ui.button(cx, ids!(cpal_fire_save_a_btn)).clicked(actions)
            || ui.button(cx, ids!(cpal_fire_save_b_btn)).clicked(actions)
        {
            let is_a = ui.button(cx, ids!(cpal_fire_save_a_btn)).clicked(actions);
            let (wid, tid) = if is_a {
                ("win-a", "table-orders")
            } else {
                ("win-b", "table-audit")
            };
            let ev = Event::KeyDown(KeyEvent {
                key_code: KeyCode::KeyS,
                is_repeat: false,
                modifiers: KeyModifiers {
                    logo: true,
                    ..Default::default()
                },
                time: 0.0,
            });
            let rec_active = ui
                .kit_shortcut_recorder(cx, ids!(srec_conflict))
                .is_capturing();
            if let Some(res) = pal.resolve_key_shortcut(cx, &ev, wid, tid, rec_active) {
                match res {
                    Ok(inv) => {
                        self.invoked_total += 1;
                        if inv.window_id == "win-a" {
                            self.win_a_saves += 1;
                        } else {
                            self.win_b_saves += 1;
                        }
                        self.last_invoked =
                            format!("{}@{}:{}", inv.command_id, inv.window_id, inv.target_id);
                    }
                    Err(rej) => {
                        self.last_rejected = format!("{rej:?}");
                    }
                }
            }
            self.refresh_labels(cx, ui);
            return Some(format!("Resolved ⌘S in {wid}"));
        }

        if let Some(inv) = pal.invoked(actions) {
            self.invoked_total += 1;
            if inv.command_id == "file.save" {
                if inv.window_id == "win-a" {
                    self.win_a_saves += 1;
                } else if inv.window_id == "win-b" {
                    self.win_b_saves += 1;
                }
            }
            self.last_invoked = format!("{}@{}:{}", inv.command_id, inv.window_id, inv.target_id);
            self.refresh_labels(cx, ui);
            return Some(format!("Invoked {}", self.last_invoked));
        }
        if let Some(rej) = pal.rejected(actions) {
            self.last_rejected = format!("{rej:?}");
            self.refresh_labels(cx, ui);
            return Some("Command rejected".to_owned());
        }

        // ShortcutRecorder page demos
        let srec_hero = ui.kit_shortcut_recorder(cx, ids!(srec_hero));
        let srec_conf = ui.kit_shortcut_recorder(cx, ids!(srec_conflict));

        if let Some(std_labels) = ui.kit_switch(cx, ids!(srec_platform_sw)).changed(actions) {
            let style = if std_labels {
                PlatformStyle::Standard
            } else {
                PlatformStyle::Apple
            };
            srec_hero.set_platform_style(cx, style);
            srec_conf.set_platform_style(cx, style);
            self.refresh_labels(cx, ui);
            return Some(format!("Recorder style -> {style:?}"));
        }
        if let Some(dis) = ui.kit_switch(cx, ids!(srec_disabled_sw)).changed(actions) {
            srec_hero.set_enabled(cx, !dis);
            self.refresh_labels(cx, ui);
            return Some(format!("Recorder enabled={}", !dis));
        }
        if ui.button(cx, ids!(srec_sim_save_btn)).clicked(actions) {
            srec_conf.start_recording(cx);
            let ev = Event::KeyDown(KeyEvent {
                key_code: KeyCode::KeyS,
                is_repeat: false,
                modifiers: KeyModifiers {
                    logo: true,
                    ..Default::default()
                },
                time: 0.0,
            });
            // Verify CommandRegistry blocks Save while recorder is capturing!
            if let Some(Ok(_)) =
                pal.resolve_key_shortcut(cx, &ev, "win-a", "table-orders", srec_conf.is_capturing())
            {
                self.accidental_saves += 1;
            }
            let sim_acts = cx.capture_actions(|cx| {
                ui.widget(cx, ids!(srec_conflict))
                    .handle_event(cx, &ev, &mut Scope::empty());
            });
            let _ = srec_conf.conflict_detected(&sim_acts);
            self.refresh_labels(cx, ui);
            return Some("Simulated ⌘S conflict during recording (Saves: 0)".to_owned());
        }
        if ui.button(cx, ids!(srec_sim_bare_btn)).clicked(actions) {
            srec_conf.start_recording(cx);
            let ev = Event::KeyDown(KeyEvent {
                key_code: KeyCode::KeyK,
                is_repeat: false,
                modifiers: KeyModifiers::default(),
                time: 0.0,
            });
            let _ = cx.capture_actions(|cx| {
                ui.widget(cx, ids!(srec_conflict))
                    .handle_event(cx, &ev, &mut Scope::empty());
            });
            self.refresh_labels(cx, ui);
            return Some("Rejected bare 'K' (RequiresModifier)".to_owned());
        }

        if let Some(ch) = srec_hero.changed(actions) {
            self.hero_changes += 1;
            let _ = pal.set_command_shortcut(cx, "workbench.palette", ch);
            let reg = pal.registry();
            srec_hero.set_registry(Some(reg.clone()));
            srec_conf.set_registry(Some(reg));
            self.refresh_labels(cx, ui);
            return Some(format!(
                "Updated palette shortcut -> {}",
                srec_hero.display_text()
            ));
        }
        if let Some(ch) = srec_conf.changed(actions) {
            let _ = pal.set_command_shortcut(cx, "data.export", ch);
            let reg = pal.registry();
            srec_hero.set_registry(Some(reg.clone()));
            srec_conf.set_registry(Some(reg));
            self.refresh_labels(cx, ui);
            return Some(format!(
                "Updated export shortcut -> {}",
                srec_conf.display_text()
            ));
        }
        if srec_hero.conflict_detected(actions).is_some()
            || srec_conf.conflict_detected(actions).is_some()
            || srec_hero.cancelled(actions)
            || srec_conf.cancelled(actions)
        {
            self.refresh_labels(cx, ui);
            return Some("Updated shortcut recorder state".to_owned());
        }
        None
    }
}
