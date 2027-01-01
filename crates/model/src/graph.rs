//! Pure 2D camera math, power-of-two coordinate rebasing, prototype precision
//! comparison (`makepad-canvas` rebased `Camera` vs `FlowCanvas` fixed `LOCAL_ORIGIN = 32768.0`),
//! read-only viewport scene projection, and shared viewport command state for `K-041 KitCanvasViewport`
//! and `K-044 KitGraphControls`.
//!
//! Zero GUI, I/O, or clock dependencies; `#![forbid(unsafe_code)]` inherited from crate root.

/// Lowest engine-supported zoom (`2^-16 = 1 / 65536`).
pub const MIN_ENGINE_ZOOM: f64 = 1.0 / 65_536.0;
/// Highest engine-supported zoom (`2^6 = 64x`).
pub const MAX_ENGINE_ZOOM: f64 = 64.0;
/// Default interactive minimum zoom (`10%`) for `KitCanvasViewport` / `KitGraphControls`.
pub const DEFAULT_MIN_VIEWPORT_ZOOM: f64 = 0.10;
/// Default interactive maximum zoom (`400%`) for `KitCanvasViewport` / `KitGraphControls`.
pub const DEFAULT_MAX_VIEWPORT_ZOOM: f64 = 4.00;
/// Default multiplicative step for `ZoomIn` / `ZoomOut` commands (`1.25x` / `0.8x`).
pub const DEFAULT_ZOOM_STEP_FACTOR: f64 = 1.25;
/// Epsilon for zoom limit checks so `1.0 * 1.25^k` floating-point rounding reaches exact bounds cleanly.
pub const ZOOM_LIMIT_EPS: f64 = 1e-6;
/// Fixed origin used by `FlowCanvas` when local rebasing is disabled (`libs/flowgraph/src/canvas.rs`).
pub const FLOWCANVAS_FIXED_LOCAL_ORIGIN: f64 = 32_768.0;

const ORIGIN_CELLS: f64 = 2.0;

/// 2D point in `f64` world space (supports coordinates out to `±10^9` and beyond).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct WorldPoint {
    pub x: f64,
    pub y: f64,
}

impl WorldPoint {
    pub const ZERO: Self = Self { x: 0.0, y: 0.0 };

    pub const fn new(x: f64, y: f64) -> Self {
        Self { x, y }
    }

    pub fn is_finite(self) -> bool {
        self.x.is_finite() && self.y.is_finite()
    }

    pub fn distance_to(self, other: Self) -> f64 {
        let dx = self.x - other.x;
        let dy = self.y - other.y;
        (dx * dx + dy * dy).sqrt()
    }
}

/// Axis-aligned rectangle in `f64` world space.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct WorldRect {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

impl WorldRect {
    pub const fn new(x: f64, y: f64, w: f64, h: f64) -> Self {
        Self { x, y, w, h }
    }

    pub fn is_finite(self) -> bool {
        self.x.is_finite() && self.y.is_finite() && self.w.is_finite() && self.h.is_finite()
    }

    pub fn center(self) -> WorldPoint {
        WorldPoint::new(self.x + self.w * 0.5, self.y + self.h * 0.5)
    }

    pub fn contains(self, pt: WorldPoint) -> bool {
        self.w >= 0.0
            && self.h >= 0.0
            && pt.x >= self.x
            && pt.x <= self.x + self.w
            && pt.y >= self.y
            && pt.y <= self.y + self.h
    }

    pub fn union(self, other: Self) -> Self {
        let min_x = self.x.min(other.x);
        let min_y = self.y.min(other.y);
        let max_x = (self.x + self.w.max(0.0)).max(other.x + other.w.max(0.0));
        let max_y = (self.y + self.h.max(0.0)).max(other.y + other.h.max(0.0));
        Self {
            x: min_x,
            y: min_y,
            w: (max_x - min_x).max(0.0),
            h: (max_y - min_y).max(0.0),
        }
    }
}

/// 2D point in window logical-pixel screen space.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ScreenPoint {
    pub x: f64,
    pub y: f64,
}

impl ScreenPoint {
    pub const fn new(x: f64, y: f64) -> Self {
        Self { x, y }
    }

    pub fn is_finite(self) -> bool {
        self.x.is_finite() && self.y.is_finite()
    }

    pub fn distance_to(self, other: Self) -> f64 {
        let dx = self.x - other.x;
        let dy = self.y - other.y;
        (dx * dx + dy * dy).sqrt()
    }
}

/// Viewport rectangle in window logical-pixel screen space.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ScreenRect {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

impl ScreenRect {
    pub const fn new(x: f64, y: f64, w: f64, h: f64) -> Self {
        Self { x, y, w, h }
    }

    pub fn has_positive_area(self) -> bool {
        self.x.is_finite()
            && self.y.is_finite()
            && self.w.is_finite()
            && self.h.is_finite()
            && self.w > 0.0
            && self.h > 0.0
    }

    pub fn center(self) -> ScreenPoint {
        let sx = if self.x.is_finite() { self.x } else { 0.0 };
        let sy = if self.y.is_finite() { self.y } else { 0.0 };
        let sw = if self.w.is_finite() && self.w > 0.0 {
            self.w
        } else {
            0.0
        };
        let sh = if self.h.is_finite() && self.h > 0.0 {
            self.h
        } else {
            0.0
        };
        ScreenPoint::new(sx + sw * 0.5, sy + sh * 0.5)
    }

    pub fn intersects(self, other: Self) -> bool {
        self.w > 0.0
            && self.h > 0.0
            && other.w > 0.0
            && other.h > 0.0
            && self.x < other.x + other.w
            && self.x + self.w > other.x
            && self.y < other.y + other.h
            && self.y + self.h > other.y
    }
}

/// Logical-pixel padding applied when fitting world bounds into a viewport.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ViewportInsets {
    pub left: f64,
    pub top: f64,
    pub right: f64,
    pub bottom: f64,
}

impl ViewportInsets {
    pub const ZERO: Self = Self::uniform(0.0);

    pub const fn uniform(px: f64) -> Self {
        Self {
            left: px,
            top: px,
            right: px,
            bottom: px,
        }
    }

    pub const fn symmetric(x: f64, y: f64) -> Self {
        Self {
            left: x,
            top: y,
            right: x,
            bottom: y,
        }
    }

    pub fn horizontal(self) -> f64 {
        sanitize_non_negative(self.left) + sanitize_non_negative(self.right)
    }

