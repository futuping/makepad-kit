//! Pure, GUI-independent models and validation rules for `v0.5` Batch `D2` (`pickers` feature):
//! - `K-051 DatePicker` (`CalendarDate`, `DateDisplayFormat`, `WeekStart`, `DateRangeCrossPolicy`, `DatePickerState`)
//! - `K-052 TimePicker` (`LocalTime`, `TimeClockFormat`, `TimeEndOfDayPolicy`, `TimePickerState`)
//! - `K-053 ColorPicker` (`ColorSpaceTag`, `ColorValue`, `ColorPickerState`)
//! - `K-054 TagInput` (`TagItem`, `TagDedupPolicy`, `TagInputPolicy`, `TagInputState`)
//!
//! All calendar and time values are pure local/civil coordinates (`year/month/day`, `minutes_of_day`).
//! No system clock, UTC epoch conversion, or timezone offset is ever consulted, guaranteeing zero
//! covert timezone day shifts across host regions.

use std::collections::BTreeSet;
use std::fmt;

// ============================================================================
// K-051 DatePicker Pure Calendar Model
// ============================================================================

/// Visual metrics for `K-051`..`K-054` aligned with `shadcn/ui Base`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PickerMetrics {
    pub trigger_height_px: f64,
    pub radius_px: f64,
    pub calendar_width_px: f64,
    pub calendar_cell_px: f64,
    pub time_popup_width_px: f64,
    pub time_row_height_px: f64,
    pub color_popup_width_px: f64,
    pub color_sv_height_px: f64,
    pub tag_chip_height_px: f64,
}

impl PickerMetrics {
    pub const DEFAULT: Self = Self {
        trigger_height_px: 32.0,
        radius_px: 10.0,
        calendar_width_px: 268.0,
        calendar_cell_px: 34.0,
        time_popup_width_px: 212.0,
        time_row_height_px: 28.0,
        color_popup_width_px: 264.0,
        color_sv_height_px: 136.0,
        tag_chip_height_px: 24.0,
    };
}

/// Day of week in the proleptic Gregorian calendar.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Weekday {
    Sunday = 0,
    Monday = 1,
    Tuesday = 2,
    Wednesday = 3,
    Thursday = 4,
    Friday = 5,
    Saturday = 6,
}

impl Weekday {
    pub const fn from_sunday_zero(idx: u8) -> Self {
        match idx % 7 {
            0 => Self::Sunday,
            1 => Self::Monday,
            2 => Self::Tuesday,
            3 => Self::Wednesday,
            4 => Self::Thursday,
            5 => Self::Friday,
            _ => Self::Saturday,
        }
    }

    pub const fn short_label(self) -> &'static str {
        match self {
            Self::Sunday => "Su",
            Self::Monday => "Mo",
            Self::Tuesday => "Tu",
            Self::Wednesday => "We",
            Self::Thursday => "Th",
            Self::Friday => "Fr",
            Self::Saturday => "Sa",
        }
    }

    pub const fn bit(self) -> u8 {
        1u8 << (self as u8)
    }
}

/// Host-provided first day of week for calendar grids.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum WeekStart {
    #[default]
    Sunday,
    Monday,
}

impl WeekStart {
    pub const fn headers(self) -> [&'static str; 7] {
        match self {
            Self::Sunday => ["Su", "Mo", "Tu", "We", "Th", "Fr", "Sa"],
            Self::Monday => ["Mo", "Tu", "We", "Th", "Fr", "Sa", "Su"],
        }
    }

    pub const fn leading_offset(self, first_weekday: Weekday) -> i32 {
        let w = first_weekday as i32;
        let start = match self {
            Self::Sunday => 0,
            Self::Monday => 1,
        };
        (w - start + 7) % 7
    }
}

/// Host-configured calendar date text format.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DateDisplayFormat {
    /// `"YYYY-MM-DD"` (ISO-8601 civil date).
    #[default]
    IsoYmd,
    /// `"YYYY/MM/DD"`.
    SlashYmd,
    /// `"MM/DD/YYYY"`.
    UsMdy,
}

/// Policy when a range picker receives `end < start`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DateRangeCrossPolicy {
    /// Reject crossed endpoints with an explicit `DateValidationError::CrossedRange` without mutating committed state.
    #[default]
    RejectCrossed,
    /// Deterministically swap `(end, start)` into an ascending `[end, start]` range.
    AutoNormalizeSwap,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DateValidationError {
    EmptyRequired,
    MalformedSyntax(String),
    YearOutOfBounds(i32),
    MonthOutOfBounds(u8),
    InvalidCalendarDay {
        year: i32,
        month: u8,
        day: u8,
        max_day: u8,
    },
    BeforeMin {
        date: CalendarDate,
        min: CalendarDate,
    },
    AfterMax {
        date: CalendarDate,
        max: CalendarDate,
    },
    DisabledDate(CalendarDate),
    CrossedRange {
        start: CalendarDate,
        end: CalendarDate,
    },
}

impl fmt::Display for DateValidationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyRequired => write!(f, "Date is required."),
            Self::MalformedSyntax(s) => write!(f, "Invalid date format `{s}`."),
            Self::YearOutOfBounds(y) => write!(f, "Year `{y}` must be in 1..=9999."),
            Self::MonthOutOfBounds(m) => write!(f, "Month `{m}` must be in 1..=12."),
            Self::InvalidCalendarDay {
                year,
                month,
                day,
                max_day,
            } => write!(
                f,
                "{year:04}-{month:02}-{day:02} is invalid (month has {max_day} days)."
            ),
            Self::BeforeMin { date, min } => {
                write!(f, "{date} is before minimum allowed date {min}.")
            }
            Self::AfterMax { date, max } => {
                write!(f, "{date} is after maximum allowed date {max}.")
            }
            Self::DisabledDate(d) => write!(f, "{d} is disabled."),
            Self::CrossedRange { start, end } => {
                write!(f, "End date {end} cannot precede start date {start}.")
            }
        }
    }
}

/// Pure proleptic Gregorian civil calendar date (`1..=9999`, `1..=12`, `1..=days_in_month`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CalendarDate {
    pub year: i32,
    pub month: u8,
    pub day: u8,
}

impl fmt::Display for CalendarDate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }
}

impl CalendarDate {
    pub const fn is_leap_year(year: i32) -> bool {
        (year % 4 == 0 && year % 100 != 0) || (year % 400 == 0)
    }

    pub const fn days_in_month(year: i32, month: u8) -> u8 {
        match month {
            1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
            4 | 6 | 9 | 11 => 30,
            2 => {
                if Self::is_leap_year(year) {
                    29
                } else {
                    28
                }
            }
            _ => 0,
        }
    }

    pub fn try_new(year: i32, month: u8, day: u8) -> Result<Self, DateValidationError> {
        if !(1..=9999).contains(&year) {
            return Err(DateValidationError::YearOutOfBounds(year));
        }
        if !(1..=12).contains(&month) {
            return Err(DateValidationError::MonthOutOfBounds(month));
        }
        let max_day = Self::days_in_month(year, month);
        if day == 0 || day > max_day {
            return Err(DateValidationError::InvalidCalendarDay {
                year,
                month,
                day,
                max_day,
            });
        }
        Ok(Self { year, month, day })
    }

    pub const fn new_clamped(year: i32, month: u8, day: u8) -> Self {
        let y = if year < 1 {
            1
        } else if year > 9999 {
            9999
        } else {
            year
        };
        let m = if month < 1 {
            1
        } else if month > 12 {
            12
        } else {
            month
        };
        let max_d = Self::days_in_month(y, m);
        let d = if day < 1 {
            1
        } else if day > max_d {
            max_d
        } else {
            day
        };
        Self {
            year: y,
            month: m,
            day: d,
        }
    }

    /// Integer civil-to-days conversion (Howard Hinnant's proleptic Gregorian algorithm, epoch `1970-01-01 = 0`).
    /// Strictly integer arithmetic: zero timezone or DST involvement.
    pub const fn to_civil_days(self) -> i32 {
        let y = self.year - if self.month <= 2 { 1 } else { 0 };
        let era = if y >= 0 { y } else { y - 399 } / 400;
        let yoe = y - era * 400;
        let m = self.month as i32;
        let mp = if m > 2 { m - 3 } else { m + 9 };
        let doy = (153 * mp + 2) / 5 + (self.day as i32) - 1;
        let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
        era * 146_097 + doe - 719_468
    }

