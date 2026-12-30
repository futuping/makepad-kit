//! Calendar date & date-range picker (`K-051 KitDatePicker`) aligned with `shadcn/ui Base`.
//!
//! Uses pure civil `CalendarDate` values (`2024-02-29` valid, `2025-02-29` invalid, month-end
//! clamping `Jan 31 -> Feb 28/29`, zero timezone day shifts), separates editable text draft from
//! committed date(s), supports host `WeekStart`, `DateDisplayFormat`, `min_date`/`max_date`,
//! `disabled_dates`, `DateRangeCrossPolicy`, full keyboard 6×7 calendar grid navigation, layered
//! `Escape` rollback, and `CapturedOpener` focus restoration.

use crate::{
    components::{
        host::{
            lift_sweep_lock_for_area, pass_id_for_area, place_anchored_overlay,
            restore_sweep_lock_for_area, CapturedOpener, KitHost,
        },
        text_input::KitTextInputWidgetExt,
    },
    makepad_widgets::{
        overlay_place::{claim_escape, PlaceAlign, Placement, Side},
        *,
    },
};
pub use makepad_kit_model::{
    CalendarDate, CalendarGridCell, DateDisplayFormat, DatePickerState, DateRangeCrossPolicy,
    DateRangeValue, DateValidationError, PickerMetrics, WeekStart, Weekday,
};

const PK: PickerMetrics = PickerMetrics::DEFAULT;

#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub enum KitDatePickerAction {
    #[default]
    None,
    Committed(Option<CalendarDate>),
    RangeCommitted(DateRangeValue),
    Rejected(DateValidationError),
    Cancelled,
}

script_mod! {
    use mod.prelude.widgets_internal.*
    use mod.widgets.*
    let p = mod.kit.palette

    mod.kit.DrawKitDatePopupCardBase = #(DrawKitDatePopupCard::script_component(vm))
    set_type_default() do #(DrawKitDatePopupCard::script_shader(vm)){
        ..mod.draw.DrawQuad
    }

    mod.kit.DrawKitDateCellBase = #(DrawKitDateCell::script_component(vm))
    set_type_default() do #(DrawKitDateCell::script_shader(vm)){
        ..mod.draw.DrawQuad
    }

    mod.kit.KitDatePickerBase = #(KitDatePicker::register_widget(vm))
    mod.kit.KitDatePicker = set_type_default() do mod.kit.KitDatePickerBase{
        width: Fill
        height: Fit
        flow: Down
        spacing: 6.0
        clip_x: false
        clip_y: false
        enabled: true
        required: false
        allow_empty: true
        range_mode: false
        monday_first: false
        label: ""
        description: ""
        placeholder: "YYYY-MM-DD"
        end_placeholder: "YYYY-MM-DD"
        value_iso: ""
        end_value_iso: ""

        draw_backdrop +: {
            pixel: fn() {
                return vec4(0.0, 0.0, 0.0, 0.0)
            }
        }

        draw_popup +: {
            bg_color: uniform(p.popover)
            stroke_color: uniform(p.popover_stroke)
            vertex: fn() {
                self.vertex_pos = self.clip_and_transform_vertex(
                    self.rect_pos - vec2(10.0, 8.0),
                    self.rect_size + vec2(20.0, 20.0)
                )
            }
            pixel: fn() {
                let q = self.pos * (self.rect_size + vec2(20.0, 20.0)) - vec2(10.0, 8.0)
                let dpi = max(self.draw_pass.dpi_factor, 0.001)
                let r = 10.0
                let half = self.rect_size * 0.5
                let d = abs(q - half) - half + vec2(r)
                let dist = length(max(d, vec2(0.0))) + min(max(d.x, d.y), 0.0) - r

                let ds = abs(q - vec2(0.0, 3.0) - half) - half + vec2(r)
                let sdist = length(max(ds, vec2(0.0))) + min(max(ds.x, ds.y), 0.0) - r
                let shadow_a = pow(clamp(1.0 - max(sdist, 0.0) / 8.0, 0.0, 1.0), 2.0) * 0.12

                let outside = clamp(0.5 - dist * dpi, 0.0, 1.0)
                let inside = clamp(0.5 - (dist + 1.0) * dpi, 0.0, 1.0)
                let card = Pal.premul(self.bg_color) * inside
                    + Pal.premul(self.stroke_color) * (outside - inside)
                let shadow = vec4(0.0, 0.0, 0.0, shadow_a) * (1.0 - outside)
                return card + shadow
            }
        }

        draw_cell +: {
            primary_bg: uniform(p.primary)
            range_bg: uniform(p.secondary)
            hover_bg: uniform(p.ghost_hover)
            ring_color: uniform(p.ring)
            pixel: fn() {
                let sdf = Sdf2d.viewport(self.pos * self.rect_size)
                sdf.box(1.0, 1.0, self.rect_size.x - 2.0, self.rect_size.y - 2.0, 7.0)
                if self.selected > 0.5 {
                    sdf.fill(self.primary_bg)
                } else if self.in_range > 0.5 {
                    sdf.fill(self.range_bg)
                } else if self.hovered > 0.5 && self.disabled < 0.5 {
                    sdf.fill(self.hover_bg)
                }
                if self.focused > 0.5 {
                    sdf.box(1.5, 1.5, self.rect_size.x - 3.0, self.rect_size.y - 3.0, 6.5)
                    sdf.stroke(self.ring_color, 1.5)
                }
                return sdf.result
            }
        }

        draw_title +: {
            color: p.foreground
            text_style: theme.font_bold {
                font_size: 10.2
            }
        }

        draw_weekday +: {
            color: p.muted
            text_style: theme.font_regular {
                font_size: 9.0
            }
        }

        draw_day +: {
            color: p.foreground
            text_style: theme.font_regular {
                font_size: 9.8
            }
        }

        draw_selected_day +: {
            color: p.primary_ink
            text_style: theme.font_bold {
                font_size: 9.8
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
                a11y_name: "Date input"
                empty_text: "YYYY-MM-DD"
            }
            range_sep := mod.kit.KitLabelMuted{
                visible: false
                text: "->"
            }
            end_input := mod.kit.KitTextInput{
                visible: false
                width: Fill
                a11y_name: "End date input"
                empty_text: "YYYY-MM-DD"
            }
            trigger_btn := mod.kit.KitIconButtonOutline{
                width: 32.0
                height: 32.0
                draw_bg.border_radius: 10.0
                a11y_name: "Open calendar"
                draw_icon.svg: mod.kit.icons.calendar
            }
        }

        caption_lbl := mod.kit.KitLabelCaption{
            visible: false
            width: Fill
            text: ""
        }
    }

    mod.kit.KitDateRangePicker = mod.kit.KitDatePicker{
        range_mode: true
    }
}

