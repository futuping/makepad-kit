//! Standalone `shadcn/ui Base` inline Calendar (`KitCalendar` & `KitCalendarRange`, `pickers`
//! feature), backed by `makepad_kit_model::DatePickerState` and pure civil `CalendarDate` math
//! (leap-year safe, zero timezone drift, single & range modes, min/max bounds, `WeekStart`,
//! keyboard arrow day navigation, and zero-echo programmatic setters).

use crate::{
    components::{code_block::DrawKitEuclideanBox, host::resolved_area_rect},
    makepad_widgets::{makepad_draw::DrawSvg, makepad_platform::a11y as platform_a11y, *},
    navigation,
};
pub use makepad_kit_model::{
    CalendarDate, CalendarGridCell, DatePickerState, DateRangeCrossPolicy, DateRangeValue,
    WeekStart, Weekday,
};

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum KitCalendarAction {
    #[default]
    None,
    Selected(CalendarDate),
    RangePartial(CalendarDate),
    RangeChanged(DateRangeValue),
}

const MONTH_NAMES: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];

script_mod! {
    use mod.prelude.widgets_internal.*
    use mod.widgets.*
    let p = mod.kit.palette

    mod.kit.KitCalendarBase = #(KitCalendar::register_widget(vm))
    mod.kit.KitCalendar = set_type_default() do mod.kit.KitCalendarBase{
        width: 276.0
        height: Fit
        clip_x: false
        clip_y: false
        range_mode: false
        monday_first: false
        enabled: true
        primary_bg: p.primary
        primary_ink: p.primary_ink
        range_bg: p.secondary
        hover_bg: p.ghost_hover
        today_border: p.outline_stroke
        fg_color: p.foreground
        muted_color: p.muted
        ring_color: p.halo
        draw_card +: {
            color: p.card
            border_color: p.card_stroke
            border_size: 1.0
            border_radius: 14.0
            top_stage_mode: 0.0
        }
        draw_cell +: {
            color: #0000
            border_color: #0000
            border_size: 0.0
            border_radius: 8.0
            top_stage_mode: 0.0
        }
        draw_prev +: {
            svg: mod.kit.icons.chevron_left
            color: p.foreground
        }
        draw_next +: {
            svg: mod.kit.icons.chevron_right
            color: p.foreground
        }
        draw_title +: {
            color: p.foreground
            text_style: mod.kit.semibold{ font_size: 10.5, line_spacing: 1.0 }
        }
        draw_weekday +: {
            color: p.muted
            text_style: mod.kit.medium{ font_size: 9.0, line_spacing: 1.0 }
        }
        draw_day +: {
            color: p.foreground
            text_style: mod.kit.regular{ font_size: 10.0, line_spacing: 1.0 }
        }
    }

    mod.kit.KitCalendarRange = mod.kit.KitCalendar{
        range_mode: true
    }
}

#[derive(Script, Widget)]
pub struct KitCalendar {
    #[uid]
    uid: WidgetUid,
    #[source]
    source: ScriptObjectRef,
    #[walk]
    walk: Walk,
    #[layout]
    layout: Layout,
    #[live(true)]
    #[visible]
    visible: bool,
    #[live(false)]
    range_mode: bool,
    #[live(false)]
    monday_first: bool,
    #[live(true)]
    enabled: bool,
    #[live]
    primary_bg: Vec4,
    #[live]
    primary_ink: Vec4,
    #[live]
    range_bg: Vec4,
    #[live]
    hover_bg: Vec4,
    #[live]
    today_border: Vec4,
    #[live]
    fg_color: Vec4,
    #[live]
    muted_color: Vec4,
    #[live]
    ring_color: Vec4,
    #[live]
    #[redraw]
    draw_card: DrawKitEuclideanBox,
    #[live]
    draw_cell: DrawKitEuclideanBox,
    #[live]
    draw_prev: DrawSvg,
    #[live]
    draw_next: DrawSvg,
    #[live]
    draw_title: DrawText,
    #[live]
    draw_weekday: DrawText,
    #[live]
    draw_day: DrawText,

