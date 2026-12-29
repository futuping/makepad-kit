//! Form draft, validation, focus-order first-invalid scroll/focus targeting,
//! single in-flight submit lock, failure draft preservation & zero-echo rollback
//! (`K-020 KitForm`, `features = ["forms"]`) aligned with `shadcn/ui` Base (`base-nova`).
use crate::components::{slider::KitSliderWidgetRefExt, text_area::KitTextAreaWidgetRefExt};
use crate::{
    components::{
        check_box::KitCheckBox, combo_box::KitComboBox, field::KitField, host::KitHost,
        number_input::KitNumberInput, password_input::KitPasswordInput, radio_group::KitRadioGroup,
        search_input::KitSearchInput, select::KitSelect, slider::KitSlider, switch::KitSwitch,
        text_area::KitTextArea, text_input::KitTextInput,
    },
    makepad_widgets::*,
    navigation,
};
pub use makepad_kit_model::{
    FormAsyncReject, FormFieldState, FormMetrics, FormState, FormSubmitOutcome, FormSubmitTicket,
};
use std::{collections::BTreeMap, rc::Rc};

const MD: FormMetrics = FormMetrics::DEFAULT;

/// Pure field validator receiving `(current_field_draft, all_registered_field_drafts)`
/// and returning `Some(error_message)` when invalid or `None` when valid.
pub type FormValidator = Rc<dyn Fn(&str, &BTreeMap<String, String>) -> Option<String>>;

#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub enum KitFormAction {
    #[default]
    None,
    /// Emitted when a registered field's user draft changes (`(field_id, is_form_dirty)`).
    FieldChanged { field_id: String, dirty: bool },
    /// Emitted when a submit attempt is refused due to validation errors, after scrolling to
    /// and focusing `first_invalid_id`.
    ValidationFailed {
        first_invalid_id: String,
        invalid_ids: Vec<String>,
    },
    /// Emitted strictly once when a valid submission starts (`is_submitting() == true`).
    Submitted(FormSubmitTicket),
    /// Emitted when an in-flight submission resolves successfully.
    SubmitSucceeded { submit_seq: u64, clean: bool },
    /// Emitted when an in-flight submission fails while preserving all live drafts.
    SubmitFailed {
        submit_seq: u64,
        first_invalid_id: Option<String>,
    },
    /// Emitted when the user cancels/resets back to the committed snapshot with zero control echoes.
    Cancelled { form_epoch: u64 },
}

#[derive(Clone)]
struct BoundFieldEntry {
    id: String,
    path: Vec<LiveId>,
    error_label_path: Option<Vec<LiveId>>,
    validator: Option<FormValidator>,
    committed_aux_label: Option<String>,
    had_focus: bool,
}

script_mod! {
    use mod.prelude.widgets_internal.*
    use mod.widgets.*
    let p = mod.kit.palette

    mod.kit.KitFormErrorLabelBase = #(KitFormErrorLabel::register_widget(vm))
    mod.kit.KitFormErrorLabel = set_type_default() do mod.kit.KitFormErrorLabelBase{
        width: Fill
        height: Fit
        padding: 0
        draw_text +: {
            ink_centered: false
            color_dither: 0.0
            color: p.destructive_ink
            text_style: mod.kit.regular{
                font_size: #(MD.error_font_px * 0.75)
                line_spacing: 1.35
            }
        }
    }

    mod.kit.KitFormBase = #(KitForm::register_widget(vm))
    mod.kit.KitForm = set_type_default() do mod.kit.KitFormBase{
        width: Fill
        height: Fit
        flow: Down
        spacing: #(MD.field_gap_px as f64)
        clip_x: false
        clip_y: false
        enabled: true
        submit_on_enter: true
        show_footer: true
        submit_text: "Save changes"
        submitting_text: "Saving..."
        cancel_text: "Cancel"

        form_error_banner := RoundedView{
            visible: false
            width: Fill
            height: Fit
            flow: Right
            align: Align{ x: 0.0 y: 0.0 }
            clip_x: false
            clip_y: false
            padding: Inset{
                left: #(MD.error_banner_pad_x_px as f64)
                right: #(MD.error_banner_pad_x_px as f64)
                top: #(MD.error_banner_pad_y_px as f64)
                bottom: #(MD.error_banner_pad_y_px as f64)
            }
            spacing: 8.0
            draw_bg +: {
                color_dither: 0.0
                color: p.destructive_ring
                border_color: p.invalid_stroke
                border_size: 1.0
                border_radius: #(MD.error_banner_radius_px as f64)
            }
            View{
                width: Fit
                height: 18
                align: Align{ x: 0.5 y: 0.5 }
                mod.kit.KitIconSm{
                    draw_icon +: {
                        svg: mod.kit.icons.info
                        color: p.destructive_ink
                    }
                }
            }
            form_error_label := mod.kit.KitFormErrorLabel{
                text: ""
            }
        }

        body := View{
            width: Fill
            height: Fit
            flow: Down
            spacing: #(MD.field_gap_px as f64)
            padding: Inset{ left: 4.0 right: 4.0 top: 4.0 bottom: 4.0 }
            margin: Inset{ left: -4.0 right: -4.0 top: -4.0 bottom: -4.0 }
            clip_x: false
            clip_y: false
        }

        form_footer := View{
            width: Fill
            height: Fit
            flow: Right
            align: Align{ x: 1.0 y: 0.5 }
            spacing: #(MD.footer_gap_px as f64)
            clip_x: false
            clip_y: false

            form_cancel_btn := mod.kit.KitButtonOutline{
                text: "Cancel"
            }
            form_submit_btn := mod.kit.KitButton{
                text: "Save changes"
            }
        }
    }
}

/// Accessible form-level alert label (`Role::Alert`, `Live::Polite`) for server/submission errors.
#[derive(Script, ScriptHook, Widget)]
pub struct KitFormErrorLabel {
    #[source]
    source: ScriptObjectRef,
    #[deref]
    label: Label,
}

impl Widget for KitFormErrorLabel {
    fn semantics(&self, cx: &Cx, node: &mut a11y_tree::Node) {
        self.label.semantics(cx, node);
        node.role = a11y_tree::Role::Alert;
        node.live = a11y_tree::Live::Polite;
    }

    fn is_interactive(&self) -> bool {
        false
    }