    pub fn vertical(self) -> f64 {
        sanitize_non_negative(self.top) + sanitize_non_negative(self.bottom)
    }
}

impl Default for ViewportInsets {
    fn default() -> Self {
        Self::uniform(24.0)
    }
}

fn sanitize_non_negative(v: f64) -> f64 {
    if v.is_finite() && v > 0.0 {
        v
    } else {
        0.0
    }
}

fn sanitize_zoom_bounds(min_zoom: f64, max_zoom: f64) -> (f64, f64) {
    let lo = if min_zoom.is_finite() && min_zoom > 0.0 {
        min_zoom.clamp(MIN_ENGINE_ZOOM, MAX_ENGINE_ZOOM)
    } else {
        DEFAULT_MIN_VIEWPORT_ZOOM
    };
    let hi = if max_zoom.is_finite() && max_zoom >= lo {
        max_zoom.clamp(lo, MAX_ENGINE_ZOOM)
    } else {
        lo.max(DEFAULT_MAX_VIEWPORT_ZOOM.min(MAX_ENGINE_ZOOM))
    };
    (lo, hi)
}

/// Power of two at or above `extent`, falling back to `1.0` for empty views or degenerate scales.
/// Matches `makepad_canvas::camera::rebase_cell`.
pub fn rebase_cell(extent: f64) -> f64 {
    if !(extent.is_finite() && extent > 0.0) {
        return 1.0;
    }
    2f64.powi((extent.log2().ceil() as i32).clamp(-1000, 1000))
}

/// Host-serializable camera state (`screen = viewport_origin + pan + world * zoom`).
///
/// `pan_x` and `pan_y` are logical pixels relative to the viewport's top-left corner;
/// `zoom` is logical pixels per world unit.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CanvasCameraState {
    pub pan_x: f64,
    pub pan_y: f64,
    pub zoom: f64,
}

impl Default for CanvasCameraState {
    fn default() -> Self {
        Self {
            pan_x: 24.0,
            pan_y: 24.0,
            zoom: 1.0,
        }
    }
}

impl CanvasCameraState {
    pub const fn new(pan_x: f64, pan_y: f64, zoom: f64) -> Self {
        Self { pan_x, pan_y, zoom }
    }

    pub fn sanitized(self, min_zoom: f64, max_zoom: f64) -> Self {
        let (lo, hi) = sanitize_zoom_bounds(min_zoom, max_zoom);
        let zoom = if self.zoom.is_finite() && self.zoom > 0.0 {
            self.zoom.clamp(lo, hi)
        } else {
            1.0_f64.clamp(lo, hi)
        };
        let pan_x = if self.pan_x.is_finite() {
            self.pan_x
        } else {
            0.0
        };
        let pan_y = if self.pan_y.is_finite() {
            self.pan_y
        } else {
            0.0
        };
        Self { pan_x, pan_y, zoom }
    }
}

/// Power-of-two locally rebased 2D camera aligned with `makepad-canvas` (`libs/canvas/src/camera.rs`).
///
/// World coordinates live in `f64`, while GPU draw lists hold `f32` vertices and `f32` matrices.
/// Rebasing `local = world - rebase + origin` to a power-of-two cell proportional to `view_extent / zoom`
/// keeps both `local` and the matrix translation within a few viewport widths at every zoom `2^-16..=2^6`
/// and every world offset out to `±10^9` (`f32` screen error `<= 1/16 px = 0.0625 lpx << 0.5 dpx`),
/// while guaranteeing finite matrices even on `0×0` viewports or degenerate inputs.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RebasedCanvasCamera {
    pub view: ScreenRect,
    pub pan_x: f64,
    pub pan_y: f64,
    pub scale: f64,
    rebase_x: f64,
    rebase_y: f64,
    origin: f64,
}

impl Default for RebasedCanvasCamera {
    fn default() -> Self {
        Self::new(
            ScreenRect::new(0.0, 0.0, 640.0, 360.0),
            CanvasCameraState::default(),
        )
    }
}

impl RebasedCanvasCamera {
    pub fn new(view: ScreenRect, raw_state: CanvasCameraState) -> Self {
        let state = raw_state.sanitized(MIN_ENGINE_ZOOM, MAX_ENGINE_ZOOM);
        let safe_view = ScreenRect::new(
            if view.x.is_finite() { view.x } else { 0.0 },
            if view.y.is_finite() { view.y } else { 0.0 },
            sanitize_non_negative(view.w),
            sanitize_non_negative(view.h),
        );
        let world_tl_x = -state.pan_x / state.zoom;
        let world_tl_y = -state.pan_y / state.zoom;
        let extent = safe_view.w.max(safe_view.h) / state.zoom;
        let cell = rebase_cell(extent);
        let mut rebase_x = (world_tl_x / cell).floor() * cell;
        let mut rebase_y = (world_tl_y / cell).floor() * cell;
        let mut origin = cell * ORIGIN_CELLS;
        if !(rebase_x.is_finite() && rebase_y.is_finite() && origin.is_finite()) {
            rebase_x = 0.0;
            rebase_y = 0.0;
            origin = ORIGIN_CELLS;
        }
        Self {
            view: safe_view,
            pan_x: state.pan_x,
            pan_y: state.pan_y,
            scale: state.zoom,
            rebase_x,
            rebase_y,
            origin,
        }
    }

    pub fn state(&self) -> CanvasCameraState {
        CanvasCameraState {
            pan_x: self.pan_x,
            pan_y: self.pan_y,
            zoom: self.scale,
        }
    }

    pub fn origin(&self) -> f64 {
        self.origin
    }

    pub fn rebase(&self) -> WorldPoint {
        WorldPoint::new(self.rebase_x, self.rebase_y)
    }

    /// Inverse projection: screen point -> `f64` world point (`(s - viewport_origin - pan) / zoom`).
    pub fn world_at(&self, screen: ScreenPoint) -> WorldPoint {
        WorldPoint::new(
            (screen.x - self.view.x - self.pan_x) / self.scale,
            (screen.y - self.view.y - self.pan_y) / self.scale,
        )
    }

    /// Exact `f64` forward projection: world point -> window screen point (`viewport_origin + pan + w * zoom`).
    pub fn screen_at(&self, world: WorldPoint) -> ScreenPoint {
        ScreenPoint::new(
            self.view.x + self.pan_x + world.x * self.scale,
            self.view.y + self.pan_y + world.y * self.scale,
        )
    }

