//! Form field wrapper (`FieldLabel` + `KitTextInput` + `FieldDescription` + `FieldError`).
//!
//! Wires `labelled_by`, `described_by`, `error_message`, `REQUIRED` and `INVALID`
//! onto its input control, focuses the input when its label row is clicked, and
//! wraps long validation errors downward without shrinking the fixed-height input box.
use crate::{
    components::text_input::{KitTextInput, KitTextInputRef, KitTextInputWidgetRefExt},
    makepad_widgets::*,
};
pub use makepad_kit_model::FieldMetrics;

const FIELD: FieldMetrics = FieldMetrics::DEFAULT;

script_mod! {
    use mod.prelude.widgets_internal.*
    use mod.widgets.*
    let p = mod.kit.palette

    mod.kit.KitFieldBase = #(KitField::register_widget(vm))
    mod.kit.KitField = set_type_default() do mod.kit.KitFieldBase{
        width: Fill
        height: Fit
        flow: Down
        spacing: #(FIELD.spacing_px as f64)
        clip_x: false
        clip_y: false
        enabled: true
        required: false
        invalid: false
        label: ""
        description: ""
        error: ""
        placeholder: ""
        text: ""

        label_text: mod.kit.KitLabel{
            width: Fit
            height: Fit
            draw_text +: {
                text_style +: {line_spacing: 1.25}
            }
        }
        required_mark: mod.kit.KitLabel{
            width: Fit
            height: Fit
            text: "*"
            visible: false
            a11y: {hidden: true}
            draw_text +: {
                color: p.destructive_ink
                text_style +: {line_spacing: 1.25}
            }
        }
        input: mod.kit.KitTextInput{
            width: Fill
        }
        description_label: mod.kit.KitLabelMuted{
            width: Fill
            height: Fit
            visible: false
            draw_text +: {
                text_style: mod.kit.regular{
                    font_size: #(FIELD.helper_font_px as f32 * 0.75)
                    line_spacing: 1.35
                }
            }
        }
        error_label: mod.kit.KitLabel{
            width: Fill
            height: Fit
            visible: false
            a11y: {live: @Polite}
            draw_text +: {
                color: p.destructive_ink
                text_style: mod.kit.regular{
                    font_size: #(FIELD.helper_font_px as f32 * 0.75)
                    line_spacing: 1.35
                }
            }
        }
    }
}

#[derive(Script, WidgetRef, WidgetSet, WidgetRegister)]
pub struct KitField {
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
    #[rust]
    label_area: Area,

    #[live(true)]
    pub visible: bool,
    #[live(true)]
    pub enabled: bool,
    #[live(false)]
    pub required: bool,
    #[live(false)]
    pub invalid: bool,
    #[live]
    pub label: String,
    #[live]
    pub description: String,
    #[live]
    pub error: String,
    #[live]
    pub placeholder: String,
    #[live]
    pub text: String,

    #[live]
    pub label_text: WidgetRef,
    #[live]
    pub required_mark: WidgetRef,
    #[live]
    pub input: WidgetRef,
    #[live]
    pub description_label: WidgetRef,
    #[live]
    pub error_label: WidgetRef,

    #[rust]
    seeded: bool,
    #[rust]
    runtime_visible: bool,
    #[rust]
    runtime_enabled: bool,
    #[rust]
    runtime_required: bool,
    #[rust]
    runtime_invalid: bool,
}

