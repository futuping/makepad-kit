//! Pure metrics and keyboard/editing state-machine helpers for optional `forms` controls.
use crate::SelectOption;

/// Multi-line CSS border-box dimensions for `KitTextArea`, aligned with shadcn/ui Base Textarea
/// (`min-h-16 rounded-lg border px-2.5 py-2 md:text-sm`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TextAreaMetrics {
    pub min_height_px: u16,
    pub default_height_px: u16,
    pub min_rows: u8,
    pub row_advance_px: u8,
    pub radius_px: u8,
    pub padding_x_px: u8,
    pub padding_y_px: u8,
    pub font_px: f32,
    pub line_spacing: f32,
}

impl TextAreaMetrics {
    pub const TEMPLATE: &'static str = "KitTextArea";
    pub const DEFAULT: Self = Self {
        min_height_px: 64,
        default_height_px: 84,
        min_rows: 3,
        row_advance_px: 20,
        radius_px: 10,
        padding_x_px: 10,
        padding_y_px: 8,
        font_px: 14.0,
        line_spacing: 1.35,
    };

    /// Computes the minimum logical pixel border-box height for `rows` visible lines,
    /// including `1px` top/bottom borders and `padding_y_px` vertical padding, clamped
    /// to at least `min_height_px` (`64px`, `min-h-16`).
    pub const fn height_for_rows(self, rows: u8) -> u16 {
        let clamped_rows = if rows < 1 { 1 } else { rows as u16 };
        let chrome_y = (self.padding_y_px as u16) * 2 + 2;
        let candidate = clamped_rows * (self.row_advance_px as u16) + chrome_y;
        if candidate < self.min_height_px {
            self.min_height_px
        } else {
            candidate
        }
    }
}

/// Snapshot of editor state and key modifiers when `Enter` / `NumpadEnter` is pressed in `KitTextArea`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TextAreaEnterContext {
    pub enabled: bool,
    pub read_only: bool,
    /// `true` while an IME preedit session is active or in the same redraw frame that just committed one.
    pub composing: bool,
    /// Whether explicit `Cmd+Enter` (Apple) / `Ctrl+Enter` (other platforms) submission is enabled.
    pub submit_on_shortcut: bool,
    /// Platform primary command modifier (`Cmd` on Apple, `Ctrl` elsewhere; either on Web).
    pub primary_modifier: bool,
    pub shift: bool,
    pub alt: bool,
    pub is_repeat: bool,
}

/// Pure, deterministic outcome for an `Enter` / `NumpadEnter` key-down inside `KitTextArea`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TextAreaEnterDecision {
    /// Finalize active IME composition in place: zero newlines inserted, zero submit actions emitted.
    CompleteComposition,
    /// Insert a single `\n` at the current selection and emit `Changed` once (zero submit actions).
    InsertNewline,
    /// Emit a single explicit submission intent (`Submitted` / `Returned`) with zero extra newlines.
    Submit,
    /// Swallow held-down shortcut key-repeat so holding `Cmd/Ctrl+Enter` neither submits twice nor inserts `\n`.
    SuppressRepeat,
    /// Ignore the key press (disabled, read-only, or disabled/modified primary chord).
    Ignore,
}

/// Decides how `KitTextArea` handles `Enter` / `NumpadEnter` without GUI or platform coupling.
pub const fn decide_textarea_enter(ctx: TextAreaEnterContext) -> TextAreaEnterDecision {
    if !ctx.enabled {
        return TextAreaEnterDecision::Ignore;
    }
    if ctx.composing {
        return TextAreaEnterDecision::CompleteComposition;
    }
    if ctx.read_only {
        return TextAreaEnterDecision::Ignore;
    }
    if ctx.primary_modifier {
        if ctx.shift || ctx.alt || !ctx.submit_on_shortcut {
            return TextAreaEnterDecision::Ignore;
        }
        if ctx.is_repeat {
            return TextAreaEnterDecision::SuppressRepeat;
        }
        return TextAreaEnterDecision::Submit;
    }
    TextAreaEnterDecision::InsertNewline
}

/// Single-line `InputGroup` metrics for `KitPasswordInput` (`K-014`), aligned with
/// `shadcn/ui` `base-nova` (`h-8 rounded-lg` + `icon-xs` `24×24` trailing reveal button).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PasswordInputMetrics {
    pub height_px: u8,
    pub radius_px: u8,
    pub padding_left_px: u8,
    pub padding_right_px: u8,
    pub toggle_side_px: u8,
    pub toggle_radius_px: u8,
    pub toggle_icon_px: u8,
    pub font_px: f32,
}

impl PasswordInputMetrics {
    pub const TEMPLATE: &'static str = "KitPasswordInput";
    pub const DEFAULT: Self = Self {
        height_px: 32,
        radius_px: 10,
        padding_left_px: 10,
        padding_right_px: 4,
        toggle_side_px: 24,
        toggle_radius_px: 7,
        toggle_icon_px: 14,
        font_px: 14.0,
    };
}

/// Returns a constant-width, plaintext-free status token for telemetry/UI summaries
/// so password values (and exact character lengths) never leak into logs or screenshots.
pub const fn redact_secret_preview(is_empty: bool) -> &'static str {
    if is_empty {
        "empty"
    } else {
        "••••••••"
    }
}

/// Single-line `InputGroup` metrics for `KitSearchInput` (`K-018`), aligned with
/// `shadcn/ui` `base-nova` (`h-8 rounded-lg` + leading `16×16` search icon + trailing `24×24` clear).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SearchInputMetrics {
    pub height_px: u8,
    pub radius_px: u8,
    pub padding_left_px: u8,
    pub padding_right_px: u8,
    pub gap_px: u8,
    pub lead_icon_px: u8,
    pub clear_side_px: u8,
    pub clear_radius_px: u8,
    pub clear_icon_px: u8,
    pub font_px: f32,
}

impl SearchInputMetrics {
    pub const TEMPLATE: &'static str = "KitSearchInput";
    pub const DEFAULT: Self = Self {
        height_px: 32,
        radius_px: 10,
        padding_left_px: 10,
        padding_right_px: 4,
        gap_px: 4,
        lead_icon_px: 16,
        clear_side_px: 24,
        clear_radius_px: 7,
        clear_icon_px: 14,
        font_px: 14.0,
    };
}

