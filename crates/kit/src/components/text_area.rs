//! Flat shadcn/ui Base Textarea adapter (`K-013`) over upstream multiline `TextInput`.
//!
//! Aligned with `shadcn/ui` `base-nova` Textarea (`min-h-16 rounded-lg border px-2.5 py-2 md:text-sm`)
//! and governed by `makepad_kit_model::decide_textarea_enter`:
//! 1. Active IME composition (or same-frame commit) intercepts `Enter`, `NumpadEnter`, and
//!    `Cmd/Ctrl+Enter` so candidate confirmation never inserts a stray newline or submits a form.
//! 2. Plain `Enter` / `Shift+Enter` inserts `\n` once and emits `Changed` without submitting.
//! 3. `Cmd+Enter` (Apple) / `Ctrl+Enter` (Windows/Linux; either on Web) emits a single submission
//!    intent (`submitted` / `returned`) when `submit_on_shortcut` is enabled, suppressing key-repeat.
//! 4. Multi-line CJK/Latin/ZWJ-Emoji pointer drag-selection hit-tests wrapped & hard-newline rows
//!    (including trailing empty lines) at glyph midpoints / word boxes with vertical edge auto-scroll.
//! 5. External `sync_external_text` / `set_text` applies minimal UTF-8 character diffs with zero echo
//!    actions, preserving selection and undo across programmatic normalization and theme reloads.
use crate::{
    components::text_input::{diff_and_map_selection, DrawKitInputChrome},
    makepad_widgets::{
        makepad_draw::text::selection::{Cursor, Selection},
        text_input::{ReplaceRangeError, TextInputAction, UndoGroup},
        *,
    },
};
pub use makepad_kit_model::{
    decide_textarea_enter, TextAreaEnterContext, TextAreaEnterDecision, TextAreaMetrics,
};

const MD: TextAreaMetrics = TextAreaMetrics::DEFAULT;