    pub const fn from_civil_days(days: i32) -> Self {
        let z = days + 719_468;
        let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
        let doe = z - era * 146_097;
        let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146_096) / 365;
        let mut y = yoe + era * 400;
        let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
        let mp = (5 * doy + 2) / 153;
        let d = doy - (153 * mp + 2) / 5 + 1;
        let m = if mp < 10 { mp + 3 } else { mp - 9 };
        if m <= 2 {
            y += 1;
        }
        Self::new_clamped(y, m as u8, d as u8)
    }

    pub const fn weekday(self) -> Weekday {
        let z = self.to_civil_days();
        // 1970-01-01 was Thursday (`4`).
        let idx = ((z + 4).rem_euclid(7)) as u8;
        Weekday::from_sunday_zero(idx)
    }

    pub const fn step_days(self, delta_days: i32) -> Self {
        let min_d = Self::new_clamped(1, 1, 1).to_civil_days();
        let max_d = Self::new_clamped(9999, 12, 31).to_civil_days();
        let target = self.to_civil_days().saturating_add(delta_days);
        let clamped = if target < min_d {
            min_d
        } else if target > max_d {
            max_d
        } else {
            target
        };
        Self::from_civil_days(clamped)
    }

    /// Steps by `delta_months`, clamping month-end days (`2024-01-31 + 1m -> 2024-02-29`,
    /// `2025-01-31 + 1m -> 2025-02-28`, `2024-02-29 + 12m -> 2025-02-28`).
    pub const fn step_months_clamped(self, delta_months: i32) -> Self {
        let total = (self.year * 12 + (self.month as i32 - 1)).saturating_add(delta_months);
        let min_total = 12; // 0001-01
        let max_total = 9999 * 12 + 11;
        let clamped = if total < min_total {
            min_total
        } else if total > max_total {
            max_total
        } else {
            total
        };
        let year = clamped.div_euclid(12);
        let month = (clamped.rem_euclid(12) + 1) as u8;
        let max_d = Self::days_in_month(year, month);
        let day = if self.day > max_d { max_d } else { self.day };
        Self::new_clamped(year, month, day)
    }

    pub fn format_with(self, fmt_kind: DateDisplayFormat) -> String {
        match fmt_kind {
            DateDisplayFormat::IsoYmd => {
                format!("{:04}-{:02}-{:02}", self.year, self.month, self.day)
            }
            DateDisplayFormat::SlashYmd => {
                format!("{:04}/{:02}/{:02}", self.year, self.month, self.day)
            }
            DateDisplayFormat::UsMdy => {
                format!("{:02}/{:02}/{:04}", self.month, self.day, self.year)
            }
        }
    }

    pub fn parse_with(
        raw: &str,
        preferred: DateDisplayFormat,
    ) -> Result<Self, DateValidationError> {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            return Err(DateValidationError::EmptyRequired);
        }
        // Always support strict ISO `YYYY-MM-DD`, plus the host's configured separator format.
        if trimmed.contains('-') {
            let parts: Vec<&str> = trimmed.split('-').collect();
            if parts.len() != 3
                || parts[0].len() != 4
                || parts[1].len() > 2
                || parts[2].len() > 2
                || !parts
                    .iter()
                    .all(|p| !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit()))
            {
                return Err(DateValidationError::MalformedSyntax(trimmed.to_owned()));
            }
            let y: i32 = parts[0]
                .parse()
                .map_err(|_| DateValidationError::MalformedSyntax(trimmed.to_owned()))?;
            let m: u8 = parts[1]
                .parse()
                .map_err(|_| DateValidationError::MalformedSyntax(trimmed.to_owned()))?;
            let d: u8 = parts[2]
                .parse()
                .map_err(|_| DateValidationError::MalformedSyntax(trimmed.to_owned()))?;
            return Self::try_new(y, m, d);
        }
        if trimmed.contains('/') {
            let parts: Vec<&str> = trimmed.split('/').collect();
            if parts.len() != 3
                || !parts
                    .iter()
                    .all(|p| !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit()))
            {
                return Err(DateValidationError::MalformedSyntax(trimmed.to_owned()));
            }
            let (y_s, m_s, d_s) = if preferred == DateDisplayFormat::UsMdy && parts[2].len() == 4 {
                (parts[2], parts[0], parts[1])
            } else if parts[0].len() == 4 {
                (parts[0], parts[1], parts[2])
            } else {
                return Err(DateValidationError::MalformedSyntax(trimmed.to_owned()));
            };
            let y: i32 = y_s
                .parse()
                .map_err(|_| DateValidationError::MalformedSyntax(trimmed.to_owned()))?;
            let m: u8 = m_s
                .parse()
                .map_err(|_| DateValidationError::MalformedSyntax(trimmed.to_owned()))?;
            let d: u8 = d_s
                .parse()
                .map_err(|_| DateValidationError::MalformedSyntax(trimmed.to_owned()))?;
            return Self::try_new(y, m, d);
        }
        Err(DateValidationError::MalformedSyntax(trimmed.to_owned()))
    }

    pub const fn month_name(month: u8) -> &'static str {
        match month {
            1 => "January",
            2 => "February",
            3 => "March",
            4 => "April",
            5 => "May",
            6 => "June",
            7 => "July",
            8 => "August",
            9 => "September",
            10 => "October",
            11 => "November",
            12 => "December",
            _ => "",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DateRangeValue {
    pub start: CalendarDate,
    pub end: CalendarDate,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CalendarGridCell {
    pub date: CalendarDate,
    pub in_visible_month: bool,
    pub is_selected: bool,
    pub is_range_endpoint: bool,
    pub is_in_range: bool,
    pub is_focused: bool,
    pub is_disabled: bool,
}

/// Pure controller state for `K-051 KitDatePicker` separating text draft & popup cursor from committed date(s).
#[derive(Clone, Debug)]
pub struct DatePickerState {
    committed: Option<CalendarDate>,
    committed_range_end: Option<CalendarDate>,
    range_mode: bool,
    range_cross_policy: DateRangeCrossPolicy,
    draft_text: String,
    range_end_draft_text: String,
    display_format: DateDisplayFormat,
    week_start: WeekStart,
    allow_empty: bool,
    min_date: Option<CalendarDate>,
    max_date: Option<CalendarDate>,
    disabled_dates: BTreeSet<CalendarDate>,
    disabled_weekdays_mask: u8,
    visible_year: i32,
    visible_month: u8,
    focused_cursor: CalendarDate,
    popup_open: bool,
    last_error: Option<DateValidationError>,
}

impl Default for DatePickerState {
    fn default() -> Self {
        let anchor = CalendarDate::new_clamped(2026, 3, 15);
        Self {
            committed: None,
            committed_range_end: None,
            range_mode: false,
            range_cross_policy: DateRangeCrossPolicy::RejectCrossed,
            draft_text: String::new(),
            range_end_draft_text: String::new(),
            display_format: DateDisplayFormat::IsoYmd,
            week_start: WeekStart::Sunday,
            allow_empty: true,
            min_date: None,
            max_date: None,
            disabled_dates: BTreeSet::new(),
            disabled_weekdays_mask: 0,
            visible_year: anchor.year,
            visible_month: anchor.month,
            focused_cursor: anchor,
            popup_open: false,
            last_error: None,
        }
    }
}

impl DatePickerState {
    pub fn new(anchor: CalendarDate) -> Self {
        Self {
            visible_year: anchor.year,
            visible_month: anchor.month,
            focused_cursor: anchor,
            ..Self::default()
        }
    }

    pub fn committed(&self) -> Option<CalendarDate> {
        self.committed
    }

    pub fn committed_range(&self) -> Option<DateRangeValue> {
        match (self.committed, self.committed_range_end) {
            (Some(start), Some(end)) => Some(DateRangeValue { start, end }),
            _ => None,
        }
    }

    pub fn is_range_mode(&self) -> bool {
        self.range_mode
    }

    pub fn set_range_mode(&mut self, enabled: bool, cross_policy: DateRangeCrossPolicy) {
        self.range_mode = enabled;
        self.range_cross_policy = cross_policy;
    }

    pub fn draft_text(&self) -> &str {
        &self.draft_text
    }

    pub fn range_end_draft_text(&self) -> &str {
        &self.range_end_draft_text
    }

    pub fn display_format(&self) -> DateDisplayFormat {
        self.display_format
    }

    pub fn set_display_format(&mut self, fmt_kind: DateDisplayFormat) {
        self.display_format = fmt_kind;
        self.sync_drafts_from_committed();
    }

    pub fn week_start(&self) -> WeekStart {
        self.week_start
    }

    pub fn set_week_start(&mut self, week_start: WeekStart) {
        self.week_start = week_start;
    }

    pub fn set_allow_empty(&mut self, allow_empty: bool) {
        self.allow_empty = allow_empty;
    }

    pub fn set_bounds(&mut self, min_date: Option<CalendarDate>, max_date: Option<CalendarDate>) {
        self.min_date = min_date;
        self.max_date = max_date;
    }

    pub fn min_date(&self) -> Option<CalendarDate> {
        self.min_date
    }

    pub fn max_date(&self) -> Option<CalendarDate> {
        self.max_date
    }

    pub fn set_disabled_dates<I: IntoIterator<Item = CalendarDate>>(&mut self, dates: I) {
        self.disabled_dates = dates.into_iter().collect();
    }

    pub fn set_disabled_weekdays_mask(&mut self, mask: u8) {
        self.disabled_weekdays_mask = mask;
    }

    pub fn visible_year_month(&self) -> (i32, u8) {
        (self.visible_year, self.visible_month)
    }

    pub fn focused_cursor(&self) -> CalendarDate {
        self.focused_cursor
    }

    pub fn is_popup_open(&self) -> bool {
        self.popup_open
    }

    pub fn last_error(&self) -> Option<&DateValidationError> {
        self.last_error.as_ref()
    }

    pub fn is_date_disabled(&self, date: CalendarDate) -> bool {
        if let Some(min) = self.min_date {
            if date < min {
                return true;
            }
        }
        if let Some(max) = self.max_date {
            if date > max {
                return true;
            }
        }
        if (self.disabled_weekdays_mask & date.weekday().bit()) != 0 {
            return true;
        }
        self.disabled_dates.contains(&date)
    }

    pub fn validate_date(&self, date: CalendarDate) -> Result<CalendarDate, DateValidationError> {
        if let Some(min) = self.min_date {
            if date < min {
                return Err(DateValidationError::BeforeMin { date, min });
            }
        }
        if let Some(max) = self.max_date {
            if date > max {
                return Err(DateValidationError::AfterMax { date, max });
            }
        }
        if (self.disabled_weekdays_mask & date.weekday().bit()) != 0
            || self.disabled_dates.contains(&date)
        {
            return Err(DateValidationError::DisabledDate(date));
        }
        Ok(date)
    }

    /// Echo-free programmatic setter.
    pub fn set_committed_silent(&mut self, date: Option<CalendarDate>) {
        self.committed = date;
        if let Some(d) = date {
            self.focused_cursor = d;
            self.visible_year = d.year;
            self.visible_month = d.month;
        }
        self.last_error = None;
        self.sync_drafts_from_committed();
    }

    pub fn set_committed_range_silent(&mut self, range: Option<DateRangeValue>) {
        self.range_mode = true;
        match range {
            Some(r) => {
                self.committed = Some(r.start);
                self.committed_range_end = Some(r.end);
                self.focused_cursor = r.start;
                self.visible_year = r.start.year;
                self.visible_month = r.start.month;
            }
            None => {
                self.committed = None;
                self.committed_range_end = None;
            }
        }
        self.last_error = None;
        self.sync_drafts_from_committed();
    }

    fn sync_drafts_from_committed(&mut self) {
        self.draft_text = self
            .committed
            .map(|d| d.format_with(self.display_format))
            .unwrap_or_default();
        self.range_end_draft_text = self
            .committed_range_end
            .map(|d| d.format_with(self.display_format))
            .unwrap_or_default();
    }

    pub fn set_draft_text(&mut self, text: impl Into<String>) {
        self.draft_text = text.into();
    }

    pub fn set_range_end_draft_text(&mut self, text: impl Into<String>) {
        self.range_end_draft_text = text.into();
    }

    pub fn open_popup(&mut self) {
        if let Some(c) = self.committed {
            self.focused_cursor = c;
            self.visible_year = c.year;
            self.visible_month = c.month;
        }
        self.popup_open = true;
    }

    pub fn close_popup(&mut self) {
        self.popup_open = false;
    }

    /// Cancels editing / closes popup on `Escape`, restoring draft text from `committed` with zero mutation.
    pub fn cancel_and_restore(&mut self) {
        self.popup_open = false;
        self.last_error = None;
        self.sync_drafts_from_committed();
    }

    pub fn move_cursor_days(&mut self, delta_days: i32) -> CalendarDate {
        let next = self.focused_cursor.step_days(delta_days);
        self.focused_cursor = next;
        self.visible_year = next.year;
        self.visible_month = next.month;
        next
    }

    pub fn move_cursor_to_week_edge(&mut self, to_end: bool) -> CalendarDate {
        let offset = self
            .week_start
            .leading_offset(self.focused_cursor.weekday());
        let delta = if to_end { 6 - offset } else { -offset };
        self.move_cursor_days(delta)
    }

    /// Pages visible month & cursor by `delta_months`, clamping month-end days (`Jan 31 -> Feb 28/29`).
    pub fn page_months(&mut self, delta_months: i32) -> CalendarDate {
        let next = self.focused_cursor.step_months_clamped(delta_months);
        self.focused_cursor = next;
        self.visible_year = next.year;
        self.visible_month = next.month;
        next
    }

    pub fn commit_date(
        &mut self,
        candidate: CalendarDate,
    ) -> Result<CalendarDate, DateValidationError> {
        match self.validate_date(candidate) {
            Ok(valid) => {
                self.committed = Some(valid);
                self.focused_cursor = valid;
                self.visible_year = valid.year;
                self.visible_month = valid.month;
                self.last_error = None;
                self.popup_open = false;
                self.sync_drafts_from_committed();
                Ok(valid)
            }
            Err(err) => {
                self.last_error = Some(err.clone());
                Err(err)
            }
        }
    }

    pub fn commit_draft_text(&mut self) -> Result<Option<CalendarDate>, DateValidationError> {
        let trimmed = self.draft_text.trim();
        if trimmed.is_empty() {
            if self.allow_empty {
                self.committed = None;
                self.committed_range_end = None;
                self.last_error = None;
                self.sync_drafts_from_committed();
                return Ok(None);
            }
            let err = DateValidationError::EmptyRequired;
            self.last_error = Some(err.clone());
            return Err(err);
        }
        let parsed = match CalendarDate::parse_with(trimmed, self.display_format) {
            Ok(d) => d,
            Err(err) => {
                self.last_error = Some(err.clone());
                return Err(err);
            }
        };
        if self.range_mode && !self.range_end_draft_text.trim().is_empty() {
            let end_parsed = match CalendarDate::parse_with(
                self.range_end_draft_text.trim(),
                self.display_format,
            ) {
                Ok(d) => d,
                Err(err) => {
                    self.last_error = Some(err.clone());
                    return Err(err);
                }
            };
            let r = self.commit_range(parsed, end_parsed)?;
            return Ok(Some(r.start));
        }
        self.commit_date(parsed).map(Some)
    }

    pub fn commit_range(
        &mut self,
        start: CalendarDate,
        end: CalendarDate,
    ) -> Result<DateRangeValue, DateValidationError> {
        let v_start = match self.validate_date(start) {
            Ok(d) => d,
            Err(err) => {
                self.last_error = Some(err.clone());
                return Err(err);
            }
        };
        let v_end = match self.validate_date(end) {
            Ok(d) => d,
            Err(err) => {
                self.last_error = Some(err.clone());
                return Err(err);
            }
        };
        let (final_start, final_end) = if v_end < v_start {
            match self.range_cross_policy {
                DateRangeCrossPolicy::RejectCrossed => {
                    let err = DateValidationError::CrossedRange {
                        start: v_start,
                        end: v_end,
                    };
                    self.last_error = Some(err.clone());
                    return Err(err);
                }
                DateRangeCrossPolicy::AutoNormalizeSwap => (v_end, v_start),
            }
        } else {
            (v_start, v_end)
        };
        self.range_mode = true;
        self.committed = Some(final_start);
        self.committed_range_end = Some(final_end);
        self.focused_cursor = final_start;
        self.visible_year = final_start.year;
        self.visible_month = final_start.month;
        self.last_error = None;
        self.popup_open = false;
        self.sync_drafts_from_committed();
        Ok(DateRangeValue {
            start: final_start,
            end: final_end,
        })
    }

    /// Generates the 6×7 (`42`-cell) calendar grid for `(visible_year, visible_month)`.
    pub fn build_month_grid(&self) -> [CalendarGridCell; 42] {
        let first = CalendarDate::new_clamped(self.visible_year, self.visible_month, 1);
        let lead = self.week_start.leading_offset(first.weekday());
        let grid_start = first.step_days(-lead);
        let mut out = [CalendarGridCell {
            date: first,
            in_visible_month: true,
            is_selected: false,
            is_range_endpoint: false,
            is_in_range: false,
            is_focused: false,
            is_disabled: false,
        }; 42];
        for (i, slot) in out.iter_mut().enumerate() {
            let d = grid_start.step_days(i as i32);
            let is_start = self.committed == Some(d);
            let is_end = self.range_mode && self.committed_range_end == Some(d);
            let in_range = match (self.range_mode, self.committed, self.committed_range_end) {
                (true, Some(s), Some(e)) => d >= s && d <= e,
                _ => false,
            };
            *slot = CalendarGridCell {
                date: d,
                in_visible_month: d.year == self.visible_year && d.month == self.visible_month,
                is_selected: is_start || is_end,
                is_range_endpoint: is_start || is_end,
                is_in_range: in_range,
                is_focused: d == self.focused_cursor,
                is_disabled: self.is_date_disabled(d),
            };
        }
        out
    }
}

// ============================================================================
// K-052 TimePicker Pure Local Minutes-of-Day Model
// ============================================================================

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TimeClockFormat {
    #[default]
    H24,
    H12,
}

/// Explicit rule resolving the conflict when `step_minutes` (e.g. `15`) does not divide `23:59` (`1439`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TimeEndOfDayPolicy {
    /// Includes `23:59` (`11:59 PM`) as the explicit end-of-day terminal slot after `23:45` when within `max_time`.
    #[default]
    Include2359Terminal,
    /// Strictly restricts step slots to multiples of `step_minutes` (e.g. stopping at `23:45`).
    StrictStepMultiple,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TimeValidationError {
    EmptyRequired,
    MalformedSyntax(String),
    HourOutOfRange(u8),
    MinuteOutOfRange(u8),
    BeforeMin { time: LocalTime, min: LocalTime },
    AfterMax { time: LocalTime, max: LocalTime },
}

impl fmt::Display for TimeValidationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyRequired => write!(f, "Time is required."),
            Self::MalformedSyntax(s) => write!(f, "Invalid time `{s}`."),
            Self::HourOutOfRange(h) => write!(f, "Hour `{h}` is out of range."),
            Self::MinuteOutOfRange(m) => write!(f, "Minute `{m}` must be in 00..=59."),
            Self::BeforeMin { time, min } => {
                write!(
                    f,
                    "{} is before minimum {}.",
                    time.format_24(),
                    min.format_24()
                )
            }
            Self::AfterMax { time, max } => {
                write!(
                    f,
                    "{} is after maximum {}.",
                    time.format_24(),
                    max.format_24()
                )
            }
        }
    }
}