    /// Projects a world rectangle to window screen coordinates.
    pub fn screen_rect(&self, rect: WorldRect) -> ScreenRect {
        let tl = self.screen_at(WorldPoint::new(rect.x, rect.y));
        ScreenRect::new(tl.x, tl.y, rect.w * self.scale, rect.h * self.scale)
    }

    /// Converts a world point into rebased camera-local `f64` units (`world - rebase + origin`).
    pub fn world_to_local(&self, world: WorldPoint) -> (f64, f64) {
        (
            world.x - self.rebase_x + self.origin,
            world.y - self.rebase_y + self.origin,
        )
    }

    /// Converts a world point into `f32` GPU draw-list local coordinates.
    pub fn world_to_local_f32(&self, world: WorldPoint) -> (f32, f32) {
        let (lx, ly) = self.world_to_local(world);
        (sanitize_f32(lx as f32), sanitize_f32(ly as f32))
    }

    /// Converts a window screen point into rebased camera-local `f64` units.
    pub fn screen_to_local(&self, screen: ScreenPoint) -> (f64, f64) {
        self.world_to_local(self.world_at(screen))
    }

    /// Converts rebased camera-local `f64` units back into window screen coordinates.
    pub fn local_to_screen(&self, local: (f64, f64)) -> ScreenPoint {
        ScreenPoint::new(
            self.view.x + self.pan_x + (local.0 - self.origin + self.rebase_x) * self.scale,
            self.view.y + self.pan_y + (local.1 - self.origin + self.rebase_y) * self.scale,
        )
    }

    /// Rebased viewport-relative `f32` translation `(tx_in_view, ty_in_view)` and `scale_f32`.
    ///
    /// Adding `turtle_origin` to `(tx_in_view + scale_f32 * local_x_f32, ty_in_view + scale_f32 * local_y_f32)`
    /// draws inline inside any parent `Align` / `ScrollYView` `DrawList` without creating a detached sub-`DrawList2d`,
    /// while preserving the exact `f32` local-rebase precision out to `±10^9` world units!
    pub fn in_view_transform_f32(&self) -> (f32, f32, f32) {
        let s = sanitize_f32(self.scale as f32);
        let tx = sanitize_f32((self.pan_x + (self.rebase_x - self.origin) * self.scale) as f32);
        let ty = sanitize_f32((self.pan_y + (self.rebase_y - self.origin) * self.scale) as f32);
        (s, tx, ty)
    }

    /// Projects a world point into viewport-local logical coordinates via the rebased `f32` path.
    pub fn world_to_in_view_f32(&self, world: WorldPoint) -> (f64, f64) {
        let (lx, ly) = self.world_to_local_f32(world);
        let (s, tx, ty) = self.in_view_transform_f32();
        ((s * lx + tx) as f64, (s * ly + ty) as f64)
    }

    /// Column-major 4×4 `f32` view matrix matching `makepad_canvas::Camera::matrix`.
    /// Guaranteed finite across `0×0` viewports, empty selections, and extreme zooms.
    pub fn matrix_f32(&self) -> [f32; 16] {
        let s = sanitize_f32(self.scale as f32);
        let tx = sanitize_f32(
            (self.view.x + self.pan_x + (self.rebase_x - self.origin) * self.scale) as f32,
        );
        let ty = sanitize_f32(
            (self.view.y + self.pan_y + (self.rebase_y - self.origin) * self.scale) as f32,
        );
        [
            s, 0.0, 0.0, 0.0, // col 0
            0.0, s, 0.0, 0.0, // col 1
            0.0, 0.0, 1.0, 0.0, // col 2
            tx, ty, 0.0, 1.0, // col 3
        ]
    }

    /// Simulates the exact `f32` GPU draw-list vertex + `f32` view-transform pipeline
    /// to measure sub-pixel screen deviation against `screen_at(world)`.
    pub fn drawn_screen_via_f32(&self, world: WorldPoint) -> ScreenPoint {
        let (lx, ly) = self.world_to_local_f32(world);
        let m = self.matrix_f32();
        ScreenPoint::new((m[0] * lx + m[12]) as f64, (m[5] * ly + m[13]) as f64)
    }

    /// Anchor zoom keeping `w0 = world_at(anchor_screen)` fixed under `anchor_screen`:
    /// `z1 = clamp(requested_zoom, min_zoom, max_zoom)`,
    /// `pan1 = anchor_screen - viewport_origin - w0 * z1`.
    pub fn zoom_about(
        &self,
        anchor_screen: ScreenPoint,
        requested_zoom: f64,
        min_zoom: f64,
        max_zoom: f64,
    ) -> Self {
        let (lo, hi) = sanitize_zoom_bounds(min_zoom, max_zoom);
        if !anchor_screen.is_finite() || !requested_zoom.is_finite() || requested_zoom <= 0.0 {
            return Self::new(self.view, self.state().sanitized(lo, hi));
        }
        let w0 = self.world_at(anchor_screen);
        let z1 = requested_zoom.clamp(lo, hi);
        let pan_x = anchor_screen.x - self.view.x - w0.x * z1;
        let pan_y = anchor_screen.y - self.view.y - w0.y * z1;
        if !(pan_x.is_finite() && pan_y.is_finite()) {
            return *self;
        }
        Self::new(self.view, CanvasCameraState::new(pan_x, pan_y, z1))
    }

    /// Translates `pan` by `(dx, dy)` logical pixels.
    pub fn pan_by(&self, dx: f64, dy: f64) -> Self {
        let nx = if dx.is_finite() {
            self.pan_x + dx
        } else {
            self.pan_x
        };
        let ny = if dy.is_finite() {
            self.pan_y + dy
        } else {
            self.pan_y
        };
        Self::new(
            self.view,
            CanvasCameraState::new(
                if nx.is_finite() { nx } else { self.pan_x },
                if ny.is_finite() { ny } else { self.pan_y },
                self.scale,
            ),
        )
    }

