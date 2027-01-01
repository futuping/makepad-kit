//! Component documentation pages for v0.4 `C3` workspace editing & rich content controls:
//! - `K-045 KitInlineRename` (`features = ["workbench"]`)
//! - `K-046 KitPropertyGrid` (`features = ["inspector"]`)
//! - `K-047 KitInspectorPanel` (`features = ["inspector"]`)
//! - `K-048 KitMarkdownView` (`features = ["rich-text"]`)
use makepad_kit::makepad_widgets::*;
#[cfg(any(feature = "workbench", feature = "inspector", feature = "rich-text"))]
use makepad_kit::prelude::*;

mod rename_script {
    use makepad_kit::makepad_widgets::*;

    #[cfg(feature = "workbench")]
    script_mod! {
            use mod.prelude.widgets.*
            use mod.widgets.*
            use mod.kit.*
            use mod.web_ui.*

            mod.web_pages = mod.web_pages || {}

            // K-045 InlineRename (`inline-rename/default`, `inline-rename/rename-rejected`)
            mod.web_pages.InlineRenamePage = FlowView{
            width: Fill height: Fit flow: Down spacing: 22

            ShowcaseFigure{
                PreviewStage{
                    FlowView{
                        width: 560 height: Fit flow: Down spacing: 12
                        ir_hero := KitInlineRename{
                            width: Fill
                            target_id: "n-norm"
                            text: "Feature Normalize"
                            a11y_name: "Rename operator node"
                        }
                        FlowView{
                            width: Fill height: Fit flow: Right align: Align{ y: 0.5 } spacing: 8
                            ir_edit_btn := KitButtonOutline{
                                height: 28 draw_bg.border_radius: 8.0 text: "Start Edit"
                            }
                            ir_reject_toggle_btn := KitButtonOutline{
                                height: 28 draw_bg.border_radius: 8.0 text: "Reject Next: OFF"
                            }
                            ir_blur_policy_btn := KitButtonOutline{
                                height: 28 draw_bg.border_radius: 8.0 text: "Blur: Commit"
                            }
                        }
                        FlowView{
                            width: Fill height: Fit flow: Right align: Align{ y: 0.5 } spacing: 8
                            ir_delete_target_btn := KitButtonOutline{
                                height: 28 draw_bg.border_radius: 8.0 text: "Delete Active Target"
                            }
                            ir_rebind_btn := KitButtonOutline{
                                height: 28 draw_bg.border_radius: 8.0 text: "Bind Node B"
                            }
                        }
                        ir_status := KitLabelCaption{
                            width: Fill
                            text: "inline-rename/default · Target: n-norm · Rev: 1 · Ready"
                        }
                    }
                }
                CodeTray{
                    CodeNums{ text: " 1\n 2\n 3\n 4\n 5\n 6\n 7\n 8\n 9" }
                    CodeBody{
                        text: "// Cargo.toml: makepad-kit = { ..., features = [\"workbench\"] }\nuse mod.kit.*\n\nrename := KitInlineRename{ target_id: \"n-norm\" text: \"Normalize\" }\nif let Some(ticket) = rename.commit_requested(actions) {\n    // IME candidate Enter stays in edit mode; host rejection preserves draft & inline error:\n    if host_rejects(&ticket) { rename.reject_commit(cx, &ticket, \"Duplicate title\"); }\n    else { rename.accept_commit(cx, &ticket, &ticket.proposed_name, ticket.expected_revision + 1); }\n}"
                    }
                }
            }

            H2{ text: "IME Candidate Enter Guard, Rejection Draft Retention & Deleted-Target Cleanup" }
            BodyCopy{
                text: "`KitInlineRename` binds each edit session to `(target_id, expected_revision)`. Pressing `Enter` while composing CJK text only finalizes the IME candidate without exiting edit mode; host rejection keeps the editor focused with 100% of the user's draft and an inline error message; deleting the active target tears down the session immediately so stale callbacks cannot overwrite a newly selected node; and blur behavior is configurable between `CommitOnBlur` and `CancelOnBlur`."
            }
        }
    }

    #[cfg(not(feature = "workbench"))]
    script_mod! {
        use mod.prelude.widgets.*
        use mod.widgets.*
        mod.web_pages = mod.web_pages || {}
        mod.web_pages.InlineRenamePage = View{ visible: false }
    }
}

