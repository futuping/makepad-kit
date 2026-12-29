//! Flat shadcn/ui Base Input adapter over upstream `TextInput`.
//!
//! Fixes three upstream behaviors for desktop and CJK forms:
//! 1. Pressing `Enter` while an IME composition is active (or in the same redraw
//!    tick that just committed one) finalizes the composition without submitting.
//! 2. External `set_text` write-backs apply only the minimal UTF-8 character diff
//!    through `replace_range` without emitting echo actions, keeping both the
//!    current selection and the user's undo history intact.
//! 3. Disabled inputs reject pointer/key focus and participate in `navigation.rs`
//!    so `Tab` and `Shift+Tab` skip them consistently.
use crate::makepad_widgets::{
    makepad_draw::text::selection::{Cursor, Selection},
    text_input::{ReplaceRangeError, TextInputAction, UndoGroup},
    *,
};
pub use makepad_kit_model::{TextInputMetrics, TextInputSize};

const SM: TextInputMetrics = TextInputSize::Small.metrics();
const MD: TextInputMetrics = TextInputSize::Default.metrics();
const LG: TextInputMetrics = TextInputSize::Large.metrics();

script_mod! {
    use mod.prelude.widgets_internal.*
    use mod.widgets.*
    let p = mod.kit.palette

    mod.kit.DrawKitInputChromeBase = #(DrawKitInputChrome::script_component(vm))
    set_type_default() do #(DrawKitInputChrome::script_shader(vm)){
        ..mod.draw.DrawQuad
    }

    mod.kit.KitTextInputInner = TextInputFlat{
        width: Fill
        height: Fill
        margin: 0
        padding: Inset{
            left: #(MD.padding_x as f64 + 1.0)
            right: #(MD.padding_x as f64 + 1.0)
            top: 0.0
            bottom: 0.0
        }
        empty_text: ""
        wrap_empty_text: false
        draw_bg +: {
            border_radius: 0.0
            border_size: 0.0
            color: #0000
            color_hover: #0000
            color_focus: #0000
            color_down: #0000
            color_empty: #0000
            color_disabled: #0000
            color_2: vec4(-1.0, -1.0, -1.0, -1.0)
            border_color: #0000
            border_color_hover: #0000
            border_color_focus: #0000
            border_color_down: #0000
            border_color_empty: #0000
            border_color_disabled: #0000
            border_color_2: vec4(-1.0, -1.0, -1.0, -1.0)
        }
        draw_text +: {
            color: p.foreground
            color_hover: p.foreground
            color_focus: p.foreground
            color_down: p.foreground
            color_disabled: p.muted
            color_empty: p.muted
            color_empty_hover: p.muted
            color_empty_focus: p.muted
            text_style: mod.kit.regular{
                font_size: #(MD.font_px * 0.75)
                line_spacing: 1.0
            }
        }
        draw_selection +: {
            color_dither: 0.0
            border_radius: 2.0
            color: p.selection_unfocused
            color_hover: p.selection_unfocused
            color_focus: p.selection
            color_down: p.selection
            color_empty: #0000
            color_disabled: p.selection_unfocused
            color_2: vec4(-1.0, -1.0, -1.0, -1.0)
        }
        draw_cursor +: {
            border_radius: 0.5
            color: p.foreground
        }
        draw_composition_underline +: {
            color: p.foreground
        }
    }

    mod.kit.KitTextInputBase = #(KitTextInput::register_widget(vm))
    mod.kit.KitTextInput = set_type_default() do mod.kit.KitTextInputBase{
        width: Fill
        height: #(MD.height as f64)
        clip_x: false
        clip_y: false
        margin: 0
        padding: 0
        enabled: true
        invalid: false
        required: false
        inner: mod.kit.KitTextInputInner{}
        draw_chrome +: {
            border_radius: #(MD.radius as f64)
            fill_color: uniform(p.input_bg)
            fill_disabled: uniform(p.input_disabled_bg)
            stroke_color: uniform(p.input_stroke)
            stroke_focus: uniform(p.ring)
            halo_color: uniform(p.halo)
            invalid_stroke: uniform(p.invalid_stroke)
            invalid_focus: uniform(p.destructive_ink)
            invalid_halo: uniform(p.destructive_ring)

            vertex: fn() {
                self.vertex_pos = self.clip_and_transform_vertex(
                    self.rect_pos - vec2(3.0, 3.0),
                    self.rect_size + vec2(6.0, 6.0)
                )
            }

            pixel: fn() {
                let q = self.pos * (self.rect_size + vec2(6.0, 6.0)) - vec2(3.0, 3.0)
                let dpi = max(self.draw_pass.dpi_factor, 0.001)
                let origin = self.rect_pos + self.draw_list.view_shift
                let lo = floor(origin * dpi + vec2(0.5)) / dpi - origin
                let hi = floor((origin + self.rect_size) * dpi + vec2(0.5)) / dpi - origin
                let d = abs(q - (lo + hi) * 0.5) - (hi - lo) * 0.5 + vec2(self.border_radius)

                let arc = max(d, vec2(0.0))
                let dist = length(arc) + min(max(d.x, d.y), 0.0) - self.border_radius
                let inv = 0.5 / max(length(arc), 0.0001)
                let round_part = step(0.0001, min(d.x, d.y))
                let out_dist = dist - dist * dist * inv * round_part
                let in_dist = dist + 1.0 - (dist + 1.0) * (dist + 1.0) * inv * round_part
                let derivative = 1.0 / max(length(dFdx(q)), 0.001)
                let aa = if abs(derivative - dpi) < 0.001 { dpi } else { derivative }

                let outside = clamp(0.5 - out_dist * aa, 0.0, 1.0)
                let inside = clamp(0.5 - in_dist * aa, 0.0, 1.0)
                let halo = clamp(0.5 - (dist - 3.0) * aa, 0.0, 1.0) - outside

                let base_fill = mix(self.fill_color, self.fill_disabled, self.disabled)
                let normal_border = mix(self.stroke_color, self.stroke_focus, self.focus)
                let err_border = mix(self.invalid_stroke, self.invalid_focus, self.focus)
                let border = mix(normal_border, err_border, self.invalid)
                let ring = mix(self.halo_color, self.invalid_halo, self.invalid)
                let show_ring = max(self.focus, self.invalid * (1.0 - self.disabled))

                let layers = Pal.premul(base_fill) * inside
                    + Pal.premul(border) * (outside - inside)
                    + Pal.premul(ring) * halo * show_ring
                return layers * (1.0 - 0.5 * self.disabled)
            }
        }
    }

    mod.kit.KitTextInputSm = mod.kit.KitTextInput{
        height: #(SM.height as f64)
        draw_chrome.border_radius: #(SM.radius as f64)
        inner +: {
            draw_text.text_style.font_size: #(SM.font_px.ceil() * 0.75)
            draw_text.font_scale: #(SM.font_px / SM.font_px.ceil())
        }
    }

    mod.kit.KitTextInputLg = mod.kit.KitTextInput{
        height: #(LG.height as f64)
        draw_chrome.border_radius: #(LG.radius as f64)
    }
}

