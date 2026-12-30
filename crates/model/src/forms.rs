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

// ============================================================================
// K-019 KitComboBox — Stable-ID async state machine & session ticket model
// ============================================================================

/// Dimensions for `KitComboBox` (`K-019`), aligned with `shadcn/ui` `base-nova`
/// (`h-8` `32px` input group, `rounded-lg` `10px`, trailing `24×24` clear/chevron buttons,
/// popup `sideOffset = 6`, `rounded-lg` `10px`, `p-1` `4px`, `28px` item rows).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ComboBoxMetrics {
    pub height_px: u8,
    pub radius_px: u8,
    pub padding_left_px: u8,
    pub padding_right_px: u8,
    pub addon_button_side_px: u8,
    pub addon_button_radius_px: u8,
    pub addon_icon_px: u8,
    pub popup_side_offset_px: u8,
    pub popup_radius_px: u8,
    pub popup_padding_px: u8,
    pub popup_max_height_px: u16,
    pub item_height_px: u8,
    pub item_radius_px: u8,
    pub status_row_height_px: u8,
    pub font_px: f32,
}

impl ComboBoxMetrics {
    pub const TEMPLATE: &'static str = "KitComboBox";
    pub const DEFAULT: Self = Self {
        height_px: 32,
        radius_px: 10,
        padding_left_px: 10,
        padding_right_px: 4,
        addon_button_side_px: 24,
        addon_button_radius_px: 8,
        addon_icon_px: 15,
        popup_side_offset_px: 6,
        popup_radius_px: 10,
        popup_padding_px: 4,
        popup_max_height_px: 252,
        item_height_px: 28,
        item_radius_px: 8,
        status_row_height_px: 36,
        font_px: 14.0,
    };
}

/// Asynchronous request token carrying `(instance_epoch, query_seq, query_text)`.
///
/// Every response or error MUST match the active `instance_epoch` and `latest_issued_seq`
/// before mutating options or loading state.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ComboBoxQueryTicket {
    pub instance_epoch: u64,
    pub query_seq: u64,
    pub query_text: String,
}

/// Explicit async loading / error / retry status rendered by `KitHost` for `KitComboBox`.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub enum ComboBoxLoadState {
    #[default]
    Idle,
    Loading {
        retain_stale_options: bool,
    },
    Error {
        message: String,
        retryable: bool,
    },
}

/// Dataset validation failure when replacing `KitComboBox` options.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ComboBoxDatasetError {
    EmptyOptionId,
    DuplicateOptionId(String),
}

/// Reason an async response or error was discarded without mutating `ComboBoxState`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ComboBoxAsyncReject {
    Unmounted,
    StaleEpoch { expected: u64, got: u64 },
    StaleSequence { latest: u64, got: u64 },
    InvalidDataset(ComboBoxDatasetError),
}

/// Result of committing an option in `ComboBoxState`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ComboBoxCommitOutcome {
    /// Uncontrolled selection changed to a new stable `(id, label)`.
    Committed { id: String, label: String },
    /// User re-confirmed the already-selected option (closes popup, zero `Changed` action).
    Unchanged { id: String },
    /// `controlled: true` — emits selection intent while keeping `selected_id` and `query_text`
    /// anchored to the host's last accepted value until the host calls `set_selected_id`.
    ControlledIntent { id: String, label: String },
}

/// Result of completing a pointer press-and-release on the combobox popup list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ComboBoxReleaseOutcome {
    NoActivePress,
    CancelledOutside,
    /// The option under the pointer at `MouseUp` no longer matched the stable ID pressed at
    /// `MouseDown` (or vanished / became disabled) due to an intervening async update.
    CancelledRowChanged,
    Selected(ComboBoxCommitOutcome),
}

/// Layered `Escape` decision for `KitComboBox` (`IME -> Popup -> Parent Modal`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ComboBoxEscapeDecision {
    /// Active IME composition owns `Escape` first; keep popup and parent modal open.
    YieldToIme,
    /// Closed the open combobox popup and restored committed label into editor; keep parent modal open.
    ClosePopup,
    /// Combobox popup is already closed; allow enclosing `KitPopover` / `KitDialog` to unwind.
    PropagateToParent,
}

/// Validates that every `SelectOption` has a non-empty, unique stable `id`.
pub fn validate_unique_combo_options(options: &[SelectOption]) -> Result<(), ComboBoxDatasetError> {
    for (i, opt) in options.iter().enumerate() {
        if opt.id.is_empty() {
            return Err(ComboBoxDatasetError::EmptyOptionId);
        }
        if options[..i].iter().any(|prev| prev.id == opt.id) {
            return Err(ComboBoxDatasetError::DuplicateOptionId(opt.id.clone()));
        }
    }
    Ok(())
}

/// Pure state machine for `KitComboBox` (`K-019`) separating:
/// - `selected_id` / `selected_label` (confirmed business selection),
/// - `highlighted_id` (transient keyboard/pointer highlight by stable ID),
/// - `query_text` (live input draft),
/// - `(instance_epoch, query_seq)` session & request generations.
#[derive(Clone, Debug)]
pub struct ComboBoxState {
    all_options: Vec<SelectOption>,
    visible_options: Vec<SelectOption>,
    selected_id: Option<String>,
    selected_label: String,
    highlighted_id: Option<String>,
    query_text: String,
    is_open: bool,
    is_filtering: bool,
    async_mode: bool,
    retain_stale_on_load: bool,
    unmounted: bool,
    instance_epoch: u64,
    next_query_seq: u64,
    latest_issued_seq: u64,
    last_ticket_query: Option<String>,
    load_state: ComboBoxLoadState,
    pressed_option_id: Option<String>,
}

impl Default for ComboBoxState {
    fn default() -> Self {
        Self::new()
    }
}

impl ComboBoxState {
    pub fn new() -> Self {
        Self {
            all_options: Vec::new(),
            visible_options: Vec::new(),
            selected_id: None,
            selected_label: String::new(),
            highlighted_id: None,
            query_text: String::new(),
            is_open: false,
            is_filtering: false,
            async_mode: false,
            retain_stale_on_load: false,
            unmounted: false,
            instance_epoch: 1,
            next_query_seq: 0,
            latest_issued_seq: 0,
            last_ticket_query: None,
            load_state: ComboBoxLoadState::Idle,
            pressed_option_id: None,
        }
    }

    pub fn is_open(&self) -> bool {
        self.is_open && !self.unmounted
    }

    pub fn is_async_mode(&self) -> bool {
        self.async_mode
    }

    pub fn set_async_mode(&mut self, async_mode: bool, retain_stale_on_load: bool) {
        self.async_mode = async_mode;
        self.retain_stale_on_load = retain_stale_on_load;
        self.recompute_visible_options();
    }

    pub fn instance_epoch(&self) -> u64 {
        self.instance_epoch
    }

    pub fn latest_issued_seq(&self) -> u64 {
        self.latest_issued_seq
    }

    pub fn selected_id(&self) -> Option<&str> {
        self.selected_id.as_deref()
    }

    pub fn selected_label(&self) -> &str {
        &self.selected_label
    }

    pub fn highlighted_id(&self) -> Option<&str> {
        self.highlighted_id.as_deref()
    }

    pub fn highlighted_index(&self) -> Option<usize> {
        let hid = self.highlighted_id.as_deref()?;
        self.visible_options
            .iter()
            .position(|o| o.id == hid && o.enabled)
    }

    pub fn query_text(&self) -> &str {
        &self.query_text
    }

    pub fn load_state(&self) -> &ComboBoxLoadState {
        &self.load_state
    }

    pub fn all_options(&self) -> &[SelectOption] {
        &self.all_options
    }