mod prop_script {
    use makepad_kit::makepad_widgets::*;

    #[cfg(feature = "inspector")]
    script_mod! {
            use mod.prelude.widgets.*
            use mod.widgets.*
            use mod.kit.*
            use mod.web_ui.*

            mod.web_pages = mod.web_pages || {}

            // K-046 PropertyGrid (`property-grid/default`, `property-grid/mixed-values`)
            mod.web_pages.PropertyGridPage = FlowView{
            width: Fill height: Fit flow: Down spacing: 22

            ShowcaseFigure{
                PreviewStage{
                    FlowView{
                        width: 560 height: Fit flow: Down spacing: 12
                        pgrid_hero := KitPropertyGrid{
                            width: Fill
                            a11y_name: "Batch operator property grid"
                        }
                        FlowView{
                            width: Fill height: Fit flow: Right align: Align{ y: 0.5 } spacing: 8
                            pgrid_mixed_btn := KitButtonOutline{
                                height: 28 draw_bg.border_radius: 8.0 text: "Select Mixed (A=1, B=2)"
                            }
                            pgrid_batch3_btn := KitButtonOutline{
                                height: 28 draw_bg.border_radius: 8.0 text: "Batch Parallelism = 3"
                            }
                            pgrid_readonly_btn := KitButtonOutline{
                                height: 28 draw_bg.border_radius: 8.0 text: "Lock B (Policy: Reject)"
                            }
                        }
                        pgrid_status := KitLabelCaption{
                            width: Fill
                            text: "property-grid/mixed-values · Commits: 0 · Parallelism: Mixed (A=1, B=2)"
                        }
                    }
                }
                CodeTray{
                    CodeNums{ text: " 1\n 2\n 3\n 4\n 5\n 6\n 7\n 8" }
                    CodeBody{
                        text: "// Cargo.toml: makepad-kit = { ..., features = [\"inspector\"] }\nuse mod.kit.*\n\ngrid := KitPropertyGrid{ width: Fill }\ngrid.set_descriptors(cx, sample_c3_property_descriptors());\ngrid.set_targets(cx, vec![target_a, target_b]); // A=1, B=2 -> displays Mixed, 0 noop writes!\nif let Some(patch) = grid.batch_edit_requested(actions) {\n    apply_property_patch_to_targets(&mut targets, &patch); // Strictly 1 intent for edited key\n}"
                    }
                }
            }

            H2{ text: "Descriptor Binding, `Mixed` Multi-Target Display & Partial Read-Only Policies" }
            BodyCopy{
                text: "`KitPropertyGrid` consumes domain-agnostic `PropertyDescriptor` definitions (reusing `KitField`, `KitNumberInput`, `KitSwitchSm`, and `KitSelectSm` with zero `graph` coupling). When target `A` has `parallelism = 1` and target `B` has `parallelism = 2`, the row displays `Mixed` without writing `0` on focus/blur; editing it to `3` emits strictly one `PropertyBatchPatch` covering only `parallelism`."
            }
        }

        // K-047 InspectorPanel (`inspector-panel/default`, `inspector-panel/stale-target`)
        mod.web_pages.InspectorPanelPage = FlowView{
            width: Fill height: Fit flow: Down spacing: 22

            ShowcaseFigure{
                PreviewStage{
                    FlowView{
                        width: 560 height: Fit flow: Down spacing: 12
                        ip_hero := KitInspectorPanel{
                            width: Fill
                            a11y_name: "Workspace entity inspector"
                        }
                        FlowView{
                            width: Fill height: Fit flow: Right align: Align{ y: 0.5 } spacing: 8
                            ip_sel_a_btn := KitButtonOutline{
                                height: 28 draw_bg.border_radius: 8.0 text: "Select A (Normalize)"
                            }
                            ip_sel_b_btn := KitButtonOutline{
                                height: 28 draw_bg.border_radius: 8.0 text: "Select B (AnomalyGate)"
                            }
                            ip_empty_btn := KitButtonOutline{
                                height: 28 draw_bg.border_radius: 8.0 text: "Clear Selection"
                            }
                        }
                        FlowView{
                            width: Fill height: Fit flow: Right align: Align{ y: 0.5 } spacing: 8
                            ip_dirty_a_btn := KitButtonOutline{
                                height: 28 draw_bg.border_radius: 8.0 text: "Stage Dirty Edit + Async"
                            }
                            ip_late_fail_btn := KitButtonOutline{
                                height: 28 draw_bg.border_radius: 8.0 text: "Deliver Late A Failure"
                            }
                        }
                        ip_status := KitLabelCaption{
                            width: Fill
                            text: "inspector-panel/stale-target · Active: n-norm · Dirty: false · Stale Discarded: 0"
                        }
                    }
                }
                CodeTray{
                    CodeNums{ text: " 1\n 2\n 3\n 4\n 5\n 6\n 7\n 8\n 9" }
                    CodeBody{
                        text: "// Cargo.toml: makepad-kit = { ..., features = [\"inspector\"] }\nuse mod.kit.*\n\ninspector := KitInspectorPanel{ width: Fill }\n// Switching away from a dirty target surfaces Save & switch / Discard / Keep editing:\nif !inspector.request_select_targets(cx, vec![target_b]) {\n    // Pending confirmation preserved even if panel is temporarily hidden!\n}\n// `(entity_id, expected_revision)` tickets automatically discard late A results after switching to B."
                    }
                }
            }

            H2{ text: "Dirty-Draft Switch Guard & `(entity_id, revision)` Async Token Isolation" }
            BodyCopy{
                text: "`KitInspectorPanel` coordinates collapsible property groups, empty-selection state, and unsaved draft transitions. Selecting entity `B` while entity `A` has staged edits or an in-flight async validation prompts `Save & switch`, `Discard`, or `Keep editing`; hiding and re-showing the panel preserves the pending decision, and any late response carrying `A`'s `(entity_id, revision)` token is discarded without polluting `B`."
            }
        }
    }