/// Pure IME-aware query generation tracker for `KitSearchInput` (`K-018`).
///
/// - Suppresses search query emissions while an IME preedit session is active.
/// - Emits `(epoch, committed_query)` once when non-composing text changes or an IME candidate commits.
/// - Bumps `epoch` on explicit clear to invalidate stale in-flight async requests, while refusing
///   duplicate clear emissions when the search state is already empty.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SearchInputTracker {
    epoch: u64,
    last_emitted_query: String,
    had_uncommitted_preedit: bool,
}

impl SearchInputTracker {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn epoch(&self) -> u64 {
        self.epoch
    }

    pub fn last_emitted_query(&self) -> &str {
        &self.last_emitted_query
    }

    /// Processes a user edit or IME composition transition.
    /// Returns `Some((new_epoch, query))` only when `!composing` and `text` differs from
    /// `last_emitted_query`.
    pub fn on_edit(&mut self, text: &str, composing: bool) -> Option<(u64, String)> {
        if composing {
            self.had_uncommitted_preedit = true;
            return None;
        }
        self.had_uncommitted_preedit = false;
        if text == self.last_emitted_query {
            return None;
        }
        self.epoch += 1;
        self.last_emitted_query.clear();
        self.last_emitted_query.push_str(text);
        Some((self.epoch, self.last_emitted_query.clone()))
    }

    /// Processes an explicit user clear gesture.
    /// Returns `Some(new_epoch)` (invalidating older in-flight queries) only when there was
    /// committed query text, current draft text, or active preedit; returns `None` when already empty.
    pub fn on_clear(&mut self, current_text: &str) -> Option<u64> {
        if current_text.is_empty()
            && self.last_emitted_query.is_empty()
            && !self.had_uncommitted_preedit
        {
            return None;
        }
        self.had_uncommitted_preedit = false;
        self.last_emitted_query.clear();
        self.epoch += 1;
        Some(self.epoch)
    }

    /// Synchronizes programmatic host text silently (bumps `epoch` to invalidate stale responses
    /// without emitting any user query/clear echo).
    pub fn on_programmatic_sync(&mut self, text: &str) {
        self.had_uncommitted_preedit = false;
        if self.last_emitted_query != text {
            self.epoch += 1;
            self.last_emitted_query.clear();
            self.last_emitted_query.push_str(text);
        }
    }
}

// ============================================================================
// K-015 KitNumberInput — Fixed-point decimal stepping & separated draft model
// ============================================================================

/// Single-line `InputGroup` metrics for `KitNumberInput` (`K-015`), aligned with
/// `shadcn/ui` `base-nova` (`h-8 rounded-lg` + trailing `24×24` `−` and `+` steppers).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NumberInputMetrics {
    pub height_px: u8,
    pub radius_px: u8,
    pub padding_left_px: u8,
    pub padding_right_px: u8,
    pub stepper_side_px: u8,
    pub stepper_radius_px: u8,
    pub stepper_icon_px: u8,
    pub stepper_gap_px: u8,
    pub font_px: f32,
}

impl NumberInputMetrics {
    pub const TEMPLATE: &'static str = "KitNumberInput";
    pub const DEFAULT: Self = Self {
        height_px: 32,
        radius_px: 10,
        padding_left_px: 10,
        padding_right_px: 4,
        stepper_side_px: 24,
        stepper_radius_px: 7,
        stepper_icon_px: 14,
        stepper_gap_px: 2,
        font_px: 14.0,
    };
}

pub const MAX_DECIMAL_SCALE: u8 = 9;

pub const fn pow10_i128(scale: u8) -> i128 {
    let clamped = if scale > MAX_DECIMAL_SCALE {
        MAX_DECIMAL_SCALE
    } else {
        scale
    };
    let mut out = 1i128;
    let mut i = 0;
    while i < clamped {
        out *= 10;
        i += 1;
    }
    out
}

/// Infers decimal scale (`0..=9`) from a step size so `step = 0.1` uses exact `10^1` fixed-point
/// and `0.1` added 10 times equals exact `"1"` (`1.0`) without IEEE-754 drift.
pub fn infer_decimal_scale(step: f64, min_precision: u8) -> u8 {
    let floor_p = min_precision.min(MAX_DECIMAL_SCALE);
    if !step.is_finite() || step <= 0.0 {
        return floor_p;
    }
    let abs_step = step.abs();
    for p in floor_p..=MAX_DECIMAL_SCALE {
        let factor = pow10_i128(p) as f64;
        let scaled = abs_step * factor;
        if (scaled - scaled.round()).abs() <= 1e-7 {
            return p;
        }
    }
    MAX_DECIMAL_SCALE
}

pub fn f64_to_fixed(value: f64, scale: u8) -> Option<i128> {
    if !value.is_finite() {
        return None;
    }
    let factor = pow10_i128(scale) as f64;
    let scaled = (value * factor).round();
    if !scaled.is_finite() || scaled < (i128::MIN as f64 / 2.0) || scaled > (i128::MAX as f64 / 2.0)
    {
        return None;
    }
    Some(scaled as i128)
}

pub fn fixed_to_f64(scaled: i128, scale: u8) -> f64 {
    let factor = pow10_i128(scale) as f64;
    let v = (scaled as f64) / factor;
    if v == 0.0 {
        0.0
    } else {
        v
    }
}

/// Formats a fixed-point `scaled` integer with `scale` decimal places, trimming trailing
/// fractional zeros so `10` at `scale = 1` (`10 * 0.1`) formats as `"1"` and never `"-0"`.
pub fn format_fixed_decimal(scaled: i128, scale: u8) -> String {
    if scaled == 0 {
        return "0".to_owned();
    }
    let s = scale.min(MAX_DECIMAL_SCALE);
    let factor = pow10_i128(s);
    let neg = scaled < 0;
    let abs = scaled.unsigned_abs();
    let int_part = abs / (factor as u128);
    let frac_part = abs % (factor as u128);
    let sign = if neg { "-" } else { "" };
    if s == 0 || frac_part == 0 {
        return format!("{sign}{int_part}");
    }
    let mut frac = format!("{:0width$}", frac_part, width = s as usize);
    while frac.ends_with('0') {
        frac.pop();
    }
    format!("{sign}{int_part}.{frac}")
}