    #[rust]
    seeded: bool,
    #[rust]
    runtime_visible: bool,
    #[rust]
    runtime_range_mode: bool,
    #[rust]
    runtime_monday_first: bool,
    #[rust]
    runtime_enabled: bool,
    #[rust]
    view_year: i32,
    #[rust]
    view_month: u8,
    #[rust]
    today: Option<CalendarDate>,
    #[rust]
    selected: Option<CalendarDate>,
    #[rust]
    range_start: Option<CalendarDate>,
    #[rust]
    range_end: Option<CalendarDate>,
    #[rust]
    focused_day: Option<CalendarDate>,
    #[rust]
    min_date: Option<CalendarDate>,
    #[rust]
    max_date: Option<CalendarDate>,
    #[rust]
    drawn_at: DVec2,
    #[rust]
    prev_rect: Rect,
    #[rust]
    next_rect: Rect,
    #[rust]
    cell_rects: Vec<(Rect, CalendarDate, bool)>,
    #[rust]
    hovered_date: Option<CalendarDate>,
    #[rust]
    focus_visible: bool,
}

impl ScriptHook for KitCalendar {
    fn on_after_apply(
        &mut self,
        _vm: &mut ScriptVm,
        apply: &Apply,
        _scope: &mut Scope,
        _value: ScriptValue,
    ) {
        if apply.is_animate() {
            return;
        }
        if !self.seeded && !apply.is_reload() {
            self.seeded = true;
            self.runtime_visible = self.visible;
            self.runtime_range_mode = self.range_mode;
            self.runtime_monday_first = self.monday_first;
            self.runtime_enabled = self.enabled;
            let base = CalendarDate::new_clamped(2027, 1, 15);
            self.today = Some(CalendarDate::new_clamped(2027, 1, 1));
            self.view_year = 2027;
            self.view_month = 1;
            self.focused_day = Some(base);
            if self.range_mode {
                self.range_start = Some(CalendarDate::new_clamped(2027, 1, 10));
                self.range_end = Some(CalendarDate::new_clamped(2027, 1, 18));
            } else {
                self.selected = Some(base);
            }
        } else if apply.is_reload() {
            self.visible = self.runtime_visible;
            self.range_mode = self.runtime_range_mode;
            self.monday_first = self.runtime_monday_first;
            self.enabled = self.runtime_enabled;
        } else {
            self.runtime_visible = self.visible;
            self.runtime_range_mode = self.range_mode;
            self.runtime_monday_first = self.monday_first;
            self.runtime_enabled = self.enabled;
        }
    }
}

impl KitCalendar {
    fn is_date_allowed(&self, d: CalendarDate) -> bool {
        if let Some(lo) = self.min_date {
            if d < lo {
                return false;
            }
        }
        if let Some(hi) = self.max_date {
            if d > hi {
                return false;
            }
        }
        true
    }

    pub fn set_selected_date(&mut self, cx: &mut Cx, date: CalendarDate) {
        self.selected = Some(date);
        self.focused_day = Some(date);
        self.view_year = date.year;
        self.view_month = date.month;
        self.draw_card.redraw(cx);
    }

    pub fn set_monday_first(&mut self, cx: &mut Cx, monday: bool) {
        self.runtime_monday_first = monday;
        self.monday_first = monday;
        self.draw_card.redraw(cx);
    }

    pub fn selected_date(&self) -> Option<CalendarDate> {
        self.selected
    }

    fn step_month(&mut self, cx: &mut Cx, delta: i32) {
        let total = self.view_year * 12 + (self.view_month as i32 - 1) + delta;
        self.view_year = total.div_euclid(12).clamp(1, 9999);
        self.view_month = (total.rem_euclid(12) + 1) as u8;
        self.draw_card.redraw(cx);
    }

    fn activate_date(&mut self, cx: &mut Cx, d: CalendarDate) {
        if !self.enabled || !self.is_date_allowed(d) {
            return;
        }
        self.focused_day = Some(d);
        self.view_year = d.year;
        self.view_month = d.month;
        if self.range_mode {
            match (self.range_start, self.range_end) {
                (None, _) | (Some(_), Some(_)) => {
                    self.range_start = Some(d);
                    self.range_end = None;
                    cx.widget_action(self.uid, KitCalendarAction::RangePartial(d));
                }
                (Some(s), None) => {
                    let (a, b) = if d < s { (d, s) } else { (s, d) };
                    self.range_start = Some(a);
                    self.range_end = Some(b);
                    cx.widget_action(
                        self.uid,
                        KitCalendarAction::RangeChanged(DateRangeValue { start: a, end: b }),
                    );
                }
            }
        } else {
            self.selected = Some(d);
            cx.widget_action(self.uid, KitCalendarAction::Selected(d));
        }
        self.draw_card.redraw(cx);
    }
}