/// Local wall-clock time stored as `minutes_of_day` in `0..1440` (`00:00` = `0`, `12:00` = `720`, `23:59` = `1439`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct LocalTime {
    minutes_of_day: u16,
}

impl LocalTime {
    pub const MIDNIGHT: Self = Self { minutes_of_day: 0 };
    pub const NOON: Self = Self {
        minutes_of_day: 720,
    };
    pub const END_OF_DAY: Self = Self {
        minutes_of_day: 1439,
    };

    pub const fn try_from_minutes(minutes: u16) -> Option<Self> {
        if minutes < 1440 {
            Some(Self {
                minutes_of_day: minutes,
            })
        } else {
            None
        }
    }

    pub fn try_from_hm(hour: u8, minute: u8) -> Result<Self, TimeValidationError> {
        if hour > 23 {
            return Err(TimeValidationError::HourOutOfRange(hour));
        }
        if minute > 59 {
            return Err(TimeValidationError::MinuteOutOfRange(minute));
        }
        Ok(Self {
            minutes_of_day: (hour as u16) * 60 + (minute as u16),
        })
    }

    pub const fn minutes_of_day(self) -> u16 {
        self.minutes_of_day
    }

    pub const fn hour24(self) -> u8 {
        (self.minutes_of_day / 60) as u8
    }

    pub const fn minute(self) -> u8 {
        (self.minutes_of_day % 60) as u8
    }

    /// Returns `(hour12 in 1..=12, minute, is_pm)`.
    /// `00:00 -> (12, 0, false)` (`12:00 AM`), `12:00 -> (12, 0, true)` (`12:00 PM`), `23:59 -> (11, 59, true)`.
    pub const fn to_h12(self) -> (u8, u8, bool) {
        let h24 = self.hour24();
        let is_pm = h24 >= 12;
        let h12 = match h24 % 12 {
            0 => 12,
            rem => rem,
        };
        (h12, self.minute(), is_pm)
    }

    pub fn format_24(self) -> String {
        format!("{:02}:{:02}", self.hour24(), self.minute())
    }

    pub fn format_12(self) -> String {
        let (h12, m, is_pm) = self.to_h12();
        let suffix = if is_pm { "PM" } else { "AM" };
        format!("{h12:02}:{m:02} {suffix}")
    }

    pub fn format_with(self, fmt_kind: TimeClockFormat) -> String {
        match fmt_kind {
            TimeClockFormat::H24 => self.format_24(),
            TimeClockFormat::H12 => self.format_12(),
        }
    }

    /// Parses either 24-hour `"HH:MM"` (`00:00..=23:59`) or 12-hour `"hh:MM AM"` / `"hh:MM PM"` (`12:00 AM`..=`11:59 PM`).
    pub fn parse_flexible(raw: &str) -> Result<Self, TimeValidationError> {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            return Err(TimeValidationError::EmptyRequired);
        }
        let upper = trimmed.to_ascii_uppercase();
        let (clock_part, meridiem) = if let Some(rest) = upper.strip_suffix("AM") {
            (rest.trim(), Some(false))
        } else if let Some(rest) = upper.strip_suffix("PM") {
            (rest.trim(), Some(true))
        } else {
            (upper.as_str(), None)
        };