#[derive(Script, ScriptHook)]
#[repr(C)]
pub struct DrawKitInputChrome {
    #[deref]
    draw_super: DrawQuad,
    #[live]
    focus: f32,
    #[live]
    disabled: f32,
    #[live]
    invalid: f32,
    #[live(10.0)]
    border_radius: f32,
}

#[derive(Script, Widget)]
pub struct KitTextInput {
    #[uid]
    uid: WidgetUid,
    #[source]
    source: ScriptObjectRef,
    #[walk]
    walk: Walk,
    #[layout]
    layout: Layout,
    #[redraw]
    #[live]
    draw_chrome: DrawKitInputChrome,
    #[area]
    #[live]
    pub inner: TextInput,

    #[live(true)]
    #[visible]
    pub visible: bool,
    #[live(true)]
    pub enabled: bool,
    #[live(false)]
    pub invalid: bool,
    #[live(false)]
    pub required: bool,
    #[live]
    pub empty_text: String,
    #[live]
    pub text: String,
    #[live]
    pub a11y_name: ArcStringMut,
    #[live(false)]
    pub is_read_only: bool,
    #[live(false)]
    pub is_numeric_only: bool,
    #[live(false)]
    pub is_password: bool,

    #[rust]
    seeded: bool,
    #[rust]
    runtime_visible: bool,
    #[rust]
    runtime_enabled: bool,
    #[rust]
    runtime_invalid: bool,
    #[rust]
    runtime_required: bool,
    #[rust]
    runtime_read_only: bool,
    #[rust]
    runtime_numeric_only: bool,
    #[rust]
    runtime_password: bool,
    #[rust]
    composing_redraw_id: Option<u64>,
    #[rust]
    laidout_font_generations: Option<(u64, u64)>,
    #[rust]
    labelled_by: Option<a11y_tree::NodeId>,
    #[rust]
    described_by: Option<a11y_tree::NodeId>,
    #[rust]
    error_node: Option<a11y_tree::NodeId>,
    #[rust]
    fallback_label: String,
}