    pub fn visible_options(&self) -> &[SelectOption] {
        match &self.load_state {
            ComboBoxLoadState::Loading {
                retain_stale_options: false,
            }
            | ComboBoxLoadState::Error { .. } => &[],
            _ => &self.visible_options,
        }
    }

    pub fn pressed_option_id(&self) -> Option<&str> {
        self.pressed_option_id.as_deref()
    }

    fn bump_session_epoch(&mut self) {
        self.instance_epoch = self.instance_epoch.wrapping_add(1).max(1);
        self.next_query_seq = 0;
        self.latest_issued_seq = 0;
        self.last_ticket_query = None;
        self.pressed_option_id = None;
    }

    fn recompute_visible_options(&mut self) {
        if self.async_mode || !self.is_filtering {
            self.visible_options = self.all_options.clone();
        } else {
            let needle = self.query_text.trim().to_lowercase();
            if needle.is_empty() {
                self.visible_options = self.all_options.clone();
            } else {
                self.visible_options = self
                    .all_options
                    .iter()
                    .filter(|o| o.label.to_lowercase().contains(&needle))
                    .cloned()
                    .collect();
            }
        }
        self.reconcile_highlight();
    }

    fn reconcile_highlight(&mut self) {
        if let Some(hid) = self.highlighted_id.as_deref() {
            if self
                .visible_options
                .iter()
                .any(|o| o.id == hid && o.enabled)
            {
                return;
            }
        }
        if let Some(sid) = self.selected_id.as_deref() {
            if self
                .visible_options
                .iter()
                .any(|o| o.id == sid && o.enabled)
            {
                self.highlighted_id = Some(sid.to_owned());
                return;
            }
        }
        self.highlighted_id = self
            .visible_options
            .iter()
            .find(|o| o.enabled)
            .map(|o| o.id.clone());
    }

    /// Replaces static/current options after validating that every `SelectOption::id` is non-empty and unique.
    /// Echo-free: never mutates `selected_id` or emits commit actions.
    pub fn set_options(&mut self, options: Vec<SelectOption>) -> Result<(), ComboBoxDatasetError> {
        validate_unique_combo_options(&options)?;
        self.all_options = options;
        if let Some(sid) = self.selected_id.as_deref() {
            if let Some(found) = self.all_options.iter().find(|o| o.id == sid) {
                self.selected_label = found.label.clone();
                if !self.is_filtering {
                    self.query_text = self.selected_label.clone();
                }
            }
        }
        self.load_state = ComboBoxLoadState::Idle;
        self.recompute_visible_options();
        Ok(())
    }

    /// Programmatic echo-free selection of an enabled option by stable ID.
    /// Returns `false` if `id` is missing or disabled (use [`Self::restore_selected_id`] for rollback).
    pub fn set_selected_id(&mut self, id: &str) -> bool {
        if id.is_empty() {
            self.selected_id = None;
            self.selected_label.clear();
            self.query_text.clear();
            self.is_filtering = false;
            self.recompute_visible_options();
            return true;
        }
        let Some(opt) = self.all_options.iter().find(|o| o.id == id && o.enabled) else {
            return false;
        };
        let label = opt.label.clone();
        self.selected_id = Some(id.to_owned());
        self.selected_label = label.clone();
        self.query_text = label;
        self.is_filtering = false;
        self.highlighted_id = Some(id.to_owned());
        self.recompute_visible_options();
        true
    }

    /// Echo-free programmatic rollback that permits grandfathered disabled IDs (or IDs not yet
    /// present in the current async page when `fallback_label` is supplied).
    pub fn restore_selected_id(&mut self, id: &str, fallback_label: Option<&str>) -> bool {
        if id.is_empty() {
            self.selected_id = None;
            self.selected_label.clear();
            self.query_text.clear();
            self.is_filtering = false;
            self.recompute_visible_options();
            return true;
        }
        let resolved_label = self
            .all_options
            .iter()
            .find(|o| o.id == id)
            .map(|o| o.label.clone())
            .or_else(|| fallback_label.map(str::to_owned));
        let Some(label) = resolved_label else {
            return false;
        };
        self.selected_id = Some(id.to_owned());
        self.selected_label = label.clone();
        self.query_text = label;
        self.is_filtering = false;
        self.recompute_visible_options();
        true
    }

    /// Opens the popup without changing `query_text`. In `async_mode`, optionally mints an
    /// initial query ticket for the current session so fresh sessions never reuse stale epochs.
    pub fn open_popup(&mut self) -> Option<ComboBoxQueryTicket> {
        if self.unmounted {
            return None;
        }
        let was_open = self.is_open;
        self.is_open = true;
        self.pressed_option_id = None;
        self.recompute_visible_options();
        if self.async_mode && !was_open {
            Some(self.issue_ticket(self.query_text.clone()))
        } else {
            None
        }
    }

    /// Closes the popup, reverts unconfirmed draft text back to `selected_label`, and bumps
    /// `instance_epoch` so any in-flight async requests from the closed session are invalidated.
    pub fn close_popup(&mut self) {
        if self.is_open || self.latest_issued_seq > 0 {
            self.bump_session_epoch();
        }
        self.is_open = false;
        self.is_filtering = false;
        self.load_state = ComboBoxLoadState::Idle;
        self.query_text = self.selected_label.clone();
        self.recompute_visible_options();
    }

    /// Marks the control hidden/unmounted, closing the popup and invalidating all in-flight tickets.
    pub fn invalidate_on_unmount(&mut self) {
        self.close_popup();
        self.unmounted = true;
    }

    pub fn remount(&mut self) {
        if self.unmounted {
            self.unmounted = false;
            self.bump_session_epoch();
        }
    }

    fn issue_ticket(&mut self, query_text: String) -> ComboBoxQueryTicket {
        self.next_query_seq = self.next_query_seq.wrapping_add(1).max(1);
        self.latest_issued_seq = self.next_query_seq;
        self.last_ticket_query = Some(query_text.clone());
        if self.async_mode {
            self.load_state = ComboBoxLoadState::Loading {
                retain_stale_options: self.retain_stale_on_load,
            };
        }
        ComboBoxQueryTicket {
            instance_epoch: self.instance_epoch,
            query_seq: self.latest_issued_seq,
            query_text,
        }
    }

    /// Processes user text edits in the combobox input.
    /// - During active IME composition (`composing == true`), updates `query_text` draft without
    ///   minting a query ticket or committing any option.
    /// - Once composition finishes (`composing == false`), opens the popup, filters locally (or
    ///   sets `Loading` in `async_mode`), and emits one `ComboBoxQueryTicket`.
    pub fn on_query_edit(
        &mut self,
        new_text: &str,
        composing: bool,
    ) -> Option<ComboBoxQueryTicket> {
        if self.unmounted {
            return None;
        }
        self.query_text.clear();
        self.query_text.push_str(new_text);
        self.is_filtering = true;
        self.is_open = true;
        self.pressed_option_id = None;
        if !self.async_mode {
            self.recompute_visible_options();
        }
        if composing {
            return None;
        }
        if self.last_ticket_query.as_deref() == Some(new_text) && self.latest_issued_seq > 0 {
            return None;
        }
        Some(self.issue_ticket(new_text.to_owned()))
    }