script_mod! {
    use mod.prelude.widgets_internal.*
    use mod.widgets.*
    let p = mod.kit.palette

    mod.kit.KitTextAreaInner = TextInputFlat{
        width: Fill
        height: Fill
        margin: 0
        flow: Right{ wrap: true }
        align: Align{ x: 0.0, y: 0.0 }
        is_multiline: true
        submit_on_enter: false
        wrap_empty_text: true
        padding: Inset{
            left: #(MD.padding_x_px as f64 + 1.0)
            right: #(MD.padding_x_px as f64 + 1.0)
            top: #(MD.padding_y_px as f64 + 1.0)
            bottom: #(MD.padding_y_px as f64 + 1.0)
        }
        scroll_bar_inset: Inset{
            left: 0.0
            right: 2.0
            top: 4.0
            bottom: 4.0
        }
        scroll_bar: mod.widgets.ScrollBar{
            bar_size: 6.0
            bar_side_margin: 2.0
            min_handle_size: 20.0
            drag_scrolling: true
        }
        selection_pad: 0.0
        empty_text: ""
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
                line_spacing: #(MD.line_spacing as f64)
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

    mod.kit.KitTextAreaBase = #(KitTextArea::register_widget(vm))
    mod.kit.KitTextArea = set_type_default() do mod.kit.KitTextAreaBase{
        width: Fill
        height: #(MD.default_height_px as f64)
        clip_x: false
        clip_y: false
        margin: 0
        padding: 0
        enabled: true
        invalid: false
        required: false
        is_read_only: false
        submit_on_shortcut: true
        min_rows: #(MD.min_rows as usize)
        inner: mod.kit.KitTextAreaInner{}
        draw_chrome +: {
            border_radius: #(MD.radius_px as f64)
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
}

#[derive(Script, Widget)]
pub struct KitTextArea {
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
    #[live(false)]
    pub is_read_only: bool,
    #[live(true)]
    pub submit_on_shortcut: bool,
    #[live(3)]
    pub min_rows: usize,
    #[live]
    pub empty_text: String,
    #[live]
    pub text: String,
    #[live]
    pub a11y_name: ArcStringMut,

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
    runtime_submit_on_shortcut: bool,
    #[rust]
    runtime_min_rows: u8,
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
    last_raw_drag_cursor: Option<(usize, bool)>,
    #[rust]
    word_drag_origin: Option<(usize, usize)>,
    #[rust]
    auto_scroll_target: Option<DVec2>,
    #[rust]
    auto_scroll_accum_y_px: f64,
    #[rust]
    last_drawn_line0_y: Option<f64>,
    #[rust]
    auto_scroll_next_frame: NextFrame,
}

impl ScriptHook for KitTextArea {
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
        let clamped_rows = self.min_rows.clamp(1, 32) as u8;
        if !self.seeded && !is_reload {
            self.runtime_visible = self.visible;
            self.runtime_enabled = self.enabled;
            self.runtime_invalid = self.invalid;
            self.runtime_required = self.required;
            self.runtime_read_only = self.is_read_only;
            self.runtime_submit_on_shortcut = self.submit_on_shortcut;
            self.runtime_min_rows = clamped_rows;
            self.min_rows = clamped_rows as usize;
        } else if is_reload {
            self.visible = self.runtime_visible;
            self.enabled = self.runtime_enabled;
            self.invalid = self.runtime_invalid;
            self.required = self.runtime_required;
            self.is_read_only = self.runtime_read_only;
            self.submit_on_shortcut = self.runtime_submit_on_shortcut;
            self.min_rows = self.runtime_min_rows as usize;
        } else {
            self.runtime_visible = self.visible;
            self.runtime_enabled = self.enabled;
            self.runtime_invalid = self.invalid;
            self.runtime_required = self.required;
            self.runtime_read_only = self.is_read_only;
            self.runtime_submit_on_shortcut = self.submit_on_shortcut;
            self.runtime_min_rows = clamped_rows;
            self.min_rows = clamped_rows as usize;
        }
        vm.with_cx_mut(|cx| {
            self.inner.set_is_multiline(cx, true);
            self.inner.set_submit_on_enter(false);
            self.inner.set_empty_text(cx, self.empty_text.clone());
            self.inner.set_is_read_only(cx, self.is_read_only);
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

fn is_primary_shortcut_modifier(mods: KeyModifiers) -> bool {
    #[cfg(target_arch = "wasm32")]
    {
        mods.logo != mods.control
    }
    #[cfg(all(not(target_arch = "wasm32"), target_vendor = "apple"))]
    {
        mods.logo && !mods.control
    }
    #[cfg(all(not(target_arch = "wasm32"), not(target_vendor = "apple")))]
    {
        mods.control && !mods.logo
    }
}

impl KitTextArea {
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

    pub fn submit_on_shortcut(&self) -> bool {
        self.submit_on_shortcut
    }

    pub fn set_submit_on_shortcut(&mut self, submit_on_shortcut: bool) {
        self.runtime_submit_on_shortcut = submit_on_shortcut;
        self.submit_on_shortcut = submit_on_shortcut;
    }

    pub fn min_rows(&self) -> u8 {
        self.min_rows.clamp(1, 32) as u8
    }

    pub fn set_min_rows(&mut self, cx: &mut Cx, min_rows: u8) {
        let clamped = min_rows.clamp(1, 32);
        self.runtime_min_rows = clamped;
        if self.min_rows != clamped as usize {
            self.min_rows = clamped as usize;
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

    #[allow(dead_code)]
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

    fn inner_content_rect(&self, cx: &Cx) -> Option<Rect> {
        let area = self.inner.area();
        if !area.is_valid(cx) {
            return None;
        }
        let box_rect = area.clipped_rect(cx);
        if box_rect.size.x <= 0.0 || box_rect.size.y <= 0.0 {
            return None;
        }
        let pad_x = (MD.padding_x_px as f64) + 1.0;
        let pad_y = (MD.padding_y_px as f64) + 1.0;
        let left = box_rect.pos.x + pad_x;
        let right = (box_rect.pos.x + box_rect.size.x - pad_x).max(left + 1.0);
        let top = box_rect.pos.y + pad_y;
        let bottom = (box_rect.pos.y + box_rect.size.y - pad_y).max(top + 1.0);
        Some(Rect {
            pos: dvec2(left, top),
            size: dvec2(right - left, bottom - top),
        })
    }

    /// Maps a window-space `(abs.x, abs.y)` point across wrapped and hard-newline rows to
    /// `(hit_cursor, text_len, cur_selection)` using exact shaped glyph midpoints (`!containing_char`)
    /// or containing character boxes (`containing_char` for double-click word drag).
    fn point_to_cursor(
        &mut self,
        cx: &mut Cx,
        abs: DVec2,
        containing_char: bool,
    ) -> Option<(Cursor, usize, Selection)> {
        let inner_rect = self.inner_content_rect(cx)?;
        self.inner.semantics(cx, &mut self.probe_node);
        let shift = Self::area_view_shift(self.inner.area(), cx);
        let cur_sel = self.inner.selection();
        let text_len = {
            let text_info = self.probe_node.text.as_ref()?;
            if text_info.content.is_empty() {
                return Some((
                    Cursor {
                        index: 0,
                        prefer_next_row: false,
                    },
                    0,
                    cur_sel,
                ));
            }
            text_info.content.len()
        };
        let scale = self.inner.draw_text.font_scale.max(0.0001) as f64;
        let wrap_w_lpxs = (inner_rect.size.x / scale).max(1.0) as f32;
        let laidout = {
            let content = &self.probe_node.text.as_ref()?.content;
            self.inner.draw_text.layout(
                cx,
                0.0,
                0.0,
                Some(wrap_w_lpxs),
                true,
                Align::default(),
                content,
            )
        };
        if laidout.rows.is_empty() {
            return Some((
                Cursor {
                    index: 0,
                    prefer_next_row: false,
                },
                text_len,
                cur_sel,
            ));
        }

        let (row_index, row_origin_x) = {
            let lines = &self.probe_node.text.as_ref()?.lines;
            if lines.len() == laidout.rows.len() && !lines.is_empty() {
                let mut picked = laidout.rows.len() - 1;
                for r in 0..laidout.rows.len() {
                    if r + 1 < laidout.rows.len() {
                        let bot_r = (lines[r].rect.y + lines[r].rect.h) as f64 + shift.y;
                        let top_next = lines[r + 1].rect.y as f64 + shift.y;
                        if abs.y < 0.5 * (bot_r + top_next) {
                            picked = r;
                            break;
                        }
                    }
                }
                (picked, lines[picked].rect.x as f64 + shift.x)
            } else {
                let rel_y = ((abs.y - inner_rect.pos.y) / scale) as f32;
                let mut picked = laidout.rows.len() - 1;
                for (r, row) in laidout.rows.iter().enumerate() {
                    if let Some(next_row) = laidout.rows.get(r + 1) {
                        let bot_r = row.origin_in_lpxs.y - row.descender_in_lpxs;
                        let top_next = next_row.origin_in_lpxs.y - next_row.ascender_in_lpxs;
                        if rel_y < 0.5 * (bot_r + top_next) {
                            picked = r;
                            break;
                        }
                    }
                }
                (picked, inner_rect.pos.x)
            }
        };

        let row = &laidout.rows[row_index];
        let prev_soft_wrapped = row_index > 0 && !laidout.rows[row_index - 1].newline;
        let rel_x_in_lpxs = ((abs.x - row_origin_x) / scale) as f32;

        if !containing_char {
            let local_idx = row.x_in_lpxs_to_index(rel_x_in_lpxs);
            let idx = (row.text.start_in_parent() + local_idx).min(text_len);
            let prefer_next_row = local_idx == 0 && prev_soft_wrapped;
            return Some((
                Cursor {
                    index: idx,
                    prefer_next_row,
                },
                text_len,
                cur_sel,
            ));
        }

        if row.text.is_empty() || rel_x_in_lpxs <= 0.0 {
            let idx = row.text.start_in_parent().min(text_len);
            return Some((
                Cursor {
                    index: idx,
                    prefer_next_row: prev_soft_wrapped,
                },
                text_len,
                cur_sel,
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
                    let local_idx = char_starts[pick];
                    let idx = (row.text.start_in_parent() + local_idx).min(text_len);
                    return Some((
                        Cursor {
                            index: idx,
                            prefer_next_row: local_idx == 0 && prev_soft_wrapped,
                        },
                        text_len,
                        cur_sel,
                    ));
                }
            }
            i = next;
        }
        let idx = (row.text.start_in_parent() + last_char_start).min(text_len);
        Some((
            Cursor {
                index: idx,
                prefer_next_row: last_char_start == 0 && prev_soft_wrapped,
            },
            text_len,
            cur_sel,
        ))
    }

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
        abs: DVec2,
        tap_count: u32,
    ) -> Option<(usize, usize)> {
        let (hit_cursor, text_len, cur_sel) = self.point_to_cursor(cx, abs, tap_count == 2)?;
        if tap_count >= 3 {
            if self.last_raw_drag_cursor == Some((usize::MAX, false))
                && cur_sel.anchor.index == 0
                && cur_sel.cursor.index == text_len
            {
                return Some((text_len, text_len));
            }
            self.last_raw_drag_cursor = Some((usize::MAX, false));
            self.inner.set_selection(
                cx,
                Selection {
                    anchor: Cursor {
                        index: 0,
                        prefer_next_row: false,
                    },
                    cursor: Cursor {
                        index: text_len,
                        prefer_next_row: false,
                    },
                },
            );
            self.inner.reset_blink_timer(cx);
            return Some((text_len, text_len));
        }
        let cursor_key = (hit_cursor.index, hit_cursor.prefer_next_row);
        if self.last_raw_drag_cursor == Some(cursor_key) {
            return Some((hit_cursor.index, text_len));
        }
        self.last_raw_drag_cursor = Some(cursor_key);

        if tap_count == 2 {
            if let Some((raw_orig_start, raw_orig_end)) = self.word_drag_origin {
                let orig_start = raw_orig_start.min(text_len);
                let orig_end = raw_orig_end.min(text_len).max(orig_start);
                let (hit_w0, hit_w1) = self.word_bounds_for_char_start(cx, hit_cursor.index);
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
                return Some((hit_cursor.index, text_len));
            }
        }

        if (hit_cursor.index, hit_cursor.prefer_next_row)
            != (cur_sel.cursor.index, cur_sel.cursor.prefer_next_row)
        {
            self.inner.set_selection(
                cx,
                Selection {
                    anchor: cur_sel.anchor,
                    cursor: hit_cursor,
                },
            );
            self.inner.reset_blink_timer(cx);
        }
        Some((hit_cursor.index, text_len))
    }

    fn clear_mouse_drag_state(&mut self) {
        self.mouse_selecting = false;
        self.last_raw_drag_cursor = None;
        self.word_drag_origin = None;
        self.auto_scroll_target = None;
        self.auto_scroll_accum_y_px = 0.0;
    }
}

impl Widget for KitTextArea {
    fn semantics(&self, cx: &Cx, node: &mut a11y_tree::Node) {
        self.inner.semantics(cx, node);
        node.role = a11y_tree::Role::TextArea;
        node.states.set(a11y_tree::States::MULTILINE, true);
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

        // Smooth vertical edge auto-scroll while a captured mouse drag is held
        // above `inner_top` or below `inner_bottom` of an overflowing textarea.
        if self.auto_scroll_next_frame.is_event(event).is_some() {
            if let Some(target_abs) = self.auto_scroll_target {
                if self.mouse_selecting && cx.fingers.is_area_captured(self.inner.area()) {
                    if let Some(inner_rect) = self.inner_content_rect(cx) {
                        let inner_top = inner_rect.pos.y;
                        let inner_bottom = inner_rect.pos.y + inner_rect.size.y;
                        let overshoot_y = if target_abs.y < inner_top {
                            target_abs.y - inner_top
                        } else if target_abs.y > inner_bottom {
                            target_abs.y - inner_bottom
                        } else {
                            0.0
                        };
                        if overshoot_y != 0.0 {
                            let vel = (overshoot_y.abs() * 0.35).clamp(4.0, 26.0);
                            self.auto_scroll_accum_y_px += vel.copysign(overshoot_y);
                            let edge_y = if overshoot_y < 0.0 {
                                inner_top
                            } else {
                                inner_bottom
                            };
                            let before_cursor = self.inner.selection().cursor;
                            self.last_raw_drag_cursor = None;
                            let hit = self.apply_mouse_drag_at(
                                cx,
                                dvec2(target_abs.x, edge_y + self.auto_scroll_accum_y_px),
                                self.mouse_tap_count.max(1),
                            );
                            let after_cursor = self.inner.selection().cursor;
                            if (after_cursor.index, after_cursor.prefer_next_row)
                                != (before_cursor.index, before_cursor.prefer_next_row)
                            {
                                self.auto_scroll_accum_y_px = 0.0;
                            }
                            let at_limit = match hit {
                                Some((raw_idx, text_len)) => {
                                    if overshoot_y < 0.0 {
                                        raw_idx == 0
                                    } else {
                                        raw_idx >= text_len
                                    }
                                }
                                None => true,
                            };
                            if !at_limit {
                                self.auto_scroll_next_frame = cx.new_next_frame();
                            }
                        } else {
                            self.auto_scroll_target = None;
                            self.auto_scroll_accum_y_px = 0.0;
                        }
                    } else {
                        self.auto_scroll_target = None;
                        self.auto_scroll_accum_y_px = 0.0;
                    }
                } else {
                    self.auto_scroll_target = None;
                    self.auto_scroll_accum_y_px = 0.0;
                }
            }
        }

        // Enforce pure `decide_textarea_enter` contract for IME, plain Enter, and Cmd/Ctrl+Enter.
        if self.focused(cx) {
            if let Event::KeyDown(ke) = event {
                if matches!(ke.key_code, KeyCode::ReturnKey | KeyCode::NumpadEnter) {
                    let composing = self.inner.is_composing()
                        || self.composing_redraw_id == Some(cx.redraw_id());
                    let decision = decide_textarea_enter(TextAreaEnterContext {
                        enabled: self.enabled,
                        read_only: self.is_read_only(),
                        composing,
                        submit_on_shortcut: self.submit_on_shortcut,
                        primary_modifier: is_primary_shortcut_modifier(ke.modifiers),
                        shift: ke.modifiers.shift,
                        alt: ke.modifiers.alt,
                        is_repeat: ke.is_repeat,
                    });
                    match decision {
                        TextAreaEnterDecision::CompleteComposition => {
                            if self.inner.is_composing() {
                                let sel = self.inner.selection();
                                self.inner.set_selection(cx, sel);
                                self.text = self.inner.text();
                            }
                            self.composing_redraw_id = None;
                            return;
                        }
                        TextAreaEnterDecision::Submit => {
                            cx.widget_action(
                                self.inner.widget_uid(),
                                TextInputAction::Returned(self.inner.text(), ke.modifiers),
                            );
                            return;
                        }
                        TextAreaEnterDecision::SuppressRepeat | TextAreaEnterDecision::Ignore => {
                            return;
                        }
                        TextAreaEnterDecision::InsertNewline => {}
                    }
                }
            }
        }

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
                    if let Some(inner_rect) = self.inner_content_rect(cx) {
                        let inner_top = inner_rect.pos.y;
                        let inner_bottom = inner_rect.pos.y + inner_rect.size.y;
                        if abs.y < inner_top || abs.y > inner_bottom {
                            let overshoot_y = if abs.y < inner_top {
                                abs.y - inner_top
                            } else {
                                abs.y - inner_bottom
                            };
                            let step = (overshoot_y.abs() * 0.4).clamp(4.0, 22.0);
                            let edge_y = if overshoot_y < 0.0 {
                                inner_top - step
                            } else {
                                inner_bottom + step
                            };
                            self.auto_scroll_target = Some(abs);
                            self.apply_mouse_drag_at(cx, dvec2(abs.x, edge_y), tap_count);
                            self.auto_scroll_next_frame = cx.new_next_frame();
                        } else {
                            self.auto_scroll_target = None;
                            self.auto_scroll_accum_y_px = 0.0;
                            self.apply_mouse_drag_at(cx, abs, tap_count);
                        }
                    }
                    return;
                }
            }
        }

        let mut shift_extend_anchor: Option<Cursor> = None;
        let mut mouse_down_info: Option<(DVec2, f64, bool, Selection)> = None;
        if let Event::MouseDown(md) = event {
            if md.button.is_primary()
                && md.handled.get().is_empty()
                && cx.sweep_lock_area().is_none()
                && self.inner.area().is_valid(cx)
            {
                let box_rect = self.inner.area().clipped_rect(cx);
                // Leave the right 10px scrollbar gutter untouched so dragging the scrollbar thumb
                // preserves any existing selection without setting `needs_scroll_to_cursor`.
                let in_text_well = box_rect.contains(md.abs)
                    && md.abs.x <= (box_rect.pos.x + box_rect.size.x - 10.0).max(box_rect.pos.x);
                if in_text_well {
                    let cur_sel = self.inner.selection();
                    mouse_down_info = Some((md.abs, md.time, md.modifiers.shift, cur_sel));
                    if md.modifiers.shift {
                        shift_extend_anchor = Some(cur_sel.anchor);
                    }
                    if cur_sel.anchor != cur_sel.cursor {
                        self.inner.set_cursor(cx, cur_sel.cursor, false);
                    }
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
                self.auto_scroll_accum_y_px = 0.0;
                let is_word_tap = shift_extend_anchor.is_none() && self.mouse_tap_count == 2;
                if let Some((hit_cursor, text_len, cur_sel)) =
                    self.point_to_cursor(cx, down_abs, is_word_tap)
                {
                    self.last_raw_drag_cursor =
                        Some((hit_cursor.index, hit_cursor.prefer_next_row));
                    if let Some(anchor) = shift_extend_anchor {
                        self.word_drag_origin = None;
                        self.inner.set_selection(
                            cx,
                            Selection {
                                anchor,
                                cursor: hit_cursor,
                            },
                        );
                    } else if self.mouse_tap_count >= 3 {
                        self.last_raw_drag_cursor = Some((usize::MAX, false));
                        self.word_drag_origin = Some((0, text_len));
                        self.inner.set_selection(
                            cx,
                            Selection {
                                anchor: Cursor {
                                    index: 0,
                                    prefer_next_row: false,
                                },
                                cursor: Cursor {
                                    index: text_len,
                                    prefer_next_row: false,
                                },
                            },
                        );
                    } else if self.mouse_tap_count == 2 {
                        let (w0, w1) = self.word_bounds_for_char_start(cx, hit_cursor.index);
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
                        if (cur_sel.anchor.index, cur_sel.anchor.prefer_next_row)
                            != (hit_cursor.index, hit_cursor.prefer_next_row)
                            || (cur_sel.cursor.index, cur_sel.cursor.prefer_next_row)
                                != (hit_cursor.index, hit_cursor.prefer_next_row)
                        {
                            self.inner.set_selection(
                                cx,
                                Selection {
                                    anchor: hit_cursor,
                                    cursor: hit_cursor,
                                },
                            );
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
                self.inner.set_is_password(cx.cx.cx, false);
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

        let min_h = MD.height_for_rows(self.min_rows()) as f64;
        let effective_height = match walk.height {
            Size::Fit { .. } => Size::Fixed(min_h.max(MD.default_height_px as f64)),
            Size::Fixed(h) => {
                if (h - MD.default_height_px as f64).abs() < 0.01 && self.min_rows() != MD.min_rows
                {
                    Size::Fixed(min_h)
                } else {
                    Size::Fixed(h.max(MD.min_height_px as f64))
                }
            }
            other => other,
        };
        let effective_walk = Walk {
            height: effective_height,
            ..walk
        };

        let chrome_layout = Layout {
            padding: Inset::default(),
            clip_x: false,
            clip_y: false,
            ..self.layout
        };
        self.draw_chrome.begin(cx, effective_walk, chrome_layout);
        let _ = self.inner.draw_walk(cx, scope, Walk::fill());
        crate::navigation::register_text_editor_area(cx.cx.cx, self.inner.area());
        self.draw_chrome.end(cx);

        self.inner.semantics(cx.cx.cx, &mut self.probe_node);
        let now_line0_y = self
            .probe_node
            .text
            .as_ref()
            .and_then(|t| t.lines.first())
            .map(|l| l.rect.y as f64);
        if now_line0_y != self.last_drawn_line0_y {
            self.last_drawn_line0_y = now_line0_y;
            self.auto_scroll_accum_y_px = 0.0;
        }
        DrawStep::done()
    }

    fn text(&self) -> String {
        self.inner.text()
    }

    fn set_text(&mut self, cx: &mut Cx, v: &str) {
        match self.sync_external_text(cx, v) {
            Ok(()) => {}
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

impl KitTextAreaRef {
    pub fn changed(&self, actions: &Actions) -> Option<String> {
        let uid = self.borrow()?.inner_uid();
        for action in actions.filter_widget_actions_cast::<TextInputAction>(uid) {
            if let TextInputAction::Changed(text) = action {
                return Some(text);
            }
        }
        None
    }

    /// Returns `Some((text, modifiers))` when explicit shortcut submission (`Cmd/Ctrl+Enter`) fires.
    pub fn submitted(&self, actions: &Actions) -> Option<(String, KeyModifiers)> {
        self.returned(actions)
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

    pub fn submit_on_shortcut(&self) -> bool {
        self.borrow()
            .is_some_and(|inner| inner.submit_on_shortcut())
    }

    pub fn set_submit_on_shortcut(&self, submit_on_shortcut: bool) {
        if let Some(mut inner) = self.borrow_mut() {
            inner.set_submit_on_shortcut(submit_on_shortcut);
        }
    }

    pub fn min_rows(&self) -> u8 {
        self.borrow()
            .map(|inner| inner.min_rows())
            .unwrap_or(MD.min_rows)
    }

    pub fn set_min_rows(&self, cx: &mut Cx, min_rows: u8) {
        if let Some(mut inner) = self.borrow_mut() {
            inner.set_min_rows(cx, min_rows);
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
