//! Independent External Consumer #2 (`studio-workspace`):
//! Complex multi-feature external workspace consumer with its own `Cargo.lock`, combining
//! `forms`, `overlays`, `feedback`, `workbench`, `data`, `dock`, `graph`, `inspector`,
//! `rich-text`, `adaptive`, `pickers`, and `dropzone`, and verifying `B (v0.3 Dock schema:1)
//! -> C (v0.5 Dock + GraphStudio + AdaptiveWorkspace)` persisted state migration & degraded
//! missing-plugin recovery.

pub use makepad_kit::makepad_widgets;
use makepad_kit::prelude::*;

kit_app_main!(App);

/// Persisted multi-panel studio envelope upgrading from `B` (`v0.3` `DockState` JSON `schema: 1`)
/// to `C` (`v0.5` `DockState` + `GraphStudioWorkspace` + `AdaptiveWorkspaceModel`).
#[derive(Clone, Debug)]
pub struct StudioPersistedBundle {
    pub bundle_version: u32,
    pub dock_json: String,
    pub active_record_id: String,
    pub accent_hex: String,
}

impl StudioPersistedBundle {
    /// Simulates a `v0.3` (`B`: `22f0349`) persisted workspace file containing a `schema: 1`
    /// Dock layout that references an uninstalled `profiler_plugin` tab alongside core `editor`.
    pub fn legacy_v03_snapshot_with_removed_plugin() -> String {
        let dock_json = r#"{"schema":1,"root":{"axis":"horizontal","ratio":0.26,"first":{"tabs":["files","profiler_plugin"],"active":"profiler_plugin"},"second":{"tabs":["editor","table"],"active":"editor"}}}"#;
        format!("bundle_version=1\ndock_json={dock_json}\n")
    }

    pub fn migrate_v03_to_v05(raw: &str) -> Result<(Self, DockState, DockRecoveryReport), String> {
        let mut ver = 1u32;
        let mut dock_json = String::new();
        let mut active_record_id = "R812".to_owned();
        let mut accent_hex = "#2563EB".to_owned();
        for line in raw.lines() {
            let line = line.trim();
            if line.is_empty() {
                continue;
            }
            let Some((k, v)) = line.split_once('=') else {
                return Err("Malformed studio bundle line".to_owned());
            };
            match k {
                "bundle_version" => ver = v.parse().map_err(|_| "Bad bundle_version".to_owned())?,
                "dock_json" => dock_json = v.to_owned(),
                "active_record_id" => active_record_id = v.to_owned(),
                "accent_hex" => accent_hex = v.to_owned(),
                _ => {}
            }
        }
        if !(1..=2).contains(&ver) || dock_json.is_empty() {
            return Err("Invalid or missing dock_json".to_owned());
        }
        let panels = vec![
            DockPanelSpec::new("files", "Explorer"),
            DockPanelSpec::new("editor", "Graph & Grid").pinned_primary(),
            DockPanelSpec::new("table", "Records"),
        ];
        let mut dock = DockState::new(
            panels,
            "editor",
            DockNode::split(
                DockAxis::Horizontal,
                0.25,
                DockNode::tabs(vec!["files"], "files"),
                DockNode::tabs(vec!["editor", "table"], "editor"),
            ),
        );
        let report = dock.restore_from_json(&dock_json);
        let upgraded = Self {
            bundle_version: 2,
            dock_json: dock.to_json_pretty(),
            active_record_id,
            accent_hex,
        };
        Ok((upgraded, dock, report))
    }
}

