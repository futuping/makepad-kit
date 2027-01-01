//! Inline entity rename control (`K-045 KitInlineRename`, `features = ["workbench"]`).
//!
//! Switches cleanly between a `shadcn/ui Base` Ghost display trigger (`Enter` / `F2` / click)
//! and an IME-safe `KitTextInputSm` editor holding `(target_id, original_name, draft, revision)`:
//! - IME candidate `Enter` stays in edit mode without prematurely submitting.
//! - Host rejection (`reject_commit`) stays in edit mode, preserves 100% of `draft`, and renders
//!   a readable inline validation error.
//! - Target deletion (`notify_target_deleted`) cleans up active edit sessions and prevents late
//!   async callbacks from writing to newly selected nodes.
//! - Blur policy is explicitly configurable (`CommitOnBlur` vs `CancelOnBlur`), and `Escape`
//!   restores `original_name` while returning keyboard focus to the display trigger.
use crate::{
    components::text_input::{KitTextInput, KitTextInputWidgetRefExt},
    makepad_widgets::{makepad_draw::text::selection::Cursor, widget::WidgetWeakRef, *},
    navigation,
};
pub use makepad_kit_model::{
    InlineRenameBlurPolicy, InlineRenameOutcome, InlineRenameState, InlineRenameTicket,
};

#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub enum KitInlineRenameAction {
    #[default]
    None,
    EditStarted {
        target_id: String,
    },
    CommitRequested(InlineRenameTicket),
    Cancelled {
        target_id: String,
        restored_name: String,
    },
}

script_mod! {
    use mod.prelude.widgets_internal.*
    use mod.widgets.*
    let p = mod.kit.palette

    mod.kit.KitInlineRenameBase = #(KitInlineRename::register_widget(vm))
    mod.kit.KitInlineRename = set_type_default() do mod.kit.KitInlineRenameBase{
        width: Fill
        height: Fit
        flow: Down
        spacing: 4.0
        clip_x: false
        clip_y: false
        visible: true
        enabled: true
        cancel_on_blur: false
        target_id: "entity-1"
        text: "Untitled"
        a11y_name: "Rename item"

        trigger_btn: mod.kit.KitButtonGhost{
            width: Fill
            height: 28.0
            draw_bg.border_radius: 8.0
            align: Align{ x: 0.0 y: 0.5 }
            padding: Inset{ left: 8.0 right: 8.0 top: 0.0 bottom: 0.0 }
            text: "Untitled"
        }

        editor_input: mod.kit.KitTextInputSm{
            width: Fill
            visible: false
            a11y_name: "Rename editor"
        }

        error_label: mod.kit.KitLabelCaption{
            width: Fill
            visible: false
            a11y: { live: @Polite }
            draw_text +: {
                color: p.destructive_ink
            }
        }
    }
}

#[derive(Script, WidgetRef, WidgetSet, WidgetRegister)]
pub struct KitInlineRename {
    #[uid]
    uid: WidgetUid,
    #[source]
    source: ScriptObjectRef,
    #[walk]
    walk: Walk,
    #[layout]
    layout: Layout,
    #[rust]
    area: Area,

    #[live(true)]
    pub visible: bool,
    #[live(true)]
    pub enabled: bool,
    #[live(false)]
    pub cancel_on_blur: bool,
    #[live]
    pub target_id: ArcStringMut,
    #[live]
    pub text: ArcStringMut,
    #[live]
    pub a11y_name: ArcStringMut,

    #[live]
    trigger_btn: WidgetRef,
    #[live]
    editor_input: WidgetRef,
    #[live]
    error_label: WidgetRef,

    #[rust]
    state: InlineRenameState,
    #[rust]
    seeded: bool,
    #[rust]
    suppress_blur_once: bool,
    #[rust]
    pending_focus_editor: bool,
    #[rust]
    pending_focus_trigger: bool,
    #[rust]
    focus_next_frame: NextFrame,
    #[rust]
    focus_return_override: Option<WidgetWeakRef>,
    #[rust]
    runtime_visible: bool,
    #[rust]
    runtime_enabled: bool,
    #[rust]
    runtime_cancel_on_blur: bool,
}

impl WidgetNode for KitInlineRename {
    fn widget_uid(&self) -> WidgetUid {
        self.uid
    }

    fn walk(&mut self, _cx: &mut Cx) -> Walk {
        self.walk
    }

    fn area(&self) -> Area {
        self.area
    }

    fn visible(&self) -> bool {
        self.visible
    }

    fn set_visible(&mut self, cx: &mut Cx, visible: bool) {
        self.runtime_visible = visible;
        if self.visible != visible {
            self.visible = visible;
            self.redraw(cx);
        }
    }