impl Widget for KitCalendar {
    fn semantics(&self, _cx: &Cx, node: &mut a11y_tree::Node) {
        node.role = a11y_tree::Role::Group;
        node.states
            .set(a11y_tree::States::FOCUSABLE, self.enabled && self.visible);
        node.states.set(a11y_tree::States::HIDDEN, !self.visible);
        let m_name = MONTH_NAMES[(self.view_month.saturating_sub(1) as usize).min(11)];
        platform_a11y::set_string(
            &mut node.name,
            &format!("Calendar {m_name} {}", self.view_year),
        );
    }

    fn handle_event(&mut self, cx: &mut Cx, event: &Event, _scope: &mut Scope) {
        if !self.visible {
            return;
        }
        if let Event::KeyFocus(kf) = event {
            let area = self.draw_card.area();
            if kf.focus == area || kf.prev == area {
                self.focus_visible = kf.focus == area && navigation::is_keyboard_modality(cx);
                self.draw_card.redraw(cx);
            }
        }
        if !self.enabled {
            return;
        }
        match event.hits(cx, self.draw_card.area()) {
            Hit::FingerHoverIn(fh) | Hit::FingerHoverOver(fh) => {
                let shift = resolved_area_rect(cx, self.draw_card.area())
                    .map_or(DVec2::default(), |r| r.pos - self.drawn_at);
                let pt = fh.abs - shift;
                let mut next_hov = None;
                if self.prev_rect.contains(pt) || self.next_rect.contains(pt) {
                    cx.set_cursor(MouseCursor::Hand);
                } else {
                    for &(r, d, ok) in &self.cell_rects {
                        if r.contains(pt) && ok {
                            cx.set_cursor(MouseCursor::Hand);
                            next_hov = Some(d);
                            break;
                        }
                    }
                }
                if self.hovered_date != next_hov {
                    self.hovered_date = next_hov;
                    self.draw_card.redraw(cx);
                }
            }
            Hit::FingerHoverOut(_) => {
                if self.hovered_date.take().is_some() {
                    self.draw_card.redraw(cx);
                }
            }
            Hit::FingerDown(fe) if fe.is_primary_hit() => {
                self.focus_visible = false;
                cx.set_key_focus(self.draw_card.area());
            }
            Hit::FingerUp(fe) if fe.is_primary_hit() && fe.is_over => {
                let shift = resolved_area_rect(cx, self.draw_card.area())
                    .map_or(DVec2::default(), |r| r.pos - self.drawn_at);
                let pt = fe.abs - shift;
                if self.prev_rect.contains(pt) {
                    self.step_month(cx, -1);
                } else if self.next_rect.contains(pt) {
                    self.step_month(cx, 1);
                } else {
                    let hit = self
                        .cell_rects
                        .iter()
                        .find(|(r, _, ok)| *ok && r.contains(pt))
                        .map(|(_, d, _)| *d);
                    if let Some(d) = hit {
                        self.activate_date(cx, d);
                    }
                }
            }
            Hit::KeyDown(ke) => {
                let cur = self.focused_day.unwrap_or_else(|| {
                    CalendarDate::new_clamped(self.view_year, self.view_month, 15)
                });
                match ke.key_code {
                    KeyCode::ArrowLeft => {
                        self.focus_visible = true;
                        let next = cur.step_days(-1);
                        self.focused_day = Some(next);
                        self.view_year = next.year;
                        self.view_month = next.month;
                        self.draw_card.redraw(cx);
                    }
                    KeyCode::ArrowRight => {
                        self.focus_visible = true;
                        let next = cur.step_days(1);
                        self.focused_day = Some(next);
                        self.view_year = next.year;
                        self.view_month = next.month;
                        self.draw_card.redraw(cx);
                    }
                    KeyCode::ArrowUp => {
                        self.focus_visible = true;
                        let next = cur.step_days(-7);
                        self.focused_day = Some(next);
                        self.view_year = next.year;
                        self.view_month = next.month;
                        self.draw_card.redraw(cx);
                    }
                    KeyCode::ArrowDown => {
                        self.focus_visible = true;
                        let next = cur.step_days(7);
                        self.focused_day = Some(next);
                        self.view_year = next.year;
                        self.view_month = next.month;
                        self.draw_card.redraw(cx);
                    }
                    KeyCode::PageUp => self.step_month(cx, -1),
                    KeyCode::PageDown => self.step_month(cx, 1),
                    KeyCode::ReturnKey | KeyCode::Space if !ke.is_repeat => {
                        self.activate_date(cx, cur);
                    }
                    _ => {}
                }
            }
            _ => {}
        }
    }