script_mod! {
    use mod.prelude.widgets.*
    use mod.kit.*

    startup() do #(App::script_component(vm)){
        ui: Root{
            main_window := Window{
                window.title: "Studio Workspace — Independent External Consumer"
                window.inner_size: vec2(1180, 760)
                pass.clear_color: mod.kit.palette.surface
                body +: {
                    padding: 14
                    flow: Down
                    spacing: 10
                    clip_x: false
                    clip_y: false

                    View{
                        width: Fill height: Fit flow: Right align: Align{ y: 0.5 } spacing: 8
                        clip_x: false clip_y: false
                        KitLabelTitle{ text: "Studio Workspace · 12-Feature External Consumer" }
                        View{ width: Fill height: 1 }
                        theme_btn := KitButtonOutline{ height: 28 draw_bg.border_radius: 8.0 text: "Toggle theme" }
                    }

                    top_bar := KitToolbar{ width: Fill }

                    studio_dock := KitDockLayout{
                        width: Fill
                        height: 420
                        window_id: "studio-main"
                        a11y_name: "Studio dock layout"
                        panel_0_id: "editor"
                        panel_0: View{
                            width: Fill height: Fill flow: Right spacing: 10
                            clip_x: false clip_y: false
                            studio_graph := KitNodeGraph{ width: Fill height: Fill }
                            View{
                                width: 220 height: Fill flow: Down spacing: 8
                                clip_x: false clip_y: false
                                studio_minimap := KitMiniMap{}
                                studio_gctrl := KitGraphControls{}
                            }
                        }
                    }

                    View{
                        width: Fill height: Fit flow: Right spacing: 12
                        clip_x: false clip_y: false
                        studio_date := KitDatePicker{ width: 210 a11y_name: "Target rollout date" }
                        studio_color := KitColorPicker{ width: 210 a11y_name: "Accent color" }
                        studio_tags := KitTagInput{ width: Fill a11y_name: "Pipeline tags" }
                    }

                    studio_status := KitLabelCaption{ width: Fill text: "Studio ready" }
                    studio_drawer := KitDrawer{
                        title: "Inspector & Notes"
                        description: "Adaptive drawer + MarkdownView + FileDrop"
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
    graph_ws: Option<GraphStudioWorkspace>,
    #[rust]
    adaptive_ws: Option<AdaptiveWorkspaceModel>,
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
            let gws = GraphStudioWorkspace::new_c4_seed();
            self.ui
                .kit_node_graph(cx, ids!(studio_dock.panel_0.studio_graph))
                .set_document(cx, gws.document().clone());
            self.graph_ws = Some(gws);
            self.adaptive_ws = Some(AdaptiveWorkspaceModel::new());
        }
        let actions = cx.capture_actions(|cx| {
            self.ui.handle_event(cx, event, &mut Scope::empty());
        });
        if self.ui.button(cx, ids!(theme_btn)).clicked(&actions) {
            let next = match base_theme(cx) {
                BaseTheme::Dark => BaseTheme::Light,
                _ => BaseTheme::Dark,
            };
            set_base_theme(cx, next);
            cx.request_style_reload();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn studio_workspace_migrates_v03_dock_recovering_missing_plugin_and_preserves_graph_undo_parity(
    ) {
        let raw_v03 = StudioPersistedBundle::legacy_v03_snapshot_with_removed_plugin();
        let (upgraded, dock, report) = StudioPersistedBundle::migrate_v03_to_v05(&raw_v03).unwrap();
        assert_eq!(upgraded.bundle_version, 2);
        assert!(report.degraded);
        assert!(report
            .missing_panels
            .contains(&"profiler_plugin".to_owned()));
        // Primary `editor` panel remains intact and reachable after degraded plugin removal!
        assert!(dock
            .groups()
            .iter()
            .any(|g| g.tabs.iter().any(|t| t == "editor")));

        // GraphStudioWorkspace + AdaptiveWorkspaceModel compose cleanly in the same external consumer:
        let mut gws = GraphStudioWorkspace::new_c4_seed();
        let initial_canon = gws.canonical_serialize();
        gws.set_selection(["n-source".to_owned(), "n-norm".to_owned()]);
        let init_pos: Vec<(String, WorldPoint)> = gws
            .document()
            .nodes
            .iter()
            .filter(|n| n.id == "n-source" || n.id == "n-norm")
            .map(|n| (n.id.clone(), WorldPoint::new(n.x, n.y)))
            .collect();
        let commit = GraphMoveCommit {
            tx_id: 1,
            expected_revision: gws.document().revision,
            targets: vec!["n-source".to_owned(), "n-norm".to_owned()],
            initial_positions: init_pos,
            total_delta: WorldPoint::new(24.0, -12.0),
        };
        assert!(gws.apply_move_commit(&commit).is_ok());
        assert_eq!(gws.undo_depth(), 1);
        assert!(gws.undo().is_some());
        assert_eq!(gws.canonical_serialize(), initial_canon);

        let mut aws = AdaptiveWorkspaceModel::new();
        aws.resize_viewport(1380.0, 820.0, 0.0);
        assert_eq!(aws.drawer_mode(), DrawerPresentationMode::Docked);
        aws.resize_viewport(390.0, 844.0, 0.0);
        assert_eq!(aws.active_draft().entity_id, "R812");
    }

    #[test]
    fn studio_workspace_headless_12_feature_registration_succeeds() {
        let mut cx = Box::new(Cx::new(Box::new(|_, _| {})));
        cx.init_cx_os();
        let _app: App = cx.with_vm(|vm| {
            set_base_theme(vm.cx_mut(), BaseTheme::Light);
            makepad_widgets::script_mod(vm);
            makepad_kit::script_mod(vm);
            let module = super::script_mod(vm);
            ScriptNew::script_from_value(vm, module)
        });
    }
}