    fn handle_event(&mut self, cx: &mut Cx, event: &Event, scope: &mut Scope) {
        self.label.handle_event(cx, event, scope);
    }

    fn draw_walk(&mut self, cx: &mut Cx2d, scope: &mut Scope, walk: Walk) -> DrawStep {
        self.label.draw_walk(cx, scope, walk)
    }

    fn text(&self) -> String {
        self.label.text()
    }

    fn set_text(&mut self, cx: &mut Cx, v: &str) {
        self.label.set_text(cx, v);
    }
}

#[derive(Script, Widget)]
pub struct KitForm {
    #[source]
    source: ScriptObjectRef,
    #[deref]
    view: View,

    #[live(true)]
    pub enabled: bool,
    #[live(true)]
    pub submit_on_enter: bool,
    #[live(true)]
    pub show_footer: bool,
    #[live]
    pub submit_text: String,
    #[live]
    pub submitting_text: String,
    #[live]
    pub cancel_text: String,
    #[live]
    pub a11y_name: ArcStringMut,

    #[rust]
    seeded: bool,
    #[rust]
    runtime_visible: bool,
    #[rust]
    runtime_enabled: bool,
    #[rust]
    runtime_submit_on_enter: bool,
    #[rust]
    runtime_show_footer: bool,
    #[rust]
    bound_fields: Vec<BoundFieldEntry>,
    #[rust]
    state: FormState,
    #[rust]
    applying_programmatic: bool,
}

impl Drop for KitForm {
    fn drop(&mut self) {
        self.state.invalidate_on_unmount();
    }
}

impl ScriptHook for KitForm {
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
            self.seeded = true;
            self.runtime_visible = self.view.visible();
            self.runtime_enabled = self.enabled;
            self.runtime_submit_on_enter = self.submit_on_enter;
            self.runtime_show_footer = self.show_footer;
            self.state.set_enabled(self.enabled);
        } else if is_reload {
            self.enabled = self.runtime_enabled;
            self.submit_on_enter = self.runtime_submit_on_enter;
            self.show_footer = self.runtime_show_footer;
            self.state.set_enabled(self.enabled);
        } else {
            self.runtime_visible = self.view.visible();
            self.runtime_enabled = self.enabled;
            self.runtime_submit_on_enter = self.submit_on_enter;
            self.runtime_show_footer = self.show_footer;
            self.state.set_enabled(self.enabled);
        }
        vm.with_cx_mut(|cx| {
            if is_reload && !self.runtime_visible {
                self.view.set_visible(cx, false);
            }
            self.sync_chrome(cx);
            if is_reload {
                self.reapply_visible_errors(cx);
            }
        });
    }
}

impl KitForm {
    fn direct_child(&self, target: LiveId) -> WidgetRef {
        let mut found = WidgetRef::empty();
        self.view.children(&mut |id, child| {
            if id == target && found.is_empty() {
                found = child;
            }
        });
        found
    }

    fn sync_chrome(&self, cx: &mut Cx) {
        let banner_msg = self.state.form_error().unwrap_or("");
        let show_banner = !banner_msg.is_empty();
        let banner_w = self.direct_child(live_id!(form_error_banner));
        banner_w.set_visible(cx, show_banner);
        if show_banner {
            banner_w
                .widget(cx, ids!(form_error_label))
                .set_text(cx, banner_msg);
        }

        let footer_w = self.direct_child(live_id!(form_footer));
        footer_w.set_visible(cx, self.show_footer);
        if self.show_footer {
            let has_cancel = !self.cancel_text.is_empty();
            let cancel_w = footer_w.widget(cx, ids!(form_cancel_btn));
            cancel_w.set_visible(cx, has_cancel);
            if has_cancel {
                footer_w
                    .button(cx, ids!(form_cancel_btn))
                    .set_text(cx, &self.cancel_text);
                cancel_w.set_disabled(cx, !self.enabled);
            }

            let submitting = self.state.is_submitting();
            let submit_label = if submitting && !self.submitting_text.is_empty() {
                self.submitting_text.as_str()
            } else if !self.submit_text.is_empty() {
                self.submit_text.as_str()
            } else {
                "Save changes"
            };
            let submit_w = footer_w.widget(cx, ids!(form_submit_btn));
            footer_w
                .button(cx, ids!(form_submit_btn))
                .set_text(cx, submit_label);
            submit_w.set_disabled(cx, !self.enabled || submitting);
        }
    }

    fn read_control_value(widget: &WidgetRef) -> String {
        if let Some(fld) = widget.borrow::<KitField>() {
            return fld.text();
        }
        if let Some(inp) = widget.borrow::<KitTextInput>() {
            return inp.text();
        }
        if let Some(ta) = widget.borrow::<KitTextArea>() {
            return ta.text();
        }
        if let Some(pw) = widget.borrow::<KitPasswordInput>() {
            return pw.text();
        }
        if let Some(srch) = widget.borrow::<KitSearchInput>() {
            return srch.text();
        }
        if let Some(num) = widget.borrow::<KitNumberInput>() {
            return num.draft().to_owned();
        }
        if let Some(cb) = widget.borrow::<KitComboBox>() {
            return cb.selected_id().unwrap_or("").to_owned();
        }
        if let Some(sel) = widget.borrow::<KitSelect>() {
            return sel.selected_id().unwrap_or("").to_owned();
        }
        if let Some(rg) = widget.borrow::<KitRadioGroup>() {
            return rg.selected_id().unwrap_or_default();
        }
        if widget.borrow::<KitSlider>().is_some() {
            return format!("{}", widget.as_kit_slider().value());
        }
        if let Some(chk) = widget.borrow::<KitCheckBox>() {
            return if chk.checked() {
                "true".to_owned()
            } else {
                "false".to_owned()
            };
        }
        if let Some(sw) = widget.borrow::<KitSwitch>() {
            return if sw.checked() {
                "true".to_owned()
            } else {
                "false".to_owned()
            };
        }
        widget.text()
    }

    fn intrinsic_control_error(widget: &WidgetRef) -> Option<String> {
        if let Some(num) = widget.borrow::<KitNumberInput>() {
            if let Some(err) = num.last_error() {
                return Some(err.message());
            }
            let raw_draft = num.draft();
            let draft = raw_draft.trim();
            if draft == "-" || draft == "+" || draft == "." || draft == "-." || draft == "+." {
                return Some("Enter a complete number.".to_owned());
            }
        }
        None
    }