#[derive(Script, ScriptHook)]
#[repr(C)]
pub struct DrawKitDatePopupCard {
    #[deref]
    draw_super: DrawQuad,
}

#[derive(Script, ScriptHook)]
#[repr(C)]
pub struct DrawKitDateCell {
    #[deref]
    draw_super: DrawQuad,
    #[live]
    selected: f32,
    #[live]
    in_range: f32,
    #[live]
    focused: f32,
    #[live]
    hovered: f32,
    #[live]
    disabled: f32,
}

#[derive(Script, WidgetRef, WidgetSet, WidgetRegister)]
pub struct KitDatePicker {
    #[source]
    source: ScriptObjectRef,
    #[deref]
    view: View,

    #[live]
    draw_backdrop: DrawQuad,
    #[live]
    draw_popup: DrawKitDatePopupCard,
    #[live]
    draw_cell: DrawKitDateCell,
    #[live]
    draw_title: DrawText,
    #[live]
    draw_weekday: DrawText,
    #[live]
    draw_day: DrawText,
    #[live]
    draw_selected_day: DrawText,

    #[live(true)]
    pub enabled: bool,
    #[live(false)]
    pub required: bool,
    #[live(true)]
    pub allow_empty: bool,
    #[live(false)]
    pub range_mode: bool,
    #[live(false)]
    pub monday_first: bool,
    #[live]
    pub label: String,
    #[live]
    pub description: String,
    #[live]
    pub placeholder: String,
    #[live]
    pub end_placeholder: String,
    #[live]
    pub value_iso: String,
    #[live]
    pub end_value_iso: String,

    #[rust]
    state: DatePickerState,
    #[rust]
    draw_list: Option<DrawList2d>,
    #[rust]
    seeded: bool,
    #[rust]
    runtime_enabled: bool,
    #[rust]
    runtime_required: bool,
    #[rust]
    runtime_allow_empty: bool,
    #[rust]
    runtime_range_mode: bool,
    #[rust]
    runtime_monday_first: bool,
    #[rust]
    locked: bool,
    #[rust]
    overlay_dirty: bool,
    #[rust]
    pending_range_start: Option<CalendarDate>,
    #[rust]
    hovered_date: Option<CalendarDate>,
    #[rust]
    popup_rect: Rect,
    #[rust]
    prev_btn_rect: Rect,
    #[rust]
    next_btn_rect: Rect,
    #[rust]
    cell_rects: Vec<(CalendarGridCell, Rect)>,
    #[rust]
    opener: CapturedOpener,
    #[rust]
    last_pass_id: Option<DrawPassId>,
}