    /// Explicit user clear button action: clears `query_text` (and `selected_id` when `!controlled`),
    /// bumps `instance_epoch` to invalidate any in-flight requests from before the clear, and closes
    /// (or refreshes) cleanly without duplicate actions when already empty.
    pub fn clear_by_user(&mut self, controlled: bool) -> Option<u64> {
        if self.query_text.is_empty()
            && self.selected_id.is_none()
            && self.latest_issued_seq == 0
            && !self.is_open
        {
            return None;
        }
        self.bump_session_epoch();
        self.is_open = false;
        self.is_filtering = false;
        self.load_state = ComboBoxLoadState::Idle;
        if !controlled {
            self.selected_id = None;
            self.selected_label.clear();
            self.highlighted_id = None;
            self.query_text.clear();
        } else {
            self.query_text = self.selected_label.clone();
        }
        self.recompute_visible_options();
        Some(self.instance_epoch)
    }

    /// Retries the current query after an async `Error`, minting a fresh `query_seq` in the active epoch.
    pub fn retry_active_query(&mut self) -> Option<ComboBoxQueryTicket> {
        if self.unmounted || !self.is_open {
            return None;
        }
        Some(self.issue_ticket(self.query_text.clone()))
    }

    /// Applies an async result dataset only if `ticket` matches the live `(instance_epoch, latest_issued_seq)`.
    /// Never reopens a closed popup, rejects duplicate option IDs, and re-resolves `highlighted_id` by stable ID.
    pub fn apply_async_results(
        &mut self,
        ticket: &ComboBoxQueryTicket,
        options: Vec<SelectOption>,
    ) -> Result<(), ComboBoxAsyncReject> {
        if self.unmounted {
            return Err(ComboBoxAsyncReject::Unmounted);
        }
        if ticket.instance_epoch != self.instance_epoch {
            return Err(ComboBoxAsyncReject::StaleEpoch {
                expected: self.instance_epoch,
                got: ticket.instance_epoch,
            });
        }
        if ticket.query_seq != self.latest_issued_seq || self.latest_issued_seq == 0 {
            return Err(ComboBoxAsyncReject::StaleSequence {
                latest: self.latest_issued_seq,
                got: ticket.query_seq,
            });
        }
        validate_unique_combo_options(&options).map_err(ComboBoxAsyncReject::InvalidDataset)?;
        self.all_options = options;
        self.visible_options = self.all_options.clone();
        self.load_state = ComboBoxLoadState::Idle;
        self.reconcile_highlight();
        Ok(())
    }

    /// Applies an async error only if `ticket` matches the live `(instance_epoch, latest_issued_seq)`.
    /// Stale failures never clobber fresher results!
    pub fn apply_async_error(
        &mut self,
        ticket: &ComboBoxQueryTicket,
        message: impl Into<String>,
        retryable: bool,
    ) -> Result<(), ComboBoxAsyncReject> {
        if self.unmounted {
            return Err(ComboBoxAsyncReject::Unmounted);
        }
        if ticket.instance_epoch != self.instance_epoch {
            return Err(ComboBoxAsyncReject::StaleEpoch {
                expected: self.instance_epoch,
                got: ticket.instance_epoch,
            });
        }
        if ticket.query_seq != self.latest_issued_seq || self.latest_issued_seq == 0 {
            return Err(ComboBoxAsyncReject::StaleSequence {
                latest: self.latest_issued_seq,
                got: ticket.query_seq,
            });
        }
        self.load_state = ComboBoxLoadState::Error {
            message: message.into(),
            retryable,
        };
        self.pressed_option_id = None;
        Ok(())
    }

    /// Moves highlight across enabled visible options by `delta` (`+1` = `ArrowDown`, `-1` = `ArrowUp`).
    /// Never mutates `selected_id`.
    pub fn step_highlight(&mut self, delta: isize) -> Option<&str> {
        let vis = self.visible_options();
        if vis.is_empty() {
            return None;
        }
        let cur_idx = self.highlighted_index();
        let next_idx = crate::step_enabled_option_index(vis, cur_idx, delta)?;
        let next_id = vis[next_idx].id.clone();
        self.highlighted_id = Some(next_id);
        self.highlighted_id.as_deref()
    }

    pub fn set_highlighted_index(&mut self, row_index: usize) -> bool {
        let vis = self.visible_options();
        let Some(opt) = vis.get(row_index) else {
            return false;
        };
        if !opt.enabled {
            return false;
        }
        let id = opt.id.clone();
        let changed = self.highlighted_id.as_deref() != Some(id.as_str());
        self.highlighted_id = Some(id);
        changed
    }

    /// Records the stable `SelectOption::id` under `row_index` at `MouseDown`.
    pub fn begin_pointer_press(&mut self, row_index: usize) -> Option<&str> {
        let vis = self.visible_options();
        let opt = vis.get(row_index)?;
        if !opt.enabled {
            self.pressed_option_id = None;
            return None;
        }
        let id = opt.id.clone();
        self.highlighted_id = Some(id.clone());
        self.pressed_option_id = Some(id);
        self.pressed_option_id.as_deref()
    }

    pub fn cancel_pointer_press(&mut self) {
        self.pressed_option_id = None;
    }

    /// Completes a pointer release at `released_row_index`.
    /// Refuses to commit if an async update swapped a different option into `released_row_index`
    /// or disabled/removed the option originally pressed at `MouseDown`!
    pub fn complete_pointer_release(
        &mut self,
        released_row_index: Option<usize>,
        controlled: bool,
    ) -> ComboBoxReleaseOutcome {
        let Some(pressed_id) = self.pressed_option_id.take() else {
            return ComboBoxReleaseOutcome::NoActivePress;
        };
        let Some(row_idx) = released_row_index else {
            return ComboBoxReleaseOutcome::CancelledOutside;
        };
        let vis = self.visible_options();
        let Some(opt) = vis.get(row_idx) else {
            return ComboBoxReleaseOutcome::CancelledRowChanged;
        };
        if opt.id != pressed_id || !opt.enabled {
            return ComboBoxReleaseOutcome::CancelledRowChanged;
        }
        match self.commit_by_id(&pressed_id, controlled) {
            Some(outcome) => ComboBoxReleaseOutcome::Selected(outcome),
            None => ComboBoxReleaseOutcome::CancelledRowChanged,
        }
    }

    /// Commits the currently highlighted option on `Enter` (must only be called when `!composing`).
    pub fn commit_highlighted(&mut self, controlled: bool) -> Option<ComboBoxCommitOutcome> {
        if !self.is_open() {
            return None;
        }
        let hid = self.highlighted_id.clone()?;
        self.commit_by_id(&hid, controlled)
    }

    pub fn commit_by_id(&mut self, id: &str, controlled: bool) -> Option<ComboBoxCommitOutcome> {
        let vis = self.visible_options();
        let opt = vis.iter().find(|o| o.id == id && o.enabled)?.clone();
        self.bump_session_epoch();
        self.is_open = false;
        self.is_filtering = false;
        self.load_state = ComboBoxLoadState::Idle;

        if controlled {
            self.query_text = self.selected_label.clone();
            self.recompute_visible_options();
            return Some(ComboBoxCommitOutcome::ControlledIntent {
                id: opt.id,
                label: opt.label,
            });
        }

        let changed = self.selected_id.as_deref() != Some(opt.id.as_str());
        self.selected_id = Some(opt.id.clone());
        self.selected_label = opt.label.clone();
        self.query_text = opt.label.clone();
        self.highlighted_id = Some(opt.id.clone());
        self.recompute_visible_options();
        if changed {
            Some(ComboBoxCommitOutcome::Committed {
                id: opt.id,
                label: opt.label,
            })
        } else {
            Some(ComboBoxCommitOutcome::Unchanged { id: opt.id })
        }
    }

    /// Layered `Escape` handling (`IME composition -> Open Popup -> Enclosing Dialog`).
    pub fn on_escape(&mut self, composing: bool) -> ComboBoxEscapeDecision {
        if composing {
            return ComboBoxEscapeDecision::YieldToIme;
        }
        if self.is_open {
            self.close_popup();
            ComboBoxEscapeDecision::ClosePopup
        } else {
            ComboBoxEscapeDecision::PropagateToParent
        }
    }
}