    fn is_control_enabled(cx: &Cx, widget: &WidgetRef) -> bool {
        if !widget.visible() {
            return false;
        }
        if let Some(fld) = widget.borrow::<KitField>() {
            return fld.enabled();
        }
        if let Some(inp) = widget.borrow::<KitTextInput>() {
            return inp.enabled();
        }
        if let Some(ta) = widget.borrow::<KitTextArea>() {
            return ta.enabled();
        }
        if let Some(pw) = widget.borrow::<KitPasswordInput>() {
            return pw.enabled();
        }
        if let Some(srch) = widget.borrow::<KitSearchInput>() {
            return srch.enabled();
        }
        if let Some(num) = widget.borrow::<KitNumberInput>() {
            return num.enabled();
        }
        if let Some(cb) = widget.borrow::<KitComboBox>() {
            return cb.enabled();
        }
        if let Some(sel) = widget.borrow::<KitSelect>() {
            return sel.enabled();
        }
        if let Some(rg) = widget.borrow::<KitRadioGroup>() {
            return rg.enabled() && rg.options().iter().any(|o| o.enabled);
        }
        if let Some(sl) = widget.borrow::<KitSlider>() {
            return sl.enabled();
        }
        if let Some(chk) = widget.borrow::<KitCheckBox>() {
            return chk.enabled();
        }
        if let Some(sw) = widget.borrow::<KitSwitch>() {
            return sw.enabled();
        }
        !widget.disabled(cx)
    }

    fn is_control_focused(cx: &Cx, widget: &WidgetRef) -> bool {
        if let Some(fld) = widget.borrow::<KitField>() {
            return fld.input().focused(cx);
        }
        if let Some(inp) = widget.borrow::<KitTextInput>() {
            return inp.focused(cx);
        }
        if let Some(ta) = widget.borrow::<KitTextArea>() {
            return ta.focused(cx);
        }
        if let Some(pw) = widget.borrow::<KitPasswordInput>() {
            return pw.focused(cx);
        }
        if let Some(srch) = widget.borrow::<KitSearchInput>() {
            return srch.focused(cx);
        }
        if let Some(num) = widget.borrow::<KitNumberInput>() {
            return num.focused(cx);
        }
        if let Some(cb) = widget.borrow::<KitComboBox>() {
            return cb.focused(cx);
        }
        if widget.borrow::<KitRadioGroup>().is_some() {
            let mut has = false;
            widget.children(&mut |_, child| {
                let a = child.area();
                if !a.is_empty() && cx.has_key_focus(a) {
                    has = true;
                }
            });
            return has;
        }
        let area = widget.area();
        !area.is_empty() && cx.has_key_focus(area)
    }

    fn is_control_composing(widget: &WidgetRef) -> bool {
        if let Some(fld) = widget.borrow::<KitField>() {
            return fld.input().is_composing();
        }
        if let Some(inp) = widget.borrow::<KitTextInput>() {
            return inp.is_composing();
        }
        if let Some(ta) = widget.borrow::<KitTextArea>() {
            return ta.is_composing();
        }
        if let Some(pw) = widget.borrow::<KitPasswordInput>() {
            return pw.input().is_composing();
        }
        if let Some(srch) = widget.borrow::<KitSearchInput>() {
            return srch.is_composing();
        }
        if let Some(cb) = widget.borrow::<KitComboBox>() {
            return cb.is_composing();
        }
        false
    }

    fn is_single_line_enter_submit_control(cx: &Cx, widget: &WidgetRef) -> bool {
        if widget.borrow::<KitField>().is_some()
            || widget.borrow::<KitTextInput>().is_some()
            || widget.borrow::<KitPasswordInput>().is_some()
            || widget.borrow::<KitSearchInput>().is_some()
            || widget.borrow::<KitNumberInput>().is_some()
        {
            return true;
        }
        if let Some(cb) = widget.borrow::<KitComboBox>() {
            return !cb.is_open(cx);
        }
        false
    }

    fn read_control_aux_label(widget: &WidgetRef) -> Option<String> {
        widget
            .borrow::<KitComboBox>()
            .map(|cb| cb.selected_label().to_owned())
    }

    fn write_control_value_echo_free(
        cx: &mut Cx,
        widget: &WidgetRef,
        value: &str,
        fallback_label: Option<&str>,
    ) {
        if let Some(mut fld) = widget.borrow_mut::<KitField>() {
            fld.input().set_text_reset(cx, value);
            fld.set_error(cx, "");
            return;
        }
        if let Some(mut inp) = widget.borrow_mut::<KitTextInput>() {
            inp.set_text_reset(cx, value);
            inp.set_invalid(cx, false);
            return;
        }
        if let Some(mut ta) = widget.borrow_mut::<KitTextArea>() {
            ta.set_text_reset(cx, value);
            ta.set_invalid(cx, false);
            return;
        }
        if let Some(mut pw) = widget.borrow_mut::<KitPasswordInput>() {
            pw.set_text_reset(cx, value);
            pw.set_invalid(cx, false);
            return;
        }
        if let Some(mut srch) = widget.borrow_mut::<KitSearchInput>() {
            srch.set_text_reset(cx, value);
            srch.set_invalid(cx, false);
            return;
        }
        if let Some(mut num) = widget.borrow_mut::<KitNumberInput>() {
            if value.trim().is_empty() {
                num.set_value(cx, None);
            } else if let Ok(v) = value.trim().parse::<f64>() {
                num.set_value(cx, Some(v));
            }
            num.set_invalid(cx, false);
            return;
        }
        if let Some(mut cb) = widget.borrow_mut::<KitComboBox>() {
            cb.close(cx);
            let _ = cb.restore_selected_id(cx, value, fallback_label);
            cb.set_invalid(cx, false);
            return;
        }
        if let Some(mut sel) = widget.borrow_mut::<KitSelect>() {
            let _ = sel.restore_selected_id(cx, value);
            sel.set_invalid(cx, false);
            return;
        }
        if let Some(mut rg) = widget.borrow_mut::<KitRadioGroup>() {
            let opt = (!value.is_empty()).then_some(value);
            let _ = rg.restore_selected_id(cx, opt);
            rg.set_invalid(cx, false);
            return;
        }
        if let Some(mut sl) = widget.borrow_mut::<KitSlider>() {
            if let Ok(v) = value.trim().parse::<f64>() {
                sl.set_value(cx, v);
            }
            sl.set_invalid(cx, false);
            return;
        }
        if let Some(mut chk) = widget.borrow_mut::<KitCheckBox>() {
            chk.set_checked(cx, value == "true");
            chk.set_invalid(cx, false);
            return;
        }
        if let Some(mut sw) = widget.borrow_mut::<KitSwitch>() {
            sw.set_checked(cx, value == "true");
            return;
        }
        widget.set_text(cx, value);
    }

