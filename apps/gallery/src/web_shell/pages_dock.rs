//! Component documentation page for v0.3 `dock` layout persistence & recovery
//! (`K-040 KitDockLayout`, `features = ["dock"]`).
use makepad_kit::makepad_widgets::*;
#[cfg(feature = "dock")]
use makepad_kit::prelude::*;
#[cfg(feature = "dock")]
use std::collections::BTreeMap;

#[cfg(feature = "dock")]
script_mod! {
    use mod.prelude.widgets.*
    use mod.widgets.*
    use mod.kit.*
    use mod.web_ui.*

    mod.web_pages = mod.web_pages || {}

    // K-040 DockLayout (`dock-layout/default`, `dock-layout/missing-panel`)
    mod.web_pages.DockLayoutPage = FlowView{
        width: Fill height: Fit flow: Down spacing: 22

        ShowcaseFigure{
            PreviewStage{
                FlowView{
                    width: 580 height: Fit flow: Down spacing: 12
                    dock_hero := KitDockLayout{
                        width: Fill
                        height: 296.0
                        window_id: "portal-win"
                        panel_1_id: "editor"
                        panel_1: FlowView{
                            width: Fill height: Fill flow: Down spacing: 8
                            KitLabel{ text: "SQL Workspace (Primary Panel · Always Preserved)" }
                            dock_editor_input := KitTextInput{
                                width: Fill
                                a11y_name: "Dock primary SQL query"
                                text: "SELECT shard, qps FROM regional_metrics ORDER BY qps DESC;"
                            }
                            KitLabelCaption{
                                width: Fill
                                text: "Live child widget inside `editor` panel — survives splits, re-docking, and degraded recovery."
                            }
                        }
                    }
                    FlowView{
                        width: Fill height: Fit flow: Right align: Align{ y: 0.5 } spacing: 8
                        dock_split_bottom_btn := KitButtonOutline{
                            height: 28 draw_bg.border_radius: 8.0 text: "Split Table Bottom"
                        }
                        dock_merge_btn := KitButtonOutline{
                            height: 28 draw_bg.border_radius: 8.0 text: "Re-Dock as Tab"
                        }
                        dock_save_reopen_btn := KitButtonOutline{
                            height: 28 draw_bg.border_radius: 8.0 text: "Save & Reopen JSON"
                        }
                    }
                    FlowView{
                        width: Fill height: Fit flow: Right align: Align{ y: 0.5 } spacing: 8
                        dock_missing_plugin_btn := KitButtonOutline{
                            height: 28 draw_bg.border_radius: 8.0 text: "Missing Plugin Snapshot"
                        }
                        dock_corrupt_btn := KitButtonOutline{
                            height: 28 draw_bg.border_radius: 8.0 text: "Legacy v0 + Bad Ratio"
                        }
                        dock_reset_btn := KitButtonOutline{
                            height: 28 draw_bg.border_radius: 8.0 text: "Reset Default"
                        }
                    }
                    dock_hero_status := KitLabelCaption{
                        text: "dock-layout/default · Schema: 1 · Groups: 2 · PrimaryVisible: true · RawPreserved: false"
                    }
                }
            }
            CodeTray{
                CodeNums{ text: " 1\n 2\n 3\n 4\n 5\n 6\n 7\n 8\n 9" }
                CodeBody{
                    text: "// Cargo.toml: makepad-kit = { ..., features = [\"dock\"] }\nuse mod.kit.*\n\ndock := KitDockLayout{ width: Fill height: 360.0 }\n// Persistence stays host-owned via canonical `schema: 1` JSON:\nif let Some(json) = dock.layout_changed(actions) {\n    // Save `json` (contains only stable panel keys, axes, ratios, and active tabs)\n}\nlet report = dock.restore_from_json(cx, &saved_json);"
                }
            }
        }

        H2{ text: "6-Stage Migration, Missing-Plugin Degradation & Keyboard Alternative" }
        BodyCopy{
            text: "`KitDockLayout` never serializes `WidgetRef`, `Area`, process IDs, or row indices. Restoring a snapshot (`dock-layout/missing-panel`) runs in strict order: schema & depth check -> `key_migrations` -> duplicate dedup & uninstalled plugin filtering -> empty branch collapse -> active-tab & ratio clamping -> focus restoration while preserving `unrecovered_raw_snapshot` verbatim. Dragging any tab pill or opening `Dock ▾` via keyboard provides identical split and re-dock intents."
        }
    }
}

#[cfg(not(feature = "dock"))]
script_mod! {
    use mod.prelude.widgets.*
    use mod.widgets.*

    mod.web_pages = mod.web_pages || {}
    mod.web_pages.DockLayoutPage = View{ visible: false }
}

#[cfg(feature = "dock")]
#[derive(Default)]
pub struct DockPagesState {
    saved_snapshot: String,
    raw_preserved: bool,
}

#[cfg(feature = "dock")]
impl DockPagesState {
    fn sample_panels() -> Vec<DockPanelSpec> {
        vec![
            DockPanelSpec::new("files", "Explorer")
                .with_subtitle("Project SQL & Parquet schema tree (`files`)."),
            DockPanelSpec::new("editor", "SQL Editor")
                .with_subtitle(
                    "Core primary workspace (`editor` — never lost on degraded recovery).",
                )
                .pinned_primary(),
            DockPanelSpec::new("table", "Results")
                .with_subtitle("Query summary & row metrics (`table`)."),
            DockPanelSpec::new("inspector", "Details")
                .with_subtitle("Selected record metadata (`inspector`)."),
        ]
    }

