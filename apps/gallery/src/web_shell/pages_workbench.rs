//! Documentation pages and interactive state for optional `workbench` components
//! (`K-027 KitToolbar`, `K-028 KitTabs`, `K-029 KitSidebar`, `K-030 KitSplitPane`,
//! `K-031 KitCommandPalette`, `K-032 KitShortcutRecorder`, `K-033 KitBreadcrumb`).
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

    // K-027 Toolbar (`toolbar/default`, `toolbar/overflow`)
    mod.web_pages.ToolbarPage = FlowView{
        width: Fill height: Fit flow: Down spacing: 22

        ShowcaseFigure{
            PreviewStage{
                FlowView{
                    width: 520 height: Fit flow: Down spacing: 12
                    tb_hero := KitToolbar{
                        width: Fill
                        window_id: "win-a"
                        target_id: "table-orders"
                    }
                    FlowView{
                        width: Fill height: Fit flow: Right align: Align{ y: 0.5 } spacing: 8
                        tb_wide_btn := KitButtonOutline{
                            height: 28 draw_bg.border_radius: 8.0 text: "Wide (520px)"
                        }
                        tb_mid_btn := KitButtonOutline{
                            height: 28 draw_bg.border_radius: 8.0 text: "Medium (240px)"
                        }
                        tb_narrow_btn := KitButtonOutline{
                            height: 28 draw_bg.border_radius: 8.0 text: "1-Item (120px)"
                        }
                    }
                    tb_hero_status := KitLabelCaption{
                        text: "toolbar/default · Inline: 4 · Overflow: 0 · Invoked: none (0)"
                    }
                }
            }
            CodeTray{
                CodeNums{ text: " 1\n 2\n 3\n 4\n 5\n 6\n 7\n 8" }
                CodeBody{
                    text: "// Cargo.toml: makepad-kit = { ..., features = [\"workbench\"] }\nuse mod.kit.*\n\ntoolbar := KitToolbar{ window_id: \"win-a\" target_id: \"table-orders\" }\ntoolbar.set_commands_and_entries(cx, registry, vec![\n    ToolbarEntry::primary(\"file.save\"),\n    ToolbarEntry::separator(),\n    ToolbarEntry::secondary(\"data.export\", 1),\n]);"
                }
            }
        }

        H2{ text: "Priority Overflow & Focus Migration" }
        BodyCopy{
            text: "When narrowed down to fit a single action (`toolbar/overflow`), `KitToolbar` collapses lower-priority commands into the `…` overflow menu hosted by resident `KitHost`, preserves disabled reasons, migrates active keyboard focus to `…`, and restores full width without duplicate entries."
        }
    }

    // K-028 Tabs (`tabs/default`, `tabs/close-active`)
    mod.web_pages.TabsPage = FlowView{
        width: Fill height: Fit flow: Down spacing: 22

        ShowcaseFigure{
            PreviewStage{
                FlowView{
                    width: 520 height: Fit flow: Down spacing: 12
                    tabs_hero := KitTabs{
                        controlled_close: true
                        empty_action_text: "+ New SQL Tab"
                    }
                    tabs_line_demo := KitTabsLine{}
                    FlowView{
                        width: Fill height: Fit flow: Right align: Align{ y: 0.5 } spacing: 8
                        tabs_reject_sw := KitSwitchSm{
                            text: "Reject dirty close"
                            checked: false
                        }
                        tabs_reorder_btn := KitButtonOutline{
                            height: 28 draw_bg.border_radius: 8.0 text: "Swap Tab 1 & 2"
                        }
                        tabs_reset_btn := KitButtonOutline{
                            height: 28 draw_bg.border_radius: 8.0 text: "Reset 3 Tabs"
                        }
                    }
                    tabs_hero_status := KitLabelCaption{
                        text: "tabs/default · Active: tab-2 (duplicate 'query.sql' isolated by TabId)"
                    }
                }
            }
            CodeTray{
                CodeNums{ text: " 1\n 2\n 3\n 4\n 5\n 6\n 7\n 8" }
                CodeBody{
                    text: "// Cargo.toml: makepad-kit = { ..., features = [\"workbench\"] }\nuse mod.kit.*\n\ntabs := KitTabs{ controlled_close: true empty_action_text: \"+ New SQL Tab\" }\ntabs.set_tabs(cx, vec![\n    TabSpec::new(\"tab-1\", \"query.sql\").closable(true),\n    TabSpec::new(\"tab-2\", \"query.sql\").closable(true).dirty(true),\n]);"
                }
            }
        }

        H2{ text: "Active Close Neighbor Fallback & Duplicate Titles" }
        BodyCopy{
            text: "Closing the middle active tab (`tabs/close-active`) selects its right enabled neighbor first (else left, else actionable empty state). When `controlled_close: true` rejects a dirty tab close, tab order and `active_id` remain completely untouched."
        }
    }

    // K-029 Sidebar (`sidebar/default`, `sidebar/collapse`)
    mod.web_pages.SidebarPage = FlowView{
        width: Fill height: Fit flow: Down spacing: 22

        ShowcaseFigure{
            PreviewStage{
                FlowView{
                    width: 520 height: Fit flow: Down spacing: 12
                    FlowView{
                        width: Fill height: Fit flow: Right align: Align{ y: 0.0 } spacing: 14
                        sb_hero := KitSidebar{
                            header_title: "Data Studio"
                        }
                        FlowView{
                            width: Fill height: Fit flow: Down spacing: 10
                            sb_toggle_rail_btn := KitButtonOutline{
                                height: 28 draw_bg.border_radius: 8.0 text: "Toggle 48px Rail"
                            }
                            sb_delete_sel_btn := KitButtonOutline{
                                height: 28 draw_bg.border_radius: 8.0 text: "Delete Selected Item"
                            }
                            sb_reset_btn := KitButtonOutline{
                                height: 28 draw_bg.border_radius: 8.0 text: "Reset Sidebar"
                            }
                            sb_hero_status := KitLabelCaption{
                                text: "sidebar/default · Selected: tables · Collapsed: false"
                            }
                        }
                    }
                }
            }
            CodeTray{
                CodeNums{ text: " 1\n 2\n 3\n 4\n 5\n 6\n 7" }
                CodeBody{
                    text: "// Cargo.toml: makepad-kit = { ..., features = [\"workbench\"] }\nuse mod.kit.*\n\nsidebar := KitSidebar{ header_title: \"Data Studio\" }\n// Collapsing groups, collapsing to 48px rail, and theme reload preserve selected_id:\nsidebar.set_collapsed(cx, true);\n// Hovering or focusing rail icons displays accessible tooltips via KitHost."
                }
            }
        }

        H2{ text: "Rail Collapse Tooltips & Deletion Fallback" }
        BodyCopy{
            text: "In `48px` rail mode (`sidebar/collapse`), every navigation button retains its full accessible name (`Group · Label (Badge)`) and `KitHost` tooltip. Deleting the active item falls back deterministically to the group's configured parent/neighbor."
        }
    }

    // K-030 SplitPane (`split-pane/default`, `split-pane/min-constraints`)
    mod.web_pages.SplitPanePage = FlowView{
        width: Fill height: Fit flow: Down spacing: 22

        ShowcaseFigure{
            PreviewStage{
                FlowView{
                    width: 520 height: Fit flow: Down spacing: 12
                    sp_hero := KitSplitPane{
                        width: 500
                        height: 164
                        ratio: 0.38
                        default_ratio: 0.38
                        min_first_px: 130.0
                        min_second_px: 140.0
                        first: RoundedView{
                            width: Fill height: Fill padding: 12
                            draw_bg +: { color: mod.kit.palette.secondary border_radius: 8.0 }
                            KitLabel{ text: "Primary Pane (min 130px)" }
                        }
                        second: RoundedView{
                            width: Fill height: Fill padding: 12
                            draw_bg +: { color: mod.kit.palette.card border_color: mod.kit.palette.card_stroke border_size: 1.0 border_radius: 8.0 }
                            KitLabel{ text: "Secondary Pane (min 140px)" }
                        }
                    }
                    FlowView{
                        width: Fill height: Fit flow: Right align: Align{ y: 0.5 } spacing: 8
                        sp_tight_btn := KitButtonOutline{
                            height: 28 draw_bg.border_radius: 8.0 text: "Tight Mins (360+260 > 492)"
                        }
                        sp_normal_btn := KitButtonOutline{
                            height: 28 draw_bg.border_radius: 8.0 text: "Restore Mins (0px drift)"
                        }
                    }
                    sp_hero_status := KitLabelCaption{
                        text: "split-pane/default · Ratio: 0.38 · Commits: 0"
                    }
                }
            }
            CodeTray{
                CodeNums{ text: " 1\n 2\n 3\n 4\n 5\n 6\n 7\n 8" }
                CodeBody{
                    text: "// Cargo.toml: makepad-kit = { ..., features = [\"workbench\"] }\nuse mod.kit.*\n\nsplit := KitSplitPane{\n    ratio: 0.38 default_ratio: 0.38\n    min_first_px: 130.0 min_second_px: 140.0\n    first: View{ ... } second: View{ ... }\n}"
                }
            }
        }

        H2{ text: "Primary-First Min Clamping & Zero-Drift Ratio" }
        BodyCopy{
            text: "When `min_first_px + min_second_px` exceeds available space (`split-pane/min-constraints`), `KitSplitPane` prioritizes the primary pane without producing negative widths and preserves the underlying relative `ratio` so restoring space accumulates zero drift."
        }
    }

    // K-033 Breadcrumb (`breadcrumb/default`, `breadcrumb/long-path`)
    mod.web_pages.BreadcrumbPage = FlowView{
        width: Fill height: Fit flow: Down spacing: 22

        ShowcaseFigure{
            PreviewStage{
                FlowView{
                    width: 520 height: Fit flow: Down spacing: 12
                    bc_hero := KitBreadcrumb{
                        width: Fill
                    }
                    FlowView{
                        width: Fill height: Fit flow: Right align: Align{ y: 0.5 } spacing: 8
                        bc_short_btn := KitButtonOutline{
                            height: 28 draw_bg.border_radius: 8.0 text: "4-Level Path"
                        }
                        bc_long20_btn := KitButtonOutline{
                            height: 28 draw_bg.border_radius: 8.0 text: "20-Level CJK + Duplicates"
                        }
                    }
                    bc_hero_status := KitLabelCaption{
                        text: "breadcrumb/default · Levels: 20 · Collapsed: true · Navigated: none"
                    }
                }
            }
            CodeTray{
                CodeNums{ text: " 1\n 2\n 3\n 4\n 5\n 6\n 7\n 8" }
                CodeBody{
                    text: "// Cargo.toml: makepad-kit = { ..., features = [\"workbench\"] }\nuse mod.kit.*\n\nbreadcrumb := KitBreadcrumb{ width: Fill }\nbreadcrumb.set_segments(cx, vec![\n    BreadcrumbSegment::new(\"root\", \"Workspace\"),\n    BreadcrumbSegment::new(\"leaf\", \"orders_2026.parquet\"),\n]);"
                }
            }
        }

        H2{ text: "20-Level Middle Collapse & Current-Leaf Guard" }
        BodyCopy{
            text: "Across deep 20-level hierarchies containing duplicate folder names and long CJK labels (`breadcrumb/long-path`), `KitBreadcrumb` keeps the root and current leaf visible, collapses middle ancestors into `KitHost`'s popup menu, blocks reopening the current leaf, and restores focus to `…` on Escape."
        }
    }

    mod.web_pages.WorkbenchModals = FlowView{
        width: 0 height: 0
        wb_cmd_palette := KitCommandPalette{
            placeholder: "Type a command or search (e.g. Save, Reload, Export)…"
        }
    }
}