        let parts: Vec<&str> = clock_part.split(':').collect();
        if parts.len() != 2
            || parts[0].is_empty()
            || parts[0].len() > 2
            || parts[1].len() != 2
            || !parts[0].bytes().all(|b| b.is_ascii_digit())
            || !parts[1].bytes().all(|b| b.is_ascii_digit())
        {
            return Err(TimeValidationError::MalformedSyntax(trimmed.to_owned()));
        }
        let h_raw: u8 = parts[0]
            .parse()
            .map_err(|_| TimeValidationError::MalformedSyntax(trimmed.to_owned()))?;
        let m_raw: u8 = parts[1]
            .parse()
            .map_err(|_| TimeValidationError::MalformedSyntax(trimmed.to_owned()))?;
        if m_raw > 59 {
            return Err(TimeValidationError::MinuteOutOfRange(m_raw));
        }

        let h24 = match meridiem {
            Some(is_pm) => {
                if !(1..=12).contains(&h_raw) {
                    return Err(TimeValidationError::HourOutOfRange(h_raw));
                }
                match (h_raw, is_pm) {
                    (12, false) => 0,
                    (12, true) => 12,
                    (h, false) => h,
                    (h, true) => h + 12,
                }
            }
            None => {
                if h_raw > 23 {
                    return Err(TimeValidationError::HourOutOfRange(h_raw));
                }
                h_raw
            }
        };
        Self::try_from_hm(h24, m_raw)
    }
}

/// Pure controller state for `K-052 KitTimePicker`.
#[derive(Clone, Debug)]
pub struct TimePickerState {
    committed: Option<LocalTime>,
    draft_text: String,
    clock_format: TimeClockFormat,
    step_minutes: u16,
    end_policy: TimeEndOfDayPolicy,
    allow_empty: bool,
    min_time: LocalTime,
    max_time: LocalTime,
    highlighted_slot: Option<LocalTime>,
    popup_open: bool,
    last_error: Option<TimeValidationError>,
}

impl Default for TimePickerState {
    fn default() -> Self {
        Self {
            committed: None,
            draft_text: String::new(),
            clock_format: TimeClockFormat::H24,
            step_minutes: 15,
            end_policy: TimeEndOfDayPolicy::Include2359Terminal,
            allow_empty: true,
            min_time: LocalTime::MIDNIGHT,
            max_time: LocalTime::END_OF_DAY,
            highlighted_slot: None,
            popup_open: false,
            last_error: None,
        }
    }
}

impl TimePickerState {
    pub fn committed(&self) -> Option<LocalTime> {
        self.committed
    }

    pub fn draft_text(&self) -> &str {
        &self.draft_text
    }

    pub fn clock_format(&self) -> TimeClockFormat {
        self.clock_format
    }

    /// Switches 12h / 24h presentation without mutating `committed` (`00:00 <-> 12:00 AM`, `12:00 <-> 12:00 PM`, `23:59 <-> 11:59 PM`).
    pub fn set_clock_format(&mut self, fmt_kind: TimeClockFormat) {
        self.clock_format = fmt_kind;
        if self.last_error.is_none() {
            self.sync_draft_from_committed();
        }
    }

    pub fn step_minutes(&self) -> u16 {
        self.step_minutes
    }

    pub fn set_step_minutes(&mut self, step: u16, end_policy: TimeEndOfDayPolicy) {
        self.step_minutes = step.clamp(1, 720);
        self.end_policy = end_policy;
    }

    pub fn end_of_day_policy(&self) -> TimeEndOfDayPolicy {
        self.end_policy
    }

    pub fn set_allow_empty(&mut self, allow_empty: bool) {
        self.allow_empty = allow_empty;
    }

    pub fn set_bounds(&mut self, min_time: LocalTime, max_time: LocalTime) {
        if min_time <= max_time {
            self.min_time = min_time;
            self.max_time = max_time;
        } else {
            self.min_time = max_time;
            self.max_time = min_time;
        }
    }

    pub fn min_time(&self) -> LocalTime {
        self.min_time
    }

    pub fn max_time(&self) -> LocalTime {
        self.max_time
    }

    pub fn highlighted_slot(&self) -> Option<LocalTime> {
        self.highlighted_slot
    }

    pub fn set_highlighted_slot(&mut self, slot: Option<LocalTime>) {
        self.highlighted_slot = slot;
    }

    pub fn is_popup_open(&self) -> bool {
        self.popup_open
    }

    pub fn open_popup(&mut self) {
        self.popup_open = true;
        self.highlighted_slot = self
            .committed
            .or_else(|| self.generate_slots().first().copied());
    }

    pub fn close_popup(&mut self) {
        self.popup_open = false;
    }

    pub fn last_error(&self) -> Option<&TimeValidationError> {
        self.last_error.as_ref()
    }

    pub fn set_committed_silent(&mut self, time: Option<LocalTime>) {
        self.committed = time;
        self.highlighted_slot = time;
        self.last_error = None;
        self.sync_draft_from_committed();
    }

    fn sync_draft_from_committed(&mut self) {
        self.draft_text = self
            .committed
            .map(|t| t.format_with(self.clock_format))
            .unwrap_or_default();
    }

    pub fn set_draft_text(&mut self, text: impl Into<String>) {
        self.draft_text = text.into();
    }

    /// `Escape` cancels open popup / invalid draft and restores formatted `committed`.
    pub fn cancel_and_restore(&mut self) {
        self.popup_open = false;
        self.last_error = None;
        self.highlighted_slot = self.committed;
        self.sync_draft_from_committed();
    }

    pub fn validate_time(&self, t: LocalTime) -> Result<LocalTime, TimeValidationError> {
        if t < self.min_time {
            return Err(TimeValidationError::BeforeMin {
                time: t,
                min: self.min_time,
            });
        }
        if t > self.max_time {
            return Err(TimeValidationError::AfterMax {
                time: t,
                max: self.max_time,
            });
        }
        Ok(t)
    }

    pub fn generate_slots(&self) -> Vec<LocalTime> {
        let step = self.step_minutes.max(1);
        let mut out = Vec::new();
        let mut m = 0u16;
        while m < 1440 {
            if let Some(t) = LocalTime::try_from_minutes(m) {
                if t >= self.min_time && t <= self.max_time {
                    out.push(t);
                }
            }
            m = m.saturating_add(step);
        }
        if self.end_policy == TimeEndOfDayPolicy::Include2359Terminal
            && self.max_time == LocalTime::END_OF_DAY
            && self.min_time <= LocalTime::END_OF_DAY
            && out.last().copied() != Some(LocalTime::END_OF_DAY)
        {
            out.push(LocalTime::END_OF_DAY);
        }
        out
    }

    /// Steps upward (`+1`) or downward (`-1`) across legal slots, honoring `TimeEndOfDayPolicy` at `23:45 <-> 23:59`.
    pub fn step_committed(&mut self, dir: i8) -> Option<LocalTime> {
        let slots = self.generate_slots();
        if slots.is_empty() {
            return None;
        }
        let cur = self.committed.unwrap_or(slots[0]);
        let next = if dir >= 0 {
            slots
                .iter()
                .copied()
                .find(|&s| s > cur)
                .unwrap_or_else(|| *slots.last().unwrap_or(&cur))
        } else {
            slots
                .iter()
                .rev()
                .copied()
                .find(|&s| s < cur)
                .unwrap_or(slots[0])
        };
        let _ = self.commit_time(next);
        self.committed
    }

    pub fn commit_time(&mut self, candidate: LocalTime) -> Result<LocalTime, TimeValidationError> {
        match self.validate_time(candidate) {
            Ok(valid) => {
                self.committed = Some(valid);
                self.highlighted_slot = Some(valid);
                self.last_error = None;
                self.popup_open = false;
                self.sync_draft_from_committed();
                Ok(valid)
            }
            Err(err) => {
                self.last_error = Some(err.clone());
                Err(err)
            }
        }
    }

    pub fn commit_draft_text(&mut self) -> Result<Option<LocalTime>, TimeValidationError> {
        let trimmed = self.draft_text.trim();
        if trimmed.is_empty() {
            if self.allow_empty {
                self.committed = None;
                self.highlighted_slot = None;
                self.last_error = None;
                self.sync_draft_from_committed();
                return Ok(None);
            }
            let err = TimeValidationError::EmptyRequired;
            self.last_error = Some(err.clone());
            return Err(err);
        }
        match LocalTime::parse_flexible(trimmed) {
            Ok(parsed) => self.commit_time(parsed).map(Some),
            Err(err) => {
                self.last_error = Some(err.clone());
                Err(err)
            }
        }
    }
}

// ============================================================================
// K-053 ColorPicker Pure Un-Premultiplied Color & Drag-Transaction Model
// ============================================================================

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ColorSpaceTag {
    #[default]
    Srgb,
    DisplayP3,
}

impl ColorSpaceTag {
    pub const fn label(self) -> &'static str {
        match self {
            Self::Srgb => "sRGB",
            Self::DisplayP3 => "Display P3",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ColorValidationError {
    EmptyInput,
    /// Rejects half-typed or odd-length HEX (e.g. `"#25"`, `"#256"`, `"#2563"`, `"#2563E"`) so partial input never corrupts committed color.
    PartialOrInvalidHex(String),
    ChannelOutOfRange(String),
    MalformedSyntax(String),
}

impl fmt::Display for ColorValidationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyInput => write!(f, "Color value cannot be empty."),
            Self::PartialOrInvalidHex(s) => {
                write!(
                    f,
                    "Incomplete or invalid HEX `{s}` (use #RRGGBB or #RRGGBBAA)."
                )
            }
            Self::ChannelOutOfRange(s) => {
                write!(
                    f,
                    "Color channel out of bounds in `{s}` (RGB 0..=255, alpha 0..=1)."
                )
            }
            Self::MalformedSyntax(s) => write!(f, "Unrecognized color syntax `{s}`."),
        }
    }
}

/// Un-premultiplied color value preserving `(r, g, b)` even when `alpha_permille == 0` (`alpha == 0.0`).
/// `alpha_permille` is stored in `0..=1000` (`0.1%` fixed-point steps).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ColorValue {
    pub space: ColorSpaceTag,
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub alpha_permille: u16,
}

impl Default for ColorValue {
    fn default() -> Self {
        Self {
            space: ColorSpaceTag::Srgb,
            r: 37,
            g: 99,
            b: 235,
            alpha_permille: 1000,
        }
    }
}

impl ColorValue {
    pub const fn new_rgba_permille(
        space: ColorSpaceTag,
        r: u8,
        g: u8,
        b: u8,
        alpha_permille: u16,
    ) -> Self {
        let a = if alpha_permille > 1000 {
            1000
        } else {
            alpha_permille
        };
        Self {
            space,
            r,
            g,
            b,
            alpha_permille: a,
        }
    }

