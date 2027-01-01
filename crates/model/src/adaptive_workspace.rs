//! Pure, GUI-independent host state machine for `v0.5` Closeout Batch `D4` (`#adaptive-workspace`):
//! walks **one live record draft** bidirectionally across wide desktop (`1380px`), breakpoint edges
//! (`900px` vs `899px`, `1140px` vs `1139px`), tablet (`768px`), narrow phone (`390px`, `320px`),
//! and landscape / soft-keyboard occluded height (`667×375`), coordinating `Drawer`,
//! `NavigationStack`, `DatePicker`, `TimePicker`, `ColorPicker` (with non-destructive preview cancel),
//! `TagInput`, `Skeleton` (zero focus theft during slow loads), `FileDrop` (inspectable accept/reject),
//! undo history, and layered `Back` / `Escape` unwinding (`IME -> Popup -> Drawer -> PageStack`).

use crate::{
    CalendarDate, ColorSpaceTag, ColorValue, DrawerPresentationMode, FileBatchIntakeReport,
    FileDescriptor, FileDropState, FileIntakeIntent, FileIntakeSource, LocalTime, NavBackOutcome,
    NavRouteEntry, NavigationStackState, RejectedFileEntry, SkeletonRegionController, TagItem,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AdaptiveBreakpointTier {
    /// `width >= 1140`: three-column desktop + inline docked inspector (`0` scrim locks).
    WideThreeColumn,
    /// `900 <= width < 1140`: two-column desktop + inline docked inspector (`0` scrim locks).
    DesktopDocked,
    /// `680 <= width < 900`: tablet stack + modal drawer (`1` scrim lock when drawer open).
    TabletModal,
    /// `360 <= width < 680`: standard mobile phone stack + modal drawer.
    CompactMobile,
    /// `width < 360`: ultra-narrow `320px` mobile stack + modal drawer.
    UltraNarrow320,
}

impl AdaptiveBreakpointTier {
    pub fn from_width(width_px: f64, dock_breakpoint_px: f64) -> Self {
        let dock_bp = dock_breakpoint_px.max(320.0);
        if width_px >= 1140.0 && width_px >= dock_bp {
            Self::WideThreeColumn
        } else if width_px >= dock_bp {
            Self::DesktopDocked
        } else if width_px >= 680.0 {
            Self::TabletModal
        } else if width_px >= 360.0 {
            Self::CompactMobile
        } else {
            Self::UltraNarrow320
        }
    }

    pub const fn drawer_mode(self) -> DrawerPresentationMode {
        match self {
            Self::WideThreeColumn | Self::DesktopDocked => DrawerPresentationMode::Docked,
            Self::TabletModal | Self::CompactMobile | Self::UltraNarrow320 => {
                DrawerPresentationMode::Modal
            }
        }
    }
}

/// Priority chain for `Escape` / system Back (`HANDOFF.md` §09 D1/D4):
/// `IME Preedit -> Top Popup (Date/Time/Color) -> Modal Drawer -> NavigationStack -> PassThrough`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AdaptiveBackResolution {
    ConsumedByImePreedit,
    ClosedTopPopup(&'static str),
    ClosedModalDrawer,
    PoppedNavigationRoute,
    AtRootPassThrough,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AdaptiveRecordDraft {
    pub entity_id: String,
    pub title: String,
    pub note: String,
    pub note_selection: (usize, usize),
    pub release_date: CalendarDate,
    pub cutoff_time: LocalTime,
    pub committed_color: ColorValue,
    pub preview_color: ColorValue,
    pub color_preview_active: bool,
    pub tags: Vec<TagItem>,
    pub accepted_files: Vec<FileDescriptor>,
    pub rejected_files: Vec<RejectedFileEntry>,
    pub validation_error: Option<String>,
}

impl AdaptiveRecordDraft {
    pub fn sample_for(entity_id: &str) -> Self {
        let num: u32 = entity_id
            .trim_start_matches('R')
            .parse::<u32>()
            .unwrap_or(812);
        let base_color = ColorValue::new_rgba_permille(ColorSpaceTag::Srgb, 37, 99, 235, 1000);
        Self {
            entity_id: entity_id.to_owned(),
            title: if entity_id == "R812" {
                "R812 · APAC Settlement Stream".to_owned()
            } else {
                format!("{entity_id} · Regional Pipeline #{num}")
            },
            note: format!("Shard Draft {entity_id} · Bidirectional Draft"),
            note_selection: (0, 12),
            release_date: CalendarDate::try_new(2024, 2, 29).unwrap(),
            cutoff_time: LocalTime::END_OF_DAY,
            committed_color: base_color,
            preview_color: base_color,
            color_preview_active: false,
            tags: vec![
                TagItem::new("t-makepad", "Makepad"),
                TagItem::new("t-rust", "Rust"),
            ],
            accepted_files: Vec::new(),
            rejected_files: Vec::new(),
            validation_error: None,
        }
    }
}

/// Pure host coordinator for the `D4` Adaptive Workspace Block & standalone consumer.
#[derive(Clone, Debug)]
pub struct AdaptiveWorkspaceModel {
    viewport_size_px: (f64, f64),
    dock_breakpoint_px: f64,
    soft_keyboard_inset_px: f64,
    record_ids: Vec<String>,
    nav_stack: NavigationStackState,
    skeleton: SkeletonRegionController,
    file_drop: FileDropState,
    drawer_open: bool,
    ime_composing: bool,
    open_popup: Option<&'static str>,
    active_draft: AdaptiveRecordDraft,
    undo_stack: Vec<AdaptiveRecordDraft>,
    commit_count: usize,
    echo_count: usize,
    gesture_epoch: u64,
    first_error_scroll_y: f64,
}

impl Default for AdaptiveWorkspaceModel {
    fn default() -> Self {
        Self::new()
    }
}

impl AdaptiveWorkspaceModel {
    pub fn new() -> Self {
        let record_ids: Vec<String> = (1..=1000).map(|i| format!("R{i:03}")).collect();
        let mut nav_stack = NavigationStackState::new("records", "Records");
        nav_stack.set_registered_routes(
            [
                ("records".to_owned(), "Records".to_owned()),
                ("detail".to_owned(), "Detail".to_owned()),
                ("edit".to_owned(), "Edit".to_owned()),
            ],
            "records",
        );
        nav_stack.save_current_list_context(
            &record_ids,
            Some("R812"),
            811.0 * 34.0,
            34.0,
            Some("R812".to_owned()),
        );

        Self {
            viewport_size_px: (1380.0, 880.0),
            dock_breakpoint_px: 900.0,
            soft_keyboard_inset_px: 0.0,
            record_ids,
            nav_stack,
            skeleton: SkeletonRegionController::new((360.0, 96.0), 120),
            file_drop: FileDropState::new("d4-workspace-drop"),
            drawer_open: true,
            ime_composing: false,
            open_popup: None,
            active_draft: AdaptiveRecordDraft::sample_for("R812"),
            undo_stack: Vec::new(),
            commit_count: 1,
            echo_count: 0,
            gesture_epoch: 1,
            first_error_scroll_y: 0.0,
        }
    }

    pub const fn viewport_size_px(&self) -> (f64, f64) {
        self.viewport_size_px
    }

    pub fn tier(&self) -> AdaptiveBreakpointTier {
        AdaptiveBreakpointTier::from_width(self.viewport_size_px.0, self.dock_breakpoint_px)
    }

    pub fn drawer_mode(&self) -> DrawerPresentationMode {
        self.tier().drawer_mode()
    }

    pub const fn is_drawer_open(&self) -> bool {
        self.drawer_open
    }

    /// Modal drawer holds strictly `1` scrim lock; Docked holds `0`!
    pub fn expected_scrim_locks(&self) -> usize {
        usize::from(self.drawer_open && self.drawer_mode() == DrawerPresentationMode::Modal)
    }

    pub const fn open_popup(&self) -> Option<&'static str> {
        self.open_popup
    }

    pub fn set_open_popup(&mut self, popup: Option<&'static str>) {
        self.open_popup = popup;
    }

    pub fn set_ime_composing(&mut self, composing: bool) {
        self.ime_composing = composing;
    }

    pub const fn nav_stack(&self) -> &NavigationStackState {
        &self.nav_stack
    }

    pub fn nav_stack_mut(&mut self) -> &mut NavigationStackState {
        &mut self.nav_stack
    }

    pub const fn skeleton(&self) -> &SkeletonRegionController {
        &self.skeleton
    }

    pub const fn active_draft(&self) -> &AdaptiveRecordDraft {
        &self.active_draft
    }

    pub fn undo_depth(&self) -> usize {
        self.undo_stack.len()
    }

    pub const fn commit_count(&self) -> usize {
        self.commit_count
    }

    pub const fn echo_count(&self) -> usize {
        self.echo_count
    }

    pub const fn first_error_scroll_y(&self) -> f64 {
        self.first_error_scroll_y
    }

    /// Available unobstructed vertical height under landscape / mobile soft-keyboard occlusion.
    pub fn visible_content_height_px(&self) -> f64 {
        (self.viewport_size_px.1 - self.soft_keyboard_inset_px - 64.0).max(96.0)
    }

    /// Returns `true` when the first validation error (at `error_y_in_form = 24.0px`) lies
    /// strictly inside `[scroll_y, scroll_y + visible_content_height_px]`.
    pub fn is_first_error_visible(&self) -> bool {
        if self.active_draft.validation_error.is_none() {
            return true;
        }
        let err_y = 24.0;
        err_y >= self.first_error_scroll_y
            && (err_y + 28.0) <= (self.first_error_scroll_y + self.visible_content_height_px())
    }

    /// Resizes or rotates viewport (with optional soft-keyboard occlusion) WITHOUT resetting
    /// the live draft, selection, scroll anchor, or triggering duplicate commits / echoes!
    pub fn resize_viewport(&mut self, width_px: f64, height_px: f64, soft_kb_px: f64) {
        self.viewport_size_px = (width_px.max(240.0), height_px.max(240.0));
        self.soft_keyboard_inset_px = soft_kb_px.max(0.0);
        if self.active_draft.validation_error.is_some() {
            // Scroll form to top so first validation error remains visible even in landscape + soft KB!
            self.first_error_scroll_y = 0.0;
        }
    }

    pub fn select_record(&mut self, entity_id: &str) -> bool {
        let Some(idx) = self.record_ids.iter().position(|id| id == entity_id) else {
            return false;
        };
        if self.nav_stack.depth() == 1 {
            self.nav_stack.save_current_list_context(
                &self.record_ids,
                Some(entity_id),
                (idx as f64) * 34.0,
                34.0,
                Some(entity_id.to_owned()),
            );
        }
        if self.active_draft.entity_id == entity_id {
            return true;
        }
        self.undo_stack.clear();
        self.file_drop.clear_all_silent();
        self.active_draft = AdaptiveRecordDraft::sample_for(entity_id);
        true
    }

    pub fn restored_root_selected_id(&self) -> Option<&str> {
        self.nav_stack
            .entries()
            .first()
            .and_then(|e| e.snapshot.selected_id.as_deref())
    }

    pub fn restored_root_scroll_anchor_id(&self) -> Option<&str> {
        self.nav_stack
            .entries()
            .first()
            .and_then(|e| e.snapshot.scroll_anchor_id.as_deref())
    }

    pub fn open_inspector_for_active(&mut self) {
        let id = self.active_draft.entity_id.clone();
        if self.drawer_mode() == DrawerPresentationMode::Modal && self.nav_stack.depth() == 1 {
            self.nav_stack
                .push(NavRouteEntry::new("detail", format!("Detail · {id}")).with_param("id", &id));
            self.nav_stack
                .push(NavRouteEntry::new("edit", format!("Edit · {id}")).with_param("id", &id));
        }
        self.drawer_open = true;
    }

    fn snapshot_for_undo(&mut self) {
        self.undo_stack.push(self.active_draft.clone());
    }

    pub fn edit_note(&mut self, note: impl Into<String>, selection: (usize, usize)) {
        self.snapshot_for_undo();
        let next = note.into();
        if next.trim().is_empty() {
            self.active_draft.validation_error =
                Some("Record note is required before saving.".to_owned());
            self.first_error_scroll_y = 0.0;
        } else {
            self.active_draft.validation_error = None;
        }
        self.active_draft.note = next;
        self.active_draft.note_selection = selection;
    }

    pub fn edit_date(&mut self, date: CalendarDate) {
        self.snapshot_for_undo();
        self.active_draft.release_date = date;
    }

    pub fn edit_time(&mut self, time: LocalTime) {
        self.snapshot_for_undo();
        self.active_draft.cutoff_time = time;
    }

    pub fn add_tag(&mut self, item: TagItem) -> bool {
        if self.active_draft.tags.iter().any(|t| t.id == item.id) {
            return false;
        }
        self.snapshot_for_undo();
        self.active_draft.tags.push(item);
        true
    }

    pub fn begin_color_preview(&mut self, preview: ColorValue) {
        self.active_draft.preview_color = preview;
        self.active_draft.color_preview_active = true;
        self.open_popup = Some("color-picker");
    }

    pub fn cancel_color_preview(&mut self) {
        self.active_draft.preview_color = self.active_draft.committed_color;
        self.active_draft.color_preview_active = false;
        if self.open_popup == Some("color-picker") {
            self.open_popup = None;
        }
    }

    pub fn commit_color_preview(&mut self) {
        if self.active_draft.color_preview_active
            && self.active_draft.preview_color != self.active_draft.committed_color
        {
            self.snapshot_for_undo();
            self.active_draft.committed_color = self.active_draft.preview_color;
        }
        self.active_draft.color_preview_active = false;
        if self.open_popup == Some("color-picker") {
            self.open_popup = None;
        }
    }

    pub fn begin_slow_telemetry_load(&mut self) -> u64 {
        let ep = self.skeleton.begin_request();
        let _ = self.skeleton.advance_time_ms(150);
        ep
    }

    pub fn resolve_telemetry_load(&mut self, epoch: u64) -> bool {
        self.skeleton.resolve_loaded(epoch)
    }

    pub fn process_files(
        &mut self,
        source: FileIntakeSource,
        candidates: Vec<FileDescriptor>,
    ) -> FileBatchIntakeReport {
        let rep = self
            .file_drop
            .process_intake(FileIntakeIntent { source, candidates }, None);
        self.active_draft.accepted_files = self.file_drop.accepted_files().to_vec();
        self.active_draft.rejected_files = self.file_drop.last_rejections().to_vec();
        rep
    }

    pub fn undo_last_draft_edit(&mut self) -> bool {
        let Some(prev) = self.undo_stack.pop() else {
            return false;
        };
        self.active_draft = prev;
        true
    }

    pub fn commit_draft(&mut self) -> Result<usize, String> {
        if let Some(ref err) = self.active_draft.validation_error {
            self.first_error_scroll_y = 0.0;
            return Err(err.clone());
        }
        self.commit_count += 1;
        Ok(self.commit_count)
    }

    /// Strict layered Back / `Escape` unwinding (`IME -> Popup -> Modal Drawer -> NavigationStack`).
    pub fn handle_system_back(&mut self) -> AdaptiveBackResolution {
        if self.ime_composing {
            self.ime_composing = false;
            return AdaptiveBackResolution::ConsumedByImePreedit;
        }
        if let Some(pop) = self.open_popup.take() {
            if pop == "color-picker" {
                self.cancel_color_preview();
            }
            return AdaptiveBackResolution::ClosedTopPopup(pop);
        }
        if self.drawer_open && self.drawer_mode() == DrawerPresentationMode::Modal {
            self.drawer_open = false;
            return AdaptiveBackResolution::ClosedModalDrawer;
        }
        self.gesture_epoch += 1;
        match self.nav_stack.pop_guarded(self.gesture_epoch, None) {
            NavBackOutcome::Popped { .. } => AdaptiveBackResolution::PoppedNavigationRoute,
            NavBackOutcome::AtRootPassThrough | NavBackOutcome::SuppressedDuplicatePop => {
                AdaptiveBackResolution::AtRootPassThrough
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::AsyncContentPhase;

    #[test]
    fn d4_bidirectional_draft_survives_all_breakpoints_landscape_soft_kb_color_cancel_skeleton_and_layered_back(
    ) {
        let mut ws = AdaptiveWorkspaceModel::new();
        assert_eq!(ws.tier(), AdaptiveBreakpointTier::WideThreeColumn);
        assert_eq!(ws.drawer_mode(), DrawerPresentationMode::Docked);
        assert_eq!(ws.expected_scrim_locks(), 0);
        assert_eq!(ws.active_draft().entity_id, "R812");

        // 1. Traverse both sides of breakpoints (1140/1139, 900/899), tablet (768), 390, 320:
        ws.resize_viewport(1140.0, 860.0, 0.0);
        assert_eq!(ws.tier(), AdaptiveBreakpointTier::WideThreeColumn);
        ws.resize_viewport(1139.0, 860.0, 0.0);
        assert_eq!(ws.tier(), AdaptiveBreakpointTier::DesktopDocked);
        ws.resize_viewport(900.0, 860.0, 0.0);
        assert_eq!(ws.drawer_mode(), DrawerPresentationMode::Docked);
        assert_eq!(ws.expected_scrim_locks(), 0);

        ws.resize_viewport(899.0, 860.0, 0.0);
        assert_eq!(ws.drawer_mode(), DrawerPresentationMode::Modal);
        assert_eq!(ws.expected_scrim_locks(), 1);
        ws.resize_viewport(768.0, 1024.0, 0.0);
        assert_eq!(ws.tier(), AdaptiveBreakpointTier::TabletModal);
        ws.resize_viewport(390.0, 844.0, 0.0);
        assert_eq!(ws.tier(), AdaptiveBreakpointTier::CompactMobile);
        ws.open_inspector_for_active();
        assert_eq!(ws.nav_stack().depth(), 3);

        ws.resize_viewport(320.0, 568.0, 0.0);
        assert_eq!(ws.tier(), AdaptiveBreakpointTier::UltraNarrow320);

        // 2. Landscape + soft keyboard occlusion (667x375 with 190px soft keyboard):
        //    empty note triggers validation error and keeps first error visible!
        ws.resize_viewport(667.0, 375.0, 190.0);
        ws.edit_note("", (0, 0));
        assert!(ws.commit_draft().is_err());
        assert!(ws.is_first_error_visible());
        ws.edit_note("Shard Draft R812 · Updated Mobile+KB", (4, 15));
        assert!(ws.active_draft().validation_error.is_none());

        // 3. Edit Date, Time, Tag, and preview + cancel Color on narrow screen:
        let new_date = CalendarDate::try_new(2024, 3, 15).unwrap();
        let new_time = LocalTime::try_from_hm(9, 30).unwrap();
        ws.edit_date(new_date);
        ws.edit_time(new_time);
        assert!(ws.add_tag(TagItem::new("t-v05", "v0.5-ready")));

        let orig_color = ws.active_draft().committed_color;
        ws.begin_color_preview(ColorValue::new_rgba_permille(
            ColorSpaceTag::Srgb,
            225,
            29,
            72,
            0,
        ));
        assert!(ws.active_draft().color_preview_active);

        // 4. Slow Skeleton load during active selection/undo + FileDrop partial accept/reject:
        let sk_ep = ws.begin_slow_telemetry_load();
        assert_eq!(ws.skeleton().phase(), AsyncContentPhase::ShowingSkeleton);
        assert!(ws.add_tag(TagItem::new("t-temp", "temp-undo")));
        assert!(ws.undo_last_draft_edit());
        assert!(!ws.active_draft().tags.iter().any(|t| t.id == "t-temp"));

        let rep = ws.process_files(
            FileIntakeSource::KeyboardOrButtonPicker,
            vec![
                FileDescriptor::new("f-r812", "r812_metrics.csv", "text/csv", 64_000),
                FileDescriptor::new(
                    "f-huge",
                    "overflow.parquet",
                    "application/octet-stream",
                    28 * 1024 * 1024,
                ),
                FileDescriptor::new("f-bad", "autorun.exe", "application/x-msdownload", 2_048),
            ],
        );
        assert_eq!(rep.accepted.len(), 1);
        assert_eq!(rep.rejected.len(), 2);
        assert!(ws.resolve_telemetry_load(sk_ep));

        // 5. Layered system Back unwinds IME -> Color popup (cancelling preview!) -> Modal Drawer -> Edit -> Detail -> Root:
        ws.set_ime_composing(true);
        assert_eq!(
            ws.handle_system_back(),
            AdaptiveBackResolution::ConsumedByImePreedit
        );
        assert_eq!(
            ws.handle_system_back(),
            AdaptiveBackResolution::ClosedTopPopup("color-picker")
        );
        assert_eq!(ws.active_draft().committed_color, orig_color);
        assert_eq!(ws.active_draft().preview_color, orig_color);
        assert_eq!(
            ws.handle_system_back(),
            AdaptiveBackResolution::ClosedModalDrawer
        );
        assert_eq!(
            ws.handle_system_back(),
            AdaptiveBackResolution::PoppedNavigationRoute
        );
        assert_eq!(
            ws.handle_system_back(),
            AdaptiveBackResolution::PoppedNavigationRoute
        );
        assert_eq!(
            ws.handle_system_back(),
            AdaptiveBackResolution::AtRootPassThrough
        );
        assert_eq!(ws.restored_root_selected_id(), Some("R812"));
        assert_eq!(ws.restored_root_scroll_anchor_id(), Some("R812"));

        // 6. Widen back to 1380px desktop and re-dock inspector: entity ID, draft, scroll anchor,
        //    selection range, cancelled color, files, 0 scrim locks, and 0 echoes all preserved!
        ws.drawer_open = true;
        ws.resize_viewport(1380.0, 880.0, 0.0);
        assert_eq!(ws.drawer_mode(), DrawerPresentationMode::Docked);
        assert_eq!(ws.expected_scrim_locks(), 0);
        assert_eq!(ws.active_draft().entity_id, "R812");
        assert_eq!(ws.active_draft().release_date, new_date);
        assert_eq!(ws.active_draft().cutoff_time, new_time);
        assert_eq!(ws.active_draft().committed_color, orig_color);
        assert_eq!(ws.active_draft().note_selection, (4, 15));
        assert_eq!(ws.active_draft().tags.len(), 3);
        assert_eq!(ws.active_draft().accepted_files.len(), 1);
        assert_eq!(ws.active_draft().rejected_files.len(), 2);
        assert_eq!(ws.commit_count(), 1);
        assert_eq!(ws.echo_count(), 0);
        assert_eq!(ws.commit_draft(), Ok(2));
    }
}