impl WidgetNode for KitField {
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
        for (_, child) in self.named_slots() {
            child.redraw(cx);
        }
    }

    fn children(&self, visit: &mut dyn FnMut(LiveId, WidgetRef)) {
        for (id, child) in self.named_slots() {
            visit(id, child.clone());
        }
    }

    fn cancel_children_impl(&self, visit: &mut dyn FnMut(LiveId, WidgetRef)) -> bool {
        if !self.visible {
            return false;
        }
        for (id, child) in self.named_slots() {
            visit(id, child.clone());
        }
        true
    }

    fn find_widgets_from_point(&self, cx: &Cx, point: DVec2, found: &mut dyn FnMut(&WidgetRef)) {
        for (_, child) in self.named_slots() {
            child.find_widgets_from_point(cx, point, found);
        }
    }

    fn selection_text_len(&self) -> usize {
        if !self.visible {
            return 0;
        }
        crate::selection::parts_text_len(&crate::selection::collect_child_selection_parts([
            (self.label_text.clone(), "\n"),
            (self.description_label.clone(), "\n"),
            (self.error_label.clone(), "\n"),
        ]))
    }

    fn selection_point_to_char_index(&self, cx: &Cx, abs: DVec2) -> Option<usize> {
        if !self.visible {
            return None;
        }
        let parts = crate::selection::collect_child_selection_parts([
            (self.label_text.clone(), "\n"),
            (self.description_label.clone(), "\n"),
            (self.error_label.clone(), "\n"),
        ]);
        crate::selection::parts_point_to_char_index(cx, self.area, &parts, abs)
    }

    fn selection_set(&mut self, anchor: usize, cursor: usize) {
        let parts = crate::selection::collect_child_selection_parts([
            (self.label_text.clone(), "\n"),
            (self.description_label.clone(), "\n"),
            (self.error_label.clone(), "\n"),
        ]);
        crate::selection::parts_selection_set(&parts, anchor, cursor);
    }

    fn selection_clear(&mut self) {
        crate::selection::parts_selection_clear([
            self.label_text.clone(),
            self.description_label.clone(),
            self.error_label.clone(),
        ]);
    }

    fn selection_select_all(&mut self) {
        let parts = crate::selection::collect_child_selection_parts([
            (self.label_text.clone(), "\n"),
            (self.description_label.clone(), "\n"),
            (self.error_label.clone(), "\n"),
        ]);
        crate::selection::parts_selection_select_all(&parts);
    }

    fn selection_get_text_for_range(&self, start: usize, end: usize) -> String {
        if !self.visible {
            return String::new();
        }
        let parts = crate::selection::collect_child_selection_parts([
            (self.label_text.clone(), "\n"),
            (self.description_label.clone(), "\n"),
            (self.error_label.clone(), "\n"),
        ]);
        crate::selection::parts_get_text_for_range(&parts, start, end)
    }

    fn selection_get_full_text(&self) -> String {
        if !self.visible {
            return String::new();
        }
        let parts = crate::selection::collect_child_selection_parts([
            (self.label_text.clone(), "\n"),
            (self.description_label.clone(), "\n"),
            (self.error_label.clone(), "\n"),
        ]);
        crate::selection::parts_get_full_text(&parts)
    }
}

impl ScriptHook for KitField {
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
        let is_reload = apply.is_reload();
        if !self.seeded && !is_reload {
            self.runtime_visible = self.visible;
            self.runtime_enabled = self.enabled;
            self.runtime_required = self.required;
            self.runtime_invalid = self.invalid;
        } else if is_reload {
            self.visible = self.runtime_visible;
            self.enabled = self.runtime_enabled;
            self.required = self.runtime_required;
            self.invalid = self.runtime_invalid;
        } else {
            self.runtime_visible = self.visible;
            self.runtime_enabled = self.enabled;
            self.runtime_required = self.required;
            self.runtime_invalid = self.invalid;
        }
        vm.with_cx_mut(|cx| {
            self.sync_slots(cx, !self.seeded && !is_reload);
            self.seeded = true;
        });
    }
}

impl KitField {
    fn named_slots(&self) -> [(LiveId, &WidgetRef); 5] {
        [
            (live_id!(label_text), &self.label_text),
            (live_id!(required_mark), &self.required_mark),
            (live_id!(input), &self.input),
            (live_id!(description_label), &self.description_label),
            (live_id!(error_label), &self.error_label),
        ]
    }

    fn sync_slots(&mut self, cx: &mut Cx, seed_text: bool) {
        let has_label = !self.label.is_empty();
        let has_desc = !self.description.is_empty();
        let has_err = !self.error.is_empty();

        self.label_text.set_text(cx, &self.label);
        self.label_text.set_visible(cx, has_label);
        self.required_mark
            .set_visible(cx, has_label && self.required);

        self.description_label.set_text(cx, &self.description);
        self.description_label.set_visible(cx, has_desc);

        self.error_label.set_text(cx, &self.error);
        self.error_label.set_visible(cx, has_err);

        let label_node =
            has_label.then(|| a11y_tree::NodeId::widget(self.label_text.widget_uid().0));
        let desc_node =
            has_desc.then(|| a11y_tree::NodeId::widget(self.description_label.widget_uid().0));
        let err_node = has_err.then(|| a11y_tree::NodeId::widget(self.error_label.widget_uid().0));

        if let Some(mut input) = self.input.borrow_mut::<KitTextInput>() {
            input.empty_text = self.placeholder.clone();
            input.inner.set_empty_text(cx, self.placeholder.clone());
            if seed_text && !self.text.is_empty() {
                input.set_text_reset(cx, &self.text);
            }
            input.set_enabled(cx, self.enabled);
            input.set_required(cx, self.required);
            input.set_invalid(cx, self.invalid || has_err);
            input.set_field_relations(label_node, desc_node, err_node, self.label.clone());
        } else {
            self.input.set_disabled(cx, !self.enabled);
        }
    }

