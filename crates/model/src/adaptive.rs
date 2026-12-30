//! Pure platform-independent state machines and geometry rules for `v0.5` Batch `D1`
//! (`adaptive` feature: `K-049 KitDrawer` & `K-050 KitNavigationStack`).
//!
//! Zero GUI, I/O, or clock dependencies (`#![forbid(unsafe_code)]`).

use std::collections::BTreeMap;

// =============================================================================
// K-049 Drawer Pure Metrics, Adaptive Modal <-> Docked State & Swipe Guard
// =============================================================================

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DrawerMetrics {
    pub default_side_width_px: f64,
    pub default_bottom_height_px: f64,
    pub min_panel_size_px: f64,
    pub dock_breakpoint_px: f64,
    pub viewport_margin_px: f64,
    pub swipe_close_threshold_px: f64,
    pub padding_px: f64,
    pub radius_px: f64,
}

impl DrawerMetrics {
    pub const DEFAULT: Self = Self {
        default_side_width_px: 360.0,
        default_bottom_height_px: 320.0,
        min_panel_size_px: 220.0,
        dock_breakpoint_px: 900.0,
        viewport_margin_px: 24.0,
        swipe_close_threshold_px: 72.0,
        padding_px: 18.0,
        radius_px: 14.0,
    };
}

/// Edge from which `KitDrawer` slides or docks.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DrawerSide {
    Left,
    #[default]
    Right,
    Bottom,
}

/// Safe-area insets (notches, home indicator, status bars) applied inside `KitDrawer`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SafeAreaInsets {
    pub top: f64,
    pub right: f64,
    pub bottom: f64,
    pub left: f64,
}

impl SafeAreaInsets {
    pub const ZERO: Self = Self {
        top: 0.0,
        right: 0.0,
        bottom: 0.0,
        left: 0.0,
    };

    pub const fn new(top: f64, right: f64, bottom: f64, left: f64) -> Self {
        Self {
            top,
            right,
            bottom,
            left,
        }
    }

    pub fn sanitized(self) -> Self {
        Self {
            top: if self.top.is_finite() {
                self.top.max(0.0)
            } else {
                0.0
            },
            right: if self.right.is_finite() {
                self.right.max(0.0)
            } else {
                0.0
            },
            bottom: if self.bottom.is_finite() {
                self.bottom.max(0.0)
            } else {
                0.0
            },
            left: if self.left.is_finite() {
                self.left.max(0.0)
            } else {
                0.0
            },
        }
    }
}

/// Active layout presentation of `KitDrawer`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DrawerPresentationMode {
    /// Narrow viewport (or `adaptive_dock == false`): overlay modal sheet with scrim lock & focus trap.
    #[default]
    Modal,
    /// Wide viewport (`viewport_width >= dock_breakpoint_px` with `adaptive_dock == true`):
    /// inline docked side/bottom panel with **0** scrim locks and **100%** live content retention.
    Docked,
}

/// Reason `KitDrawer` closed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DrawerCloseReason {
    CloseButton,
    EscapeOrBack,
    Scrim,
    Swipe,
    Programmatic,
}

/// Transition actions required when viewport width or open state changes across the adaptive breakpoint.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DrawerModeTransition {
    pub previous_mode: DrawerPresentationMode,
    pub next_mode: DrawerPresentationMode,
    pub mode_changed: bool,
    /// True when an active swipe gesture depending on old geometry was cancelled before switching layout.
    pub cancelled_active_swipe: bool,
    /// True when the widget must hold strictly ONE modal scrim `sweep_lock` after this transition.
    pub should_hold_scrim_lock: bool,
    /// True when an existing modal scrim `sweep_lock` must be released immediately.
    pub must_release_scrim_lock: bool,
}

/// Result of evaluating a pointer/touch drag delta for `KitDrawer` swipe-to-close.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum DrawerSwipeUpdate {
    /// Swipe ignored because drawer is closed, non-dismissable, or currently in wide `Docked` mode.
    Inactive,
    /// Swipe blocked because inner scrollable body has not reached its dismiss edge (`scroll > 0`),
    /// or cross-axis scroll dominates.
    BlockedByInnerScroll,
    /// Live preview translation (`>= 0.0` logical pixels toward the dismiss edge).
    PreviewOffset(f64),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum DrawerSwipeEnd {
    NoOp,
    SnapBack,
    Dismiss,
}

/// Pure controller state for `K-049 KitDrawer` preserving live draft metadata, scroll offset,
/// selection range, and single-scrim-lock accounting across `Modal <-> Docked` breakpoint transitions.
#[derive(Clone, Debug)]
pub struct DrawerState {
    is_open: bool,
    side: DrawerSide,
    dismissable: bool,
    adaptive_dock: bool,
    dock_breakpoint_px: f64,
    viewport_width_px: f64,
    mode: DrawerPresentationMode,
    scrim_locked: bool,

