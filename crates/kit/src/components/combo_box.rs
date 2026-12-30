//! Editable single-selection combobox (`K-019 KitComboBox`, `features = ["forms"]`)
//! aligned with `shadcn/ui` Base (`base-nova`) Combobox and hosted by resident `KitHost`
//! without requiring the `overlays` feature.
//!
//! Strictly separates:
//! - `selected_id` (confirmed business value),
//! - `highlighted_id` (transient keyboard/pointer highlight by stable ID),
//! - `query_text` (live editable input draft, IME-safe), and
//! - `(instance_epoch, query_seq, query_text)` async tickets so out-of-order responses,
//!   stale errors, post-clear/post-close stragglers, duplicate-ID datasets, and mid-click
//!   row swaps never corrupt selection or reopen dismissed popups.
use crate::{
    components::{
        host::{ComboBoxMenuRequest, KitHost},
        text_input::{DrawKitInputChrome, KitTextInput, KitTextInputRef, KitTextInputWidgetRefExt},
    },
    makepad_widgets::{text_input::ReplaceRangeError, *},
    navigation,
};
pub use makepad_kit_model::{
    validate_unique_combo_options, ComboBoxAsyncReject, ComboBoxCommitOutcome,
    ComboBoxDatasetError, ComboBoxEscapeDecision, ComboBoxLoadState, ComboBoxMetrics,
    ComboBoxQueryTicket, ComboBoxReleaseOutcome, ComboBoxState, ComboBoxVirtualWindow,
    SelectOption,
};
use std::{cell::Cell, rc::Rc};

const MD: ComboBoxMetrics = ComboBoxMetrics::DEFAULT;

#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub enum KitComboBoxAction {
    #[default]
    None,
    /// Immediate keystroke / IME preedit draft notification.
    DraftChanged(String),
    /// Emitted once after non-composing query edits, initial async open, or retry.
    Queried(ComboBoxQueryTicket),
    /// Emitted once when the user commits a new stable option ID (or `""` when cleared).
    Changed(String),
    /// Emitted when cleared by user via the clear button (bumps `instance_epoch`).
    Cleared {
        instance_epoch: u64,
    },
    /// Emitted when the user activates `"Retry"` inside an async error popup.
    RetryRequested(ComboBoxQueryTicket),
    /// Emitted if a dataset with empty or duplicate option IDs was rejected.
    DatasetRejected(ComboBoxDatasetError),
    Opened,
    Dismissed,
}