    pub const fn with_alpha_permille(mut self, alpha_permille: u16) -> Self {
        self.alpha_permille = if alpha_permille > 1000 {
            1000
        } else {
            alpha_permille
        };
        self
    }

    pub fn alpha_f32(self) -> f32 {
        (self.alpha_permille as f32) / 1000.0
    }

    pub const fn alpha_u8(self) -> u8 {
        ((self.alpha_permille as u32 * 255 + 500) / 1000) as u8
    }

    pub const fn permille_from_alpha_u8(a8: u8) -> u16 {
        ((a8 as u32 * 1000 + 127) / 255) as u16
    }

    pub fn format_hex6(self) -> String {
        format!("#{:02X}{:02X}{:02X}", self.r, self.g, self.b)
    }

    pub fn format_hex8(self) -> String {
        format!(
            "#{:02X}{:02X}{:02X}{:02X}",
            self.r,
            self.g,
            self.b,
            self.alpha_u8()
        )
    }

    pub fn format_auto_hex(self) -> String {
        if self.alpha_permille >= 1000 {
            self.format_hex6()
        } else {
            self.format_hex8()
        }
    }

    pub fn format_rgba_css(self) -> String {
        if self.alpha_permille >= 1000 {
            format!("rgb({}, {}, {})", self.r, self.g, self.b)
        } else if self.alpha_permille == 0 {
            format!("rgba({}, {}, {}, 0)", self.r, self.g, self.b)
        } else {
            let whole = self.alpha_permille / 1000;
            let frac = self.alpha_permille % 1000;
            let mut s = format!("{whole}.{frac:03}");
            while s.ends_with('0') {
                s.pop();
            }
            format!("rgba({}, {}, {}, {s})", self.r, self.g, self.b)
        }
    }

    /// Strictly parses canonical `#RRGGBB`, `#RRGGBBAA`, `rgb(r, g, b)`, or `rgba(r, g, b, a)`.
    /// Rejects partial HEX (`#25`, `#256`, `#2563`) and out-of-range numeric channels (`> 255` or `< 0`).
    pub fn parse_strict(raw: &str, space: ColorSpaceTag) -> Result<Self, ColorValidationError> {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            return Err(ColorValidationError::EmptyInput);
        }
        if let Some(hex) = trimmed.strip_prefix('#') {
            if (hex.len() != 6 && hex.len() != 8) || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
                return Err(ColorValidationError::PartialOrInvalidHex(
                    trimmed.to_owned(),
                ));
            }
            let r = u8::from_str_radix(&hex[0..2], 16)
                .map_err(|_| ColorValidationError::PartialOrInvalidHex(trimmed.to_owned()))?;
            let g = u8::from_str_radix(&hex[2..4], 16)
                .map_err(|_| ColorValidationError::PartialOrInvalidHex(trimmed.to_owned()))?;
            let b = u8::from_str_radix(&hex[4..6], 16)
                .map_err(|_| ColorValidationError::PartialOrInvalidHex(trimmed.to_owned()))?;
            let alpha_permille = if hex.len() == 8 {
                let a8 = u8::from_str_radix(&hex[6..8], 16)
                    .map_err(|_| ColorValidationError::PartialOrInvalidHex(trimmed.to_owned()))?;
                Self::permille_from_alpha_u8(a8)
            } else {
                1000
            };
            return Ok(Self::new_rgba_permille(space, r, g, b, alpha_permille));
        }

        let lower = trimmed.to_ascii_lowercase();
        let (inner, has_alpha) = if let Some(rest) = lower.strip_prefix("rgba(") {
            let body = rest
                .strip_suffix(')')
                .ok_or_else(|| ColorValidationError::MalformedSyntax(trimmed.to_owned()))?;
            (body, true)
        } else if let Some(rest) = lower.strip_prefix("rgb(") {
            let body = rest
                .strip_suffix(')')
                .ok_or_else(|| ColorValidationError::MalformedSyntax(trimmed.to_owned()))?;
            (body, false)
        } else {
            return Err(ColorValidationError::MalformedSyntax(trimmed.to_owned()));
        };

        let parts: Vec<&str> = inner.split(',').map(str::trim).collect();
        let expected_len = if has_alpha { 4 } else { 3 };
        if parts.len() != expected_len {
            return Err(ColorValidationError::MalformedSyntax(trimmed.to_owned()));
        }

        let mut rgb = [0u8; 3];
        for i in 0..3 {
            let val: i32 = parts[i]
                .parse()
                .map_err(|_| ColorValidationError::MalformedSyntax(trimmed.to_owned()))?;
            if !(0..=255).contains(&val) {
                return Err(ColorValidationError::ChannelOutOfRange(trimmed.to_owned()));
            }
            rgb[i] = val as u8;
        }

        let alpha_permille = if has_alpha {
            let a_str = parts[3];
            if let Some(pct_s) = a_str.strip_suffix('%') {
                let pct: f64 = pct_s
                    .trim()
                    .parse()
                    .map_err(|_| ColorValidationError::MalformedSyntax(trimmed.to_owned()))?;
                if !pct.is_finite() || !(0.0..=100.0).contains(&pct) {
                    return Err(ColorValidationError::ChannelOutOfRange(trimmed.to_owned()));
                }
                (pct * 10.0).round() as u16
            } else {
                let a: f64 = a_str
                    .parse()
                    .map_err(|_| ColorValidationError::MalformedSyntax(trimmed.to_owned()))?;
                if !a.is_finite() || !(0.0..=1.0).contains(&a) {
                    return Err(ColorValidationError::ChannelOutOfRange(trimmed.to_owned()));
                }
                (a * 1000.0).round() as u16
            }
        } else {
            1000
        };

        Ok(Self::new_rgba_permille(
            space,
            rgb[0],
            rgb[1],
            rgb[2],
            alpha_permille,
        ))
    }

    pub fn to_hsv(self) -> (f64, f64, f64) {
        let rf = (self.r as f64) / 255.0;
        let gf = (self.g as f64) / 255.0;
        let bf = (self.b as f64) / 255.0;
        let max_c = rf.max(gf).max(bf);
        let min_c = rf.min(gf).min(bf);
        let delta = max_c - min_c;
        let h = if delta <= 1e-9 {
            0.0
        } else if (max_c - rf).abs() <= 1e-9 {
            60.0 * (((gf - bf) / delta).rem_euclid(6.0))
        } else if (max_c - gf).abs() <= 1e-9 {
            60.0 * (((bf - rf) / delta) + 2.0)
        } else {
            60.0 * (((rf - gf) / delta) + 4.0)
        };
        let s = if max_c <= 1e-9 { 0.0 } else { delta / max_c };
        (
            h.clamp(0.0, 360.0),
            s.clamp(0.0, 1.0),
            max_c.clamp(0.0, 1.0),
        )
    }

    pub fn from_hsv_alpha(
        space: ColorSpaceTag,
        hue_deg: f64,
        sat: f64,
        val: f64,
        alpha_permille: u16,
    ) -> Self {
        let h = if hue_deg.is_finite() {
            hue_deg.rem_euclid(360.0)
        } else {
            0.0
        };
        let s = if sat.is_finite() {
            sat.clamp(0.0, 1.0)
        } else {
            0.0
        };
        let v = if val.is_finite() {
            val.clamp(0.0, 1.0)
        } else {
            0.0
        };
        let c = v * s;
        let x = c * (1.0 - ((h / 60.0).rem_euclid(2.0) - 1.0).abs());
        let m = v - c;
        let (r1, g1, b1) = if h < 60.0 {
            (c, x, 0.0)
        } else if h < 120.0 {
            (x, c, 0.0)
        } else if h < 180.0 {
            (0.0, c, x)
        } else if h < 240.0 {
            (0.0, x, c)
        } else if h < 300.0 {
            (x, 0.0, c)
        } else {
            (c, 0.0, x)
        };
        let r = ((r1 + m) * 255.0).round().clamp(0.0, 255.0) as u8;
        let g = ((g1 + m) * 255.0).round().clamp(0.0, 255.0) as u8;
        let b = ((b1 + m) * 255.0).round().clamp(0.0, 255.0) as u8;
        Self::new_rgba_permille(space, r, g, b, alpha_permille)
    }
}

/// Pure controller state for `K-053 KitColorPicker` separating color space, committed color,
/// live drag preview, alpha channel, and text draft.
#[derive(Clone, Debug)]
pub struct ColorPickerState {
    committed: ColorValue,
    preview: ColorValue,
    hue_deg: f64,
    sat: f64,
    val: f64,
    draft_text: String,
    dragging: bool,
    preview_count: usize,
    commit_count: usize,
    popup_open: bool,
    last_error: Option<ColorValidationError>,
}

impl Default for ColorPickerState {
    fn default() -> Self {
        Self::new(ColorValue::default())
    }
}

impl ColorPickerState {
    pub fn new(initial: ColorValue) -> Self {
        let (h, s, v) = initial.to_hsv();
        let draft_text = initial.format_auto_hex();
        Self {
            committed: initial,
            preview: initial,
            hue_deg: h,
            sat: s,
            val: v,
            draft_text,
            dragging: false,
            preview_count: 0,
            commit_count: 0,
            popup_open: false,
            last_error: None,
        }
    }

    pub fn committed(&self) -> ColorValue {
        self.committed
    }

    pub fn preview(&self) -> ColorValue {
        self.preview
    }

    pub fn hsv(&self) -> (f64, f64, f64) {
        (self.hue_deg, self.sat, self.val)
    }

    pub fn draft_text(&self) -> &str {
        &self.draft_text
    }

    pub fn is_dragging(&self) -> bool {
        self.dragging
    }

    pub fn preview_count(&self) -> usize {
        self.preview_count
    }

    pub fn commit_count(&self) -> usize {
        self.commit_count
    }

    pub fn is_popup_open(&self) -> bool {
        self.popup_open
    }

    pub fn open_popup(&mut self) {
        self.popup_open = true;
    }

    pub fn close_popup(&mut self) {
        if self.dragging {
            self.cancel_preview();
        }
        self.popup_open = false;
    }

    pub fn last_error(&self) -> Option<&ColorValidationError> {
        self.last_error.as_ref()
    }

    pub fn set_color_space(&mut self, space: ColorSpaceTag) {
        self.committed.space = space;
        self.preview.space = space;
    }