    /// Fits `world_bounds` inside `view` minus `insets`, clamping zoom to `[min_zoom, max_zoom]`.
    ///
    /// - Empty graph (`world_bounds == None`): resets cleanly to `empty_fallback` (`ViewportChangeKind::ResetEmpty`).
    /// - Degenerate `0×0` viewport (or insets exceeding viewport): keeps finite clamped camera (`ViewportChangeKind::ViewportCollapsed`).
    /// - Point-sized world bounds (`w <= 0` or `h <= 0`): centers the point at `empty_fallback.zoom` without division by zero.
    pub fn fit_bounds(
        view: ScreenRect,
        world_bounds: Option<WorldRect>,
        insets: ViewportInsets,
        min_zoom: f64,
        max_zoom: f64,
        empty_fallback: CanvasCameraState,
    ) -> (Self, ViewportChangeKind) {
        let (lo, hi) = sanitize_zoom_bounds(min_zoom, max_zoom);
        let fallback = empty_fallback.sanitized(lo, hi);
        let Some(bounds) = world_bounds.filter(|b| b.is_finite()) else {
            return (Self::new(view, fallback), ViewportChangeKind::ResetEmpty);
        };
        if !view.has_positive_area() {
            return (
                Self::new(view, fallback),
                ViewportChangeKind::ViewportCollapsed,
            );
        }
        let avail_w = view.w - insets.horizontal();
        let avail_h = view.h - insets.vertical();
        if !(avail_w.is_finite() && avail_h.is_finite() && avail_w > 1.0 && avail_h > 1.0) {
            // Viewport smaller than insets: center bounds inside raw viewport at fallback zoom.
            let center = bounds.center();
            let z = fallback.zoom;
            let pan_x = view.w * 0.5 - center.x * z;
            let pan_y = view.h * 0.5 - center.y * z;
            return (
                Self::new(view, CanvasCameraState::new(pan_x, pan_y, z)),
                ViewportChangeKind::Fit,
            );
        }
        let raw_scale = if bounds.w > 1e-6 && bounds.h > 1e-6 {
            (avail_w / bounds.w).min(avail_h / bounds.h)
        } else if bounds.w > 1e-6 {
            avail_w / bounds.w
        } else if bounds.h > 1e-6 {
            avail_h / bounds.h
        } else {
            fallback.zoom
        };
        let z = raw_scale.clamp(lo, hi);
        let target_cx = sanitize_non_negative(insets.left) + avail_w * 0.5;
        let target_cy = sanitize_non_negative(insets.top) + avail_h * 0.5;
        let world_c = bounds.center();
        let pan_x = target_cx - world_c.x * z;
        let pan_y = target_cy - world_c.y * z;
        if !(pan_x.is_finite() && pan_y.is_finite()) {
            return (Self::new(view, fallback), ViewportChangeKind::ResetEmpty);
        }
        (
            Self::new(view, CanvasCameraState::new(pan_x, pan_y, z)),
            ViewportChangeKind::Fit,
        )
    }
}

fn sanitize_f32(v: f32) -> f32 {
    if v.is_finite() {
        v
    } else {
        0.0
    }
}

/// Reference comparison model of `FlowCanvas`'s un-rebased fixed `LOCAL_ORIGIN = 32768.0` path.
///
/// Retained strictly as a pure deterministic benchmark comparator in `makepad-kit-model` so C1's
/// camera selection evidence (`RebasedCanvasCamera` vs `FlowCanvas` fixed-origin) is reproducible
/// at any time without pulling `makepad-flowgraph` (`publish = false`, `fab`, `media`, `pickers`).
#[derive(Clone, Copy, Debug)]
pub struct FixedOrigin32kCamera {
    pub view: ScreenRect,
    pub pan_x: f64,
    pub pan_y: f64,
    pub scale: f64,
}

impl FixedOrigin32kCamera {
    pub fn new(view: ScreenRect, state: CanvasCameraState) -> Self {
        let s = state.sanitized(MIN_ENGINE_ZOOM, MAX_ENGINE_ZOOM);
        Self {
            view,
            pan_x: s.pan_x,
            pan_y: s.pan_y,
            scale: s.zoom,
        }
    }

    pub fn drawn_screen_via_f32(&self, world: WorldPoint) -> ScreenPoint {
        let lx = (world.x + FLOWCANVAS_FIXED_LOCAL_ORIGIN) as f32;
        let ly = (world.y + FLOWCANVAS_FIXED_LOCAL_ORIGIN) as f32;
        let s = self.scale as f32;
        let tx = (self.view.x + self.pan_x - FLOWCANVAS_FIXED_LOCAL_ORIGIN * self.scale) as f32;
        let ty = (self.view.y + self.pan_y - FLOWCANVAS_FIXED_LOCAL_ORIGIN * self.scale) as f32;
        ScreenPoint::new((s * lx + tx) as f64, (s * ly + ty) as f64)
    }
}

/// Quantitative comparison output between `makepad-canvas` power-of-two rebased `Camera`
/// and `FlowCanvas` fixed `LOCAL_ORIGIN = 32768.0` across identical scene geometry and zooms.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CameraComparisonReport {
    pub samples_tested: usize,
    pub rebased_max_err_lpx: f64,
    pub rebased_max_err_at_1e9_1x_lpx: f64,
    pub fixed_32k_max_err_lpx: f64,
    pub fixed_32k_err_at_1e9_1x_lpx: f64,
    pub rebased_anchor_zoom_max_world_drift: f64,
}

