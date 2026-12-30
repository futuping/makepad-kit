//! Pure, GUI-independent models for `v0.5` Batch `D3`:
//! - `K-055 KitSkeleton` (`feedback` feature): exact target geometry reservation (zero layout shift),
//!   anti-flash short-request delay, parent-only `BUSY` semantics (individual bars hidden from screen
//!   readers and non-focusable), and immediate animation halt when hidden, completed, or `reduced_motion`.
//! - `K-056 KitFileDrop` (`dropzone` feature): unified intake intent across drag-drop, keyboard button,
//!   and system file picker; host per-file validation with explicit rejection reasons; nested drop-zone
//!   single-consume token; non-destructive picker cancel; and full keyboard fallback when drag-drop is unavailable.

use std::fmt;

// ============================================================================
// K-055 Skeleton Pure Geometry, Anti-Flash & Animation-Halt Model
// ============================================================================

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SkeletonShape {
    #[default]
    RoundedRect,
    Circle,
    TextLine,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AsyncContentPhase {
    #[default]
    Idle,
    /// Fast loading window (`elapsed_ms < anti_flash_delay_ms`): suppress skeleton flash!
    PendingAntiFlash,
    /// Slow loading (`elapsed_ms >= anti_flash_delay_ms`): render reserved-size skeleton (`BUSY`).
    ShowingSkeleton,
    Loaded,
    EmptyResult,
    ErrorState,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SkeletonMetrics {
    pub default_height_px: f64,
    pub default_radius_px: f64,
    pub anti_flash_delay_ms: u64,
    pub pulse_period_sec: f64,
    pub min_pulse_alpha: f32,
    pub max_pulse_alpha: f32,
}

impl SkeletonMetrics {
    pub const DEFAULT: Self = Self {
        default_height_px: 20.0,
        default_radius_px: 8.0,
        anti_flash_delay_ms: 120,
        pulse_period_sec: 1.6,
        min_pulse_alpha: 0.45,
        max_pulse_alpha: 1.0,
    };
}

/// Pure controller for a single `KitSkeleton` bar/circle/card.
#[derive(Clone, Debug)]
pub struct SkeletonBarState {
    pub shape: SkeletonShape,
    pub reserved_width_px: f64,
    pub reserved_height_px: f64,
    pub radius_px: f64,
    pub visible: bool,
    pub active: bool,
    pub reduced_motion: bool,
}

impl Default for SkeletonBarState {
    fn default() -> Self {
        Self {
            shape: SkeletonShape::RoundedRect,
            reserved_width_px: 240.0,
            reserved_height_px: SkeletonMetrics::DEFAULT.default_height_px,
            radius_px: SkeletonMetrics::DEFAULT.default_radius_px,
            visible: true,
            active: true,
            reduced_motion: false,
        }
    }
}

impl SkeletonBarState {
    /// True iff continuous pulse `NextFrame` ticks should be scheduled.
    /// Returns `false` (`0` wasted redraws) whenever hidden, completed (`!active`), or `reduced_motion`.
    pub const fn should_animate(&self) -> bool {
        self.visible && self.active && !self.reduced_motion
    }

    /// Individual skeleton placeholders are NEVER focusable and NEVER announced individually by screen readers.
    pub const fn is_focusable(&self) -> bool {
        false
    }

    pub const fn hidden_from_a11y_tree(&self) -> bool {
        true
    }

    /// Deterministic cosine pulse alpha in `[min_pulse_alpha, max_pulse_alpha]`, or static `0.72` in `reduced_motion`.
    pub fn pulse_alpha_at(&self, elapsed_sec: f64) -> f32 {
        if !self.should_animate() || !elapsed_sec.is_finite() {
            return 0.72;
        }
        let m = SkeletonMetrics::DEFAULT;
        let phase = (elapsed_sec / m.pulse_period_sec).rem_euclid(1.0);
        let wave = 0.5 - 0.5 * (phase * std::f64::consts::TAU).cos();
        m.min_pulse_alpha + (m.max_pulse_alpha - m.min_pulse_alpha) * (wave as f32)
    }
}

/// Coordinates a parent loading container's `States::BUSY` semantics, anti-flash delay for fast loads,
/// and exact target box height reservation so `ShowingSkeleton -> Loaded/Empty/Error` causes 0px layout shift.
#[derive(Clone, Debug)]
pub struct SkeletonRegionController {
    phase: AsyncContentPhase,
    reserved_size_px: (f64, f64),
    anti_flash_delay_ms: u64,
    elapsed_loading_ms: u64,
    request_epoch: u64,
    skeleton_flash_count: usize,
}

impl Default for SkeletonRegionController {
    fn default() -> Self {
        Self::new((360.0, 116.0), SkeletonMetrics::DEFAULT.anti_flash_delay_ms)
    }
}

impl SkeletonRegionController {
    pub fn new(reserved_size_px: (f64, f64), anti_flash_delay_ms: u64) -> Self {
        Self {
            phase: AsyncContentPhase::Idle,
            reserved_size_px: (reserved_size_px.0.max(1.0), reserved_size_px.1.max(1.0)),
            anti_flash_delay_ms,
            elapsed_loading_ms: 0,
            request_epoch: 0,
            skeleton_flash_count: 0,
        }
    }

    pub const fn phase(&self) -> AsyncContentPhase {
        self.phase
    }

    pub const fn reserved_size_px(&self) -> (f64, f64) {
        self.reserved_size_px
    }

    pub const fn request_epoch(&self) -> u64 {
        self.request_epoch
    }

    pub const fn skeleton_flash_count(&self) -> usize {
        self.skeleton_flash_count
    }

    /// Parent container `States::BUSY` flag (owned by parent container, never spammed per child bar).
    pub const fn parent_a11y_busy(&self) -> bool {
        matches!(
            self.phase,
            AsyncContentPhase::PendingAntiFlash | AsyncContentPhase::ShowingSkeleton
        )
    }

    pub const fn should_show_skeleton_bars(&self) -> bool {
        matches!(self.phase, AsyncContentPhase::ShowingSkeleton)
    }

    pub fn begin_request(&mut self) -> u64 {
        self.request_epoch += 1;
        self.elapsed_loading_ms = 0;
        if self.anti_flash_delay_ms == 0 {
            self.phase = AsyncContentPhase::ShowingSkeleton;
            self.skeleton_flash_count += 1;
        } else {
            self.phase = AsyncContentPhase::PendingAntiFlash;
        }
        self.request_epoch
    }

    pub fn advance_time_ms(&mut self, delta_ms: u64) -> AsyncContentPhase {
        if self.phase == AsyncContentPhase::PendingAntiFlash {
            self.elapsed_loading_ms = self.elapsed_loading_ms.saturating_add(delta_ms);
            if self.elapsed_loading_ms >= self.anti_flash_delay_ms {
                self.phase = AsyncContentPhase::ShowingSkeleton;
                self.skeleton_flash_count += 1;
            }
        }
        self.phase
    }

    pub fn resolve_loaded(&mut self, epoch: u64) -> bool {
        if epoch != self.request_epoch {
            return false;
        }
        self.phase = AsyncContentPhase::Loaded;
        true
    }

    pub fn resolve_empty(&mut self, epoch: u64) -> bool {
        if epoch != self.request_epoch {
            return false;
        }
        self.phase = AsyncContentPhase::EmptyResult;
        true
    }

    pub fn resolve_error(&mut self, epoch: u64) -> bool {
        if epoch != self.request_epoch {
            return false;
        }
        self.phase = AsyncContentPhase::ErrorState;
        true
    }
}

// ============================================================================
// K-056 FileDrop Unified Intake, Per-File Validation & Nested Guard Model
// ============================================================================

/// Entry channel producing a unified `FileIntakeIntent`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FileIntakeSource {
    DragAndDrop,
    KeyboardOrButtonPicker,
    SystemFileChooser,
}

/// Host-inspected file metadata / handle descriptor (never reads disk directly inside the UI kit).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FileDescriptor {
    pub id: String,
    pub name: String,
    pub mime_type: String,
    pub size_bytes: u64,
}