impl ScriptHook for KitTextInput {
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
            self.runtime_invalid = self.invalid;
            self.runtime_required = self.required;
            self.runtime_read_only = self.is_read_only;
            self.runtime_numeric_only = self.is_numeric_only;
            self.runtime_password = self.is_password;
        } else if is_reload {
            self.visible = self.runtime_visible;
            self.enabled = self.runtime_enabled;
            self.invalid = self.runtime_invalid;
            self.required = self.runtime_required;
            self.is_read_only = self.runtime_read_only;
            self.is_numeric_only = self.runtime_numeric_only;
            self.is_password = self.runtime_password;
        } else {
            self.runtime_visible = self.visible;
            self.runtime_enabled = self.enabled;
            self.runtime_invalid = self.invalid;
            self.runtime_required = self.required;
            self.runtime_read_only = self.is_read_only;
            self.runtime_numeric_only = self.is_numeric_only;
            self.runtime_password = self.is_password;
        }
        vm.with_cx_mut(|cx| {
            self.inner.set_empty_text(cx, self.empty_text.clone());
            self.inner.set_is_read_only(cx, self.is_read_only);
            self.inner.set_is_numeric_only(cx, self.is_numeric_only);
            self.inner.set_is_password(cx, self.is_password);
            self.inner.set_disabled(cx, !self.enabled);
            if !self.seeded && !is_reload {
                self.seeded = true;
                if !self.text.is_empty() {
                    self.inner.set_text(cx, &self.text);
                }
            } else if is_reload {
                self.text = self.inner.text();
            }
            if !self.enabled && cx.has_key_focus(self.inner.area()) {
                cx.set_key_focus(Area::Empty);
            }
        });
    }
}

/// Compute the minimal changed UTF-8 slice `(start..old_end, start..new_end)` aligned
/// to `char` boundaries, plus a mapped selection that preserves in-span offsets when
/// the character count is unchanged and clamps safely otherwise.
fn diff_and_map_selection(
    old: &str,
    new: &str,
    selection: Selection,
) -> ((usize, usize), (usize, usize), Selection) {
    let prefix_chars = old
        .chars()
        .zip(new.chars())
        .take_while(|(a, b)| a == b)
        .count();
    let old_chars = old.chars().count();
    let new_chars = new.chars().count();
    let max_suffix = old_chars.min(new_chars).saturating_sub(prefix_chars);
    let suffix_chars = old
        .chars()
        .rev()
        .zip(new.chars().rev())
        .take_while(|(a, b)| a == b)
        .count()
        .min(max_suffix);

    let char_to_byte = |s: &str, c: usize| -> usize {
        if c == 0 {
            0
        } else {
            s.char_indices().nth(c).map_or(s.len(), |(idx, _)| idx)
        }
    };

    let start = char_to_byte(old, prefix_chars);
    let old_end = char_to_byte(old, old_chars - suffix_chars);
    let new_end = char_to_byte(new, new_chars - suffix_chars);
    let new_span_chars = (new_chars - suffix_chars).saturating_sub(prefix_chars);

    let map_index = |byte_idx: usize| -> usize {
        let clamped = byte_idx.min(old.len());
        let safe_old = (0..=clamped)
            .rev()
            .find(|&i| old.is_char_boundary(i))
            .unwrap_or(0);
        if safe_old <= start {
            safe_old
        } else if safe_old >= old_end {
            (safe_old - old_end + new_end).min(new.len())
        } else {
            let offset_chars = old[start..safe_old].chars().count();
            let target_chars = prefix_chars + offset_chars.min(new_span_chars);
            char_to_byte(new, target_chars)
        }
    };

    let mapped = Selection {
        anchor: Cursor {
            index: map_index(selection.anchor.index),
            prefer_next_row: selection.anchor.prefer_next_row,
        },
        cursor: Cursor {
            index: map_index(selection.cursor.index),
            prefer_next_row: selection.cursor.prefer_next_row,
        },
    };
    ((start, old_end), (start, new_end), mapped)
}