/// Evaluates both camera models across the same C1 benchmark scene (nested groups, crossing edges,
/// and CJK/Latin node cards) transplanted to `0`, `-1234.5`, `10^6 + 0.3`, `-10^9 - 0.7`, `+10^9 + 0.1`
/// across all power-of-two zooms `2^-16 ..= 2^6`.
pub fn compare_rebased_vs_fixed_origin_32768() -> CameraComparisonReport {
    let view = ScreenRect::new(23.0, 47.0, 1280.0, 720.0);
    let mut samples_tested = 0usize;
    let mut rebased_max_err_lpx = 0.0f64;
    let mut rebased_max_err_at_1e9_1x_lpx = 0.0f64;
    let mut fixed_32k_max_err_lpx = 0.0f64;
    let mut fixed_32k_err_at_1e9_1x_lpx = 0.0f64;
    let mut rebased_anchor_zoom_max_world_drift = 0.0f64;

    let centers = [0.0, -1234.5, 1_000_000.3, -1_000_000_000.7, 1_000_000_000.1];
    for k in -16..=6 {
        let zoom = 2f64.powi(k);
        for &cx_world in &centers {
            let center = WorldPoint::new(cx_world, -cx_world * 0.5);
            let scene = sample_c1_comparison_scene(center);
            let pan_x = view.w * 0.5 - center.x * zoom;
            let pan_y = view.h * 0.5 - center.y * zoom;
            let state = CanvasCameraState::new(pan_x, pan_y, zoom);
            let rebased = RebasedCanvasCamera::new(view, state);
            let fixed = FixedOrigin32kCamera::new(view, state);

            // Check anchor zoom invariant at all 4 corners + center:
            for anchor in [
                ScreenPoint::new(view.x, view.y),
                ScreenPoint::new(view.x + view.w, view.y),
                ScreenPoint::new(view.x, view.y + view.h),
                ScreenPoint::new(view.x + view.w, view.y + view.h),
                view.center(),
            ] {
                let before = rebased.world_at(anchor);
                let next_z = (zoom * 1.25).clamp(MIN_ENGINE_ZOOM, MAX_ENGINE_ZOOM);
                let zoomed = rebased.zoom_about(anchor, next_z, MIN_ENGINE_ZOOM, MAX_ENGINE_ZOOM);
                let after = zoomed.world_at(anchor);
                // Measure anchor drift in screen logical pixels (`world_drift * next_z`).
                let screen_drift = before.distance_to(after) * next_z;
                rebased_anchor_zoom_max_world_drift =
                    rebased_anchor_zoom_max_world_drift.max(screen_drift);
            }

            // Sample node corners, group corners, andviewport fractional probe points:
            let extent_w = view.w / zoom;
            let extent_h = view.h / zoom;
            let mut points = Vec::with_capacity(20);
            for node in &scene.nodes {
                // Only measure points visible within or near the active viewport!
                let np = WorldPoint::new(node.rect.x, node.rect.y);
                if (np.x - center.x).abs() <= extent_w && (np.y - center.y).abs() <= extent_h {
                    points.push(np);
                    points.push(WorldPoint::new(
                        node.rect.x + node.rect.w,
                        node.rect.y + node.rect.h,
                    ));
                }
            }
            for (fx, fy) in [
                (0.0, 0.0),
                (1.0, 1.0),
                (0.5, 0.5),
                (0.013, 0.97),
                (0.731, 0.211),
            ] {
                points.push(WorldPoint::new(
                    center.x + (fx - 0.5) * extent_w,
                    center.y + (fy - 0.5) * extent_h,
                ));
            }

            for world in points {
                samples_tested += 1;
                let exact = rebased.screen_at(world);
                let reb_drawn = rebased.drawn_screen_via_f32(world);
                let fix_drawn = fixed.drawn_screen_via_f32(world);
                let reb_err = reb_drawn.distance_to(exact);
                let fix_err = fix_drawn.distance_to(exact);
                rebased_max_err_lpx = rebased_max_err_lpx.max(reb_err);
                fixed_32k_max_err_lpx = fixed_32k_max_err_lpx.max(fix_err);
                if k == 0 && cx_world.abs() > 5e8 {
                    rebased_max_err_at_1e9_1x_lpx = rebased_max_err_at_1e9_1x_lpx.max(reb_err);
                    fixed_32k_err_at_1e9_1x_lpx = fixed_32k_err_at_1e9_1x_lpx.max(fix_err);
                }
            }
        }
    }

    CameraComparisonReport {
        samples_tested,
        rebased_max_err_lpx,
        rebased_max_err_at_1e9_1x_lpx,
        fixed_32k_max_err_lpx,
        fixed_32k_err_at_1e9_1x_lpx,
        rebased_anchor_zoom_max_world_drift,
    }
}

/// Computes an adaptive background grid spacing in world units that doubles (`step * 2^n`)
/// whenever `step * zoom < min_screen_px`, preventing visual Moire clutter when zoomed out.
pub fn adaptive_grid_step(base_world_step: f64, zoom: f64, min_screen_px: f64) -> f64 {
    let base = if base_world_step.is_finite() && base_world_step > 1.0 {
        base_world_step
    } else {
        24.0
    };
    let z = if zoom.is_finite() && zoom > 0.0 {
        zoom
    } else {
        1.0
    };
    let min_px = if min_screen_px.is_finite() && min_screen_px > 2.0 {
        min_screen_px
    } else {
        14.0
    };
    let mut step = base;
    let mut guard = 0usize;
    while step * z < min_px && guard < 32 {
        step *= 2.0;
        guard += 1;
    }
    step
}

/// Visual tone for read-only projected nodes in `KitCanvasViewport`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ViewportNodeTone {
    #[default]
    Default,
    Primary,
    Success,
    Warning,
}

/// Nested group container projected in `KitCanvasViewport`.
#[derive(Clone, Debug, PartialEq)]
pub struct ViewportGroupItem {
    pub id: String,
    pub label: String,
    pub rect: WorldRect,
}

impl ViewportGroupItem {
    pub fn new(id: impl Into<String>, label: impl Into<String>, rect: WorldRect) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            rect,
        }
    }
}

/// Node card projected in `KitCanvasViewport`.
#[derive(Clone, Debug, PartialEq)]
pub struct ViewportNodeItem {
    pub id: String,
    pub title: String,
    pub subtitle: String,
    pub badge: String,
    pub rect: WorldRect,
    pub tone: ViewportNodeTone,
    pub selected: bool,
}

impl ViewportNodeItem {
    pub fn new(
        id: impl Into<String>,
        title: impl Into<String>,
        subtitle: impl Into<String>,
        rect: WorldRect,
    ) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            subtitle: subtitle.into(),
            badge: String::new(),
            rect,
            tone: ViewportNodeTone::Default,
            selected: false,
        }
    }

    pub fn with_badge(mut self, badge: impl Into<String>) -> Self {
        self.badge = badge.into();
        self
    }

    pub fn with_tone(mut self, tone: ViewportNodeTone) -> Self {
        self.tone = tone;
        self
    }

    pub fn with_selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }
}

/// Directed edge projected between two world endpoints in `KitCanvasViewport`.
#[derive(Clone, Debug, PartialEq)]
pub struct ViewportEdgeItem {
    pub id: String,
    pub from: WorldPoint,
    pub to: WorldPoint,
    pub emphasized: bool,
}

impl ViewportEdgeItem {
    pub fn new(id: impl Into<String>, from: WorldPoint, to: WorldPoint) -> Self {
        Self {
            id: id.into(),
            from,
            to,
            emphasized: false,
        }
    }