    /// Echo-free programmatic setter.
    pub fn set_committed_silent(&mut self, color: ColorValue) {
        self.committed = color;
        self.preview = color;
        let (h, s, v) = color.to_hsv();
        if s > 1e-6 && v > 1e-6 {
            self.hue_deg = h;
        }
        if v > 1e-6 {
            self.sat = s;
        }
        self.val = v;
        self.dragging = false;
        self.last_error = None;
        self.draft_text = color.format_auto_hex();
    }

    pub fn set_draft_text(&mut self, text: impl Into<String>) {
        self.draft_text = text.into();
    }

    pub fn begin_drag(&mut self) {
        self.dragging = true;
        self.last_error = None;
    }

    pub fn update_preview_sv(&mut self, sat: f64, val: f64) -> ColorValue {
        self.sat = if sat.is_finite() {
            sat.clamp(0.0, 1.0)
        } else {
            self.sat
        };
        self.val = if val.is_finite() {
            val.clamp(0.0, 1.0)
        } else {
            self.val
        };
        self.preview = ColorValue::from_hsv_alpha(
            self.preview.space,
            self.hue_deg,
            self.sat,
            self.val,
            self.preview.alpha_permille,
        );
        self.draft_text = self.preview.format_auto_hex();
        self.preview_count += 1;
        self.preview
    }

    pub fn update_preview_hue(&mut self, hue_deg: f64) -> ColorValue {
        if hue_deg.is_finite() {
            self.hue_deg = hue_deg.clamp(0.0, 360.0);
        }
        self.preview = ColorValue::from_hsv_alpha(
            self.preview.space,
            self.hue_deg,
            self.sat,
            self.val,
            self.preview.alpha_permille,
        );
        self.draft_text = self.preview.format_auto_hex();
        self.preview_count += 1;
        self.preview
    }

    /// Updates ONLY `alpha_permille` (`0..=1000`), keeping underlying `(r, g, b)` 100% intact even at `alpha == 0`!
    pub fn update_preview_alpha_permille(&mut self, alpha_permille: u16) -> ColorValue {
        self.preview = self.preview.with_alpha_permille(alpha_permille);
        self.draft_text = self.preview.format_auto_hex();
        self.preview_count += 1;
        self.preview
    }

    /// Finishes drag / preview and commits strictly once if `preview != committed`.
    pub fn commit_preview(&mut self) -> Option<ColorValue> {
        self.dragging = false;
        self.last_error = None;
        self.draft_text = self.preview.format_auto_hex();
        if self.preview != self.committed {
            self.committed = self.preview;
            self.commit_count += 1;
            Some(self.committed)
        } else {
            None
        }
    }

    /// Cancels drag / uncommitted preview (`Escape`, finger cancel, or host reject), restoring `committed` with 0 commits.
    pub fn cancel_preview(&mut self) -> ColorValue {
        self.dragging = false;
        self.preview = self.committed;
        let (h, s, v) = self.committed.to_hsv();
        if s > 1e-6 && v > 1e-6 {
            self.hue_deg = h;
        }
        if v > 1e-6 {
            self.sat = s;
        }
        self.val = v;
        self.last_error = None;
        self.draft_text = self.committed.format_auto_hex();
        self.committed
    }

    /// Validates and commits the typed HEX / `rgb(...)` / `rgba(...)` draft text.
    /// Rejects partial HEX (`#256`, `#2563`) or out-of-range channels without mutating `committed`.
    pub fn commit_draft_text(&mut self) -> Result<ColorValue, ColorValidationError> {
        match ColorValue::parse_strict(&self.draft_text, self.committed.space) {
            Ok(parsed) => {
                self.dragging = false;
                self.preview = parsed;
                let (h, s, v) = parsed.to_hsv();
                if s > 1e-6 && v > 1e-6 {
                    self.hue_deg = h;
                }
                if v > 1e-6 {
                    self.sat = s;
                }
                self.val = v;
                self.last_error = None;
                self.draft_text = parsed.format_auto_hex();
                if parsed != self.committed {
                    self.committed = parsed;
                    self.commit_count += 1;
                }
                Ok(parsed)
            }
            Err(err) => {
                self.last_error = Some(err.clone());
                Err(err)
            }
        }
    }
}

// ============================================================================
// K-054 TagInput Pure Stable-ID Chip, IME Guard & Host Policy Model
// ============================================================================

/// Single tag chip separating stable `id` from human-readable `label`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TagItem {
    pub id: String,
    pub label: String,
    pub removable: bool,
}

impl TagItem {
    pub fn new(id: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            removable: true,
        }
    }

    pub fn locked(id: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            removable: false,
        }
    }
}

/// Host-controlled deduplication policy.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TagDedupPolicy {
    /// Allows duplicate display names when they carry distinct stable `id`s (e.g. two `"Lee"` owners `u7` & `u9`).
    ByIdOnly,
    /// Deduplicates by exact case-sensitive `label` (as well as `id`).
    ExactLabel,
    /// Deduplicates by ASCII/Unicode case-insensitive `label` (as well as `id`).
    #[default]
    CaseInsensitiveLabel,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TagRejectReason {
    EmptyLabel,
    DuplicateId(String),
    DuplicateLabel(String),
    MaxCountReached { max: usize },
    TooLong { chars: usize, max_chars: usize },
    NotRemovable(String),
}

impl fmt::Display for TagRejectReason {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyLabel => write!(f, "Tag cannot be empty."),
            Self::DuplicateId(id) => write!(f, "Duplicate tag ID `{id}`."),
            Self::DuplicateLabel(l) => write!(f, "Duplicate tag `{l}` skipped."),
            Self::MaxCountReached { max } => write!(f, "Maximum of {max} tags reached."),
            Self::TooLong { chars, max_chars } => {
                write!(f, "Tag length {chars} exceeds {max_chars} characters.")
            }
            Self::NotRemovable(id) => write!(f, "Tag `{id}` is locked."),
        }
    }
}

#[derive(Clone, Debug)]
pub struct TagInputPolicy {
    pub dedup: TagDedupPolicy,
    pub delimiters: Vec<char>,
    pub max_tags: Option<usize>,
    pub max_tag_chars: usize,
    pub reject_overlong: bool,
}

impl Default for TagInputPolicy {
    fn default() -> Self {
        Self {
            dedup: TagDedupPolicy::CaseInsensitiveLabel,
            delimiters: vec![',', '，', ';', '\n'],
            max_tags: Some(12),
            max_tag_chars: 48,
            reject_overlong: false,
        }
    }
}