    fn draw_walk(&mut self, cx: &mut Cx2d, _scope: &mut Scope, mut walk: Walk) -> DrawStep {
        if !self.visible {
            return DrawStep::done();
        }
        self.cell_rects.clear();
        let w = 276.0;
        let pad = 14.0;
        let cell = 35.0;
        let gap = 1.0;
        let total_h = pad * 2.0 + 32.0 + 24.0 + 6.0 * cell + 5.0 * gap;
        walk.width = Size::Fixed(w);
        walk.height = Size::Fixed(total_h);

        let focused = self.focus_visible
            && self.enabled
            && !self.draw_card.area().is_empty()
            && cx.cx.cx.has_key_focus(self.draw_card.area());

        self.draw_card.begin(cx, walk, Layout::default());
        let o = cx.turtle().pos();

        // Header row (`‹ Month YYYY ›`)
        self.prev_rect = Rect {
            pos: dvec2(o.x + pad, o.y + pad),
            size: dvec2(28.0, 28.0),
        };
        self.next_rect = Rect {
            pos: dvec2(o.x + w - pad - 28.0, o.y + pad),
            size: dvec2(28.0, 28.0),
        };
        self.draw_cell.color = vec4(0.0, 0.0, 0.0, 0.0);
        self.draw_cell.border_color = self.today_border;
        self.draw_cell.border_size = 1.0;
        self.draw_cell.draw_abs(cx, self.prev_rect);
        self.draw_cell.draw_abs(cx, self.next_rect);
        self.draw_prev.draw_abs(
            cx,
            Rect {
                pos: dvec2(self.prev_rect.pos.x + 6.5, self.prev_rect.pos.y + 6.5),
                size: dvec2(15.0, 15.0),
            },
        );
        self.draw_next.draw_abs(
            cx,
            Rect {
                pos: dvec2(self.next_rect.pos.x + 6.5, self.next_rect.pos.y + 6.5),
                size: dvec2(15.0, 15.0),
            },
        );

        let m_name = MONTH_NAMES[(self.view_month.saturating_sub(1) as usize).min(11)];
        let title = format!("{m_name} {}", self.view_year);
        let laid_t = self
            .draw_title
            .layout(cx, 0.0, 0.0, None, false, Align::default(), &title);
        let tw = (laid_t.size_in_lpxs.width * self.draw_title.font_scale) as f64;
        let th = (laid_t.size_in_lpxs.height * self.draw_title.font_scale) as f64;
        self.draw_title.draw_walk_laidout(
            cx,
            Walk {
                abs_pos: Some(dvec2(o.x + (w - tw) * 0.5, o.y + pad + (28.0 - th) * 0.5)),
                ..Walk::fit()
            },
            &laid_t,
        );

        // Weekday headers
        let ws = if self.monday_first {
            WeekStart::Monday
        } else {
            WeekStart::Sunday
        };
        let wy = o.y + pad + 34.0;
        for (col, wd) in ws.headers().iter().enumerate() {
            let cx_x = o.x + pad + col as f64 * (cell + gap);
            let laid_w = self
                .draw_weekday
                .layout(cx, 0.0, 0.0, None, false, Align::default(), wd);
            let ww = (laid_w.size_in_lpxs.width * self.draw_weekday.font_scale) as f64;
            self.draw_weekday.draw_walk_laidout(
                cx,
                Walk {
                    abs_pos: Some(dvec2(cx_x + (cell - ww) * 0.5, wy + 4.0)),
                    ..Walk::fit()
                },
                &laid_w,
            );
        }

        // 6×7 day cells
        let first = CalendarDate::new_clamped(self.view_year.max(1), self.view_month.max(1), 1);
        let lead = ws.leading_offset(first.weekday());
        let start_cell = first.step_days(-lead);
        let gy0 = o.y + pad + 56.0;

        for idx in 0..42 {
            let row = idx / 7;
            let col = idx % 7;
            let d = start_cell.step_days(idx);
            let in_month = d.year == self.view_year && d.month == self.view_month;
            let ok = self.is_date_allowed(d);
            let rect = Rect {
                pos: dvec2(
                    o.x + pad + col as f64 * (cell + gap),
                    gy0 + row as f64 * (cell + gap),
                ),
                size: dvec2(cell, cell),
            };
            let is_sel = if self.range_mode {
                self.range_start == Some(d) || self.range_end == Some(d)
            } else {
                self.selected == Some(d)
            };
            let in_range = if self.range_mode {
                if let (Some(s), Some(e)) = (self.range_start, self.range_end) {
                    d > s && d < e
                } else {
                    false
                }
            } else {
                false
            };
            let is_hov = self.hovered_date == Some(d) && ok;
            let is_today = self.today == Some(d);
            let is_foc = focused && self.focused_day == Some(d);

            self.draw_cell.color = if is_sel {
                self.primary_bg
            } else if in_range {
                self.range_bg
            } else if is_hov {
                self.hover_bg
            } else {
                vec4(0.0, 0.0, 0.0, 0.0)
            };
            self.draw_cell.border_color = if is_foc {
                self.ring_color
            } else if is_today && !is_sel {
                self.today_border
            } else {
                vec4(0.0, 0.0, 0.0, 0.0)
            };
            self.draw_cell.border_size = if is_foc {
                2.0
            } else if is_today && !is_sel {
                1.0
            } else {
                0.0
            };
            self.draw_cell.draw_abs(cx, rect);

            let ds = d.day.to_string();
            self.draw_day.color = if is_sel {
                self.primary_ink
            } else if !in_month || !ok {
                Vec4f {
                    w: self.muted_color.w * 0.55,
                    ..self.muted_color
                }
            } else {
                self.fg_color
            };
            let laid_d = self
                .draw_day
                .layout(cx, 0.0, 0.0, None, false, Align::default(), &ds);
            let dw = (laid_d.size_in_lpxs.width * self.draw_day.font_scale) as f64;
            let dh = (laid_d.size_in_lpxs.height * self.draw_day.font_scale) as f64;
            self.draw_day.draw_walk_laidout(
                cx,
                Walk {
                    abs_pos: Some(dvec2(
                        rect.pos.x + (cell - dw) * 0.5,
                        rect.pos.y + (cell - dh) * 0.5,
                    )),
                    ..Walk::fit()
                },
                &laid_d,
            );
            self.cell_rects.push((rect, d, ok));
        }

        self.draw_card.end(cx);
        self.drawn_at = self.draw_card.area().rect(cx).pos;
        if self.enabled {
            cx.add_nav_stop(self.draw_card.area(), NavRole::TextInput, Inset::default());
        }
        DrawStep::done()
    }
}

impl KitCalendarRef {
    pub fn set_selected_date(&self, cx: &mut Cx, date: CalendarDate) {
        if let Some(mut inner) = self.borrow_mut() {
            inner.set_selected_date(cx, date);
        }
    }

    pub fn set_monday_first(&self, cx: &mut Cx, monday: bool) {
        if let Some(mut inner) = self.borrow_mut() {
            inner.set_monday_first(cx, monday);
        }
    }

    pub fn selected(&self, actions: &Actions) -> Option<CalendarDate> {
        if let Some(item) = actions.find_widget_action(self.widget_uid()) {
            if let KitCalendarAction::Selected(d) = item.cast() {
                return Some(d);
            }
        }
        None
    }

    pub fn range_changed(&self, actions: &Actions) -> Option<DateRangeValue> {
        if let Some(item) = actions.find_widget_action(self.widget_uid()) {
            if let KitCalendarAction::RangeChanged(r) = item.cast() {
                return Some(r);
            }
        }
        None
    }
}
