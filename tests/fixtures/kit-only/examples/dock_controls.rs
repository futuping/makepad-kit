//! Standalone dual-window external consumer exercising `makepad-kit` `dock` controls solo
//! (`--no-default-features --features dock`: `K-040 KitDockLayout` persistence, 6-stage
//! degraded recovery, keyboard `Dock ▾` alternative, and multi-window isolation).
pub use makepad_kit::makepad_widgets;
use makepad_kit::prelude::*;
use std::collections::BTreeMap;

kit_app_main!(App);

script_mod! {
    use mod.prelude.widgets.*
    use mod.kit.*

    startup() do #(App::script_component(vm)){
        ui: Root{
            main_window := Window{
                window.title: "Makepad Kit — Dock Layout Fixture (Window A)"
                window.inner_size: vec2(880, 620)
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
                        KitLabelTitle{ text: "Dock Layout Fixture · Window A" }
                        View{ width: Fill height: 1 }
                        reset_btn := KitButtonOutline{ text: "Reset A" }
                        toggle_theme := KitButtonOutline{ text: "Toggle theme" }
                    }

                    View{
                        width: Fill height: Fit flow: Right align: Align{ y: 0.5 } spacing: 12
                        clip_x: false clip_y: false
                        dock_a_status := KitLabelCaption{ text: "DockA: groups=2 prim=true deg=false raw=false" }
                        dock_b_mirror := KitLabelCaption{ text: "WinBGroups: 2" }
                    }

                    KitDivider{}

                    View{
                        width: Fill height: Fit flow: Right align: Align{ y: 0.5 } spacing: 6
                        clip_x: false clip_y: false
                        split_a_btn := KitButtonOutline{
                            height: 28 draw_bg.border_radius: 8.0 text: "Split Table Bottom"
                        }
                        merge_a_btn := KitButtonOutline{
                            height: 28 draw_bg.border_radius: 8.0 text: "Re-Dock Tab"
                        }
                        save_reopen_btn := KitButtonOutline{
                            height: 28 draw_bg.border_radius: 8.0 text: "Save+Reopen"
                        }
                        missing_plug_btn := KitButtonOutline{
                            height: 28 draw_bg.border_radius: 8.0 text: "Missing Plugin"
                        }
                        legacy_bad_btn := KitButtonOutline{
                            height: 28 draw_bg.border_radius: 8.0 text: "Legacy+BadRatio"
                        }
                        split_b_btn := KitButtonOutline{
                            height: 28 draw_bg.border_radius: 8.0 text: "Split Win B"
                        }
                    }

                    dock_a := KitDockLayout{
                        width: Fill
                        height: 452
                        window_id: "win-a"
                        a11y_name: "Primary dock layout"
                        panel_0_id: "editor"
                        panel_0: View{
                            width: Fill height: Fill flow: Down spacing: 8
                            clip_x: false clip_y: false
                            KitLabel{ text: "Core SQL Workspace (Primary Panel)" }
                            ed_a_input := KitTextInput{
                                width: 320
                                a11y_name: "Window A SQL query"
                                text: "SELECT id, status FROM shards WHERE active = true;"
                            }
                        }
                    }

                    host_a := KitHost{}
                }
            }

            aux_window := Window{
                window.title: "Makepad Kit — Dock Layout Fixture (Window B)"
                window.inner_size: vec2(620, 440)
                pass.clear_color: mod.kit.palette.surface
                body +: {
                    padding: 14
                    flow: Down
                    spacing: 8
                    clip_x: false
                    clip_y: false

                    KitLabelTitle{ text: "Secondary Workspace · Window B (Isolated)" }
                    dock_b_status := KitLabelCaption{ text: "DockB: groups=2 prim=true" }

                    dock_b := KitDockLayout{
                        width: Fill
                        height: 330
                        window_id: "win-b"
                        a11y_name: "Secondary dock layout"
                    }

                    host_b := KitHost{}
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
    saved_json_a: String,
    #[rust]
    raw_preserved_a: bool,
}

impl App {
    fn base_panels() -> Vec<DockPanelSpec> {
        vec![
            DockPanelSpec::new("files", "Explorer").with_subtitle("Schema tree (`files`)."),
            DockPanelSpec::new("editor", "SQL Editor")
                .with_subtitle("Primary core editor (`editor`).")
                .pinned_primary(),
            DockPanelSpec::new("table", "Results").with_subtitle("Query results (`table`)."),
            DockPanelSpec::new("inspector", "Details")
                .with_subtitle("Record metadata (`inspector`)."),
        ]
    }

    fn default_tree() -> DockNode {
        DockNode::split(
            DockAxis::Horizontal,
            0.26,
            DockNode::tabs(vec!["files"], "files"),
            DockNode::tabs(vec!["editor", "table", "inspector"], "editor"),
        )
    }

    fn init_both(&mut self, cx: &mut Cx) {
        let mut mig = BTreeMap::new();
        mig.insert("legacy_files".to_owned(), "files".to_owned());

        let dock_a = self.ui.kit_dock_layout(cx, ids!(dock_a));
        dock_a.set_key_migrations(mig.clone());
        dock_a.configure(cx, Self::base_panels(), "editor", Self::default_tree());
        self.saved_json_a = dock_a.to_json_pretty();
        self.raw_preserved_a = false;

        let dock_b = self.ui.kit_dock_layout(cx, ids!(dock_b));
        dock_b.set_key_migrations(mig);
        dock_b.configure(cx, Self::base_panels(), "editor", Self::default_tree());

        self.sync_status(cx);
    }

    fn sync_status(&self, cx: &mut Cx) {
        let dock_a = self.ui.kit_dock_layout(cx, ids!(dock_a));
        let ga = dock_a.groups();
        let prim_a = ga.iter().any(|g| g.tabs.iter().any(|t| t == "editor"));
        let deg_a = dock_a.last_recovery().is_some_and(|r| r.degraded);
        self.ui.label(cx, ids!(dock_a_status)).set_text(
            cx,
            &format!(
                "DockA: groups={} prim={prim_a} deg={deg_a} raw={}",
                ga.len(),
                self.raw_preserved_a
            ),
        );

        let dock_b = self.ui.kit_dock_layout(cx, ids!(dock_b));
        let gb = dock_b.groups();
        let prim_b = gb.iter().any(|g| g.tabs.iter().any(|t| t == "editor"));
        self.ui
            .label(cx, ids!(dock_b_mirror))
            .set_text(cx, &format!("WinBGroups: {}", gb.len()));
        self.ui
            .label(cx, ids!(dock_b_status))
            .set_text(cx, &format!("DockB: groups={} prim={prim_b}", gb.len()));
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

        let dock_a = self.ui.kit_dock_layout(cx, ids!(dock_a));
        let dock_b = self.ui.kit_dock_layout(cx, ids!(dock_b));

        if self.ui.button(cx, ids!(reset_btn)).clicked(actions) {
            self.saved_json_a = dock_a.reset_to_default(cx);
            self.raw_preserved_a = false;
            self.sync_status(cx);
            return;
        }
        if self.ui.button(cx, ids!(split_b_btn)).clicked(actions) {
            let _ = dock_b.move_panel(cx, "table", "root.1", DockDropZone::Bottom, 0.38);
            self.sync_status(cx);
            return;
        }
        if self.ui.button(cx, ids!(split_a_btn)).clicked(actions) {
            let target = dock_a
                .groups()
                .last()
                .map_or_else(|| "root.1".to_owned(), |g| g.group_id.clone());
            let _ = dock_a.move_panel(cx, "table", &target, DockDropZone::Bottom, 0.38);
            self.saved_json_a = dock_a.to_json_pretty();
            self.sync_status(cx);
            return;
        }
        if self.ui.button(cx, ids!(merge_a_btn)).clicked(actions) {
            let target = dock_a
                .groups()
                .iter()
                .find(|g| g.tabs.iter().any(|t| t == "editor"))
                .map_or_else(|| "root.1".to_owned(), |g| g.group_id.clone());
            let _ = dock_a.move_panel(cx, "table", &target, DockDropZone::Center, 0.5);
            self.saved_json_a = dock_a.to_json_pretty();
            self.sync_status(cx);
            return;
        }
        if self.ui.button(cx, ids!(save_reopen_btn)).clicked(actions) {
            self.saved_json_a = dock_a.to_json_pretty();
            let rep = dock_a.restore_from_json(cx, &self.saved_json_a);
            self.raw_preserved_a = rep.unrecovered_raw_snapshot.is_some();
            self.sync_status(cx);
            return;
        }
        if self.ui.button(cx, ids!(missing_plug_btn)).clicked(actions) {
            let snap = r#"{
              "schema": 1,
              "root": {
                "axis": "horizontal",
                "ratio": 0.25,
                "first": { "tabs": ["files"], "active": "files" },
                "second": {
                  "axis": "vertical",
                  "ratio": 0.62,
                  "first": { "tabs": ["editor", "table"], "active": "editor" },
                  "second": { "tabs": ["uninstalled_plugin"], "active": "uninstalled_plugin" }
                }
              }
            }"#;
            let rep = dock_a.restore_from_json(cx, snap);
            self.raw_preserved_a = rep.unrecovered_raw_snapshot.as_deref() == Some(snap);
            self.sync_status(cx);
            return;
        }
        if self.ui.button(cx, ids!(legacy_bad_btn)).clicked(actions) {
            let snap = r#"{
              "schema": 0,
              "root": {
                "axis": "horizontal",
                "ratio": -8.0,
                "first": { "tabs": ["legacy_files", "legacy_files"], "active": "legacy_files" },
                "second": { "tabs": [] }
              }
            }"#;
            let rep = dock_a.restore_from_json(cx, snap);
            self.raw_preserved_a = rep.unrecovered_raw_snapshot.as_deref() == Some(snap);
            self.sync_status(cx);
            return;
        }

        if let Some(json) = dock_a.layout_changed(actions) {
            self.saved_json_a = json;
            self.raw_preserved_a = dock_a
                .last_recovery()
                .is_some_and(|r| r.unrecovered_raw_snapshot.is_some());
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
            self.init_both(cx);
        }
        self.ui.handle_event(cx, event, &mut Scope::empty());
        self.match_event(cx, event);
    }
}
