//! Multi-chip tag input (`K-054 KitTagInput`) aligned with `shadcn/ui Base`.
//!
//! Combines `KitTextInput` with removable tag chips whose stable `id`s are strictly separated
//! from display `label`s. Host controls deduplication (`ByIdOnly`, `ExactLabel`,
//! `CaseInsensitiveLabel`), delimiters, `max_tags`, and `max_tag_chars`. Strictly protects
//! CJK IME preedit (`is_composing()`) so commas, Enter, and Backspace during composition only
//! edit preedit text and NEVER split tags or delete chips!

use crate::{components::text_input::KitTextInputWidgetExt, makepad_widgets::*};
pub use makepad_kit_model::{
    TagBatchReport, TagDedupPolicy, TagFocusTarget, TagInputPolicy, TagInputState, TagItem,
    TagKeyOutcome, TagRejectReason,
};

const MAX_CHIP_SLOTS: usize = 12;

#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub enum KitTagInputAction {
    #[default]
    None,
    Added(Vec<TagItem>),
    Removed(TagItem),
    Rejected(TagRejectReason),
}

script_mod! {
    use mod.prelude.widgets_internal.*
    use mod.widgets.*
    let p = mod.kit.palette

    mod.kit.TagChipSlot = RoundedView{
        visible: false
        width: Fit
        height: 24.0
        flow: Right
        align: Align{ y: 0.5 }
        padding: Inset{ left: 8.0 right: 3.0 top: 0.0 bottom: 0.0 }
        spacing: 3.0
        clip_x: false
        clip_y: false
        draw_bg +: {
            color_dither: 0.0
            color: p.secondary
            border_color: p.separator
            border_size: 1.0
            border_radius: 6.0
        }
        chip_lbl := mod.kit.KitLabelCaption{
            text: ""
            draw_text +: {
                color: p.secondary_ink
            }
        }
        chip_rm := mod.kit.KitIconButtonGhost{
            width: 18.0
            height: 18.0
            icon_walk: Walk{ width: 11.0 height: 11.0 }
            draw_bg.border_radius: 4.0
            a11y_name: "Remove tag"
            draw_icon.svg: mod.kit.icons.close
        }
    }

    mod.kit.KitTagInputBase = #(KitTagInput::register_widget(vm))
    mod.kit.KitTagInput = set_type_default() do mod.kit.KitTagInputBase{
        width: Fill
        height: Fit
        flow: Down
        spacing: 6.0
        clip_x: false
        clip_y: false
        enabled: true
        max_tags: 12
        by_id_only: false
        label: ""
        description: ""
        placeholder: "Add tag and press Enter or comma..."

        label_row := View{
            visible: false
            width: Fill
            height: Fit
            flow: Right
            spacing: 3.0
            clip_x: false
            clip_y: false
            title_lbl := mod.kit.KitLabel{ text: "" }
        }

        frame := RoundedView{
            width: Fill
            height: Fit
            flow: Right{ wrap: true }
            align: Align{ y: 0.5 }
            padding: Inset{ left: 5.0 right: 6.0 top: 4.0 bottom: 4.0 }
            spacing: 5.0
            clip_x: false
            clip_y: false
            draw_bg +: {
                color_dither: 0.0
                color: p.input_bg
                border_color: p.input_stroke
                border_size: 1.0
                border_radius: 10.0
            }

            chip_0 := mod.kit.TagChipSlot{ chip_rm +: { a11y_name: "Remove tag 1" } }
            chip_1 := mod.kit.TagChipSlot{ chip_rm +: { a11y_name: "Remove tag 2" } }
            chip_2 := mod.kit.TagChipSlot{ chip_rm +: { a11y_name: "Remove tag 3" } }
            chip_3 := mod.kit.TagChipSlot{ chip_rm +: { a11y_name: "Remove tag 4" } }
            chip_4 := mod.kit.TagChipSlot{ chip_rm +: { a11y_name: "Remove tag 5" } }
            chip_5 := mod.kit.TagChipSlot{ chip_rm +: { a11y_name: "Remove tag 6" } }
            chip_6 := mod.kit.TagChipSlot{ chip_rm +: { a11y_name: "Remove tag 7" } }
            chip_7 := mod.kit.TagChipSlot{ chip_rm +: { a11y_name: "Remove tag 8" } }
            chip_8 := mod.kit.TagChipSlot{ chip_rm +: { a11y_name: "Remove tag 9" } }
            chip_9 := mod.kit.TagChipSlot{ chip_rm +: { a11y_name: "Remove tag 10" } }
            chip_10 := mod.kit.TagChipSlot{ chip_rm +: { a11y_name: "Remove tag 11" } }
            chip_11 := mod.kit.TagChipSlot{ chip_rm +: { a11y_name: "Remove tag 12" } }

            input := mod.kit.KitTextInputSm{
                width: 176.0
                height: 24.0
                a11y_name: "Tag text input"
                empty_text: "Add tag..."
                inner +: {
                    padding: Inset{ left: 4.0 right: 6.0 top: 0.0 bottom: 0.0 }
                }
                draw_chrome +: {
                    fill_color: uniform(#0000)
                    fill_disabled: uniform(#0000)
                    stroke_color: uniform(#0000)
                    stroke_focus: uniform(#0000)
                    halo_color: uniform(#0000)
                    invalid_stroke: uniform(#0000)
                    invalid_focus: uniform(#0000)
                    invalid_halo: uniform(#0000)
                }
            }
        }

        caption_lbl := mod.kit.KitLabelCaption{
            visible: false
            width: Fill
            text: ""
        }
    }
}

#[derive(Script, WidgetRef, WidgetSet, WidgetRegister)]
pub struct KitTagInput {
    #[source]
    source: ScriptObjectRef,
    #[deref]
    view: View,

    #[live(true)]
    pub enabled: bool,
    #[live(12)]
    pub max_tags: u32,
    #[live(false)]
    pub by_id_only: bool,
    #[live]
    pub label: String,
    #[live]
    pub description: String,
    #[live]
    pub placeholder: String,

    #[rust]
    state: TagInputState,
    #[rust]
    seeded: bool,
    #[rust]
    runtime_enabled: bool,
    #[rust]
    runtime_max_tags: u32,
    #[rust]
    runtime_by_id_only: bool,
    #[rust]
    suppressing_echo: bool,
}

impl ScriptHook for KitTagInput {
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
        let cx = vm.cx_mut();
        if !self.seeded && !apply.is_reload() {
            self.seeded = true;
            self.runtime_enabled = self.enabled;
            self.runtime_max_tags = self.max_tags.max(1);
            self.runtime_by_id_only = self.by_id_only;

            self.state.set_policy(TagInputPolicy {
                max_tags: Some(self.runtime_max_tags as usize),
                dedup: if self.by_id_only {
                    TagDedupPolicy::ByIdOnly
                } else {
                    TagDedupPolicy::CaseInsensitiveLabel
                },
                ..TagInputPolicy::default()
            });
        } else if apply.is_reload() {
            self.enabled = self.runtime_enabled;
            self.max_tags = self.runtime_max_tags;
            self.by_id_only = self.runtime_by_id_only;
        } else {
            self.runtime_enabled = self.enabled;
            self.runtime_max_tags = self.max_tags.max(1);
            self.runtime_by_id_only = self.by_id_only;
        }
        self.sync_chips_and_chrome(cx);
    }
}

impl WidgetNode for KitTagInput {
    fn widget_uid(&self) -> WidgetUid {
        self.view.widget_uid()
    }

    fn walk(&mut self, cx: &mut Cx) -> Walk {
        self.view.walk(cx)
    }

    fn area(&self) -> Area {
        self.view.area()
    }

    fn visible(&self) -> bool {
        self.view.visible()
    }

    fn set_visible(&mut self, cx: &mut Cx, visible: bool) {
        self.view.set_visible(cx, visible);
    }

    fn redraw(&mut self, cx: &mut Cx) {
        self.view.redraw(cx);
    }

    fn children(&self, visit: &mut dyn FnMut(LiveId, WidgetRef)) {
        self.view.children(visit);
    }

    fn search_scope(&self) -> bool {
        self.view.search_scope()
    }

    fn find_widgets_from_point(&self, cx: &Cx, point: DVec2, found: &mut dyn FnMut(&WidgetRef)) {
        self.view.find_widgets_from_point(cx, point, found);
    }
}

impl KitTagInput {
    fn chip_slot_path(idx: usize) -> &'static [LiveId] {
        match idx {
            0 => ids!(frame.chip_0),
            1 => ids!(frame.chip_1),
            2 => ids!(frame.chip_2),
            3 => ids!(frame.chip_3),
            4 => ids!(frame.chip_4),
            5 => ids!(frame.chip_5),
            6 => ids!(frame.chip_6),
            7 => ids!(frame.chip_7),
            8 => ids!(frame.chip_8),
            9 => ids!(frame.chip_9),
            10 => ids!(frame.chip_10),
            _ => ids!(frame.chip_11),
        }
    }

    pub fn enabled(&self) -> bool {
        self.enabled
    }

    pub fn state(&self) -> &TagInputState {
        &self.state
    }

    pub fn tags(&self) -> &[TagItem] {
        self.state.tags()
    }

    pub fn input(&self, cx: &mut Cx) -> crate::components::text_input::KitTextInputRef {
        self.view.kit_text_input(cx, ids!(frame.input))
    }

    pub fn set_enabled(&mut self, cx: &mut Cx, enabled: bool) {
        self.enabled = enabled;
        self.runtime_enabled = enabled;
        self.sync_chips_and_chrome(cx);
        self.redraw(cx);
    }

    pub fn set_policy(&mut self, cx: &mut Cx, policy: TagInputPolicy) {
        self.runtime_max_tags = policy.max_tags.unwrap_or(12) as u32;
        self.max_tags = self.runtime_max_tags;
        self.runtime_by_id_only = policy.dedup == TagDedupPolicy::ByIdOnly;
        self.by_id_only = self.runtime_by_id_only;
        self.state.set_policy(policy);
        self.sync_chips_and_chrome(cx);
        self.redraw(cx);
    }

    /// Echo-free programmatic replacement of all tag chips.
    pub fn set_tags(&mut self, cx: &mut Cx, tags: Vec<TagItem>) {
        self.state.set_tags_silent(tags);
        self.sync_chips_and_chrome(cx);
        self.redraw(cx);
    }

    pub fn add_explicit_tag(
        &mut self,
        cx: &mut Cx,
        item: TagItem,
    ) -> Result<TagItem, TagRejectReason> {
        let res = self.state.add_explicit_tag(item);
        self.sync_chips_and_chrome(cx);
        self.redraw(cx);
        res
    }

    pub fn paste_or_ingest(
        &mut self,
        cx: &mut Cx,
        text: &str,
        is_composing: bool,
    ) -> TagBatchReport {
        let rep = self.state.ingest_text_or_paste(text, is_composing);
        self.sync_input_draft_silent(cx);
        self.sync_chips_and_chrome(cx);
        if !rep.added.is_empty() {
            cx.widget_action(
                self.widget_uid(),
                KitTagInputAction::Added(rep.added.clone()),
            );
        }
        if let Some((_, reason)) = rep.rejected.last() {
            cx.widget_action(
                self.widget_uid(),
                KitTagInputAction::Rejected(reason.clone()),
            );
        }
        self.redraw(cx);
        rep
    }

    fn sync_input_draft_silent(&mut self, cx: &mut Cx) {
        self.suppressing_echo = true;
        let _ = cx.capture_actions(|cx| {
            let _ = self
                .view
                .kit_text_input(cx, ids!(frame.input))
                .sync_external_text(cx, self.state.draft());
        });
        self.suppressing_echo = false;
    }

    fn sync_chips_and_chrome(&self, cx: &mut Cx) {
        let has_label = !self.label.is_empty();
        self.view
            .widget(cx, ids!(label_row))
            .set_visible(cx, has_label);
        if has_label {
            self.view
                .label(cx, ids!(label_row.title_lbl))
                .set_text(cx, &self.label);
        }

        let tags = self.state.tags();
        let focused_chip = self.state.focused_chip();
        for slot_i in 0..MAX_CHIP_SLOTS {
            let slot_w = self.view.widget(cx, Self::chip_slot_path(slot_i));
            if let Some(tag) = tags.get(slot_i) {
                slot_w.set_visible(cx, true);
                let disp = self.state.display_label_for(tag);
                let text = if focused_chip == Some(slot_i) {
                    format!("[{disp}]")
                } else {
                    disp
                };
                slot_w.label(cx, ids!(chip_lbl)).set_text(cx, &text);
                let rm_w = slot_w.widget(cx, ids!(chip_rm));
                rm_w.set_visible(cx, tag.removable && self.enabled);
            } else {
                slot_w.set_visible(cx, false);
            }
        }

        let inp = self.view.kit_text_input(cx, ids!(frame.input));
        inp.set_enabled(cx, self.enabled);

        let rej = self.state.last_rejection().map(ToString::to_string);
        let show_cap = rej.is_some() || !self.description.is_empty();
        self.view
            .widget(cx, ids!(caption_lbl))
            .set_visible(cx, show_cap);
        if let Some(r) = rej {
            self.view.label(cx, ids!(caption_lbl)).set_text(cx, &r);
        } else if !self.description.is_empty() {
            self.view
                .label(cx, ids!(caption_lbl))
                .set_text(cx, &self.description);
        }
    }
}

impl Widget for KitTagInput {
    fn semantics(&self, _cx: &Cx, node: &mut a11y_tree::Node) {
        node.role = a11y_tree::Role::Group;
        let name = if !self.label.is_empty() {
            self.label.as_str()
        } else {
            "Tag input"
        };
        makepad_platform::a11y::set_string(&mut node.name, name);
        let summary: Vec<String> = self
            .state
            .tags()
            .iter()
            .map(|t| format!("{} ({})", t.label, t.id))
            .collect();
        makepad_platform::a11y::set_string(&mut node.value, &summary.join(", "));
        node.states.set(a11y_tree::States::DISABLED, !self.enabled);
    }

    fn handle_event(&mut self, cx: &mut Cx, event: &Event, scope: &mut Scope) {
        if !self.enabled {
            return;
        }
        let inp = self.view.kit_text_input(cx, ids!(frame.input));
        let composing = inp.is_composing();

        // Intercept chip traversal & empty-start Backspace BEFORE `KitTextInput` consumes it,
        // strictly guarded by `!composing` so IME preedit Backspace/Comma/Enter NEVER touch chips!
        if let Event::KeyDown(ke) = event {
            if !composing && (inp.focused(cx) || self.state.focused_chip().is_some()) {
                let sel = inp.selection();
                let has_selection = sel.anchor.index != sel.cursor.index;
                let caret_at_zero = sel.cursor.index == 0 && !has_selection;
                match ke.key_code {
                    KeyCode::Backspace | KeyCode::Delete if !ke.is_repeat => {
                        let should_handle = self.state.focused_chip().is_some()
                            || (ke.key_code == KeyCode::Backspace
                                && inp.text().is_empty()
                                && caret_at_zero);
                        if should_handle {
                            match self.state.handle_backspace_at_input_start(
                                false,
                                has_selection,
                                caret_at_zero,
                            ) {
                                TagKeyOutcome::Removed {
                                    removed,
                                    next_focus,
                                } => {
                                    if matches!(next_focus, TagFocusTarget::TextInput) {
                                        inp.focus(cx);
                                    }
                                    self.sync_chips_and_chrome(cx);
                                    cx.widget_action(
                                        self.widget_uid(),
                                        KitTagInputAction::Removed(removed),
                                    );
                                    self.redraw(cx);
                                    return;
                                }
                                TagKeyOutcome::Rejected(r) => {
                                    self.sync_chips_and_chrome(cx);
                                    cx.widget_action(
                                        self.widget_uid(),
                                        KitTagInputAction::Rejected(r),
                                    );
                                    self.redraw(cx);
                                    return;
                                }
                                _ => {}
                            }
                        }
                    }
                    KeyCode::ArrowLeft => {
                        if let TagKeyOutcome::FocusMoved(_) =
                            self.state.step_chip_focus(-1, false, caret_at_zero)
                        {
                            self.sync_chips_and_chrome(cx);
                            self.redraw(cx);
                            return;
                        }
                    }
                    KeyCode::ArrowRight => {
                        if let TagKeyOutcome::FocusMoved(target) =
                            self.state.step_chip_focus(1, false, caret_at_zero)
                        {
                            if matches!(target, TagFocusTarget::TextInput) {
                                inp.focus(cx);
                            }
                            self.sync_chips_and_chrome(cx);
                            self.redraw(cx);
                            return;
                        }
                    }
                    _ => {}
                }
            }
        }

        let inner_actions = cx.capture_actions(|cx| {
            self.view.handle_event(cx, event, scope);
        });

        // Check chip `×` remove buttons:
        let mut clicked_rm_id: Option<String> = None;
        for slot_i in 0..MAX_CHIP_SLOTS {
            if slot_i < self.state.tags().len() {
                let slot_w = self.view.widget(cx, Self::chip_slot_path(slot_i));
                if slot_w.button(cx, ids!(chip_rm)).clicked(&inner_actions) {
                    clicked_rm_id = Some(self.state.tags()[slot_i].id.clone());
                    break;
                }
            }
        }

        let draft_changed = if self.suppressing_echo {
            None
        } else {
            self.view
                .kit_text_input(cx, ids!(frame.input))
                .changed(&inner_actions)
        };
        let returned = !self.suppressing_echo
            && self
                .view
                .kit_text_input(cx, ids!(frame.input))
                .returned(&inner_actions)
                .is_some();

        cx.extend_actions(inner_actions);

        if let Some(rm_id) = clicked_rm_id {
            match self.state.remove_by_id(&rm_id) {
                Ok((removed, _)) => {
                    self.view.kit_text_input(cx, ids!(frame.input)).focus(cx);
                    self.sync_chips_and_chrome(cx);
                    cx.widget_action(self.widget_uid(), KitTagInputAction::Removed(removed));
                    self.redraw(cx);
                }
                Err(reason) => {
                    self.sync_chips_and_chrome(cx);
                    cx.widget_action(self.widget_uid(), KitTagInputAction::Rejected(reason));
                    self.redraw(cx);
                }
            }
            return;
        }

        let now_composing = self
            .view
            .kit_text_input(cx, ids!(frame.input))
            .is_composing();
        if let Some(txt) = draft_changed {
            self.state.focus_text_input();
            self.paste_or_ingest(cx, &txt, now_composing);
            return;
        }

        if returned && !now_composing {
            let cur_txt = self.view.kit_text_input(cx, ids!(frame.input)).text();
            self.state.set_draft_silent(cur_txt);
            match self.state.commit_draft(false) {
                TagKeyOutcome::Added(added) => {
                    self.sync_input_draft_silent(cx);
                    self.sync_chips_and_chrome(cx);
                    cx.widget_action(self.widget_uid(), KitTagInputAction::Added(vec![added]));
                    self.redraw(cx);
                }
                TagKeyOutcome::Rejected(reason) => {
                    self.sync_chips_and_chrome(cx);
                    cx.widget_action(self.widget_uid(), KitTagInputAction::Rejected(reason));
                    self.redraw(cx);
                }
                _ => {}
            }
        }
    }

    fn draw_walk(&mut self, cx: &mut Cx2d, scope: &mut Scope, walk: Walk) -> DrawStep {
        self.view.draw_walk(cx, scope, walk)
    }
}

impl KitTagInputRef {
    pub fn tags(&self) -> Vec<TagItem> {
        self.borrow().map_or_else(Vec::new, |w| w.tags().to_vec())
    }

    pub fn set_enabled(&self, cx: &mut Cx, enabled: bool) {
        if let Some(mut w) = self.borrow_mut() {
            w.set_enabled(cx, enabled);
        }
    }

    pub fn set_policy(&self, cx: &mut Cx, policy: TagInputPolicy) {
        if let Some(mut w) = self.borrow_mut() {
            w.set_policy(cx, policy);
        }
    }

    pub fn set_tags(&self, cx: &mut Cx, tags: Vec<TagItem>) {
        if let Some(mut w) = self.borrow_mut() {
            w.set_tags(cx, tags);
        }
    }

    pub fn add_explicit_tag(&self, cx: &mut Cx, item: TagItem) -> Result<TagItem, TagRejectReason> {
        if let Some(mut w) = self.borrow_mut() {
            w.add_explicit_tag(cx, item)
        } else {
            Err(TagRejectReason::EmptyLabel)
        }
    }

    pub fn paste_or_ingest(&self, cx: &mut Cx, text: &str, is_composing: bool) -> TagBatchReport {
        self.borrow_mut()
            .map_or_default(|mut w| w.paste_or_ingest(cx, text, is_composing))
    }

    pub fn added(&self, actions: &Actions) -> Option<Vec<TagItem>> {
        for act in actions.filter_widget_actions(self.widget_uid()) {
            if let KitTagInputAction::Added(v) = act.cast() {
                return Some(v);
            }
        }
        None
    }

    pub fn removed(&self, actions: &Actions) -> Option<TagItem> {
        for act in actions.filter_widget_actions(self.widget_uid()) {
            if let KitTagInputAction::Removed(t) = act.cast() {
                return Some(t);
            }
        }
        None
    }

    pub fn rejected(&self, actions: &Actions) -> Option<TagRejectReason> {
        for act in actions.filter_widget_actions(self.widget_uid()) {
            if let KitTagInputAction::Rejected(r) = act.cast() {
                return Some(r);
            }
        }
        None
    }
}