    swipe_active: bool,
    swipe_from_handle: bool,
    swipe_offset_px: f64,
    swipe_threshold_px: f64,

    saved_scroll_y: f64,
    saved_selection: Option<(usize, usize)>,
}

impl Default for DrawerState {
    fn default() -> Self {
        Self::new()
    }
}

impl DrawerState {
    pub fn new() -> Self {
        Self {
            is_open: false,
            side: DrawerSide::Right,
            dismissable: true,
            adaptive_dock: true,
            dock_breakpoint_px: DrawerMetrics::DEFAULT.dock_breakpoint_px,
            viewport_width_px: 640.0,
            mode: DrawerPresentationMode::Modal,
            scrim_locked: false,
            swipe_active: false,
            swipe_from_handle: false,
            swipe_offset_px: 0.0,
            swipe_threshold_px: DrawerMetrics::DEFAULT.swipe_close_threshold_px,
            saved_scroll_y: 0.0,
            saved_selection: None,
        }
    }

    pub fn is_open(&self) -> bool {
        self.is_open
    }

    pub fn side(&self) -> DrawerSide {
        self.side
    }

    pub fn set_side(&mut self, side: DrawerSide) {
        if self.side != side {
            self.cancel_swipe();
            self.side = side;
        }
    }

    pub fn dismissable(&self) -> bool {
        self.dismissable
    }

    pub fn set_dismissable(&mut self, dismissable: bool) {
        self.dismissable = dismissable;
        if !dismissable {
            self.cancel_swipe();
        }
    }

    pub fn adaptive_dock(&self) -> bool {
        self.adaptive_dock
    }

    pub fn dock_breakpoint_px(&self) -> f64 {
        self.dock_breakpoint_px
    }

    pub fn viewport_width_px(&self) -> f64 {
        self.viewport_width_px
    }

    pub fn mode(&self) -> DrawerPresentationMode {
        self.mode
    }

    /// True iff the modal scrim lock is logically held (strictly `0` in `Docked` or closed states,
    /// and strictly `1` when open in `Modal` mode).
    pub fn scrim_locked(&self) -> bool {
        self.scrim_locked
    }

    pub fn scrim_lock_count(&self) -> usize {
        usize::from(self.scrim_locked)
    }

    pub fn swipe_active(&self) -> bool {
        self.swipe_active
    }

    pub fn swipe_offset_px(&self) -> f64 {
        self.swipe_offset_px
    }

    pub fn saved_scroll_y(&self) -> f64 {
        self.saved_scroll_y
    }

    pub fn record_scroll_y(&mut self, scroll_y: f64) {
        if scroll_y.is_finite() {
            self.saved_scroll_y = scroll_y.max(0.0);
        }
    }

    pub fn saved_selection(&self) -> Option<(usize, usize)> {
        self.saved_selection
    }

    pub fn record_selection(&mut self, selection: Option<(usize, usize)>) {
        self.saved_selection = selection;
    }

    fn resolve_target_mode(&self) -> DrawerPresentationMode {
        if self.adaptive_dock
            && self.viewport_width_px.is_finite()
            && self.viewport_width_px >= self.dock_breakpoint_px
        {
            DrawerPresentationMode::Docked
        } else {
            DrawerPresentationMode::Modal
        }
    }

    pub fn configure_adaptive(
        &mut self,
        adaptive_dock: bool,
        dock_breakpoint_px: f64,
    ) -> DrawerModeTransition {
        self.adaptive_dock = adaptive_dock;
        if dock_breakpoint_px.is_finite() && dock_breakpoint_px >= 240.0 {
            self.dock_breakpoint_px = dock_breakpoint_px;
        }
        self.reconcile_mode()
    }

    /// Updates viewport width and atomically reconciles `Modal <-> Docked` mode:
    /// 1. Cancels any geometry-dependent swipe drag first.
    /// 2. Preserves `is_open`, `saved_scroll_y`, and `saved_selection`.
    /// 3. Guarantees `scrim_lock_count()` is `1` in open `Modal` and `0` in `Docked` / closed.
    pub fn update_viewport_width(&mut self, viewport_width_px: f64) -> DrawerModeTransition {
        if viewport_width_px.is_finite() && viewport_width_px > 0.0 {
            self.viewport_width_px = viewport_width_px;
        }
        self.reconcile_mode()
    }

    pub fn open(&mut self) -> DrawerModeTransition {
        let was_open = self.is_open;
        self.is_open = true;
        if !was_open {
            self.saved_scroll_y = 0.0;
            self.cancel_swipe();
        }
        self.reconcile_mode()
    }

    pub fn close(&mut self) -> DrawerModeTransition {
        let prev_mode = self.mode;
        let cancelled_active_swipe = self.cancel_swipe();
        let was_locked = self.scrim_locked;
        self.is_open = false;
        self.scrim_locked = false;
        DrawerModeTransition {
            previous_mode: prev_mode,
            next_mode: prev_mode,
            mode_changed: false,
            cancelled_active_swipe,
            should_hold_scrim_lock: false,
            must_release_scrim_lock: was_locked,
        }
    }