// ============================================================================
// K-020 KitForm — Field registration, dirty/touched, focus-order first-invalid,
// single in-flight submit lock, failure draft preservation & zero-echo rollback
// ============================================================================

/// Layout metrics for `KitForm` (`K-020`), aligned with `shadcn/ui` `base-nova`
/// `FieldGroup` (`gap-5` `20px`), `FieldSet` (`gap-4` `16px`), and `FieldError` (`14px` destructive).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FormMetrics {
    pub section_gap_px: u8,
    pub field_gap_px: u8,
    pub footer_gap_px: u8,
    pub error_banner_radius_px: u8,
    pub error_banner_pad_x_px: u8,
    pub error_banner_pad_y_px: u8,
    pub error_font_px: f32,
}

impl FormMetrics {
    pub const TEMPLATE: &'static str = "KitForm";
    pub const DEFAULT: Self = Self {
        section_gap_px: 20,
        field_gap_px: 16,
        footer_gap_px: 8,
        error_banner_radius_px: 10,
        error_banner_pad_x_px: 12,
        error_banner_pad_y_px: 10,
        error_font_px: 14.0,
    };
}

/// Per-field draft, committed snapshot, `dirty`/`touched`, and validation error state.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FormFieldState {
    pub id: String,
    pub committed_value: String,
    pub draft_value: String,
    pub touched: bool,
    pub enabled: bool,
    pub error: Option<String>,
    pub server_error: Option<String>,
}

impl FormFieldState {
    pub fn new(id: impl Into<String>, initial_committed: impl Into<String>) -> Self {
        let committed = initial_committed.into();
        Self {
            id: id.into(),
            draft_value: committed.clone(),
            committed_value: committed,
            touched: false,
            enabled: true,
            error: None,
            server_error: None,
        }
    }

    pub fn dirty(&self) -> bool {
        self.draft_value != self.committed_value
    }

    pub fn effective_error(&self) -> Option<&str> {
        self.server_error.as_deref().or(self.error.as_deref())
    }

    pub fn is_valid(&self) -> bool {
        !self.enabled || self.effective_error().is_none()
    }

    pub fn visible_error(&self, submit_attempted: bool) -> Option<&str> {
        if !self.enabled || (!self.touched && !submit_attempted && self.server_error.is_none()) {
            None
        } else {
            self.effective_error()
        }
    }
}

/// Immutable async submission ticket minted once per valid `try_begin_submit` while idle.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FormSubmitTicket {
    pub form_epoch: u64,
    pub submit_seq: u64,
    pub draft_revision: u64,
    pub values: std::collections::BTreeMap<String, String>,
}

/// Result of attempting to submit `FormState`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FormSubmitOutcome {
    BlockedDisabled,
    /// Rapid `Enter` presses, key repeats, or double-clicking `"Save"` while a request is in flight
    /// produce zero extra requests.
    BlockedInFlight {
        active_seq: u64,
    },
    /// Validation failed: reveals errors on all fields and names the first invalid enabled field
    /// in visual/keyboard focus order (`first_invalid_id`) so `KitForm` scrolls to and focuses it.
    Invalid {
        first_invalid_id: String,
        invalid_ids: Vec<String>,
    },
    /// All enabled fields passed validation; locks `is_submitting() == true` with a single ticket.
    Started(FormSubmitTicket),
}

/// Reason a late or mismatched async submit completion was discarded without clobbering live drafts.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FormAsyncReject {
    Unmounted,
    StaleEpoch { expected: u64, got: u64 },
    NotInFlight,
    StaleSubmit { active_seq: u64, got_seq: u64 },
}

/// Pure GUI-free coordinator for `KitForm` (`K-020`).
#[derive(Clone, Debug)]
pub struct FormState {
    registration_order: Vec<String>,
    fields: std::collections::BTreeMap<String, FormFieldState>,
    enabled: bool,
    unmounted: bool,
    submit_attempted: bool,
    form_epoch: u64,
    next_submit_seq: u64,
    draft_revision: u64,
    in_flight: Option<(u64, u64)>,
    form_error: Option<String>,
}

impl Default for FormState {
    fn default() -> Self {
        Self::new()
    }
}

impl FormState {
    pub fn new() -> Self {
        Self {
            registration_order: Vec::new(),
            fields: std::collections::BTreeMap::new(),
            enabled: true,
            unmounted: false,
            submit_attempted: false,
            form_epoch: 1,
            next_submit_seq: 0,
            draft_revision: 0,
            in_flight: None,
            form_error: None,
        }
    }

    pub fn enabled(&self) -> bool {
        self.enabled
    }

    pub fn set_enabled(&mut self, enabled: bool) {
        self.enabled = enabled;
    }

    pub fn form_epoch(&self) -> u64 {
        self.form_epoch
    }

    pub fn draft_revision(&self) -> u64 {
        self.draft_revision
    }

    pub fn submit_attempted(&self) -> bool {
        self.submit_attempted
    }

    pub fn is_submitting(&self) -> bool {
        self.in_flight.is_some()
    }

    pub fn active_submit_seq(&self) -> Option<u64> {
        self.in_flight.map(|(_, seq)| seq)
    }

    pub fn form_error(&self) -> Option<&str> {
        self.form_error.as_deref()
    }

    pub fn set_form_error(&mut self, message: Option<impl Into<String>>) {
        self.form_error = message.map(Into::into).filter(|s| !s.trim().is_empty());
    }

    pub fn register_field(&mut self, id: impl Into<String>, committed_value: impl Into<String>) {
        let id = id.into();
        if id.is_empty() {
            return;
        }
        let committed = committed_value.into();
        if let Some(existing) = self.fields.get_mut(&id) {
            existing.committed_value = committed.clone();
            existing.draft_value = committed;
            existing.touched = false;
            existing.error = None;
            existing.server_error = None;
        } else {
            self.registration_order.push(id.clone());
            self.fields
                .insert(id.clone(), FormFieldState::new(id, committed));
        }
    }

    pub fn registration_order(&self) -> &[String] {
        &self.registration_order
    }

    pub fn field(&self, id: &str) -> Option<&FormFieldState> {
        self.fields.get(id)
    }

    pub fn draft_value(&self, id: &str) -> Option<&str> {
        self.fields.get(id).map(|f| f.draft_value.as_str())
    }

    pub fn committed_value(&self, id: &str) -> Option<&str> {
        self.fields.get(id).map(|f| f.committed_value.as_str())
    }

    pub fn draft_snapshot(&self) -> std::collections::BTreeMap<String, String> {
        self.fields
            .iter()
            .map(|(k, f)| (k.clone(), f.draft_value.clone()))
            .collect()
    }

    pub fn committed_snapshot(&self) -> std::collections::BTreeMap<String, String> {
        self.fields
            .iter()
            .map(|(k, f)| (k.clone(), f.committed_value.clone()))
            .collect()
    }

    pub fn is_dirty(&self) -> bool {
        self.fields.values().any(FormFieldState::dirty)
    }

    pub fn is_valid(&self) -> bool {
        self.fields.values().all(FormFieldState::is_valid)
    }

    /// Updates a field's live draft from user input, advancing `draft_revision`.
    pub fn on_field_edit(&mut self, id: &str, new_draft: impl Into<String>) -> bool {
        let Some(field) = self.fields.get_mut(id) else {
            return false;
        };
        let next = new_draft.into();
        if field.draft_value == next {
            return false;
        }
        field.draft_value = next;
        field.server_error = None;
        self.draft_revision = self.draft_revision.wrapping_add(1).max(1);
        true
    }