    fn redraw(&mut self, cx: &mut Cx) {
        self.area.redraw(cx);
        self.trigger_btn.redraw(cx);
        self.editor_input.redraw(cx);
        self.error_label.redraw(cx);
    }

    fn children(&self, visit: &mut dyn FnMut(LiveId, WidgetRef)) {
        visit(live_id!(trigger_btn), self.trigger_btn.clone());
        visit(live_id!(editor_input), self.editor_input.clone());
        visit(live_id!(error_label), self.error_label.clone());
    }

    fn cancel_children_impl(&self, visit: &mut dyn FnMut(LiveId, WidgetRef)) -> bool {
        if !self.visible {
            return false;
        }
        self.children(visit);
        true
    }

    fn find_widgets_from_point(&self, cx: &Cx, point: DVec2, found: &mut dyn FnMut(&WidgetRef)) {
        if self.state.is_editing() {
            self.editor_input.find_widgets_from_point(cx, point, found);
        } else {
            self.trigger_btn.find_widgets_from_point(cx, point, found);
        }
    }
}

impl ScriptHook for KitInlineRename {
    fn on_after_apply(
        &mut self,
        vm: &mut ScriptVm,
        apply: &Apply,
        _scope: &mut Scope,
        _value: ScriptValue,
    ) {
        if apply.is_animate() {
            return;
        }
        if !self.seeded {
            self.seeded = true;
            self.runtime_visible = self.visible;
            self.runtime_enabled = self.enabled;
            self.runtime_cancel_on_blur = self.cancel_on_blur;
            let tid = if self.target_id.as_ref().is_empty() {
                "entity-1"
            } else {
                self.target_id.as_ref()
            };
            self.state = InlineRenameState::new(tid, self.text.as_ref(), 1);
            self.state.set_blur_policy(if self.cancel_on_blur {
                InlineRenameBlurPolicy::CancelOnBlur
            } else {
                InlineRenameBlurPolicy::CommitOnBlur
            });
            self.sync_slots(vm.cx_mut(), true);
        } else if apply.is_reload() {
            self.visible = self.runtime_visible;
            self.enabled = self.runtime_enabled;
            self.cancel_on_blur = self.runtime_cancel_on_blur;
            self.sync_slots(vm.cx_mut(), false);
        } else {
            self.runtime_visible = self.visible;
            self.runtime_enabled = self.enabled;
            self.runtime_cancel_on_blur = self.cancel_on_blur;
            self.state.set_blur_policy(if self.cancel_on_blur {
                InlineRenameBlurPolicy::CancelOnBlur
            } else {
                InlineRenameBlurPolicy::CommitOnBlur
            });
            self.sync_slots(vm.cx_mut(), false);
        }
    }
}

impl KitInlineRename {
    pub fn enabled(&self) -> bool {
        self.enabled
    }

    pub fn set_disabled(&mut self, cx: &mut Cx, disabled: bool) {
        let next = !disabled;
        self.runtime_enabled = next;
        if self.enabled != next {
            self.enabled = next;
            if disabled && self.state.is_editing() {
                let _ = self.state.on_escape();
            }
            self.sync_slots(cx, false);
            self.redraw(cx);
        }
    }

    pub fn state(&self) -> &InlineRenameState {
        &self.state
    }

    pub fn is_editing(&self) -> bool {
        self.state.is_editing()
    }

    pub fn blur_policy(&self) -> InlineRenameBlurPolicy {
        self.state.blur_policy()
    }

    pub fn set_blur_policy(&mut self, policy: InlineRenameBlurPolicy) {
        self.cancel_on_blur = policy == InlineRenameBlurPolicy::CancelOnBlur;
        self.runtime_cancel_on_blur = self.cancel_on_blur;
        self.state.set_blur_policy(policy);
    }

    pub fn set_focus_return_target(&mut self, target: Option<WidgetWeakRef>) {
        self.focus_return_override = target;
    }

    pub fn bind_target(
        &mut self,
        cx: &mut Cx,
        target_id: impl Into<String>,
        committed_name: impl Into<String>,
        revision: u64,
    ) {
        let tid = target_id.into();
        let cname = committed_name.into();
        self.target_id.set(&tid);
        self.text.set(&cname);
        self.suppress_blur_once = true;
        self.state.bind_target(tid, cname, revision);
        self.sync_slots(cx, true);
        self.redraw(cx);
    }