    fn reconcile_mode(&mut self) -> DrawerModeTransition {
        let prev_mode = self.mode;
        let next_mode = self.resolve_target_mode();
        let mode_changed = prev_mode != next_mode;
        let cancelled_active_swipe = if mode_changed {
            self.cancel_swipe()
        } else {
            false
        };
        self.mode = next_mode;

        let want_lock = self.is_open && next_mode == DrawerPresentationMode::Modal;
        let must_release = self.scrim_locked && !want_lock;
        self.scrim_locked = want_lock;

        DrawerModeTransition {
            previous_mode: prev_mode,
            next_mode,
            mode_changed,
            cancelled_active_swipe,
            should_hold_scrim_lock: want_lock,
            must_release_scrim_lock: must_release,
        }
    }

    /// Evaluates `Escape` / system Back:
    /// - Yields to IME composition, open popup menus (`KitHost`), and active swipe gestures first.
    /// - In `Docked` wide-screen mode, returns `false` unless `close_docked_on_back` is explicitly set
    ///   (docked panels do not trap background navigation!).
    pub fn should_consume_back_or_escape(
        &self,
        ime_or_child_composing: bool,
        popup_menu_open: bool,
        is_topmost_modal: bool,
        close_docked_on_back: bool,
    ) -> bool {
        if !self.is_open || ime_or_child_composing || popup_menu_open {
            return false;
        }
        match self.mode {
            DrawerPresentationMode::Modal => is_topmost_modal,
            DrawerPresentationMode::Docked => close_docked_on_back && self.dismissable,
        }
    }

    /// Begins a potential swipe-to-close gesture.
    /// If `started_on_handle` is false and `inner_scroll_offset > 0.5` along the dismiss axis,
    /// refuses swipe-close so inner scrolling never accidentally dismisses the drawer!
    pub fn begin_swipe(
        &mut self,
        started_on_handle: bool,
        inner_scroll_x: f64,
        inner_scroll_y: f64,
    ) -> bool {
        self.swipe_offset_px = 0.0;
        if !self.is_open || !self.dismissable || self.mode != DrawerPresentationMode::Modal {
            self.swipe_active = false;
            return false;
        }
        if !started_on_handle {
            let blocked = match self.side {
                DrawerSide::Bottom => inner_scroll_y > 0.5,
                DrawerSide::Right | DrawerSide::Left => inner_scroll_x > 0.5,
            };
            if blocked {
                self.swipe_active = false;
                return false;
            }
        }
        self.swipe_active = true;
        self.swipe_from_handle = started_on_handle;
        true
    }

    /// Updates swipe drag with `(dx, dy)` relative to press origin and current inner scroll offsets.
    pub fn update_swipe(
        &mut self,
        dx: f64,
        dy: f64,
        inner_scroll_x: f64,
        inner_scroll_y: f64,
    ) -> DrawerSwipeUpdate {
        if !self.is_open || !self.dismissable || self.mode != DrawerPresentationMode::Modal {
            self.cancel_swipe();
            return DrawerSwipeUpdate::Inactive;
        }
        if !self.swipe_active {
            return DrawerSwipeUpdate::BlockedByInnerScroll;
        }
        if !self.swipe_from_handle {
            match self.side {
                DrawerSide::Bottom => {
                    if inner_scroll_y > 0.5 || dx.abs() > dy.abs() * 1.25 {
                        self.cancel_swipe();
                        return DrawerSwipeUpdate::BlockedByInnerScroll;
                    }
                }
                DrawerSide::Right | DrawerSide::Left => {
                    if inner_scroll_x > 0.5 || dy.abs() > dx.abs() * 1.15 {
                        self.cancel_swipe();
                        return DrawerSwipeUpdate::BlockedByInnerScroll;
                    }
                }
            }
        }
        let toward_dismiss = match self.side {
            DrawerSide::Right => dx.max(0.0),
            DrawerSide::Left => (-dx).max(0.0),
            DrawerSide::Bottom => dy.max(0.0),
        };
        self.swipe_offset_px = if toward_dismiss.is_finite() {
            toward_dismiss
        } else {
            0.0
        };
        DrawerSwipeUpdate::PreviewOffset(self.swipe_offset_px)
    }

    pub fn end_swipe(&mut self, cancelled: bool) -> DrawerSwipeEnd {
        if !self.swipe_active {
            self.swipe_offset_px = 0.0;
            return DrawerSwipeEnd::NoOp;
        }
        let offset = self.swipe_offset_px;
        self.swipe_active = false;
        self.swipe_from_handle = false;
        self.swipe_offset_px = 0.0;
        if cancelled {
            return DrawerSwipeEnd::SnapBack;
        }
        if self.dismissable
            && self.mode == DrawerPresentationMode::Modal
            && offset >= self.swipe_threshold_px
        {
            let _ = self.close();
            DrawerSwipeEnd::Dismiss
        } else if offset > 0.0 {
            DrawerSwipeEnd::SnapBack
        } else {
            DrawerSwipeEnd::NoOp
        }
    }