    pub fn emphasized(mut self, emphasized: bool) -> Self {
        self.emphasized = emphasized;
        self
    }
}

/// Read-only scene snapshot projected by `KitCanvasViewport`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ViewportScene {
    pub groups: Vec<ViewportGroupItem>,
    pub edges: Vec<ViewportEdgeItem>,
    pub nodes: Vec<ViewportNodeItem>,
}

impl ViewportScene {
    pub fn is_empty(&self) -> bool {
        self.groups.is_empty() && self.edges.is_empty() && self.nodes.is_empty()
    }

    pub fn has_selection(&self) -> bool {
        self.nodes.iter().any(|n| n.selected)
    }

    pub fn selected_count(&self) -> usize {
        self.nodes.iter().filter(|n| n.selected).count()
    }

    pub fn set_selected_ids(&mut self, ids: &[String]) {
        for node in &mut self.nodes {
            node.selected = ids.iter().any(|id| id == &node.id);
        }
    }

    pub fn toggle_node_selected(&mut self, node_id: &str) -> bool {
        if let Some(node) = self.nodes.iter_mut().find(|n| n.id == node_id) {
            node.selected = !node.selected;
            return true;
        }
        false
    }

    /// World bounding box of all finite groups, nodes, and edge endpoints (`None` when empty).
    pub fn scene_bounds(&self) -> Option<WorldRect> {
        let mut acc: Option<WorldRect> = None;
        for g in &self.groups {
            if g.rect.is_finite() {
                acc = Some(acc.map_or(g.rect, |a| a.union(g.rect)));
            }
        }
        for n in &self.nodes {
            if n.rect.is_finite() {
                acc = Some(acc.map_or(n.rect, |a| a.union(n.rect)));
            }
        }
        for e in &self.edges {
            if e.from.is_finite() && e.to.is_finite() {
                let min_x = e.from.x.min(e.to.x);
                let min_y = e.from.y.min(e.to.y);
                let er = WorldRect::new(
                    min_x,
                    min_y,
                    (e.from.x.max(e.to.x) - min_x).max(0.0),
                    (e.from.y.max(e.to.y) - min_y).max(0.0),
                );
                acc = Some(acc.map_or(er, |a| a.union(er)));
            }
        }
        acc
    }

    /// World bounding box of all selected nodes (`None` when no node is selected).
    pub fn selection_bounds(&self) -> Option<WorldRect> {
        let mut acc: Option<WorldRect> = None;
        for n in self
            .nodes
            .iter()
            .filter(|n| n.selected && n.rect.is_finite())
        {
            acc = Some(acc.map_or(n.rect, |a| a.union(n.rect)));
        }
        acc
    }

    /// Topmost node containing `world_pt` (reverse draw order so frontmost card wins).
    pub fn hit_test_node(&self, world_pt: WorldPoint) -> Option<&ViewportNodeItem> {
        if !world_pt.is_finite() {
            return None;
        }
        self.nodes.iter().rev().find(|n| n.rect.contains(world_pt))
    }
}

/// Deterministic C1 benchmark scene containing nested groups, crossing edges, and long CJK + Latin labels,
/// centered around `origin`. Used identically by model precision tests, portal previews, and native UI scenarios.
pub fn sample_c1_comparison_scene(origin: WorldPoint) -> ViewportScene {
    let ox = origin.x;
    let oy = origin.y;
    let groups = vec![
        ViewportGroupItem::new(
            "grp-pipeline",
            "Feature Pipeline Cluster",
            WorldRect::new(ox - 280.0, oy - 140.0, 616.0, 280.0),
        ),
        ViewportGroupItem::new(
            "grp-nested-join",
            "Cross-Shard Join Subgraph",
            WorldRect::new(ox - 58.0, oy - 104.0, 214.0, 224.0),
        ),
    ];
    let n_ingest = ViewportNodeItem::new(
        "n-ingest",
        "Feature Ingest",
        "Kafka · Partitioned Event Stream",
        WorldRect::new(ox - 262.0, oy - 86.0, 170.0, 68.0),
    )
    .with_badge("SRC")
    .with_tone(ViewportNodeTone::Primary)
    .with_selected(true);
    let n_schema = ViewportNodeItem::new(
        "n-schema",
        "Schema Validator",
        "Fixed-point & null-contract checks",
        WorldRect::new(ox - 262.0, oy + 24.0, 170.0, 68.0),
    )
    .with_badge("CHK");
    let n_norm = ViewportNodeItem::new(
        "n-norm",
        "Cross-Region Normalize",
        "Mean/variance alignment · z-score R42",
        WorldRect::new(ox - 42.0, oy - 74.0, 182.0, 68.0),
    )
    .with_badge("OP")
    .with_selected(true);
    let n_join = ViewportNodeItem::new(
        "n-join",
        "Dual-Stream WindowJoin",
        "5m sliding window · watermark sync",
        WorldRect::new(ox - 42.0, oy + 32.0, 182.0, 68.0),
    )
    .with_badge("JOIN")
    .with_tone(ViewportNodeTone::Warning);
    let n_sink = ViewportNodeItem::new(
        "n-sink",
        "Feature Store Sink",
        "Parquet snapshots & low-latency index",
        WorldRect::new(ox + 178.0, oy - 22.0, 144.0, 72.0),
    )
    .with_badge("OUT")
    .with_tone(ViewportNodeTone::Success);

    // Crossing edges (`n_ingest -> n_join` crosses `n_schema -> n_norm`) + fan-in to `n_sink`:
    let edges = vec![
        ViewportEdgeItem::new(
            "e-ingest-norm",
            WorldPoint::new(ox - 92.0, oy - 52.0),
            WorldPoint::new(ox - 42.0, oy - 40.0),
        )
        .emphasized(true),
        ViewportEdgeItem::new(
            "e-ingest-join-cross",
            WorldPoint::new(ox - 92.0, oy - 44.0),
            WorldPoint::new(ox - 42.0, oy + 62.0),
        ),
        ViewportEdgeItem::new(
            "e-schema-norm-cross",
            WorldPoint::new(ox - 92.0, oy + 54.0),
            WorldPoint::new(ox - 42.0, oy - 32.0),
        ),
        ViewportEdgeItem::new(
            "e-schema-join",
            WorldPoint::new(ox - 92.0, oy + 62.0),
            WorldPoint::new(ox - 42.0, oy + 70.0),
        ),
        ViewportEdgeItem::new(
            "e-norm-sink",
            WorldPoint::new(ox + 140.0, oy - 40.0),
            WorldPoint::new(ox + 178.0, oy + 6.0),
        )
        .emphasized(true),
        ViewportEdgeItem::new(
            "e-join-sink",
            WorldPoint::new(ox + 140.0, oy + 66.0),
            WorldPoint::new(ox + 178.0, oy + 24.0),
        ),
    ];

    ViewportScene {
        groups,
        edges,
        nodes: vec![n_ingest, n_schema, n_norm, n_join, n_sink],
    }
}