impl ScriptHook for KitDatePicker {
    fn on_after_new(&mut self, vm: &mut ScriptVm) {
        self.draw_list = Some(DrawList2d::script_new(vm));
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
            self.runtime_range_mode = self.range_mode;
            self.runtime_monday_first = self.monday_first;

            self.state.set_allow_empty(self.runtime_allow_empty);
            self.state.set_week_start(if self.monday_first {
                WeekStart::Monday
            } else {
                WeekStart::Sunday
            });
            self.state
                .set_range_mode(self.range_mode, DateRangeCrossPolicy::RejectCrossed);
            if !self.value_iso.trim().is_empty() {
                if let Ok(d) = CalendarDate::parse_with(&self.value_iso, DateDisplayFormat::IsoYmd)
                {
                    if self.range_mode && !self.end_value_iso.trim().is_empty() {
                        if let Ok(e) =
                            CalendarDate::parse_with(&self.end_value_iso, DateDisplayFormat::IsoYmd)
                        {
                            self.state.set_committed_range_silent(Some(DateRangeValue {
                                start: d,
                                end: e,
                            }));
                        } else {
                            self.state.set_committed_silent(Some(d));
                        }
                    } else {
                        self.state.set_committed_silent(Some(d));
                    }
                }
            }
            self.sync_inputs_from_state(cx);
        } else if apply.is_reload() {
            self.enabled = self.runtime_enabled;
            self.required = self.runtime_required;
            self.allow_empty = self.runtime_allow_empty;
            self.range_mode = self.runtime_range_mode;
            self.monday_first = self.runtime_monday_first;
        } else {
            self.runtime_enabled = self.enabled;
            self.runtime_required = self.required;
            self.runtime_allow_empty = self.allow_empty && !self.required;
            self.runtime_range_mode = self.range_mode;
            self.runtime_monday_first = self.monday_first;
            self.state.set_allow_empty(self.runtime_allow_empty);
            self.state.set_week_start(if self.monday_first {
                WeekStart::Monday
            } else {
                WeekStart::Sunday
            });
        }
        self.sync_chrome(cx);
    }
}

impl Drop for KitDatePicker {
    fn drop(&mut self) {
        self.locked = false;
    }
}