#[cfg(not(feature = "workbench"))]
script_mod! {
    use mod.prelude.widgets.*
    use mod.widgets.*

    mod.web_pages.BreadcrumbPage = View{ visible: false }
    mod.web_pages.CommandPalettePage = View{ visible: false }
    mod.web_pages.ShortcutRecorderPage = View{ visible: false }
    mod.web_pages.SidebarPage = View{ visible: false }
    mod.web_pages.SplitPanePage = View{ visible: false }
    mod.web_pages.TabsPage = View{ visible: false }
    mod.web_pages.ToolbarPage = View{ visible: false }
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
    tb_invokes: usize,
    tb_last: String,
    tabs_reject_dirty: bool,
    tabs_seq: usize,
    sp_commits: usize,
    bc_last_nav: String,
}

#[cfg(feature = "workbench")]
impl WorkbenchPagesState {
    pub fn sample_commands() -> Vec<CommandSpec> {
        let save_ch = ShortcutChord::primary_char('s').unwrap();
        let export_ch = ShortcutChord::primary_shift_char('e').unwrap();
        let pal_ch = ShortcutChord::primary_shift_char('p').unwrap();
        let del_ch = ShortcutChord::primary_char('d').unwrap();
        vec![
            CommandSpec::new("file.save", "Save Record")
                .with_group("File")
                .with_keywords("commit persist write store")
                .with_shortcut(save_ch)
                .allow_while_editing(true),
            CommandSpec::new("file.reload", "Reload Snapshot")
                .with_group("File")
                .with_keywords("refresh revert sync"),
            CommandSpec::new("data.export", "Export CSV")
                .with_group("Data")
                .with_keywords("download table csv sheet")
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

    fn default_tabs() -> Vec<TabSpec> {
        vec![
            TabSpec::new("tab-1", "query.sql").closable(true),
            TabSpec::new("tab-2", "query.sql")
                .closable(true)
                .dirty(true),
            TabSpec::new("tab-3", "schema.sql").closable(true),
        ]
    }

    fn default_sidebar_groups() -> Vec<SidebarGroup> {
        vec![
            SidebarGroup::new(
                "workspace",
                "Workspace",
                vec![
                    SidebarItem::new("overview", "Overview", WorkbenchIcon::Folder),
                    SidebarItem::new("tables", "Tables", WorkbenchIcon::File).with_badge("12"),
                    SidebarItem::new("queries", "Saved Queries", WorkbenchIcon::Search)
                        .with_badge("4"),
                ],
            )
            .with_fallback("overview"),
            SidebarGroup::new(
                "system",
                "Administration",
                vec![
                    SidebarItem::new("audit", "Audit Trail", WorkbenchIcon::Info),
                    SidebarItem::new("settings", "Settings", WorkbenchIcon::Settings),
                ],
            ),
        ]
    }

    fn long_20_breadcrumbs() -> Vec<BreadcrumbSegment> {
        (0..20)
            .map(|i| {
                let label = if i == 0 {
                    "Workspace".to_owned()
                } else if i == 19 {
                    "orders_2026.parquet".to_owned()
                } else if i % 6 == 3 {
                    "Config Center — Production Cluster".to_owned()
                } else {
                    format!("folder-{i}")
                };
                BreadcrumbSegment::new(format!("seg-{i}"), label)
            })
            .collect()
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
        srec_conf.set_registry(Some(reg.clone()));
        srec_conf.set_bindings(cx, "data.export", Some(export_ch), Some(export_ch));

        // B2 controls initialization
        let mut tb_reg = CommandRegistry::new();
        tb_reg.set_commands(vec![
            CommandSpec::new("file.save", "Save"),
            CommandSpec::new("file.reload", "Reload"),
            CommandSpec::new("data.export", "Export CSV"),
            CommandSpec::new("data.purge", "Purge").disabled("Admin role required"),
        ]);
        ui.kit_toolbar(cx, ids!(tb_hero)).set_commands_and_entries(
            cx,
            tb_reg,
            vec![
                ToolbarEntry::primary("file.save"),
                ToolbarEntry::separator(),
                ToolbarEntry::secondary("file.reload", 1),
                ToolbarEntry::secondary("data.export", 2),
                ToolbarEntry::secondary("data.purge", 3),
            ],
        );

        let tabs = ui.kit_tabs(cx, ids!(tabs_hero));
        tabs.set_tabs(cx, Self::default_tabs());
        let _ = tabs.set_active_id(cx, Some("tab-2"));

        let tabs_line = ui.kit_tabs(cx, ids!(tabs_line_demo));
        tabs_line.set_tabs(
            cx,
            vec![
                TabSpec::new("preview", "Preview"),
                TabSpec::new("schema", "Schema"),
                TabSpec::new("metrics", "Metrics"),
            ],
        );

        let sb = ui.kit_sidebar(cx, ids!(sb_hero));
        sb.set_groups(cx, Self::default_sidebar_groups());
        let _ = sb.set_selected_id(cx, Some("tables"));

        let bc = ui.kit_breadcrumb(cx, ids!(bc_hero));
        bc.set_segments(cx, Self::long_20_breadcrumbs());
        bc.set_width_limit(cx, Some(480.0));

        self.tabs_seq = 3;
        self.last_invoked = "none".to_owned();
        self.last_rejected = "none".to_owned();
        self.tb_last = "none".to_owned();
        self.bc_last_nav = "none".to_owned();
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
        let rec_active = ui.kit_shortcut_recorder(cx, ids!(srec_hero)).is_capturing()
            || ui
                .kit_shortcut_recorder(cx, ids!(srec_conflict))
                .is_capturing();
        if rec_active {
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

        let tb = ui.kit_toolbar(cx, ids!(tb_hero));
        ui.label(cx, ids!(tb_hero_status)).set_text(
            cx,
            &format!(
                "toolbar/overflow · Inline: {} · Overflow: {} · Invoked: {} ({})",
                tb.inline_command_ids().len(),
                tb.overflow_command_ids().len(),
                self.tb_last,
                self.tb_invokes
            ),
        );
        let tabs = ui.kit_tabs(cx, ids!(tabs_hero));
        let act_tab = tabs.active_id().unwrap_or_else(|| "empty".to_owned());
        ui.label(cx, ids!(tabs_hero_status)).set_text(
            cx,
            &format!(
                "tabs/close-active · Active: {} · Count: {} · RejectDirty: {}",
                act_tab,
                tabs.tab_ids().len(),
                self.tabs_reject_dirty
            ),
        );
        let sb = ui.kit_sidebar(cx, ids!(sb_hero));
        ui.label(cx, ids!(sb_hero_status)).set_text(
            cx,
            &format!(
                "sidebar/collapse · Selected: {} · Collapsed: {}",
                sb.selected_id().unwrap_or_else(|| "none".to_owned()),
                sb.is_collapsed()
            ),
        );
        let sp = ui.kit_split_pane(cx, ids!(sp_hero));
        ui.label(cx, ids!(sp_hero_status)).set_text(
            cx,
            &format!(
                "split-pane/min-constraints · Ratio: {:.2} · Commits: {}",
                sp.active_ratio(),
                self.sp_commits
            ),
        );
        let bc = ui.kit_breadcrumb(cx, ids!(bc_hero));
        ui.label(cx, ids!(bc_hero_status)).set_text(
            cx,
            &format!(
                "breadcrumb/long-path · Collapsed: {} · Navigated: {}",
                bc.has_collapsed_ancestors(),
                self.bc_last_nav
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
            return Some(format!("Resolved Cmd+S in {wid}"));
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
            return Some("Simulated Cmd+S conflict during recording (Saves: 0)".to_owned());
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

        // K-027 Toolbar demos
        let tb = ui.kit_toolbar(cx, ids!(tb_hero));
        if ui.button(cx, ids!(tb_wide_btn)).clicked(actions) {
            tb.set_width_limit(cx, None);
            self.refresh_labels(cx, ui);
            return Some("Toolbar restored full width (0 duplicates)".to_owned());
        }
        if ui.button(cx, ids!(tb_mid_btn)).clicked(actions) {
            tb.set_width_limit(cx, Some(240.0));
            self.refresh_labels(cx, ui);
            return Some("Toolbar constrained to 240px".to_owned());
        }
        if ui.button(cx, ids!(tb_narrow_btn)).clicked(actions) {
            tb.set_width_limit(cx, Some(120.0));
            self.refresh_labels(cx, ui);
            return Some("Toolbar constrained to 120px (1 inline + overflow)".to_owned());
        }
        if let Some(inv) = tb.invoked(actions) {
            self.tb_invokes += 1;
            self.tb_last = format!("{}@{}", inv.command_id, inv.target_id);
            self.refresh_labels(cx, ui);
            return Some(format!("Toolbar invoked {}", self.tb_last));
        }

        // K-028 Tabs demos
        let tabs = ui.kit_tabs(cx, ids!(tabs_hero));
        if let Some(rej) = ui.kit_switch(cx, ids!(tabs_reject_sw)).changed(actions) {
            self.tabs_reject_dirty = rej;
            self.refresh_labels(cx, ui);
            return Some(format!("Tabs reject dirty close={rej}"));
        }
        if ui.button(cx, ids!(tabs_reorder_btn)).clicked(actions) {
            let ids_now = tabs.tab_ids();
            if ids_now.len() >= 2 {
                let first = ids_now[0].clone();
                let _ = tabs.reorder(cx, &first, 1);
                self.refresh_labels(cx, ui);
                return Some("Swapped first two tabs (active TabId preserved)".to_owned());
            }
        }
        if ui.button(cx, ids!(tabs_reset_btn)).clicked(actions) {
            tabs.set_tabs(cx, Self::default_tabs());
            let _ = tabs.set_active_id(cx, Some("tab-2"));
            self.refresh_labels(cx, ui);
            return Some("Reset 3 tabs".to_owned());
        }
        if tabs.empty_action_requested(actions) {
            self.tabs_seq += 1;
            let new_id = format!("tab-{}", self.tabs_seq);
            tabs.set_tabs(
                cx,
                vec![TabSpec::new(&new_id, "untitled.sql").closable(true)],
            );
            self.refresh_labels(cx, ui);
            return Some(format!("Created {new_id} from empty state"));
        }
        if let Some(close_id) = tabs.close_requested(actions) {
            if self.tabs_reject_dirty && close_id == "tab-2" {
                self.refresh_labels(cx, ui);
                return Some("Rejected closing dirty tab-2 (order preserved)".to_owned());
            }
            let _ = tabs.confirm_close(cx, &close_id);
            self.refresh_labels(cx, ui);
            return Some(format!("Closed {close_id}"));
        }
        if let Some(act_id) = tabs.activated(actions) {
            self.refresh_labels(cx, ui);
            return Some(format!("Activated {act_id}"));
        }

        // K-029 Sidebar demos
        let sb = ui.kit_sidebar(cx, ids!(sb_hero));
        if ui.button(cx, ids!(sb_toggle_rail_btn)).clicked(actions) {
            let next = !sb.is_collapsed();
            sb.set_collapsed(cx, next);
            self.refresh_labels(cx, ui);
            return Some(format!("Sidebar rail={next}"));
        }
        if ui.button(cx, ids!(sb_delete_sel_btn)).clicked(actions) {
            if let Some(cur) = sb.selected_id() {
                let _ = sb.remove_item(cx, &cur);
                self.refresh_labels(cx, ui);
                return Some(format!("Deleted {cur} -> fell back cleanly"));
            }
        }
        if ui.button(cx, ids!(sb_reset_btn)).clicked(actions) {
            sb.set_groups(cx, Self::default_sidebar_groups());
            let _ = sb.set_selected_id(cx, Some("tables"));
            self.refresh_labels(cx, ui);
            return Some("Reset Sidebar".to_owned());
        }
        if sb.selected(actions).is_some() || sb.collapsed_changed(actions).is_some() {
            self.refresh_labels(cx, ui);
            return Some("Updated Sidebar selection/collapse".to_owned());
        }

        // K-030 SplitPane demos
        let sp = ui.kit_split_pane(cx, ids!(sp_hero));
        if ui.button(cx, ids!(sp_tight_btn)).clicked(actions) {
            sp.set_constraints(cx, 360.0, 260.0);
            self.refresh_labels(cx, ui);
            return Some("Applied tight min constraints (primary prioritized)".to_owned());
        }
        if ui.button(cx, ids!(sp_normal_btn)).clicked(actions) {
            sp.set_constraints(cx, 130.0, 140.0);
            self.refresh_labels(cx, ui);
            return Some("Restored min constraints (0px ratio drift)".to_owned());
        }
        if sp.committed(actions).is_some() {
            self.sp_commits += 1;
            self.refresh_labels(cx, ui);
            return Some(format!("SplitPane committed #{}", self.sp_commits));
        }
        if sp.preview_changed(actions).is_some() || sp.cancelled(actions) {
            self.refresh_labels(cx, ui);
            return None;
        }

        // K-033 Breadcrumb demos
        let bc = ui.kit_breadcrumb(cx, ids!(bc_hero));
        if ui.button(cx, ids!(bc_short_btn)).clicked(actions) {
            bc.set_segments(
                cx,
                vec![
                    BreadcrumbSegment::new("root", "Workspace"),
                    BreadcrumbSegment::new("proj", "Analytics"),
                    BreadcrumbSegment::new("dir", "Schemas"),
                    BreadcrumbSegment::new("leaf", "orders.sql"),
                ],
            );
            self.refresh_labels(cx, ui);
            return Some("Set 4-level breadcrumb path".to_owned());
        }
        if ui.button(cx, ids!(bc_long20_btn)).clicked(actions) {
            bc.set_segments(cx, Self::long_20_breadcrumbs());
            self.refresh_labels(cx, ui);
            return Some("Set 20-level CJK + duplicate breadcrumb path".to_owned());
        }
        if let Some(nav_id) = bc.navigated(actions) {
            self.bc_last_nav = nav_id.clone();
            self.refresh_labels(cx, ui);
            return Some(format!("Breadcrumb navigated -> {nav_id}"));
        }

        None
    }
}