    pub fn notify_target_deleted(&mut self, cx: &mut Cx, deleted_target_id: &str) -> bool {
        if self.state.notify_target_deleted(deleted_target_id) {
            self.target_id.set("");
            self.text.set("");
            self.suppress_blur_once = true;
            self.sync_slots(cx, true);
            self.redraw(cx);
            return true;
        }
        false
    }

    pub fn start_edit(&mut self, cx: &mut Cx) -> bool {
        if !self.enabled || !self.state.begin_edit() {
            return false;
        }
        self.pending_focus_trigger = false;
        self.pending_focus_editor = true;
        self.sync_slots(cx, true);
        let ed = self.editor_input.as_kit_text_input();
        if !ed.area().is_empty() {
            self.pending_focus_editor = false;
            ed.focus(cx);
        }
        if let Some(mut inp) = self.editor_input.borrow_mut::<KitTextInput>() {
            let len = inp.text().len();
            inp.inner.set_cursor(
                cx,
                Cursor {
                    index: len,
                    prefer_next_row: false,
                },
                false,
            );
        }
        if self.pending_focus_editor {
            self.focus_next_frame = cx.new_next_frame();
        }
        let tid = self.state.target_id().to_owned();
        self.redraw(cx);
        cx.widget_action(
            self.uid,
            KitInlineRenameAction::EditStarted { target_id: tid },
        );
        true
    }

    pub fn accept_commit(
        &mut self,
        cx: &mut Cx,
        ticket: &InlineRenameTicket,
        accepted_name: impl Into<String>,
        new_revision: u64,
    ) -> bool {
        let name = accepted_name.into();
        if self.state.accept_commit(ticket, &name, new_revision) {
            self.text.set(&name);
            self.suppress_blur_once = true;
            self.pending_focus_editor = false;
            self.pending_focus_trigger = true;
            self.sync_slots(cx, true);
            self.restore_focus_after_close(cx);
            self.redraw(cx);
            return true;
        }
        false
    }

    pub fn reject_commit(
        &mut self,
        cx: &mut Cx,
        ticket: &InlineRenameTicket,
        error_message: impl Into<String>,
    ) -> bool {
        if self.state.reject_commit(ticket, error_message) {
            self.pending_focus_editor = true;
            self.sync_slots(cx, false);
            self.editor_input.as_kit_text_input().focus(cx);
            self.focus_next_frame = cx.new_next_frame();
            self.redraw(cx);
            return true;
        }
        false
    }

    fn restore_focus_after_close(&self, cx: &mut Cx) {
        if let Some(target) = self
            .focus_return_override
            .as_ref()
            .and_then(WidgetWeakRef::upgrade)
        {
            let area = target.area();
            if !area.is_empty() {
                cx.set_key_focus(area);
                return;
            }
        }
        let btn_area = self.trigger_btn.area();
        if !btn_area.is_empty() && self.enabled && !self.state.target_id().is_empty() {
            cx.set_key_focus(btn_area);
        }
    }

    fn sync_slots(&mut self, cx: &mut Cx, reset_editor_text: bool) {
        let editing = self.state.is_editing();
        let has_target = !self.state.target_id().is_empty();
        let committed_label = if has_target || !self.state.committed_name().is_empty() {
            self.state.committed_name()
        } else {
            "(Target deleted)"
        };

        self.trigger_btn.set_visible(cx, !editing);
        self.trigger_btn
            .set_disabled(cx, !self.enabled || !has_target);
        self.trigger_btn.set_text(cx, committed_label);

        self.editor_input.set_visible(cx, editing);
        if let Some(mut inp) = self.editor_input.borrow_mut::<KitTextInput>() {
            let label = if self.a11y_name.as_ref().is_empty() {
                "Rename editor"
            } else {
                self.a11y_name.as_ref()
            };
            inp.a11y_name.set(label);
            inp.set_enabled(cx, self.enabled);
            inp.set_read_only(cx, self.state.is_awaiting_host());
            inp.set_invalid(cx, self.state.error().is_some());
            if let Some(draft) = self.state.draft() {
                if reset_editor_text {
                    inp.set_text_reset(cx, draft);
                } else if inp.text() != draft {
                    let _ = inp.sync_external_text(cx, draft);
                }
            }
        }

        if let Some(err) = self.state.error() {
            self.error_label.set_visible(cx, editing);
            self.error_label.set_text(cx, err);
        } else {
            self.error_label.set_visible(cx, false);
            self.error_label.set_text(cx, "");
        }
    }