impl KitTextInput {
    pub fn enabled(&self) -> bool {
        self.enabled
    }

    pub fn set_enabled(&mut self, cx: &mut Cx, enabled: bool) {
        self.runtime_enabled = enabled;
        if self.enabled != enabled {
            self.enabled = enabled;
            self.inner.set_disabled(cx, !enabled);
            if !enabled && cx.has_key_focus(self.inner.area()) {
                cx.set_key_focus(Area::Empty);
            }
            self.draw_chrome.redraw(cx);
        }
    }

    pub fn invalid(&self) -> bool {
        self.invalid
    }

    pub fn set_invalid(&mut self, cx: &mut Cx, invalid: bool) {
        self.runtime_invalid = invalid;
        if self.invalid != invalid {
            self.invalid = invalid;
            self.draw_chrome.redraw(cx);
        }
    }

    pub fn required(&self) -> bool {
        self.required
    }

    pub fn set_required(&mut self, cx: &mut Cx, required: bool) {
        self.runtime_required = required;
        if self.required != required {
            self.required = required;
            self.draw_chrome.redraw(cx);
        }
    }

    pub fn is_read_only(&self) -> bool {
        self.is_read_only || self.inner.is_read_only()
    }

    pub fn set_read_only(&mut self, cx: &mut Cx, read_only: bool) {
        self.runtime_read_only = read_only;
        if self.is_read_only != read_only || self.inner.is_read_only() != read_only {
            self.is_read_only = read_only;
            self.inner.set_is_read_only(cx, read_only);
            self.draw_chrome.redraw(cx);
        }
    }

    pub fn focused(&self, cx: &Cx) -> bool {
        !self.inner.area().is_empty() && cx.has_key_focus(self.inner.area())
    }

    pub fn focus(&mut self, cx: &mut Cx) {
        if self.enabled {
            self.inner.take_key_focus_from_user(cx);
            self.draw_chrome.redraw(cx);
        }
    }

    pub fn is_composing(&self) -> bool {
        self.inner.is_composing()
    }

    pub fn selection(&self) -> Selection {
        self.inner.selection()
    }

    pub fn set_selection(&mut self, cx: &mut Cx, selection: Selection) {
        self.inner.set_selection(cx, selection);
    }

    pub fn selected_text(&self) -> &str {
        self.inner.selected_text()
    }

    pub fn undo(&mut self, cx: &mut Cx) -> bool {
        self.dispatch_history_shortcut(cx, false)
    }

    pub fn redo(&mut self, cx: &mut Cx) -> bool {
        self.dispatch_history_shortcut(cx, true)
    }

    fn dispatch_history_shortcut(&mut self, cx: &mut Cx, redo: bool) -> bool {
        if !self.enabled || self.is_read_only || self.inner.is_read_only() {
            return false;
        }
        let before = self.inner.text();
        let before_sel = self.inner.selection();
        let prev_focus = cx.key_focus();
        let area = self.inner.area();
        if !area.is_empty() && prev_focus != area {
            cx.set_key_focus(area);
            cx.action(());
            cx.handle_actions();
        }
        let key = Event::KeyDown(KeyEvent {
            key_code: KeyCode::KeyZ,
            is_repeat: false,
            modifiers: KeyModifiers {
                shift: redo,
                control: !cfg!(target_vendor = "apple"),
                alt: false,
                logo: cfg!(target_vendor = "apple"),
            },
            time: 0.0,
        });
        let _ = cx.capture_actions(|cx| {
            self.inner.handle_event(cx, &key, &mut Scope::empty());
        });
        if !area.is_empty() && prev_focus != area {
            cx.set_key_focus(prev_focus);
            cx.action(());
            cx.handle_actions();
        }
        let now_sel = self.inner.selection();
        let changed = self.inner.text() != before
            || (now_sel.anchor.index, now_sel.cursor.index)
                != (before_sel.anchor.index, before_sel.cursor.index);
        if changed {
            self.text = self.inner.text();
            self.draw_chrome.redraw(cx);
        }
        changed
    }