    pub fn cancel_swipe(&mut self) -> bool {
        let had = self.swipe_active || self.swipe_offset_px > 0.0;
        self.swipe_active = false;
        self.swipe_from_handle = false;
        self.swipe_offset_px = 0.0;
        had
    }
}

// =============================================================================
// K-050 NavigationStack Pure Route Stack, Identity Scroll/Selection Restore & Deep-Link Recovery
// =============================================================================

/// Saved reading, selection, and focus snapshot for a route entry in `KitNavigationStack`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct NavPageSnapshot {
    pub selected_id: Option<String>,
    /// Adjacent `(prev_id, next_id)` recorded when `selected_id` was active so deleting the
    /// selected record in a child route falls back deterministically to a surviving neighbor!
    pub selected_neighbors: (Option<String>, Option<String>),
    pub scroll_anchor_id: Option<String>,
    pub scroll_anchor_offset_px: f64,
    pub scroll_y_px: f64,
    pub focus_candidate_id: Option<String>,
}

/// One pushed route entry on `NavigationStackState`.
#[derive(Clone, Debug, PartialEq)]
pub struct NavRouteEntry {
    pub instance_seq: u64,
    pub route_key: String,
    pub title: String,
    pub params: BTreeMap<String, String>,
    pub snapshot: NavPageSnapshot,
}

impl NavRouteEntry {
    pub fn new(route_key: impl Into<String>, title: impl Into<String>) -> Self {
        Self {
            instance_seq: 0,
            route_key: route_key.into(),
            title: title.into(),
            params: BTreeMap::new(),
            snapshot: NavPageSnapshot::default(),
        }
    }

    pub fn with_param(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.params.insert(key.into(), value.into());
        self
    }
}

/// Restored selection, scroll offset, and focus candidate resolved by identity against current data.
#[derive(Clone, Debug, PartialEq)]
pub struct RestoredRouteView {
    pub instance_seq: u64,
    pub route_key: String,
    pub title: String,
    pub params: BTreeMap<String, String>,
    pub selected_id: Option<String>,
    /// True when the original `selected_id` had been deleted and a surviving neighbor was chosen.
    pub used_deleted_neighbor_fallback: bool,
    pub scroll_y_px: f64,
    pub focus_candidate_id: Option<String>,
}

/// Result of handling a Back / Escape request on `NavigationStackState`.
#[derive(Clone, Debug, PartialEq)]
pub enum NavBackOutcome {
    /// Stack is at its root entry (`depth <= 1`): do NOT consume the exit gesture so outer
    /// containers or OS back handlers receive it cleanly!
    AtRootPassThrough,
    /// Duplicate back request for an already-popped `instance_seq` / same frame token: ignored!
    SuppressedDuplicatePop,
    /// Popped the top entry and restored the new top entry.
    Popped {
        popped: Box<NavRouteEntry>,
        active: Box<NavRouteEntry>,
    },
}

/// Report produced when opening a deep link that may omit ancestor pages or contain unknown routes.
#[derive(Clone, Debug, PartialEq)]
pub struct DeepLinkRecoveryReport {
    pub recovered_missing_ancestors: Vec<String>,
    pub dropped_unknown_routes: Vec<String>,
    pub fell_back_to_root: bool,
    pub active_route_key: String,
}

/// Pure route stack controller for `K-050 KitNavigationStack`.
#[derive(Clone, Debug)]
pub struct NavigationStackState {
    registered_routes: Vec<(String, String)>,
    root_route_key: String,
    stack: Vec<NavRouteEntry>,
    next_instance_seq: u64,
    last_popped_guard: Option<(u64, u64)>,
}

impl Default for NavigationStackState {
    fn default() -> Self {
        Self::new("list", "Records")
    }
}

impl NavigationStackState {
    pub fn new(root_route_key: impl Into<String>, root_title: impl Into<String>) -> Self {
        let rk = root_route_key.into();
        let rt = root_title.into();
        let mut root_entry = NavRouteEntry::new(rk.clone(), rt.clone());
        root_entry.instance_seq = 1;
        Self {
            registered_routes: vec![(rk.clone(), rt)],
            root_route_key: rk,
            stack: vec![root_entry],
            next_instance_seq: 2,
            last_popped_guard: None,
        }
    }