    fn apply_control_visible_error(cx: &mut Cx, widget: &WidgetRef, visible_err: Option<&str>) {
        let msg = visible_err.unwrap_or("");
        let is_bad = !msg.is_empty();
        if let Some(mut fld) = widget.borrow_mut::<KitField>() {
            fld.set_error(cx, msg);
            return;
        }
        if let Some(mut inp) = widget.borrow_mut::<KitTextInput>() {
            inp.set_invalid(cx, is_bad);
            return;
        }
        if let Some(mut ta) = widget.borrow_mut::<KitTextArea>() {
            ta.set_invalid(cx, is_bad);
            return;
        }
        if let Some(mut pw) = widget.borrow_mut::<KitPasswordInput>() {
            pw.set_invalid(cx, is_bad);
            return;
        }
        if let Some(mut srch) = widget.borrow_mut::<KitSearchInput>() {
            srch.set_invalid(cx, is_bad);
            return;
        }
        if let Some(mut num) = widget.borrow_mut::<KitNumberInput>() {
            num.set_invalid(cx, is_bad);
            return;
        }
        if let Some(mut cb) = widget.borrow_mut::<KitComboBox>() {
            cb.set_invalid(cx, is_bad);
            return;
        }
        if let Some(mut sel) = widget.borrow_mut::<KitSelect>() {
            sel.set_invalid(cx, is_bad);
            return;
        }
        if let Some(mut rg) = widget.borrow_mut::<KitRadioGroup>() {
            rg.set_invalid(cx, is_bad);
            return;
        }
        if let Some(mut sl) = widget.borrow_mut::<KitSlider>() {
            sl.set_invalid(cx, is_bad);
            return;
        }
        if let Some(mut chk) = widget.borrow_mut::<KitCheckBox>() {
            chk.set_invalid(cx, is_bad);
        }
    }

    fn focus_control(cx: &mut Cx, widget: &WidgetRef) {
        navigation::set_keyboard_modality(cx, true);
        if let Some(fld) = widget.borrow::<KitField>() {
            fld.input().focus(cx);
            return;
        }
        if let Some(mut inp) = widget.borrow_mut::<KitTextInput>() {
            inp.focus(cx);
            return;
        }
        if let Some(mut ta) = widget.borrow_mut::<KitTextArea>() {
            ta.focus(cx);
            return;
        }
        if let Some(pw) = widget.borrow::<KitPasswordInput>() {
            pw.focus(cx);
            return;
        }
        if let Some(srch) = widget.borrow::<KitSearchInput>() {
            srch.focus(cx);
            return;
        }
        if let Some(num) = widget.borrow::<KitNumberInput>() {
            num.focus(cx);
            return;
        }
        if let Some(mut cb) = widget.borrow_mut::<KitComboBox>() {
            cb.focus(cx);
            return;
        }
        if let Some(sel) = widget.borrow::<KitSelect>() {
            sel.focus(cx);
            return;
        }
        if let Some(mut rg) = widget.borrow_mut::<KitRadioGroup>() {
            rg.focus(cx);
            return;
        }
        if let Some(sl) = widget.borrow::<KitSlider>() {
            sl.focus(cx);
            return;
        }
        let area = widget.area();
        if !area.is_empty() {
            cx.set_key_focus(area);
        }
    }

    /// Walks the form's widget subtree in visual / Tab traversal order to order registered field IDs.
    fn compute_focus_order(&self, cx: &mut Cx) -> Vec<String> {
        let mut uid_to_id = Vec::with_capacity(self.bound_fields.len());
        for entry in &self.bound_fields {
            let w = self.view.widget(cx, &entry.path);
            if let Some(uid) = w.try_widget_uid() {
                uid_to_id.push((uid, entry.id.clone()));
            }
        }
        let mut ordered = Vec::with_capacity(self.bound_fields.len());
        fn walk_tree(
            node: &WidgetRef,
            uid_to_id: &[(WidgetUid, String)],
            ordered: &mut Vec<String>,
            seen: &mut std::collections::HashSet<WidgetUid>,
        ) {
            let Some(uid) = node.try_widget_uid() else {
                return;
            };
            if !seen.insert(uid) {
                return;
            }
            if let Some((_, fid)) = uid_to_id.iter().find(|(u, _)| *u == uid) {
                if !ordered.contains(fid) {
                    ordered.push(fid.clone());
                }
            }
            let mut kids = Vec::new();
            node.children(&mut |_, child| kids.push(child));
            for child in kids {
                walk_tree(&child, uid_to_id, ordered, seen);
            }
        }
        let body = self.view.widget(cx, ids!(body));
        let mut seen = std::collections::HashSet::new();
        walk_tree(&body, &uid_to_id, &mut ordered, &mut seen);
        for entry in &self.bound_fields {
            if !ordered.contains(&entry.id) {
                ordered.push(entry.id.clone());
            }
        }
        ordered
    }

    fn scroll_view_to_abs_rect(cx: &mut Cx, v: &mut View, padded_rect: &mut Rect) {
        let Some(ext) = v.scroll_extent() else {
            return;
        };
        let Some(view_rect) = KitHost::resolved_area_rect(cx, v.area()) else {
            return;
        };
        if view_rect.size.x <= 0.0 && view_rect.size.y <= 0.0 {
            return;
        }
        let content_pos = padded_rect.pos - view_rect.pos + ext.pos;
        let step_axis = |cur: f64, vis: f64, total: f64, pos: f64, size: f64| -> f64 {
            if vis <= 0.0 {
                return cur;
            }
            let next = if pos < cur {
                pos
            } else if pos + size > cur + vis {
                pos + size - vis
            } else {
                cur
            };
            let max_scroll = (total - vis).max(0.0);
            next.clamp(0.0, max_scroll)
        };
        let next = dvec2(
            step_axis(
                ext.pos.x,
                ext.visible.x,
                ext.total.x,
                content_pos.x,
                padded_rect.size.x,
            ),
            step_axis(
                ext.pos.y,
                ext.visible.y,
                ext.total.y,
                content_pos.y,
                padded_rect.size.y,
            ),
        );
        let delta = next - ext.pos;
        if delta.x.abs() > 0.01 || delta.y.abs() > 0.01 {
            v.set_scroll_pos(cx, next);
            padded_rect.pos -= delta;
        }
    }

