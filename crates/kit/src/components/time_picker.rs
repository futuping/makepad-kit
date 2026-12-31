//! Local wall-clock time picker (`K-052 KitTimePicker`) aligned with `shadcn/ui Base`.
//!
//! Stores pure `LocalTime` (`minutes_of_day` in `0..1440`; host owns timezone conversions),
//! guarantees exact 12-hour / 24-hour roundtrip across `00:00` (`12:00 AM`), `12:00` (`12:00 PM`),
//! and `23:59` (`11:59 PM`), explicitly resolves `15m` step vs `23:59` end-of-day via
//! `TimeEndOfDayPolicy`, rejects invalid drafts without overwriting committed values, and
//! coordinates floating slot popups via `AnchoredPopupController`.

use crate::{
    components::{
        host::{
            draw_centered_single_line, AnchoredPopupController, DrawKitPopupSurface, KitHost,
            PopupDrawSpec, PopupLifecycleOutcome,
        },
        text_input::KitTextInputWidgetExt,
    },
    makepad_widgets::{
        overlay_place::{claim_escape, PlaceAlign, Placement, Side},
        *,
    },
};
pub use makepad_kit_model::{
    LocalTime, PickerMetrics, TimeClockFormat, TimeEndOfDayPolicy, TimePickerState,
    TimeValidationError,
};

const PK: PickerMetrics = PickerMetrics::DEFAULT;
const VISIBLE_SLOT_ROWS: usize = 8;

#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub enum KitTimePickerAction {
    #[default]
    None,
    Committed(Option<LocalTime>),
    FormatChanged(TimeClockFormat),
    Rejected(TimeValidationError),
    Cancelled,
}

script_mod! {
    use mod.prelude.widgets_internal.*
    use mod.widgets.*
    let p = mod.kit.palette

    mod.kit.DrawKitTimeRowBase = #(DrawKitTimeRow::script_component(vm))
    set_type_default() do #(DrawKitTimeRow::script_shader(vm)){
        ..mod.draw.DrawQuad
    }

    mod.kit.KitTimePickerBase = #(KitTimePicker::register_widget(vm))
    mod.kit.KitTimePicker = set_type_default() do mod.kit.KitTimePickerBase{
        width: Fill
        height: Fit
        flow: Down
        spacing: 6.0
        clip_x: false
        clip_y: false
        enabled: true
        required: false
        allow_empty: true
        use_12h: false
        show_format_toggle: true
        step_minutes: 15
        include_end_of_day: true
        label: ""
        description: ""
        value_24h: ""

        draw_backdrop +: {
            pixel: fn() {
                return vec4(0.0, 0.0, 0.0, 0.0)
            }
        }

        draw_popup +: {
            bg_color: uniform(p.popover)
            stroke_color: uniform(p.popover_stroke)
        }

        draw_row +: {
            open_t: 1.0
            hover_bg: uniform(p.popover_hover)
            check_color: uniform(p.foreground)
            pixel: fn() {
                let sdf = Sdf2d.viewport(self.pos * self.rect_size)
                if self.highlighted > 0.5 {
                    sdf.box(0.0, 0.0, self.rect_size.x, self.rect_size.y, 8.0)
                    sdf.fill(vec4(self.hover_bg.rgb, self.hover_bg.a * self.open_t))
                }
                if self.selected > 0.5 {
                    let cx = self.rect_size.x - 16.0
                    let cy = self.rect_size.y * 0.5
                    sdf.move_to(cx - 4.2, cy + 0.2)
                    sdf.line_to(cx - 1.3, cy + 3.1)
                    sdf.line_to(cx + 4.4, cy - 3.0)
                    sdf.stroke(vec4(self.check_color.rgb, self.check_color.a * self.open_t), 1.55)
                }
                return sdf.result
            }
        }

        draw_thumb +: {
            thumb_color: uniform(p.muted)
            pixel: fn() {
                let sdf = Sdf2d.viewport(self.pos * self.rect_size)
                let r = min(self.rect_size.x, self.rect_size.y) * 0.5
                sdf.box(0.0, 0.0, self.rect_size.x, self.rect_size.y, r)
                sdf.fill(vec4(self.thumb_color.rgb, self.thumb_color.a * 0.38))
                return sdf.result
            }
        }

        draw_slot_text +: {
            ink_centered: false
            color_dither: 0.0
            color: p.foreground
            text_style: mod.kit.regular{
                font_size: 10.5
                line_spacing: 1.0
            }
        }

        label_row := View{
            visible: false
            width: Fill
            height: Fit
            flow: Right
            spacing: 3.0
            clip_x: false
            clip_y: false
            title_lbl := mod.kit.KitLabel{ text: "" }
            req_lbl := mod.kit.KitLabel{
                visible: false
                text: "*"
                draw_text +: { color: p.destructive }
            }
        }

        control_row := View{
            width: Fill
            height: Fit
            flow: Right
            align: Align{ y: 0.5 }
            spacing: 6.0
            clip_x: false
            clip_y: false

            input := mod.kit.KitTextInput{
                width: Fill
                a11y_name: "Time input"
                empty_text: "00:00"
            }
            format_btn := mod.kit.KitButtonOutline{
                height: 32.0
                draw_bg.border_radius: 10.0
                text: "24h"
            }
            trigger_btn := mod.kit.KitIconButtonOutline{
                width: 32.0
                height: 32.0
                draw_bg.border_radius: 10.0
                a11y_name: "Open time slots"
                draw_icon.svg: mod.kit.icons.clock
            }
        }

        caption_lbl := mod.kit.KitLabelCaption{
            visible: false
            width: Fill
            text: ""
        }
    }

    mod.kit.KitTimePicker12h = mod.kit.KitTimePicker{
        use_12h: true
    }
}