    /// Registers supported `(route_key, default_title)` pairs for deep-link validation & recovery.
    pub fn set_registered_routes(
        &mut self,
        routes: impl IntoIterator<Item = (String, String)>,
        root_route_key: impl Into<String>,
    ) {
        let mut list: Vec<(String, String)> = routes.into_iter().collect();
        let root_k = root_route_key.into();
        if !list.iter().any(|(k, _)| k == &root_k) {
            list.insert(0, (root_k.clone(), root_k.clone()));
        }
        let prev_root = self.root_route_key.clone();
        self.registered_routes = list;
        self.root_route_key = root_k.clone();
        let root_title = self.default_title_for(&root_k);
        if self.stack.is_empty() {
            let mut root = NavRouteEntry::new(root_k, root_title);
            root.instance_seq = self.alloc_seq();
            self.stack.push(root);
        } else if self.stack[0].route_key == prev_root {
            self.stack[0].route_key = root_k;
            self.stack[0].title = root_title;
        }
    }

    fn alloc_seq(&mut self) -> u64 {
        let s = self.next_instance_seq;
        self.next_instance_seq += 1;
        s
    }

    fn is_known_route(&self, route_key: &str) -> bool {
        self.registered_routes.iter().any(|(k, _)| k == route_key)
    }

    fn default_title_for(&self, route_key: &str) -> String {
        self.registered_routes
            .iter()
            .find(|(k, _)| k == route_key)
            .map_or_else(|| route_key.to_owned(), |(_, t)| t.clone())
    }

    pub fn depth(&self) -> usize {
        self.stack.len()
    }

    pub fn can_pop(&self) -> bool {
        self.stack.len() > 1
    }

    pub fn entries(&self) -> &[NavRouteEntry] {
        &self.stack
    }

    pub fn current(&self) -> &NavRouteEntry {
        self.stack
            .last()
            .expect("NavigationStackState always keeps at least 1 root route")
    }

    pub fn current_mut(&mut self) -> &mut NavRouteEntry {
        self.stack
            .last_mut()
            .expect("NavigationStackState always keeps at least 1 root route")
    }

    /// Saves selection, neighbor context, scroll anchor, and focus candidate on the current top page
    /// (typically called automatically right before `push` or as the user scrolls/selects).
    pub fn save_current_list_context(
        &mut self,
        ordered_item_ids: &[String],
        selected_id: Option<&str>,
        scroll_y_px: f64,
        row_height_px: f64,
        focus_candidate_id: Option<String>,
    ) {
        let rh = if row_height_px.is_finite() && row_height_px > 1.0 {
            row_height_px
        } else {
            34.0
        };
        let sy = if scroll_y_px.is_finite() {
            scroll_y_px.max(0.0)
        } else {
            0.0
        };
        let neighbors = selected_id
            .and_then(|sid| ordered_item_ids.iter().position(|x| x == sid))
            .map_or((None, None), |idx| {
                let prev = idx
                    .checked_sub(1)
                    .and_then(|p| ordered_item_ids.get(p).cloned());
                let next = ordered_item_ids.get(idx + 1).cloned();
                (prev, next)
            });

        let anchor_idx = ((sy / rh).floor() as usize).min(ordered_item_ids.len().saturating_sub(1));
        let (anchor_id, anchor_off) = if let Some(aid) = ordered_item_ids.get(anchor_idx) {
            (Some(aid.clone()), sy - (anchor_idx as f64) * rh)
        } else {
            (None, 0.0)
        };

        let snap = &mut self.current_mut().snapshot;
        snap.selected_id = selected_id.map(str::to_owned);
        snap.selected_neighbors = neighbors;
        snap.scroll_anchor_id = anchor_id;
        snap.scroll_anchor_offset_px = anchor_off;
        snap.scroll_y_px = sy;
        snap.focus_candidate_id = focus_candidate_id;
    }

    /// Pushes a new route onto the stack. Returns `None` if `entry.route_key` is unregistered.
    pub fn push(&mut self, mut entry: NavRouteEntry) -> Option<u64> {
        if !self.is_known_route(&entry.route_key) {
            return None;
        }
        if entry.title.is_empty() {
            entry.title = self.default_title_for(&entry.route_key);
        }
        let seq = self.alloc_seq();
        entry.instance_seq = seq;
        self.stack.push(entry);
        Some(seq)
    }

    /// Pops one route level with anti-double-pop protection:
    /// - `gesture_epoch` (e.g. frame/redraw ID or key-event counter) + `expected_top_seq` ensure
    ///   rapid double-taps or same-frame duplicate back events never pop two levels at once!
    /// - At root (`depth == 1`), returns `NavBackOutcome::AtRootPassThrough` without consuming exit.
    pub fn pop_guarded(
        &mut self,
        gesture_epoch: u64,
        expected_top_seq: Option<u64>,
    ) -> NavBackOutcome {
        let top_seq = self.current().instance_seq;
        if let Some(exp) = expected_top_seq {
            if exp != top_seq {
                return NavBackOutcome::SuppressedDuplicatePop;
            }
        }
        if let Some((last_epoch, _)) = self.last_popped_guard {
            if gesture_epoch != 0 && last_epoch == gesture_epoch {
                return NavBackOutcome::SuppressedDuplicatePop;
            }
        }
        if self.stack.len() <= 1 {
            return NavBackOutcome::AtRootPassThrough;
        }
        let popped = Box::new(self.stack.pop().expect("len > 1"));
        self.last_popped_guard = Some((gesture_epoch, popped.instance_seq));
        let active = Box::new(self.current().clone());
        NavBackOutcome::Popped { popped, active }
    }