    /// Scrolls every scrollable container `View` inside `KitForm` (including `body` or `self.view`
    /// itself) without touching `cx.widget_tree()` (avoiding `RefCell` re-entrancy while `&mut self`
    /// is borrowed), bringing `target` into the visible viewport and focusing its interactive `NavStop`.
    pub fn scroll_to_and_focus_field(&mut self, cx: &mut Cx, field_id: &str) -> bool {
        let Some(entry) = self.bound_fields.iter().find(|e| e.id == field_id) else {
            return false;
        };
        let target = self.view.widget(cx, &entry.path);
        if target.is_empty() || !target.visible() {
            return false;
        }
        let target_area = target.area();
        if let Some(raw_rect) = KitHost::resolved_area_rect(cx, target_area) {
            let mut padded_rect = Rect {
                pos: dvec2(raw_rect.pos.x - 4.0, raw_rect.pos.y - 12.0),
                size: dvec2(raw_rect.size.x + 8.0, raw_rect.size.y + 24.0),
            };

            fn find_scroll_ancestors(
                node: &WidgetRef,
                target_uid: WidgetUid,
                acc: &mut Vec<WidgetRef>,
                seen: &mut std::collections::HashSet<WidgetUid>,
            ) -> bool {
                let Some(uid) = node.try_widget_uid() else {
                    return false;
                };
                if !seen.insert(uid) {
                    return false;
                }
                if uid == target_uid {
                    return true;
                }
                let mut kids = Vec::new();
                node.children(&mut |_, child| kids.push(child));
                for child in kids {
                    if find_scroll_ancestors(&child, target_uid, acc, seen) {
                        if node
                            .borrow::<View>()
                            .is_some_and(|v| v.scroll_extent().is_some())
                        {
                            acc.push(node.clone());
                        }
                        return true;
                    }
                }
                false
            }

            let mut ancestor_views = Vec::new();
            if let Some(tuid) = target.try_widget_uid() {
                let root_body = self.view.widget(cx, ids!(body));
                let mut seen = std::collections::HashSet::new();
                let _ = find_scroll_ancestors(&root_body, tuid, &mut ancestor_views, &mut seen);
            }

            for sv in ancestor_views {
                if let Some(mut v) = sv.borrow_mut::<View>() {
                    Self::scroll_view_to_abs_rect(cx, &mut v, &mut padded_rect);
                }
            }
            if self.view.scroll_extent().is_some() {
                Self::scroll_view_to_abs_rect(cx, &mut self.view, &mut padded_rect);
            }
        }

        Self::focus_control(cx, &target);
        cx.redraw_all();
        true
    }

    fn evaluate_all_validators(&mut self, cx: &mut Cx) {
        for entry in &self.bound_fields {
            let w = self.view.widget(cx, &entry.path);
            let en = Self::is_control_enabled(cx, &w);
            self.state.set_field_enabled(&entry.id, en);
        }
        let snapshot = self.state.draft_snapshot();
        for entry in &self.bound_fields {
            let w = self.view.widget(cx, &entry.path);
            let val = snapshot.get(&entry.id).map(String::as_str).unwrap_or("");
            let err = Self::intrinsic_control_error(&w)
                .or_else(|| entry.validator.as_ref().and_then(|vf| vf(val, &snapshot)));
            self.state.set_field_error(&entry.id, err);
        }
        self.reapply_visible_errors(cx);
    }

    fn reapply_visible_errors(&self, cx: &mut Cx) {
        for entry in &self.bound_fields {
            let w = self.view.widget(cx, &entry.path);
            let vis_err = self.state.visible_field_error(&entry.id);
            Self::apply_control_visible_error(cx, &w, vis_err);
            if let Some(ref err_path) = entry.error_label_path {
                let msg = vis_err.unwrap_or("");
                let err_w = self.view.widget(cx, err_path);
                err_w.set_visible(cx, !msg.is_empty());
                err_w.set_text(cx, msg);
            }
        }
    }

    fn poll_bound_controls(&mut self, cx: &mut Cx) -> Vec<String> {
        let mut changed_ids = Vec::new();
        for idx in 0..self.bound_fields.len() {
            let path = self.bound_fields[idx].path.clone();
            let id = self.bound_fields[idx].id.clone();
            let w = self.view.widget(cx, &path);
            if w.is_empty() {
                continue;
            }
            let en = Self::is_control_enabled(cx, &w);
            self.state.set_field_enabled(&id, en);

            let live_val = Self::read_control_value(&w);
            if self.state.on_field_edit(&id, live_val) {
                changed_ids.push(id.clone());
            }

            let now_focused = Self::is_control_focused(cx, &w);
            if self.bound_fields[idx].had_focus && !now_focused {
                self.state.mark_field_touched(&id);
            }
            self.bound_fields[idx].had_focus = now_focused;
        }
        if !changed_ids.is_empty() {
            self.evaluate_all_validators(cx);
        } else {
            // Even when only blur (`touched`) changed, refresh visible error state!
            self.evaluate_all_validators(cx);
        }
        changed_ids
    }

    /// Registers (or updates) a child control under `path` (`ids!(...)`) with `field_id`,
    /// seeding its current value as the committed baseline and attaching an optional validator.
    pub fn register_field(
        &mut self,
        cx: &mut Cx,
        field_id: impl Into<String>,
        path: &[LiveId],
        validator: Option<FormValidator>,
    ) {
        let id = field_id.into();
        if id.is_empty() {
            return;
        }
        let w = self.view.widget(cx, path);
        let initial = Self::read_control_value(&w);
        let aux_label = Self::read_control_aux_label(&w);
        let focused = Self::is_control_focused(cx, &w);
        let en = Self::is_control_enabled(cx, &w);
        self.state.register_field(id.clone(), initial);
        self.state.set_field_enabled(&id, en);
        if let Some(existing) = self.bound_fields.iter_mut().find(|e| e.id == id) {
            existing.path = path.to_vec();
            existing.validator = validator;
            existing.committed_aux_label = aux_label;
            existing.had_focus = focused;
        } else {
            self.bound_fields.push(BoundFieldEntry {
                id,
                path: path.to_vec(),
                error_label_path: None,
                validator,
                committed_aux_label: aux_label,
                had_focus: focused,
            });
        }
        self.evaluate_all_validators(cx);
    }

