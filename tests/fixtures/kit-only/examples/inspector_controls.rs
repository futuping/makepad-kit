//! Standalone external consumer exercising `makepad-kit` v0.4 `C3` controls
//! (`--no-default-features --features inspector,rich-text` — zero `graph` dependency!):
//! - `K-045 KitInlineRename` (`workbench`: IME guard, server reject draft retention, deleted-target cleanup, `Esc` focus restore)
//! - `K-046 KitPropertyGrid` (`inspector`: `A=1, B=2` `Mixed` display, 0 noop writes, single-intent batch edit to `3`)
//! - `K-047 KitInspectorPanel` (`inspector`: dirty-draft target switch guard + `(entity_id, revision)` stale async token isolation)
//! - `K-048 KitMarkdownView` (`rich-text`: line-number-free code copy, host link/resource intents, local `<script>`/`javascript:`/`file://` degradation, epoch bump on doc switch).
pub use makepad_kit::makepad_widgets;
use makepad_kit::prelude::*;

kit_app_main!(App);

script_mod! {
    use mod.prelude.widgets.*
    use mod.kit.*

    startup() do #(App::script_component(vm)){
        ui: Root{
            main_window := Window{
                window.title: "Makepad Kit — Rename, Inspector & Markdown Fixture (C3)"
                window.inner_size: vec2(1140, 740)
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
                        KitLabelTitle{ text: "Workspace Rename, Inspector & Markdown · C3" }
                        View{ width: Fill height: 1 }
                        restore_btn := KitButtonOutline{
                            height: 28 draw_bg.border_radius: 8.0 text: "Restore All"
                        }
                        toggle_theme := KitButtonOutline{
                            height: 28 draw_bg.border_radius: 8.0 text: "Toggle theme"
                        }
                    }

                    View{
                        width: Fill height: Fit flow: Right align: Align{ y: 0.5 } spacing: 8
                        clip_x: false clip_y: false
                        edit_rename_btn := KitButtonOutline{
                            height: 28 draw_bg.border_radius: 8.0 text: "Edit Rename"
                        }
                        reject_rename_btn := KitButtonOutline{
                            height: 28 draw_bg.border_radius: 8.0 text: "Reject Rename: OFF"
                        }
                        del_rename_btn := KitButtonOutline{
                            height: 28 draw_bg.border_radius: 8.0 text: "Delete Target"
                        }
                        batch3_btn := KitButtonOutline{
                            height: 28 draw_bg.border_radius: 8.0 text: "Batch Parallelism=3"
                        }
                        stage_a_btn := KitButtonOutline{
                            height: 28 draw_bg.border_radius: 8.0 text: "Stage A Async"
                        }
                        switch_b_btn := KitButtonOutline{
                            height: 28 draw_bg.border_radius: 8.0 text: "Select Target B"
                        }
                        late_a_btn := KitButtonOutline{
                            height: 28 draw_bg.border_radius: 8.0 text: "Late A Error"
                        }
                        switch_doc_btn := KitButtonOutline{
                            height: 28 draw_bg.border_radius: 8.0 text: "Switch Doc"
                        }
                    }

                    View{
                        width: Fill height: Fit flow: Right align: Align{ y: 0.5 } spacing: 14
                        clip_x: false clip_y: false
                        rename_status := KitLabelCaption{
                            text: "Rename: name=Feature Normalize editing=false err=none"
                        }
                        grid_status := KitLabelCaption{
                            text: "Grid: commits=0 par=Mixed"
                        }
                    }
                    View{
                        width: Fill height: Fit flow: Right align: Align{ y: 0.5 } spacing: 14
                        clip_x: false clip_y: false
                        insp_status := KitLabelCaption{
                            text: "Inspector: active=n-norm pending_switch=false stale_discarded=0 err=none"
                        }
                        md_status := KitLabelCaption{
                            text: "Markdown: epoch=2 copied_no_nums=false last_link=none"
                        }
                    }

                    KitDivider{}

                    View{
                        width: Fill height: 540 flow: Right spacing: 12
                        clip_x: false clip_y: false

                        ScrollYView{
                            width: 530 height: Fill flow: Down spacing: 10
                            padding: Inset{ left: 2 right: 6 top: 2 bottom: 12 }

                            rename := KitInlineRename{
                                width: Fill
                                target_id: "n-norm"
                                text: "Feature Normalize"
                                a11y_name: "Operator inline rename"
                            }

                            grid := KitPropertyGrid{
                                width: Fill
                                a11y_name: "Multi-target property grid"
                            }

                            inspector := KitInspectorPanel{
                                width: Fill
                                a11y_name: "Entity inspector panel"
                            }
                        }

                        ScrollYView{
                            width: Fill height: Fill flow: Down spacing: 8
                            padding: Inset{ left: 2 right: 6 top: 2 bottom: 12 }

                            md := KitMarkdownView{
                                width: Fill
                                a11y_name: "Specification markdown viewer"
                            }
                            echo_status := KitLabelCaption{ text: "Echoes: 0" }
                        }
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
    applying_programmatic: bool,
    #[rust]
    echoes: usize,
    #[rust]
    reject_rename: bool,
    #[rust]
    rename_rev: u64,
    #[rust]
    grid_targets: Vec<PropertyTargetSnapshot>,
    #[rust]
    grid_commits: usize,
    #[rust]
    target_a: Option<PropertyTargetSnapshot>,
    #[rust]
    target_b: Option<PropertyTargetSnapshot>,
    #[rust]
    ticket_a: Option<InspectorValidationTicket>,
    #[rust]
    stale_discarded: usize,
    #[rust]
    secondary_doc: bool,
    #[rust]
    copied_no_nums: bool,
    #[rust]
    last_link: String,
}

impl App {
    fn init_demo(&mut self, cx: &mut Cx) {
        self.applying_programmatic = true;
        self.reject_rename = false;
        self.rename_rev = 1;
        self.grid_commits = 0;
        self.stale_discarded = 0;
        self.secondary_doc = false;
        self.copied_no_nums = false;
        self.last_link = "none".to_owned();

        self.ui
            .button(cx, ids!(reject_rename_btn))
            .set_text(cx, "Reject Rename: OFF");

        self.ui.kit_inline_rename(cx, ids!(rename)).bind_target(
            cx,
            "n-norm",
            "Feature Normalize",
            1,
        );

        let descs = sample_c3_property_descriptors();
        let (a, b) = sample_c3_targets_mixed();
        self.grid_targets = vec![a.clone(), b.clone()];
        self.target_a = Some(a.clone());
        self.target_b = Some(b);
        self.ticket_a = None;

        let grid = self.ui.kit_property_grid(cx, ids!(grid));
        grid.set_descriptors(cx, descs.clone());
        grid.set_targets(cx, self.grid_targets.clone());

        let inspector = self.ui.kit_inspector_panel(cx, ids!(inspector));
        inspector.set_descriptors(cx, descs);
        inspector.force_set_targets(cx, vec![a]);

        let md = self.ui.kit_markdown_view(cx, ids!(md));
        md.set_markdown(cx, sample_c3_markdown_primary());

        self.applying_programmatic = false;
        self.sync_status(cx);
    }

    fn sync_status(&self, cx: &mut Cx) {
        let rename = self.ui.kit_inline_rename(cx, ids!(rename));
        let grid = self.ui.kit_property_grid(cx, ids!(grid));
        let inspector = self.ui.kit_inspector_panel(cx, ids!(inspector));
        let md = self.ui.kit_markdown_view(cx, ids!(md));

        self.ui.label(cx, ids!(rename_status)).set_text(
            cx,
            &format!(
                "Rename: name={} editing={} err={}",
                rename.committed_name(),
                rename.is_editing(),
                rename.error().unwrap_or_else(|| "none".to_owned())
            ),
        );

        let par_summary = match grid.resolve_value("parallelism") {
            ResolvedPropertyValue::Mixed => "Mixed".to_owned(),
            ResolvedPropertyValue::Uniform(v) => v.format_summary(),
            ResolvedPropertyValue::Missing => "Missing".to_owned(),
        };
        self.ui.label(cx, ids!(grid_status)).set_text(
            cx,
            &format!("Grid: commits={} par={par_summary}", self.grid_commits),
        );

        let active_id = inspector
            .target_ids()
            .first()
            .cloned()
            .unwrap_or_else(|| "empty".to_owned());
        self.ui.label(cx, ids!(insp_status)).set_text(
            cx,
            &format!(
                "Inspector: active={active_id} pending_switch={} stale_discarded={} err={}",
                inspector.has_pending_target_switch(),
                self.stale_discarded,
                inspector
                    .banner_error()
                    .unwrap_or_else(|| "none".to_owned())
            ),
        );

        self.ui.label(cx, ids!(md_status)).set_text(
            cx,
            &format!(
                "Markdown: epoch={} copied_no_nums={} last_link={}",
                md.doc_epoch(),
                self.copied_no_nums,
                self.last_link
            ),
        );

        self.ui
            .label(cx, ids!(echo_status))
            .set_text(cx, &format!("Echoes: {}", self.echoes));
    }
}

impl MatchEvent for App {
    fn handle_actions(&mut self, cx: &mut Cx, actions: &Actions) {
        let rename = self.ui.kit_inline_rename(cx, ids!(rename));
        let grid = self.ui.kit_property_grid(cx, ids!(grid));
        let inspector = self.ui.kit_inspector_panel(cx, ids!(inspector));
        let md = self.ui.kit_markdown_view(cx, ids!(md));

        if self.applying_programmatic {
            if rename.commit_requested(actions).is_some()
                || grid.batch_edit_requested(actions).is_some()
                || inspector.validation_requested(actions).is_some()
            {
                self.echoes += 1;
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

        if self.ui.button(cx, ids!(restore_btn)).clicked(actions) {
            self.init_demo(cx);
            return;
        }

        if self.ui.button(cx, ids!(edit_rename_btn)).clicked(actions) {
            let _ = rename.start_edit(cx);
            self.sync_status(cx);
            return;
        }
        if self.ui.button(cx, ids!(reject_rename_btn)).clicked(actions) {
            self.reject_rename = !self.reject_rename;
            let lbl = if self.reject_rename {
                "Reject Rename: ON"
            } else {
                "Reject Rename: OFF"
            };
            self.ui
                .button(cx, ids!(reject_rename_btn))
                .set_text(cx, lbl);
            self.sync_status(cx);
            return;
        }
        if self.ui.button(cx, ids!(del_rename_btn)).clicked(actions) {
            let _ = rename.notify_target_deleted(cx, "n-norm");
            self.sync_status(cx);
            return;
        }

        if self.ui.button(cx, ids!(batch3_btn)).clicked(actions) {
            let _ = grid.commit_property_edit(cx, "parallelism", PropertyValue::Number(3.0));
        }

        if self.ui.button(cx, ids!(stage_a_btn)).clicked(actions) {
            let _ = inspector.stage_edit(cx, "parallelism", PropertyValue::Number(16.0));
            self.ticket_a = inspector.begin_save_validation(cx);
            self.sync_status(cx);
            return;
        }
        if self.ui.button(cx, ids!(switch_b_btn)).clicked(actions) {
            if let Some(b) = self.target_b.clone() {
                let _ = inspector.request_select_targets(cx, vec![b]);
                self.sync_status(cx);
            }
            return;
        }
        if self.ui.button(cx, ids!(late_a_btn)).clicked(actions) {
            if let Some(ticket) = self.ticket_a.clone() {
                let out = inspector.complete_validation(
                    cx,
                    &ticket,
                    Err("Late A validation failure".to_owned()),
                );
                if out == Some(InspectorAsyncOutcome::DiscardedStale) {
                    self.stale_discarded += 1;
                }
                self.sync_status(cx);
            }
            return;
        }

        if self.ui.button(cx, ids!(switch_doc_btn)).clicked(actions) {
            self.secondary_doc = !self.secondary_doc;
            let src = if self.secondary_doc {
                sample_c3_markdown_secondary()
            } else {
                sample_c3_markdown_primary()
            };
            md.set_markdown(cx, src);
            self.sync_status(cx);
            return;
        }

        if let Some(ticket) = rename.commit_requested(actions) {
            if self.reject_rename {
                let _ = rename.reject_commit(cx, &ticket, "DuplicateName");
            } else {
                self.rename_rev = ticket.expected_revision + 1;
                let _ = rename.accept_commit(cx, &ticket, &ticket.proposed_name, self.rename_rev);
            }
            self.sync_status(cx);
            return;
        }
        if rename.cancelled(actions).is_some() {
            self.sync_status(cx);
            return;
        }

        if let Some(patch) = grid.batch_edit_requested(actions) {
            let _ = apply_property_patch_to_targets(&mut self.grid_targets, &patch);
            self.grid_commits += 1;
            self.applying_programmatic = true;
            grid.set_targets(cx, self.grid_targets.clone());
            self.applying_programmatic = false;
            self.sync_status(cx);
            return;
        }

        if let Some((_, _, code)) = md.code_copied(actions) {
            self.copied_no_nums =
                code.starts_with("pub fn normalize_zscore") && !code.contains(" 1\n");
            self.sync_status(cx);
            return;
        }
        if let Some((_, url, _)) = md.link_activated(actions) {
            self.last_link = url;
            self.sync_status(cx);
            return;
        }
        if let Some((_, raw_url, _)) = md.link_blocked(actions) {
            self.last_link = format!("blocked:{raw_url}");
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
            self.init_demo(cx);
        }
        self.ui.handle_event(cx, event, &mut Scope::empty());
        self.match_event(cx, event);
        if matches!(event, Event::Draw(_)) {
            self.sync_status(cx);
        }
    }
}