#[derive(Script, ScriptHook)]
#[repr(C)]
pub struct DrawKitTimeRow {
    #[deref]
    draw_super: DrawQuad,
    #[live(1.0)]
    open_t: f32,
    #[live]
    selected: f32,
    #[live]
    highlighted: f32,
}

#[derive(Script, WidgetRef, WidgetSet, WidgetRegister)]
pub struct KitTimePicker {
    #[source]
    source: ScriptObjectRef,
    #[deref]
    view: View,

    #[live]
    draw_backdrop: DrawQuad,
    #[live]
    draw_popup: DrawKitPopupSurface,
    #[live]
    draw_row: DrawKitTimeRow,
    #[live]
    draw_thumb: DrawQuad,
    #[live]
    draw_slot_text: DrawText,

    #[live(true)]
    pub enabled: bool,
    #[live(false)]
    pub required: bool,
    #[live(true)]
    pub allow_empty: bool,
    #[live(false)]
    pub use_12h: bool,
    #[live(true)]
    pub show_format_toggle: bool,
    #[live(15)]
    pub step_minutes: u32,
    #[live(true)]
    pub include_end_of_day: bool,
    #[live]
    pub label: String,
    #[live]
    pub description: String,
    #[live]
    pub value_24h: String,

    #[rust]
    state: TimePickerState,
    #[rust]
    popup: AnchoredPopupController,
    #[rust]
    seeded: bool,
    #[rust]
    runtime_enabled: bool,
    #[rust]
    runtime_required: bool,
    #[rust]
    runtime_allow_empty: bool,
    #[rust]
    runtime_use_12h: bool,
    #[rust]
    runtime_show_format_toggle: bool,
    #[rust]
    runtime_step_minutes: u16,
    #[rust]
    runtime_include_end: bool,
    #[rust]
    scroll_top_index: usize,
    #[rust]
    wheel_remainder_y: f64,
    #[rust]
    row_rects: Vec<(LocalTime, Rect)>,
}

