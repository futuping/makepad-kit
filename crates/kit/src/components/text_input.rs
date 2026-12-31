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

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct KitTextInputStepAction(pub(crate) i64);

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
        selection_pad: 0.0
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
            border_radius: 0.0
            color: p.selection_unfocused
            color_hover: p.selection_unfocused
            color_focus: p.selection
            color_down: p.selection
            color_empty: #0000
            color_disabled: p.selection_unfocused
            color_2: vec4(-1.0, -1.0, -1.0, -1.0)
        }
        draw_cursor +: {
            show_caret: uniform(1.0)
            border_radius: 0.0
            color: p.foreground
            pixel: fn() {
                let dpi = max(self.draw_pass.dpi_factor, 1.0)
                let world_x = self.rect_pos.x + self.draw_list.view_shift.x
                let world_cx = world_x + self.rect_size.x * 0.5
                let w_dpx = max(floor(1.0 * dpi + 0.5), 1.0)
                let x0_dpx = floor(world_cx * dpi - w_dpx * 0.5 + 0.5)
                let x1_dpx = x0_dpx + w_dpx
                let frag_dpx = (world_x + self.pos.x * self.rect_size.x) * dpi
                let cov = clamp(min(frag_dpx - x0_dpx + 0.5, x1_dpx - frag_dpx + 0.5), 0.0, 1.0)
                let alpha = (1.0 - self.blink) * self.focus * self.show_caret * cov
                return Pal.premul(vec4(self.color.rgb, self.color.a * alpha))
            }
        }
        draw_composition_underline +: {
            color: p.foreground
            pixel: fn() {
                let dpi = max(self.draw_pass.dpi_factor, 1.0)
                let world_x = self.rect_pos.x + self.draw_list.view_shift.x
                let world_y = self.rect_pos.y + self.draw_list.view_shift.y
                let x0_dpx = floor(world_x * dpi + 0.5)
                let x1_dpx = max(x0_dpx + 1.0, floor((world_x + self.rect_size.x) * dpi + 0.5) - 1.0)
                let bot_dpx = floor((world_y + self.rect_size.y) * dpi + 0.5)
                let h_dpx = max(floor(1.0 * dpi + 0.5), 1.0)
                let top_dpx = bot_dpx - h_dpx
                let frag_x_dpx = (world_x + self.pos.x * self.rect_size.x) * dpi
                let frag_y_dpx = (world_y + self.pos.y * self.rect_size.y) * dpi
                let cov_x = clamp(min(frag_x_dpx - x0_dpx + 0.5, x1_dpx - frag_x_dpx + 0.5), 0.0, 1.0)
                let cov_y = clamp(min(frag_y_dpx - top_dpx + 0.5, bot_dpx - frag_y_dpx + 0.5), 0.0, 1.0)
                return Pal.premul(vec4(self.color.rgb, self.color.a * cov_x * cov_y))
            }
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
            draw_text.text_style.font_size: #(SM.font_px * 0.75)
            draw_text.font_scale: 1.0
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
    pub focus: f32,
    #[live]
    pub disabled: f32,
    #[live]
    pub invalid: f32,
    #[live(10.0)]
    pub border_radius: f32,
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
    #[rust]
    role_override: Option<a11y_tree::Role>,
    #[rust]
    popup_expanded_override: Option<bool>,
    #[rust]
    range_override: Option<a11y_tree::RangeValue>,
    #[rust]
    probe_node: a11y_tree::Node,
    #[rust]
    mouse_selecting: bool,
    #[rust]
    mouse_tap_count: u32,
    #[rust]
    last_mouse_down_time: Option<f64>,
    #[rust]
    last_mouse_down_abs: DVec2,
    #[rust]
    last_raw_drag_cursor: Option<usize>,
    #[rust]
    word_drag_origin: Option<(usize, usize)>,
    #[rust]
    auto_scroll_target: Option<DVec2>,
    #[rust]
    auto_scroll_accum_px: f64,
    #[rust]
    auto_scroll_next_frame: NextFrame,
}