    pub(crate) fn set_field_relations(
        &mut self,
        labelled_by: Option<a11y_tree::NodeId>,
        described_by: Option<a11y_tree::NodeId>,
        error_node: Option<a11y_tree::NodeId>,
        fallback_label: String,
    ) {
        self.labelled_by = labelled_by;
        self.described_by = described_by;
        self.error_node = error_node;
        self.fallback_label = fallback_label;
    }

    /// Hard-reset text, clearing selection and undo history (e.g. form Reset button).
    pub fn set_text_reset(&mut self, cx: &mut Cx, text: &str) {
        self.seeded = true;
        self.text = text.to_owned();
        self.inner.set_text(cx, text);
        self.draw_chrome.redraw(cx);
    }

    /// Controlled / external write-back that preserves both selection and undo history.
    pub fn sync_external_text(
        &mut self,
        cx: &mut Cx,
        new_text: &str,
    ) -> Result<(), ReplaceRangeError> {
        self.seeded = true;
        let old_text = self.inner.text();
        if old_text == new_text {
            self.text = new_text.to_owned();
            return Ok(());
        }
        if self.inner.is_composing() {
            return Err(ReplaceRangeError::Composing);
        }
        let prev_selection = self.inner.selection();
        let ((start, old_end), (_, new_end), mapped_sel) =
            diff_and_map_selection(&old_text, new_text, prev_selection);

        let was_read_only = self.inner.is_read_only();
        if was_read_only {
            self.inner.set_is_read_only(cx, false);
        }
        let mut outcome = Ok(());
        let _ = cx.capture_actions(|cx| {
            outcome = self.inner.replace_range(
                cx,
                start..old_end,
                &new_text[start..new_end],
                UndoGroup::New,
            );
        });
        if was_read_only {
            self.inner.set_is_read_only(cx, true);
        }
        outcome?;
        self.inner.set_selection(cx, mapped_sel);
        self.text = self.inner.text();
        self.draw_chrome.redraw(cx);
        Ok(())
    }

    pub(crate) fn inner_uid(&self) -> WidgetUid {
        self.inner.widget_uid()
    }
}

impl Widget for KitTextInput {
    fn semantics(&self, cx: &Cx, node: &mut a11y_tree::Node) {
        self.inner.semantics(cx, node);
        let explicit = self.a11y_name.as_ref();
        if !explicit.is_empty() {
            node.name.clear();
            node.name.push_str(explicit);
        } else if node.name.is_empty() && !self.fallback_label.is_empty() {
            node.name.clear();
            node.name.push_str(&self.fallback_label);
        }
        node.states.set(a11y_tree::States::DISABLED, !self.enabled);
        node.states.set(
            a11y_tree::States::EDITABLE,
            self.enabled && !self.inner.is_read_only(),
        );
        node.states.set(a11y_tree::States::INVALID, self.invalid);
        node.states.set(a11y_tree::States::REQUIRED, self.required);
        if !self.enabled {
            node.actions = a11y_tree::Actions::empty();
        }
        node.relations.labelled_by.clear();
        if let Some(id) = self.labelled_by {
            node.relations.labelled_by.push(id);
        }
        node.relations.described_by.clear();
        if let Some(id) = self.described_by {
            node.relations.described_by.push(id);
        }
        node.relations.error_message.clear();
        if let Some(id) = self.error_node {
            node.relations.error_message.push(id);
            if !node.relations.described_by.contains(&id) {
                node.relations.described_by.push(id);
            }
        }
    }

    fn handle_action(
        &mut self,
        cx: &mut Cx,
        action: &a11y_tree::ActionRequest,
        scope: &mut Scope,
    ) -> a11y_tree::ActionResult {
        if !self.enabled {
            return a11y_tree::ActionResult::Disabled;
        }
        self.inner.handle_action(cx, action, scope)
    }