    pub fn input(&self) -> KitTextInputRef {
        self.input.as_kit_text_input()
    }

    pub fn set_error(&mut self, cx: &mut Cx, error: &str) {
        if self.error != error {
            self.error = error.to_owned();
            self.sync_slots(cx, false);
            self.area.redraw(cx);
        }
    }

    pub fn error(&self) -> &str {
        &self.error
    }

    pub fn set_description(&mut self, cx: &mut Cx, description: &str) {
        if self.description != description {
            self.description = description.to_owned();
            self.sync_slots(cx, false);
            self.area.redraw(cx);
        }
    }

    pub fn enabled(&self) -> bool {
        self.enabled
    }

    pub fn set_label(&mut self, cx: &mut Cx, label: &str) {
        if self.label != label {
            self.label = label.to_owned();
            self.sync_slots(cx, false);
            self.area.redraw(cx);
        }
    }

    pub fn set_placeholder(&mut self, cx: &mut Cx, placeholder: &str) {
        if self.placeholder != placeholder {
            self.placeholder = placeholder.to_owned();
            self.sync_slots(cx, false);
            self.area.redraw(cx);
        }
    }

    pub fn required(&self) -> bool {
        self.required
    }

    pub fn set_required(&mut self, cx: &mut Cx, required: bool) {
        self.runtime_required = required;
        if self.required != required {
            self.required = required;
            self.sync_slots(cx, false);
            self.area.redraw(cx);
        }
    }

    pub fn set_invalid(&mut self, cx: &mut Cx, invalid: bool) {
        self.runtime_invalid = invalid;
        if self.invalid != invalid {
            self.invalid = invalid;
            self.sync_slots(cx, false);
            self.area.redraw(cx);
        }
    }

    pub fn set_enabled(&mut self, cx: &mut Cx, enabled: bool) {
        self.runtime_enabled = enabled;
        if self.enabled != enabled {
            self.enabled = enabled;
            self.sync_slots(cx, false);
            self.area.redraw(cx);
        }
    }

    fn focus_control(&self, cx: &mut Cx) {
        if !self.enabled {
            return;
        }
        let kit_input = self.input.as_kit_text_input();
        if kit_input.borrow().is_some() {
            kit_input.focus(cx);
        } else {
            self.input.set_key_focus(cx);
        }
    }
}

impl Widget for KitField {
    fn is_interactive(&self) -> bool {
        false
    }

    fn semantics(&self, _cx: &Cx, node: &mut a11y_tree::Node) {
        node.role = a11y_tree::Role::Group;
        if !self.label.is_empty() {
            node.name.clear();
            node.name.push_str(&self.label);
        }
        node.states.set(a11y_tree::States::DISABLED, !self.enabled);
    }

    fn handle_event(&mut self, cx: &mut Cx, event: &Event, scope: &mut Scope) {
        if !self.visible {
            return;
        }
        for slot in [
            &self.label_text,
            &self.required_mark,
            &self.input,
            &self.description_label,
            &self.error_label,
        ] {
            slot.handle_event(cx, event, scope);
        }
        if !self.enabled {
            return;
        }
        // Clicking the label row focuses the associated control, and restores
        // focus on release after TextInput's outside-click blur check runs.
        match event.hits(cx, self.label_area) {
            Hit::FingerDown(fe) if fe.is_primary_hit() => {
                self.focus_control(cx);
            }
            Hit::FingerUp(fe) if fe.is_primary_hit() && !fe.cancelled && fe.is_over => {
                self.focus_control(cx);
            }
            _ => {}
        }
    }