    #[cfg(not(feature = "inspector"))]
    script_mod! {
        use mod.prelude.widgets.*
        use mod.widgets.*
        mod.web_pages = mod.web_pages || {}
        mod.web_pages.PropertyGridPage = View{ visible: false }
        mod.web_pages.InspectorPanelPage = View{ visible: false }
    }
}

mod md_script {
    use makepad_kit::makepad_widgets::*;

    #[cfg(feature = "rich-text")]
    script_mod! {
            use mod.prelude.widgets.*
            use mod.widgets.*
            use mod.kit.*
            use mod.web_ui.*

            mod.web_pages = mod.web_pages || {}

            // K-048 MarkdownView (`markdown-view/default`, `markdown-view/link-intent`)
            mod.web_pages.MarkdownViewPage = FlowView{
            width: Fill height: Fit flow: Down spacing: 22

            ShowcaseFigure{
                PreviewStage{
                    FlowView{
                        width: 580 height: Fit flow: Down spacing: 12
                        FlowView{
                            width: Fill height: Fit flow: Right align: Align{ y: 0.5 } spacing: 8
                            md_doc1_btn := KitButtonOutline{
                                height: 28 draw_bg.border_radius: 8.0 text: "Operator Spec Doc"
                            }
                            md_doc2_btn := KitButtonOutline{
                                height: 28 draw_bg.border_radius: 8.0 text: "Release Notes Doc"
                            }
                        }
                        md_hero := KitMarkdownView{
                            width: Fill
                            a11y_name: "Operator specification markdown"
                        }
                        md_status := KitLabelCaption{
                            width: Fill
                            text: "markdown-view/link-intent · Epoch: 1 · Host owns link & resource intents"
                        }
                    }
                }
                CodeTray{
                    CodeNums{ text: " 1\n 2\n 3\n 4\n 5\n 6\n 7\n 8" }
                    CodeBody{
                        text: "// Cargo.toml: makepad-kit = { ..., features = [\"rich-text\"] }\nuse mod.kit.*\n\ndoc_view := KitMarkdownView{ width: Fill }\ndoc_view.set_markdown(cx, markdown_source);\nif let Some((_, url, _)) = doc_view.link_activated(actions) {\n    // Host decides whether/how to open `url`; `javascript:` & `file://` degrade locally!\n}"
                    }
                }
            }

            H2{ text: "Host-Owned Link/Resource Intents, Line-Number-Free Copy & Local Degradation" }
            BodyCopy{
                text: "`KitMarkdownView` renders CJK/Latin wrapped paragraphs, headings, lists, blockquotes, and fenced code blocks without executing embedded `<script>`/`<iframe>` tags or arbitrary local filesystem requests. Code copy writes pure `raw_code` without line numbers, safe links emit `LinkActivated` intents for the host application, and malformed or disallowed URLs degrade locally without blocking sibling content."
            }
        }
    }