impl FileDescriptor {
    pub fn new(
        id: impl Into<String>,
        name: impl Into<String>,
        mime_type: impl Into<String>,
        size_bytes: u64,
    ) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            mime_type: mime_type.into(),
            size_bytes,
        }
    }

    pub fn extension_lower(&self) -> Option<String> {
        let (_, ext) = self.name.rsplit_once('.')?;
        let clean = ext.trim().to_ascii_lowercase();
        (!clean.is_empty()).then_some(clean)
    }

    pub fn format_human_size(&self) -> String {
        if self.size_bytes >= 1024 * 1024 {
            format!("{:.2} MiB", (self.size_bytes as f64) / (1024.0 * 1024.0))
        } else if self.size_bytes >= 1024 {
            format!("{:.1} KiB", (self.size_bytes as f64) / 1024.0)
        } else {
            format!("{} B", self.size_bytes)
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FileRejectReason {
    EmptyFileName,
    UnsupportedType {
        found_ext: String,
        allowed: Vec<String>,
    },
    ExceedsMaxSize {
        size_bytes: u64,
        max_bytes: u64,
    },
    DuplicateFileId(String),
    MaxFilesReached {
        max_files: usize,
    },
}

impl fmt::Display for FileRejectReason {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyFileName => write!(f, "File name cannot be empty."),
            Self::UnsupportedType { found_ext, allowed } => {
                write!(
                    f,
                    "Unsupported type `.{found_ext}` (allowed: {}).",
                    allowed.join(", ")
                )
            }
            Self::ExceedsMaxSize {
                size_bytes,
                max_bytes,
            } => write!(
                f,
                "Size {:.2} MiB exceeds {:.2} MiB limit.",
                (*size_bytes as f64) / (1024.0 * 1024.0),
                (*max_bytes as f64) / (1024.0 * 1024.0)
            ),
            Self::DuplicateFileId(id) => write!(f, "File `{id}` is already queued."),
            Self::MaxFilesReached { max_files } => {
                write!(f, "Maximum of {max_files} files reached.")
            }
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RejectedFileEntry {
    pub file: FileDescriptor,
    pub reason: FileRejectReason,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FileIntakePolicy {
    /// Lowercase extensions without leading dot (e.g. `["csv", "json", "parquet", "png"]`). Empty = allow all.
    pub allowed_extensions: Vec<String>,
    pub max_file_bytes: u64,
    pub max_files: usize,
}

impl Default for FileIntakePolicy {
    fn default() -> Self {
        Self {
            allowed_extensions: vec![
                "csv".to_owned(),
                "json".to_owned(),
                "parquet".to_owned(),
                "png".to_owned(),
            ],
            max_file_bytes: 10 * 1024 * 1024, // 10 MiB
            max_files: 6,
        }
    }
}

/// Shared intake intent emitted identically by drag-drop, keyboard button, and system file chooser.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FileIntakeIntent {
    pub source: FileIntakeSource,
    pub candidates: Vec<FileDescriptor>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FileBatchIntakeReport {
    pub accepted: Vec<FileDescriptor>,
    pub rejected: Vec<RejectedFileEntry>,
    pub ignored_nested_duplicate: bool,
}

/// Tracks single-consume ownership for nested drop zones during a single drop event.
#[derive(Clone, Debug, Default)]
pub struct DropEventClaimToken {
    claimed_by_zone_id: Option<String>,
}

impl DropEventClaimToken {
    pub fn new() -> Self {
        Self {
            claimed_by_zone_id: None,
        }
    }

    pub fn try_claim(&mut self, zone_id: &str) -> bool {
        if self.claimed_by_zone_id.is_some() {
            false
        } else {
            self.claimed_by_zone_id = Some(zone_id.to_owned());
            true
        }
    }

    pub fn claimed_by(&self) -> Option<&str> {
        self.claimed_by_zone_id.as_deref()
    }
}

/// Pure controller state for `K-056 KitFileDrop`.
#[derive(Clone, Debug)]
pub struct FileDropState {
    zone_id: String,
    policy: FileIntakePolicy,
    drag_enabled: bool,
    drag_hovering: bool,
    accepted_files: Vec<FileDescriptor>,
    last_rejections: Vec<RejectedFileEntry>,
    picker_cancel_count: usize,
}

impl Default for FileDropState {
    fn default() -> Self {
        Self::new("primary-dropzone")
    }
}

impl FileDropState {
    pub fn new(zone_id: impl Into<String>) -> Self {
        Self {
            zone_id: zone_id.into(),
            policy: FileIntakePolicy::default(),
            drag_enabled: true,
            drag_hovering: false,
            accepted_files: Vec::new(),
            last_rejections: Vec::new(),
            picker_cancel_count: 0,
        }
    }

    pub fn zone_id(&self) -> &str {
        &self.zone_id
    }

    pub fn set_zone_id(&mut self, id: impl Into<String>) {
        self.zone_id = id.into();
    }

    pub fn policy(&self) -> &FileIntakePolicy {
        &self.policy
    }

    pub fn set_policy(&mut self, policy: FileIntakePolicy) {
        self.policy = policy;
    }

    pub fn is_drag_enabled(&self) -> bool {
        self.drag_enabled
    }

    pub fn set_drag_enabled(&mut self, enabled: bool) {
        self.drag_enabled = enabled;
        if !enabled {
            self.drag_hovering = false;
        }
    }

    pub fn is_drag_hovering(&self) -> bool {
        self.drag_hovering
    }

    pub fn set_drag_hovering(&mut self, hovering: bool) {
        self.drag_hovering = self.drag_enabled && hovering;
    }

    pub fn accepted_files(&self) -> &[FileDescriptor] {
        &self.accepted_files
    }

    pub fn last_rejections(&self) -> &[RejectedFileEntry] {
        &self.last_rejections
    }

    pub fn picker_cancel_count(&self) -> usize {
        self.picker_cancel_count
    }

    fn validate_one(&self, candidate: &FileDescriptor) -> Result<(), FileRejectReason> {
        if candidate.name.trim().is_empty() {
            return Err(FileRejectReason::EmptyFileName);
        }
        if !self.policy.allowed_extensions.is_empty() {
            let ext = candidate.extension_lower().unwrap_or_default();
            if !self.policy.allowed_extensions.iter().any(|a| a == &ext) {
                return Err(FileRejectReason::UnsupportedType {
                    found_ext: if ext.is_empty() {
                        "none".to_owned()
                    } else {
                        ext
                    },
                    allowed: self.policy.allowed_extensions.clone(),
                });
            }
        }
        if candidate.size_bytes > self.policy.max_file_bytes {
            return Err(FileRejectReason::ExceedsMaxSize {
                size_bytes: candidate.size_bytes,
                max_bytes: self.policy.max_file_bytes,
            });
        }
        if self.accepted_files.iter().any(|f| f.id == candidate.id) {
            return Err(FileRejectReason::DuplicateFileId(candidate.id.clone()));
        }
        if self.accepted_files.len() >= self.policy.max_files {
            return Err(FileRejectReason::MaxFilesReached {
                max_files: self.policy.max_files,
            });
        }
        Ok(())
    }

    /// Processes a unified `FileIntakeIntent` regardless of whether it came from drag-drop,
    /// keyboard button activation, or system file picker!
    /// When `claim_token` is supplied (nested drop zones), only the innermost zone that claims
    /// the token processes the drop (`ignored_nested_duplicate = true` on outer ancestors!).
    pub fn process_intake(
        &mut self,
        intent: FileIntakeIntent,
        mut claim_token: Option<&mut DropEventClaimToken>,
    ) -> FileBatchIntakeReport {
        self.drag_hovering = false;
        if intent.source == FileIntakeSource::DragAndDrop && !self.drag_enabled {
            return FileBatchIntakeReport::default();
        }
        if let Some(tok) = claim_token.as_mut() {
            if !tok.try_claim(&self.zone_id) {
                return FileBatchIntakeReport {
                    accepted: Vec::new(),
                    rejected: Vec::new(),
                    ignored_nested_duplicate: true,
                };
            }
        }

        let mut report = FileBatchIntakeReport::default();
        self.last_rejections.clear();
        for file in intent.candidates {
            match self.validate_one(&file) {
                Ok(()) => {
                    self.accepted_files.push(file.clone());
                    report.accepted.push(file);
                }
                Err(reason) => {
                    let entry = RejectedFileEntry { file, reason };
                    self.last_rejections.push(entry.clone());
                    report.rejected.push(entry);
                }
            }
        }
        report
    }

    /// Cancelling the file chooser NEVER clears already-accepted files!
    pub fn cancel_file_picker(&mut self) {
        self.drag_hovering = false;
        self.picker_cancel_count += 1;
    }

    pub fn remove_accepted_by_id(&mut self, file_id: &str) -> Option<FileDescriptor> {
        let pos = self.accepted_files.iter().position(|f| f.id == file_id)?;
        Some(self.accepted_files.remove(pos))
    }

    pub fn clear_all_silent(&mut self) {
        self.drag_hovering = false;
        self.accepted_files.clear();
        self.last_rejections.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn skeleton_reserves_exact_geometry_suppresses_fast_flash_hides_individual_a11y_and_halts_on_reduced_motion(
    ) {
        let mut bar = SkeletonBarState::default();
        assert!(!bar.is_focusable());
        assert!(bar.hidden_from_a11y_tree());
        assert!(bar.should_animate());

        // Reduced motion, hidden, or completed (`!active`) immediately halts animation:
        bar.reduced_motion = true;
        assert!(!bar.should_animate());
        bar.reduced_motion = false;
        bar.visible = false;
        assert!(!bar.should_animate());
        bar.visible = true;
        bar.active = false;
        assert!(!bar.should_animate());

        // Anti-flash delay prevents fast 60ms requests from flashing skeleton, while slow 200ms requests show skeleton
        // with identical `(360.0, 116.0)` reserved box across ShowingSkeleton -> Loaded -> Empty -> Error!
        let mut reg = SkeletonRegionController::new((360.0, 116.0), 120);
        let ep_fast = reg.begin_request();
        assert!(reg.parent_a11y_busy());
        assert!(!reg.should_show_skeleton_bars());
        reg.advance_time_ms(60);
        assert!(!reg.should_show_skeleton_bars());
        assert!(reg.resolve_loaded(ep_fast));
        assert_eq!(
            reg.skeleton_flash_count(),
            0,
            "short 60ms load must not flash skeleton"
        );
        assert!(!reg.parent_a11y_busy());
        assert_eq!(reg.reserved_size_px(), (360.0, 116.0));

        let ep_slow = reg.begin_request();
        reg.advance_time_ms(140);
        assert_eq!(reg.phase(), AsyncContentPhase::ShowingSkeleton);
        assert!(reg.should_show_skeleton_bars());
        assert_eq!(reg.skeleton_flash_count(), 1);
        assert!(!reg.resolve_loaded(ep_fast), "stale epoch ignored");
        assert!(reg.resolve_empty(ep_slow));
        assert_eq!(reg.phase(), AsyncContentPhase::EmptyResult);
        assert!(!reg.should_show_skeleton_bars());
        assert_eq!(reg.reserved_size_px(), (360.0, 116.0));
    }

    #[test]
    fn file_drop_shares_intake_across_drag_and_button_consumes_nested_drop_once_and_preserves_accepted_on_cancel(
    ) {
        let sample_batch = vec![
            FileDescriptor::new(
                "f-ok",
                "events.parquet",
                "application/octet-stream",
                512 * 1024,
            ),
            FileDescriptor::new("f-big", "raw_dump.csv", "text/csv", 25 * 1024 * 1024),
            FileDescriptor::new("f-exe", "payload.exe", "application/x-msdownload", 4096),
        ];

        // 1. Identical batch through DragAndDrop vs KeyboardOrButtonPicker yields identical accepted & rejection reasons!
        let mut via_drag = FileDropState::new("zone-a");
        let rep_drag = via_drag.process_intake(
            FileIntakeIntent {
                source: FileIntakeSource::DragAndDrop,
                candidates: sample_batch.clone(),
            },
            None,
        );

        let mut via_btn = FileDropState::new("zone-b");
        via_btn.set_drag_enabled(false); // Even with drag-drop unavailable, button/keyboard works 100%!
        let rep_btn = via_btn.process_intake(
            FileIntakeIntent {
                source: FileIntakeSource::KeyboardOrButtonPicker,
                candidates: sample_batch.clone(),
            },
            None,
        );
        assert_eq!(rep_drag, rep_btn);
        assert_eq!(rep_btn.accepted.len(), 1);
        assert_eq!(rep_btn.accepted[0].id, "f-ok");
        assert_eq!(rep_btn.rejected.len(), 2);
        assert!(matches!(
            rep_btn.rejected[0].reason,
            FileRejectReason::ExceedsMaxSize { .. }
        ));
        assert!(matches!(
            rep_btn.rejected[1].reason,
            FileRejectReason::UnsupportedType { .. }
        ));

        // 2. Cancelling file chooser preserves already-accepted `events.parquet`!
        via_btn.cancel_file_picker();
        assert_eq!(via_btn.picker_cancel_count(), 1);
        assert_eq!(via_btn.accepted_files().len(), 1);
        assert_eq!(via_btn.accepted_files()[0].id, "f-ok");

        // 3. Nested drop zone: inner claims token, outer receives `ignored_nested_duplicate = true` and 0 duplicates!
        let mut inner = FileDropState::new("inner-dropzone");
        let mut outer = FileDropState::new("outer-dropzone");
        let mut token = DropEventClaimToken::new();
        let single_csv = vec![FileDescriptor::new("f-2", "metrics.csv", "text/csv", 2048)];

        let rep_inner = inner.process_intake(
            FileIntakeIntent {
                source: FileIntakeSource::DragAndDrop,
                candidates: single_csv.clone(),
            },
            Some(&mut token),
        );
        let rep_outer = outer.process_intake(
            FileIntakeIntent {
                source: FileIntakeSource::DragAndDrop,
                candidates: single_csv,
            },
            Some(&mut token),
        );
        assert_eq!(rep_inner.accepted.len(), 1);
        assert!(!rep_inner.ignored_nested_duplicate);
        assert!(rep_outer.accepted.is_empty());
        assert!(rep_outer.ignored_nested_duplicate);
        assert_eq!(outer.accepted_files().len(), 0);
    }
}