    fn draw_walk(&mut self, cx: &mut Cx2d, scope: &mut Scope, walk: Walk) -> DrawStep {
        if !self.visible {
            return DrawStep::done();
        }
        let field_layout = Layout {
            flow: Flow::Down,
            clip_x: false,
            clip_y: false,
            ..self.layout
        };
        cx.begin_turtle(walk, field_layout);

        if !self.label.is_empty() {
            cx.begin_turtle(
                Walk::fit(),
                Layout {
                    flow: Flow::right(),
                    spacing: FIELD.label_gap_px as f64,
                    align: Align { x: 0.0, y: 0.5 },
                    ..Layout::default()
                },
            );
            let w = self.label_text.walk(cx.cx.cx);
            let _ = self.label_text.draw_walk(cx, scope, w);

            if self.required {
                let rw = self.required_mark.walk(cx.cx.cx);
                let _ = self.required_mark.draw_walk(cx, scope, rw);
            }
            cx.end_turtle_with_area(&mut self.label_area);
        } else {
            self.label_area = Area::Empty;
        }

        let iw = self.input.walk(cx.cx.cx);
        let _ = self.input.draw_walk(cx, scope, iw);

        if !self.description.is_empty() {
            let dw = self.description_label.walk(cx.cx.cx);
            let _ = self.description_label.draw_walk(cx, scope, dw);
        }

        if !self.error.is_empty() {
            let ew = self.error_label.walk(cx.cx.cx);
            let _ = self.error_label.draw_walk(cx, scope, ew);
        }

        cx.end_turtle_with_area(&mut self.area);
        DrawStep::done()
    }

    fn text(&self) -> String {
        self.input.text()
    }

    fn set_text(&mut self, cx: &mut Cx, v: &str) {
        self.text = v.to_owned();
        self.input.set_text(cx, v);
    }

    fn set_disabled(&mut self, cx: &mut Cx, disabled: bool) {
        self.set_enabled(cx, !disabled);
    }

    fn disabled(&self, _cx: &Cx) -> bool {
        !self.enabled
    }
}

impl KitFieldRef {
    pub fn input(&self) -> KitTextInputRef {
        self.borrow().map(|inner| inner.input()).unwrap_or_default()
    }

    pub fn changed(&self, actions: &Actions) -> Option<String> {
        self.input().changed(actions)
    }

    pub fn returned(&self, actions: &Actions) -> Option<(String, KeyModifiers)> {
        self.input().returned(actions)
    }

    pub fn set_error(&self, cx: &mut Cx, error: &str) {
        if let Some(mut inner) = self.borrow_mut() {
            inner.set_error(cx, error);
        }
    }

    pub fn error(&self) -> String {
        self.borrow()
            .map(|inner| inner.error().to_owned())
            .unwrap_or_default()
    }

    pub fn set_label(&self, cx: &mut Cx, label: &str) {
        if let Some(mut inner) = self.borrow_mut() {
            inner.set_label(cx, label);
        }
    }

    pub fn set_placeholder(&self, cx: &mut Cx, placeholder: &str) {
        if let Some(mut inner) = self.borrow_mut() {
            inner.set_placeholder(cx, placeholder);
        }
    }

    pub fn enabled(&self) -> bool {
        self.borrow().is_some_and(|inner| inner.enabled())
    }

    pub fn set_description(&self, cx: &mut Cx, description: &str) {
        if let Some(mut inner) = self.borrow_mut() {
            inner.set_description(cx, description);
        }
    }

    pub fn required(&self) -> bool {
        self.borrow().is_some_and(|inner| inner.required())
    }

    pub fn set_required(&self, cx: &mut Cx, required: bool) {
        if let Some(mut inner) = self.borrow_mut() {
            inner.set_required(cx, required);
        }
    }

    pub fn set_invalid(&self, cx: &mut Cx, invalid: bool) {
        if let Some(mut inner) = self.borrow_mut() {
            inner.set_invalid(cx, invalid);
        }
    }

    pub fn set_enabled(&self, cx: &mut Cx, enabled: bool) {
        if let Some(mut inner) = self.borrow_mut() {
            inner.set_enabled(cx, enabled);
        }
    }

    pub fn focused(&self, cx: &Cx) -> bool {
        self.borrow().is_some_and(|inner| inner.input().focused(cx))
    }

    pub fn focus(&self, cx: &mut Cx) {
        if let Some(inner) = self.borrow() {
            inner.focus_control(cx);
        }
    }
}