    /// Resolves the active route's restored selection, scroll position, and focus candidate by
    /// stable item identity (`R812`) against `current_item_ids`, falling back to the nearest
    /// surviving neighbor (`next` then `prev`, or clamped index) if `R812` was deleted!
    pub fn resolve_active_view(
        &mut self,
        current_item_ids: &[String],
        row_height_px: f64,
        viewport_height_px: f64,
    ) -> RestoredRouteView {
        let rh = if row_height_px.is_finite() && row_height_px > 1.0 {
            row_height_px
        } else {
            34.0
        };
        let vh = if viewport_height_px.is_finite() && viewport_height_px > 0.0 {
            viewport_height_px
        } else {
            240.0
        };
        let max_scroll = ((current_item_ids.len() as f64) * rh - vh).max(0.0);

        let cur = self.current().clone();
        let mut used_fallback = false;

        // 1. Resolve selection by stable ID, or neighbor fallback if deleted:
        let resolved_selected = match &cur.snapshot.selected_id {
            Some(sid) if current_item_ids.iter().any(|x| x == sid) => Some(sid.clone()),
            Some(_) => {
                used_fallback = true;
                let (prev_n, next_n) = &cur.snapshot.selected_neighbors;
                if let Some(nxt) = next_n
                    .as_ref()
                    .filter(|id| current_item_ids.iter().any(|x| x == *id))
                {
                    Some(nxt.clone())
                } else if let Some(prv) = prev_n
                    .as_ref()
                    .filter(|id| current_item_ids.iter().any(|x| x == *id))
                {
                    Some(prv.clone())
                } else {
                    current_item_ids.first().cloned()
                }
            }
            None => None,
        };

        // 2. Resolve scroll offset by identity (`scroll_anchor_id` -> `resolved_selected` -> clamped `scroll_y_px`):
        let raw_scroll = if let Some(aid) = &cur.snapshot.scroll_anchor_id {
            if let Some(pos) = current_item_ids.iter().position(|x| x == aid) {
                (pos as f64) * rh + cur.snapshot.scroll_anchor_offset_px
            } else if let Some(sel_id) = &resolved_selected {
                if let Some(pos) = current_item_ids.iter().position(|x| x == sel_id) {
                    ((pos as f64) * rh - vh * 0.35).max(0.0)
                } else {
                    cur.snapshot.scroll_y_px
                }
            } else {
                cur.snapshot.scroll_y_px
            }
        } else {
            cur.snapshot.scroll_y_px
        };
        let resolved_scroll = raw_scroll.clamp(0.0, max_scroll);

        // 3. Resolve focus candidate by identity:
        let resolved_focus = if used_fallback {
            resolved_selected.as_ref().map(|id| format!("row:{id}"))
        } else {
            cur.snapshot
                .focus_candidate_id
                .clone()
                .or_else(|| resolved_selected.as_ref().map(|id| format!("row:{id}")))
        };

        // Persist reconciled selection so subsequent operations see the surviving neighbor:
        self.current_mut().snapshot.selected_id = resolved_selected.clone();
        self.current_mut().snapshot.scroll_y_px = resolved_scroll;
        self.current_mut().snapshot.focus_candidate_id = resolved_focus.clone();

        RestoredRouteView {
            instance_seq: cur.instance_seq,
            route_key: cur.route_key,
            title: cur.title,
            params: cur.params,
            selected_id: resolved_selected,
            used_deleted_neighbor_fallback: used_fallback,
            scroll_y_px: resolved_scroll,
            focus_candidate_id: resolved_focus,
        }
    }

