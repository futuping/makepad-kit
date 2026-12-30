//! Pure, GUI-independent metrics and state machines for v0.2 `feedback` controls
//! (`K-023 KitToast`, `K-024 KitAlert`, `K-025 KitBadge`, `K-026 KitProgress`).
//! Zero GUI, I/O, or system clock dependencies (`#![forbid(unsafe_code)]`).

use std::collections::VecDeque;

// ============================================================================
// K-023 KitToast — Per-window deduplicated queue, pause/resume timer & single removal
// ============================================================================

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ToastMetrics {
    pub width_px: u16,
    pub radius_px: u8,
    pub pad_x_px: u8,
    pub pad_y_px: u8,
    pub gap_px: u8,
    pub stack_gap_px: u8,
    pub viewport_margin_px: u8,
    pub icon_px: u8,
    pub action_height_px: u8,
    pub action_radius_px: u8,
    pub close_side_px: u8,
    pub title_font_px: f32,
    pub description_font_px: f32,
}

impl ToastMetrics {
    pub const TEMPLATE: &'static str = "KitToast";
    pub const DEFAULT_DURATION_MS: u64 = 4_000;
    pub const DEFAULT_MAX_VISIBLE: usize = 3;
    pub const DEFAULT: Self = Self {
        width_px: 356,
        radius_px: 10,
        pad_x_px: 14,
        pad_y_px: 12,
        gap_px: 10,
        stack_gap_px: 8,
        viewport_margin_px: 16,
        icon_px: 16,
        action_height_px: 24,
        action_radius_px: 7,
        close_side_px: 24,
        title_font_px: 14.0,
        description_font_px: 12.8,
    };
}

/// Semantic tone for `KitToast`, always paired with a distinct icon and accessible prefix.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum ToastTone {
    #[default]
    Default,
    Info,
    Success,
    Warning,
    Destructive,
}

impl ToastTone {
    pub const ALL: [Self; 5] = [
        Self::Default,
        Self::Info,
        Self::Success,
        Self::Warning,
        Self::Destructive,
    ];

    pub const fn readable_prefix(self) -> &'static str {
        match self {
            Self::Default => "Notification",
            Self::Info => "Info",
            Self::Success => "Success",
            Self::Warning => "Warning",
            Self::Destructive => "Error",
        }
    }

    pub const fn is_urgent(self) -> bool {
        matches!(self, Self::Destructive)
    }
}

/// Immutable notification payload keyed by stable `id`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ToastSpec {
    pub id: String,
    pub tone: ToastTone,
    pub title: String,
    pub description: String,
    pub action_label: Option<String>,
    /// Auto-dismiss duration in milliseconds (`0` = persistent until manually dismissed).
    pub duration_ms: u64,
    pub dismissable: bool,
}