/// Viewport commands accepted by `KitCanvasViewport::execute_command`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ViewportCommand {
    ZoomIn {
        anchor: Option<ScreenPoint>,
    },
    ZoomOut {
        anchor: Option<ScreenPoint>,
    },
    ZoomTo {
        zoom: f64,
        anchor: Option<ScreenPoint>,
    },
    PanBy {
        dx: f64,
        dy: f64,
    },
    FitAll,
    FitSelection,
    Reset,
}

/// Classification of the camera transition returned by `KitCanvasViewport`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ViewportChangeKind {
    Pan,
    AnchorZoom,
    StepZoom,
    Fit,
    FitSelection,
    Reset,
    ResetEmpty,
    NoSelection,
    ZoomAtLimit,
    ViewportCollapsed,
}

/// Explicit viewport transition result returned and emitted by `KitCanvasViewport`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ViewportChange {
    pub kind: ViewportChangeKind,
    pub camera: CanvasCameraState,
    pub anchor_world: Option<WorldPoint>,
    pub changed: bool,
    pub can_zoom_in: bool,
    pub can_zoom_out: bool,
    pub has_scene: bool,
    pub has_selection: bool,
}

/// Commands exposed by `K-044 KitGraphControls` (shared identically by mouse clicks & keyboard shortcuts).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GraphControlCommand {
    ZoomIn,
    ZoomOut,
    FitAll,
    FitSelection,
    Reset,
}

impl GraphControlCommand {
    pub const ALL: [Self; 5] = [
        Self::ZoomIn,
        Self::ZoomOut,
        Self::FitAll,
        Self::FitSelection,
        Self::Reset,
    ];

    pub const fn to_viewport_command(self) -> ViewportCommand {
        match self {
            Self::ZoomIn => ViewportCommand::ZoomIn { anchor: None },
            Self::ZoomOut => ViewportCommand::ZoomOut { anchor: None },
            Self::FitAll => ViewportCommand::FitAll,
            Self::FitSelection => ViewportCommand::FitSelection,
            Self::Reset => ViewportCommand::Reset,
        }
    }
}

/// Explicit reason why a `GraphControlCommand` was blocked.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GraphControlReject {
    Disabled,
    AtMaxZoom,
    AtMinZoom,
    NoSelection,
    TextInputFocused,
}

/// Box dimensions for `KitCanvasViewport` and `KitGraphControls`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GraphControlsMetrics {
    pub bar_height_px: u8,
    pub bar_radius_px: u8,
    pub bar_padding_px: u8,
    pub button_side_px: u8,
    pub readout_width_px: u8,
    pub viewport_radius_px: u8,
}

impl GraphControlsMetrics {
    pub const VIEWPORT_TEMPLATE: &'static str = "KitCanvasViewport";
    pub const CONTROLS_TEMPLATE: &'static str = "KitGraphControls";
    pub const DEFAULT: Self = Self {
        bar_height_px: 36,
        bar_radius_px: 10,
        bar_padding_px: 4,
        button_side_px: 28,
        readout_width_px: 52,
        viewport_radius_px: 12,
    };
}

/// Pure availability & readout model for `K-044 KitGraphControls`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GraphControlsState {
    pub zoom: f64,
    pub min_zoom: f64,
    pub max_zoom: f64,
    pub has_scene: bool,
    pub has_selection: bool,
    pub enabled: bool,
}

impl Default for GraphControlsState {
    fn default() -> Self {
        Self {
            zoom: 1.0,
            min_zoom: DEFAULT_MIN_VIEWPORT_ZOOM,
            max_zoom: DEFAULT_MAX_VIEWPORT_ZOOM,
            has_scene: true,
            has_selection: false,
            enabled: true,
        }
    }
}

impl GraphControlsState {
    pub fn sanitized(self) -> Self {
        let (lo, hi) = sanitize_zoom_bounds(self.min_zoom, self.max_zoom);
        let zoom = if self.zoom.is_finite() && self.zoom > 0.0 {
            self.zoom.clamp(lo, hi)
        } else {
            1.0_f64.clamp(lo, hi)
        };
        Self {
            zoom,
            min_zoom: lo,
            max_zoom: hi,
            ..self
        }
    }

    pub fn can_zoom_in(self) -> bool {
        let s = self.sanitized();
        s.enabled && s.zoom < s.max_zoom - ZOOM_LIMIT_EPS
    }

    pub fn can_zoom_out(self) -> bool {
        let s = self.sanitized();
        s.enabled && s.zoom > s.min_zoom + ZOOM_LIMIT_EPS
    }

    /// Empty graphs remain defined on `FitAll` (resetting the empty viewport to `default_camera`),
    /// so `FitAll` is available whenever the control bar itself is enabled.
    pub fn can_fit_all(self) -> bool {
        self.enabled
    }

    pub fn can_fit_selection(self) -> bool {
        self.enabled && self.has_selection
    }

    pub fn can_reset(self) -> bool {
        self.enabled
    }

    pub fn zoom_percent_rounded(self) -> u32 {
        let s = self.sanitized();
        (s.zoom * 100.0).round().clamp(0.0, 999_999.0) as u32
    }

    pub fn format_zoom_label(self) -> String {
        let s = self.sanitized();
        let pct = s.zoom * 100.0;
        if pct < 1.0 {
            format!("{pct:.2}%")
        } else if pct < 10.0 && (pct - pct.round()).abs() >= 0.05 {
            format!("{pct:.1}%")
        } else {
            format!("{}%", pct.round() as u32)
        }
    }