impl ScriptHook for KitTimePicker {
    fn on_after_new(&mut self, vm: &mut ScriptVm) {
        self.popup.init_new(vm);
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
        let cx = vm.cx_mut();
        if !self.seeded && !apply.is_reload() {
            self.seeded = true;
            self.runtime_enabled = self.enabled;
            self.runtime_required = self.required;
            self.runtime_allow_empty = self.allow_empty && !self.required;
            self.runtime_use_12h = self.use_12h;
            self.runtime_show_format_toggle = self.show_format_toggle;
            self.runtime_step_minutes = (self.step_minutes as u16).clamp(1, 720);
            self.runtime_include_end = self.include_end_of_day;

            self.state.set_allow_empty(self.runtime_allow_empty);
            self.state.set_clock_format(if self.use_12h {
                TimeClockFormat::H12
            } else {
                TimeClockFormat::H24
            });
            self.state.set_step_minutes(
                self.runtime_step_minutes,
                if self.include_end_of_day {
                    TimeEndOfDayPolicy::Include2359Terminal
                } else {
                    TimeEndOfDayPolicy::StrictStepMultiple
                },
            );
            if !self.value_24h.trim().is_empty() {
                if let Ok(t) = LocalTime::parse_flexible(&self.value_24h) {
                    self.state.set_committed_silent(Some(t));
                }
            }
            self.sync_input_from_state(cx);
        } else if apply.is_reload() {
            self.enabled = self.runtime_enabled;
            self.required = self.runtime_required;
            self.allow_empty = self.runtime_allow_empty;
            self.use_12h = self.runtime_use_12h;
            self.show_format_toggle = self.runtime_show_format_toggle;
            self.step_minutes = self.runtime_step_minutes as u32;
            self.include_end_of_day = self.runtime_include_end;
        } else {
            self.runtime_enabled = self.enabled;
            self.runtime_required = self.required;
            self.runtime_allow_empty = self.allow_empty && !self.required;
            self.runtime_use_12h = self.use_12h;
            self.runtime_show_format_toggle = self.show_format_toggle;
            self.runtime_step_minutes = (self.step_minutes as u16).clamp(1, 720);
            self.runtime_include_end = self.include_end_of_day;
        }
        self.sync_chrome(cx);
        self.popup.redraw(cx);
    }
}