    /// Associates an inline `KitFormErrorLabel` (or `Label`) under `error_label_path` with a
    /// registered standalone control so `KitForm` automatically shows/hides its visible error.
    pub fn bind_error_label(&mut self, cx: &mut Cx, field_id: &str, error_label_path: &[LiveId]) {
        if let Some(entry) = self.bound_fields.iter_mut().find(|e| e.id == field_id) {
            entry.error_label_path = Some(error_label_path.to_vec());
            self.reapply_visible_errors(cx);
        }
    }

    /// Echo-free replacement of the committed snapshot across registered fields (supports
    /// grandfathered disabled IDs on `KitSelect`, `KitComboBox`, and `KitRadioGroup`).
    pub fn set_committed_snapshot(&mut self, cx: &mut Cx, values: &[(&str, &str)]) {
        self.applying_programmatic = true;
        let owned: Vec<(String, String)> = values
            .iter()
            .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
            .collect();
        self.state.commit_snapshot(&owned);
        for (id, val) in &owned {
            if let Some(entry) = self.bound_fields.iter_mut().find(|e| &e.id == id) {
                let w = self.view.widget(cx, &entry.path);
                let fallback = entry.committed_aux_label.clone();
                let _ = cx.capture_actions(|cx| {
                    Self::write_control_value_echo_free(cx, &w, val, fallback.as_deref());
                });
                entry.committed_aux_label = Self::read_control_aux_label(&w);
            }
        }
        self.applying_programmatic = false;
        self.evaluate_all_validators(cx);
        self.sync_chrome(cx);
        self.view.redraw(cx);
    }

    pub fn set_field_error(&mut self, cx: &mut Cx, field_id: &str, error: Option<&str>) {
        self.state.set_field_server_error(field_id, error);
        self.reapply_visible_errors(cx);
    }

    pub fn set_form_error(&mut self, cx: &mut Cx, message: Option<&str>) {
        self.state.set_form_error(message);
        self.sync_chrome(cx);
        self.view.redraw(cx);
    }

    pub fn is_dirty(&self) -> bool {
        self.state.is_dirty()
    }

    pub fn is_valid(&self) -> bool {
        self.state.is_valid()
    }

    pub fn is_submitting(&self) -> bool {
        self.state.is_submitting()
    }

    pub fn form_epoch(&self) -> u64 {
        self.state.form_epoch()
    }

    pub fn form_error(&self) -> Option<&str> {
        self.state.form_error()
    }

    pub fn visible_field_error(&self, field_id: &str) -> Option<&str> {
        self.state.visible_field_error(field_id)
    }

    pub fn is_field_dirty(&self, field_id: &str) -> bool {
        self.state.field(field_id).is_some_and(|f| f.dirty())
    }

    pub fn is_field_touched(&self, field_id: &str) -> bool {
        self.state.field(field_id).is_some_and(|f| f.touched)
    }

    pub fn draft_value(&self, field_id: &str) -> Option<&str> {
        self.state.draft_value(field_id)
    }

    pub fn committed_value(&self, field_id: &str) -> Option<&str> {
        self.state.committed_value(field_id)
    }

    pub fn draft_snapshot(&self) -> BTreeMap<String, String> {
        self.state.draft_snapshot()
    }

    pub fn committed_snapshot(&self) -> BTreeMap<String, String> {
        self.state.committed_snapshot()
    }

    pub fn set_enabled(&mut self, cx: &mut Cx, enabled: bool) {
        self.runtime_enabled = enabled;
        self.enabled = enabled;
        self.state.set_enabled(enabled);
        self.sync_chrome(cx);
        self.view.redraw(cx);
    }

    /// Validates all registered fields in focus order and either:
    /// - scrolls to & focuses the first invalid field (emitting `ValidationFailed`),
    /// - blocks duplicate requests if already submitting (`BlockedInFlight`), or
    /// - locks `is_submitting() == true` and emits a single `Submitted(FormSubmitTicket)`.
    pub fn try_submit(&mut self, cx: &mut Cx) -> FormSubmitOutcome {
        if !self.state.is_submitting() {
            self.state.clear_server_errors();
        }
        let _ = self.poll_bound_controls(cx);
        self.evaluate_all_validators(cx);
        let focus_order = self.compute_focus_order(cx);
        let outcome = self.state.try_begin_submit(&focus_order);
        self.reapply_visible_errors(cx);
        self.sync_chrome(cx);
        match &outcome {
            FormSubmitOutcome::Invalid {
                first_invalid_id,
                invalid_ids,
            } => {
                let _ = self.scroll_to_and_focus_field(cx, first_invalid_id);
                cx.widget_action(
                    self.widget_uid(),
                    KitFormAction::ValidationFailed {
                        first_invalid_id: first_invalid_id.clone(),
                        invalid_ids: invalid_ids.clone(),
                    },
                );
            }
            FormSubmitOutcome::Started(ticket) => {
                cx.widget_action(self.widget_uid(), KitFormAction::Submitted(ticket.clone()));
            }
            FormSubmitOutcome::BlockedDisabled | FormSubmitOutcome::BlockedInFlight { .. } => {}
        }
        self.view.redraw(cx);
        outcome
    }

    /// Resolves an in-flight submission as succeeded (guarded against stale epochs/sequences and
    /// preserving any newer post-submit draft edits without overwriting them!).
    pub fn complete_submit_success(
        &mut self,
        cx: &mut Cx,
        ticket: &FormSubmitTicket,
    ) -> Result<bool, FormAsyncReject> {
        let clean = self.state.resolve_submit_success(ticket)?;
        for entry in &mut self.bound_fields {
            if let Some(submitted_val) = ticket.values.get(&entry.id) {
                let w = self.view.widget(cx, &entry.path);
                if Self::read_control_value(&w) == *submitted_val {
                    entry.committed_aux_label = Self::read_control_aux_label(&w);
                }
            }
        }
        self.evaluate_all_validators(cx);
        self.sync_chrome(cx);
        cx.widget_action(
            self.widget_uid(),
            KitFormAction::SubmitSucceeded {
                submit_seq: ticket.submit_seq,
                clean,
            },
        );
        self.view.redraw(cx);
        Ok(clean)
    }