impl ScriptHook for KitTextInput {
    fn on_before_apply(
        &mut self,
        _vm: &mut ScriptVm,
        apply: &Apply,
        _scope: &mut Scope,
        _value: ScriptValue,
    ) {
        if apply.is_reload() && self.seeded {
            self.runtime_visible = self.visible;
        }
    }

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
pub(crate) fn diff_and_map_selection(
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
    pub fn set_empty_text(&mut self, cx: &mut Cx, text: &str) {
        if self.empty_text != text {
            self.empty_text.clear();
            self.empty_text.push_str(text);
            self.inner.set_empty_text(cx, self.empty_text.clone());
            self.draw_chrome.redraw(cx);
        }
    }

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

    pub fn is_password(&self) -> bool {
        self.is_password || self.inner.is_password()
    }

    pub fn set_is_password(&mut self, cx: &mut Cx, is_password: bool) {
        self.runtime_password = is_password;
        if self.is_password != is_password || self.inner.is_password() != is_password {
            let saved_sel = self.inner.selection();
            self.is_password = is_password;
            self.inner.set_is_password(cx, is_password);
            self.inner.set_selection(cx, saved_sel);
            self.draw_chrome.redraw(cx);
        }
    }

    #[allow(dead_code)]
    pub(crate) fn set_role_override(&mut self, role: Option<a11y_tree::Role>) {
        self.role_override = role;
    }

    #[cfg(feature = "forms")]
    pub(crate) fn set_popup_expanded_override(&mut self, expanded: Option<bool>) {
        self.popup_expanded_override = expanded;
    }

    #[cfg(feature = "forms")]
    pub(crate) fn is_mouse_selecting(&self) -> bool {
        self.mouse_selecting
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

    #[cfg(feature = "forms")]
    pub(crate) fn set_range_override(&mut self, range: Option<a11y_tree::RangeValue>) {
        self.range_override = range;
    }

    /// Hard-reset text, clearing selection and undo history (e.g. form Reset button).
    pub fn set_text_reset(&mut self, cx: &mut Cx, text: &str) {
        self.clear_mouse_drag_state();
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

    fn area_view_shift(area: Area, cx: &Cx) -> DVec2 {
        let Some(list_id) = area.draw_list_id() else {
            return DVec2::default();
        };
        let Some(list) = cx.draw_lists.checked_index(list_id) else {
            return DVec2::default();
        };
        if list.draw_list_has_clip {
            dvec2(
                list.draw_list_uniforms.view_shift.x as f64,
                list.draw_list_uniforms.view_shift.y as f64,
            )
        } else {
            DVec2::default()
        }
    }

    fn inner_content_x_bounds(&self, cx: &Cx) -> Option<(f64, f64)> {
        let area = self.inner.area();
        if !area.is_valid(cx) {
            return None;
        }
        let box_rect = area.clipped_rect(cx);
        if box_rect.size.x <= 0.0 {
            return None;
        }
        let pad_x = (MD.padding_x as f64) + 1.0;
        let left = box_rect.pos.x + pad_x;
        let right = (box_rect.pos.x + box_rect.size.x - pad_x).max(left + 1.0);
        Some((left, right))
    }

    /// Maps a window-space X coordinate to the displayed text's UTF-8 byte index,
    /// returning `(hit_disp_idx, display_len, cur_disp_anchor, cur_disp_cursor)`.
    /// - When `containing_char` is `false` (single-click caret & character drag), snaps to the
    ///   nearest grapheme boundary using midpoint rounding (`x < x0 + 0.5 * width`).
    /// - When `containing_char` is `true` (double-click word selection & word drag), returns the
    ///   start byte offset of the character box `[x0, x1)` containing `abs_x`, so clicking or
    ///   dragging over the right half of `'组'` or `'h'` selects that character/word rather than
    ///   jumping to the following character or trailing space.
    fn point_to_displayed_index(
        &mut self,
        cx: &mut Cx,
        abs_x: f64,
        containing_char: bool,
    ) -> Option<(usize, usize, usize, usize)> {
        self.inner.semantics(cx, &mut self.probe_node);
        let shift = Self::area_view_shift(self.inner.area(), cx);
        let (display_len, line0_x, disp_anchor, disp_cursor) = {
            let text_info = self.probe_node.text.as_ref()?;
            let da = (text_info.selection.0 as usize).min(text_info.content.len());
            let dc = (text_info.selection.1 as usize).min(text_info.content.len());
            if text_info.content.is_empty() {
                return Some((0, 0, da, dc));
            }
            let x = if let Some(line0) = text_info.lines.first() {
                line0.rect.x as f64 + shift.x
            } else {
                self.inner_content_x_bounds(cx)?.0
            };
            (text_info.content.len(), x, da, dc)
        };
        let scale = self.inner.draw_text.font_scale.max(0.0001) as f64;
        let laidout = {
            let content = &self.probe_node.text.as_ref()?.content;
            self.inner
                .draw_text
                .layout(cx, 0.0, 0.0, None, false, Align::default(), content)
        };
        let row = laidout.rows.first()?;
        let rel_x_in_lpxs = ((abs_x - line0_x) / scale) as f32;
        if !containing_char {
            let idx = row.text.start_in_parent() + row.x_in_lpxs_to_index(rel_x_in_lpxs);
            return Some((idx.min(display_len), display_len, disp_anchor, disp_cursor));
        }
        if row.text.is_empty() || rel_x_in_lpxs <= 0.0 {
            return Some((
                row.text.start_in_parent().min(display_len),
                display_len,
                disp_anchor,
                disp_cursor,
            ));
        }
        let mut i = 0;
        let mut last_char_start = 0usize;
        while i < row.glyphs.len() {
            let cluster_start = row.glyphs[i].cluster;
            if cluster_start >= row.text.len() {
                break;
            }
            let start_x = row.glyphs[i].origin_in_lpxs.x;
            let mut next = i + 1;
            while next < row.glyphs.len() && row.glyphs[next].cluster == cluster_start {
                next += 1;
            }
            let cluster_end = row
                .glyphs
                .get(next)
                .map_or(row.text.len(), |g| g.cluster.min(row.text.len()));
            let end_x = row
                .glyphs
                .get(next)
                .map_or(row.width_in_lpxs, |g| g.origin_in_lpxs.x);
            if cluster_end > cluster_start
                && row.text.is_char_boundary(cluster_start)
                && row.text.is_char_boundary(cluster_end)
            {
                let slice = &row.text[cluster_start..cluster_end];
                let char_starts: Vec<usize> = slice
                    .char_indices()
                    .map(|(off, _)| cluster_start + off)
                    .collect();
                if let Some(&last_s) = char_starts.last() {
                    last_char_start = last_s;
                }
                if rel_x_in_lpxs < end_x {
                    let count = char_starts.len().max(1);
                    let span = (end_x - start_x).max(0.0001);
                    let frac = ((rel_x_in_lpxs - start_x) / span).clamp(0.0, 0.9999);
                    let pick = ((frac * count as f32) as usize).min(count - 1);
                    let idx = row.text.start_in_parent() + char_starts[pick];
                    return Some((idx.min(display_len), display_len, disp_anchor, disp_cursor));
                }
            }
            i = next;
        }
        let idx = row.text.start_in_parent() + last_char_start;
        Some((idx.min(display_len), display_len, disp_anchor, disp_cursor))
    }

    fn displayed_range_to_selection(&mut self, cx: &mut Cx, disp_a: usize, disp_b: usize) {
        if self.is_password || self.inner.is_password() {
            let req = a11y_tree::ActionRequest {
                req: 0,
                node: a11y_tree::NodeId::NONE,
                action: a11y_tree::Actions::SET_TEXT_SELECTION,
                arg: a11y_tree::ActionArg::Range(disp_a as u32, disp_b as u32),
            };
            let _ = self.inner.handle_action(cx, &req, &mut Scope::empty());
        } else {
            self.inner.set_selection(
                cx,
                Selection {
                    anchor: Cursor {
                        index: disp_a,
                        prefer_next_row: false,
                    },
                    cursor: Cursor {
                        index: disp_b,
                        prefer_next_row: false,
                    },
                },
            );
        }
    }

    /// Resolves the exact UAX #29 word span `[w0, w1)` containing the character starting at
    /// `char_start`. Upstream `TextInput::select_word` returns an empty range whenever the caret
    /// sits on a word's leading boundary (affecting every single-character CJK ideograph and the
    /// first letter of every Latin word); probing `next_grapheme_boundary` via `move_cursor_right`
    /// recovers multi-grapheme words while falling back to `[char_start, grapheme_end)` for
    /// single-grapheme words (all Hanzi, single-letter words, spaces, and standalone emoji).
    fn word_bounds_for_char_start(&mut self, cx: &mut Cx, char_start: usize) -> (usize, usize) {
        self.inner.set_cursor(
            cx,
            Cursor {
                index: char_start,
                prefer_next_row: false,
            },
            false,
        );
        self.inner.select_word(cx);
        let first = self.inner.selection();
        if first.start().index != first.end().index {
            return (first.start().index, first.end().index);
        }
        self.inner.set_cursor(
            cx,
            Cursor {
                index: char_start,
                prefer_next_row: false,
            },
            false,
        );
        if !self.inner.move_cursor_right(cx, false) {
            return (char_start, char_start);
        }
        let grapheme_end = self.inner.selection().cursor.index;
        self.inner.select_word(cx);
        let second = self.inner.selection();
        if second.start().index <= char_start && second.end().index >= grapheme_end {
            (second.start().index, second.end().index)
        } else {
            (char_start, grapheme_end)
        }
    }

    fn apply_mouse_drag_at(
        &mut self,
        cx: &mut Cx,
        abs_x: f64,
        tap_count: u32,
    ) -> Option<(usize, usize)> {
        let is_pw = self.is_password || self.inner.is_password();
        let (raw_disp_idx, disp_len, disp_anchor, disp_cursor) =
            self.point_to_displayed_index(cx, abs_x, tap_count == 2 && !is_pw)?;
        if tap_count >= 3 || (tap_count == 2 && is_pw) {
            if self.last_raw_drag_cursor == Some(usize::MAX)
                && disp_anchor == 0
                && disp_cursor == disp_len
            {
                return Some((disp_len, disp_len));
            }
            self.last_raw_drag_cursor = Some(usize::MAX);
            self.displayed_range_to_selection(cx, 0, disp_len);
            self.inner.reset_blink_timer(cx);
            return Some((disp_len, disp_len));
        }
        if self.last_raw_drag_cursor == Some(raw_disp_idx) {
            return Some((raw_disp_idx, disp_len));
        }
        self.last_raw_drag_cursor = Some(raw_disp_idx);

        if tap_count == 2 && !is_pw {
            if let Some((raw_orig_start, raw_orig_end)) = self.word_drag_origin {
                let orig_start = raw_orig_start.min(disp_len);
                let orig_end = raw_orig_end.min(disp_len).max(orig_start);
                let (hit_w0, hit_w1) = self.word_bounds_for_char_start(cx, raw_disp_idx);
                let desired = if hit_w0 < orig_start {
                    Selection {
                        anchor: Cursor {
                            index: orig_end,
                            prefer_next_row: false,
                        },
                        cursor: Cursor {
                            index: hit_w0,
                            prefer_next_row: false,
                        },
                    }
                } else {
                    Selection {
                        anchor: Cursor {
                            index: orig_start,
                            prefer_next_row: false,
                        },
                        cursor: Cursor {
                            index: hit_w1.max(orig_end),
                            prefer_next_row: false,
                        },
                    }
                };
                self.inner.set_selection(cx, desired);
                self.inner.reset_blink_timer(cx);
                return Some((raw_disp_idx, disp_len));
            }
        }

        if raw_disp_idx != disp_cursor {
            self.displayed_range_to_selection(cx, disp_anchor, raw_disp_idx);
            self.inner.reset_blink_timer(cx);
        }
        Some((raw_disp_idx, disp_len))
    }

    fn clear_mouse_drag_state(&mut self) {
        self.mouse_selecting = false;
        self.last_raw_drag_cursor = None;
        self.word_drag_origin = None;
        self.auto_scroll_target = None;
        self.auto_scroll_accum_px = 0.0;
    }
}

impl Widget for KitTextInput {
    fn semantics(&self, cx: &Cx, node: &mut a11y_tree::Node) {
        self.inner.semantics(cx, node);
        if let Some(role) = self.role_override {
            node.role = role;
        }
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
        if let Some(expanded) = self.popup_expanded_override {
            node.states.insert(a11y_tree::States::HAS_POPUP);
            node.states.set(a11y_tree::States::EXPANDED, expanded);
            node.states.set(a11y_tree::States::COLLAPSED, !expanded);
        }
        if let Some(range) = self.range_override {
            node.range = Some(range);
            if self.enabled && !self.inner.is_read_only() {
                node.actions =
                    node.actions | a11y_tree::Actions::INCREMENT | a11y_tree::Actions::DECREMENT;
            }
        }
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
        if self.range_override.is_some()
            && !self.inner.is_read_only()
            && (action.action == a11y_tree::Actions::INCREMENT
                || action.action == a11y_tree::Actions::DECREMENT)
        {
            let delta: i64 = if action.action == a11y_tree::Actions::INCREMENT {
                1
            } else {
                -1
            };
            cx.widget_action(self.uid, KitTextInputStepAction(delta));
            return a11y_tree::ActionResult::Handled;
        }
        let result = self.inner.handle_action(cx, action, scope);
        if result == a11y_tree::ActionResult::Handled
            && (action.action == a11y_tree::Actions::SET_VALUE
                || action.action == a11y_tree::Actions::REPLACE_TEXT)
        {
            self.text = self.inner.text();
            self.draw_chrome.redraw(cx);
        }
        result
    }

    fn handle_event(&mut self, cx: &mut Cx, event: &Event, scope: &mut Scope) {
        if !self.visible {
            self.clear_mouse_drag_state();
            return;
        }
        if !self.enabled {
            self.clear_mouse_drag_state();
            if !self.inner.area().is_empty() && cx.has_key_focus(self.inner.area()) {
                cx.set_key_focus(Area::Empty);
            }
            return;
        }

        // Smooth continuous horizontal auto-scroll while a captured mouse drag
        // is held past the left or right inner edge of an overflowing input.
        if self.auto_scroll_next_frame.is_event(event).is_some() {
            if let Some(target_abs) = self.auto_scroll_target {
                if self.mouse_selecting && cx.fingers.is_area_captured(self.inner.area()) {
                    if let Some((inner_left, inner_right)) = self.inner_content_x_bounds(cx) {
                        let overshoot = if target_abs.x < inner_left {
                            target_abs.x - inner_left
                        } else if target_abs.x > inner_right {
                            target_abs.x - inner_right
                        } else {
                            0.0
                        };
                        if overshoot != 0.0 {
                            let vel = (overshoot.abs() * 0.32).clamp(2.5, 22.0);
                            self.auto_scroll_accum_px += vel.copysign(overshoot);
                            let edge_x = if overshoot < 0.0 {
                                inner_left
                            } else {
                                inner_right
                            };
                            let before_cursor = self.inner.selection().cursor.index;
                            self.last_raw_drag_cursor = None;
                            let hit = self.apply_mouse_drag_at(
                                cx,
                                edge_x + self.auto_scroll_accum_px,
                                self.mouse_tap_count.max(1),
                            );
                            let after_cursor = self.inner.selection().cursor.index;
                            if after_cursor != before_cursor {
                                self.auto_scroll_accum_px = 0.0;
                            }
                            let at_limit = match hit {
                                Some((raw_disp_idx, disp_len)) => {
                                    if overshoot < 0.0 {
                                        raw_disp_idx == 0
                                    } else {
                                        raw_disp_idx >= disp_len
                                    }
                                }
                                None => true,
                            };
                            if !at_limit {
                                self.auto_scroll_next_frame = cx.new_next_frame();
                            }
                        } else {
                            self.auto_scroll_target = None;
                            self.auto_scroll_accum_px = 0.0;
                        }
                    } else {
                        self.auto_scroll_target = None;
                        self.auto_scroll_accum_px = 0.0;
                    }
                } else {
                    self.auto_scroll_target = None;
                    self.auto_scroll_accum_px = 0.0;
                }
            }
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

        // Fast-path captured primary mouse drag-selection:
        // - Skips redundant redraws and blink-timer resets on sub-character pointer moves.
        // - Preserves symmetric double-click word anchors when dragging left or right.
        // - Drives smooth edge auto-scroll instead of teleporting blindly into offscreen text.
        if self.mouse_selecting {
            if let Event::MouseMove(mm) = event {
                let drag_hit = match event.hits(cx, self.inner.area()) {
                    Hit::FingerMove(fe) if fe.device.is_mouse() && fe.device.is_primary_hit() => {
                        Some((fe.abs, fe.tap_count.max(1)))
                    }
                    Hit::FingerUp(_) => {
                        self.clear_mouse_drag_state();
                        None
                    }
                    _ if cx.fingers.is_area_captured(self.inner.area()) => {
                        Some((mm.abs, self.mouse_tap_count.max(1)))
                    }
                    _ => {
                        self.clear_mouse_drag_state();
                        None
                    }
                };
                if let Some((abs, tap_count)) = drag_hit {
                    if let Some((inner_left, inner_right)) = self.inner_content_x_bounds(cx) {
                        if abs.x < inner_left || abs.x > inner_right {
                            let overshoot = if abs.x < inner_left {
                                abs.x - inner_left
                            } else {
                                abs.x - inner_right
                            };
                            let step = (overshoot.abs() * 0.35).clamp(2.0, 18.0);
                            let edge_x = if overshoot < 0.0 {
                                inner_left - step
                            } else {
                                inner_right + step
                            };
                            self.auto_scroll_target = Some(abs);
                            self.apply_mouse_drag_at(cx, edge_x, tap_count);
                            self.auto_scroll_next_frame = cx.new_next_frame();
                        } else {
                            self.auto_scroll_target = None;
                            self.auto_scroll_accum_px = 0.0;
                            self.apply_mouse_drag_at(cx, abs.x, tap_count);
                        }
                    }
                    return;
                }
            }
        }

        // Normalize primary MouseDown inside the input before delegating to `self.inner`:
        // 1. Upstream `TextInput` skips moving `anchor` when clicking inside or on the boundary
        //    of an existing selection (`touching_selection`), causing subsequent drags to keep
        //    the stale previous anchor instead of anchoring where the user pressed.
        // 2. Upstream `TextInput` ignores `Shift+Click` selection extension.
        // 3. Respect `cx.sweep_lock_area()` (open `KitSelect` popup or `KitDialog` scrim above us)
        //    and restore `prev_selection` if `self.inner` did not actually capture the press.
        let mut shift_extend_disp_anchor: Option<usize> = None;
        let mut mouse_down_info: Option<(DVec2, f64, bool, Selection)> = None;
        if let Event::MouseDown(md) = event {
            if md.button.is_primary()
                && md.handled.get().is_empty()
                && cx.sweep_lock_area().is_none()
                && self.inner.area().is_valid(cx)
                && self.inner.area().clipped_rect(cx).contains(md.abs)
            {
                let cur_sel = self.inner.selection();
                mouse_down_info = Some((md.abs, md.time, md.modifiers.shift, cur_sel));
                if md.modifiers.shift {
                    self.inner.semantics(cx, &mut self.probe_node);
                    shift_extend_disp_anchor = Some(
                        self.probe_node
                            .text
                            .as_ref()
                            .map_or(cur_sel.anchor.index, |t| {
                                (t.selection.0 as usize).min(t.content.len())
                            }),
                    );
                }
                if cur_sel.anchor != cur_sel.cursor {
                    self.inner.set_cursor(cx, cur_sel.cursor, false);
                }
            }
        }

        if matches!(event, Event::MouseUp(_) | Event::FingerCancel(_)) {
            self.clear_mouse_drag_state();
        }

        let may_mutate_text = !matches!(
            event,
            Event::MouseMove(_)
                | Event::MouseDown(_)
                | Event::MouseUp(_)
                | Event::Scroll(_)
                | Event::NextFrame(_)
                | Event::Timer(_)
                | Event::WindowGeomChange(_)
        );

        let was_composing = self.inner.is_composing();
        let was_focused = self.focused(cx);
        self.inner.handle_event(cx, event, scope);

        if let Some((down_abs, down_time, down_shift, prev_sel)) = mouse_down_info {
            if cx.fingers.is_area_captured(self.inner.area()) {
                let is_multi_tap = self.last_mouse_down_time.is_some_and(|prev_t| {
                    down_time >= prev_t
                        && (down_time - prev_t) < 0.5
                        && (down_abs - self.last_mouse_down_abs).length() < 5.0
                        && (down_time > prev_t || prev_t > 0.0)
                });
                self.mouse_tap_count = if down_shift {
                    1
                } else if is_multi_tap {
                    (self.mouse_tap_count % 3) + 1
                } else {
                    1
                };
                self.last_mouse_down_time = Some(down_time);
                self.last_mouse_down_abs = down_abs;

                self.mouse_selecting = true;
                self.auto_scroll_target = None;
                self.auto_scroll_accum_px = 0.0;
                let is_pw = self.is_password || self.inner.is_password();
                let is_word_tap =
                    shift_extend_disp_anchor.is_none() && self.mouse_tap_count == 2 && !is_pw;
                if let Some((disp_idx, disp_len, cur_da, cur_dc)) =
                    self.point_to_displayed_index(cx, down_abs.x, is_word_tap)
                {
                    self.last_raw_drag_cursor = Some(disp_idx);
                    if let Some(disp_anchor) = shift_extend_disp_anchor {
                        self.word_drag_origin = None;
                        self.displayed_range_to_selection(cx, disp_anchor, disp_idx);
                    } else if self.mouse_tap_count >= 3 || (self.mouse_tap_count == 2 && is_pw) {
                        self.last_raw_drag_cursor = Some(usize::MAX);
                        self.word_drag_origin = Some((0, disp_len));
                        self.displayed_range_to_selection(cx, 0, disp_len);
                    } else if self.mouse_tap_count == 2 {
                        let (w0, w1) = self.word_bounds_for_char_start(cx, disp_idx);
                        self.word_drag_origin = Some((w0, w1));
                        self.inner.set_selection(
                            cx,
                            Selection {
                                anchor: Cursor {
                                    index: w0,
                                    prefer_next_row: false,
                                },
                                cursor: Cursor {
                                    index: w1,
                                    prefer_next_row: false,
                                },
                            },
                        );
                    } else {
                        self.word_drag_origin = None;
                        if cur_da != disp_idx || cur_dc != disp_idx {
                            self.displayed_range_to_selection(cx, disp_idx, disp_idx);
                        }
                    }
                }
            } else if prev_sel.anchor != prev_sel.cursor {
                self.inner.set_selection(cx, prev_sel);
            }
        }

        let now_composing = self.inner.is_composing();
        if was_composing || now_composing {
            self.composing_redraw_id = Some(cx.redraw_id());
        }
        let text_changed = if may_mutate_text || was_composing || now_composing {
            let now_text = self.inner.text();
            let changed = now_text != self.text;
            if changed {
                self.text = now_text;
            }
            changed
        } else {
            false
        };
        if matches!(
            event,
            Event::KeyFocus(kf)
                if !self.inner.area().is_empty()
                    && (kf.prev == self.inner.area() || kf.focus == self.inner.area())
        ) || self.focused(cx) != was_focused
            || text_changed
            || now_composing != was_composing
        {
            self.draw_chrome.redraw(cx);
        }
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

        let sel = self.inner.selection();
        let show_caret = if sel.anchor.index == sel.cursor.index && !self.is_read_only() {
            1.0f32
        } else {
            0.0f32
        };
        self.inner
            .draw_cursor
            .draw_vars
            .set_uniform(cx.cx.cx, live_id!(show_caret), &[show_caret]);

        let chrome_layout = Layout {
            padding: Inset::default(),
            clip_x: false,
            clip_y: false,
            ..self.layout
        };
        self.draw_chrome.begin(cx, walk, chrome_layout);
        let _ = self.inner.draw_walk(cx, scope, Walk::fill());
        crate::navigation::register_text_editor_area(cx.cx.cx, self.inner.area());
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

    pub fn set_empty_text(&self, cx: &mut Cx, text: &str) {
        if let Some(mut inner) = self.borrow_mut() {
            inner.set_empty_text(cx, text);
        }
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

    pub fn is_password(&self) -> bool {
        self.borrow().is_some_and(|inner| inner.is_password())
    }

    pub fn set_is_password(&self, cx: &mut Cx, is_password: bool) {
        if let Some(mut inner) = self.borrow_mut() {
            inner.set_is_password(cx, is_password);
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