/// Focus destination after keyboard navigation or chip removal in `KitTagInput`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TagFocusTarget {
    TextInput,
    Chip(usize),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TagKeyOutcome {
    /// IME composition is active: key must only edit preedit text, NEVER split or delete tags!
    PassToImeEditor,
    NoOp,
    FocusMoved(TagFocusTarget),
    Added(TagItem),
    Removed {
        removed: TagItem,
        next_focus: TagFocusTarget,
    },
    Rejected(TagRejectReason),
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TagBatchReport {
    pub added: Vec<TagItem>,
    pub rejected: Vec<(String, TagRejectReason)>,
}

/// Pure controller state for `K-054 KitTagInput`.
#[derive(Clone, Debug)]
pub struct TagInputState {
    tags: Vec<TagItem>,
    draft: String,
    policy: TagInputPolicy,
    focused_chip: Option<usize>,
    next_seq: u64,
    last_rejection: Option<TagRejectReason>,
}

impl Default for TagInputState {
    fn default() -> Self {
        Self {
            tags: Vec::new(),
            draft: String::new(),
            policy: TagInputPolicy::default(),
            focused_chip: None,
            next_seq: 1,
            last_rejection: None,
        }
    }
}

impl TagInputState {
    pub fn tags(&self) -> &[TagItem] {
        &self.tags
    }

    pub fn draft(&self) -> &str {
        &self.draft
    }

    pub fn policy(&self) -> &TagInputPolicy {
        &self.policy
    }

    pub fn set_policy(&mut self, policy: TagInputPolicy) {
        self.policy = policy;
    }

    pub fn focused_chip(&self) -> Option<usize> {
        self.focused_chip
    }

    pub fn focus_text_input(&mut self) {
        self.focused_chip = None;
    }

    pub fn focus_chip(&mut self, index: usize) -> Option<TagFocusTarget> {
        if index < self.tags.len() {
            self.focused_chip = Some(index);
            Some(TagFocusTarget::Chip(index))
        } else {
            self.focused_chip = None;
            Some(TagFocusTarget::TextInput)
        }
    }

    pub fn last_rejection(&self) -> Option<&TagRejectReason> {
        self.last_rejection.as_ref()
    }

    /// Echo-free programmatic replacement of all tags.
    pub fn set_tags_silent(&mut self, tags: Vec<TagItem>) {
        self.tags = tags;
        if let Some(idx) = self.focused_chip {
            if idx >= self.tags.len() {
                self.focused_chip = None;
            }
        }
        self.last_rejection = None;
    }

    pub fn set_draft_silent(&mut self, draft: impl Into<String>) {
        self.draft = draft.into();
    }

    pub fn is_delimiter(&self, ch: char) -> bool {
        self.policy.delimiters.contains(&ch)
    }

    /// Truncates overlong visual display labels while keeping full `TagItem::label` for accessibility.
    pub fn display_label_for(&self, item: &TagItem) -> String {
        let max_c = self.policy.max_tag_chars.max(4);
        let count = item.label.chars().count();
        if count <= max_c {
            item.label.clone()
        } else {
            let prefix: String = item.label.chars().take(max_c.saturating_sub(1)).collect();
            format!("{prefix}…")
        }
    }

    fn validate_addition(&self, candidate: &TagItem) -> Result<(), TagRejectReason> {
        let trimmed = candidate.label.trim();
        if trimmed.is_empty() {
            return Err(TagRejectReason::EmptyLabel);
        }
        if let Some(max) = self.policy.max_tags {
            if self.tags.len() >= max {
                return Err(TagRejectReason::MaxCountReached { max });
            }
        }
        let char_len = trimmed.chars().count();
        if self.policy.reject_overlong && char_len > self.policy.max_tag_chars {
            return Err(TagRejectReason::TooLong {
                chars: char_len,
                max_chars: self.policy.max_tag_chars,
            });
        }
        if self.tags.iter().any(|t| t.id == candidate.id) {
            return Err(TagRejectReason::DuplicateId(candidate.id.clone()));
        }
        match self.policy.dedup {
            TagDedupPolicy::ByIdOnly => {}
            TagDedupPolicy::ExactLabel => {
                if self.tags.iter().any(|t| t.label == trimmed) {
                    return Err(TagRejectReason::DuplicateLabel(trimmed.to_owned()));
                }
            }
            TagDedupPolicy::CaseInsensitiveLabel => {
                let lower = trimmed.to_lowercase();
                if self.tags.iter().any(|t| t.label.to_lowercase() == lower) {
                    return Err(TagRejectReason::DuplicateLabel(trimmed.to_owned()));
                }
            }
        }
        Ok(())
    }

    /// Attempts to add a tag with an explicit stable `id` (allowing duplicate display names when `ByIdOnly`).
    pub fn add_explicit_tag(&mut self, mut item: TagItem) -> Result<TagItem, TagRejectReason> {
        item.label = item.label.trim().to_owned();
        if let Err(reason) = self.validate_addition(&item) {
            self.last_rejection = Some(reason.clone());
            return Err(reason);
        }
        self.last_rejection = None;
        self.tags.push(item.clone());
        Ok(item)
    }

    fn alloc_tag_id(&mut self, label: &str) -> String {
        let slug: String = label
            .chars()
            .filter(|c| c.is_alphanumeric() || *c == '-' || *c == '_')
            .take(18)
            .collect();
        let seq = self.next_seq;
        self.next_seq += 1;
        if slug.is_empty() {
            format!("tag-{seq}")
        } else {
            format!("tag-{seq}-{}", slug.to_lowercase())
        }
    }

    /// Commits current non-empty draft on `Enter` or delimiter key when `!is_composing`.
    pub fn commit_draft(&mut self, is_composing: bool) -> TagKeyOutcome {
        if is_composing {
            return TagKeyOutcome::PassToImeEditor;
        }
        let trimmed = self.draft.trim().to_owned();
        if trimmed.is_empty() {
            self.draft.clear();
            return TagKeyOutcome::NoOp;
        }
        let id = self.alloc_tag_id(&trimmed);
        let candidate = TagItem::new(id, trimmed);
        match self.add_explicit_tag(candidate) {
            Ok(added) => {
                self.draft.clear();
                self.focused_chip = None;
                TagKeyOutcome::Added(added)
            }
            Err(reason) => TagKeyOutcome::Rejected(reason),
        }
    }

    /// Handles `TextInput` changes or paste bursts containing configured delimiters.
    /// During IME composition (`is_composing == true`), delimiters are left untouched in `draft`!
    pub fn ingest_text_or_paste(&mut self, text: &str, is_composing: bool) -> TagBatchReport {
        if is_composing {
            self.draft = text.to_owned();
            return TagBatchReport::default();
        }
        if !text.chars().any(|c| self.is_delimiter(c)) {
            self.draft = text.to_owned();
            return TagBatchReport::default();
        }

        let mut report = TagBatchReport::default();
        let delims = self.policy.delimiters.clone();
        let ends_with_delim = text
            .chars()
            .next_back()
            .is_some_and(|c| delims.contains(&c));
        let segments: Vec<&str> = text.split(|c| delims.contains(&c)).collect();
        let commit_count = if ends_with_delim {
            segments.len()
        } else {
            segments.len().saturating_sub(1)
        };

        let mut unconsumed_tail = String::new();
        for (idx, seg) in segments.iter().enumerate() {
            if idx >= commit_count {
                unconsumed_tail = (*seg).to_owned();
                break;
            }
            let trimmed = seg.trim();
            if trimmed.is_empty() {
                continue;
            }
            let id = self.alloc_tag_id(trimmed);
            match self.add_explicit_tag(TagItem::new(id, trimmed)) {
                Ok(added) => report.added.push(added),
                Err(reason) => {
                    report.rejected.push((trimmed.to_owned(), reason.clone()));
                    if matches!(reason, TagRejectReason::MaxCountReached { .. }) {
                        // Preserve remaining text after hitting max count so user draft isn't silently lost.
                        let rest = segments[idx..].join(", ");
                        unconsumed_tail = rest.trim().to_owned();
                        break;
                    }
                }
            }
        }
        self.draft = unconsumed_tail;
        report
    }

    pub fn remove_by_id(
        &mut self,
        tag_id: &str,
    ) -> Result<(TagItem, TagFocusTarget), TagRejectReason> {
        let Some(pos) = self.tags.iter().position(|t| t.id == tag_id) else {
            return Err(TagRejectReason::EmptyLabel);
        };
        if !self.tags[pos].removable {
            let err = TagRejectReason::NotRemovable(tag_id.to_owned());
            self.last_rejection = Some(err.clone());
            return Err(err);
        }
        let removed = self.tags.remove(pos);
        self.last_rejection = None;
        let next_focus = if self.tags.is_empty() {
            self.focused_chip = None;
            TagFocusTarget::TextInput
        } else if self.focused_chip.is_some() {
            let next_idx = pos.min(self.tags.len() - 1);
            self.focused_chip = Some(next_idx);
            TagFocusTarget::Chip(next_idx)
        } else {
            TagFocusTarget::TextInput
        };
        Ok((removed, next_focus))
    }

    /// Handles `Backspace` when the text cursor is at byte `0` with no active selection.
    /// Strictly guarded by `is_composing`: IME preedit Backspace NEVER deletes a chip!
    pub fn handle_backspace_at_input_start(
        &mut self,
        is_composing: bool,
        has_selection: bool,
        caret_at_zero: bool,
    ) -> TagKeyOutcome {
        if is_composing {
            return TagKeyOutcome::PassToImeEditor;
        }
        if let Some(idx) = self.focused_chip {
            if let Some(id) = self.tags.get(idx).map(|t| t.id.clone()) {
                return match self.remove_by_id(&id) {
                    Ok((removed, next_focus)) => TagKeyOutcome::Removed {
                        removed,
                        next_focus,
                    },
                    Err(r) => TagKeyOutcome::Rejected(r),
                };
            }
            self.focused_chip = None;
            return TagKeyOutcome::FocusMoved(TagFocusTarget::TextInput);
        }
        if !self.draft.is_empty() || has_selection || !caret_at_zero {
            return TagKeyOutcome::NoOp;
        }
        let Some(last_id) = self.tags.last().map(|t| t.id.clone()) else {
            return TagKeyOutcome::NoOp;
        };
        match self.remove_by_id(&last_id) {
            Ok((removed, next_focus)) => TagKeyOutcome::Removed {
                removed,
                next_focus,
            },
            Err(r) => TagKeyOutcome::Rejected(r),
        }
    }

    /// Keyboard chip traversal (`ArrowLeft` / `ArrowRight`) across chips and the trailing text editor.
    pub fn step_chip_focus(
        &mut self,
        dir: i8,
        is_composing: bool,
        caret_at_zero: bool,
    ) -> TagKeyOutcome {
        if is_composing {
            return TagKeyOutcome::PassToImeEditor;
        }
        if self.tags.is_empty() {
            self.focused_chip = None;
            return TagKeyOutcome::NoOp;
        }
        match (self.focused_chip, dir < 0) {
            (None, true) => {
                if self.draft.is_empty() && caret_at_zero {
                    let last = self.tags.len() - 1;
                    self.focused_chip = Some(last);
                    TagKeyOutcome::FocusMoved(TagFocusTarget::Chip(last))
                } else {
                    TagKeyOutcome::NoOp
                }
            }
            (None, false) => TagKeyOutcome::NoOp,
            (Some(idx), true) => {
                let prev = idx.saturating_sub(1);
                self.focused_chip = Some(prev);
                TagKeyOutcome::FocusMoved(TagFocusTarget::Chip(prev))
            }
            (Some(idx), false) => {
                if idx + 1 < self.tags.len() {
                    self.focused_chip = Some(idx + 1);
                    TagKeyOutcome::FocusMoved(TagFocusTarget::Chip(idx + 1))
                } else {
                    self.focused_chip = None;
                    TagKeyOutcome::FocusMoved(TagFocusTarget::TextInput)
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn date_picker_validates_leap_years_clamps_month_ends_guards_crossed_ranges_and_restores_escape(
    ) {
        // 1. 2024-02-29 valid, 2025-02-29 & 1900-02-29 invalid, 2000-02-29 valid:
        let leap_2024 = CalendarDate::try_new(2024, 2, 29).expect("2024 is leap year");
        assert_eq!(leap_2024.weekday(), Weekday::Thursday);
        assert!(CalendarDate::try_new(2000, 2, 29).is_ok());
        assert!(matches!(
            CalendarDate::try_new(2025, 2, 29),
            Err(DateValidationError::InvalidCalendarDay {
                year: 2025,
                month: 2,
                day: 29,
                max_day: 28
            })
        ));
        assert!(CalendarDate::try_new(1900, 2, 29).is_err());

        // 2. Month-end clamping across month & year paging:
        let jan31_leap = CalendarDate::try_new(2024, 1, 31).unwrap();
        assert_eq!(jan31_leap.step_months_clamped(1), leap_2024);
        let jan31_common = CalendarDate::try_new(2025, 1, 31).unwrap();
        assert_eq!(
            jan31_common.step_months_clamped(1),
            CalendarDate::try_new(2025, 2, 28).unwrap()
        );
        assert_eq!(
            leap_2024.step_months_clamped(12),
            CalendarDate::try_new(2025, 2, 28).unwrap()
        );

        // 3. Civil days roundtrip (zero timezone shift across centuries):
        for &(y, m, d) in &[
            (1970, 1, 1),
            (1999, 12, 31),
            (2024, 2, 29),
            (2025, 3, 1),
            (2099, 11, 30),
        ] {
            let dt = CalendarDate::try_new(y, m, d).unwrap();
            assert_eq!(CalendarDate::from_civil_days(dt.to_civil_days()), dt);
        }

        // 4. Draft vs committed separation, invalid draft rejection, disabled dates & crossed ranges:
        let mut st = DatePickerState::new(leap_2024);
        st.set_week_start(WeekStart::Monday);
        st.set_bounds(
            Some(CalendarDate::try_new(2024, 2, 1).unwrap()),
            Some(CalendarDate::try_new(2025, 12, 31).unwrap()),
        );
        let disabled_holiday = CalendarDate::try_new(2024, 3, 5).unwrap();
        st.set_disabled_dates([disabled_holiday]);
        st.set_committed_silent(Some(leap_2024));
        assert_eq!(st.draft_text(), "2024-02-29");

        st.set_draft_text("2025-02-29");
        assert!(matches!(
            st.commit_draft_text(),
            Err(DateValidationError::InvalidCalendarDay { .. })
        ));
        assert_eq!(
            st.committed(),
            Some(leap_2024),
            "invalid 2025-02-29 draft must never overwrite committed 2024-02-29"
        );
        st.cancel_and_restore();
        assert_eq!(st.draft_text(), "2024-02-29");
        assert!(st.last_error().is_none());

        assert!(matches!(
            st.commit_date(disabled_holiday),
            Err(DateValidationError::DisabledDate(d)) if d == disabled_holiday
        ));
        assert_eq!(st.committed(), Some(leap_2024));

        // Crossed range rejection vs normalization:
        st.set_range_mode(true, DateRangeCrossPolicy::RejectCrossed);
        let mar10 = CalendarDate::try_new(2024, 3, 10).unwrap();
        let mar02 = CalendarDate::try_new(2024, 3, 2).unwrap();
        assert!(matches!(
            st.commit_range(mar10, mar02),
            Err(DateValidationError::CrossedRange { .. })
        ));
        st.set_range_mode(true, DateRangeCrossPolicy::AutoNormalizeSwap);
        let norm = st
            .commit_range(mar10, mar02)
            .expect("swap policy normalizes");
        assert_eq!(norm.start, mar02);
        assert_eq!(norm.end, mar10);

        let grid = st.build_month_grid();
        assert_eq!(st.week_start().headers()[0], "Mo");
        assert!(grid
            .iter()
            .any(|c| c.date == disabled_holiday && c.is_disabled));
    }

    #[test]
    fn time_picker_roundtrips_00_00_12_00_23_59_in_12h_24h_and_resolves_15m_end_of_day() {
        // Every single minute 0..1440 must round-trip losslessly in both 24h and 12h formats!
        for m in 0..1440u16 {
            let t = LocalTime::try_from_minutes(m).unwrap();
            let s24 = t.format_with(TimeClockFormat::H24);
            let s12 = t.format_with(TimeClockFormat::H12);
            assert_eq!(LocalTime::parse_flexible(&s24), Ok(t));
            assert_eq!(LocalTime::parse_flexible(&s12), Ok(t));
        }
        assert_eq!(LocalTime::MIDNIGHT.format_24(), "00:00");
        assert_eq!(LocalTime::MIDNIGHT.format_12(), "12:00 AM");
        assert_eq!(LocalTime::NOON.format_24(), "12:00");
        assert_eq!(LocalTime::NOON.format_12(), "12:00 PM");
        assert_eq!(LocalTime::END_OF_DAY.format_24(), "23:59");
        assert_eq!(LocalTime::END_OF_DAY.format_12(), "11:59 PM");

        // 15-minute step vs 23:59 end-of-day policy:
        let mut st = TimePickerState::default();
        st.set_step_minutes(15, TimeEndOfDayPolicy::Include2359Terminal);
        let slots_with_end = st.generate_slots();
        assert_eq!(slots_with_end.first().copied(), Some(LocalTime::MIDNIGHT));
        assert_eq!(
            slots_with_end[slots_with_end.len() - 2],
            LocalTime::try_from_hm(23, 45).unwrap()
        );
        assert_eq!(slots_with_end.last().copied(), Some(LocalTime::END_OF_DAY));

        st.set_committed_silent(Some(LocalTime::try_from_hm(23, 45).unwrap()));
        assert_eq!(st.step_committed(1), Some(LocalTime::END_OF_DAY));
        assert_eq!(
            st.step_committed(-1),
            Some(LocalTime::try_from_hm(23, 45).unwrap())
        );

        st.set_step_minutes(15, TimeEndOfDayPolicy::StrictStepMultiple);
        let strict_slots = st.generate_slots();
        assert_eq!(
            strict_slots.last().copied(),
            Some(LocalTime::try_from_hm(23, 45).unwrap())
        );

        // Invalid input never overwrites committed value; Escape restores formatted text:
        st.set_committed_silent(Some(LocalTime::END_OF_DAY));
        st.set_clock_format(TimeClockFormat::H12);
        assert_eq!(st.draft_text(), "11:59 PM");
        st.set_draft_text("25:99");
        assert!(st.commit_draft_text().is_err());
        assert_eq!(st.committed(), Some(LocalTime::END_OF_DAY));
        st.cancel_and_restore();
        assert_eq!(st.draft_text(), "11:59 PM");
    }

    #[test]
    fn color_picker_preserves_rgb_at_zero_alpha_rejects_partial_hex_and_commits_drag_once() {
        let initial = ColorValue::new_rgba_permille(ColorSpaceTag::Srgb, 37, 99, 235, 1000);
        let mut st = ColorPickerState::new(initial);
        assert_eq!(st.draft_text(), "#2563EB");

        // 1. Alpha = 0 preserves original RGB (37, 99, 235) and restores cleanly!
        let zero_a = st.update_preview_alpha_permille(0);
        assert_eq!((zero_a.r, zero_a.g, zero_a.b), (37, 99, 235));
        assert_eq!(zero_a.alpha_permille, 0);
        assert_eq!(zero_a.format_hex8(), "#2563EB00");
        let restored_a = st.update_preview_alpha_permille(1000);
        assert_eq!(restored_a, initial);

        // Semi-transparent HEX8 <-> RGBA roundtrip error strictly <= 1/255 alpha step, 0 RGB error:
        let semi = ColorValue::new_rgba_permille(ColorSpaceTag::Srgb, 220, 38, 38, 502);
        let hex8 = semi.format_hex8();
        let parsed_hex8 = ColorValue::parse_strict(&hex8, ColorSpaceTag::Srgb).unwrap();
        assert_eq!((parsed_hex8.r, parsed_hex8.g, parsed_hex8.b), (220, 38, 38));
        assert!(
            (parsed_hex8.alpha_f32() - semi.alpha_f32()).abs() <= (1.0 / 255.0) + 1e-4,
            "8-bit HEX alpha quantization error bounded within 1/255"
        );
        let css = semi.format_rgba_css();
        assert_eq!(
            ColorValue::parse_strict(&css, ColorSpaceTag::Srgb).unwrap(),
            semi
        );

        // 2. Partial HEX and out-of-range numeric drafts are rejected with zero pollution:
        for bad in [
            "#25",
            "#256",
            "#2563",
            "#2563E",
            "rgb(300, 10, 20)",
            "rgba(1, 2, 3, 1.5)",
        ] {
            st.set_draft_text(bad);
            assert!(
                st.commit_draft_text().is_err(),
                "expected `{bad}` to be rejected"
            );
            assert_eq!(st.committed(), initial);
        }
        st.cancel_preview();
        assert_eq!(st.draft_text(), "#2563EB");
        assert_eq!(st.commit_count(), 0);

        // 3. 100 continuous drag moves emit 0 commits; cancel restores original; release commits strictly 1!
        st.begin_drag();
        for i in 1..=50 {
            st.update_preview_sv((i as f64) / 50.0, 0.85);
        }
        assert_eq!(st.commit_count(), 0);
        assert_eq!(st.cancel_preview(), initial);
        assert_eq!(st.commit_count(), 0);

        st.begin_drag();
        for i in 1..=100 {
            st.update_preview_hue((i as f64) * 2.4);
        }
        assert_eq!(st.commit_count(), 0);
        let committed = st.commit_preview().expect("changed drag commits once");
        assert_eq!(st.commit_count(), 1);
        assert_eq!(st.committed(), committed);
        assert!(
            st.commit_preview().is_none(),
            "second release with no change emits 0"
        );
    }

    #[test]
    fn tag_input_guards_ime_comma_and_backspace_dedups_paste_supports_duplicate_labels_by_id_and_caps_count(
    ) {
        let mut st = TagInputState::default();
        st.set_policy(TagInputPolicy {
            max_tags: Some(4),
            ..TagInputPolicy::default()
        });

        // 1. During IME preedit (`is_composing = true`), comma and Backspace NEVER split or delete tags!
        let _ = st
            .add_explicit_tag(TagItem::new("t-seed", "Makepad"))
            .unwrap();
        let rep_ime = st.ingest_text_or_paste("中文,输入", true);
        assert!(rep_ime.added.is_empty());
        assert_eq!(st.draft(), "中文,输入");
        assert_eq!(st.commit_draft(true), TagKeyOutcome::PassToImeEditor);
        st.set_draft_silent("");
        assert_eq!(
            st.handle_backspace_at_input_start(true, false, true),
            TagKeyOutcome::PassToImeEditor
        );
        assert_eq!(
            st.tags().len(),
            1,
            "IME backspace must never delete previous chip"
        );

        // 2. Paste deduplication + max_tags cap:
        let rep = st.ingest_text_or_paste("Rust, makepad, WebGL2, rust, Wasm, Extra,", false);
        // "makepad" and second "rust" skipped by CaseInsensitiveLabel; "Rust", "WebGL2", "Wasm" reach max_tags = 4; "Extra" rejected by MaxCountReached!
        assert_eq!(rep.added.len(), 3);
        assert_eq!(st.tags().len(), 4);
        assert!(rep
            .rejected
            .iter()
            .any(|(_, r)| matches!(r, TagRejectReason::DuplicateLabel(_))));
        assert!(rep
            .rejected
            .iter()
            .any(|(_, r)| matches!(r, TagRejectReason::MaxCountReached { max: 4 })));

        // 3. Duplicate display names with distinct stable IDs under `ByIdOnly`:
        let mut by_id = TagInputState::default();
        by_id.set_policy(TagInputPolicy {
            dedup: TagDedupPolicy::ByIdOnly,
            max_tags: Some(8),
            ..TagInputPolicy::default()
        });
        by_id
            .add_explicit_tag(TagItem::new("owner-u7", "Lee"))
            .expect("first Lee");
        by_id
            .add_explicit_tag(TagItem::new("owner-u9", "Lee"))
            .expect("second Lee with distinct ID");
        assert_eq!(by_id.tags().len(), 2);
        assert!(matches!(
            by_id.add_explicit_tag(TagItem::new("owner-u7", "Lee")),
            Err(TagRejectReason::DuplicateId(_))
        ));

        // 4. Keyboard traversal & deleting last item returns focus cleanly to TextInput:
        assert_eq!(
            by_id.step_chip_focus(-1, false, true),
            TagKeyOutcome::FocusMoved(TagFocusTarget::Chip(1))
        );
        let out1 = by_id.handle_backspace_at_input_start(false, false, true);
        assert!(matches!(
            out1,
            TagKeyOutcome::Removed {
                next_focus: TagFocusTarget::Chip(0),
                ..
            }
        ));
        let out2 = by_id.handle_backspace_at_input_start(false, false, true);
        assert!(matches!(
            out2,
            TagKeyOutcome::Removed {
                next_focus: TagFocusTarget::TextInput,
                ..
            }
        ));
        assert!(by_id.tags().is_empty());
    }
}
