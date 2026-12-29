//! Pure metrics and keyboard/editing state-machine helpers for optional `forms` controls.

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
}