impl WidgetNode for KitTimePicker {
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
        if !visible {
            if self.state.is_popup_open() {
                self.close_popup_inner(cx, false, false);
            }
            self.popup
                .clear_swallow_and_lock(cx, self.draw_backdrop.area());
        }
        self.view.set_visible(cx, visible);
    }

    fn redraw(&mut self, cx: &mut Cx) {
        self.popup.redraw(cx);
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

impl KitTimePicker {
    pub fn enabled(&self) -> bool {
        self.enabled
    }

    pub fn state(&self) -> &TimePickerState {
        &self.state
    }

    pub fn committed(&self) -> Option<LocalTime> {
        self.state.committed()
    }

    pub fn clock_format(&self) -> TimeClockFormat {
        self.state.clock_format()
    }

    pub fn is_popup_open(&self) -> bool {
        self.state.is_popup_open()
    }

    pub fn popup_rect(&self) -> Option<Rect> {
        let r = self.popup.popup_rect();
        (self.state.is_popup_open() && r.size.x > 0.0 && r.size.y > 0.0).then_some(r)
    }

    pub fn anchor_rect(&self) -> Option<Rect> {
        let r = self.popup.anchor_rect();
        (self.state.is_popup_open() && r.size.x > 0.0 && r.size.y > 0.0).then_some(r)
    }

    pub fn input(&self, cx: &mut Cx) -> crate::components::text_input::KitTextInputRef {
        self.view.kit_text_input(cx, ids!(control_row.input))
    }

    pub fn set_enabled(&mut self, cx: &mut Cx, enabled: bool) {
        self.enabled = enabled;
        self.runtime_enabled = enabled;
        if !enabled && self.state.is_popup_open() {
            self.close_popup_inner(cx, false, false);
        }
        self.sync_chrome(cx);
        self.redraw(cx);
    }

    pub fn set_time(&mut self, cx: &mut Cx, time: Option<LocalTime>) {
        self.state.set_committed_silent(time);
        self.sync_input_from_state(cx);
        self.sync_chrome(cx);
        self.redraw(cx);
    }

    pub fn set_clock_format(&mut self, cx: &mut Cx, fmt_kind: TimeClockFormat) {
        self.use_12h = fmt_kind == TimeClockFormat::H12;
        self.runtime_use_12h = self.use_12h;
        self.state.set_clock_format(fmt_kind);
        self.sync_input_from_state(cx);
        self.sync_chrome(cx);
        self.redraw(cx);
    }

    pub fn set_step_minutes(&mut self, cx: &mut Cx, step: u16, end_policy: TimeEndOfDayPolicy) {
        self.runtime_step_minutes = step.clamp(1, 720);
        self.step_minutes = self.runtime_step_minutes as u32;
        self.runtime_include_end = end_policy == TimeEndOfDayPolicy::Include2359Terminal;
        self.include_end_of_day = self.runtime_include_end;
        self.state
            .set_step_minutes(self.runtime_step_minutes, end_policy);
        self.redraw(cx);
    }

    pub fn set_bounds(&mut self, cx: &mut Cx, min_time: LocalTime, max_time: LocalTime) {
        self.state.set_bounds(min_time, max_time);
        self.redraw(cx);
    }

    fn anchor_area(&self, cx: &mut Cx) -> Area {
        let a = self.view.widget(cx, ids!(control_row)).area();
        if a.is_empty() {
            self.view.area()
        } else {
            a
        }
    }

    pub fn open_popup(&mut self, cx: &mut Cx) {
        if !self.enabled || self.state.is_popup_open() {
            return;
        }
        let anchor_area = self.anchor_area(cx);
        let fallback_area = self.view.area();
        self.wheel_remainder_y = 0.0;
        self.state.open_popup();
        let slots = self.state.generate_slots();
        if let Some(hl) = self.state.highlighted_slot() {
            if let Some(pos) = slots.iter().position(|&s| s >= hl) {
                let max_top = slots.len().saturating_sub(VISIBLE_SLOT_ROWS);
                self.scroll_top_index = pos.saturating_sub(2).min(max_top);
            }
        }
        self.popup.open(cx, anchor_area, fallback_area);
        self.view.redraw(cx);
    }

    pub fn close_popup(&mut self, cx: &mut Cx, restore_focus: bool) {
        self.close_popup_inner(cx, restore_focus, false);
    }

    fn close_popup_inner(&mut self, cx: &mut Cx, restore_focus: bool, swallow_until_up: bool) {
        if !self.state.is_popup_open() {
            return;
        }
        self.state.close_popup();
        self.wheel_remainder_y = 0.0;
        self.popup.close(
            cx,
            self.draw_backdrop.area(),
            restore_focus,
            swallow_until_up,
        );
        self.view.redraw(cx);
    }

    fn sync_input_from_state(&self, cx: &mut Cx) {
        let _ = self
            .view
            .kit_text_input(cx, ids!(control_row.input))
            .sync_external_text(cx, self.state.draft_text());
    }

    fn sync_chrome(&self, cx: &mut Cx) {
        let has_label = !self.label.is_empty();
        self.view
            .widget(cx, ids!(label_row))
            .set_visible(cx, has_label);
        if has_label {
            self.view
                .label(cx, ids!(label_row.title_lbl))
                .set_text(cx, &self.label);
            self.view
                .widget(cx, ids!(label_row.req_lbl))
                .set_visible(cx, self.required);
        }

        let inp = self.view.kit_text_input(cx, ids!(control_row.input));
        inp.set_enabled(cx, self.enabled);
        inp.set_invalid(cx, self.state.last_error().is_some());

        let fmt_btn = self.view.button(cx, ids!(control_row.format_btn));
        self.view
            .widget(cx, ids!(control_row.format_btn))
            .set_visible(cx, self.show_format_toggle);
        fmt_btn.set_enabled(cx, self.enabled);
        fmt_btn.set_text(
            cx,
            match self.state.clock_format() {
                TimeClockFormat::H24 => "24h",
                TimeClockFormat::H12 => "12h",
            },
        );

        self.view
            .button(cx, ids!(control_row.trigger_btn))
            .set_enabled(cx, self.enabled);

        let err_msg = self.state.last_error().map(ToString::to_string);
        let show_cap = err_msg.is_some() || !self.description.is_empty();
        self.view
            .widget(cx, ids!(caption_lbl))
            .set_visible(cx, show_cap);
        if let Some(err) = err_msg {
            self.view.label(cx, ids!(caption_lbl)).set_text(cx, &err);
        } else if !self.description.is_empty() {
            self.view
                .label(cx, ids!(caption_lbl))
                .set_text(cx, &self.description);
        }
    }

    fn move_highlight_by(&mut self, delta: isize) {
        let slots = self.state.generate_slots();
        if slots.is_empty() {
            return;
        }
        let cur_idx = self
            .state
            .highlighted_slot()
            .and_then(|h| slots.iter().position(|&s| s >= h))
            .unwrap_or(0);
        let next_idx = (cur_idx as isize + delta).clamp(0, slots.len() as isize - 1) as usize;
        self.state.set_highlighted_slot(Some(slots[next_idx]));
        if next_idx < self.scroll_top_index {
            self.scroll_top_index = next_idx;
        } else if next_idx >= self.scroll_top_index + VISIBLE_SLOT_ROWS {
            self.scroll_top_index = next_idx + 1 - VISIBLE_SLOT_ROWS;
        }
    }

    fn scroll_slots_by_pixels(&mut self, cx: &mut Cx, delta_y: f64) {
        let slots = self.state.generate_slots();
        let max_top = slots.len().saturating_sub(VISIBLE_SLOT_ROWS);
        let row_h = PK.time_row_height_px.max(1.0);
        self.wheel_remainder_y += delta_y;
        let steps = (self.wheel_remainder_y / row_h).trunc() as isize;
        if steps != 0 {
            self.wheel_remainder_y -= (steps as f64) * row_h;
            let next = (self.scroll_top_index as isize + steps).clamp(0, max_top as isize) as usize;
            if next != self.scroll_top_index {
                self.scroll_top_index = next;
                self.popup.redraw(cx);
            }
        }
    }

    pub fn submit_typed_draft(&mut self, cx: &mut Cx) {
        let txt = self.view.kit_text_input(cx, ids!(control_row.input)).text();
        self.state.set_draft_text(txt);
        match self.state.commit_draft_text() {
            Ok(opt_t) => {
                self.sync_input_from_state(cx);
                self.sync_chrome(cx);
                cx.widget_action(self.widget_uid(), KitTimePickerAction::Committed(opt_t));
                self.redraw(cx);
            }
            Err(err) => {
                self.sync_chrome(cx);
                cx.widget_action(self.widget_uid(), KitTimePickerAction::Rejected(err));
                self.redraw(cx);
            }
        }
    }
}

impl Widget for KitTimePicker {
    fn semantics(&self, _cx: &Cx, node: &mut a11y_tree::Node) {
        node.role = a11y_tree::Role::Group;
        let name = if !self.label.is_empty() {
            self.label.as_str()
        } else {
            "Time picker"
        };
        makepad_platform::a11y::set_string(&mut node.name, name);
        node.states.insert(a11y_tree::States::HAS_POPUP);
        node.states.set(a11y_tree::States::DISABLED, !self.enabled);
        node.states
            .set(a11y_tree::States::EXPANDED, self.state.is_popup_open());
        node.states.set(
            a11y_tree::States::INVALID,
            self.state.last_error().is_some(),
        );
    }

    fn handle_event(&mut self, cx: &mut Cx, event: &Event, scope: &mut Scope) {
        let anchor_area = self.anchor_area(cx);
        let backdrop_area = self.draw_backdrop.area();
        match self.popup.poll_lifecycle(
            cx,
            event,
            self.state.is_popup_open(),
            self.visible(),
            anchor_area,
            backdrop_area,
        ) {
            PopupLifecycleOutcome::AnchorLost => {
                self.close_popup_inner(cx, false, false);
                return;
            }
            PopupLifecycleOutcome::SwallowingRelease | PopupLifecycleOutcome::PassOuterScroll => {
                return;
            }
            PopupLifecycleOutcome::Continue => {}
        }

        if !self.enabled {
            return;
        }
        let inp = self.view.kit_text_input(cx, ids!(control_row.input));
        let composing = inp.is_composing();

        if self.state.is_popup_open() {
            if let Event::Scroll(se) = event {
                if self.popup.popup_rect().contains(se.abs) {
                    // Note: Makepad's `ScrollEvent.scroll.y` is positive when scrolling down.
                    self.scroll_slots_by_pixels(cx, se.scroll.y);
                    se.handled_x.set(true);
                    se.handled_y.set(true);
                    return;
                }
            }

            if let Event::KeyDown(ke) = event {
                if !composing {
                    match ke.key_code {
                        KeyCode::Escape if !ke.is_repeat => {
                            let _ = KitHost::claim_dialog_escape(cx, self.popup.last_pass_id());
                            let _ = claim_escape(cx);
                            self.state.cancel_and_restore();
                            self.sync_input_from_state(cx);
                            self.sync_chrome(cx);
                            self.popup.close(cx, backdrop_area, true, false);
                            cx.widget_action(self.widget_uid(), KitTimePickerAction::Cancelled);
                            self.view.redraw(cx);
                            return;
                        }
                        KeyCode::ArrowUp => {
                            self.move_highlight_by(-1);
                            self.popup.redraw(cx);
                            return;
                        }
                        KeyCode::ArrowDown => {
                            self.move_highlight_by(1);
                            self.popup.redraw(cx);
                            return;
                        }
                        KeyCode::PageUp => {
                            self.move_highlight_by(-(VISIBLE_SLOT_ROWS as isize));
                            self.popup.redraw(cx);
                            return;
                        }
                        KeyCode::PageDown => {
                            self.move_highlight_by(VISIBLE_SLOT_ROWS as isize);
                            self.popup.redraw(cx);
                            return;
                        }
                        KeyCode::Home => {
                            self.move_highlight_by(-10_000);
                            self.popup.redraw(cx);
                            return;
                        }
                        KeyCode::End => {
                            self.move_highlight_by(10_000);
                            self.popup.redraw(cx);
                            return;
                        }
                        KeyCode::ReturnKey | KeyCode::NumpadEnter | KeyCode::Space
                            if !ke.is_repeat =>
                        {
                            if let Some(hl) = self.state.highlighted_slot() {
                                if let Ok(valid) = self.state.commit_time(hl) {
                                    self.sync_input_from_state(cx);
                                    self.sync_chrome(cx);
                                    self.popup.close(cx, backdrop_area, true, false);
                                    cx.widget_action(
                                        self.widget_uid(),
                                        KitTimePickerAction::Committed(Some(valid)),
                                    );
                                    self.view.redraw(cx);
                                }
                            }
                            return;
                        }
                        _ => {}
                    }
                }
            }

            match self.popup.hits(cx, event, backdrop_area) {
                Hit::FingerScroll(fs) => {
                    if self.popup.popup_rect().contains(fs.abs) {
                        self.scroll_slots_by_pixels(cx, -fs.scroll.y);
                    }
                }
                Hit::FingerHoverIn(fe) | Hit::FingerHoverOver(fe) => {
                    if let Some((slot, _)) = self.row_rects.iter().find(|(_, r)| r.contains(fe.abs))
                    {
                        cx.set_cursor(MouseCursor::Hand);
                        if self.state.highlighted_slot() != Some(*slot) {
                            self.state.set_highlighted_slot(Some(*slot));
                            self.popup.redraw(cx);
                        }
                    } else {
                        cx.set_cursor(MouseCursor::Default);
                    }
                }
                Hit::FingerDown(fe) if fe.is_primary_hit() => {
                    if !self.popup.popup_rect().contains(fe.abs) {
                        self.close_popup_inner(cx, false, true);
                        return;
                    }
                    if let Some((slot, _)) = self.row_rects.iter().find(|(_, r)| r.contains(fe.abs))
                    {
                        let chosen = *slot;
                        if let Ok(valid) = self.state.commit_time(chosen) {
                            self.sync_input_from_state(cx);
                            self.sync_chrome(cx);
                            self.popup.close(cx, backdrop_area, false, true);
                            cx.widget_action(
                                self.widget_uid(),
                                KitTimePickerAction::Committed(Some(valid)),
                            );
                            self.view.redraw(cx);
                        }
                        return;
                    }
                }
                _ => {}
            }

            if matches!(
                event,
                Event::MouseDown(_)
                    | Event::MouseMove(_)
                    | Event::MouseUp(_)
                    | Event::Scroll(_)
                    | Event::TouchUpdate(_)
            ) {
                return;
            }
        } else if let Event::KeyDown(ke) = event {
            if ke.key_code == KeyCode::Escape
                && !ke.is_repeat
                && !composing
                && inp.focused(cx)
                && (self.state.last_error().is_some()
                    || inp.text()
                        != self
                            .state
                            .committed()
                            .map(|t| t.format_with(self.state.clock_format()))
                            .unwrap_or_default())
            {
                let _ = claim_escape(cx);
                self.state.cancel_and_restore();
                self.sync_input_from_state(cx);
                self.sync_chrome(cx);
                cx.widget_action(self.widget_uid(), KitTimePickerAction::Cancelled);
                self.redraw(cx);
                return;
            }
        }

        let inner_actions = cx.capture_actions(|cx| {
            self.view.handle_event(cx, event, scope);
        });

        let fmt_clicked = self
            .view
            .button(cx, ids!(control_row.format_btn))
            .clicked(&inner_actions);
        let trig_clicked = self
            .view
            .button(cx, ids!(control_row.trigger_btn))
            .clicked(&inner_actions);
        let draft_changed = self
            .view
            .kit_text_input(cx, ids!(control_row.input))
            .changed(&inner_actions);
        let returned = self
            .view
            .kit_text_input(cx, ids!(control_row.input))
            .returned(&inner_actions)
            .is_some();

        cx.extend_actions(inner_actions);

        if let Some(txt) = draft_changed {
            self.state.set_draft_text(txt);
        }
        if fmt_clicked {
            let next_fmt = match self.state.clock_format() {
                TimeClockFormat::H24 => TimeClockFormat::H12,
                TimeClockFormat::H12 => TimeClockFormat::H24,
            };
            self.set_clock_format(cx, next_fmt);
            cx.widget_action(
                self.widget_uid(),
                KitTimePickerAction::FormatChanged(next_fmt),
            );
            return;
        }
        if trig_clicked {
            if self.state.is_popup_open() {
                self.close_popup_inner(cx, true, false);
            } else {
                self.open_popup(cx);
            }
            return;
        }
        if returned && !composing {
            self.submit_typed_draft(cx);
        }
    }

    fn draw_walk(&mut self, cx: &mut Cx2d, scope: &mut Scope, walk: Walk) -> DrawStep {
        self.popup.update_pass_id(cx, self.view.area());
        let _ = self.view.draw_walk(cx, scope, walk);

        let slots = self.state.generate_slots();
        let vis_count = slots.len().clamp(1, VISIBLE_SLOT_ROWS);
        let row_h = PK.time_row_height_px;
        let pad = 4.0;
        let popup_w = PK.time_popup_width_px;
        let popup_h = pad * 2.0 + (vis_count as f64) * row_h;
        let anchor_area = self.anchor_area(cx.cx);

        let Some((draw_list, visual_rect, open_t)) = self.popup.begin_draw_popup(
            cx,
            self.state.is_popup_open(),
            PopupDrawSpec {
                anchor_area,
                popup_size: dvec2(popup_w, popup_h),
                placement: Placement::new(Side::Bottom, PlaceAlign::Start),
            },
            &mut self.draw_backdrop,
            &mut self.draw_popup,
        ) else {
            return DrawStep::done();
        };

        let max_top = slots.len().saturating_sub(VISIBLE_SLOT_ROWS);
        self.scroll_top_index = self.scroll_top_index.min(max_top);

        self.row_rects.clear();
        let p0 = visual_rect.pos;
        let row_w = popup_w
            - pad * 2.0
            - if slots.len() > VISIBLE_SLOT_ROWS {
                8.0
            } else {
                0.0
            };
        let fmt_kind = self.state.clock_format();
        let base_slot_col = self.draw_slot_text.color;
        self.draw_slot_text.color = Vec4f {
            w: base_slot_col.w * open_t,
            ..base_slot_col
        };
        self.draw_row.open_t = open_t;

        for (i, slot) in slots
            .iter()
            .copied()
            .skip(self.scroll_top_index)
            .take(VISIBLE_SLOT_ROWS)
            .enumerate()
        {
            let r = Rect {
                pos: dvec2(p0.x + pad, p0.y + pad + (i as f64) * row_h),
                size: dvec2(row_w, row_h),
            };
            let is_sel = self.state.committed() == Some(slot);
            let is_hl = self.state.highlighted_slot() == Some(slot);
            self.draw_row.selected = if is_sel { 1.0 } else { 0.0 };
            self.draw_row.highlighted = if is_hl { 1.0 } else { 0.0 };
            self.draw_row.draw_abs(cx, r);

            let text = slot.format_with(fmt_kind);
            let text_r = Rect {
                pos: r.pos,
                size: dvec2((r.size.x - 24.0).max(1.0), r.size.y),
            };
            draw_centered_single_line(cx, &mut self.draw_slot_text, text_r, &text, 0.0, 10.0);
            self.row_rects.push((slot, r));
        }
        self.draw_slot_text.color = base_slot_col;

        if slots.len() > VISIBLE_SLOT_ROWS {
            let track_h = (VISIBLE_SLOT_ROWS as f64) * row_h;
            let thumb_h = ((VISIBLE_SLOT_ROWS as f64 / slots.len() as f64) * track_h).max(20.0);
            let frac = if max_top > 0 {
                self.scroll_top_index as f64 / max_top as f64
            } else {
                0.0
            };
            let thumb_y = p0.y + pad + frac * (track_h - thumb_h);
            self.draw_thumb.draw_abs(
                cx,
                Rect {
                    pos: dvec2(p0.x + popup_w - pad - 4.5, thumb_y),
                    size: dvec2(3.5, thumb_h),
                },
            );
        }

        let backdrop_area = self.draw_backdrop.area();
        self.popup.end_draw_popup(cx, draw_list, backdrop_area);
        DrawStep::done()
    }
}

impl KitTimePickerRef {
    pub fn committed(&self) -> Option<LocalTime> {
        self.borrow().and_then(|w| w.committed())
    }

    pub fn clock_format(&self) -> TimeClockFormat {
        self.borrow()
            .map_or(TimeClockFormat::H24, |w| w.clock_format())
    }

    pub fn is_popup_open(&self) -> bool {
        self.borrow().is_some_and(|w| w.is_popup_open())
    }

    pub fn popup_rect(&self) -> Option<Rect> {
        self.borrow().and_then(|w| w.popup_rect())
    }

    pub fn anchor_rect(&self) -> Option<Rect> {
        self.borrow().and_then(|w| w.anchor_rect())
    }

    pub fn set_enabled(&self, cx: &mut Cx, enabled: bool) {
        if let Some(mut w) = self.borrow_mut() {
            w.set_enabled(cx, enabled);
        }
    }

    pub fn set_time(&self, cx: &mut Cx, time: Option<LocalTime>) {
        if let Some(mut w) = self.borrow_mut() {
            w.set_time(cx, time);
        }
    }

    pub fn set_clock_format(&self, cx: &mut Cx, fmt_kind: TimeClockFormat) {
        if let Some(mut w) = self.borrow_mut() {
            w.set_clock_format(cx, fmt_kind);
        }
    }

    pub fn set_step_minutes(&self, cx: &mut Cx, step: u16, end_policy: TimeEndOfDayPolicy) {
        if let Some(mut w) = self.borrow_mut() {
            w.set_step_minutes(cx, step, end_policy);
        }
    }

    pub fn set_bounds(&self, cx: &mut Cx, min_time: LocalTime, max_time: LocalTime) {
        if let Some(mut w) = self.borrow_mut() {
            w.set_bounds(cx, min_time, max_time);
        }
    }

    pub fn open_popup(&self, cx: &mut Cx) {
        if let Some(mut w) = self.borrow_mut() {
            w.open_popup(cx);
        }
    }

    pub fn close_popup(&self, cx: &mut Cx) {
        if let Some(mut w) = self.borrow_mut() {
            w.close_popup(cx, true);
        }
    }

    pub fn submit_typed_draft(&self, cx: &mut Cx) {
        if let Some(mut w) = self.borrow_mut() {
            w.submit_typed_draft(cx);
        }
    }

    pub fn time_committed(&self, actions: &Actions) -> Option<Option<LocalTime>> {
        for act in actions.filter_widget_actions(self.widget_uid()) {
            if let KitTimePickerAction::Committed(t) = act.cast() {
                return Some(t);
            }
        }
        None
    }

    pub fn format_changed(&self, actions: &Actions) -> Option<TimeClockFormat> {
        for act in actions.filter_widget_actions(self.widget_uid()) {
            if let KitTimePickerAction::FormatChanged(f) = act.cast() {
                return Some(f);
            }
        }
        None
    }

    pub fn rejected(&self, actions: &Actions) -> Option<TimeValidationError> {
        for act in actions.filter_widget_actions(self.widget_uid()) {
            if let KitTimePickerAction::Rejected(e) = act.cast() {
                return Some(e);
            }
        }
        None
    }

    pub fn cancelled(&self, actions: &Actions) -> bool {
        actions
            .filter_widget_actions(self.widget_uid())
            .any(|a| matches!(a.cast(), KitTimePickerAction::Cancelled))
    }
}