    #[cfg(not(feature = "rich-text"))]
    script_mod! {
        use mod.prelude.widgets.*
        use mod.widgets.*
        mod.web_pages = mod.web_pages || {}
        mod.web_pages.MarkdownViewPage = View{ visible: false }
    }
}

pub fn register_scripts(vm: &mut ScriptVm) {
    rename_script::script_mod(vm);
    prop_script::script_mod(vm);
    md_script::script_mod(vm);
}

#[cfg(any(feature = "workbench", feature = "inspector", feature = "rich-text"))]
#[derive(Default)]
pub struct InspectorPagesState {
    #[cfg(feature = "workbench")]
    ir_reject_next: bool,
    #[cfg(feature = "workbench")]
    ir_rev: u64,
    #[cfg(feature = "inspector")]
    pg_targets: Vec<PropertyTargetSnapshot>,
    #[cfg(feature = "inspector")]
    pg_commits: usize,
    #[cfg(feature = "inspector")]
    pg_lock_b_mode: u8,
    #[cfg(feature = "inspector")]
    ip_target_a: Option<PropertyTargetSnapshot>,
    #[cfg(feature = "inspector")]
    ip_target_b: Option<PropertyTargetSnapshot>,
    #[cfg(feature = "inspector")]
    ip_saved_ticket_a: Option<InspectorValidationTicket>,
    #[cfg(feature = "inspector")]
    ip_stale_discarded: usize,
}

#[cfg(any(feature = "workbench", feature = "inspector", feature = "rich-text"))]
impl InspectorPagesState {
    pub fn init(&mut self, cx: &mut Cx, ui: &WidgetRef) {
        let _ = (&mut *cx, ui);
        #[cfg(feature = "workbench")]
        {
            self.ir_reject_next = false;
            self.ir_rev = 1;
            ui.kit_inline_rename(cx, ids!(ir_hero)).bind_target(
                cx,
                "n-norm",
                "Feature Normalize",
                1,
            );
        }
        #[cfg(feature = "inspector")]
        {
            let descs = sample_c3_property_descriptors();
            let (a, b) = sample_c3_targets_mixed();
            self.pg_targets = vec![a.clone(), b.clone()];
            self.pg_commits = 0;
            self.pg_lock_b_mode = 0;
            let pg = ui.kit_property_grid(cx, ids!(pgrid_hero));
            pg.set_descriptors(cx, descs.clone());
            pg.set_targets(cx, self.pg_targets.clone());

            self.ip_target_a = Some(a.clone());
            self.ip_target_b = Some(b);
            self.ip_saved_ticket_a = None;
            self.ip_stale_discarded = 0;
            let ip = ui.kit_inspector_panel(cx, ids!(ip_hero));
            ip.set_descriptors(cx, descs);
            ip.force_set_targets(cx, vec![a]);
        }
        #[cfg(feature = "rich-text")]
        {
            ui.kit_markdown_view(cx, ids!(md_hero))
                .set_markdown(cx, sample_c3_markdown_primary());
        }
    }