    fn handle_event(&mut self, cx: &mut Cx, event: &Event, scope: &mut Scope) {
        if !self.visible {
            return;
        }
        if !self.enabled {
            if !self.inner.area().is_empty() && cx.has_key_focus(self.inner.area()) {
                cx.set_key_focus(Area::Empty);
            }
            return;
        }

        // Guard IME composition against premature Enter submission.
        if self.focused(cx) {
            if let Event::KeyDown(KeyEvent {
                key_code: KeyCode::ReturnKey | KeyCode::NumpadEnter,
                ..
            }) = event
            {
                if self.inner.is_composing() {
                    let sel = self.inner.selection();
                    self.inner.set_selection(cx, sel);
                    self.composing_redraw_id = None;
                    self.text = self.inner.text();
                    return;
                }
                if self.composing_redraw_id == Some(cx.redraw_id()) {
                    self.composing_redraw_id = None;
                    return;
                }
            }
        }

        let prev_text = self.text.clone();
        let was_composing = self.inner.is_composing();
        let was_focused = self.focused(cx);
        self.inner.handle_event(cx, event, scope);
        let now_composing = self.inner.is_composing();
        if was_composing || now_composing {
            self.composing_redraw_id = Some(cx.redraw_id());
        }
        let now_text = self.inner.text();
        if matches!(
            event,
            Event::KeyFocus(kf)
                if !self.inner.area().is_empty()
                    && (kf.prev == self.inner.area() || kf.focus == self.inner.area())
        ) || self.focused(cx) != was_focused
            || now_text != prev_text
            || now_composing != was_composing
        {
            self.draw_chrome.redraw(cx);
        }
        self.text = now_text;
    }

    fn draw_walk(&mut self, cx: &mut Cx2d, scope: &mut Scope, walk: Walk) -> DrawStep {
        self.runtime_visible = self.visible;
        if !self.visible {
            return DrawStep::done();
        }
        self.seeded = true;
        let font_generations = {
            let cx_ref: &mut Cx = cx.cx.cx;
            let family_gen = if cx_ref
                .has_global::<std::rc::Rc<std::cell::RefCell<makepad_draw::text::fonts::Fonts>>>()
            {
                cx_ref
                    .get_global::<std::rc::Rc<std::cell::RefCell<makepad_draw::text::fonts::Fonts>>>(
                    )
                    .borrow()
                    .font_family_generation()
            } else {
                0
            };
            (family_gen, cx_ref.script_resource_generation())
        };
        if self.laidout_font_generations != Some(font_generations) {
            let had_prev = self
                .laidout_font_generations
                .replace(font_generations)
                .is_some();
            if had_prev {
                // Upstream `TextInput` caches `laidout_text` without keying on async font or
                // resource generations (e.g. Web `.ttf` fetches or lazy CJK fallback loads).
                // Re-applying `is_password` clears `laidout_text` while preserving text,
                // selection and undo history.
                self.inner.set_is_password(cx.cx.cx, self.is_password);
            }
        }
        self.draw_chrome.focus = if self.focused(cx.cx.cx) && self.enabled {
            1.0
        } else {
            0.0
        };
        self.draw_chrome.disabled = if self.enabled { 0.0 } else { 1.0 };
        self.draw_chrome.invalid = if self.invalid { 1.0 } else { 0.0 };

        let chrome_layout = Layout {
            padding: Inset::default(),
            clip_x: false,
            clip_y: false,
            ..self.layout
        };
        self.draw_chrome.begin(cx, walk, chrome_layout);
        let _ = self.inner.draw_walk(cx, scope, Walk::fill());
        self.draw_chrome.end(cx);
        DrawStep::done()
    }

    fn text(&self) -> String {
        self.inner.text()
    }

    fn set_text(&mut self, cx: &mut Cx, v: &str) {
        match self.sync_external_text(cx, v) {
            Ok(()) => {}
            // Keep active IME preedit & undo intact, and respect numeric/filter rejections.
            Err(ReplaceRangeError::Composing | ReplaceRangeError::Rejected) => {}
            Err(_) => self.set_text_reset(cx, v),
        }
    }

    fn set_disabled(&mut self, cx: &mut Cx, disabled: bool) {
        self.set_enabled(cx, !disabled);
    }

    fn disabled(&self, _cx: &Cx) -> bool {
        !self.enabled
    }
}