/// Validation constraints and decimal scaling policy for `KitNumberInput`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NumberInputSpec {
    pub min: Option<f64>,
    pub max: Option<f64>,
    pub step: f64,
    pub precision: Option<u8>,
    pub allow_empty: bool,
}

impl Default for NumberInputSpec {
    fn default() -> Self {
        Self {
            min: None,
            max: None,
            step: 1.0,
            precision: None,
            allow_empty: false,
        }
    }
}

impl NumberInputSpec {
    pub fn scale(self) -> u8 {
        let min_p = self.precision.unwrap_or(0).min(MAX_DECIMAL_SCALE);
        let mut p = infer_decimal_scale(self.step, min_p);
        if let Some(lo) = self.min {
            p = infer_decimal_scale(lo, p);
        }
        if let Some(hi) = self.max {
            p = infer_decimal_scale(hi, p);
        }
        if let Some(explicit) = self.precision {
            p = p.min(explicit.min(MAX_DECIMAL_SCALE));
        }
        p
    }

    pub fn effective_bounds(self) -> (Option<f64>, Option<f64>) {
        let lo = self.min.filter(|v| v.is_finite());
        let hi = self.max.filter(|v| v.is_finite());
        match (lo, hi) {
            (Some(a), Some(b)) if a > b => (Some(a), Some(a)),
            pair => pair,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum NumberInputError {
    Empty,
    Incomplete,
    InvalidFormat,
    OutOfRange { min: Option<f64>, max: Option<f64> },
}

impl NumberInputError {
    pub fn message(self) -> String {
        match self {
            Self::Empty => "Enter a number.".to_owned(),
            Self::Incomplete => "Complete the number before confirming.".to_owned(),
            Self::InvalidFormat => "Enter a valid finite number.".to_owned(),
            Self::OutOfRange {
                min: Some(lo),
                max: Some(hi),
            } => format!("Value must be between {lo} and {hi}."),
            Self::OutOfRange {
                min: Some(lo),
                max: None,
            } => format!("Value must be at least {lo}."),
            Self::OutOfRange {
                min: None,
                max: Some(hi),
            } => format!("Value must be at most {hi}."),
            Self::OutOfRange {
                min: None,
                max: None,
            } => "Value is out of range.".to_owned(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum NumberDraftStatus {
    Empty,
    Incomplete,
    Valid(f64),
    Invalid(NumberInputError),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum NumberCommitOutcome {
    Committed(Option<f64>),
    Unchanged(Option<f64>),
    ControlledIntent(Option<f64>),
}

/// Pure state separating `draft: String` from `committed: Option<f64>` for `KitNumberInput`.
#[derive(Clone, Debug, PartialEq)]
pub struct NumberInputState {
    pub spec: NumberInputSpec,
    committed: Option<f64>,
    committed_scaled: Option<i128>,
    draft: String,
    last_error: Option<NumberInputError>,
}

impl NumberInputState {
    pub fn new(spec: NumberInputSpec, initial: Option<f64>) -> Self {
        let mut s = Self {
            spec,
            committed: None,
            committed_scaled: None,
            draft: String::new(),
            last_error: None,
        };
        s.set_value_programmatic(initial);
        s
    }

    pub fn committed(&self) -> Option<f64> {
        self.committed
    }

    pub fn draft(&self) -> &str {
        &self.draft
    }

    pub fn last_error(&self) -> Option<NumberInputError> {
        self.last_error
    }

    pub fn can_step_down(&self) -> bool {
        let (lo, _) = self.spec.effective_bounds();
        let Some(min_v) = lo else {
            return true;
        };
        let scale = self.spec.scale();
        let Some(min_s) = f64_to_fixed(min_v, scale) else {
            return true;
        };
        match self.base_scaled_for_step(scale) {
            Some(cur) => cur > min_s,
            None => true,
        }
    }

    pub fn can_step_up(&self) -> bool {
        let (_, hi) = self.spec.effective_bounds();
        let Some(max_v) = hi else {
            return true;
        };
        let scale = self.spec.scale();
        let Some(max_s) = f64_to_fixed(max_v, scale) else {
            return true;
        };
        match self.base_scaled_for_step(scale) {
            Some(cur) => cur < max_s,
            None => true,
        }
    }

    /// Echo-free programmatic write / rollback: formats `draft` canonically and clears validation error.
    pub fn set_value_programmatic(&mut self, value: Option<f64>) {
        self.last_error = None;
        let scale = self.spec.scale();
        let (lo, hi) = self.spec.effective_bounds();
        match value.filter(|v| v.is_finite()) {
            Some(v) => {
                let mut clamped = v;
                if let Some(min_v) = lo {
                    clamped = clamped.max(min_v);
                }
                if let Some(max_v) = hi {
                    clamped = clamped.min(max_v);
                }
                let scaled = f64_to_fixed(clamped, scale).unwrap_or(0);
                self.committed_scaled = Some(scaled);
                self.committed = Some(fixed_to_f64(scaled, scale));
                self.draft = format_fixed_decimal(scaled, scale);
            }
            None => {
                self.committed_scaled = None;
                self.committed = None;
                self.draft.clear();
            }
        }
    }

    /// Reverts `draft` back to the last `committed` value without emitting user actions.
    pub fn revert_draft_to_committed(&mut self) {
        self.last_error = None;
        let scale = self.spec.scale();
        match self.committed_scaled {
            Some(scaled) => {
                self.draft = format_fixed_decimal(scaled, scale);
            }
            None => {
                self.draft.clear();
            }
        }
    }

    /// Updates `draft` during live user typing/pasting without touching `committed`.
    /// Intermediate tokens such as `""`, `"-"`, `"."`, `"-."`, `"0."` remain freely editable.
    pub fn set_draft(&mut self, raw: &str) -> NumberDraftStatus {
        self.draft.clear();
        self.draft.push_str(raw);
        let status = self.inspect_draft(raw);
        // Clear stale commit error as soon as the user edits back toward a valid or partial draft.
        if matches!(
            status,
            NumberDraftStatus::Valid(_) | NumberDraftStatus::Incomplete | NumberDraftStatus::Empty
        ) {
            self.last_error = None;
        }
        status
    }

    pub fn inspect_draft(&self, raw: &str) -> NumberDraftStatus {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            return NumberDraftStatus::Empty;
        }
        if matches!(trimmed, "-" | "+" | "." | "-." | "+.") {
            return NumberDraftStatus::Incomplete;
        }
        let lower = trimmed.to_ascii_lowercase();
        if lower.contains("nan") || lower.contains("inf") {
            return NumberDraftStatus::Invalid(NumberInputError::InvalidFormat);
        }
        let Ok(parsed) = trimmed.parse::<f64>() else {
            return NumberDraftStatus::Invalid(NumberInputError::InvalidFormat);
        };
        if !parsed.is_finite() {
            return NumberDraftStatus::Invalid(NumberInputError::InvalidFormat);
        }
        let scale = self.spec.scale();
        let Some(scaled) = f64_to_fixed(parsed, scale) else {
            return NumberDraftStatus::Invalid(NumberInputError::InvalidFormat);
        };
        let quant = fixed_to_f64(scaled, scale);
        let (lo, hi) = self.spec.effective_bounds();
        if let Some(min_v) = lo {
            if quant < min_v - 1e-12 {
                return NumberDraftStatus::Invalid(NumberInputError::OutOfRange {
                    min: lo,
                    max: hi,
                });
            }
        }
        if let Some(max_v) = hi {
            if quant > max_v + 1e-12 {
                return NumberDraftStatus::Invalid(NumberInputError::OutOfRange {
                    min: lo,
                    max: hi,
                });
            }
        }
        NumberDraftStatus::Valid(quant)
    }

    /// Validates and commits `draft` on `Enter` or blur. Never mutates `committed` on validation error
    /// or when `controlled == true`.
    pub fn commit_draft(
        &mut self,
        controlled: bool,
    ) -> Result<NumberCommitOutcome, NumberInputError> {
        let scale = self.spec.scale();
        match self.inspect_draft(&self.draft) {
            NumberDraftStatus::Empty => {
                if !self.spec.allow_empty {
                    let err = NumberInputError::Empty;
                    self.last_error = Some(err);
                    return Err(err);
                }
                self.last_error = None;
                if controlled {
                    if self.committed.is_none() {
                        self.draft.clear();
                        Ok(NumberCommitOutcome::Unchanged(None))
                    } else {
                        Ok(NumberCommitOutcome::ControlledIntent(None))
                    }
                } else {
                    let changed = self.committed.is_some();
                    self.committed = None;
                    self.committed_scaled = None;
                    self.draft.clear();
                    if changed {
                        Ok(NumberCommitOutcome::Committed(None))
                    } else {
                        Ok(NumberCommitOutcome::Unchanged(None))
                    }
                }
            }
            NumberDraftStatus::Incomplete => {
                let err = NumberInputError::Incomplete;
                self.last_error = Some(err);
                Err(err)
            }
            NumberDraftStatus::Invalid(err) => {
                self.last_error = Some(err);
                Err(err)
            }
            NumberDraftStatus::Valid(val) => {
                self.last_error = None;
                let scaled = f64_to_fixed(val, scale).unwrap_or(0);
                let canon_val = fixed_to_f64(scaled, scale);
                let canon_txt = format_fixed_decimal(scaled, scale);
                if controlled {
                    if self.committed_scaled == Some(scaled) {
                        self.draft = canon_txt;
                        Ok(NumberCommitOutcome::Unchanged(Some(canon_val)))
                    } else {
                        Ok(NumberCommitOutcome::ControlledIntent(Some(canon_val)))
                    }
                } else {
                    let changed = self.committed_scaled != Some(scaled);
                    self.committed_scaled = Some(scaled);
                    self.committed = Some(canon_val);
                    self.draft = canon_txt;
                    if changed {
                        Ok(NumberCommitOutcome::Committed(Some(canon_val)))
                    } else {
                        Ok(NumberCommitOutcome::Unchanged(Some(canon_val)))
                    }
                }
            }
        }
    }

    fn base_scaled_for_step(&self, scale: u8) -> Option<i128> {
        if let NumberDraftStatus::Valid(v) = self.inspect_draft(&self.draft) {
            if let Some(s) = f64_to_fixed(v, scale) {
                return Some(s);
            }
        }
        if let Some(s) = self.committed_scaled {
            return Some(s);
        }
        let (lo, hi) = self.spec.effective_bounds();
        let mut seed = 0.0f64;
        if let Some(min_v) = lo {
            seed = seed.max(min_v);
        }
        if let Some(max_v) = hi {
            seed = seed.min(max_v);
        }
        f64_to_fixed(seed, scale)
    }

    /// Steps by `delta_steps * spec.step` using exact decimal fixed-point integer arithmetic.
    pub fn step_by(&mut self, delta_steps: i64, controlled: bool) -> Option<f64> {
        if delta_steps == 0 {
            return None;
        }
        let step_abs = if self.spec.step.is_finite() && self.spec.step > 0.0 {
            self.spec.step
        } else {
            1.0
        };
        let scale = self.spec.scale();
        let step_scaled = f64_to_fixed(step_abs, scale).unwrap_or(1).max(1);
        let base = self.base_scaled_for_step(scale)?;
        let mut next = base.saturating_add((delta_steps as i128).saturating_mul(step_scaled));
        let (lo, hi) = self.spec.effective_bounds();
        if let Some(min_v) = lo {
            if let Some(min_s) = f64_to_fixed(min_v, scale) {
                next = next.max(min_s);
            }
        }
        if let Some(max_v) = hi {
            if let Some(max_s) = f64_to_fixed(max_v, scale) {
                next = next.min(max_s);
            }
        }
        let next_val = fixed_to_f64(next, scale);
        if controlled {
            if self.committed_scaled == Some(next) {
                return None;
            }
            return Some(next_val);
        }
        self.last_error = None;
        let changed =
            self.committed_scaled != Some(next) || self.draft != format_fixed_decimal(next, scale);
        let value_changed = self.committed_scaled != Some(next);
        self.committed_scaled = Some(next);
        self.committed = Some(next_val);
        if changed {
            self.draft = format_fixed_decimal(next, scale);
        }
        if value_changed {
            Some(next_val)
        } else {
            None
        }
    }
}

// ============================================================================
// K-016 KitRadioGroup — Roving single-Tab-stop & wrap-around navigation model
// ============================================================================

/// Dimensions for `KitRadioGroup` (`K-016`), aligned with `shadcn/ui` `base-nova`
/// (`size-4` `16×16` circle, `size-2` `8×8` inner dot, `gap-2` `8px` spacing, `14px` Medium).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RadioGroupMetrics {
    pub circle_px: u8,
    pub dot_px: u8,
    pub label_gap_px: u8,
    pub row_gap_px: u8,
    pub horizontal_gap_px: u8,
    pub font_px: f32,
}

impl RadioGroupMetrics {
    pub const TEMPLATE: &'static str = "KitRadioGroup";
    pub const DEFAULT: Self = Self {
        circle_px: 16,
        dot_px: 8,
        label_gap_px: 8,
        row_gap_px: 8,
        horizontal_gap_px: 16,
        font_px: 14.0,
    };
}

/// Resolves the single roving `Tab` stop index for `KitRadioGroup`:
/// selected enabled item -> focused enabled item -> first enabled item -> `None` when all disabled.
pub fn active_radio_tab_stop_index(
    options: &[SelectOption],
    selected_id: Option<&str>,
    focused_index: Option<usize>,
) -> Option<usize> {
    if let Some(sel) = selected_id {
        if let Some(idx) = options.iter().position(|o| o.enabled && o.id == sel) {
            return Some(idx);
        }
    }
    if let Some(fi) = focused_index {
        if options.get(fi).is_some_and(|o| o.enabled) {
            return Some(fi);
        }
    }
    options.iter().position(|o| o.enabled)
}

/// Cycles forward (`delta > 0`) or backward (`delta < 0`) with wrap-around across enabled
/// radio options. Bounded by `options.len()` iterations so all-disabled groups return `None`
/// immediately with zero risk of an infinite loop.
pub fn cycle_enabled_radio_index(
    options: &[SelectOption],
    current: Option<usize>,
    delta: isize,
) -> Option<usize> {
    let len = options.len();
    if len == 0 {
        return None;
    }
    if delta == 0 {
        return current
            .filter(|&i| options.get(i).is_some_and(|o| o.enabled))
            .or_else(|| options.iter().position(|o| o.enabled));
    }
    let step_forward = delta > 0;
    let start = match current.filter(|&i| i < len) {
        Some(idx) => idx,
        None => {
            return if step_forward {
                options.iter().position(|o| o.enabled)
            } else {
                options.iter().rposition(|o| o.enabled)
            };
        }
    };
    for offset in 1..=len {
        let idx = if step_forward {
            (start + offset) % len
        } else {
            (start + len - (offset % len)) % len
        };
        if options[idx].enabled {
            return Some(idx);
        }
    }
    None
}

/// Reconciles `selected_id` after `set_options` mutates the option list: keeps `selected_id` if its
/// stable ID still exists, or falls back cleanly to `None` without triggering any spurious commit.
pub fn reconcile_radio_selected_id(
    options: &[SelectOption],
    selected_id: Option<&str>,
) -> Option<String> {
    let id = selected_id?;
    if options.iter().any(|o| o.id == id) {
        Some(id.to_owned())
    } else {
        None
    }
}

// ============================================================================
// K-017 KitSlider — Shared quantization & single-commit drag transaction model
// ============================================================================

/// Dimensions for `KitSlider` (`K-017`), aligned with `shadcn/ui` `base-nova`
/// (`h-1` `4px` rounded-full track + `size-3` `12×12` `border-ring bg-white` thumb).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SliderMetrics {
    pub control_height_px: u8,
    pub track_height_px: u8,
    pub track_radius_px: u8,
    pub thumb_side_px: u8,
    pub thumb_radius_px: u8,
}

impl SliderMetrics {
    pub const TEMPLATE: &'static str = "KitSlider";
    pub const DEFAULT: Self = Self {
        control_height_px: 20,
        track_height_px: 4,
        track_radius_px: 2,
        thumb_side_px: 12,
        thumb_radius_px: 6,
    };
}

/// Unified range & step quantization shared by `KitSlider`'s track fill, thumb position,
/// keyboard stepping, and accessibility `Role::Slider` values.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SliderSpec {
    pub min: f64,
    pub max: f64,
    pub step: f64,
}

impl Default for SliderSpec {
    fn default() -> Self {
        Self {
            min: 0.0,
            max: 100.0,
            step: 1.0,
        }
    }
}

impl SliderSpec {
    pub fn normalized_bounds(self) -> (f64, f64) {
        let lo = if self.min.is_finite() { self.min } else { 0.0 };
        let hi = if self.max.is_finite() {
            self.max
        } else {
            100.0
        };
        if hi <= lo {
            (lo, lo)
        } else {
            (lo, hi)
        }
    }

    pub fn normalized_step(self) -> f64 {
        if self.step.is_finite() && self.step > 0.0 {
            self.step
        } else {
            1.0
        }
    }

    pub fn scale(self) -> u8 {
        let (lo, hi) = self.normalized_bounds();
        let mut p = infer_decimal_scale(self.normalized_step(), 0);
        p = infer_decimal_scale(lo, p);
        infer_decimal_scale(hi, p)
    }

    /// Quantizes `raw` to `[min, max]` snapped to the nearest `min + k * step` in decimal fixed-point.
    pub fn quantize(self, raw: f64) -> f64 {
        let (lo, hi) = self.normalized_bounds();
        if !raw.is_finite() || hi <= lo {
            return if lo == 0.0 { 0.0 } else { lo };
        }
        let clamped = raw.clamp(lo, hi);
        let step = self.normalized_step();
        let scale = self.scale();
        if let (Some(lo_s), Some(hi_s), Some(step_s), Some(val_s)) = (
            f64_to_fixed(lo, scale),
            f64_to_fixed(hi, scale),
            f64_to_fixed(step, scale),
            f64_to_fixed(clamped, scale),
        ) {
            if step_s > 0 {
                let offset = val_s - lo_s;
                let k = (offset + step_s / 2) / step_s;
                let snapped = (lo_s + k * step_s).clamp(lo_s, hi_s);
                return fixed_to_f64(snapped, scale);
            }
        }
        let steps = ((clamped - lo) / step).round();
        (lo + steps * step).clamp(lo, hi)
    }

    /// Normalized `[0.0, 1.0]` ratio computed from the quantized value (`0.0` when `min == max`).
    pub fn ratio_for(self, value: f64) -> f64 {
        let (lo, hi) = self.normalized_bounds();
        let span = hi - lo;
        if span <= 1e-12 {
            return 0.0;
        }
        let q = self.quantize(value);
        ((q - lo) / span).clamp(0.0, 1.0)
    }

    /// Edge-aligned (`thumbAlignment="edge"`) thumb center X coordinate; zero-width safe.
    pub fn thumb_center_x(self, value: f64, track_width: f64, thumb_side: f64) -> f64 {
        if !track_width.is_finite() || track_width <= 0.0 {
            return 0.0;
        }
        let r = (thumb_side.max(0.0) * 0.5).min(track_width * 0.5);
        let travel = (track_width - 2.0 * r).max(0.0);
        r + self.ratio_for(value) * travel
    }

    /// Maps a local pointer X coordinate (including out-of-bounds `< 0` or `> track_width`)
    /// to a quantized slider value; zero-width and `min == max` safe.
    pub fn value_from_track_x(self, local_x: f64, track_width: f64, thumb_side: f64) -> f64 {
        let (lo, hi) = self.normalized_bounds();
        if hi <= lo || !track_width.is_finite() || track_width <= 0.0 || !local_x.is_finite() {
            return self.quantize(lo);
        }
        let r = (thumb_side.max(0.0) * 0.5).min(track_width * 0.5);
        let travel = track_width - 2.0 * r;
        if travel <= 1e-6 {
            return if local_x >= track_width * 0.5 {
                self.quantize(hi)
            } else {
                self.quantize(lo)
            };
        }
        let t = ((local_x - r) / travel).clamp(0.0, 1.0);
        self.quantize(lo + t * (hi - lo))
    }

    pub fn step_value(self, current: f64, delta_steps: i64) -> f64 {
        let (lo, hi) = self.normalized_bounds();
        if hi <= lo || delta_steps == 0 {
            return self.quantize(current);
        }
        let q = self.quantize(current);
        let step = self.normalized_step();
        let scale = self.scale();
        if let (Some(cur_s), Some(step_s)) = (f64_to_fixed(q, scale), f64_to_fixed(step, scale)) {
            let next_s = cur_s.saturating_add((delta_steps as i128).saturating_mul(step_s.max(1)));
            return self.quantize(fixed_to_f64(next_s, scale));
        }
        self.quantize(q + (delta_steps as f64) * step)
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct ActiveSliderDrag {
    origin: f64,
    preview: f64,
}

/// Pure continuous drag transaction for `KitSlider` (`K-017`):
/// - `begin_drag` / `update_drag` emit deduplicated `Preview` values with zero `Commit`s.
/// - `end_drag` emits at most **one** `Commit` across arbitrary move counts.
/// - `cancel_drag` (on `Escape` or pointer capture loss) restores `origin` with zero `Commit`s.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SliderTransaction {
    committed: f64,
    drag: Option<ActiveSliderDrag>,
}

impl SliderTransaction {
    pub fn new(spec: SliderSpec, initial: f64) -> Self {
        Self {
            committed: spec.quantize(initial),
            drag: None,
        }
    }

    pub fn committed(&self) -> f64 {
        self.committed
    }

    pub fn display_value(&self) -> f64 {
        self.drag.map_or(self.committed, |d| d.preview)
    }

    pub fn is_dragging(&self) -> bool {
        self.drag.is_some()
    }

    pub fn set_committed_programmatic(&mut self, spec: SliderSpec, value: f64) {
        self.committed = spec.quantize(value);
        self.drag = None;
    }

    pub fn clamp_to_spec(&mut self, spec: SliderSpec) {
        self.committed = spec.quantize(self.committed);
        if let Some(mut d) = self.drag {
            d.origin = spec.quantize(d.origin);
            d.preview = spec.quantize(d.preview);
            self.drag = Some(d);
        }
    }

    pub fn begin_drag(&mut self, spec: SliderSpec, pointer_value: f64) -> Option<f64> {
        let q = spec.quantize(pointer_value);
        let origin = self.committed;
        self.drag = Some(ActiveSliderDrag { origin, preview: q });
        if (q - origin).abs() > 1e-12 {
            Some(q)
        } else {
            None
        }
    }

    pub fn update_drag(&mut self, spec: SliderSpec, pointer_value: f64) -> Option<f64> {
        let d = self.drag.as_mut()?;
        let q = spec.quantize(pointer_value);
        if (q - d.preview).abs() > 1e-12 {
            d.preview = q;
            Some(q)
        } else {
            None
        }
    }

    pub fn end_drag(&mut self, controlled: bool) -> Option<f64> {
        let d = self.drag.take()?;
        if (d.preview - d.origin).abs() <= 1e-12 {
            return None;
        }
        if !controlled {
            self.committed = d.preview;
        }
        Some(d.preview)
    }

    pub fn cancel_drag(&mut self) -> Option<f64> {
        let d = self.drag.take()?;
        self.committed = d.origin;
        Some(d.origin)
    }

    pub fn apply_discrete(
        &mut self,
        spec: SliderSpec,
        target: f64,
        controlled: bool,
    ) -> Option<f64> {
        self.drag = None;
        let q = spec.quantize(target);
        if (q - self.committed).abs() <= 1e-12 {
            return None;
        }
        if !controlled {
            self.committed = q;
        }
        Some(q)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn base_ctx() -> TextAreaEnterContext {
        TextAreaEnterContext {
            enabled: true,
            read_only: false,
            composing: false,
            submit_on_shortcut: true,
            primary_modifier: false,
            shift: false,
            alt: false,
            is_repeat: false,
        }
    }

    #[test]
    fn textarea_metrics_match_shadcn_base_nova() {
        let m = TextAreaMetrics::DEFAULT;
        assert_eq!(TextAreaMetrics::TEMPLATE, "KitTextArea");
        assert_eq!(m.min_height_px, 64);
        assert_eq!(m.radius_px, 10);
        assert_eq!(m.padding_x_px, 10);
        assert_eq!(m.padding_y_px, 8);
        assert_eq!(m.font_px, 14.0);
        assert_eq!(m.height_for_rows(0), 64);
        assert_eq!(m.height_for_rows(1), 64);
        assert_eq!(m.height_for_rows(2), 64);
        assert_eq!(m.height_for_rows(3), 78);
        assert!(m.height_for_rows(5) > m.height_for_rows(3));
    }

    #[test]
    fn textarea_enter_respects_ime_newline_shortcut_repeat_and_readonly() {
        // 1. Active or same-frame IME composition: both plain Enter and Cmd/Ctrl+Enter only finalize IME.
        assert_eq!(
            decide_textarea_enter(TextAreaEnterContext {
                composing: true,
                ..base_ctx()
            }),
            TextAreaEnterDecision::CompleteComposition
        );
        assert_eq!(
            decide_textarea_enter(TextAreaEnterContext {
                composing: true,
                primary_modifier: true,
                ..base_ctx()
            }),
            TextAreaEnterDecision::CompleteComposition
        );

        // 2. Normal editing: plain Enter and Shift+Enter insert a newline without submitting.
        assert_eq!(
            decide_textarea_enter(base_ctx()),
            TextAreaEnterDecision::InsertNewline
        );
        assert_eq!(
            decide_textarea_enter(TextAreaEnterContext {
                shift: true,
                ..base_ctx()
            }),
            TextAreaEnterDecision::InsertNewline
        );

        // 3. Explicit shortcut (Cmd/Ctrl+Enter): submits once, suppresses key-repeat, respects opt-out.
        assert_eq!(
            decide_textarea_enter(TextAreaEnterContext {
                primary_modifier: true,
                ..base_ctx()
            }),
            TextAreaEnterDecision::Submit
        );
        assert_eq!(
            decide_textarea_enter(TextAreaEnterContext {
                primary_modifier: true,
                is_repeat: true,
                ..base_ctx()
            }),
            TextAreaEnterDecision::SuppressRepeat
        );
        assert_eq!(
            decide_textarea_enter(TextAreaEnterContext {
                primary_modifier: true,
                submit_on_shortcut: false,
                ..base_ctx()
            }),
            TextAreaEnterDecision::Ignore
        );
        assert_eq!(
            decide_textarea_enter(TextAreaEnterContext {
                primary_modifier: true,
                shift: true,
                ..base_ctx()
            }),
            TextAreaEnterDecision::Ignore
        );

        // 4. Read-only and disabled controls never mutate or submit.
        assert_eq!(
            decide_textarea_enter(TextAreaEnterContext {
                read_only: true,
                ..base_ctx()
            }),
            TextAreaEnterDecision::Ignore
        );
        assert_eq!(
            decide_textarea_enter(TextAreaEnterContext {
                read_only: true,
                primary_modifier: true,
                ..base_ctx()
            }),
            TextAreaEnterDecision::Ignore
        );
        assert_eq!(
            decide_textarea_enter(TextAreaEnterContext {
                enabled: false,
                composing: true,
                ..base_ctx()
            }),
            TextAreaEnterDecision::Ignore
        );
    }

    #[test]
    fn password_and_search_metrics_and_ime_tracker_invariants() {
        assert_eq!(PasswordInputMetrics::TEMPLATE, "KitPasswordInput");
        assert_eq!(PasswordInputMetrics::DEFAULT.height_px, 32);
        assert_eq!(PasswordInputMetrics::DEFAULT.toggle_side_px, 24);
        assert_eq!(redact_secret_preview(true), "empty");
        assert_eq!(redact_secret_preview(false), "••••••••");

        assert_eq!(SearchInputMetrics::TEMPLATE, "KitSearchInput");
        assert_eq!(SearchInputMetrics::DEFAULT.height_px, 32);

        let mut tracker = SearchInputTracker::new();
        // Clearing an initially empty search input emits zero actions.
        assert_eq!(tracker.on_clear(""), None);
        assert_eq!(tracker.epoch(), 0);

        // Multiple IME preedit steps suppress query emissions.
        assert_eq!(tracker.on_edit("x", true), None);
        assert_eq!(tracker.on_edit("xiang", true), None);
        assert_eq!(tracker.on_edit("项目", true), None);
        assert_eq!(tracker.epoch(), 0);

        // Committing the candidate emits exactly one query with epoch = 1.
        assert_eq!(tracker.on_edit("项目", false), Some((1, "项目".to_owned())));
        // Duplicate post-commit notification does not re-emit.
        assert_eq!(tracker.on_edit("项目", false), None);

        // Clearing bumps epoch to 2 (invalidating epoch 1) and refuses a second empty clear.
        assert_eq!(tracker.on_clear("项目"), Some(2));
        assert_eq!(tracker.last_emitted_query(), "");
        assert_eq!(tracker.on_clear(""), None);

        // Clearing mid-preedit also invalidates and cleans preedit tracking once.
        assert_eq!(tracker.on_edit("ni", true), None);
        assert_eq!(tracker.on_clear("ni"), Some(3));
        assert_eq!(tracker.on_clear(""), None);
    }

    #[test]
    fn number_input_fixed_point_ten_tenths_partial_drafts_bounds_and_controlled_reject() {
        assert_eq!(NumberInputMetrics::TEMPLATE, "KitNumberInput");
        let spec = NumberInputSpec {
            min: Some(-5.0),
            max: Some(10.0),
            step: 0.1,
            precision: None,
            allow_empty: false,
        };
        let mut st = NumberInputState::new(spec, Some(0.0));
        assert_eq!(st.draft(), "0");
        assert_eq!(st.committed(), Some(0.0));

        // 0.1 added 10 times MUST display exact "1" (zero IEEE-754 0.9999999999999999 drift).
        for i in 1..=10 {
            let v = st.step_by(1, false).expect("stepped");
            if i == 3 {
                assert_eq!(st.draft(), "0.3");
            }
            if i == 10 {
                assert_eq!(v, 1.0);
                assert_eq!(st.draft(), "1");
            }
        }

        // Partial drafts "-", "-.", "0." are freely editable without touching committed = 1.0,
        // and "-" produces a clear Incomplete error on commit while preserving committed = 1.0.
        assert_eq!(st.set_draft("-"), NumberDraftStatus::Incomplete);
        assert_eq!(st.draft(), "-");
        assert_eq!(st.committed(), Some(1.0));
        assert_eq!(st.commit_draft(false), Err(NumberInputError::Incomplete));
        assert_eq!(st.committed(), Some(1.0));

        assert_eq!(st.set_draft("0."), NumberDraftStatus::Valid(0.0));
        assert_eq!(st.draft(), "0.");
        assert_eq!(
            st.commit_draft(false),
            Ok(NumberCommitOutcome::Committed(Some(0.0)))
        );
        assert_eq!(st.draft(), "0");

        // Pasting out-of-range or non-finite strings never pollutes committed value.
        let _ = st.set_draft("42.5");
        assert_eq!(
            st.commit_draft(false),
            Err(NumberInputError::OutOfRange {
                min: Some(-5.0),
                max: Some(10.0),
            })
        );
        assert_eq!(st.committed(), Some(0.0));

        let _ = st.set_draft("NaN");
        assert_eq!(st.commit_draft(false), Err(NumberInputError::InvalidFormat));
        assert_eq!(st.committed(), Some(0.0));

        let _ = st.set_draft("1e999");
        assert_eq!(st.commit_draft(false), Err(NumberInputError::InvalidFormat));
        assert_eq!(st.committed(), Some(0.0));

        // Controlled rejection leaves committed value untouched and reverts draft cleanly.
        let _ = st.set_draft("2.5");
        assert_eq!(
            st.commit_draft(true),
            Ok(NumberCommitOutcome::ControlledIntent(Some(2.5)))
        );
        assert_eq!(st.committed(), Some(0.0));
        st.revert_draft_to_committed();
        assert_eq!(st.draft(), "0");
    }

    #[test]
    fn radio_group_roving_tab_stop_wraps_skipping_disabled_and_halts_when_all_disabled() {
        assert_eq!(RadioGroupMetrics::TEMPLATE, "KitRadioGroup");
        // Duplicate labels with distinct stable IDs + disabled middle item.
        let opts = vec![
            SelectOption::new("plan-free", "Standard"),
            SelectOption::disabled("plan-legacy", "Legacy (Locked)"),
            SelectOption::new("plan-pro", "Standard"),
        ];
        assert_eq!(active_radio_tab_stop_index(&opts, None, None), Some(0));
        assert_eq!(
            active_radio_tab_stop_index(&opts, Some("plan-pro"), None),
            Some(2)
        );
        // Arrow navigation skips disabled index 1 and wraps cleanly in both directions.
        assert_eq!(cycle_enabled_radio_index(&opts, Some(0), 1), Some(2));
        assert_eq!(cycle_enabled_radio_index(&opts, Some(2), 1), Some(0));
        assert_eq!(cycle_enabled_radio_index(&opts, Some(0), -1), Some(2));
        assert_eq!(cycle_enabled_radio_index(&opts, Some(2), -1), Some(0));

        // All-disabled group returns None with zero infinite loop and zero Tab stops.
        let all_dis = vec![
            SelectOption::disabled("a", "A"),
            SelectOption::disabled("b", "B"),
        ];
        assert_eq!(
            active_radio_tab_stop_index(&all_dis, Some("a"), Some(0)),
            None
        );
        assert_eq!(cycle_enabled_radio_index(&all_dis, Some(0), 1), None);
        assert_eq!(cycle_enabled_radio_index(&all_dis, Some(0), -1), None);

        // Removing the selected item reconciles cleanly to None without emitting spurious selection.
        let trimmed = vec![SelectOption::new("plan-free", "Standard")];
        assert_eq!(
            reconcile_radio_selected_id(&trimmed, Some("plan-pro")),
            None
        );
        assert_eq!(
            reconcile_radio_selected_id(&trimmed, Some("plan-free")).as_deref(),
            Some("plan-free")
        );
    }

    #[test]
    fn slider_quantization_hundred_moves_single_commit_escape_cancel_and_degenerate_bounds() {
        assert_eq!(SliderMetrics::TEMPLATE, "KitSlider");
        let spec = SliderSpec {
            min: 0.0,
            max: 100.0,
            step: 5.0,
        };
        let mut tx = SliderTransaction::new(spec, 20.0);
        assert_eq!(tx.committed(), 20.0);

        // 100 continuous drag moves (including out-of-bounds > width) -> 0 commits during move,
        // clamped to 100.0, and EXACTLY ONE commit on release!
        let mut previews = 0;
        if tx
            .begin_drag(spec, spec.value_from_track_x(40.0, 212.0, 12.0))
            .is_some()
        {
            previews += 1;
        }
        for step in 1..=100 {
            let x = 40.0 + (step as f64) * 2.5; // Overshoots 212px width to 290px
            if tx
                .update_drag(spec, spec.value_from_track_x(x, 212.0, 12.0))
                .is_some()
            {
                previews += 1;
            }
            assert_eq!(
                tx.committed(),
                20.0,
                "committed value must not mutate mid-drag"
            );
        }
        assert!(previews > 0 && previews <= 20);
        assert_eq!(tx.display_value(), 100.0);
        assert_eq!(tx.end_drag(false), Some(100.0));
        assert_eq!(tx.committed(), 100.0);
        // Second redundant release is a no-op (zero extra commits).
        assert_eq!(tx.end_drag(false), None);

        // Escape / capture-loss mid-drag restores origin (100.0) with 0 commits.
        let _ = tx.begin_drag(spec, 35.0);
        let _ = tx.update_drag(spec, 10.0);
        assert_eq!(tx.display_value(), 10.0);
        assert_eq!(tx.cancel_drag(), Some(100.0));
        assert_eq!(tx.display_value(), 100.0);
        assert_eq!(tx.committed(), 100.0);
        assert_eq!(tx.end_drag(false), None);

        // Controlled rejection keeps committed at 100.0 and snaps display_value back to 100.0.
        let _ = tx.begin_drag(spec, 50.0);
        assert_eq!(tx.end_drag(true), Some(50.0));
        assert_eq!(tx.committed(), 100.0);
        assert_eq!(tx.display_value(), 100.0);

        // Zero-width track & equal min == max bounds produce finite values with zero NaN.
        let eq_spec = SliderSpec {
            min: 7.0,
            max: 7.0,
            step: 1.0,
        };
        assert_eq!(eq_spec.quantize(99.0), 7.0);
        assert_eq!(eq_spec.ratio_for(7.0), 0.0);
        assert_eq!(eq_spec.thumb_center_x(7.0, 0.0, 12.0), 0.0);
        assert_eq!(eq_spec.value_from_track_x(-50.0, 0.0, 12.0), 7.0);
    }
}