    fn default_tree() -> DockNode {
        DockNode::split(
            DockAxis::Horizontal,
            0.29,
            DockNode::tabs(vec!["files"], "files"),
            DockNode::tabs(vec!["editor", "table", "inspector"], "editor"),
        )
    }

    pub fn init(&mut self, cx: &mut Cx, ui: &WidgetRef) {
        let dock = ui.kit_dock_layout(cx, ids!(dock_hero));
        let mut mig = BTreeMap::new();
        mig.insert("legacy_files".to_owned(), "files".to_owned());
        dock.set_key_migrations(mig);
        dock.configure(cx, Self::sample_panels(), "editor", Self::default_tree());
        self.saved_snapshot = dock.to_json_pretty();
        self.raw_preserved = false;
    }

    fn refresh_status(&self, cx: &mut Cx, ui: &WidgetRef, note: &str) {
        let dock = ui.kit_dock_layout(cx, ids!(dock_hero));
        let groups = dock.groups();
        let prim_ok = groups.iter().any(|g| g.tabs.iter().any(|t| t == "editor"));
        ui.label(cx, ids!(dock_hero_status)).set_text(
            cx,
            &format!(
                "dock-layout/missing-panel · Groups: {} · PrimaryVisible: {prim_ok} · RawPreserved: {} · {note}",
                groups.len(),
                self.raw_preserved
            ),
        );
    }

    pub fn handle_actions(
        &mut self,
        cx: &mut Cx,
        ui: &WidgetRef,
        actions: &Actions,
    ) -> Option<String> {
        let dock = ui.kit_dock_layout(cx, ids!(dock_hero));
        if ui.button(cx, ids!(dock_split_bottom_btn)).clicked(actions) {
            let target = dock
                .groups()
                .last()
                .map_or_else(|| "root.1".to_owned(), |g| g.group_id.clone());
            let _ = dock.move_panel(cx, "table", &target, DockDropZone::Bottom, 0.38);
            self.saved_snapshot = dock.to_json_pretty();
            self.refresh_status(cx, ui, "Split `table` to bottom pane");
            return Some("Split `table` to bottom pane".to_owned());
        }
        if ui.button(cx, ids!(dock_merge_btn)).clicked(actions) {
            let target = dock
                .groups()
                .iter()
                .find(|g| g.tabs.iter().any(|t| t == "editor"))
                .map_or_else(|| "root.1".to_owned(), |g| g.group_id.clone());
            let _ = dock.move_panel(cx, "table", &target, DockDropZone::Center, 0.5);
            self.saved_snapshot = dock.to_json_pretty();
            self.refresh_status(cx, ui, "Merged `table` as tab");
            return Some("Merged `table` back into editor group".to_owned());
        }
        if ui.button(cx, ids!(dock_save_reopen_btn)).clicked(actions) {
            self.saved_snapshot = dock.to_json_pretty();
            let rep = dock.restore_from_json(cx, &self.saved_snapshot);
            self.raw_preserved = rep.unrecovered_raw_snapshot.is_some();
            self.refresh_status(cx, ui, "Saved & reopened schema:1 JSON");
            return Some("Round-tripped schema:1 Dock JSON".to_owned());
        }
        if ui
            .button(cx, ids!(dock_missing_plugin_btn))
            .clicked(actions)
        {
            let snapshot_with_uninstalled_plugin = r#"{
  "schema": 1,
  "root": {
    "axis": "horizontal",
    "ratio": 0.29,
    "first": { "tabs": ["files"], "active": "files" },
    "second": {
      "axis": "vertical",
      "ratio": 0.62,
      "first": { "tabs": ["editor", "table"], "active": "editor" },
      "second": { "tabs": ["uninstalled_chart_plugin"], "active": "uninstalled_chart_plugin" }
    }
  }
}"#;
            let rep = dock.restore_from_json(cx, snapshot_with_uninstalled_plugin);
            self.raw_preserved = rep.unrecovered_raw_snapshot.is_some();
            self.refresh_status(cx, ui, "Collapsed missing plugin; kept primary editor");
            return Some("Recovered missing plugin snapshot (raw preserved)".to_owned());
        }
        if ui.button(cx, ids!(dock_corrupt_btn)).clicked(actions) {
            let legacy_dirty = r#"{
  "schema": 0,
  "root": {
    "axis": "horizontal",
    "ratio": -4.0,
    "first": { "tabs": ["legacy_files", "legacy_files"], "active": "legacy_files" },
    "second": { "tabs": [] }
  }
}"#;
            let rep = dock.restore_from_json(cx, legacy_dirty);
            self.raw_preserved = rep.unrecovered_raw_snapshot.is_some();
            self.refresh_status(cx, ui, "Migrated schema:0, clamped ratio & kept editor");
            return Some("Recovered legacy v0 + bad ratio snapshot".to_owned());
        }
        if ui.button(cx, ids!(dock_reset_btn)).clicked(actions) {
            self.saved_snapshot = dock.reset_to_default(cx);
            self.raw_preserved = false;
            self.refresh_status(cx, ui, "Reset to default");
            return Some("Reset DockLayout to default".to_owned());
        }
        if let Some(json) = dock.layout_changed(actions) {
            self.saved_snapshot = json;
            self.raw_preserved = dock
                .last_recovery()
                .is_some_and(|r| r.unrecovered_raw_snapshot.is_some());
            self.refresh_status(cx, ui, "Updated layout");
            return Some("Updated DockLayout".to_owned());
        }
        None
    }
}