impl KitTextInputRef {
    pub fn changed(&self, actions: &Actions) -> Option<String> {
        let uid = self.borrow()?.inner_uid();
        for action in actions.filter_widget_actions_cast::<TextInputAction>(uid) {
            if let TextInputAction::Changed(text) = action {
                return Some(text);
            }
        }
        None
    }

    pub fn returned(&self, actions: &Actions) -> Option<(String, KeyModifiers)> {
        let uid = self.borrow()?.inner_uid();
        for action in actions.filter_widget_actions_cast::<TextInputAction>(uid) {
            if let TextInputAction::Returned(text, modifiers) = action {
                return Some((text, modifiers));
            }
        }
        None
    }

    pub fn escaped(&self, actions: &Actions) -> bool {
        let Some(uid) = self.borrow().map(|inner| inner.inner_uid()) else {
            return false;
        };
        actions
            .filter_widget_actions_cast::<TextInputAction>(uid)
            .any(|action| matches!(action, TextInputAction::Escaped))
    }

    pub fn key_focus_lost(&self, actions: &Actions) -> bool {
        let Some(uid) = self.borrow().map(|inner| inner.inner_uid()) else {
            return false;
        };
        actions
            .filter_widget_actions_cast::<TextInputAction>(uid)
            .any(|action| matches!(action, TextInputAction::KeyFocusLost))
    }

    pub fn set_enabled(&self, cx: &mut Cx, enabled: bool) {
        if let Some(mut inner) = self.borrow_mut() {
            inner.set_enabled(cx, enabled);
        }
    }

    pub fn enabled(&self) -> bool {
        self.borrow().is_some_and(|inner| inner.enabled())
    }

    pub fn set_invalid(&self, cx: &mut Cx, invalid: bool) {
        if let Some(mut inner) = self.borrow_mut() {
            inner.set_invalid(cx, invalid);
        }
    }

    pub fn invalid(&self) -> bool {
        self.borrow().is_some_and(|inner| inner.invalid())
    }

    pub fn set_required(&self, cx: &mut Cx, required: bool) {
        if let Some(mut inner) = self.borrow_mut() {
            inner.set_required(cx, required);
        }
    }

    pub fn required(&self) -> bool {
        self.borrow().is_some_and(|inner| inner.required())
    }

    pub fn is_read_only(&self) -> bool {
        self.borrow().is_some_and(|inner| inner.is_read_only())
    }

    pub fn set_read_only(&self, cx: &mut Cx, read_only: bool) {
        if let Some(mut inner) = self.borrow_mut() {
            inner.set_read_only(cx, read_only);
        }
    }

    pub fn focus(&self, cx: &mut Cx) {
        if let Some(mut inner) = self.borrow_mut() {
            inner.focus(cx);
        }
    }

    pub fn focused(&self, cx: &Cx) -> bool {
        self.borrow().is_some_and(|inner| inner.focused(cx))
    }

    pub fn is_composing(&self) -> bool {
        self.borrow().is_some_and(|inner| inner.is_composing())
    }

    pub fn selection(&self) -> Selection {
        self.borrow()
            .map(|inner| inner.selection())
            .unwrap_or_default()
    }

    pub fn set_selection(&self, cx: &mut Cx, selection: Selection) {
        if let Some(mut inner) = self.borrow_mut() {
            inner.set_selection(cx, selection);
        }
    }

    pub fn selected_text(&self) -> String {
        self.borrow()
            .map(|inner| inner.selected_text().to_owned())
            .unwrap_or_default()
    }

    pub fn undo(&self, cx: &mut Cx) -> bool {
        self.borrow_mut()
            .map(|mut inner| inner.undo(cx))
            .unwrap_or(false)
    }

    pub fn redo(&self, cx: &mut Cx) -> bool {
        self.borrow_mut()
            .map(|mut inner| inner.redo(cx))
            .unwrap_or(false)
    }

    pub fn sync_external_text(&self, cx: &mut Cx, new_text: &str) -> Result<(), ReplaceRangeError> {
        if let Some(mut inner) = self.borrow_mut() {
            inner.sync_external_text(cx, new_text)
        } else {
            Ok(())
        }
    }

    pub fn set_text_reset(&self, cx: &mut Cx, text: &str) {
        if let Some(mut inner) = self.borrow_mut() {
            inner.set_text_reset(cx, text);
        }
    }
}