    /// Echo-free programmatic draft synchronization (does not mark `touched`).
    pub fn sync_field_draft(&mut self, id: &str, new_draft: impl Into<String>) -> bool {
        let Some(field) = self.fields.get_mut(id) else {
            return false;
        };
        let next = new_draft.into();
        let changed = field.draft_value != next;
        field.draft_value = next;
        changed
    }

    pub fn mark_field_touched(&mut self, id: &str) -> bool {
        let Some(field) = self.fields.get_mut(id) else {
            return false;
        };
        let was = field.touched;
        field.touched = true;
        !was
    }

    pub fn set_field_enabled(&mut self, id: &str, enabled: bool) {
        if let Some(field) = self.fields.get_mut(id) {
            field.enabled = enabled;
        }
    }

    pub fn set_field_error(&mut self, id: &str, error: Option<impl Into<String>>) {
        if let Some(field) = self.fields.get_mut(id) {
            field.error = error.map(Into::into).filter(|s| !s.trim().is_empty());
        }
    }

    pub fn set_field_server_error(&mut self, id: &str, error: Option<impl Into<String>>) {
        if let Some(field) = self.fields.get_mut(id) {
            let clean = error.map(Into::into).filter(|s| !s.trim().is_empty());
            if clean.is_some() {
                field.touched = true;
            }
            field.server_error = clean;
        }
    }

    pub fn clear_server_errors(&mut self) {
        for f in self.fields.values_mut() {
            f.server_error = None;
        }
    }

    pub fn visible_field_error(&self, id: &str) -> Option<&str> {
        self.fields
            .get(id)
            .and_then(|f| f.visible_error(self.submit_attempted))
    }

    /// Returns all invalid enabled field IDs ordered strictly by `focus_order` first, followed by
    /// any remaining registered fields in registration order.
    pub fn invalid_field_ids(&self, focus_order: &[String]) -> Vec<String> {
        let mut out = Vec::new();
        for id in focus_order {
            if let Some(f) = self.fields.get(id) {
                if f.enabled && f.effective_error().is_some() && !out.contains(id) {
                    out.push(id.clone());
                }
            }
        }
        for id in &self.registration_order {
            if let Some(f) = self.fields.get(id) {
                if f.enabled && f.effective_error().is_some() && !out.contains(id) {
                    out.push(id.clone());
                }
            }
        }
        out
    }

    pub fn first_invalid_id(&self, focus_order: &[String]) -> Option<String> {
        self.invalid_field_ids(focus_order).into_iter().next()
    }

    /// Attempts to start a form submission.
    /// - Blocks if disabled or while an existing submit is already in flight.
    /// - Reveals all field errors and returns `FormSubmitOutcome::Invalid` naming the first invalid
    ///   field in `focus_order` if any enabled field has an error.
    /// - Otherwise locks `in_flight` and mints one `FormSubmitTicket`.
    pub fn try_begin_submit(&mut self, focus_order: &[String]) -> FormSubmitOutcome {
        if !self.enabled || self.unmounted {
            return FormSubmitOutcome::BlockedDisabled;
        }
        if let Some((_, active_seq)) = self.in_flight {
            return FormSubmitOutcome::BlockedInFlight { active_seq };
        }
        self.submit_attempted = true;
        for f in self.fields.values_mut() {
            if f.enabled {
                f.touched = true;
            }
        }
        let invalid_ids = self.invalid_field_ids(focus_order);
        if let Some(first_invalid_id) = invalid_ids.first().cloned() {
            return FormSubmitOutcome::Invalid {
                first_invalid_id,
                invalid_ids,
            };
        }
        self.form_error = None;
        self.next_submit_seq = self.next_submit_seq.wrapping_add(1).max(1);
        let seq = self.next_submit_seq;
        self.in_flight = Some((self.form_epoch, seq));
        FormSubmitTicket {
            form_epoch: self.form_epoch,
            submit_seq: seq,
            draft_revision: self.draft_revision,
            values: self.draft_snapshot(),
        }
        .into_started()
    }

    fn validate_ticket(&self, ticket: &FormSubmitTicket) -> Result<(), FormAsyncReject> {
        if self.unmounted {
            return Err(FormAsyncReject::Unmounted);
        }
        if ticket.form_epoch != self.form_epoch {
            return Err(FormAsyncReject::StaleEpoch {
                expected: self.form_epoch,
                got: ticket.form_epoch,
            });
        }
        let Some((active_epoch, active_seq)) = self.in_flight else {
            return Err(FormAsyncReject::NotInFlight);
        };
        if active_epoch != ticket.form_epoch {
            return Err(FormAsyncReject::StaleEpoch {
                expected: active_epoch,
                got: ticket.form_epoch,
            });
        }
        if active_seq != ticket.submit_seq {
            return Err(FormAsyncReject::StaleSubmit {
                active_seq,
                got_seq: ticket.submit_seq,
            });
        }
        Ok(())
    }

    /// Completes an in-flight submission as succeeded.
    /// Updates `committed_value` from `ticket.values`, and NEVER overwrites newer `draft_value`
    /// edits if `draft_revision` advanced while the request was in flight!
    /// Returns `Ok(true)` if the form is now completely clean, or `Ok(false)` if post-submit
    /// draft edits remain dirty.
    pub fn resolve_submit_success(
        &mut self,
        ticket: &FormSubmitTicket,
    ) -> Result<bool, FormAsyncReject> {
        self.validate_ticket(ticket)?;
        self.in_flight = None;
        self.form_error = None;
        let unchanged_since_submit = self.draft_revision == ticket.draft_revision;
        if unchanged_since_submit {
            self.submit_attempted = false;
        }
        for (id, saved_val) in &ticket.values {
            if let Some(field) = self.fields.get_mut(id) {
                field.committed_value = saved_val.clone();
                if unchanged_since_submit {
                    field.draft_value = saved_val.clone();
                    field.touched = false;
                    field.error = None;
                    field.server_error = None;
                }
            }
        }
        Ok(!self.is_dirty())
    }

    /// Completes an in-flight submission as failed: unlocks `in_flight`, preserves all live
    /// `draft_value`s intact, applies `form_error` and per-field server errors, and returns the
    /// first invalid field ID in `focus_order` (if any).
    pub fn resolve_submit_failure(
        &mut self,
        ticket: &FormSubmitTicket,
        form_error: Option<String>,
        field_errors: &[(String, String)],
        focus_order: &[String],
    ) -> Result<Option<String>, FormAsyncReject> {
        self.validate_ticket(ticket)?;
        self.in_flight = None;
        self.submit_attempted = true;
        self.form_error = form_error.filter(|s| !s.trim().is_empty());
        for (id, msg) in field_errors {
            if let Some(field) = self.fields.get_mut(id) {
                if !msg.trim().is_empty() {
                    field.server_error = Some(msg.clone());
                    field.touched = true;
                }
            }
        }
        Ok(self.first_invalid_id(focus_order))
    }

    /// Cancels all unsaved edits and any in-flight request (bumping `form_epoch` so late responses
    /// are discarded), restoring every registered field's `draft_value` to its `committed_value`
    /// (including grandfathered disabled historical IDs) and returning `(id, committed_value)` pairs.
    pub fn cancel_to_committed(&mut self) -> Vec<(String, String)> {
        self.form_epoch = self.form_epoch.wrapping_add(1).max(1);
        self.in_flight = None;
        self.submit_attempted = false;
        self.form_error = None;
        let mut out = Vec::with_capacity(self.registration_order.len());
        for id in &self.registration_order {
            if let Some(f) = self.fields.get_mut(id) {
                f.draft_value = f.committed_value.clone();
                f.touched = false;
                f.error = None;
                f.server_error = None;
                out.push((id.clone(), f.committed_value.clone()));
            }
        }
        out
    }