impl ToastSpec {
    pub fn new(id: impl Into<String>, title: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            tone: ToastTone::Default,
            title: title.into(),
            description: String::new(),
            action_label: None,
            duration_ms: ToastMetrics::DEFAULT_DURATION_MS,
            dismissable: true,
        }
    }

    pub fn with_tone(mut self, tone: ToastTone) -> Self {
        self.tone = tone;
        self
    }

    pub fn with_description(mut self, description: impl Into<String>) -> Self {
        self.description = description.into();
        self
    }

    pub fn with_action(mut self, label: impl Into<String>) -> Self {
        let s = label.into();
        self.action_label = (!s.trim().is_empty()).then_some(s);
        self
    }

    pub fn with_duration_ms(mut self, duration_ms: u64) -> Self {
        self.duration_ms = duration_ms;
        self
    }

    pub fn with_dismissable(mut self, dismissable: bool) -> Self {
        self.dismissable = dismissable;
        self
    }

    pub fn accessible_summary(&self) -> String {
        let prefix = self.tone.readable_prefix();
        if self.description.trim().is_empty() {
            format!("{prefix}: {}", self.title)
        } else {
            format!("{prefix}: {} — {}", self.title, self.description)
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ToastEntry {
    pub spec: ToastSpec,
    pub remaining_ms: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ToastDismissReason {
    Timeout,
    ManualClose,
    ActionInvoked,
    Cleared,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ToastEnqueueOutcome {
    IgnoredEmptyId,
    ShownNew,
    UpdatedVisible,
    QueuedPending,
    UpdatedPending,
}

/// Deterministic per-window notification queue (`K-023`):
/// - Deduplicates by stable `ToastSpec::id` across both `visible` and `pending` entries.
/// - Caps on-screen stack to `max_visible` while queueing excess notifications in FIFO order.
/// - Freezes countdown timers while `paused` (pointer hover or keyboard focus inside toaster)
///   and resumes from the exact remaining duration on leave.
/// - Guarantees strictly single removal when manual close and timeout occur in the same frame.
#[derive(Clone, Debug)]
pub struct ToastQueue {
    max_visible: usize,
    visible: Vec<ToastEntry>,
    pending: VecDeque<ToastEntry>,
    paused: bool,
}

impl Default for ToastQueue {
    fn default() -> Self {
        Self::new(ToastMetrics::DEFAULT_MAX_VISIBLE)
    }
}

impl ToastQueue {
    pub fn new(max_visible: usize) -> Self {
        Self {
            max_visible: max_visible.max(1),
            visible: Vec::new(),
            pending: VecDeque::new(),
            paused: false,
        }
    }

    pub fn max_visible(&self) -> usize {
        self.max_visible
    }

    pub fn set_max_visible(&mut self, max_visible: usize) {
        self.max_visible = max_visible.max(1);
        self.promote_pending();
    }

    pub fn visible(&self) -> &[ToastEntry] {
        &self.visible
    }

    pub fn pending_len(&self) -> usize {
        self.pending.len()
    }

    pub fn is_empty(&self) -> bool {
        self.visible.is_empty() && self.pending.is_empty()
    }

    pub fn is_paused(&self) -> bool {
        self.paused
    }

    pub fn set_paused(&mut self, paused: bool) {
        self.paused = paused;
    }

    /// True only when at least one visible toast has a finite countdown and the queue is unpaused.
    pub fn needs_timer_tick(&self) -> bool {
        !self.paused && self.visible.iter().any(|e| e.spec.duration_ms > 0)
    }

    fn promote_pending(&mut self) {
        while self.visible.len() < self.max_visible {
            let Some(next) = self.pending.pop_front() else {
                break;
            };
            self.visible.push(next);
        }
    }

    pub fn enqueue(&mut self, spec: ToastSpec) -> ToastEnqueueOutcome {
        if spec.id.trim().is_empty() {
            return ToastEnqueueOutcome::IgnoredEmptyId;
        }
        let duration = spec.duration_ms;
        if let Some(existing) = self.visible.iter_mut().find(|e| e.spec.id == spec.id) {
            existing.spec = spec;
            existing.remaining_ms = duration;
            return ToastEnqueueOutcome::UpdatedVisible;
        }
        if let Some(existing) = self.pending.iter_mut().find(|e| e.spec.id == spec.id) {
            existing.spec = spec;
            existing.remaining_ms = duration;
            return ToastEnqueueOutcome::UpdatedPending;
        }
        let entry = ToastEntry {
            spec,
            remaining_ms: duration,
        };
        if self.visible.len() < self.max_visible {
            self.visible.push(entry);
            ToastEnqueueOutcome::ShownNew
        } else {
            self.pending.push_back(entry);
            ToastEnqueueOutcome::QueuedPending
        }
    }

    pub fn dismiss(&mut self, id: &str, _reason: ToastDismissReason) -> Option<ToastSpec> {
        if let Some(idx) = self.visible.iter().position(|e| e.spec.id == id) {
            let removed = self.visible.remove(idx).spec;
            self.promote_pending();
            if self.visible.is_empty() {
                self.paused = false;
            }
            return Some(removed);
        }
        if let Some(idx) = self.pending.iter().position(|e| e.spec.id == id) {
            return self.pending.remove(idx).map(|e| e.spec);
        }
        None
    }

    pub fn clear_all(&mut self) -> Vec<(ToastSpec, ToastDismissReason)> {
        let mut removed = Vec::with_capacity(self.visible.len() + self.pending.len());
        for entry in self.visible.drain(..) {
            removed.push((entry.spec, ToastDismissReason::Cleared));
        }
        for entry in self.pending.drain(..) {
            removed.push((entry.spec, ToastDismissReason::Cleared));
        }
        self.paused = false;
        removed
    }

    /// Advances visible countdowns by `delta_ms` (no-op while `paused == true`).
    /// Newly promoted pending toasts retain their full duration rather than losing `delta_ms`.
    pub fn advance_ms(&mut self, delta_ms: u64) -> Vec<(ToastSpec, ToastDismissReason)> {
        if self.paused || delta_ms == 0 || self.visible.is_empty() {
            return Vec::new();
        }
        let mut expired = Vec::new();
        let mut kept = Vec::with_capacity(self.visible.len());
        for mut entry in self.visible.drain(..) {
            if entry.spec.duration_ms > 0 {
                entry.remaining_ms = entry.remaining_ms.saturating_sub(delta_ms);
                if entry.remaining_ms == 0 {
                    expired.push((entry.spec, ToastDismissReason::Timeout));
                    continue;
                }
            }
            kept.push(entry);
        }
        self.visible = kept;
        self.promote_pending();
        if self.visible.is_empty() {
            self.paused = false;
        }
        expired
    }
}

// ============================================================================
// K-024 KitAlert — Four non-color-only semantic tones, narrow/200% wrap & live dedup
// ============================================================================

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AlertMetrics {
    pub radius_px: u8,
    pub pad_x_px: u8,
    pub pad_y_px: u8,
    pub icon_px: u8,
    pub col_gap_px: u8,
    pub row_gap_px: u8,
    pub action_gap_px: u8,
    pub close_side_px: u8,
    pub narrow_wrap_threshold_px: u16,
    pub title_font_px: f32,
    pub body_font_px: f32,
}

impl AlertMetrics {
    pub const TEMPLATE: &'static str = "KitAlert";
    pub const DEFAULT: Self = Self {
        radius_px: 10,
        pad_x_px: 12,
        pad_y_px: 10,
        icon_px: 16,
        col_gap_px: 10,
        row_gap_px: 4,
        action_gap_px: 8,
        close_side_px: 24,
        narrow_wrap_threshold_px: 360,
        title_font_px: 14.0,
        body_font_px: 14.0,
    };
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum AlertTone {
    #[default]
    Default,
    Info,
    Success,
    Warning,
    Destructive,
}

impl AlertTone {
    pub const ALL: [Self; 5] = [
        Self::Default,
        Self::Info,
        Self::Success,
        Self::Warning,
        Self::Destructive,
    ];

    pub const fn template(self) -> &'static str {
        match self {
            Self::Default => "KitAlert",
            Self::Info => "KitAlertInfo",
            Self::Success => "KitAlertSuccess",
            Self::Warning => "KitAlertWarning",
            Self::Destructive => "KitAlertDestructive",
        }
    }

    /// Readable non-color-only semantic label exposed to assistive technology.
    pub const fn readable_prefix(self) -> &'static str {
        match self {
            Self::Default => "Notice",
            Self::Info => "Info",
            Self::Success => "Success",
            Self::Warning => "Warning",
            Self::Destructive => "Error",
        }
    }

    /// Distinguishes urgent `Role::Alert` (`Assertive`) from routine `Role::Status` (`Polite`).
    pub const fn is_urgent(self) -> bool {
        matches!(self, Self::Destructive)
    }
}

/// Decides whether `KitAlert`'s action button row wraps underneath the body copy instead of
/// sitting inline on the right, keeping actions 100% reachable in narrow windows and at `200%` font scale.
pub fn should_wrap_alert_action(
    available_width_px: f64,
    font_scale: f64,
    has_action: bool,
) -> bool {
    if !has_action {
        return false;
    }
    let scale = if font_scale.is_finite() {
        font_scale.max(0.5)
    } else {
        1.0
    };
    !available_width_px.is_finite()
        || available_width_px < (AlertMetrics::DEFAULT.narrow_wrap_threshold_px as f64) * scale
        || scale >= 1.35
}

/// Deduplicates live-region announcements so repeated redraws of identical alert copy
/// do not re-trigger screen-reader announcements.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AlertAnnouncementTracker {
    last_signature: Option<(AlertTone, String, String)>,
}

impl AlertAnnouncementTracker {
    pub fn observe(&mut self, tone: AlertTone, title: &str, description: &str) -> bool {
        let sig = (tone, title.trim().to_owned(), description.trim().to_owned());
        if self.last_signature.as_ref() == Some(&sig) {
            false
        } else {
            self.last_signature = Some(sig);
            true
        }
    }

    pub fn reset(&mut self) {
        self.last_signature = None;
    }
}

// ============================================================================
// K-025 KitBadge — Status & numeric pill with zero-value policy and overflow exact a11y
// ============================================================================

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BadgeMetrics {
    pub height_px: u8,
    pub radius_px: u8,
    pub pad_x_px: u8,
    pub gap_px: u8,
    pub max_width_px: u16,
    pub font_px: f32,
}

impl BadgeMetrics {
    pub const DEFAULT: Self = Self {
        height_px: 20,
        radius_px: 10,
        pad_x_px: 8,
        gap_px: 4,
        max_width_px: 180,
        font_px: 12.0,
    };
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum BadgeVariant {
    #[default]
    Default,
    Secondary,
    Outline,
    Destructive,
}

impl BadgeVariant {
    pub const ALL: [Self; 4] = [
        Self::Default,
        Self::Secondary,
        Self::Outline,
        Self::Destructive,
    ];

    pub const fn template(self) -> &'static str {
        match self {
            Self::Default => "KitBadge",
            Self::Secondary => "KitBadgeSecondary",
            Self::Outline => "KitBadgeOutline",
            Self::Destructive => "KitBadgeDestructive",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum BadgeZeroPolicy {
    #[default]
    ShowZero,
    HideZero,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BadgeDisplay {
    pub visible: bool,
    pub visual_text: String,
    /// Full un-truncated status or exact count (`"100"` even when `visual_text` is `"99+"`).
    pub a11y_label: String,
}

/// Resolves visual pill text and exact accessible name for `KitBadge` (`K-025`).
pub fn resolve_badge_display(
    status_text: &str,
    count: Option<u64>,
    max_count: u64,
    zero_policy: BadgeZeroPolicy,
    a11y_prefix: &str,
) -> BadgeDisplay {
    let prefix = a11y_prefix.trim();
    if let Some(n) = count {
        if n == 0 && zero_policy == BadgeZeroPolicy::HideZero {
            return BadgeDisplay {
                visible: false,
                visual_text: String::new(),
                a11y_label: String::new(),
            };
        }
        let cap = if max_count == 0 { u64::MAX } else { max_count };
        let visual_text = if n > cap {
            format!("{cap}+")
        } else {
            n.to_string()
        };
        let exact = n.to_string();
        let a11y_label = if !prefix.is_empty() {
            format!("{prefix}: {exact}")
        } else if !status_text.trim().is_empty() {
            format!("{}: {exact}", status_text.trim())
        } else {
            exact
        };
        return BadgeDisplay {
            visible: true,
            visual_text,
            a11y_label,
        };
    }

    let full = status_text.trim();
    if full.is_empty() {
        return BadgeDisplay {
            visible: false,
            visual_text: String::new(),
            a11y_label: String::new(),
        };
    }
    let a11y_label = if !prefix.is_empty() {
        format!("{prefix}: {full}")
    } else {
        full.to_owned()
    };
    BadgeDisplay {
        visible: true,
        visual_text: full.to_owned(),
        a11y_label,
    }
}

// ============================================================================
// K-026 KitProgress — Clamped determinate, zero-span guard & reduced-motion halt
// ============================================================================

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ProgressMetrics {
    pub track_height_px: u8,
    pub track_radius_px: u8,
    pub header_gap_px: u8,
    pub indeterminate_segment_ratio: f32,
    pub font_px: f32,
}

impl ProgressMetrics {
    pub const TEMPLATE: &'static str = "KitProgress";
    pub const DEFAULT: Self = Self {
        track_height_px: 4,
        track_radius_px: 2,
        header_gap_px: 8,
        indeterminate_segment_ratio: 0.38,
        font_px: 14.0,
    };
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ProgressSpec {
    pub min: f64,
    pub max: f64,
}

impl Default for ProgressSpec {
    fn default() -> Self {
        Self {
            min: 0.0,
            max: 100.0,
        }
    }
}

impl ProgressSpec {
    pub fn normalized_bounds(self) -> (f64, f64) {
        let lo = if self.min.is_finite() { self.min } else { 0.0 };
        let hi = if self.max.is_finite() {
            self.max
        } else {
            100.0
        };
        if hi >= lo {
            (lo, hi)
        } else {
            (hi, lo)
        }
    }

    pub fn clamp(self, value: f64) -> f64 {
        let (lo, hi) = self.normalized_bounds();
        if !value.is_finite() {
            return lo;
        }
        value.clamp(lo, hi)
    }

    /// Safe `[0.0, 1.0]` ratio; never divides by zero when `min == max`.
    pub fn ratio_for(self, value: f64) -> f64 {
        let (lo, hi) = self.normalized_bounds();
        let span = hi - lo;
        if span <= 1e-12 {
            return if value.is_finite() && value >= hi {
                1.0
            } else {
                0.0
            };
        }
        ((self.clamp(value) - lo) / span).clamp(0.0, 1.0)
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ProgressState {
    pub spec: ProgressSpec,
    pub value: f64,
    pub indeterminate: bool,
    pub reduced_motion: bool,
    /// Normalized `[0.0, 1.0)` animation phase for indeterminate sweep.
    pub phase: f64,
}

impl Default for ProgressState {
    fn default() -> Self {
        Self {
            spec: ProgressSpec::default(),
            value: 0.0,
            indeterminate: false,
            reduced_motion: false,
            phase: 0.0,
        }
    }
}

impl ProgressState {
    pub fn clamped_value(&self) -> Option<f64> {
        (!self.indeterminate).then(|| self.spec.clamp(self.value))
    }

    pub fn ratio(&self) -> Option<f64> {
        (!self.indeterminate).then(|| self.spec.ratio_for(self.value))
    }

    pub fn percent_rounded(&self) -> Option<u8> {
        self.ratio()
            .map(|r| (r * 100.0).round().clamp(0.0, 100.0) as u8)
    }

    /// Quantizes announcements to `5%` buckets (plus exact `0%` and `100%`) so rapid updates
    /// never flood assistive live regions.
    pub fn announced_percent_bucket(&self) -> Option<u8> {
        let pct = self.percent_rounded()?;
        if pct == 0 || pct == 100 {
            Some(pct)
        } else {
            Some((pct / 5) * 5)
        }
    }

    pub fn is_complete(&self) -> bool {
        self.ratio().is_some_and(|r| r >= 1.0 - 1e-9)
    }

    /// Returns `true` strictly when continuous per-frame animation is required.
    /// Halts immediately when `!visible`, `reduced_motion == true`, or determinate (including `100%`).
    pub fn needs_continuous_redraw(&self, visible: bool) -> bool {
        visible && self.indeterminate && !self.reduced_motion
    }

    /// Returns `(start_ratio, end_ratio)` in `[0.0, 1.0]` for the filled indicator bar.
    pub fn bar_segment(&self) -> (f64, f64) {
        if let Some(r) = self.ratio() {
            return (0.0, r);
        }
        let seg = (ProgressMetrics::DEFAULT.indeterminate_segment_ratio as f64).clamp(0.15, 0.8);
        if self.reduced_motion {
            // Static centered bar when `reduced_motion` is active: clear indeterminate visual without motion.
            let start = (1.0 - seg) * 0.5;
            return (start, start + seg);
        }
        let p = self.phase.rem_euclid(1.0);
        let travel = 1.0 + seg;
        let head = p * travel;
        let tail = head - seg;
        (tail.clamp(0.0, 1.0), head.clamp(0.0, 1.0))
    }

    pub fn advance_phase(&mut self, delta_seconds: f64) {
        if self.indeterminate
            && !self.reduced_motion
            && delta_seconds.is_finite()
            && delta_seconds > 0.0
        {
            self.phase = (self.phase + delta_seconds * 0.72).rem_euclid(1.0);
        }
    }
}

// ============================================================================
// K-038 KitEmptyState — Four-mode empty state with loading anti-flash & permission gate
// ============================================================================

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EmptyStateMetrics {
    pub radius_px: u8,
    pub pad_x_px: u8,
    pub pad_y_px: u8,
    pub icon_box_px: u8,
    pub icon_radius_px: u8,
    pub icon_px: u8,
    pub gap_px: u8,
    pub title_font_px: f32,
    pub desc_font_px: f32,
}

impl EmptyStateMetrics {
    pub const TEMPLATE: &'static str = "KitEmptyState";
    pub const DEFAULT: Self = Self {
        radius_px: 12,
        pad_x_px: 24,
        pad_y_px: 28,
        icon_box_px: 36,
        icon_radius_px: 10,
        icon_px: 18,
        gap_px: 8,
        title_font_px: 14.0,
        desc_font_px: 13.5,
    };
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum EmptyStateKind {
    /// First-time empty dataset (e.g. `"No projects yet"` + `"Create project"` CTA).
    #[default]
    InitialEmpty,
    /// Search or filter matched 0 items (`"No matching results"` + `"Clear filter"` CTA).
    FilteredEmpty,
    /// User lacks permission (`"Access restricted"` — strictly hides unauthorized CTAs!).
    NoPermission,
    /// Fetch or query failed (`"Failed to load records"` + `"Retry"` CTA).
    Error,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EmptyStateActionIntent {
    PrimaryCreate,
    ClearFilter,
    Retry,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EmptyStateResolution {
    /// When `loading == true`, suppresses empty copy and actions so `"No data"` never flashes!
    pub suppress_for_loading: bool,
    pub title: String,
    pub description: String,
    pub action_label: Option<String>,
    pub action_intent: Option<EmptyStateActionIntent>,
}

/// Resolves display copy and permitted CTA for `KitEmptyState` (`K-038`).
/// - While `loading` is `true`, suppresses empty state copy & CTA completely (zero premature `"No data"` flash!).
/// - In `EmptyStateKind::NoPermission` (or when `!action_permitted`), strictly hides any CTA.
pub fn resolve_empty_state(
    kind: EmptyStateKind,
    loading: bool,
    action_permitted: bool,
    custom_title: &str,
    custom_description: &str,
    custom_action: &str,
) -> EmptyStateResolution {
    if loading {
        return EmptyStateResolution {
            suppress_for_loading: true,
            title: String::new(),
            description: String::new(),
            action_label: None,
            action_intent: None,
        };
    }

    let (def_title, def_desc, def_act, intent) = match kind {
        EmptyStateKind::InitialEmpty => (
            "No items yet",
            "Get started by creating your first item.",
            "Create item",
            Some(EmptyStateActionIntent::PrimaryCreate),
        ),
        EmptyStateKind::FilteredEmpty => (
            "No matching results",
            "Try adjusting or clearing your current filter.",
            "Clear filter",
            Some(EmptyStateActionIntent::ClearFilter),
        ),
        EmptyStateKind::NoPermission => (
            "Permission required",
            "You do not have access to view or modify these records.",
            "",
            None,
        ),
        EmptyStateKind::Error => (
            "Unable to load data",
            "A temporary error occurred while fetching records.",
            "Retry",
            Some(EmptyStateActionIntent::Retry),
        ),
    };

    let title = if custom_title.trim().is_empty() {
        def_title.to_owned()
    } else {
        custom_title.trim().to_owned()
    };
    let description = if custom_description.trim().is_empty() {
        def_desc.to_owned()
    } else {
        custom_description.trim().to_owned()
    };

    let allow_cta = kind != EmptyStateKind::NoPermission && action_permitted;
    let (action_label, action_intent) = if allow_cta {
        let act = if custom_action.trim().is_empty() {
            def_act.to_owned()
        } else {
            custom_action.trim().to_owned()
        };
        if act.is_empty() {
            (None, None)
        } else {
            (Some(act), intent)
        }
    } else {
        (None, None)
    };

    EmptyStateResolution {
        suppress_for_loading: false,
        title,
        description,
        action_label,
        action_intent,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn toast_queue_deduplicates_caps_visible_pauses_resumes_and_removes_once_on_same_frame_race() {
        let mut q = ToastQueue::new(2);
        assert_eq!(
            q.enqueue(ToastSpec::new("t1", "Saved").with_duration_ms(1_000)),
            ToastEnqueueOutcome::ShownNew
        );
        assert_eq!(
            q.enqueue(ToastSpec::new("t2", "Synced").with_duration_ms(2_000)),
            ToastEnqueueOutcome::ShownNew
        );
        // Excess concurrent toasts enter FIFO pending queue without starting countdown early.
        assert_eq!(
            q.enqueue(ToastSpec::new("t3", "Exported").with_duration_ms(1_500)),
            ToastEnqueueOutcome::QueuedPending
        );
        assert_eq!(q.visible().len(), 2);
        assert_eq!(q.pending_len(), 1);

        // Deduplicating existing visible ID updates in place without adding a duplicate entry.
        assert_eq!(
            q.enqueue(ToastSpec::new("t1", "Saved v2").with_duration_ms(1_000)),
            ToastEnqueueOutcome::UpdatedVisible
        );
        assert_eq!(q.visible().len(), 2);
        assert_eq!(q.visible()[0].spec.title, "Saved v2");

        // Advance 600ms -> t1 has 400ms left, t2 has 1400ms left, pending t3 still has full 1500ms.
        assert!(q.advance_ms(600).is_empty());
        assert_eq!(q.visible()[0].remaining_ms, 400);
        assert_eq!(q.visible()[1].remaining_ms, 1_400);

        // Hover / focus pause freezes remaining durations across arbitrary ticks.
        q.set_paused(true);
        assert!(!q.needs_timer_tick());
        assert!(q.advance_ms(5_000).is_empty());
        assert_eq!(q.visible()[0].remaining_ms, 400);

        // Leaving hover/focus resumes exact remaining duration.
        q.set_paused(false);
        assert!(q.needs_timer_tick());

        // Same-frame race: user manually closes `t1` in the same frame that 500ms elapses!
        // `t1` MUST be removed strictly ONCE (`ManualClose`), promoting `t3` with its full 1500ms intact!
        let manual = q.dismiss("t1", ToastDismissReason::ManualClose);
        assert_eq!(manual.as_ref().map(|s| s.id.as_str()), Some("t1"));
        let expired = q.advance_ms(500);
        assert!(
            expired.is_empty(),
            "t1 must not expire a second time and newly promoted t3/t2 must not expire yet: {expired:?}"
        );
        assert_eq!(q.visible().len(), 2);
        assert_eq!(q.visible()[0].spec.id, "t2");
        assert_eq!(q.visible()[0].remaining_ms, 900);
        assert_eq!(q.visible()[1].spec.id, "t3");
        assert_eq!(q.visible()[1].remaining_ms, 1_000);

        // Advancing 950ms expires `t2` once while leaving `t3` at 50ms.
        let exp2 = q.advance_ms(950);
        assert_eq!(exp2.len(), 1);
        assert_eq!(exp2[0].0.id, "t2");
        assert_eq!(exp2[0].1, ToastDismissReason::Timeout);
        assert_eq!(q.visible().len(), 1);
        assert_eq!(q.visible()[0].spec.id, "t3");
    }

    #[test]
    fn alert_tones_wrap_policy_and_announcement_dedup_hold() {
        for tone in AlertTone::ALL {
            assert!(!tone.readable_prefix().is_empty());
            assert!(tone.template().starts_with("KitAlert"));
        }
        assert!(!AlertTone::Info.is_urgent());
        assert!(!AlertTone::Success.is_urgent());
        assert!(!AlertTone::Warning.is_urgent());
        assert!(AlertTone::Destructive.is_urgent());

        // Narrow window or 200% font wraps action row; wide 100% stays inline.
        assert!(!should_wrap_alert_action(520.0, 1.0, true));
        assert!(should_wrap_alert_action(280.0, 1.0, true));
        assert!(should_wrap_alert_action(520.0, 2.0, true));
        assert!(!should_wrap_alert_action(220.0, 2.0, false));

        let mut tracker = AlertAnnouncementTracker::default();
        assert!(tracker.observe(AlertTone::Warning, "Quota near limit", "85% used"));
        assert!(!tracker.observe(AlertTone::Warning, "Quota near limit", "85% used"));
        assert!(tracker.observe(AlertTone::Destructive, "Quota exceeded", "100% used"));
    }

    #[test]
    fn badge_zero_policy_and_overflow_preserve_exact_accessible_count() {
        let hidden_zero =
            resolve_badge_display("", Some(0), 99, BadgeZeroPolicy::HideZero, "Unread");
        assert!(!hidden_zero.visible);

        let shown_zero =
            resolve_badge_display("", Some(0), 99, BadgeZeroPolicy::ShowZero, "Unread");
        assert!(shown_zero.visible);
        assert_eq!(shown_zero.visual_text, "0");
        assert_eq!(shown_zero.a11y_label, "Unread: 0");

        let exact_99 = resolve_badge_display("", Some(99), 99, BadgeZeroPolicy::ShowZero, "Unread");
        assert_eq!(exact_99.visual_text, "99");
        assert_eq!(exact_99.a11y_label, "Unread: 99");

        let over_100 =
            resolve_badge_display("", Some(100), 99, BadgeZeroPolicy::ShowZero, "Unread");
        assert_eq!(over_100.visual_text, "99+");
        assert_eq!(over_100.a11y_label, "Unread: 100");
    }

    #[test]
    fn progress_sequence_indeterminate_40_100_retry_zero_span_and_reduced_motion_halt() {
        let mut st = ProgressState {
            indeterminate: true,
            ..Default::default()
        };
        assert!(st.needs_continuous_redraw(true));
        assert!(!st.needs_continuous_redraw(false));
        assert_eq!(st.clamped_value(), None);

        // Indeterminate -> 40% -> 100% -> retry (indeterminate)
        st.indeterminate = false;
        st.value = 40.0;
        assert!(!st.needs_continuous_redraw(true));
        assert_eq!(st.percent_rounded(), Some(40));
        assert!(!st.is_complete());

        st.value = 100.0;
        assert!(st.is_complete());
        assert!(!st.needs_continuous_redraw(true));
        assert_eq!(st.percent_rounded(), Some(100));

        // Retry back to indeterminate with reduced_motion: zero continuous redraws!
        st.indeterminate = true;
        st.reduced_motion = true;
        assert!(!st.needs_continuous_redraw(true));
        let (s0, s1) = st.bar_segment();
        assert!(s0 > 0.2 && s1 < 0.8 && s1 > s0);

        // Zero-span (`min == max`) never divides by zero or produces NaN!
        let zero_span = ProgressState {
            spec: ProgressSpec {
                min: 50.0,
                max: 50.0,
            },
            value: 50.0,
            indeterminate: false,
            reduced_motion: false,
            phase: 0.0,
        };
        let r = zero_span.ratio().expect("determinate ratio");
        assert!(r.is_finite() && (r - 1.0).abs() < 1e-9);
    }

    #[test]
    fn empty_state_suppresses_loading_flash_hides_unauthorized_cta_and_distinguishes_modes() {
        // Loading anti-flash: never flashes "No data" while waiting for async response!
        let loading_res = resolve_empty_state(
            EmptyStateKind::InitialEmpty,
            true,
            true,
            "No tables",
            "Create one",
            "Create",
        );
        assert!(loading_res.suppress_for_loading);
        assert!(loading_res.title.is_empty());
        assert!(loading_res.action_label.is_none());

        // NoPermission strictly hides CTA even if `action_permitted: true` and `custom_action` set!
        let no_perm = resolve_empty_state(
            EmptyStateKind::NoPermission,
            false,
            true,
            "",
            "",
            "Create Restricted Table",
        );
        assert!(!no_perm.suppress_for_loading);
        assert!(no_perm.action_label.is_none());
        assert!(no_perm.action_intent.is_none());

        // InitialEmpty without permission also hides unauthorized CTA.
        let read_only_init =
            resolve_empty_state(EmptyStateKind::InitialEmpty, false, false, "", "", "Create");
        assert!(read_only_init.action_label.is_none());

        // FilteredEmpty & Error expose distinct action intents.
        let filtered = resolve_empty_state(EmptyStateKind::FilteredEmpty, false, true, "", "", "");
        assert_eq!(
            filtered.action_intent,
            Some(EmptyStateActionIntent::ClearFilter)
        );
        assert_eq!(filtered.action_label.as_deref(), Some("Clear filter"));

        let err = resolve_empty_state(EmptyStateKind::Error, false, true, "", "", "");
        assert_eq!(err.action_intent, Some(EmptyStateActionIntent::Retry));
        assert_eq!(err.action_label.as_deref(), Some("Retry"));
    }
}