    fn process_outcome(&mut self, cx: &mut Cx, outcome: InlineRenameOutcome, restore_focus: bool) {
        match outcome {
            InlineRenameOutcome::HandledByIme | InlineRenameOutcome::Ignored => {}
            InlineRenameOutcome::UnchangedNoOp => {
                self.suppress_blur_once = true;
                self.pending_focus_editor = false;
                self.sync_slots(cx, true);
                if restore_focus {
                    self.pending_focus_trigger = true;
                    self.restore_focus_after_close(cx);
                }
                self.redraw(cx);
            }
            InlineRenameOutcome::ValidationFailed(_) => {
                self.sync_slots(cx, false);
                self.redraw(cx);
            }
            InlineRenameOutcome::CommitRequested(ticket) => {
                self.sync_slots(cx, false);
                self.redraw(cx);
                cx.widget_action(self.uid, KitInlineRenameAction::CommitRequested(ticket));
            }
            InlineRenameOutcome::Cancelled {
                target_id,
                restored_name,
            } => {
                self.suppress_blur_once = true;
                self.pending_focus_editor = false;
                self.sync_slots(cx, true);
                if restore_focus {
                    self.pending_focus_trigger = true;
                    self.restore_focus_after_close(cx);
                }
                self.redraw(cx);
                cx.widget_action(
                    self.uid,
                    KitInlineRenameAction::Cancelled {
                        target_id,
                        restored_name,
                    },
                );
            }
        }
    }
}

impl Widget for KitInlineRename {
    fn is_interactive(&self) -> bool {
        false
    }

    fn handle_event(&mut self, cx: &mut Cx, event: &Event, scope: &mut Scope) {
        if !self.visible {
            return;
        }

        if let Some(_ne) = self.focus_next_frame.is_event(event) {
            if self.state.is_editing() && self.pending_focus_editor {
                let ed = self.editor_input.as_kit_text_input();
                if !ed.area().is_empty() {
                    self.pending_focus_editor = false;
                    ed.focus(cx);
                }
            } else if !self.state.is_editing() && self.pending_focus_trigger {
                self.pending_focus_trigger = false;
                self.restore_focus_after_close(cx);
            }
        }

        if !self.state.is_editing() {
            if self.enabled {
                if let Event::KeyDown(ke) = event {
                    if ke.key_code == KeyCode::F2
                        && !self.trigger_btn.area().is_empty()
                        && cx.has_key_focus(self.trigger_btn.area())
                    {
                        let _ = self.start_edit(cx);
                        return;
                    }
                }
            }
            let child_acts = cx.capture_actions(|cx| {
                self.trigger_btn.handle_event(cx, event, scope);
            });
            if self.trigger_btn.as_button().clicked(&child_acts) {
                let _ = self.start_edit(cx);
            }
            return;
        }

        // Active edit mode:
        let editor_ref = self.editor_input.as_kit_text_input();
        let composing_before = editor_ref.is_composing() || self.state.is_composing();

        if let Event::KeyDown(ke) = event {
            if editor_ref.focused(cx) {
                if ke.key_code == KeyCode::Escape {
                    if composing_before {
                        // Let `KitTextInput` clear IME preedit first!
                        self.editor_input.handle_event(cx, event, scope);
                        self.state.set_composing(editor_ref.is_composing());
                        return;
                    }
                    let outcome = self.state.on_escape();
                    self.process_outcome(cx, outcome, true);
                    return;
                }
                if matches!(ke.key_code, KeyCode::ReturnKey | KeyCode::NumpadEnter) {
                    if composing_before {
                        self.editor_input.handle_event(cx, event, scope);
                        self.state.set_composing(editor_ref.is_composing());
                        let live_txt = self.editor_input.text();
                        self.state.update_draft(live_txt);
                        return;
                    }
                    self.state.update_draft(self.editor_input.text());
                    let outcome = self.state.on_enter();
                    self.process_outcome(cx, outcome, true);
                    return;
                }
            }
        }

        let child_acts = cx.capture_actions(|cx| {
            self.editor_input.handle_event(cx, event, scope);
        });
        self.state.set_composing(editor_ref.is_composing());

        if editor_ref.escaped(&child_acts) && self.state.is_editing() {
            let outcome = self.state.on_escape();
            self.process_outcome(cx, outcome, true);
            return;
        }

        if let Some(next_text) = editor_ref.changed(&child_acts) {
            self.state.update_draft(next_text);
            self.sync_slots(cx, false);
        }

        if let Some((submitted_text, _)) = editor_ref.returned(&child_acts) {
            self.state.update_draft(submitted_text);
            let outcome = self.state.on_enter();
            self.process_outcome(cx, outcome, true);
            return;
        }

        if editor_ref.key_focus_lost(&child_acts) {
            if self.suppress_blur_once {
                self.suppress_blur_once = false;
            } else if self.state.is_editing() && !self.state.is_awaiting_host() {
                self.state.update_draft(self.editor_input.text());
                let outcome = self.state.on_blur();
                self.process_outcome(cx, outcome, false);
            }
        }

        let _ = navigation::is_keyboard_modality(cx);
    }