script_mod! {
    use mod.prelude.widgets_internal.*
    use mod.widgets.*
    let p = mod.kit.palette

    mod.kit.KitComboBoxBase = #(KitComboBox::register_widget(vm))
    mod.kit.KitComboBox = set_type_default() do mod.kit.KitComboBoxBase{
        width: 240
        height: #(MD.height_px as f64)
        flow: Right
        align: Align{ x: 0.0 y: 0.5 }
        padding: Inset{
            left: 0.0
            right: #(MD.padding_right_px as f64)
            top: 0.0
            bottom: 0.0
        }
        spacing: 2.0
        clip_x: false
        clip_y: false
        enabled: true
        invalid: false
        controlled: false
        clearable: true
        async_mode: false
        retain_stale_on_load: false
        options: []
        option_ids: []
        disabled_ids: []
        selected_id: ""
        placeholder: "Select an option..."
        empty_text: "No results found."
        loading_text: "Loading..."
        retry_text: "Retry"

        input: mod.kit.KitTextInput{
            width: Fill
            height: Fill
            inner +: {
                padding: Inset{
                    left: #(MD.padding_left_px as f64 + 1.0)
                    right: 4.0
                    top: 0.0
                    bottom: 0.0
                }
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

        clear_btn: mod.kit.KitIconButtonGhost{
            visible: false
            grab_key_focus: false
            width: #(MD.addon_button_side_px as f64)
            height: #(MD.addon_button_side_px as f64)
            a11y_name: "Clear selection"
            icon_walk: Walk{
                width: #(MD.addon_icon_px as f64 - 1.0)
                height: #(MD.addon_icon_px as f64 - 1.0)
            }
            draw_bg +: {
                border_radius: #(MD.addon_button_radius_px as f64)
            }
            draw_icon +: {
                svg: mod.kit.icons.close
                color: p.muted
                color_hover: p.foreground
                color_down: p.foreground
                color_focus: p.foreground
            }
        }

        toggle_btn: mod.kit.KitIconButtonGhost{
            grab_key_focus: false
            width: #(MD.addon_button_side_px as f64)
            height: #(MD.addon_button_side_px as f64)
            a11y_name: "Toggle options"
            icon_walk: Walk{
                width: #(MD.addon_icon_px as f64)
                height: #(MD.addon_icon_px as f64)
            }
            draw_bg +: {
                border_radius: #(MD.addon_button_radius_px as f64)
            }
            draw_icon +: {
                svg: mod.kit.icons.chevron_down
                color: p.muted
                color_hover: p.foreground
                color_down: p.foreground
                color_focus: p.foreground
            }
        }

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

#[derive(Script, WidgetRef, WidgetSet, WidgetRegister)]
pub struct KitComboBox {
    #[uid]
    uid: WidgetUid,
    #[source]
    source: ScriptObjectRef,
    #[walk]
    walk: Walk,
    #[layout]
    layout: Layout,
    #[live]
    draw_chrome: DrawKitInputChrome,

    #[live(true)]
    pub visible: bool,
    #[live(true)]
    pub enabled: bool,
    #[live(false)]
    pub invalid: bool,
    #[live(false)]
    pub controlled: bool,
    #[live(true)]
    pub clearable: bool,
    #[live(false)]
    pub async_mode: bool,
    #[live(false)]
    pub retain_stale_on_load: bool,
    #[live]
    pub options: Vec<String>,
    #[live]
    pub option_ids: Vec<String>,
    #[live]
    pub disabled_ids: Vec<String>,
    #[live]
    pub selected_id: String,
    #[live]
    pub placeholder: String,
    #[live]
    pub empty_text: String,
    #[live]
    pub loading_text: String,
    #[live]
    pub retry_text: String,
    #[live]
    pub a11y_name: ArcStringMut,

    #[live]
    pub input: WidgetRef,
    #[live]
    pub clear_btn: WidgetRef,
    #[live]
    pub toggle_btn: WidgetRef,

    #[rust]
    seeded: bool,
    #[rust]
    runtime_visible: bool,
    #[rust]
    runtime_enabled: bool,
    #[rust]
    runtime_invalid: bool,
    #[rust]
    runtime_controlled: bool,
    #[rust]
    runtime_clearable: bool,
    #[rust]
    runtime_async_mode: bool,
    #[rust]
    runtime_retain_stale: bool,
    #[rust]
    state: ComboBoxState,
    #[rust]
    scroll_y: f64,
    #[rust]
    alive_token: Option<Rc<Cell<bool>>>,
}

impl Drop for KitComboBox {
    fn drop(&mut self) {
        if let Some(tok) = &self.alive_token {
            tok.set(false);
        }
        self.state.invalidate_on_unmount();
    }
}

impl WidgetNode for KitComboBox {
    fn widget_uid(&self) -> WidgetUid {
        self.uid
    }

    fn walk(&mut self, _cx: &mut Cx) -> Walk {
        self.walk
    }

    fn area(&self) -> Area {
        self.draw_chrome.area()
    }

    fn visible(&self) -> bool {
        self.visible
    }

    fn set_visible(&mut self, cx: &mut Cx, visible: bool) {
        self.runtime_visible = visible;
        if let Some(tok) = &self.alive_token {
            tok.set(visible);
        }
        if !visible {
            self.state.invalidate_on_unmount();
            KitHost::close_combo_menu(cx, Some(self.uid), false);
        } else {
            self.state.remount();
        }
        if self.visible != visible {
            self.visible = visible;
            self.redraw(cx);
        }
    }

    fn redraw(&mut self, cx: &mut Cx) {
        self.draw_chrome.redraw(cx);
        self.input.redraw(cx);
        self.clear_btn.redraw(cx);
        self.toggle_btn.redraw(cx);
    }

    fn children(&self, visit: &mut dyn FnMut(LiveId, WidgetRef)) {
        for (id, child) in self.named_slots() {
            visit(id, child.clone());
        }
    }

    fn find_widgets_from_point(&self, cx: &Cx, point: DVec2, found: &mut dyn FnMut(&WidgetRef)) {
        for (_, child) in self.named_slots() {
            child.find_widgets_from_point(cx, point, found);
        }
    }
}

impl ScriptHook for KitComboBox {
    fn on_after_new(&mut self, _vm: &mut ScriptVm) {
        self.alive_token = Some(Rc::new(Cell::new(true)));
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
            self.seeded = true;
            self.runtime_visible = self.visible;
            self.runtime_enabled = self.enabled;
            self.runtime_invalid = self.invalid;
            self.runtime_controlled = self.controlled;
            self.runtime_clearable = self.clearable;
            self.runtime_async_mode = self.async_mode;
            self.runtime_retain_stale = self.retain_stale_on_load;
            self.state
                .set_async_mode(self.async_mode, self.retain_stale_on_load);
            let initial_opts = self.dsl_options();
            if !initial_opts.is_empty() {
                let _ = self.state.set_options(initial_opts);
            }
            if !self.selected_id.is_empty() {
                let _ = self.state.restore_selected_id(&self.selected_id, None);
            }
        } else if is_reload {
            self.visible = self.runtime_visible;
            self.enabled = self.runtime_enabled;
            self.invalid = self.runtime_invalid;
            self.controlled = self.runtime_controlled;
            self.clearable = self.runtime_clearable;
            self.async_mode = self.runtime_async_mode;
            self.retain_stale_on_load = self.runtime_retain_stale;
            self.selected_id = self.state.selected_id().unwrap_or("").to_owned();
        } else {
            self.runtime_visible = self.visible;
            self.runtime_enabled = self.enabled;
            self.runtime_invalid = self.invalid;
            self.runtime_controlled = self.controlled;
            self.runtime_clearable = self.clearable;
            self.runtime_async_mode = self.async_mode;
            self.runtime_retain_stale = self.retain_stale_on_load;
            self.state
                .set_async_mode(self.async_mode, self.retain_stale_on_load);
        }
        if let Some(tok) = &self.alive_token {
            tok.set(self.visible);
        }
        vm.with_cx_mut(|cx| {
            self.sync_slots(cx, !is_reload);
            if !self.enabled && self.is_open(cx) {
                self.close(cx);
            }
            if self.state.is_open() {
                self.push_popup_to_host(cx);
            }
        });
    }
}

impl KitComboBox {
    fn named_slots(&self) -> [(LiveId, &WidgetRef); 3] {
        [
            (live_id!(input), &self.input),
            (live_id!(clear_btn), &self.clear_btn),
            (live_id!(toggle_btn), &self.toggle_btn),
        ]
    }

    fn dsl_options(&self) -> Vec<SelectOption> {
        let len = self.options.len().max(self.option_ids.len());
        let mut out = Vec::with_capacity(len);
        for idx in 0..len {
            let id = self
                .option_ids
                .get(idx)
                .filter(|s| !s.is_empty())
                .cloned()
                .unwrap_or_else(|| format!("opt-{idx}"));
            let label = self.options.get(idx).cloned().unwrap_or_else(|| id.clone());
            let enabled = !self.disabled_ids.iter().any(|d| d == &id);
            out.push(SelectOption { id, label, enabled });
        }
        out
    }

    fn sync_input_text_echo_free(&self, cx: &mut Cx, target_text: &str) {
        match self.input().sync_external_text(cx, target_text) {
            Ok(()) => {}
            Err(ReplaceRangeError::Composing | ReplaceRangeError::Rejected) => {}
            Err(_) => self.input().set_text_reset(cx, target_text),
        }
    }

    fn sync_slots(&self, cx: &mut Cx, sync_text: bool) {
        let open = self.state.is_open();
        if let Some(mut inp) = self.input.borrow_mut::<KitTextInput>() {
            inp.set_role_override(Some(a11y_tree::Role::ComboBox));
            inp.set_popup_expanded_override(Some(open));
            inp.empty_text = self.placeholder.clone();
            inp.inner.set_empty_text(cx, self.placeholder.clone());
            let explicit = self.a11y_name.as_ref();
            if !explicit.is_empty() {
                inp.a11y_name.set(explicit);
            } else if !self.placeholder.is_empty() {
                inp.a11y_name.set(&self.placeholder);
            }
            inp.set_invalid(cx, self.invalid);
            inp.set_enabled(cx, self.enabled);
        }
        if sync_text {
            self.sync_input_text_echo_free(cx, self.state.query_text());
        }
        self.sync_addon_buttons(cx);
    }

    fn sync_addon_buttons(&self, cx: &mut Cx) {
        let show_clear = self.clearable
            && self.enabled
            && (!self.state.query_text().is_empty() || self.state.selected_id().is_some());
        let clear_changed = self.clear_btn.visible() != show_clear;
        self.clear_btn.set_visible(cx, show_clear);
        self.clear_btn.set_disabled(cx, !show_clear);
        self.toggle_btn.set_disabled(cx, !self.enabled);
        if clear_changed {
            self.draw_chrome.redraw(cx);
        }
    }

    fn build_host_request(&self, cx: &Cx) -> ComboBoxMenuRequest {
        let alive = self.alive_token.as_ref().map(Rc::downgrade);
        let anchor_area = self.draw_chrome.area();
        let anchor_rect =
            KitHost::resolved_area_rect(cx, anchor_area).unwrap_or_else(|| anchor_area.rect(cx));
        ComboBoxMenuRequest {
            owner_uid: self.uid,
            owner_alive: alive,
            anchor_area,
            anchor_rect,
            options: self.state.visible_options().to_vec(),
            selected_id: self.state.selected_id().map(str::to_owned),
            highlighted_id: self.state.highlighted_id().map(str::to_owned),
            load_state: self.state.load_state().clone(),
            empty_text: if self.empty_text.is_empty() {
                "No results found.".to_owned()
            } else {
                self.empty_text.clone()
            },
            loading_text: if self.loading_text.is_empty() {
                "Loading...".to_owned()
            } else {
                self.loading_text.clone()
            },
            retry_text: if self.retry_text.is_empty() {
                "Retry".to_owned()
            } else {
                self.retry_text.clone()
            },
            scroll_y: self.scroll_y,
        }
    }

    fn push_popup_to_host(&self, cx: &mut Cx) {
        if !self.state.is_open() || !self.visible || !self.enabled {
            return;
        }
        let req = self.build_host_request(cx);
        KitHost::open_or_update_combo_menu(cx, req);
    }

    pub fn input(&self) -> KitTextInputRef {
        self.input.as_kit_text_input()
    }

    pub(crate) fn toggle_button_area(&self) -> Area {
        self.toggle_btn.area()
    }

    pub(crate) fn clear_button_area(&self) -> Area {
        self.clear_btn.area()
    }

    pub(crate) fn is_dragging_text(&self) -> bool {
        self.input
            .borrow::<KitTextInput>()
            .is_some_and(|i| i.is_mouse_selecting())
    }

    pub fn enabled(&self) -> bool {
        self.enabled
    }

    pub fn set_enabled(&mut self, cx: &mut Cx, enabled: bool) {
        self.runtime_enabled = enabled;
        if self.enabled != enabled {
            self.enabled = enabled;
            if !enabled && self.is_open(cx) {
                self.close(cx);
            }
            self.sync_slots(cx, false);
            self.redraw(cx);
        }
    }

    pub fn invalid(&self) -> bool {
        self.invalid
    }

    pub fn set_invalid(&mut self, cx: &mut Cx, invalid: bool) {
        self.runtime_invalid = invalid;
        if self.invalid != invalid {
            self.invalid = invalid;
            self.sync_slots(cx, false);
            self.redraw(cx);
        }
    }

    pub fn controlled(&self) -> bool {
        self.controlled
    }

    pub fn set_controlled(&mut self, controlled: bool) {
        self.runtime_controlled = controlled;
        self.controlled = controlled;
    }

    pub fn async_mode(&self) -> bool {
        self.state.is_async_mode()
    }

    pub fn set_async_mode(&mut self, cx: &mut Cx, async_mode: bool, retain_stale_on_load: bool) {
        self.runtime_async_mode = async_mode;
        self.runtime_retain_stale = retain_stale_on_load;
        self.async_mode = async_mode;
        self.retain_stale_on_load = retain_stale_on_load;
        self.state.set_async_mode(async_mode, retain_stale_on_load);
        if self.state.is_open() {
            self.push_popup_to_host(cx);
        }
    }

    pub fn is_open(&self, cx: &Cx) -> bool {
        self.state.is_open() && KitHost::is_combo_menu_open(cx, self.uid)
    }

    pub fn is_composing(&self) -> bool {
        self.input().is_composing()
    }

    pub fn focused(&self, cx: &Cx) -> bool {
        self.input().focused(cx)
    }

    pub fn focus(&mut self, cx: &mut Cx) {
        if self.enabled {
            self.input().focus(cx);
            self.draw_chrome.redraw(cx);
        }
    }

    pub fn selected_id(&self) -> Option<&str> {
        self.state.selected_id()
    }

    pub fn selected_label(&self) -> &str {
        self.state.selected_label()
    }

    pub fn highlighted_id(&self) -> Option<&str> {
        self.state.highlighted_id()
    }

    pub fn query_text(&self) -> &str {
        self.state.query_text()
    }

    pub fn instance_epoch(&self) -> u64 {
        self.state.instance_epoch()
    }

    pub fn load_state(&self) -> &ComboBoxLoadState {
        self.state.load_state()
    }

    pub fn visible_options(&self) -> &[SelectOption] {
        self.state.visible_options()
    }

    /// Echo-free option replacement; rejects empty or duplicate option IDs without corrupting state.
    pub fn set_options(
        &mut self,
        cx: &mut Cx,
        options: Vec<SelectOption>,
    ) -> Result<(), ComboBoxDatasetError> {
        match self.state.set_options(options) {
            Ok(()) => {
                self.sync_slots(cx, true);
                if self.state.is_open() {
                    self.push_popup_to_host(cx);
                }
                self.redraw(cx);
                Ok(())
            }
            Err(err) => {
                cx.widget_action(self.uid, KitComboBoxAction::DatasetRejected(err.clone()));
                Err(err)
            }
        }
    }

    /// Echo-free programmatic selection of an enabled option by stable ID.
    pub fn set_selected_id(&mut self, cx: &mut Cx, id: &str) -> bool {
        if !self.state.set_selected_id(id) {
            return false;
        }
        self.selected_id = self.state.selected_id().unwrap_or("").to_owned();
        self.sync_slots(cx, true);
        if self.state.is_open() {
            self.push_popup_to_host(cx);
        }
        self.redraw(cx);
        true
    }

    /// Echo-free rollback permitting grandfathered disabled IDs (or out-of-page IDs with `fallback_label`).
    pub fn restore_selected_id(
        &mut self,
        cx: &mut Cx,
        id: &str,
        fallback_label: Option<&str>,
    ) -> bool {
        if !self.state.restore_selected_id(id, fallback_label) {
            return false;
        }
        self.selected_id = self.state.selected_id().unwrap_or("").to_owned();
        self.sync_slots(cx, true);
        if self.state.is_open() {
            self.push_popup_to_host(cx);
        }
        self.redraw(cx);
        true
    }

    /// Echo-free async result application guarded by `(instance_epoch, query_seq)` and unique ID validation.
    /// Never reopens a closed popup.
    pub fn apply_async_results(
        &mut self,
        cx: &mut Cx,
        ticket: &ComboBoxQueryTicket,
        options: Vec<SelectOption>,
    ) -> Result<(), ComboBoxAsyncReject> {
        match self.state.apply_async_results(ticket, options) {
            Ok(()) => {
                self.scroll_y = 0.0;
                self.sync_addon_buttons(cx);
                if self.state.is_open() {
                    self.push_popup_to_host(cx);
                }
                self.redraw(cx);
                Ok(())
            }
            Err(ComboBoxAsyncReject::InvalidDataset(err)) => {
                cx.widget_action(self.uid, KitComboBoxAction::DatasetRejected(err.clone()));
                Err(ComboBoxAsyncReject::InvalidDataset(err))
            }
            Err(reject) => Err(reject),
        }
    }

    /// Echo-free async error application guarded by `(instance_epoch, query_seq)`.
    pub fn apply_async_error(
        &mut self,
        cx: &mut Cx,
        ticket: &ComboBoxQueryTicket,
        message: &str,
        retryable: bool,
    ) -> Result<(), ComboBoxAsyncReject> {
        self.state.apply_async_error(ticket, message, retryable)?;
        if self.state.is_open() {
            self.push_popup_to_host(cx);
        }
        self.redraw(cx);
        Ok(())
    }

    pub fn open(&mut self, cx: &mut Cx) -> Option<ComboBoxQueryTicket> {
        if !self.enabled || !self.visible {
            return None;
        }
        let was_open = self.state.is_open();
        let ticket = self.state.open_popup();
        self.scroll_y = 0.0;
        self.sync_slots(cx, false);
        self.push_popup_to_host(cx);
        if !was_open {
            cx.widget_action(self.uid, KitComboBoxAction::Opened);
        }
        if let Some(ref t) = ticket {
            cx.widget_action(self.uid, KitComboBoxAction::Queried(t.clone()));
        }
        self.redraw(cx);
        ticket
    }

    pub fn close(&mut self, cx: &mut Cx) {
        let was_open = self.state.is_open();
        self.state.close_popup();
        self.scroll_y = 0.0;
        KitHost::close_combo_menu(cx, Some(self.uid), false);
        self.sync_slots(cx, true);
        if was_open {
            cx.widget_action(self.uid, KitComboBoxAction::Dismissed);
        }
        self.redraw(cx);
    }

    pub fn clear_by_user(&mut self, cx: &mut Cx) -> Option<u64> {
        if !self.enabled {
            return None;
        }
        let epoch = self.state.clear_by_user(self.controlled)?;
        self.scroll_y = 0.0;
        KitHost::close_combo_menu(cx, Some(self.uid), false);
        if !self.controlled {
            self.selected_id.clear();
        }
        self.sync_slots(cx, true);
        self.input().focus(cx);
        cx.widget_action(
            self.uid,
            KitComboBoxAction::Cleared {
                instance_epoch: epoch,
            },
        );
        if !self.controlled {
            cx.widget_action(self.uid, KitComboBoxAction::Changed(String::new()));
        }
        self.redraw(cx);
        Some(epoch)
    }

    /// Programmatically initiates a user-equivalent query edit (synchronizing input text,
    /// opening the popup, and minting a fresh `(instance_epoch, query_seq)` ticket).
    pub fn query_by_user(&mut self, cx: &mut Cx, query: &str) -> Option<ComboBoxQueryTicket> {
        if !self.enabled || !self.visible {
            return None;
        }
        let was_open = self.state.is_open();
        let before_text = self.state.query_text().to_owned();
        self.sync_input_text_echo_free(cx, query);
        let ticket = self.state.on_query_edit(query, false);
        self.scroll_y = 0.0;
        self.sync_slots(cx, false);
        self.push_popup_to_host(cx);
        if !was_open && self.state.is_open() {
            cx.widget_action(self.uid, KitComboBoxAction::Opened);
        }
        if query != before_text {
            cx.widget_action(self.uid, KitComboBoxAction::DraftChanged(query.to_owned()));
        }
        if let Some(ref t) = ticket {
            cx.widget_action(self.uid, KitComboBoxAction::Queried(t.clone()));
        }
        self.redraw(cx);
        ticket
    }

    pub(crate) fn on_host_dismiss(&mut self, cx: &mut Cx) {
        if !self.state.is_open() {
            return;
        }
        self.state.close_popup();
        self.scroll_y = 0.0;
        self.sync_slots(cx, true);
        cx.widget_action(self.uid, KitComboBoxAction::Dismissed);
        self.redraw(cx);
    }

    pub(crate) fn on_host_escape(&mut self, cx: &mut Cx) -> ComboBoxEscapeDecision {
        let decision = self.state.on_escape(self.is_composing());
        if decision == ComboBoxEscapeDecision::ClosePopup {
            self.scroll_y = 0.0;
            self.sync_slots(cx, true);
            self.input().focus(cx);
            cx.widget_action(self.uid, KitComboBoxAction::Dismissed);
            self.redraw(cx);
        }
        decision
    }

    pub(crate) fn step_highlight_from_host(&mut self, _cx: &mut Cx, delta: isize) -> Option<usize> {
        let _ = self.state.step_highlight(delta);
        self.state.highlighted_index()
    }

    pub(crate) fn jump_highlight_boundary_from_host(
        &mut self,
        _cx: &mut Cx,
        to_end: bool,
    ) -> Option<usize> {
        let target = if to_end {
            self.state.visible_options().iter().rposition(|o| o.enabled)
        } else {
            self.state.visible_options().iter().position(|o| o.enabled)
        };
        if let Some(idx) = target {
            let _ = self.state.set_highlighted_index(idx);
        }
        self.state.highlighted_index()
    }

    pub(crate) fn set_highlighted_index_from_host(
        &mut self,
        _cx: &mut Cx,
        row_index: usize,
    ) -> bool {
        self.state.set_highlighted_index(row_index)
    }

    pub(crate) fn set_scroll_y_from_host(&mut self, scroll_y: f64) {
        self.scroll_y = scroll_y;
    }

    pub(crate) fn begin_pointer_press_from_host(&mut self, _cx: &mut Cx, row_index: usize) -> bool {
        self.state.begin_pointer_press(row_index).is_some()
    }

    pub(crate) fn state_cancel_press_from_host(&mut self) {
        self.state.cancel_pointer_press();
    }

    pub(crate) fn complete_pointer_release_from_host(
        &mut self,
        cx: &mut Cx,
        released_row_index: Option<usize>,
    ) -> ComboBoxReleaseOutcome {
        let outcome = self
            .state
            .complete_pointer_release(released_row_index, self.controlled);
        if let ComboBoxReleaseOutcome::Selected(ref commit) = outcome {
            self.finish_commit_outcome(cx, commit);
        }
        outcome
    }

    pub(crate) fn commit_highlighted_from_host(&mut self, cx: &mut Cx) -> bool {
        let Some(commit) = self.state.commit_highlighted(self.controlled) else {
            return false;
        };
        self.finish_commit_outcome(cx, &commit);
        true
    }

    pub(crate) fn commit_index_from_host(&mut self, cx: &mut Cx, row_index: usize) -> bool {
        let Some(id) = self
            .state
            .visible_options()
            .get(row_index)
            .filter(|o| o.enabled)
            .map(|o| o.id.clone())
        else {
            return false;
        };
        let Some(commit) = self.state.commit_by_id(&id, self.controlled) else {
            return false;
        };
        self.finish_commit_outcome(cx, &commit);
        true
    }

    pub(crate) fn request_retry_from_host(&mut self, cx: &mut Cx) -> bool {
        let Some(ticket) = self.state.retry_active_query() else {
            return false;
        };
        self.push_popup_to_host(cx);
        cx.widget_action(self.uid, KitComboBoxAction::RetryRequested(ticket.clone()));
        cx.widget_action(self.uid, KitComboBoxAction::Queried(ticket));
        self.redraw(cx);
        true
    }

    fn finish_commit_outcome(&mut self, cx: &mut Cx, commit: &ComboBoxCommitOutcome) {
        self.scroll_y = 0.0;
        self.selected_id = self.state.selected_id().unwrap_or("").to_owned();
        self.sync_slots(cx, true);
        self.input().focus(cx);
        match commit {
            ComboBoxCommitOutcome::Committed { id, .. }
            | ComboBoxCommitOutcome::ControlledIntent { id, .. } => {
                cx.widget_action(self.uid, KitComboBoxAction::Changed(id.clone()));
            }
            ComboBoxCommitOutcome::Unchanged { .. } => {}
        }
        cx.widget_action(self.uid, KitComboBoxAction::Dismissed);
        self.redraw(cx);
    }

    pub fn draft_changed(&self, actions: &Actions) -> Option<String> {
        for action in actions.filter_widget_actions_cast::<KitComboBoxAction>(self.uid) {
            if let KitComboBoxAction::DraftChanged(draft) = action {
                return Some(draft);
            }
        }
        None
    }

    pub fn queried(&self, actions: &Actions) -> Option<ComboBoxQueryTicket> {
        for action in actions.filter_widget_actions_cast::<KitComboBoxAction>(self.uid) {
            if let KitComboBoxAction::Queried(ticket) = action {
                return Some(ticket);
            }
        }
        None
    }

    pub fn changed(&self, actions: &Actions) -> Option<String> {
        for action in actions.filter_widget_actions_cast::<KitComboBoxAction>(self.uid) {
            if let KitComboBoxAction::Changed(id) = action {
                return Some(id);
            }
        }
        None
    }

    pub fn cleared(&self, actions: &Actions) -> Option<u64> {
        for action in actions.filter_widget_actions_cast::<KitComboBoxAction>(self.uid) {
            if let KitComboBoxAction::Cleared { instance_epoch } = action {
                return Some(instance_epoch);
            }
        }
        None
    }

    pub fn retry_requested(&self, actions: &Actions) -> Option<ComboBoxQueryTicket> {
        for action in actions.filter_widget_actions_cast::<KitComboBoxAction>(self.uid) {
            if let KitComboBoxAction::RetryRequested(ticket) = action {
                return Some(ticket);
            }
        }
        None
    }

    pub fn opened(&self, actions: &Actions) -> bool {
        actions
            .filter_widget_actions_cast::<KitComboBoxAction>(self.uid)
            .any(|a| matches!(a, KitComboBoxAction::Opened))
    }

    pub fn dismissed(&self, actions: &Actions) -> bool {
        actions
            .filter_widget_actions_cast::<KitComboBoxAction>(self.uid)
            .any(|a| matches!(a, KitComboBoxAction::Dismissed))
    }
}

impl Widget for KitComboBox {
    fn is_interactive(&self) -> bool {
        false
    }

    fn handle_event(&mut self, cx: &mut Cx, event: &Event, scope: &mut Scope) {
        if !self.visible || !self.enabled {
            return;
        }

        // First `Escape` during active IME composition cancels/finalizes preedit ONLY,
        // keeping the open combobox popup and any enclosing modal (`KitPopover` / `KitDialog`) open.
        if self.focused(cx) && self.is_composing() {
            if let Event::KeyDown(KeyEvent {
                key_code: KeyCode::Escape,
                is_repeat: false,
                ..
            }) = event
            {
                if let Some(mut inp) = self.input.borrow_mut::<KitTextInput>() {
                    let sel = inp.selection();
                    inp.set_selection(cx, sel);
                }
                let now_text = self.input.text();
                let ticket = self.state.on_query_edit(&now_text, false);
                self.sync_slots(cx, false);
                if self.state.is_open() {
                    self.push_popup_to_host(cx);
                }
                if let Some(t) = ticket {
                    cx.widget_action(self.uid, KitComboBoxAction::Queried(t));
                }
                self.draw_chrome.redraw(cx);
                return;
            }
        }

        // Keyboard ArrowDown / ArrowUp while focused and popup is closed opens the popup immediately!
        if self.focused(cx) && !self.state.is_open() && !self.is_composing() {
            if let Event::KeyDown(key) = event {
                if matches!(key.key_code, KeyCode::ArrowDown | KeyCode::ArrowUp)
                    && !key.modifiers.alt
                    && !key.modifiers.logo
                    && !key.modifiers.control
                    && !KitHost::menu_just_closed_for(cx, self.uid)
                {
                    let _ = self.open(cx);
                    return;
                }
            }
        }

        let clear_actions = cx.capture_actions(|cx| {
            self.clear_btn.handle_event(cx, event, scope);
        });
        if self.clear_btn.as_button().clicked(&clear_actions) {
            let _ = self.clear_by_user(cx);
            return;
        }

        let toggle_actions = cx.capture_actions(|cx| {
            self.toggle_btn.handle_event(cx, event, scope);
        });
        if self.toggle_btn.as_button().clicked(&toggle_actions) {
            navigation::set_keyboard_modality(cx, false);
            self.input().focus(cx);
            if self.state.is_open() {
                self.close(cx);
            } else {
                let _ = self.open(cx);
            }
            return;
        }

        let before_text = self.input.text();
        let was_composing = self.is_composing();
        let was_focused = self.focused(cx);

        self.input.handle_event(cx, event, scope);

        let now_text = self.input.text();
        let now_composing = self.is_composing();
        if now_text != before_text || (was_composing && !now_composing) {
            let was_open = self.state.is_open();
            let ticket = self.state.on_query_edit(&now_text, now_composing);
            self.scroll_y = 0.0;
            self.sync_slots(cx, false);
            self.push_popup_to_host(cx);
            if !was_open && self.state.is_open() {
                cx.widget_action(self.uid, KitComboBoxAction::Opened);
            }
            if now_text != before_text {
                cx.widget_action(self.uid, KitComboBoxAction::DraftChanged(now_text));
            }
            if let Some(t) = ticket {
                cx.widget_action(self.uid, KitComboBoxAction::Queried(t));
            }
            self.draw_chrome.redraw(cx);
        }

        if matches!(event, Event::KeyFocus(_)) || self.focused(cx) != was_focused {
            self.draw_chrome.redraw(cx);
        }
    }

    fn draw_walk(&mut self, cx: &mut Cx2d, scope: &mut Scope, walk: Walk) -> DrawStep {
        self.runtime_visible = self.visible;
        if !self.visible {
            return DrawStep::done();
        }
        self.seeded = true;
        let is_focused = self.focused(cx.cx.cx) && self.enabled;
        self.draw_chrome.focus = if is_focused { 1.0 } else { 0.0 };
        self.draw_chrome.disabled = if self.enabled { 0.0 } else { 1.0 };
        self.draw_chrome.invalid = if self.invalid { 1.0 } else { 0.0 };

        let layout = Layout {
            clip_x: false,
            clip_y: false,
            ..self.layout
        };
        self.draw_chrome.begin(cx, walk, layout);
        let show_clear = self.clear_btn.visible();
        let mut in_w = self.input.walk(cx.cx.cx);
        let inner_w = cx.turtle().inner_width();
        if inner_w.is_finite() {
            let mut reserved = MD.addon_button_side_px as f64 + self.layout.spacing;
            if show_clear {
                reserved += MD.addon_button_side_px as f64 + self.layout.spacing;
            }
            in_w.width = Size::Fixed((inner_w - reserved).max(24.0));
        }
        let _ = self.input.draw_walk(cx, scope, in_w);
        if show_clear {
            let cw = self.clear_btn.walk(cx.cx.cx);
            let _ = self.clear_btn.draw_walk(cx, scope, cw);
        }
        let tw = self.toggle_btn.walk(cx.cx.cx);
        let _ = self.toggle_btn.draw_walk(cx, scope, tw);
        self.draw_chrome.end(cx);

        if self.state.is_open() {
            KitHost::refresh_combo_menu_area(cx.cx, self.uid, self.draw_chrome.area());
        }
        DrawStep::done()
    }

    fn text(&self) -> String {
        self.state.query_text().to_owned()
    }

    fn set_text(&mut self, cx: &mut Cx, v: &str) {
        self.sync_input_text_echo_free(cx, v);
        self.redraw(cx);
    }

    fn set_disabled(&mut self, cx: &mut Cx, disabled: bool) {
        self.set_enabled(cx, !disabled);
    }

    fn disabled(&self, _cx: &Cx) -> bool {
        !self.enabled
    }
}

impl KitComboBoxRef {
    pub fn input(&self) -> KitTextInputRef {
        self.borrow().map(|c| c.input()).unwrap_or_default()
    }

    pub fn enabled(&self) -> bool {
        self.borrow().is_some_and(|c| c.enabled())
    }

    pub fn set_enabled(&self, cx: &mut Cx, enabled: bool) {
        if let Some(mut c) = self.borrow_mut() {
            c.set_enabled(cx, enabled);
        }
    }

    pub fn invalid(&self) -> bool {
        self.borrow().is_some_and(|c| c.invalid())
    }

    pub fn set_invalid(&self, cx: &mut Cx, invalid: bool) {
        if let Some(mut c) = self.borrow_mut() {
            c.set_invalid(cx, invalid);
        }
    }

    pub fn controlled(&self) -> bool {
        self.borrow().is_some_and(|c| c.controlled())
    }

    pub fn set_controlled(&self, controlled: bool) {
        if let Some(mut c) = self.borrow_mut() {
            c.set_controlled(controlled);
        }
    }

    pub fn async_mode(&self) -> bool {
        self.borrow().is_some_and(|c| c.async_mode())
    }

    pub fn set_async_mode(&self, cx: &mut Cx, async_mode: bool, retain_stale_on_load: bool) {
        if let Some(mut c) = self.borrow_mut() {
            c.set_async_mode(cx, async_mode, retain_stale_on_load);
        }
    }

    pub fn is_open(&self, cx: &Cx) -> bool {
        self.borrow().is_some_and(|c| c.is_open(cx))
    }

    pub fn is_composing(&self) -> bool {
        self.borrow().is_some_and(|c| c.is_composing())
    }

    pub fn focused(&self, cx: &Cx) -> bool {
        self.borrow().is_some_and(|c| c.focused(cx))
    }

    pub fn focus(&self, cx: &mut Cx) {
        if let Some(mut c) = self.borrow_mut() {
            c.focus(cx);
        }
    }

    pub fn selected_id(&self) -> Option<String> {
        self.borrow()
            .and_then(|c| c.selected_id().map(str::to_owned))
    }

    pub fn selected_label(&self) -> String {
        self.borrow()
            .map_or_else(String::new, |c| c.selected_label().to_owned())
    }

    pub fn highlighted_id(&self) -> Option<String> {
        self.borrow()
            .and_then(|c| c.highlighted_id().map(str::to_owned))
    }

    pub fn query_text(&self) -> String {
        self.borrow()
            .map_or_else(String::new, |c| c.query_text().to_owned())
    }

    pub fn instance_epoch(&self) -> u64 {
        self.borrow().map_or(0, |c| c.instance_epoch())
    }

    pub fn load_state(&self) -> ComboBoxLoadState {
        self.borrow()
            .map_or(ComboBoxLoadState::Idle, |c| c.load_state().clone())
    }

    pub fn visible_options(&self) -> Vec<SelectOption> {
        self.borrow()
            .map_or_else(Vec::new, |c| c.visible_options().to_vec())
    }

    pub fn set_options(
        &self,
        cx: &mut Cx,
        options: Vec<SelectOption>,
    ) -> Result<(), ComboBoxDatasetError> {
        if let Some(mut c) = self.borrow_mut() {
            c.set_options(cx, options)
        } else {
            Ok(())
        }
    }

    pub fn set_selected_id(&self, cx: &mut Cx, id: &str) -> bool {
        self.borrow_mut()
            .is_some_and(|mut c| c.set_selected_id(cx, id))
    }

    pub fn restore_selected_id(&self, cx: &mut Cx, id: &str, fallback_label: Option<&str>) -> bool {
        self.borrow_mut()
            .is_some_and(|mut c| c.restore_selected_id(cx, id, fallback_label))
    }

    pub fn apply_async_results(
        &self,
        cx: &mut Cx,
        ticket: &ComboBoxQueryTicket,
        options: Vec<SelectOption>,
    ) -> Result<(), ComboBoxAsyncReject> {
        if let Some(mut c) = self.borrow_mut() {
            c.apply_async_results(cx, ticket, options)
        } else {
            Err(ComboBoxAsyncReject::Unmounted)
        }
    }

    pub fn apply_async_error(
        &self,
        cx: &mut Cx,
        ticket: &ComboBoxQueryTicket,
        message: &str,
        retryable: bool,
    ) -> Result<(), ComboBoxAsyncReject> {
        if let Some(mut c) = self.borrow_mut() {
            c.apply_async_error(cx, ticket, message, retryable)
        } else {
            Err(ComboBoxAsyncReject::Unmounted)
        }
    }

    pub fn open(&self, cx: &mut Cx) -> Option<ComboBoxQueryTicket> {
        self.borrow_mut().and_then(|mut c| c.open(cx))
    }

    pub fn close(&self, cx: &mut Cx) {
        if let Some(mut c) = self.borrow_mut() {
            c.close(cx);
        }
    }

    pub fn clear_by_user(&self, cx: &mut Cx) -> Option<u64> {
        self.borrow_mut().and_then(|mut c| c.clear_by_user(cx))
    }

    pub fn query_by_user(&self, cx: &mut Cx, query: &str) -> Option<ComboBoxQueryTicket> {
        self.borrow_mut()
            .and_then(|mut c| c.query_by_user(cx, query))
    }

    pub fn draft_changed(&self, actions: &Actions) -> Option<String> {
        self.borrow().and_then(|c| c.draft_changed(actions))
    }

    pub fn queried(&self, actions: &Actions) -> Option<ComboBoxQueryTicket> {
        self.borrow().and_then(|c| c.queried(actions))
    }

    pub fn changed(&self, actions: &Actions) -> Option<String> {
        self.borrow().and_then(|c| c.changed(actions))
    }

    pub fn cleared(&self, actions: &Actions) -> Option<u64> {
        self.borrow().and_then(|c| c.cleared(actions))
    }

    pub fn retry_requested(&self, actions: &Actions) -> Option<ComboBoxQueryTicket> {
        self.borrow().and_then(|c| c.retry_requested(actions))
    }

    pub fn opened(&self, actions: &Actions) -> bool {
        self.borrow().is_some_and(|c| c.opened(actions))
    }

    pub fn dismissed(&self, actions: &Actions) -> bool {
        self.borrow().is_some_and(|c| c.dismissed(actions))
    }
}