impl WidgetNode for KitDatePicker {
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
        if !visible && self.state.is_popup_open() {
            self.close_popup(cx, false);
        }
        self.view.set_visible(cx, visible);
    }

    fn redraw(&mut self, cx: &mut Cx) {
        if let Some(dl) = &self.draw_list {
            dl.redraw(cx);
        }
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

impl KitDatePicker {
    pub fn enabled(&self) -> bool {
        self.enabled
    }

    pub fn state(&self) -> &DatePickerState {
        &self.state
    }

    pub fn committed(&self) -> Option<CalendarDate> {
        self.state.committed()
    }

    pub fn committed_range(&self) -> Option<DateRangeValue> {
        self.state.committed_range()
    }

    pub fn is_popup_open(&self) -> bool {
        self.state.is_popup_open()
    }

    pub fn input(&self, cx: &mut Cx) -> crate::components::text_input::KitTextInputRef {
        self.view.kit_text_input(cx, ids!(control_row.input))
    }

    pub fn set_enabled(&mut self, cx: &mut Cx, enabled: bool) {
        self.enabled = enabled;
        self.runtime_enabled = enabled;
        if !enabled && self.state.is_popup_open() {
            self.close_popup(cx, false);
        }
        self.sync_chrome(cx);
        self.redraw(cx);
    }

    pub fn set_date(&mut self, cx: &mut Cx, date: Option<CalendarDate>) {
        self.pending_range_start = None;
        self.state.set_committed_silent(date);
        self.sync_inputs_from_state(cx);
        self.sync_chrome(cx);
        self.redraw(cx);
    }

    pub fn set_range(
        &mut self,
        cx: &mut Cx,
        range: Option<DateRangeValue>,
        cross_policy: DateRangeCrossPolicy,
    ) {
        self.range_mode = true;
        self.runtime_range_mode = true;
        self.pending_range_start = None;
        self.state.set_range_mode(true, cross_policy);
        self.state.set_committed_range_silent(range);
        self.sync_inputs_from_state(cx);
        self.sync_chrome(cx);
        self.redraw(cx);
    }

    pub fn set_week_start(&mut self, cx: &mut Cx, week_start: WeekStart) {
        self.monday_first = week_start == WeekStart::Monday;
        self.runtime_monday_first = self.monday_first;
        self.state.set_week_start(week_start);
        self.redraw(cx);
    }

    pub fn set_display_format(&mut self, cx: &mut Cx, fmt_kind: DateDisplayFormat) {
        self.state.set_display_format(fmt_kind);
        self.sync_inputs_from_state(cx);
        self.sync_chrome(cx);
        self.redraw(cx);
    }

    pub fn set_bounds(
        &mut self,
        cx: &mut Cx,
        min_date: Option<CalendarDate>,
        max_date: Option<CalendarDate>,
    ) {
        self.state.set_bounds(min_date, max_date);
        self.redraw(cx);
    }

    pub fn set_disabled_dates<I: IntoIterator<Item = CalendarDate>>(
        &mut self,
        cx: &mut Cx,
        dates: I,
    ) {
        self.state.set_disabled_dates(dates);
        self.redraw(cx);
    }

    pub fn open_popup(&mut self, cx: &mut Cx) {
        if !self.enabled || self.state.is_popup_open() {
            return;
        }
        self.opener = CapturedOpener::capture(cx);
        self.pending_range_start = None;
        self.state.open_popup();
        self.overlay_dirty = true;
        self.redraw(cx);
        cx.redraw_all();
    }

    pub fn close_popup(&mut self, cx: &mut Cx, restore_focus: bool) {
        if !self.state.is_popup_open() {
            return;
        }
        self.state.close_popup();
        self.pending_range_start = None;
        self.hovered_date = None;
        if std::mem::take(&mut self.locked) {
            cx.sweep_unlock(self.draw_backdrop.area());
        }
        if restore_focus {
            let mut opener = std::mem::take(&mut self.opener);
            opener.restore(cx);
        }
        self.redraw(cx);
        cx.redraw_all();
    }

    pub fn page_months(&mut self, cx: &mut Cx, delta_months: i32) -> CalendarDate {
        let next = self.state.page_months(delta_months);
        self.redraw(cx);
        next
    }

    fn sync_inputs_from_state(&self, cx: &mut Cx) {
        let _ = self
            .view
            .kit_text_input(cx, ids!(control_row.input))
            .sync_external_text(cx, self.state.draft_text());
        if self.range_mode {
            let _ = self
                .view
                .kit_text_input(cx, ids!(control_row.end_input))
                .sync_external_text(cx, self.state.range_end_draft_text());
        }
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
        let invalid = self.state.last_error().is_some();
        inp.set_invalid(cx, invalid);

        self.view
            .widget(cx, ids!(control_row.range_sep))
            .set_visible(cx, self.range_mode);
        self.view
            .widget(cx, ids!(control_row.end_input))
            .set_visible(cx, self.range_mode);
        if self.range_mode {
            let end_inp = self.view.kit_text_input(cx, ids!(control_row.end_input));
            end_inp.set_enabled(cx, self.enabled);
            end_inp.set_invalid(cx, invalid);
        }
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

    fn take_lock(&mut self, cx: &mut Cx) {
        let area = self.draw_backdrop.area();
        if self.state.is_popup_open() && !self.locked && area.is_valid(cx) {
            cx.sweep_lock(area);
            self.locked = true;
        }
    }

    fn activate_calendar_date(&mut self, cx: &mut Cx, date: CalendarDate) {
        if self.range_mode {
            if let Some(start) = self.pending_range_start.take() {
                match self.state.commit_range(start, date) {
                    Ok(range) => {
                        self.sync_inputs_from_state(cx);
                        self.sync_chrome(cx);
                        if std::mem::take(&mut self.locked) {
                            cx.sweep_unlock(self.draw_backdrop.area());
                        }
                        let mut opener = std::mem::take(&mut self.opener);
                        opener.restore(cx);
                        cx.widget_action(
                            self.widget_uid(),
                            KitDatePickerAction::RangeCommitted(range),
                        );
                        cx.redraw_all();
                    }
                    Err(err) => {
                        self.sync_chrome(cx);
                        cx.widget_action(self.widget_uid(), KitDatePickerAction::Rejected(err));
                        self.redraw(cx);
                    }
                }
            } else {
                match self.state.validate_date(date) {
                    Ok(valid_start) => {
                        self.pending_range_start = Some(valid_start);
                        self.redraw(cx);
                    }
                    Err(err) => {
                        self.sync_chrome(cx);
                        cx.widget_action(self.widget_uid(), KitDatePickerAction::Rejected(err));
                        self.redraw(cx);
                    }
                }
            }
        } else {
            match self.state.commit_date(date) {
                Ok(valid) => {
                    self.sync_inputs_from_state(cx);
                    self.sync_chrome(cx);
                    if std::mem::take(&mut self.locked) {
                        cx.sweep_unlock(self.draw_backdrop.area());
                    }
                    let mut opener = std::mem::take(&mut self.opener);
                    opener.restore(cx);
                    cx.widget_action(
                        self.widget_uid(),
                        KitDatePickerAction::Committed(Some(valid)),
                    );
                    cx.redraw_all();
                }
                Err(err) => {
                    self.sync_chrome(cx);
                    cx.widget_action(self.widget_uid(), KitDatePickerAction::Rejected(err));
                    self.redraw(cx);
                }
            }
        }
    }

    pub fn submit_typed_draft(&mut self, cx: &mut Cx) {
        let start_t = self.view.kit_text_input(cx, ids!(control_row.input)).text();
        self.state.set_draft_text(start_t);
        if self.range_mode {
            let end_t = self
                .view
                .kit_text_input(cx, ids!(control_row.end_input))
                .text();
            self.state.set_range_end_draft_text(end_t);
        }
        match self.state.commit_draft_text() {
            Ok(opt_d) => {
                self.sync_inputs_from_state(cx);
                self.sync_chrome(cx);
                if self.range_mode {
                    if let Some(r) = self.state.committed_range() {
                        cx.widget_action(self.widget_uid(), KitDatePickerAction::RangeCommitted(r));
                    } else {
                        cx.widget_action(self.widget_uid(), KitDatePickerAction::Committed(opt_d));
                    }
                } else {
                    cx.widget_action(self.widget_uid(), KitDatePickerAction::Committed(opt_d));
                }
                self.redraw(cx);
            }
            Err(err) => {
                self.sync_chrome(cx);
                cx.widget_action(self.widget_uid(), KitDatePickerAction::Rejected(err));
                self.redraw(cx);
            }
        }
    }
}

impl Widget for KitDatePicker {
    fn semantics(&self, _cx: &Cx, node: &mut a11y_tree::Node) {
        node.role = a11y_tree::Role::Group;
        let name = if !self.label.is_empty() {
            self.label.as_str()
        } else {
            "Date picker"
        };
        makepad_platform::a11y::set_string(&mut node.name, name);
        node.states.set(a11y_tree::States::DISABLED, !self.enabled);
        node.states
            .set(a11y_tree::States::EXPANDED, self.state.is_popup_open());
        node.states.set(
            a11y_tree::States::INVALID,
            self.state.last_error().is_some(),
        );
    }

    fn handle_event(&mut self, cx: &mut Cx, event: &Event, scope: &mut Scope) {
        if !self.enabled {
            return;
        }
        let inp = self.view.kit_text_input(cx, ids!(control_row.input));
        let end_inp = self.view.kit_text_input(cx, ids!(control_row.end_input));
        let composing = inp.is_composing() || (self.range_mode && end_inp.is_composing());

        // 1. Open popup keyboard handling & layered Escape:
        if self.state.is_popup_open() {
            if let Event::KeyDown(ke) = event {
                if !composing {
                    match ke.key_code {
                        KeyCode::Escape if !ke.is_repeat => {
                            let _ = crate::components::host::KitHost::claim_dialog_escape(
                                cx,
                                self.last_pass_id,
                            );
                            let _ = claim_escape(cx);
                            self.state.cancel_and_restore();
                            self.pending_range_start = None;
                            self.sync_inputs_from_state(cx);
                            self.sync_chrome(cx);
                            if std::mem::take(&mut self.locked) {
                                cx.sweep_unlock(self.draw_backdrop.area());
                            }
                            let mut opener = std::mem::take(&mut self.opener);
                            opener.restore(cx);
                            cx.widget_action(self.widget_uid(), KitDatePickerAction::Cancelled);
                            cx.redraw_all();
                            return;
                        }
                        KeyCode::ArrowLeft => {
                            self.state.move_cursor_days(-1);
                            self.redraw(cx);
                            return;
                        }
                        KeyCode::ArrowRight => {
                            self.state.move_cursor_days(1);
                            self.redraw(cx);
                            return;
                        }
                        KeyCode::ArrowUp => {
                            self.state.move_cursor_days(-7);
                            self.redraw(cx);
                            return;
                        }
                        KeyCode::ArrowDown => {
                            self.state.move_cursor_days(7);
                            self.redraw(cx);
                            return;
                        }
                        KeyCode::PageUp => {
                            self.state
                                .page_months(if ke.modifiers.shift { -12 } else { -1 });
                            self.redraw(cx);
                            return;
                        }
                        KeyCode::PageDown => {
                            self.state
                                .page_months(if ke.modifiers.shift { 12 } else { 1 });
                            self.redraw(cx);
                            return;
                        }
                        KeyCode::Home => {
                            self.state.move_cursor_to_week_edge(false);
                            self.redraw(cx);
                            return;
                        }
                        KeyCode::End => {
                            self.state.move_cursor_to_week_edge(true);
                            self.redraw(cx);
                            return;
                        }
                        KeyCode::ReturnKey | KeyCode::NumpadEnter | KeyCode::Space
                            if !ke.is_repeat =>
                        {
                            let cursor = self.state.focused_cursor();
                            self.activate_calendar_date(cx, cursor);
                            return;
                        }
                        _ => {}
                    }
                }
            }

            // Pointer hits on floating calendar popup & click-away backdrop:
            match event.hits(cx, self.draw_backdrop.area()) {
                Hit::FingerHoverIn(fe) | Hit::FingerHoverOver(fe) => {
                    let next_hover = self
                        .cell_rects
                        .iter()
                        .find(|(_, r)| r.contains(fe.abs))
                        .map(|(c, _)| c.date);
                    if self.hovered_date != next_hover {
                        self.hovered_date = next_hover;
                        self.redraw(cx);
                    }
                }
                Hit::FingerHoverOut(_) => {
                    if self.hovered_date.take().is_some() {
                        self.redraw(cx);
                    }
                }
                Hit::FingerDown(fe) if fe.is_primary_hit() => {
                    if !self.popup_rect.contains(fe.abs) {
                        self.close_popup(cx, true);
                        return;
                    }
                    if self.prev_btn_rect.contains(fe.abs) {
                        self.state.page_months(-1);
                        self.redraw(cx);
                        return;
                    }
                    if self.next_btn_rect.contains(fe.abs) {
                        self.state.page_months(1);
                        self.redraw(cx);
                        return;
                    }
                    if let Some((cell, _)) =
                        self.cell_rects.iter().find(|(_, r)| r.contains(fe.abs))
                    {
                        let clicked_date = cell.date;
                        self.activate_calendar_date(cx, clicked_date);
                        return;
                    }
                }
                _ => {}
            }
        } else if let Event::KeyDown(ke) = event {
            // Escape while focused inside draft input restores committed text & clears error:
            if ke.key_code == KeyCode::Escape
                && !ke.is_repeat
                && !composing
                && (inp.focused(cx) || (self.range_mode && end_inp.focused(cx)))
                && (self.state.last_error().is_some()
                    || inp.text()
                        != self
                            .state
                            .committed()
                            .map(|d| d.format_with(self.state.display_format()))
                            .unwrap_or_default())
            {
                let _ = claim_escape(cx);
                self.state.cancel_and_restore();
                self.sync_inputs_from_state(cx);
                self.sync_chrome(cx);
                cx.widget_action(self.widget_uid(), KitDatePickerAction::Cancelled);
                self.redraw(cx);
                return;
            }
        }

        let lifted = if self.state.is_popup_open() {
            lift_sweep_lock_for_area(cx, self.draw_backdrop.area(), &mut self.locked)
        } else {
            None
        };

        let inner_actions = cx.capture_actions(|cx| {
            self.view.handle_event(cx, event, scope);
        });

        let trig_clicked = self
            .view
            .button(cx, ids!(control_row.trigger_btn))
            .clicked(&inner_actions);
        let draft_changed = self
            .view
            .kit_text_input(cx, ids!(control_row.input))
            .changed(&inner_actions);
        let end_changed = if self.range_mode {
            self.view
                .kit_text_input(cx, ids!(control_row.end_input))
                .changed(&inner_actions)
        } else {
            None
        };
        let returned = self
            .view
            .kit_text_input(cx, ids!(control_row.input))
            .returned(&inner_actions)
            .is_some()
            || (self.range_mode
                && self
                    .view
                    .kit_text_input(cx, ids!(control_row.end_input))
                    .returned(&inner_actions)
                    .is_some());

        cx.extend_actions(inner_actions);
        restore_sweep_lock_for_area(
            cx,
            self.draw_backdrop.area(),
            self.state.is_popup_open(),
            lifted,
        );

        if let Some(txt) = draft_changed {
            self.state.set_draft_text(txt);
        }
        if let Some(txt) = end_changed {
            self.state.set_range_end_draft_text(txt);
        }
        if trig_clicked {
            if self.state.is_popup_open() {
                self.close_popup(cx, true);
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
        let pass_id = cx.inside_pass().then(|| cx.current_pass_id());
        self.last_pass_id = pass_id.or_else(|| pass_id_for_area(cx.cx, self.view.area()));

        let _ = self.view.draw_walk(cx, scope, walk);

        let Some(mut draw_list) = self.draw_list.take() else {
            return DrawStep::done();
        };

        let pass_size = {
            let s = cx.current_pass_size();
            if s.x > 0.0 && s.y > 0.0 {
                s
            } else {
                dvec2(800.0, 600.0)
            }
        };

        if !self.state.is_popup_open() {
            if self.overlay_dirty {
                self.overlay_dirty = false;
                if cx.has_overlay() {
                    draw_list.begin_popup_overlay(cx);
                } else {
                    draw_list.begin_always(cx);
                }
                cx.begin_root_turtle(pass_size, Layout::default());
                cx.end_pass_sized_turtle();
                draw_list.end(cx);
            }
            self.draw_list = Some(draw_list);
            return DrawStep::done();
        }

        self.overlay_dirty = true;
        let anchor_area = self.view.widget(cx.cx, ids!(control_row)).area();
        let anchor_rect = KitHost::resolved_area_rect(cx.cx, anchor_area)
            .unwrap_or_else(|| anchor_area.rect(cx.cx));

        let popup_w = PK.calendar_width_px;
        let popup_h = 266.0;
        let placed = place_anchored_overlay(
            anchor_rect,
            dvec2(popup_w, popup_h),
            pass_size,
            8.0,
            4.0,
            Placement::new(Side::Bottom, PlaceAlign::Start),
            false,
        );
        self.popup_rect = placed.rect;

        if cx.has_overlay() {
            draw_list.begin_popup_overlay(cx);
        } else {
            draw_list.begin_always(cx);
        }
        cx.begin_root_turtle(pass_size, Layout::default());

        self.draw_backdrop.draw_abs(
            cx,
            Rect {
                pos: dvec2(0.0, 0.0),
                size: pass_size,
            },
        );
        self.draw_popup.draw_abs(cx, self.popup_rect);

        let p0 = self.popup_rect.pos;
        let pad = 12.0;

        // Month navigation header (`‹   Month YYYY   ›`):
        self.prev_btn_rect = Rect {
            pos: dvec2(p0.x + pad, p0.y + 10.0),
            size: dvec2(26.0, 26.0),
        };
        self.next_btn_rect = Rect {
            pos: dvec2(p0.x + popup_w - pad - 26.0, p0.y + 10.0),
            size: dvec2(26.0, 26.0),
        };
        self.draw_cell.selected = 0.0;
        self.draw_cell.in_range = 0.0;
        self.draw_cell.focused = 0.0;
        self.draw_cell.hovered = 1.0;
        self.draw_cell.disabled = 0.0;
        self.draw_cell.draw_abs(cx, self.prev_btn_rect);
        self.draw_cell.draw_abs(cx, self.next_btn_rect);

        let (vy, vm) = self.state.visible_year_month();
        let header_title = format!("{} {:04}", CalendarDate::month_name(vm), vy);
        self.draw_title
            .draw_abs(cx, dvec2(p0.x + pad + 44.0, p0.y + 16.0), &header_title);
        self.draw_title.draw_abs(
            cx,
            dvec2(
                self.prev_btn_rect.pos.x + 9.0,
                self.prev_btn_rect.pos.y + 5.0,
            ),
            "<",
        );
        self.draw_title.draw_abs(
            cx,
            dvec2(
                self.next_btn_rect.pos.x + 9.0,
                self.next_btn_rect.pos.y + 5.0,
            ),
            ">",
        );

        // Weekday column headers:
        let cell_w = (popup_w - pad * 2.0) / 7.0;
        let headers = self.state.week_start().headers();
        for (col, h_lbl) in headers.iter().enumerate() {
            let hx = p0.x + pad + (col as f64) * cell_w + 9.0;
            self.draw_weekday
                .draw_abs(cx, dvec2(hx, p0.y + 46.0), h_lbl);
        }

        // 6×7 Calendar day grid:
        let grid = self.state.build_month_grid();
        self.cell_rects.clear();
        self.cell_rects.reserve(42);
        let grid_top = p0.y + 66.0;
        let cell_h = 31.0;
        let base_day_color = self.draw_day.color;
        let muted_day_color = self.draw_weekday.color;

        for (idx, cell) in grid.iter().copied().enumerate() {
            let row = idx / 7;
            let col = idx % 7;
            let r = Rect {
                pos: dvec2(
                    p0.x + pad + (col as f64) * cell_w,
                    grid_top + (row as f64) * cell_h,
                ),
                size: dvec2(cell_w, cell_h),
            };
            let is_pending_start = self.pending_range_start == Some(cell.date);
            let sel = cell.is_selected || is_pending_start;
            self.draw_cell.selected = if sel { 1.0 } else { 0.0 };
            self.draw_cell.in_range = if cell.is_in_range && !sel { 1.0 } else { 0.0 };
            self.draw_cell.focused = if cell.is_focused { 1.0 } else { 0.0 };
            self.draw_cell.hovered = if self.hovered_date == Some(cell.date) {
                1.0
            } else {
                0.0
            };
            self.draw_cell.disabled = if cell.is_disabled { 1.0 } else { 0.0 };
            self.draw_cell.draw_abs(cx, r);

            let day_str = format!("{}", cell.date.day);
            let tx = if cell.date.day >= 10 {
                r.pos.x + (cell_w - 14.0) * 0.5
            } else {
                r.pos.x + (cell_w - 7.5) * 0.5
            };
            if sel {
                self.draw_selected_day
                    .draw_abs(cx, dvec2(tx, r.pos.y + 8.5), &day_str);
            } else {
                self.draw_day.color = if !cell.in_visible_month || cell.is_disabled {
                    vec4(
                        muted_day_color.x,
                        muted_day_color.y,
                        muted_day_color.z,
                        0.55,
                    )
                } else {
                    base_day_color
                };
                self.draw_day
                    .draw_abs(cx, dvec2(tx, r.pos.y + 8.5), &day_str);
            }

            self.cell_rects.push((cell, r));
        }
        self.draw_day.color = base_day_color;

        cx.end_pass_sized_turtle();
        draw_list.end(cx);
        self.draw_list = Some(draw_list);
        self.take_lock(cx.cx);

        DrawStep::done()
    }
}

impl KitDatePickerRef {
    pub fn committed(&self) -> Option<CalendarDate> {
        self.borrow().and_then(|w| w.committed())
    }

    pub fn committed_range(&self) -> Option<DateRangeValue> {
        self.borrow().and_then(|w| w.committed_range())
    }

    pub fn is_popup_open(&self) -> bool {
        self.borrow().is_some_and(|w| w.is_popup_open())
    }

    pub fn set_enabled(&self, cx: &mut Cx, enabled: bool) {
        if let Some(mut w) = self.borrow_mut() {
            w.set_enabled(cx, enabled);
        }
    }

    pub fn set_date(&self, cx: &mut Cx, date: Option<CalendarDate>) {
        if let Some(mut w) = self.borrow_mut() {
            w.set_date(cx, date);
        }
    }

    pub fn set_range(
        &self,
        cx: &mut Cx,
        range: Option<DateRangeValue>,
        cross_policy: DateRangeCrossPolicy,
    ) {
        if let Some(mut w) = self.borrow_mut() {
            w.set_range(cx, range, cross_policy);
        }
    }

    pub fn set_week_start(&self, cx: &mut Cx, week_start: WeekStart) {
        if let Some(mut w) = self.borrow_mut() {
            w.set_week_start(cx, week_start);
        }
    }

    pub fn set_display_format(&self, cx: &mut Cx, fmt_kind: DateDisplayFormat) {
        if let Some(mut w) = self.borrow_mut() {
            w.set_display_format(cx, fmt_kind);
        }
    }

    pub fn set_bounds(
        &self,
        cx: &mut Cx,
        min_date: Option<CalendarDate>,
        max_date: Option<CalendarDate>,
    ) {
        if let Some(mut w) = self.borrow_mut() {
            w.set_bounds(cx, min_date, max_date);
        }
    }

    pub fn set_disabled_dates<I: IntoIterator<Item = CalendarDate>>(&self, cx: &mut Cx, dates: I) {
        if let Some(mut w) = self.borrow_mut() {
            w.set_disabled_dates(cx, dates);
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

    pub fn page_months(&self, cx: &mut Cx, delta_months: i32) -> Option<CalendarDate> {
        self.borrow_mut()
            .map(|mut w| w.page_months(cx, delta_months))
    }

    pub fn submit_typed_draft(&self, cx: &mut Cx) {
        if let Some(mut w) = self.borrow_mut() {
            w.submit_typed_draft(cx);
        }
    }

    pub fn date_committed(&self, actions: &Actions) -> Option<Option<CalendarDate>> {
        for act in actions.filter_widget_actions(self.widget_uid()) {
            if let KitDatePickerAction::Committed(d) = act.cast() {
                return Some(d);
            }
        }
        None
    }

    pub fn range_committed(&self, actions: &Actions) -> Option<DateRangeValue> {
        for act in actions.filter_widget_actions(self.widget_uid()) {
            if let KitDatePickerAction::RangeCommitted(r) = act.cast() {
                return Some(r);
            }
        }
        None
    }

    pub fn rejected(&self, actions: &Actions) -> Option<DateValidationError> {
        for act in actions.filter_widget_actions(self.widget_uid()) {
            if let KitDatePickerAction::Rejected(e) = act.cast() {
                return Some(e);
            }
        }
        None
    }

    pub fn cancelled(&self, actions: &Actions) -> bool {
        actions
            .filter_widget_actions(self.widget_uid())
            .any(|a| matches!(a.cast(), KitDatePickerAction::Cancelled))
    }
}