    /// Resolves an in-flight submission as failed: unlocks retry, preserves 100% of live drafts,
    /// renders `form_error` and per-field errors, and scrolls to + focuses the first invalid field!
    pub fn complete_submit_failure(
        &mut self,
        cx: &mut Cx,
        ticket: &FormSubmitTicket,
        form_error: Option<String>,
        field_errors: &[(String, String)],
    ) -> Result<Option<String>, FormAsyncReject> {
        let focus_order = self.compute_focus_order(cx);
        let first_invalid =
            self.state
                .resolve_submit_failure(ticket, form_error, field_errors, &focus_order)?;
        self.reapply_visible_errors(cx);
        self.sync_chrome(cx);
        if let Some(ref fid) = first_invalid {
            let _ = self.scroll_to_and_focus_field(cx, fid);
        }
        cx.widget_action(
            self.widget_uid(),
            KitFormAction::SubmitFailed {
                submit_seq: ticket.submit_seq,
                first_invalid_id: first_invalid.clone(),
            },
        );
        self.view.redraw(cx);
        Ok(first_invalid)
    }

    /// Cancels all unsaved edits and any in-flight request, restoring every bound control back to
    /// its committed snapshot (including grandfathered disabled IDs) with **zero echo actions**!
    pub fn cancel(&mut self, cx: &mut Cx) -> u64 {
        self.applying_programmatic = true;
        let pairs = self.state.cancel_to_committed();
        for (id, committed_val) in &pairs {
            if let Some(entry) = self.bound_fields.iter().find(|e| &e.id == id) {
                let w = self.view.widget(cx, &entry.path);
                let fallback = entry.committed_aux_label.as_deref();
                let _ = cx.capture_actions(|cx| {
                    Self::write_control_value_echo_free(cx, &w, committed_val, fallback);
                });
            }
        }
        self.applying_programmatic = false;
        self.evaluate_all_validators(cx);
        self.sync_chrome(cx);
        let epoch = self.state.form_epoch();
        cx.widget_action(
            self.widget_uid(),
            KitFormAction::Cancelled { form_epoch: epoch },
        );
        self.view.redraw(cx);
        epoch
    }

    pub fn submitted(&self, actions: &Actions) -> Option<FormSubmitTicket> {
        for act in actions.filter_widget_actions_cast::<KitFormAction>(self.widget_uid()) {
            if let KitFormAction::Submitted(ticket) = act {
                return Some(ticket);
            }
        }
        None
    }

    pub fn validation_failed(&self, actions: &Actions) -> Option<(String, Vec<String>)> {
        for act in actions.filter_widget_actions_cast::<KitFormAction>(self.widget_uid()) {
            if let KitFormAction::ValidationFailed {
                first_invalid_id,
                invalid_ids,
            } = act
            {
                return Some((first_invalid_id, invalid_ids));
            }
        }
        None
    }

    pub fn cancelled(&self, actions: &Actions) -> Option<u64> {
        for act in actions.filter_widget_actions_cast::<KitFormAction>(self.widget_uid()) {
            if let KitFormAction::Cancelled { form_epoch } = act {
                return Some(form_epoch);
            }
        }
        None
    }

    pub fn field_changed(&self, actions: &Actions) -> Option<(String, bool)> {
        for act in actions.filter_widget_actions_cast::<KitFormAction>(self.widget_uid()) {
            if let KitFormAction::FieldChanged { field_id, dirty } = act {
                return Some((field_id, dirty));
            }
        }
        None
    }
}

impl Widget for KitForm {
    fn semantics(&self, _cx: &Cx, node: &mut a11y_tree::Node) {
        node.role = a11y_tree::Role::Form;
        let name = self.a11y_name.as_ref();
        if !name.is_empty() {
            makepad_platform::a11y::set_string(&mut node.name, name);
        }
        node.states
            .set(a11y_tree::States::BUSY, self.state.is_submitting());
        node.states.set(a11y_tree::States::DISABLED, !self.enabled);
    }

    fn is_interactive(&self) -> bool {
        false
    }

    fn handle_event(&mut self, cx: &mut Cx, event: &Event, scope: &mut Scope) {
        if !self.view.visible() {
            return;
        }
        if !self.enabled {
            return;
        }

        // Check pre-dispatch focus & IME state on registered fields so an IME-confirming `ReturnKey`
        // or menu-closing `ReturnKey` NEVER accidentally submits the form!
        let mut enter_submit_candidate = false;
        if self.submit_on_enter
            && !KitHost::has_any_open_menu(cx)
            && !KitHost::any_menu_just_closed(cx)
        {
            if let Event::KeyDown(key) = event {
                if matches!(key.key_code, KeyCode::ReturnKey | KeyCode::NumpadEnter)
                    && !key.is_repeat
                    && !key.modifiers.alt
                    && !key.modifiers.shift
                {
                    for entry in &self.bound_fields {
                        let w = self.view.widget(cx, &entry.path);
                        if Self::is_control_focused(cx, &w)
                            && !Self::is_control_composing(&w)
                            && Self::is_single_line_enter_submit_control(cx, &w)
                        {
                            enter_submit_candidate = true;
                            break;
                        }
                    }
                }
            }
        }

        let inner_actions = cx.capture_actions(|cx| {
            self.view.handle_event(cx, event, scope);
        });

        let footer_w = self.direct_child(live_id!(form_footer));
        let submit_clicked = self.show_footer
            && footer_w
                .button(cx, ids!(form_submit_btn))
                .clicked(&inner_actions);
        let cancel_clicked = self.show_footer
            && !self.cancel_text.is_empty()
            && footer_w
                .button(cx, ids!(form_cancel_btn))
                .clicked(&inner_actions);

        let mut textarea_shortcut_submitted = false;
        for entry in &self.bound_fields {
            let w = self.view.widget(cx, &entry.path);
            if w.borrow::<KitTextArea>().is_some()
                && w.as_kit_text_area().submitted(&inner_actions).is_some()
            {
                textarea_shortcut_submitted = true;
                break;
            }
        }

        cx.extend_actions(inner_actions);

        if cancel_clicked {
            let _ = self.cancel(cx);
            return;
        }

        if !self.applying_programmatic
            && !matches!(
                event,
                Event::MouseMove(_) | Event::NextFrame(_) | Event::Timer(_) | Event::Scroll(_)
            )
        {
            let changed_ids = self.poll_bound_controls(cx);
            let dirty = self.state.is_dirty();
            for fid in changed_ids {
                cx.widget_action(
                    self.widget_uid(),
                    KitFormAction::FieldChanged {
                        field_id: fid,
                        dirty,
                    },
                );
            }
        }

        if submit_clicked || enter_submit_candidate || textarea_shortcut_submitted {
            let _ = self.try_submit(cx);
        }
    }