    /// Programmatically replaces the committed baseline snapshot (and resets drafts to match)
    /// while bumping `form_epoch` so stale in-flight responses are discarded.
    pub fn commit_snapshot(&mut self, values: &[(String, String)]) {
        self.form_epoch = self.form_epoch.wrapping_add(1).max(1);
        self.in_flight = None;
        self.submit_attempted = false;
        self.form_error = None;
        for (id, val) in values {
            if let Some(f) = self.fields.get_mut(id) {
                f.committed_value = val.clone();
                f.draft_value = val.clone();
                f.touched = false;
                f.error = None;
                f.server_error = None;
            } else {
                self.register_field(id.clone(), val.clone());
            }
        }
    }

    pub fn invalidate_on_unmount(&mut self) {
        self.form_epoch = self.form_epoch.wrapping_add(1).max(1);
        self.in_flight = None;
        self.unmounted = true;
    }

    pub fn remount(&mut self) {
        if self.unmounted {
            self.unmounted = false;
            self.form_epoch = self.form_epoch.wrapping_add(1).max(1);
        }
    }
}

impl FormSubmitTicket {
    fn into_started(self) -> FormSubmitOutcome {
        FormSubmitOutcome::Started(self)
    }
}

/// Optional `O(1)` virtual-row window calculator for long `KitComboBox` popups (`B6`),
/// shared by `forms` without requiring the `data` feature.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ComboBoxVirtualWindow {
    pub start: usize,
    pub end: usize,
    pub virtualized: bool,
}

impl ComboBoxVirtualWindow {
    pub const THRESHOLD: usize = 32;

    pub fn compute(
        total_options: usize,
        scroll_y: f64,
        item_height_px: f64,
        viewport_height_px: f64,
        overscan_rows: usize,
    ) -> Self {
        if total_options <= Self::THRESHOLD {
            return Self {
                start: 0,
                end: total_options,
                virtualized: false,
            };
        }
        let h = item_height_px.max(1.0);
        let vh = viewport_height_px.max(h);
        let clamped_y = if scroll_y.is_finite() && scroll_y > 0.0 {
            scroll_y
        } else {
            0.0
        };
        let first_vis = ((clamped_y / h).floor() as usize).min(total_options.saturating_sub(1));
        let vis_rows = ((vh / h).ceil() as usize).saturating_add(1);
        let start = first_vis.saturating_sub(overscan_rows);
        let end = first_vis
            .saturating_add(vis_rows)
            .saturating_add(overscan_rows)
            .min(total_options);
        Self {
            start,
            end,
            virtualized: true,
        }
    }