    /// Shared command gate invoked by BOTH pointer clicks and keyboard shortcuts.
    pub fn validate_command(
        self,
        cmd: GraphControlCommand,
        text_editor_focused: bool,
        from_keyboard_shortcut: bool,
    ) -> Result<GraphControlCommand, GraphControlReject> {
        if from_keyboard_shortcut && text_editor_focused {
            return Err(GraphControlReject::TextInputFocused);
        }
        if !self.enabled {
            return Err(GraphControlReject::Disabled);
        }
        match cmd {
            GraphControlCommand::ZoomIn if !self.can_zoom_in() => {
                Err(GraphControlReject::AtMaxZoom)
            }
            GraphControlCommand::ZoomOut if !self.can_zoom_out() => {
                Err(GraphControlReject::AtMinZoom)
            }
            GraphControlCommand::FitSelection if !self.can_fit_selection() => {
                Err(GraphControlReject::NoSelection)
            }
            GraphControlCommand::ZoomIn
            | GraphControlCommand::ZoomOut
            | GraphControlCommand::FitAll
            | GraphControlCommand::FitSelection
            | GraphControlCommand::Reset => Ok(cmd),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rebased_camera_stays_within_sixteenth_pixel_at_1e9_while_fixed_32k_drifts_over_64px() {
        let report = compare_rebased_vs_fixed_origin_32768();
        assert!(report.samples_tested > 500);
        assert!(
            report.rebased_max_err_lpx <= 1.0 / 16.0,
            "Rebased f32 draw path exceeded 1/16 lpx (0.0625 px): {}",
            report.rebased_max_err_lpx
        );
        assert!(
            report.rebased_max_err_at_1e9_1x_lpx <= 1.0 / 64.0,
            "Rebased f32 draw path at ±10^9 @ 1x should be near sub-centipixel, got {}",
            report.rebased_max_err_at_1e9_1x_lpx
        );
        assert!(
            report.fixed_32k_err_at_1e9_1x_lpx >= 32.0,
            "Fixed LOCAL_ORIGIN=32768 at ±10^9 @ 1x must demonstrate severe f32 ULP drift (>=32px), got {}",
            report.fixed_32k_err_at_1e9_1x_lpx
        );
        assert!(
            report.fixed_32k_max_err_lpx >= 1024.0,
            "Fixed LOCAL_ORIGIN=32768 at 64x zoom & ±10^9 must exceed 1024px drift, got {}",
            report.fixed_32k_max_err_lpx
        );
        assert!(
            report.rebased_anchor_zoom_max_world_drift < 1e-6,
            "Corner & center anchor zoom world drift in screen lpx must stay < 1e-6, got {}",
            report.rebased_anchor_zoom_max_world_drift
        );
    }

    #[test]
    fn degenerate_zero_viewport_empty_selection_and_extreme_zooms_never_produce_non_finite_matrices(
    ) {
        for bad_view in [
            ScreenRect::new(0.0, 0.0, 0.0, 0.0),
            ScreenRect::new(f64::NAN, f64::INFINITY, -50.0, 0.0),
        ] {
            for bad_state in [
                CanvasCameraState::new(0.0, 0.0, 0.0),
                CanvasCameraState::new(f64::NAN, f64::NEG_INFINITY, -1.0),
                CanvasCameraState::new(1e12, -1e12, MIN_ENGINE_ZOOM * 0.001),
            ] {
                let cam = RebasedCanvasCamera::new(bad_view, bad_state);
                assert!(cam.matrix_f32().iter().all(|v| v.is_finite()));
                let zoomed = cam.zoom_about(ScreenPoint::new(0.0, 0.0), 0.0, 0.0, -5.0);
                assert!(zoomed.matrix_f32().iter().all(|v| v.is_finite()));
            }
            let (fit_empty, kind_empty) = RebasedCanvasCamera::fit_bounds(
                bad_view,
                None,
                ViewportInsets::default(),
                DEFAULT_MIN_VIEWPORT_ZOOM,
                DEFAULT_MAX_VIEWPORT_ZOOM,
                CanvasCameraState::default(),
            );
            assert_eq!(kind_empty, ViewportChangeKind::ResetEmpty);
            assert!(fit_empty.matrix_f32().iter().all(|v| v.is_finite()));

            let scene = sample_c1_comparison_scene(WorldPoint::ZERO);
            let (fit_collapsed, kind_collapsed) = RebasedCanvasCamera::fit_bounds(
                bad_view,
                scene.scene_bounds(),
                ViewportInsets::default(),
                DEFAULT_MIN_VIEWPORT_ZOOM,
                DEFAULT_MAX_VIEWPORT_ZOOM,
                CanvasCameraState::default(),
            );
            assert_eq!(kind_collapsed, ViewportChangeKind::ViewportCollapsed);
            assert!(fit_collapsed.matrix_f32().iter().all(|v| v.is_finite()));
        }
    }

    #[test]
    fn graph_controls_state_gates_bounds_empty_selection_and_text_input_shortcuts() {
        let mut st = GraphControlsState {
            zoom: DEFAULT_MAX_VIEWPORT_ZOOM,
            min_zoom: DEFAULT_MIN_VIEWPORT_ZOOM,
            max_zoom: DEFAULT_MAX_VIEWPORT_ZOOM,
            has_scene: true,
            has_selection: false,
            enabled: true,
        };
        assert_eq!(st.format_zoom_label(), "400%");
        assert!(!st.can_zoom_in());
        assert!(st.can_zoom_out());
        assert!(!st.can_fit_selection());
        assert_eq!(
            st.validate_command(GraphControlCommand::ZoomIn, false, false),
            Err(GraphControlReject::AtMaxZoom)
        );
        assert_eq!(
            st.validate_command(GraphControlCommand::FitSelection, false, true),
            Err(GraphControlReject::NoSelection)
        );

        st.zoom = DEFAULT_MIN_VIEWPORT_ZOOM;
        st.has_selection = true;
        assert_eq!(st.format_zoom_label(), "10%");
        assert!(st.can_zoom_in());
        assert!(!st.can_zoom_out());
        assert_eq!(
            st.validate_command(GraphControlCommand::ZoomOut, false, false),
            Err(GraphControlReject::AtMinZoom)
        );
        // When a text input is focused, keyboard +/-/0/f/s shortcuts must be rejected,
        // while explicit mouse clicks on the toolbar buttons remain permitted!
        assert_eq!(
            st.validate_command(GraphControlCommand::ZoomIn, true, true),
            Err(GraphControlReject::TextInputFocused)
        );
        assert_eq!(
            st.validate_command(GraphControlCommand::ZoomIn, true, false),
            Ok(GraphControlCommand::ZoomIn)
        );
    }
}