    fn draw_walk(&mut self, cx: &mut Cx2d, scope: &mut Scope, walk: Walk) -> DrawStep {
        let vis = self.view.visible();
        if self.runtime_visible != vis {
            self.runtime_visible = vis;
            if !vis {
                self.state.invalidate_on_unmount();
            } else {
                self.state.remount();
            }
        }
        if !vis {
            return DrawStep::done();
        }
        self.view.draw_walk(cx, scope, walk)
    }
}

impl KitFormRef {
    pub fn register_field(
        &self,
        cx: &mut Cx,
        field_id: impl Into<String>,
        path: &[LiveId],
        validator: Option<FormValidator>,
    ) {
        if let Some(mut f) = self.borrow_mut() {
            f.register_field(cx, field_id, path, validator);
        }
    }

    pub fn bind_error_label(&self, cx: &mut Cx, field_id: &str, error_label_path: &[LiveId]) {
        if let Some(mut f) = self.borrow_mut() {
            f.bind_error_label(cx, field_id, error_label_path);
        }
    }

    pub fn set_committed_snapshot(&self, cx: &mut Cx, values: &[(&str, &str)]) {
        if let Some(mut f) = self.borrow_mut() {
            f.set_committed_snapshot(cx, values);
        }
    }

    pub fn set_field_error(&self, cx: &mut Cx, field_id: &str, error: Option<&str>) {
        if let Some(mut f) = self.borrow_mut() {
            f.set_field_error(cx, field_id, error);
        }
    }

    pub fn set_form_error(&self, cx: &mut Cx, message: Option<&str>) {
        if let Some(mut f) = self.borrow_mut() {
            f.set_form_error(cx, message);
        }
    }

    pub fn set_enabled(&self, cx: &mut Cx, enabled: bool) {
        if let Some(mut f) = self.borrow_mut() {
            f.set_enabled(cx, enabled);
        }
    }

    pub fn is_dirty(&self) -> bool {
        self.borrow().is_some_and(|f| f.is_dirty())
    }

    pub fn is_valid(&self) -> bool {
        self.borrow().is_some_and(|f| f.is_valid())
    }

    pub fn is_submitting(&self) -> bool {
        self.borrow().is_some_and(|f| f.is_submitting())
    }

    pub fn form_epoch(&self) -> u64 {
        self.borrow().map_or(0, |f| f.form_epoch())
    }

    pub fn form_error(&self) -> Option<String> {
        self.borrow()
            .and_then(|f| f.form_error().map(str::to_owned))
    }

    pub fn visible_field_error(&self, field_id: &str) -> Option<String> {
        self.borrow()
            .and_then(|f| f.visible_field_error(field_id).map(str::to_owned))
    }

    pub fn is_field_dirty(&self, field_id: &str) -> bool {
        self.borrow().is_some_and(|f| f.is_field_dirty(field_id))
    }

    pub fn is_field_touched(&self, field_id: &str) -> bool {
        self.borrow().is_some_and(|f| f.is_field_touched(field_id))
    }

    pub fn draft_value(&self, field_id: &str) -> Option<String> {
        self.borrow()
            .and_then(|f| f.draft_value(field_id).map(str::to_owned))
    }

    pub fn committed_value(&self, field_id: &str) -> Option<String> {
        self.borrow()
            .and_then(|f| f.committed_value(field_id).map(str::to_owned))
    }

    pub fn draft_snapshot(&self) -> BTreeMap<String, String> {
        self.borrow()
            .map_or_else(BTreeMap::new, |f| f.draft_snapshot())
    }

    pub fn committed_snapshot(&self) -> BTreeMap<String, String> {
        self.borrow()
            .map_or_else(BTreeMap::new, |f| f.committed_snapshot())
    }

    pub fn scroll_to_and_focus_field(&self, cx: &mut Cx, field_id: &str) -> bool {
        self.borrow_mut()
            .is_some_and(|mut f| f.scroll_to_and_focus_field(cx, field_id))
    }

    pub fn try_submit(&self, cx: &mut Cx) -> FormSubmitOutcome {
        self.borrow_mut()
            .map_or(FormSubmitOutcome::BlockedDisabled, |mut f| f.try_submit(cx))
    }

    pub fn complete_submit_success(
        &self,
        cx: &mut Cx,
        ticket: &FormSubmitTicket,
    ) -> Result<bool, FormAsyncReject> {
        if let Some(mut f) = self.borrow_mut() {
            f.complete_submit_success(cx, ticket)
        } else {
            Err(FormAsyncReject::Unmounted)
        }
    }

    pub fn complete_submit_failure(
        &self,
        cx: &mut Cx,
        ticket: &FormSubmitTicket,
        form_error: Option<String>,
        field_errors: &[(String, String)],
    ) -> Result<Option<String>, FormAsyncReject> {
        if let Some(mut f) = self.borrow_mut() {
            f.complete_submit_failure(cx, ticket, form_error, field_errors)
        } else {
            Err(FormAsyncReject::Unmounted)
        }
    }

    pub fn cancel(&self, cx: &mut Cx) -> u64 {
        self.borrow_mut().map_or(0, |mut f| f.cancel(cx))
    }

    pub fn submitted(&self, actions: &Actions) -> Option<FormSubmitTicket> {
        self.borrow().and_then(|f| f.submitted(actions))
    }

    pub fn validation_failed(&self, actions: &Actions) -> Option<(String, Vec<String>)> {
        self.borrow().and_then(|f| f.validation_failed(actions))
    }

    pub fn cancelled(&self, actions: &Actions) -> Option<u64> {
        self.borrow().and_then(|f| f.cancelled(actions))
    }

    pub fn field_changed(&self, actions: &Actions) -> Option<(String, bool)> {
        self.borrow().and_then(|f| f.field_changed(actions))
    }
}