    pub fn mounted_count(self) -> usize {
        self.end.saturating_sub(self.start)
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

    #[test]
    fn combobox_six_mandatory_async_race_duplicate_id_row_swap_reject_and_ime_escape_sequences() {
        assert_eq!(ComboBoxMetrics::TEMPLATE, "KitComboBox");
        assert_eq!(ComboBoxMetrics::DEFAULT.height_px, 32);
        assert_eq!(ComboBoxMetrics::DEFAULT.popup_side_offset_px, 6);

        // --- Sequence 1: Duplicate labels ("Lee" u7 & u9), distinct highlight vs selected,
        //     and duplicate/empty option ID dataset rejection! ---
        let mut cb = ComboBoxState::new();
        assert_eq!(
            cb.set_options(vec![
                SelectOption::new("u7", "Lee"),
                SelectOption::new("u7", "Lee (Duplicate ID)"),
            ]),
            Err(ComboBoxDatasetError::DuplicateOptionId("u7".to_owned()))
        );
        assert_eq!(
            cb.set_options(vec![SelectOption::new("", "Missing ID")]),
            Err(ComboBoxDatasetError::EmptyOptionId)
        );

        cb.set_options(vec![
            SelectOption::new("u7", "Lee"),
            SelectOption::disabled("u8", "Archived Owner"),
            SelectOption::new("u9", "Lee"),
        ])
        .expect("valid unique dataset");
        assert!(cb.set_selected_id("u7"));
        assert_eq!(cb.selected_id(), Some("u7"));
        assert_eq!(cb.query_text(), "Lee");

        let _ = cb.open_popup();
        assert_eq!(cb.highlighted_id(), Some("u7"));
        // Step down skips disabled u8 -> highlights u9 ("Lee") WITHOUT changing selected_id ("u7")!
        assert_eq!(cb.step_highlight(1), Some("u9"));
        assert_eq!(cb.highlighted_id(), Some("u9"));
        assert_eq!(
            cb.selected_id(),
            Some("u7"),
            "moving highlight to u9 must keep selected_id on u7"
        );

        // --- Sequence 2: Out-of-order async responses (A issued, then B issued; B arrives first,
        //     A arrives late & A fails late — neither clobbers B, highlight re-resolves by ID!) ---
        cb.set_async_mode(true, true);
        let ticket_a = cb.on_query_edit("l", false).expect("ticket A");
        let ticket_b = cb.on_query_edit("le", false).expect("ticket B");
        assert!(ticket_b.query_seq > ticket_a.query_seq);
        assert!(matches!(
            cb.load_state(),
            ComboBoxLoadState::Loading {
                retain_stale_options: true
            }
        ));

        // B arrives first (reordered: u9 is now row 0, u12 row 1, u7 row 2):
        cb.apply_async_results(
            &ticket_b,
            vec![
                SelectOption::new("u9", "Lee"),
                SelectOption::new("u12", "陈默"),
                SelectOption::new("u7", "Lee"),
            ],
        )
        .expect("B applies cleanly");
        assert_eq!(cb.load_state(), &ComboBoxLoadState::Idle);
        // Highlighted ID was "u9" before B arrived -> re-resolved to "u9" (now index 0)!
        assert_eq!(cb.highlighted_id(), Some("u9"));
        assert_eq!(cb.highlighted_index(), Some(0));

        // Late A results arrive -> rejected as StaleSequence!
        assert_eq!(
            cb.apply_async_results(&ticket_a, vec![SelectOption::new("u1", "Stale A")]),
            Err(ComboBoxAsyncReject::StaleSequence {
                latest: ticket_b.query_seq,
                got: ticket_a.query_seq,
            })
        );
        // Late A error arrives -> rejected as StaleSequence (never overwrites B's Idle list)!
        assert_eq!(
            cb.apply_async_error(&ticket_a, "Stale timeout", true),
            Err(ComboBoxAsyncReject::StaleSequence {
                latest: ticket_b.query_seq,
                got: ticket_a.query_seq,
            })
        );
        assert_eq!(cb.load_state(), &ComboBoxLoadState::Idle);
        assert_eq!(cb.visible_options().len(), 3);

        // --- Sequence 3: Row swap between pointer press (`u9` at row 1) and release (`u2` now at row 1)! ---
        let ticket_c = cb.on_query_edit("lee", false).expect("ticket C");
        cb.apply_async_results(
            &ticket_c,
            vec![
                SelectOption::new("u7", "Lee"),
                SelectOption::new("u9", "Lee"),
            ],
        )
        .expect("C results");
        // User presses down on row 1 (`u9`):
        assert_eq!(cb.begin_pointer_press(1), Some("u9"));
        // Before MouseUp, a new async update swaps row 1 to `u2` (and `u9` disappears):
        let ticket_d = cb.retry_active_query().expect("ticket D");
        cb.apply_async_results(
            &ticket_d,
            vec![
                SelectOption::new("u7", "Lee"),
                SelectOption::new("u2", "Replaced Row"),
            ],
        )
        .expect("D results");
        // Releasing at row 1 MUST cancel (`CancelledRowChanged`), NEVER committing `u2`!
        assert_eq!(
            cb.complete_pointer_release(Some(1), false),
            ComboBoxReleaseOutcome::CancelledRowChanged
        );
        assert_eq!(cb.selected_id(), Some("u7"));

        // --- Sequence 4: Controlled host rejection & grandfathered disabled rollback (zero echo)! ---
        assert!(cb.set_highlighted_index(1)); // highlight `u2`
        assert_eq!(
            cb.commit_highlighted(true),
            Some(ComboBoxCommitOutcome::ControlledIntent {
                id: "u2".to_owned(),
                label: "Replaced Row".to_owned(),
            })
        );
        // Controlled rejection kept `selected_id == "u7"` and restored `query_text == "Lee"`!
        assert_eq!(cb.selected_id(), Some("u7"));
        assert_eq!(cb.query_text(), "Lee");
        assert!(!cb.is_open());

        // Host can also roll back to a grandfathered disabled ID (`u8`) via `restore_selected_id`,
        // whereas `set_selected_id` rejects disabled options:
        cb.set_options(vec![
            SelectOption::new("u7", "Lee"),
            SelectOption::disabled("u8", "Archived Owner"),
        ])
        .expect("options with disabled u8");
        assert!(!cb.set_selected_id("u8"));
        assert!(cb.restore_selected_id("u8", None));
        assert_eq!(cb.selected_id(), Some("u8"));
        assert_eq!(cb.query_text(), "Archived Owner");
        assert!(cb.set_selected_id("u7"));

        // --- Sequence 5: Start request -> clear/close -> reopen with SAME query text ("lee") + unmount! ---
        let _ = cb.open_popup();
        let old_same_text_ticket = cb.on_query_edit("lee", false).expect("old lee ticket");
        let _ = cb.clear_by_user(false).expect("cleared");
        assert!(!cb.is_open());
        assert_eq!(cb.selected_id(), None);
        // Late response while closed does NOT reopen popup or mutate options:
        assert!(matches!(
            cb.apply_async_results(
                &old_same_text_ticket,
                vec![SelectOption::new("ghost", "Ghost")]
            ),
            Err(ComboBoxAsyncReject::StaleEpoch { .. })
        ));
        assert!(!cb.is_open());

        // Reopen and issue the EXACT SAME query text "lee" -> fresh `instance_epoch`, old ticket still rejected!
        let _ = cb.open_popup();
        let new_same_text_ticket = cb.on_query_edit("lee", false).expect("new lee ticket");
        assert_ne!(
            old_same_text_ticket.instance_epoch,
            new_same_text_ticket.instance_epoch
        );
        assert!(matches!(
            cb.apply_async_results(
                &old_same_text_ticket,
                vec![SelectOption::new("ghost", "Ghost")]
            ),
            Err(ComboBoxAsyncReject::StaleEpoch { .. })
        ));
        cb.apply_async_results(
            &new_same_text_ticket,
            vec![SelectOption::new("u9", "Lee (Security)")],
        )
        .expect("fresh session applies");
        assert_eq!(cb.visible_options()[0].id, "u9");

        // Unmount invalidates all active & future callbacks until remounted:
        let before_unmount = cb.retry_active_query().expect("pre-unmount retry");
        cb.invalidate_on_unmount();
        assert!(!cb.is_open());
        assert_eq!(
            cb.apply_async_results(&before_unmount, vec![SelectOption::new("u7", "Lee")]),
            Err(ComboBoxAsyncReject::Unmounted)
        );
        cb.remount();

        // --- Sequence 6: Inside Dialog with IME preedit -> IME commit doesn't select,
        //     3-step Escape (`YieldToIme` -> `ClosePopup` -> `PropagateToParent`)! ---
        cb.set_async_mode(false, false);
        cb.set_options(vec![
            SelectOption::new("u7", "Lee"),
            SelectOption::new("u12", "陈默"),
        ])
        .expect("cjk dataset");
        assert!(cb.set_selected_id("u7"));
        let _ = cb.open_popup();

        // Composing pinyin "chen" updates draft without emitting a query ticket:
        assert_eq!(cb.on_query_edit("chen", true), None);
        assert_eq!(cb.query_text(), "chen");
        assert!(cb.is_open());

        // 1st Escape while composing -> yields to IME, popup stays open!
        assert_eq!(cb.on_escape(true), ComboBoxEscapeDecision::YieldToIme);
        assert!(cb.is_open());

        // IME commits "陈" -> emits 1 query ticket, filters to "陈默", still does NOT commit selection!
        let ime_ticket = cb.on_query_edit("陈", false).expect("post-IME ticket");
        assert_eq!(ime_ticket.query_text, "陈");
        assert_eq!(cb.selected_id(), Some("u7"));
        assert_eq!(cb.visible_options().len(), 1);
        assert_eq!(cb.visible_options()[0].id, "u12");

        // 2nd Escape (composition finished, popup open) -> closes popup & restores "Lee", keeps dialog open!
        assert_eq!(cb.on_escape(false), ComboBoxEscapeDecision::ClosePopup);
        assert!(!cb.is_open());
        assert_eq!(cb.query_text(), "Lee");
        assert_eq!(cb.selected_id(), Some("u7"));

        // 3rd Escape (popup already closed) -> propagates to parent `KitDialog`!
        assert_eq!(
            cb.on_escape(false),
            ComboBoxEscapeDecision::PropagateToParent
        );
    }

    #[test]
    fn form_state_tracks_dirty_touched_focus_order_first_invalid_single_inflight_stale_and_rollback(
    ) {
        let mut form = FormState::new();
        // Register fields intentionally OUT OF visual focus order (`quota` -> `region` -> `name` -> `slug`)
        // to prove `first_invalid_id(&focus_order)` strictly honors visual/Tab focus order!
        form.register_field("quota", "10");
        form.register_field("region", "eu-legacy"); // grandfathered disabled historical ID
        form.register_field("name", "Acme");
        form.register_field("slug", "acme-core");
        form.register_field("locked_note", "");
        form.set_field_enabled("locked_note", false);
        form.set_field_error(
            "locked_note",
            Some("Disabled fields must never block submit"),
        );

        let focus_order = vec![
            "name".to_owned(),
            "slug".to_owned(),
            "region".to_owned(),
            "quota".to_owned(),
            "locked_note".to_owned(),
        ];

        assert!(!form.is_dirty());
        assert!(!form.is_submitting());
        assert!(form.is_valid());

        // 1. Untouched field error stays hidden until blurred (`mark_touched`) or submit is attempted!
        assert!(form.on_field_edit("name", ""));
        assert!(form.field("name").unwrap().dirty());
        assert!(form.is_dirty());
        form.set_field_error("name", Some("Project name is required."));
        form.set_field_error("quota", Some("Enter 1..100 GiB."));
        assert_eq!(
            form.visible_field_error("name"),
            None,
            "untouched field must suppress visible error before blur or submit"
        );

        // Blurring `quota` reveals `quota`'s error while `name` is still untouched:
        assert!(form.mark_field_touched("quota"));
        assert_eq!(form.visible_field_error("quota"), Some("Enter 1..100 GiB."));
        assert_eq!(form.visible_field_error("name"), None);

        // 2. Attempting submit with invalid fields emits 0 requests, reveals ALL errors, and picks
        //    `"name"` (FIRST in `focus_order`), NOT `"quota"` (which was registered first)!
        assert_eq!(
            form.try_begin_submit(&focus_order),
            FormSubmitOutcome::Invalid {
                first_invalid_id: "name".to_owned(),
                invalid_ids: vec!["name".to_owned(), "quota".to_owned()],
            }
        );
        assert!(!form.is_submitting());
        assert_eq!(
            form.visible_field_error("name"),
            Some("Project name is required.")
        );

        // Fix `"name"`, keep `"quota"` invalid -> next submit picks `"quota"`:
        form.on_field_edit("name", "Nova Kit");
        form.set_field_error("name", None::<String>);
        assert_eq!(
            form.try_begin_submit(&focus_order),
            FormSubmitOutcome::Invalid {
                first_invalid_id: "quota".to_owned(),
                invalid_ids: vec!["quota".to_owned()],
            }
        );

        // 3. Fix `"quota"` and switch `"region"` -> rapid Enter / double-click produces STRICTLY 1 ticket!
        form.on_field_edit("quota", "64");
        form.set_field_error("quota", None::<String>);
        form.on_field_edit("region", "us-east");

        let ticket1 = match form.try_begin_submit(&focus_order) {
            FormSubmitOutcome::Started(t) => t,
            other => panic!("expected Started, got {other:?}"),
        };
        assert!(form.is_submitting());
        assert_eq!(ticket1.submit_seq, 1);
        assert_eq!(
            ticket1.values.get("name").map(String::as_str),
            Some("Nova Kit")
        );
        assert_eq!(
            ticket1.values.get("region").map(String::as_str),
            Some("us-east")
        );

        // Second & third rapid submit attempts while `ticket1` is in flight are blocked!
        assert_eq!(
            form.try_begin_submit(&focus_order),
            FormSubmitOutcome::BlockedInFlight { active_seq: 1 }
        );
        assert_eq!(
            form.try_begin_submit(&focus_order),
            FormSubmitOutcome::BlockedInFlight { active_seq: 1 }
        );

        // 4. Server failure preserves 100% of draft values, unlocks retry, surfaces server field/form
        //    errors, and rejects duplicate/stale completions of `ticket1`!
        let first_err_field = form
            .resolve_submit_failure(
                &ticket1,
                Some("Slug already reserved in organization.".to_owned()),
                &[("slug".to_owned(), "Choose another handle.".to_owned())],
                &focus_order,
            )
            .expect("ticket1 failure applies");
        assert_eq!(first_err_field.as_deref(), Some("slug"));
        assert!(!form.is_submitting());
        assert_eq!(form.draft_value("name"), Some("Nova Kit"));
        assert_eq!(form.draft_value("quota"), Some("64"));
        assert_eq!(
            form.form_error(),
            Some("Slug already reserved in organization.")
        );
        assert_eq!(
            form.visible_field_error("slug"),
            Some("Choose another handle.")
        );

        // Late duplicate response for `ticket1` after failure is rejected (`NotInFlight`)!
        assert_eq!(
            form.resolve_submit_success(&ticket1),
            Err(FormAsyncReject::NotInFlight)
        );

        // User edits `"slug"` to `"nova-kit"`, starts `ticket2`; a stale straggler from `ticket1`
        // arrives while `ticket2` is in flight -> rejected (`StaleSubmit`) without touching draft!
        form.on_field_edit("slug", "nova-kit");
        form.set_field_error("slug", None::<String>);
        let ticket2 = match form.try_begin_submit(&focus_order) {
            FormSubmitOutcome::Started(t) => t,
            other => panic!("expected ticket2 Started, got {other:?}"),
        };
        assert_eq!(ticket2.submit_seq, 2);
        assert_eq!(
            form.resolve_submit_failure(
                &ticket1,
                Some("Late stale failure".to_owned()),
                &[],
                &focus_order,
            ),
            Err(FormAsyncReject::StaleSubmit {
                active_seq: 2,
                got_seq: 1,
            })
        );
        assert!(form.is_submitting());
        assert_eq!(form.draft_value("slug"), Some("nova-kit"));

        // 5. Cancel while `ticket2` is in flight (or dirty) bumps `form_epoch`, aborts in-flight state,
        //    restores all committed values INCLUDING grandfathered disabled `"eu-legacy"`, and rejects
        //    `ticket2` when it arrives late (`StaleEpoch`) without overwriting rolled-back values!
        let rollback = form.cancel_to_committed();
        assert!(!form.is_submitting());
        assert!(!form.is_dirty());
        assert_eq!(form.form_error(), None);
        assert_eq!(form.draft_value("name"), Some("Acme"));
        assert_eq!(form.draft_value("slug"), Some("acme-core"));
        assert_eq!(
            form.draft_value("region"),
            Some("eu-legacy"),
            "cancel rollback must preserve grandfathered disabled historical ID"
        );
        assert!(rollback
            .iter()
            .any(|(k, v)| k == "region" && v == "eu-legacy"));

        // Late `ticket2` success arriving after cancel is rejected by `StaleEpoch`!
        assert!(matches!(
            form.resolve_submit_success(&ticket2),
            Err(FormAsyncReject::StaleEpoch { .. })
        ));
        assert_eq!(form.draft_value("name"), Some("Acme"));

        // 6. Clean submit -> edit while in flight -> `resolve_submit_success` updates committed baseline
        //    WITHOUT clobbering the user's newer post-submit draft!
        form.on_field_edit("name", "Release v1");
        let ticket3 = match form.try_begin_submit(&focus_order) {
            FormSubmitOutcome::Started(t) => t,
            other => panic!("expected ticket3 Started, got {other:?}"),
        };
        // User types `"Release v2"` before `ticket3` finishes:
        form.on_field_edit("name", "Release v2");
        let clean = form
            .resolve_submit_success(&ticket3)
            .expect("ticket3 resolves committed baseline");
        assert!(!clean, "post-submit draft edit must keep form dirty");
        assert_eq!(
            form.draft_value("name"),
            Some("Release v2"),
            "late response must NEVER overwrite newer draft edits"
        );
        assert_eq!(form.committed_value("name"), Some("Release v1"));

        // Final submit of `"Release v2"` succeeds cleanly:
        let ticket4 = match form.try_begin_submit(&focus_order) {
            FormSubmitOutcome::Started(t) => t,
            other => panic!("expected ticket4 Started, got {other:?}"),
        };
        assert_eq!(form.resolve_submit_success(&ticket4), Ok(true));
        assert!(!form.is_dirty());
        assert_eq!(form.committed_value("name"), Some("Release v2"));
    }

    #[test]
    fn combobox_virtual_window_bounds_10k_options_and_preserves_short_lists() {
        let short = ComboBoxVirtualWindow::compute(12, 0.0, 28.0, 224.0, 4);
        assert!(!short.virtualized);
        assert_eq!((short.start, short.end), (0, 12));

        let top = ComboBoxVirtualWindow::compute(10_000, 0.0, 28.0, 224.0, 4);
        assert!(top.virtualized);
        assert_eq!(top.start, 0);
        assert!(
            top.mounted_count() <= 16,
            "10k ComboBox at top must mount <= 16 rows, got {}",
            top.mounted_count()
        );

        let mid = ComboBoxVirtualWindow::compute(10_000, 4_200.0 * 28.0, 28.0, 224.0, 4);
        assert!(mid.virtualized);
        assert!(mid.start <= 4_200 && mid.end > 4_207);
        assert!(
            mid.mounted_count() <= 20,
            "10k ComboBox mid-scroll must mount <= 20 rows, got {}",
            mid.mounted_count()
        );

        let tail = ComboBoxVirtualWindow::compute(10_000, 9_995.0 * 28.0, 28.0, 224.0, 4);
        assert_eq!(tail.end, 10_000);
        assert!(tail.mounted_count() <= 20);
    }
}