    fn draw_walk(&mut self, cx: &mut Cx2d, scope: &mut Scope, walk: Walk) -> DrawStep {
        if !self.visible {
            return DrawStep::done();
        }
        cx.begin_turtle(walk, self.layout);
        if self.state.is_editing() {
            let ew = self.editor_input.walk(cx);
            let _ = self.editor_input.draw_walk(cx, scope, ew);
            if self.pending_focus_editor {
                let ed = self.editor_input.as_kit_text_input();
                if !ed.area().is_empty() {
                    ed.focus(cx.cx.cx);
                    self.focus_next_frame = cx.cx.cx.new_next_frame();
                }
            }
            if self.error_label.visible() {
                let err_w = self.error_label.walk(cx);
                let _ = self.error_label.draw_walk(cx, scope, err_w);
            }
        } else {
            let tw = self.trigger_btn.walk(cx);
            let _ = self.trigger_btn.draw_walk(cx, scope, tw);
            if self.pending_focus_trigger {
                self.restore_focus_after_close(cx.cx.cx);
                self.focus_next_frame = cx.cx.cx.new_next_frame();
            }
        }
        cx.end_turtle_with_area(&mut self.area);
        DrawStep::done()
    }
}

impl KitInlineRenameRef {
    pub fn is_editing(&self) -> bool {
        self.borrow().is_some_and(|r| r.is_editing())
    }

    pub fn committed_name(&self) -> String {
        self.borrow()
            .map(|r| r.state().committed_name().to_owned())
            .unwrap_or_default()
    }

    pub fn draft(&self) -> Option<String> {
        self.borrow()
            .and_then(|r| r.state().draft().map(str::to_owned))
    }

    pub fn error(&self) -> Option<String> {
        self.borrow()
            .and_then(|r| r.state().error().map(str::to_owned))
    }

    pub fn set_blur_policy(&self, policy: InlineRenameBlurPolicy) {
        if let Some(mut r) = self.borrow_mut() {
            r.set_blur_policy(policy);
        }
    }

    pub fn set_disabled(&self, cx: &mut Cx, disabled: bool) {
        if let Some(mut r) = self.borrow_mut() {
            r.set_disabled(cx, disabled);
        }
    }

    pub fn set_focus_return_target(&self, target: Option<WidgetWeakRef>) {
        if let Some(mut r) = self.borrow_mut() {
            r.set_focus_return_target(target);
        }
    }

    pub fn bind_target(
        &self,
        cx: &mut Cx,
        target_id: impl Into<String>,
        committed_name: impl Into<String>,
        revision: u64,
    ) {
        if let Some(mut r) = self.borrow_mut() {
            r.bind_target(cx, target_id, committed_name, revision);
        }
    }

    pub fn notify_target_deleted(&self, cx: &mut Cx, deleted_target_id: &str) -> bool {
        self.borrow_mut()
            .is_some_and(|mut r| r.notify_target_deleted(cx, deleted_target_id))
    }

    pub fn start_edit(&self, cx: &mut Cx) -> bool {
        self.borrow_mut().is_some_and(|mut r| r.start_edit(cx))
    }

    pub fn accept_commit(
        &self,
        cx: &mut Cx,
        ticket: &InlineRenameTicket,
        accepted_name: impl Into<String>,
        new_revision: u64,
    ) -> bool {
        self.borrow_mut()
            .is_some_and(|mut r| r.accept_commit(cx, ticket, accepted_name, new_revision))
    }

    pub fn reject_commit(
        &self,
        cx: &mut Cx,
        ticket: &InlineRenameTicket,
        error_message: impl Into<String>,
    ) -> bool {
        self.borrow_mut()
            .is_some_and(|mut r| r.reject_commit(cx, ticket, error_message))
    }

    pub fn commit_requested(&self, actions: &Actions) -> Option<InlineRenameTicket> {
        for act in actions.filter_widget_actions(self.widget_uid()) {
            if let KitInlineRenameAction::CommitRequested(t) = act.cast() {
                return Some(t);
            }
        }
        None
    }

    pub fn cancelled(&self, actions: &Actions) -> Option<(String, String)> {
        for act in actions.filter_widget_actions(self.widget_uid()) {
            if let KitInlineRenameAction::Cancelled {
                target_id,
                restored_name,
            } = act.cast()
            {
                return Some((target_id, restored_name));
            }
        }
        None
    }
}