    /// Deep-link opener with missing-parent & unknown-route recovery:
    /// - Ensures the root route is always present at index `0` so `Back` never strands the user.
    /// - Prepends `required_ancestors` that were omitted from `requested_chain`.
    /// - Drops any unregistered/unknown route keys without crashing; if the target itself is
    ///   unknown, safely degrades to the last valid ancestor (or root).
    pub fn open_deep_link(
        &mut self,
        requested_chain: Vec<NavRouteEntry>,
        required_ancestors: Vec<NavRouteEntry>,
    ) -> DeepLinkRecoveryReport {
        let mut recovered_missing = Vec::new();
        let mut dropped_unknown = Vec::new();
        let mut valid_requested = Vec::new();

        for mut entry in requested_chain {
            if self.is_known_route(&entry.route_key) {
                if entry.title.is_empty() {
                    entry.title = self.default_title_for(&entry.route_key);
                }
                valid_requested.push(entry);
            } else {
                dropped_unknown.push(entry.route_key);
            }
        }

        let mut new_stack: Vec<NavRouteEntry> = Vec::new();

        // Always anchor at root route:
        if !valid_requested
            .first()
            .is_some_and(|e| e.route_key == self.root_route_key)
        {
            let mut root = NavRouteEntry::new(
                self.root_route_key.clone(),
                self.default_title_for(&self.root_route_key),
            );
            root.instance_seq = self.alloc_seq();
            recovered_missing.push(self.root_route_key.clone());
            new_stack.push(root);
        }

        // Insert any required intermediate ancestors missing from `valid_requested`:
        for mut anc in required_ancestors {
            if !self.is_known_route(&anc.route_key) {
                continue;
            }
            let already_present = new_stack.iter().any(|e| e.route_key == anc.route_key)
                || valid_requested.iter().any(|e| e.route_key == anc.route_key);
            if !already_present {
                if anc.title.is_empty() {
                    anc.title = self.default_title_for(&anc.route_key);
                }
                anc.instance_seq = self.alloc_seq();
                recovered_missing.push(anc.route_key.clone());
                new_stack.push(anc);
            }
        }

        let fell_back_to_root = valid_requested.is_empty();
        for mut entry in valid_requested {
            if new_stack.last().is_some_and(|last| {
                last.route_key == entry.route_key && last.params == entry.params
            }) {
                continue;
            }
            entry.instance_seq = self.alloc_seq();
            new_stack.push(entry);
        }

        self.stack = new_stack;
        self.last_popped_guard = None;
        let active_route_key = self.current().route_key.clone();

        DeepLinkRecoveryReport {
            recovered_missing_ancestors: recovered_missing,
            dropped_unknown_routes: dropped_unknown,
            fell_back_to_root,
            active_route_key,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn drawer_preserves_state_and_single_scrim_lock_across_breakpoint_and_guards_inner_scroll_swipe(
    ) {
        let mut drawer = DrawerState::new();
        drawer.configure_adaptive(true, 900.0);

        // 1. Open on narrow viewport (390px) -> Modal with strictly 1 scrim lock:
        drawer.update_viewport_width(390.0);
        let t_open = drawer.open();
        assert_eq!(t_open.next_mode, DrawerPresentationMode::Modal);
        assert!(t_open.should_hold_scrim_lock);
        assert_eq!(drawer.scrim_lock_count(), 1);

        // Record active editing draft selection + scrolled body (`scroll_y = 148.0`):
        drawer.record_selection(Some((4, 11)));
        drawer.record_scroll_y(148.0);

        // 2. Bottom-sheet inner scroll NOT at top edge (`scroll_y = 148.0`) MUST block swipe-close!
        drawer.set_side(DrawerSide::Bottom);
        assert!(!drawer.begin_swipe(false, 0.0, 148.0));
        assert_eq!(
            drawer.update_swipe(0.0, 120.0, 0.0, 148.0),
            DrawerSwipeUpdate::BlockedByInnerScroll
        );
        assert!(drawer.is_open());

        // When scrolled back to top (`scroll_y = 0.0`), mid-swipe resize across breakpoint
        // cancels old-geometry swipe first, releases the 1 scrim lock, and keeps draft/selection/scroll!
        assert!(drawer.begin_swipe(false, 0.0, 0.0));
        assert_eq!(
            drawer.update_swipe(0.0, 44.0, 0.0, 0.0),
            DrawerSwipeUpdate::PreviewOffset(44.0)
        );
        let t_wide = drawer.update_viewport_width(1280.0);
        assert_eq!(t_wide.previous_mode, DrawerPresentationMode::Modal);
        assert_eq!(t_wide.next_mode, DrawerPresentationMode::Docked);
        assert!(t_wide.mode_changed);
        assert!(t_wide.cancelled_active_swipe);
        assert!(t_wide.must_release_scrim_lock);
        assert_eq!(drawer.scrim_lock_count(), 0);
        assert_eq!(drawer.swipe_offset_px(), 0.0);
        assert!(drawer.is_open());
        assert_eq!(drawer.saved_selection(), Some((4, 11)));
        assert_eq!(drawer.saved_scroll_y(), 148.0);

        // Docked mode does not intercept background Escape/Back by default:
        assert!(!drawer.should_consume_back_or_escape(false, false, true, false));

        // 3. Resize back to narrow (390px) repeatedly -> scrim lock stays strictly 1 (never 2!),
        //    selection and scroll stay intact!
        let t_narrow1 = drawer.update_viewport_width(390.0);
        assert_eq!(t_narrow1.next_mode, DrawerPresentationMode::Modal);
        assert_eq!(drawer.scrim_lock_count(), 1);
        let _ = drawer.update_viewport_width(320.0);
        assert_eq!(drawer.scrim_lock_count(), 1);
        assert_eq!(drawer.saved_selection(), Some((4, 11)));
        assert_eq!(drawer.saved_scroll_y(), 148.0);

        // Layered Escape yields to IME & popup menus, then closes once when topmost:
        assert!(!drawer.should_consume_back_or_escape(true, false, true, false));
        assert!(!drawer.should_consume_back_or_escape(false, true, true, false));
        assert!(drawer.should_consume_back_or_escape(false, false, true, false));

        // Handle swipe past threshold (88px >= 72px) dismisses cleanly and releases scrim lock:
        assert!(drawer.begin_swipe(true, 0.0, 148.0));
        let _ = drawer.update_swipe(0.0, 88.0, 0.0, 148.0);
        assert_eq!(drawer.end_swipe(false), DrawerSwipeEnd::Dismiss);
        assert!(!drawer.is_open());
        assert_eq!(drawer.scrim_lock_count(), 0);
    }

    #[test]
    fn navigation_stack_preserves_r812_across_two_pops_falls_back_on_delete_recovers_deeplink_and_blocks_double_pop(
    ) {
        let mut nav = NavigationStackState::new("list", "Records");
        nav.set_registered_routes(
            vec![
                ("list".to_owned(), "Records".to_owned()),
                ("detail".to_owned(), "Record Detail".to_owned()),
                ("edit".to_owned(), "Edit Record".to_owned()),
            ],
            "list",
        );

        let mut items: Vec<String> = (0..1_000).map(|i| format!("R{i}")).collect();
        let row_h = 34.0;
        let view_h = 238.0;
        let r812_scroll = 812.0 * row_h;

        // 1. Scroll list to `R812` -> push `Detail(R812)` -> push `Edit(R812)` -> Back × 2:
        nav.save_current_list_context(
            &items,
            Some("R812"),
            r812_scroll,
            row_h,
            Some("row:R812".to_owned()),
        );
        let detail_seq = nav
            .push(NavRouteEntry::new("detail", "Detail R812").with_param("id", "R812"))
            .unwrap();
        let edit_seq = nav
            .push(NavRouteEntry::new("edit", "Edit R812").with_param("id", "R812"))
            .unwrap();
        assert_eq!(nav.depth(), 3);

        // First Back (epoch 10): pops `edit`, active is `detail`; duplicate Back in same epoch 10 is suppressed!
        assert!(matches!(
            nav.pop_guarded(10, Some(edit_seq)),
            NavBackOutcome::Popped { .. }
        ));
        assert_eq!(
            nav.pop_guarded(10, None),
            NavBackOutcome::SuppressedDuplicatePop
        );
        assert_eq!(
            nav.pop_guarded(11, Some(edit_seq)),
            NavBackOutcome::SuppressedDuplicatePop
        );
        assert_eq!(nav.depth(), 2);

        // Second Back (epoch 12): pops `detail` -> restores exact `R812` scroll & selection!
        assert!(matches!(
            nav.pop_guarded(12, Some(detail_seq)),
            NavBackOutcome::Popped { .. }
        ));
        assert_eq!(nav.depth(), 1);
        let restored = nav.resolve_active_view(&items, row_h, view_h);
        assert_eq!(restored.selected_id.as_deref(), Some("R812"));
        assert!(!restored.used_deleted_neighbor_fallback);
        assert!((restored.scroll_y_px - r812_scroll).abs() < 1e-6);
        assert_eq!(restored.focus_candidate_id.as_deref(), Some("row:R812"));

        // Root page does NOT swallow legal exit actions:
        assert_eq!(nav.pop_guarded(13, None), NavBackOutcome::AtRootPassThrough);

        // 2. Push `Detail(R812)`, delete `R812` while inside `Detail`, then pop back -> selects neighbor `R813`!
        let _ = nav.push(NavRouteEntry::new("detail", "Detail R812").with_param("id", "R812"));
        items.retain(|id| id != "R812");
        assert!(matches!(
            nav.pop_guarded(14, None),
            NavBackOutcome::Popped { .. }
        ));
        let after_del = nav.resolve_active_view(&items, row_h, view_h);
        assert_eq!(after_del.selected_id.as_deref(), Some("R813"));
        assert!(after_del.used_deleted_neighbor_fallback);
        assert_eq!(after_del.focus_candidate_id.as_deref(), Some("row:R813"));

        // 3. Deep-link directly to `edit(id=R500)` with missing `list` & `detail` ancestors + an unknown route:
        let rep = nav.open_deep_link(
            vec![
                NavRouteEntry::new("edit", "Edit R500").with_param("id", "R500"),
                NavRouteEntry::new("ghost_plugin_route", "Ghost"),
            ],
            vec![NavRouteEntry::new("detail", "Detail R500").with_param("id", "R500")],
        );
        assert_eq!(rep.recovered_missing_ancestors, vec!["list", "detail"]);
        assert_eq!(rep.dropped_unknown_routes, vec!["ghost_plugin_route"]);
        assert!(!rep.fell_back_to_root);
        assert_eq!(rep.active_route_key, "edit");
        assert_eq!(nav.depth(), 3);
    }
}