    pub fn handle_actions(
        &mut self,
        cx: &mut Cx,
        ui: &WidgetRef,
        actions: &Actions,
    ) -> Option<String> {
        let _ = (&mut *cx, ui, actions);
        #[cfg(feature = "workbench")]
        {
            let ir = ui.kit_inline_rename(cx, ids!(ir_hero));
            if ui.button(cx, ids!(ir_edit_btn)).clicked(actions) {
                let _ = ir.start_edit(cx);
                return Some("Started InlineRename edit".to_owned());
            }
            if ui.button(cx, ids!(ir_reject_toggle_btn)).clicked(actions) {
                self.ir_reject_next = !self.ir_reject_next;
                let lbl = if self.ir_reject_next {
                    "Reject Next: ON"
                } else {
                    "Reject Next: OFF"
                };
                ui.button(cx, ids!(ir_reject_toggle_btn)).set_text(cx, lbl);
                return Some(format!("InlineRename {lbl}"));
            }
            if ui.button(cx, ids!(ir_blur_policy_btn)).clicked(actions) {
                let cur = ir
                    .borrow()
                    .map(|r| r.blur_policy())
                    .unwrap_or(InlineRenameBlurPolicy::CommitOnBlur);
                let (next, txt) = if cur == InlineRenameBlurPolicy::CommitOnBlur {
                    (InlineRenameBlurPolicy::CancelOnBlur, "Blur: Cancel")
                } else {
                    (InlineRenameBlurPolicy::CommitOnBlur, "Blur: Commit")
                };
                ir.set_blur_policy(next);
                ui.button(cx, ids!(ir_blur_policy_btn)).set_text(cx, txt);
                return Some(format!("InlineRename {txt}"));
            }
            if ui.button(cx, ids!(ir_delete_target_btn)).clicked(actions) {
                let _ = ir.notify_target_deleted(cx, "n-norm");
                let _ = ir.notify_target_deleted(cx, "n-audit");
                ui.label(cx, ids!(ir_status)).set_text(
                    cx,
                    "inline-rename/rename-rejected · Active target deleted (session cleaned, stale callbacks blocked)",
                );
                return Some("Deleted active InlineRename target".to_owned());
            }
            if ui.button(cx, ids!(ir_rebind_btn)).clicked(actions) {
                self.ir_rev = 1;
                ir.bind_target(cx, "n-audit", "Anomaly Gate", 1);
                ui.label(cx, ids!(ir_status)).set_text(
                    cx,
                    "inline-rename/default · Target: n-audit · Rev: 1 · Rebound cleanly",
                );
                return Some("Rebound InlineRename to n-audit".to_owned());
            }
            if let Some(ticket) = ir.commit_requested(actions) {
                if self.ir_reject_next {
                    let _ = ir.reject_commit(
                        cx,
                        &ticket,
                        "Server rejected: duplicate operator name in stage.",
                    );
                    ui.label(cx, ids!(ir_status)).set_text(
                        cx,
                        "inline-rename/rename-rejected · Rejected by host (draft & focus preserved)",
                    );
                    return Some("InlineRename rejected (draft preserved)".to_owned());
                }
                self.ir_rev = ticket.expected_revision + 1;
                let _ = ir.accept_commit(cx, &ticket, &ticket.proposed_name, self.ir_rev);
                ui.label(cx, ids!(ir_status)).set_text(
                    cx,
                    &format!(
                        "inline-rename/default · Committed `{}` (rev {})",
                        ticket.proposed_name, self.ir_rev
                    ),
                );
                return Some(format!("Renamed to `{}`", ticket.proposed_name));
            }
            if let Some((tid, restored)) = ir.cancelled(actions) {
                ui.label(cx, ids!(ir_status)).set_text(
                    cx,
                    &format!("inline-rename/default · Cancelled `{tid}` -> restored `{restored}`"),
                );
                return Some("InlineRename cancelled via Escape/blur".to_owned());
            }
        }

        #[cfg(feature = "inspector")]
        {
            let pg = ui.kit_property_grid(cx, ids!(pgrid_hero));
            if ui.button(cx, ids!(pgrid_mixed_btn)).clicked(actions) {
                let (a, b) = sample_c3_targets_mixed();
                self.pg_targets = vec![a, b];
                self.pg_lock_b_mode = 0;
                pg.set_partial_read_only_policy(cx, PartialReadOnlyPolicy::RejectAll);
                pg.set_targets(cx, self.pg_targets.clone());
                ui.button(cx, ids!(pgrid_readonly_btn))
                    .set_text(cx, "Lock B (Policy: Reject)");
                ui.label(cx, ids!(pgrid_status)).set_text(
                    cx,
                    &format!(
                        "property-grid/mixed-values · Commits: {} · Parallelism: Mixed (A=1, B=2)",
                        self.pg_commits
                    ),
                );
                return Some("Reset PropertyGrid to Mixed (A=1, B=2)".to_owned());
            }
            if ui.button(cx, ids!(pgrid_batch3_btn)).clicked(actions) {
                let _ = pg.commit_property_edit(cx, "parallelism", PropertyValue::Number(3.0));
            }
            if ui.button(cx, ids!(pgrid_readonly_btn)).clicked(actions) {
                self.pg_lock_b_mode = (self.pg_lock_b_mode + 1) % 3;
                let (mut a, mut b) = sample_c3_targets_mixed();
                let lbl = match self.pg_lock_b_mode {
                    1 => {
                        b.read_only_keys.insert("parallelism".to_owned());
                        pg.set_partial_read_only_policy(cx, PartialReadOnlyPolicy::RejectAll);
                        "B Locked (RejectAll)"
                    }
                    2 => {
                        b.read_only_keys.insert("parallelism".to_owned());
                        pg.set_partial_read_only_policy(
                            cx,
                            PartialReadOnlyPolicy::ApplyWritableOnly,
                        );
                        "B Locked (WritableOnly)"
                    }
                    _ => {
                        let _ = &mut a;
                        pg.set_partial_read_only_policy(cx, PartialReadOnlyPolicy::RejectAll);
                        "Lock B (Policy: Reject)"
                    }
                };
                self.pg_targets = vec![a, b];
                pg.set_targets(cx, self.pg_targets.clone());
                ui.button(cx, ids!(pgrid_readonly_btn)).set_text(cx, lbl);
                return Some(format!("PropertyGrid {lbl}"));
            }
            if let Some(patch) = pg.batch_edit_requested(actions) {
                let updated = apply_property_patch_to_targets(&mut self.pg_targets, &patch);
                self.pg_commits += 1;
                pg.set_targets(cx, self.pg_targets.clone());
                ui.label(cx, ids!(pgrid_status)).set_text(
                    cx,
                    &format!(
                        "property-grid/mixed-values · Commits: {} · Updated `{}` on {updated} target(s) (skipped read-only: {})",
                        self.pg_commits,
                        patch.key,
                        patch.skipped_read_only_targets.len()
                    ),
                );
                return Some(format!("PropertyGrid batch-edited `{}`", patch.key));
            }
            if let Some((key, reason)) = pg.edit_rejected(actions) {
                ui.label(cx, ids!(pgrid_status)).set_text(
                    cx,
                    &format!("property-grid/mixed-values · Rejected `{key}`: {reason:?}"),
                );
                return Some(format!("PropertyGrid rejected `{key}`"));
            }

            let ip = ui.kit_inspector_panel(cx, ids!(ip_hero));
            if ui.button(cx, ids!(ip_sel_a_btn)).clicked(actions) {
                if let Some(a) = self.ip_target_a.clone() {
                    let ok = ip.request_select_targets(cx, vec![a]);
                    let note = if ok {
                        "Switched to A"
                    } else {
                        "Blocked by dirty draft (choose Save / Discard / Keep)"
                    };
                    ui.label(cx, ids!(ip_status)).set_text(
                        cx,
                        &format!(
                            "inspector-panel/stale-target · Active: {:?} · {note}",
                            ip.target_ids()
                        ),
                    );
                    return Some(format!("InspectorPanel: {note}"));
                }
            }
            if ui.button(cx, ids!(ip_sel_b_btn)).clicked(actions) {
                if let Some(b) = self.ip_target_b.clone() {
                    let ok = ip.request_select_targets(cx, vec![b]);
                    let note = if ok {
                        "Switched to B"
                    } else {
                        "Blocked by dirty draft (choose Save / Discard / Keep)"
                    };
                    ui.label(cx, ids!(ip_status)).set_text(
                        cx,
                        &format!(
                            "inspector-panel/stale-target · Active: {:?} · {note}",
                            ip.target_ids()
                        ),
                    );
                    return Some(format!("InspectorPanel: {note}"));
                }
            }
            if ui.button(cx, ids!(ip_empty_btn)).clicked(actions) {
                let ok = ip.request_select_targets(cx, Vec::new());
                let note = if ok {
                    "Cleared selection"
                } else {
                    "Clear blocked by dirty draft"
                };
                ui.label(cx, ids!(ip_status))
                    .set_text(cx, &format!("inspector-panel/default · {note}"));
                return Some(note.to_owned());
            }
            if ui.button(cx, ids!(ip_dirty_a_btn)).clicked(actions) {
                let _ = ip.stage_edit(cx, "parallelism", PropertyValue::Number(16.0));
                self.ip_saved_ticket_a = ip.begin_save_validation(cx);
                ui.label(cx, ids!(ip_status)).set_text(
                    cx,
                    "inspector-panel/stale-target · Staged edit + in-flight async ticket (now click Select B!)",
                );
                return Some("Started in-flight Inspector validation".to_owned());
            }
            if ui.button(cx, ids!(ip_late_fail_btn)).clicked(actions) {
                if let Some(ticket) = self.ip_saved_ticket_a.clone() {
                    let out = ip.complete_validation(
                        cx,
                        &ticket,
                        Err("Late async error from entity A".to_owned()),
                    );
                    if out == Some(InspectorAsyncOutcome::DiscardedStale) {
                        self.ip_stale_discarded += 1;
                    }
                    ui.label(cx, ids!(ip_status)).set_text(
                        cx,
                        &format!(
                            "inspector-panel/stale-target · Late ticket outcome: {out:?} · Stale Discarded: {}",
                            self.ip_stale_discarded
                        ),
                    );
                    return Some(format!("Late ticket outcome: {out:?}"));
                }
            }
            if let Some(ticket) = ip.validation_requested(actions) {
                if self
                    .ip_saved_ticket_a
                    .as_ref()
                    .is_some_and(|held| held.ticket_seq == ticket.ticket_seq)
                {
                    return None;
                }
                let mut cur_targets = ip
                    .borrow()
                    .map(|p| p.state().grid().targets().to_vec())
                    .unwrap_or_default();
                for patch in &ticket.patches {
                    let _ = apply_property_patch_to_targets(&mut cur_targets, patch);
                }
                for t in &cur_targets {
                    if t.target_id == "n-norm" {
                        self.ip_target_a = Some(t.clone());
                    } else if t.target_id == "n-audit" {
                        self.ip_target_b = Some(t.clone());
                    }
                }
                let out = ip.complete_validation(cx, &ticket, Ok(cur_targets));
                ui.label(cx, ids!(ip_status)).set_text(
                    cx,
                    &format!(
                        "inspector-panel/default · Applied validation ({out:?}) · Active: {:?}",
                        ip.target_ids()
                    ),
                );
                return Some("InspectorPanel applied changes".to_owned());
            }
        }

        #[cfg(feature = "rich-text")]
        {
            let md = ui.kit_markdown_view(cx, ids!(md_hero));
            if ui.button(cx, ids!(md_doc1_btn)).clicked(actions) {
                md.set_markdown(cx, sample_c3_markdown_primary());
                ui.label(cx, ids!(md_status)).set_text(
                    cx,
                    &format!(
                        "markdown-view/link-intent · Epoch: {} · Loaded Operator Spec",
                        md.doc_epoch()
                    ),
                );
                return Some("Switched MarkdownView to Operator Spec".to_owned());
            }
            if ui.button(cx, ids!(md_doc2_btn)).clicked(actions) {
                md.set_markdown(cx, sample_c3_markdown_secondary());
                ui.label(cx, ids!(md_status)).set_text(
                    cx,
                    &format!(
                        "markdown-view/default · Epoch: {} · Loaded Release Notes (0 stale blocks)",
                        md.doc_epoch()
                    ),
                );
                return Some("Switched MarkdownView to Release Notes".to_owned());
            }
            if let Some((_, url, _)) = md.link_activated(actions) {
                ui.label(cx, ids!(md_status)).set_text(
                    cx,
                    &format!("markdown-view/link-intent · Host received LinkActivated(`{url}`)"),
                );
                return Some(format!("MarkdownView link intent `{url}`"));
            }
            if let Some((_, raw_url, safety)) = md.link_blocked(actions) {
                ui.label(cx, ids!(md_status)).set_text(
                    cx,
                    &format!(
                        "markdown-view/link-intent · Blocked unsafe link `{raw_url}` ({safety:?})"
                    ),
                );
                return Some("MarkdownView blocked unsafe link".to_owned());
            }
            if let Some((_, src, _)) = md.resource_requested(actions) {
                ui.label(cx, ids!(md_status)).set_text(
                    cx,
                    &format!(
                        "markdown-view/link-intent · Host received ResourceRequested(`{src}`)"
                    ),
                );
                return Some(format!("MarkdownView resource intent `{src}`"));
            }
            if let Some((_, lang, code)) = md.code_copied(actions) {
                ui.label(cx, ids!(md_status)).set_text(
                    cx,
                    &format!(
                        "markdown-view/default · Copied {lang} ({} bytes, 0 line numbers)",
                        code.len()
                    ),
                );
                return Some(format!("Copied {lang} code block without line numbers"));
            }
        }

        None
    }
}
