//! Calendar date & date-range picker (`K-051 KitDatePicker`) aligned with `shadcn/ui Base`.
//!
//! Uses pure civil `CalendarDate` values (`2024-02-29` valid, `2025-02-29` invalid, month-end
//! clamping `Jan 31 -> Feb 28/29`, zero timezone day shifts), separates editable text draft from
//! committed date(s), supports host `WeekStart`, `DateDisplayFormat`, `min_date`/`max_date`,
//! `disabled_dates`, `DateRangeCrossPolicy`, full keyboard 6×7 calendar grid navigation, layered
//! `Escape` rollback, post-layout `AnchoredPopupController` tracking, and `CapturedOpener` focus
//! restoration.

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
        }

        draw_cell +: {
            open_t: 1.0
            primary_bg: uniform(p.primary)
            range_bg: uniform(p.secondary)
            hover_bg: uniform(p.popover_hover)
            outline_stroke: uniform(p.popover_stroke)
            chevron_color: uniform(p.foreground)
            ring_color: uniform(p.ring)
            pixel: fn() {
                let sdf = Sdf2d.viewport(self.pos * self.rect_size)
                sdf.box(1.0, 1.0, self.rect_size.x - 2.0, self.rect_size.y - 2.0, 7.0)
                if self.selected > 0.5 {
                    sdf.fill(vec4(self.primary_bg.rgb, self.primary_bg.a * self.open_t))
                } else if self.in_range > 0.5 {
                    sdf.fill(vec4(self.range_bg.rgb, self.range_bg.a * self.open_t))
                } else if self.hovered > 0.5 && self.disabled < 0.5 {
                    sdf.fill(vec4(self.hover_bg.rgb, self.hover_bg.a * self.open_t))
                }
                if abs(self.nav_dir) > 0.5 {
                    sdf.stroke(vec4(self.outline_stroke.rgb, self.outline_stroke.a * self.open_t), 1.0)
                    let cx = self.rect_size.x * 0.5
                    let cy = self.rect_size.y * 0.5
                    if self.nav_dir < 0.0 {
                        sdf.move_to(cx + 1.8, cy - 4.0)
                        sdf.line_to(cx - 2.2, cy)
                        sdf.line_to(cx + 1.8, cy + 4.0)
                    } else {
                        sdf.move_to(cx - 1.8, cy - 4.0)
                        sdf.line_to(cx + 2.2, cy)
                        sdf.line_to(cx - 1.8, cy + 4.0)
                    }
                    sdf.stroke(vec4(self.chevron_color.rgb, self.chevron_color.a * self.open_t), 1.5)
                }
                if self.focused > 0.5 {
                    sdf.box(1.5, 1.5, self.rect_size.x - 3.0, self.rect_size.y - 3.0, 6.5)
                    sdf.stroke(vec4(self.ring_color.rgb, self.ring_color.a * self.open_t), 1.5)
                }
                return sdf.result
            }
        }

        draw_title +: {
            ink_centered: false
            color_dither: 0.0
            color: p.foreground
            text_style: mod.kit.semibold{
                font_size: 10.0
                line_spacing: 1.0
            }
        }

        draw_weekday +: {
            ink_centered: false
            color_dither: 0.0
            color: p.muted
            text_style: mod.kit.medium{
                font_size: 9.0
                line_spacing: 1.0
            }
        }

        draw_day +: {
            ink_centered: false
            color_dither: 0.0
            color: p.foreground
            text_style: mod.kit.regular{
                font_size: 9.75
                line_spacing: 1.0
            }
        }

        draw_selected_day +: {
            ink_centered: false
            color_dither: 0.0
            color: p.primary_ink
            text_style: mod.kit.medium{
                font_size: 9.75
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
pub struct DrawKitDateCell {
    #[deref]
    draw_super: DrawQuad,
    #[live(1.0)]
    open_t: f32,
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
    #[live]
    nav_dir: f32,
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
    draw_popup: DrawKitPopupSurface,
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
    runtime_range_mode: bool,
    #[rust]
    runtime_monday_first: bool,
    #[rust]
    pending_range_start: Option<CalendarDate>,
    #[rust]
    hovered_date: Option<CalendarDate>,
    #[rust]
    hovered_nav: Option<i8>,
    #[rust]
    prev_btn_rect: Rect,
    #[rust]
    next_btn_rect: Rect,
    #[rust]
    cell_rects: Vec<(CalendarGridCell, Rect)>,
}

impl ScriptHook for KitDatePicker {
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
        self.popup.redraw(cx);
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
        self.pending_range_start = None;
        self.hovered_date = None;
        self.hovered_nav = None;
        self.state.open_popup();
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
        self.pending_range_start = None;
        self.hovered_date = None;
        self.hovered_nav = None;
        self.popup.close(
            cx,
            self.draw_backdrop.area(),
            restore_focus,
            swallow_until_up,
        );
        self.view.redraw(cx);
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

    fn activate_calendar_date(&mut self, cx: &mut Cx, date: CalendarDate, from_pointer: bool) {
        if self.range_mode {
            if let Some(start) = self.pending_range_start.take() {
                match self.state.commit_range(start, date) {
                    Ok(range) => {
                        self.sync_inputs_from_state(cx);
                        self.sync_chrome(cx);
                        self.hovered_date = None;
                        self.hovered_nav = None;
                        self.popup.close(
                            cx,
                            self.draw_backdrop.area(),
                            !from_pointer,
                            from_pointer,
                        );
                        cx.widget_action(
                            self.widget_uid(),
                            KitDatePickerAction::RangeCommitted(range),
                        );
                        self.view.redraw(cx);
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
                    self.hovered_date = None;
                    self.hovered_nav = None;
                    self.popup
                        .close(cx, self.draw_backdrop.area(), !from_pointer, from_pointer);
                    cx.widget_action(
                        self.widget_uid(),
                        KitDatePickerAction::Committed(Some(valid)),
                    );
                    self.view.redraw(cx);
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
        let end_inp = self.view.kit_text_input(cx, ids!(control_row.end_input));
        let composing = inp.is_composing() || (self.range_mode && end_inp.is_composing());

        if self.state.is_popup_open() {
            if let Event::Scroll(se) = event {
                if self.popup.popup_rect().contains(se.abs) {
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
                            self.pending_range_start = None;
                            self.hovered_date = None;
                            self.hovered_nav = None;
                            self.sync_inputs_from_state(cx);
                            self.sync_chrome(cx);
                            self.popup.close(cx, backdrop_area, true, false);
                            cx.widget_action(self.widget_uid(), KitDatePickerAction::Cancelled);
                            self.view.redraw(cx);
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
                            self.activate_calendar_date(cx, cursor, false);
                            return;
                        }
                        _ => {}
                    }
                }
            }

            // Pointer hits on floating calendar popup & click-away backdrop (using `hits_with_sweep_area`!):
            match self.popup.hits(cx, event, backdrop_area) {
                Hit::FingerHoverIn(fe) | Hit::FingerHoverOver(fe) => {
                    let next_nav = if self.prev_btn_rect.contains(fe.abs) {
                        Some(-1)
                    } else if self.next_btn_rect.contains(fe.abs) {
                        Some(1)
                    } else {
                        None
                    };
                    let next_hover = self
                        .cell_rects
                        .iter()
                        .find(|(c, r)| !c.is_disabled && r.contains(fe.abs))
                        .map(|(c, _)| c.date);
                    if next_nav.is_some() || next_hover.is_some() {
                        cx.set_cursor(MouseCursor::Hand);
                    } else {
                        cx.set_cursor(MouseCursor::Default);
                    }
                    if self.hovered_date != next_hover || self.hovered_nav != next_nav {
                        self.hovered_date = next_hover;
                        self.hovered_nav = next_nav;
                        self.popup.redraw(cx);
                    }
                }
                Hit::FingerHoverOut(_) => {
                    if self.hovered_date.take().is_some() || self.hovered_nav.take().is_some() {
                        self.popup.redraw(cx);
                    }
                }
                Hit::FingerDown(fe) if fe.is_primary_hit() => {
                    if !self.popup.popup_rect().contains(fe.abs) {
                        self.close_popup_inner(cx, false, true);
                        return;
                    }
                    if self.prev_btn_rect.contains(fe.abs) {
                        self.state.page_months(-1);
                        self.popup.redraw(cx);
                        return;
                    }
                    if self.next_btn_rect.contains(fe.abs) {
                        self.state.page_months(1);
                        self.popup.redraw(cx);
                        return;
                    }
                    if let Some((cell, _)) =
                        self.cell_rects.iter().find(|(_, r)| r.contains(fe.abs))
                    {
                        let clicked_date = cell.date;
                        self.activate_calendar_date(cx, clicked_date, true);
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

        if let Some(txt) = draft_changed {
            self.state.set_draft_text(txt);
        }
        if let Some(txt) = end_changed {
            self.state.set_range_end_draft_text(txt);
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

        let anchor_area = self.anchor_area(cx.cx);
        let popup_w = PK.calendar_width_px;
        let popup_h = 266.0;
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

        let p0 = visual_rect.pos;
        let pad = 12.0;

        // Month navigation header (`‹   Month YYYY   ›`):
        self.prev_btn_rect = Rect {
            pos: dvec2(p0.x + pad, p0.y + 10.0),
            size: dvec2(28.0, 28.0),
        };
        self.next_btn_rect = Rect {
            pos: dvec2(p0.x + popup_w - pad - 28.0, p0.y + 10.0),
            size: dvec2(28.0, 28.0),
        };
        self.draw_cell.open_t = open_t;
        self.draw_cell.selected = 0.0;
        self.draw_cell.in_range = 0.0;
        self.draw_cell.focused = 0.0;
        self.draw_cell.disabled = 0.0;
        self.draw_cell.hovered = if self.hovered_nav == Some(-1) {
            1.0
        } else {
            0.0
        };
        self.draw_cell.nav_dir = -1.0;
        self.draw_cell.draw_abs(cx, self.prev_btn_rect);

        self.draw_cell.hovered = if self.hovered_nav == Some(1) {
            1.0
        } else {
            0.0
        };
        self.draw_cell.nav_dir = 1.0;
        self.draw_cell.draw_abs(cx, self.next_btn_rect);
        self.draw_cell.nav_dir = 0.0;

        let (vy, vm) = self.state.visible_year_month();
        let header_title = format!("{} {:04}", CalendarDate::month_name(vm), vy);
        let base_title_col = self.draw_title.color;
        self.draw_title.color = Vec4f {
            w: base_title_col.w * open_t,
            ..base_title_col
        };
        let title_rect = Rect {
            pos: dvec2(p0.x + pad + 32.0, p0.y + 10.0),
            size: dvec2((popup_w - 2.0 * pad - 64.0).max(1.0), 28.0),
        };
        draw_centered_single_line(
            cx,
            &mut self.draw_title,
            title_rect,
            &header_title,
            0.5,
            4.0,
        );
        self.draw_title.color = base_title_col;

        // Weekday column headers:
        let cell_w = (popup_w - pad * 2.0) / 7.0;
        let headers = self.state.week_start().headers();
        let base_weekday_col = self.draw_weekday.color;
        self.draw_weekday.color = Vec4f {
            w: base_weekday_col.w * open_t,
            ..base_weekday_col
        };
        for (col, h_lbl) in headers.iter().enumerate() {
            let h_rect = Rect {
                pos: dvec2(p0.x + pad + (col as f64) * cell_w, p0.y + 42.0),
                size: dvec2(cell_w, 20.0),
            };
            draw_centered_single_line(cx, &mut self.draw_weekday, h_rect, h_lbl, 0.5, 0.0);
        }
        self.draw_weekday.color = base_weekday_col;

        // 6×7 Calendar day grid:
        let grid = self.state.build_month_grid();
        self.cell_rects.clear();
        self.cell_rects.reserve(42);
        let grid_top = p0.y + 66.0;
        let cell_h = 31.0;
        let base_day_color = self.draw_day.color;
        let base_sel_color = self.draw_selected_day.color;
        let muted_day_color = base_weekday_col;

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
            if sel {
                self.draw_selected_day.color = Vec4f {
                    w: base_sel_color.w * open_t,
                    ..base_sel_color
                };
                draw_centered_single_line(cx, &mut self.draw_selected_day, r, &day_str, 0.5, 0.0);
            } else {
                self.draw_day.color = if !cell.in_visible_month || cell.is_disabled {
                    vec4(
                        muted_day_color.x,
                        muted_day_color.y,
                        muted_day_color.z,
                        0.55 * open_t,
                    )
                } else {
                    Vec4f {
                        w: base_day_color.w * open_t,
                        ..base_day_color
                    }
                };
                draw_centered_single_line(cx, &mut self.draw_day, r, &day_str, 0.5, 0.0);
            }

            self.cell_rects.push((cell, r));
        }
        self.draw_day.color = base_day_color;
        self.draw_selected_day.color = base_sel_color;

        let backdrop_area = self.draw_backdrop.area();
        self.popup.end_draw_popup(cx, draw_list, backdrop_area);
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
