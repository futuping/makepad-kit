//! Read-only 2D canvas projection & power-of-two rebased camera viewport
//! (`K-041 KitCanvasViewport`, `features = ["graph"]`, initial stability: Experimental).
//!
//! Built on `makepad-kit-model`'s power-of-two locally rebased camera (`RebasedCanvasCamera`,
//! aligned with locked upstream `makepad-canvas` `Camera` and keeping `f32` GPU draw-path drift
//! `<= 1/16 lpx` out to `±10^9` world units across zooms `2^-16..=2^6` without pulling
//! `makepad-flowgraph`'s `publish = false` editor dependencies).
//!
//! Draws inline inside a hardware-clipped inner turtle while resolving post-layout window
//! coordinates (`resolved_area_rect`), so 4-corner cursor anchor zoom, nested `SplitPane`/`DockLayout`
//! panels, and centered/scrolled Web portal stages maintain exact 1:1 hit-vs-draw alignment.
use crate::{components::host::resolved_area_rect, makepad_widgets::*, navigation};
pub use makepad_kit_model::{
    adaptive_grid_step, compare_rebased_vs_fixed_origin_32768, sample_c1_comparison_scene,
    CameraComparisonReport, CanvasCameraState, FixedOrigin32kCamera, GraphControlsMetrics,
    RebasedCanvasCamera, ScreenPoint, ScreenRect, ViewportChange, ViewportChangeKind,
    ViewportCommand, ViewportEdgeItem, ViewportGroupItem, ViewportInsets, ViewportNodeItem,
    ViewportNodeTone, ViewportScene, WorldPoint, WorldRect, DEFAULT_MAX_VIEWPORT_ZOOM,
    DEFAULT_MIN_VIEWPORT_ZOOM, DEFAULT_ZOOM_STEP_FACTOR, MAX_ENGINE_ZOOM, MIN_ENGINE_ZOOM,
};

const METRICS: GraphControlsMetrics = GraphControlsMetrics::DEFAULT;

#[derive(Clone, Debug, PartialEq, Default)]
pub enum KitCanvasViewportAction {
    #[default]
    None,
    ViewportChanged(ViewportChange),
    NodeClicked(String),
}

script_mod! {
    use mod.prelude.widgets_internal.*
    use mod.widgets.*
    let p = mod.kit.palette

    mod.kit.DrawKitCanvasSurfaceBase = #(DrawKitCanvasSurface::script_component(vm))
    set_type_default() do #(DrawKitCanvasSurface::script_shader(vm)){
        ..mod.draw.DrawQuad
    }

    mod.kit.DrawKitCanvasBoxBase = #(DrawKitCanvasBox::script_component(vm))
    set_type_default() do #(DrawKitCanvasBox::script_shader(vm)){
        ..mod.draw.DrawQuad
    }

    mod.kit.DrawKitCanvasSegmentBase = #(DrawKitCanvasSegment::script_component(vm))
    set_type_default() do #(DrawKitCanvasSegment::script_shader(vm)){
        ..mod.draw.DrawQuad
    }

    mod.kit.KitCanvasViewportBase = #(KitCanvasViewport::register_widget(vm))
    mod.kit.KitCanvasViewport = set_type_default() do mod.kit.KitCanvasViewportBase{
        width: Fill
        height: 320.0
        clip_x: false
        clip_y: false
        visible: true
        enabled: true
        pan_on_drag: true
        wheel_pan_enabled: true
        interactive_node_click: true
        min_zoom: #(DEFAULT_MIN_VIEWPORT_ZOOM)
        max_zoom: #(DEFAULT_MAX_VIEWPORT_ZOOM)
        zoom_step: #(DEFAULT_ZOOM_STEP_FACTOR)
        fit_padding: 24.0
        a11y_name: "Canvas viewport"

        draw_surface +: {
            radius: #(METRICS.viewport_radius_px as f32)
            bg_color: uniform(p.surface)
            disabled_bg: uniform(p.input_disabled_bg)
            dot_color: uniform(p.border)
            stroke_color: uniform(p.border)
            focus_stroke: uniform(p.ring)
            halo_color: uniform(p.halo)

            vertex: fn() {
                self.vertex_pos = self.clip_and_transform_vertex(
                    self.rect_pos - vec2(3.0, 3.0),
                    self.rect_size + vec2(6.0, 6.0)
                )
            }

            pixel: fn() {
                let q = self.pos * (self.rect_size + vec2(6.0, 6.0)) - vec2(3.0, 3.0)
                let dpi = max(self.draw_pass.dpi_factor, 1.0)
                let origin = self.rect_pos + self.draw_list.view_shift
                let lo = floor(origin * dpi + vec2(0.5)) / dpi - origin
                let hi = floor((origin + self.rect_size) * dpi + vec2(0.5)) / dpi - origin
                let r = min(self.radius, min(hi.x - lo.x, hi.y - lo.y) * 0.5)
                let d = abs(q - (lo + hi) * 0.5) - (hi - lo) * 0.5 + vec2(r)
                let dist = length(max(d, vec2(0.0))) + min(max(d.x, d.y), 0.0) - r

                let outside = clamp(0.5 - dist * dpi, 0.0, 1.0)
                let inside = clamp(0.5 - (dist + 1.0) * dpi, 0.0, 1.0)
                let halo = clamp(0.5 - (dist - 3.0) * dpi, 0.0, 1.0) - outside

                var bg = mix(self.bg_color, self.disabled_bg, self.disabled)
                if self.grid_step > 4.0 {
                    let g = q - vec2(self.grid_phase_x, self.grid_phase_y)
                    let cell = g - floor(g / self.grid_step + vec2(0.5)) * self.grid_step
                    let dot_cov = clamp((1.15 - length(cell)) * dpi, 0.0, 1.0) * 0.85
                    bg = mix(bg, self.dot_color, dot_cov * (1.0 - 0.5 * self.disabled))
                }

                let stroke = mix(self.stroke_color, self.focus_stroke, self.focus)
                return Pal.premul(bg) * inside
                    + Pal.premul(stroke) * (outside - inside)
                    + Pal.premul(self.halo_color) * halo * self.focus
            }
        }

        draw_box +: {
            fill_color: #x00000000
            stroke_color: #x00000000
            accent_color: #x00000000
            radius: 10.0
            border_width: 1.0
            has_accent: 0.0

            pixel: fn() {
                let q = self.pos * self.rect_size
                let dpi = max(self.draw_pass.dpi_factor, 1.0)
                let half = self.rect_size * 0.5
                let r = min(self.radius, min(half.x, half.y))
                let d = abs(q - half) - half + vec2(r)
                let dist = length(max(d, vec2(0.0))) + min(max(d.x, d.y), 0.0) - r
                let bw = max(self.border_width, 1.0 / dpi)

                let out_cov = clamp(0.5 - dist * dpi, 0.0, 1.0)
                let in_cov = clamp(0.5 - (dist + bw) * dpi, 0.0, 1.0)

                var body = Pal.premul(self.fill_color) * in_cov
                if self.has_accent > 0.5 {
                    let bar_w = min(3.5, self.rect_size.x * 0.25)
                    let bar_cov = clamp((bar_w - q.x) * dpi, 0.0, 1.0) * in_cov
                    body = body * (1.0 - bar_cov) + Pal.premul(self.accent_color) * bar_cov
                }
                return body + Pal.premul(self.stroke_color) * (out_cov - in_cov)
            }
        }

        draw_segment +: {
            line_color: p.muted

            pixel: fn() {
                let q = self.pos * self.rect_size
                let dpi = max(self.draw_pass.dpi_factor, 1.0)
                let a = vec2(self.ax, self.ay)
                let b = vec2(self.bx, self.by)
                let ab = b - a
                let len_sq = max(dot(ab, ab), 0.0001)
                let t = clamp(dot(q - a, ab) / len_sq, 0.0, 1.0)
                let proj = a + ab * t
                let dist = length(q - proj) - self.half_width
                let cov = clamp(0.5 - dist * dpi, 0.0, 1.0)
                return Pal.premul(self.line_color) * cov
            }
        }

        draw_group_text +: {
            ink_centered: false
            color_dither: 0.0
            color: p.muted
            max_lines: 1
            text_overflow: TextOverflow.Ellipsis
            text_style: mod.kit.medium{
                font_size: 9.0
                line_spacing: 1.1
            }
        }

        draw_node_title +: {
            ink_centered: false
            color_dither: 0.0
            color: p.foreground
            max_lines: 1
            text_overflow: TextOverflow.Ellipsis
            text_style: mod.kit.semibold{
                font_size: 10.0
                line_spacing: 1.15
            }
        }

        draw_node_sub +: {
            ink_centered: false
            color_dither: 0.0
            color: p.muted
            max_lines: 1
            text_overflow: TextOverflow.Ellipsis
            text_style: mod.kit.regular{
                font_size: 8.75
                line_spacing: 1.15
            }
        }

        draw_badge_text +: {
            ink_centered: false
            color_dither: 0.0
            color: p.secondary_ink
            max_lines: 1
            text_overflow: TextOverflow.Ellipsis
            text_style: mod.kit.semibold{
                font_size: 7.75
                line_spacing: 1.0
            }
        }

        card_bg: p.card
        card_stroke: p.card_stroke
        selected_stroke: p.foreground
        group_bg: p.secondary
        group_stroke: p.border
        edge_muted: p.muted
        edge_active: p.foreground
        badge_bg: p.secondary
        primary_accent: p.info_ink
        success_accent: p.success_ink
        warning_accent: p.warning_ink
        ink_foreground: p.foreground
        ink_muted: p.muted
    }
}

#[derive(Script, ScriptHook)]
#[repr(C)]
pub struct DrawKitCanvasSurface {
    #[deref]
    draw_super: DrawQuad,
    #[live(12.0)]
    pub radius: f32,
    #[live]
    pub focus: f32,
    #[live]
    pub disabled: f32,
    #[live(24.0)]
    pub grid_step: f32,
    #[live]
    pub grid_phase_x: f32,
    #[live]
    pub grid_phase_y: f32,
}

#[derive(Script, ScriptHook)]
#[repr(C)]
pub struct DrawKitCanvasBox {
    #[deref]
    draw_super: DrawQuad,
    #[live]
    pub fill_color: Vec4f,
    #[live]
    pub stroke_color: Vec4f,
    #[live]
    pub accent_color: Vec4f,
    #[live(10.0)]
    pub radius: f32,
    #[live(1.0)]
    pub border_width: f32,
    #[live]
    pub has_accent: f32,
}

#[derive(Script, ScriptHook)]
#[repr(C)]
pub struct DrawKitCanvasSegment {
    #[deref]
    draw_super: DrawQuad,
    #[live]
    pub line_color: Vec4f,
    #[live]
    pub ax: f32,
    #[live]
    pub ay: f32,
    #[live]
    pub bx: f32,
    #[live]
    pub by: f32,
    #[live(0.8)]
    pub half_width: f32,
}

#[derive(Clone, Copy, Debug)]
struct ActivePanDrag {
    start_abs: Vec2d,
    start_camera: CanvasCameraState,
    moved: bool,
}

fn truncate_canvas_line(
    cx: &mut Cx,
    draw_text: &mut DrawText,
    full_text: &str,
    max_width_px: f64,
) -> String {
    if full_text.is_empty() || max_width_px <= 4.0 {
        return String::new();
    }
    let scale = draw_text.font_scale.max(0.0001) as f64;
    let full_laid = draw_text.layout(cx, 0.0, 0.0, None, false, Align::default(), full_text);
    if (full_laid.size_in_lpxs.width as f64) * scale <= max_width_px + 0.5 {
        return full_text.to_owned();
    }
    let ell = "…";
    let ell_laid = draw_text.layout(cx, 0.0, 0.0, None, false, Align::default(), ell);
    let ell_w = (ell_laid.size_in_lpxs.width as f64) * scale;
    if max_width_px <= ell_w + 2.0 {
        return ell.to_owned();
    }
    let chars: Vec<char> = full_text.chars().collect();
    let mut lo = 0usize;
    let mut hi = chars.len();
    while lo < hi {
        let mid = (lo + hi).div_ceil(2);
        let mut candidate: String = chars[..mid].iter().collect();
        candidate.push('…');
        let claid = draw_text.layout(cx, 0.0, 0.0, None, false, Align::default(), &candidate);
        if (claid.size_in_lpxs.width as f64) * scale <= max_width_px + 0.5 {
            lo = mid;
        } else {
            hi = mid - 1;
        }
    }
    let mut out: String = chars[..lo].iter().collect();
    out.push('…');
    out
}

#[derive(Script, Widget)]
pub struct KitCanvasViewport {
    #[uid]
    uid: WidgetUid,
    #[source]
    source: ScriptObjectRef,
    #[walk]
    walk: Walk,
    #[layout]
    layout: Layout,

    #[redraw]
    #[live]
    draw_surface: DrawKitCanvasSurface,
    #[live]
    draw_box: DrawKitCanvasBox,
    #[live]
    draw_segment: DrawKitCanvasSegment,
    #[live]
    draw_group_text: DrawText,
    #[live]
    draw_node_title: DrawText,
    #[live]
    draw_node_sub: DrawText,
    #[live]
    draw_badge_text: DrawText,
    #[live]
    card_bg: Vec4f,
    #[live]
    card_stroke: Vec4f,
    #[live]
    selected_stroke: Vec4f,
    #[live]
    group_bg: Vec4f,
    #[live]
    group_stroke: Vec4f,
    #[live]
    edge_muted: Vec4f,
    #[live]
    edge_active: Vec4f,
    #[live]
    badge_bg: Vec4f,
    #[live]
    primary_accent: Vec4f,
    #[live]
    success_accent: Vec4f,
    #[live]
    warning_accent: Vec4f,
    #[live]
    ink_foreground: Vec4f,
    #[live]
    ink_muted: Vec4f,

    #[live(true)]
    #[visible]
    pub visible: bool,
    #[live(true)]
    pub enabled: bool,
    #[live(true)]
    pub pan_on_drag: bool,
    #[live(true)]
    pub wheel_pan_enabled: bool,
    #[live(false)]
    pub wheel_pan_only_when_focused: bool,
    #[live(true)]
    pub interactive_node_click: bool,
    #[live(0.10)]
    pub min_zoom: f64,
    #[live(4.00)]
    pub max_zoom: f64,
    #[live(1.25)]
    pub zoom_step: f64,
    #[live(24.0)]
    pub fit_padding: f64,
    #[live]
    pub a11y_name: ArcStringMut,

    #[rust]
    viewport_area: Area,
    #[rust]
    last_turtle_rect: Rect,
    #[rust]
    camera_state: CanvasCameraState,
    #[rust]
    default_camera: CanvasCameraState,
    #[rust]
    scene: ViewportScene,
    #[rust]
    pan_drag: Option<ActivePanDrag>,
    #[rust]
    space_held: bool,
    #[rust]
    last_matrix_finite: bool,
    #[rust]
    size_override: Option<(f64, f64)>,

    #[rust]
    seeded: bool,
    #[rust]
    runtime_visible: bool,
    #[rust]
    runtime_enabled: bool,
    #[rust]
    runtime_wheel_pan_only_when_focused: bool,
    #[rust]
    runtime_min_zoom: f64,
    #[rust]
    runtime_max_zoom: f64,
}

impl ScriptHook for KitCanvasViewport {
    fn on_after_apply(
        &mut self,
        _vm: &mut ScriptVm,
        apply: &Apply,
        _scope: &mut Scope,
        _value: ScriptValue,
    ) {
        if !self.seeded {
            self.seeded = true;
            self.runtime_visible = self.visible;
            self.runtime_enabled = self.enabled;
            self.runtime_wheel_pan_only_when_focused = self.wheel_pan_only_when_focused;
            self.runtime_min_zoom = self.min_zoom;
            self.runtime_max_zoom = self.max_zoom;
            self.default_camera =
                CanvasCameraState::default().sanitized(self.min_zoom, self.max_zoom);
            self.camera_state = self.default_camera;
            self.last_matrix_finite = true;
        } else if apply.is_reload() {
            self.visible = self.runtime_visible;
            self.enabled = self.runtime_enabled;
            self.wheel_pan_only_when_focused = self.runtime_wheel_pan_only_when_focused;
            self.min_zoom = self.runtime_min_zoom;
            self.max_zoom = self.runtime_max_zoom;
            self.camera_state = self.camera_state.sanitized(self.min_zoom, self.max_zoom);
        } else {
            self.runtime_visible = self.visible;
            self.runtime_enabled = self.enabled;
            self.runtime_wheel_pan_only_when_focused = self.wheel_pan_only_when_focused;
            self.runtime_min_zoom = self.min_zoom;
            self.runtime_max_zoom = self.max_zoom;
            self.camera_state = self.camera_state.sanitized(self.min_zoom, self.max_zoom);
        }
    }
}

impl KitCanvasViewport {
    pub fn area(&self) -> Area {
        self.draw_surface.area()
    }

    pub fn viewport_area(&self) -> Area {
        if !self.viewport_area.is_empty() {
            self.viewport_area
        } else {
            self.draw_surface.area()
        }
    }

    pub fn enabled(&self) -> bool {
        self.enabled
    }

    pub fn set_disabled(&mut self, cx: &mut Cx, disabled: bool) {
        let next = !disabled;
        self.runtime_enabled = next;
        if self.enabled != next {
            self.enabled = next;
            if disabled {
                self.pan_drag = None;
            }
            self.draw_surface.redraw(cx);
        }
    }

    pub fn set_zoom_bounds(&mut self, cx: &mut Cx, min_zoom: f64, max_zoom: f64) {
        let safe = CanvasCameraState::new(0.0, 0.0, 1.0).sanitized(min_zoom, max_zoom);
        let _ = safe;
        self.min_zoom = min_zoom.clamp(MIN_ENGINE_ZOOM, MAX_ENGINE_ZOOM);
        self.max_zoom = max_zoom.clamp(self.min_zoom, MAX_ENGINE_ZOOM);
        self.runtime_min_zoom = self.min_zoom;
        self.runtime_max_zoom = self.max_zoom;
        self.camera_state = self.camera_state.sanitized(self.min_zoom, self.max_zoom);
        self.default_camera = self.default_camera.sanitized(self.min_zoom, self.max_zoom);
        self.draw_surface.redraw(cx);
    }

    pub fn camera_state(&self) -> CanvasCameraState {
        self.camera_state
    }

    pub fn default_camera(&self) -> CanvasCameraState {
        self.default_camera
    }

    /// Programmatically sets the default reset camera without emitting user actions.
    pub fn set_default_camera(&mut self, default_camera: CanvasCameraState) {
        self.default_camera = default_camera.sanitized(self.min_zoom, self.max_zoom);
    }

    /// Programmatically updates camera state (`Echoes: 0` — emits zero `ViewportChanged` actions).
    pub fn set_camera(&mut self, cx: &mut Cx, state: CanvasCameraState) {
        let next = state.sanitized(self.min_zoom, self.max_zoom);
        self.pan_drag = None;
        if self.camera_state != next {
            self.camera_state = next;
            self.draw_surface.redraw(cx);
        }
    }

    /// Programmatically sets the projected read-only scene (`Echoes: 0`).
    pub fn set_scene(&mut self, cx: &mut Cx, scene: ViewportScene) {
        self.scene = scene;
        self.draw_surface.redraw(cx);
    }

    pub fn scene(&self) -> &ViewportScene {
        &self.scene
    }

    /// Programmatically updates selected node IDs (`Echoes: 0`).
    pub fn set_selected_ids(&mut self, cx: &mut Cx, ids: &[String]) {
        self.scene.set_selected_ids(ids);
        self.draw_surface.redraw(cx);
    }

    pub fn last_matrix_is_finite(&self) -> bool {
        self.last_matrix_finite
    }

    pub fn set_size_override(&mut self, cx: &mut Cx, size: Option<(f64, f64)>) {
        if self.size_override != size {
            self.size_override = size;
            self.draw_surface.redraw(cx);
        }
    }

    /// Resolves the live post-layout window-space `ScreenRect` of the canvas viewport,
    /// accounting for any enclosing `Align` centering and `ScrollYView` `view_shift`.
    pub fn live_screen_rect(&self, cx: &Cx) -> ScreenRect {
        let rect = resolved_area_rect(cx, self.viewport_area)
            .or_else(|| resolved_area_rect(cx, self.draw_surface.area()))
            .unwrap_or(self.last_turtle_rect);
        ScreenRect::new(rect.pos.x, rect.pos.y, rect.size.x, rect.size.y)
    }

    pub fn live_camera(&self, cx: &Cx) -> RebasedCanvasCamera {
        RebasedCanvasCamera::new(self.live_screen_rect(cx), self.camera_state)
    }

    pub fn world_at_screen(&self, cx: &Cx, pt: ScreenPoint) -> WorldPoint {
        self.live_camera(cx).world_at(pt)
    }

    pub fn screen_at_world(&self, cx: &Cx, world: WorldPoint) -> ScreenPoint {
        self.live_camera(cx).screen_at(world)
    }

    /// Screen rectangle where node `node_id` is currently drawn (`None` if missing).
    pub fn node_screen_rect(&self, cx: &Cx, node_id: &str) -> Option<ScreenRect> {
        let node = self.scene.nodes.iter().find(|n| n.id == node_id)?;
        let cam = self.live_camera(cx);
        let tl = cam.drawn_screen_via_f32(WorldPoint::new(node.rect.x, node.rect.y));
        let br = cam.drawn_screen_via_f32(WorldPoint::new(
            node.rect.x + node.rect.w,
            node.rect.y + node.rect.h,
        ));
        Some(ScreenRect::new(
            tl.x,
            tl.y,
            (br.x - tl.x).max(0.0),
            (br.y - tl.y).max(0.0),
        ))
    }

    fn build_change(
        &self,
        kind: ViewportChangeKind,
        prev: CanvasCameraState,
        anchor_world: Option<WorldPoint>,
    ) -> ViewportChange {
        let ctrl = makepad_kit_model::GraphControlsState {
            zoom: self.camera_state.zoom,
            min_zoom: self.min_zoom,
            max_zoom: self.max_zoom,
            has_scene: !self.scene.is_empty(),
            has_selection: self.scene.has_selection(),
            enabled: self.enabled,
        };
        ViewportChange {
            kind,
            camera: self.camera_state,
            anchor_world,
            changed: self.camera_state != prev,
            can_zoom_in: ctrl.can_zoom_in(),
            can_zoom_out: ctrl.can_zoom_out(),
            has_scene: !self.scene.is_empty(),
            has_selection: self.scene.has_selection(),
        }
    }

    /// Executes a viewport command without emitting a widget action (returns the transition explicitly).
    pub fn execute_command(&mut self, cx: &mut Cx, cmd: ViewportCommand) -> ViewportChange {
        let prev = self.camera_state;
        let view = self.live_screen_rect(cx);
        let cam = RebasedCanvasCamera::new(view, self.camera_state);
        let step = if self.zoom_step.is_finite() && self.zoom_step > 1.01 {
            self.zoom_step
        } else {
            DEFAULT_ZOOM_STEP_FACTOR
        };
        let insets = ViewportInsets::uniform(self.fit_padding);

        let (next_cam, kind, anchor_world) = match cmd {
            ViewportCommand::ZoomIn { anchor } => {
                let target_pt = anchor.unwrap_or_else(|| view.center());
                let w0 = cam.world_at(target_pt);
                if self.camera_state.zoom >= self.max_zoom - makepad_kit_model::ZOOM_LIMIT_EPS {
                    (cam, ViewportChangeKind::ZoomAtLimit, Some(w0))
                } else {
                    let zoomed = cam.zoom_about(
                        target_pt,
                        self.camera_state.zoom * step,
                        self.min_zoom,
                        self.max_zoom,
                    );
                    let k = if anchor.is_some() {
                        ViewportChangeKind::AnchorZoom
                    } else {
                        ViewportChangeKind::StepZoom
                    };
                    (zoomed, k, Some(w0))
                }
            }
            ViewportCommand::ZoomOut { anchor } => {
                let target_pt = anchor.unwrap_or_else(|| view.center());
                let w0 = cam.world_at(target_pt);
                if self.camera_state.zoom <= self.min_zoom + makepad_kit_model::ZOOM_LIMIT_EPS {
                    (cam, ViewportChangeKind::ZoomAtLimit, Some(w0))
                } else {
                    let zoomed = cam.zoom_about(
                        target_pt,
                        self.camera_state.zoom / step,
                        self.min_zoom,
                        self.max_zoom,
                    );
                    let k = if anchor.is_some() {
                        ViewportChangeKind::AnchorZoom
                    } else {
                        ViewportChangeKind::StepZoom
                    };
                    (zoomed, k, Some(w0))
                }
            }
            ViewportCommand::ZoomTo { zoom, anchor } => {
                let target_pt = anchor.unwrap_or_else(|| view.center());
                let w0 = cam.world_at(target_pt);
                let zoomed = cam.zoom_about(target_pt, zoom, self.min_zoom, self.max_zoom);
                (zoomed, ViewportChangeKind::AnchorZoom, Some(w0))
            }
            ViewportCommand::PanBy { dx, dy } => {
                (cam.pan_by(dx, dy), ViewportChangeKind::Pan, None)
            }
            ViewportCommand::FitAll => {
                let (fitted, k) = RebasedCanvasCamera::fit_bounds(
                    view,
                    self.scene.scene_bounds(),
                    insets,
                    self.min_zoom,
                    self.max_zoom,
                    self.default_camera,
                );
                (fitted, k, None)
            }
            ViewportCommand::FitSelection => {
                if let Some(sel_bounds) = self.scene.selection_bounds() {
                    let (fitted, k) = RebasedCanvasCamera::fit_bounds(
                        view,
                        Some(sel_bounds),
                        insets,
                        self.min_zoom,
                        self.max_zoom,
                        self.default_camera,
                    );
                    let final_k = if k == ViewportChangeKind::Fit {
                        ViewportChangeKind::FitSelection
                    } else {
                        k
                    };
                    (fitted, final_k, None)
                } else {
                    (cam, ViewportChangeKind::NoSelection, None)
                }
            }
            ViewportCommand::Reset => {
                let reset_cam = RebasedCanvasCamera::new(
                    view,
                    self.default_camera.sanitized(self.min_zoom, self.max_zoom),
                );
                let k = if self.scene.is_empty() {
                    ViewportChangeKind::ResetEmpty
                } else {
                    ViewportChangeKind::Reset
                };
                (reset_cam, k, None)
            }
        };

        self.last_matrix_finite = next_cam.matrix_f32().iter().all(|v| v.is_finite());
        self.camera_state = next_cam.state();
        self.draw_surface.redraw(cx);
        self.build_change(kind, prev, anchor_world)
    }

    /// Executes a command and emits `KitCanvasViewportAction::ViewportChanged`.
    pub fn apply_command_and_emit(&mut self, cx: &mut Cx, cmd: ViewportCommand) -> ViewportChange {
        let change = self.execute_command(cx, cmd);
        cx.widget_action(self.uid, KitCanvasViewportAction::ViewportChanged(change));
        change
    }

    pub fn controls_state(&self) -> makepad_kit_model::GraphControlsState {
        makepad_kit_model::GraphControlsState {
            zoom: self.camera_state.zoom,
            min_zoom: self.min_zoom,
            max_zoom: self.max_zoom,
            has_scene: !self.scene.is_empty(),
            has_selection: self.scene.has_selection(),
            enabled: self.enabled,
        }
    }

    fn draw_cubic_edge(
        &mut self,
        cx: &mut Cx2d,
        p0: Vec2d,
        p3: Vec2d,
        color: Vec4f,
        half_width: f32,
        clip_rect: ScreenRect,
    ) {
        let dx = (p3.x - p0.x).abs();
        let ctrl = (dx * 0.48).clamp(24.0, 140.0);
        let p1 = dvec2(p0.x + ctrl, p0.y);
        let p2 = dvec2(p3.x - ctrl, p3.y);

        let min_x = p0.x.min(p1.x).min(p2.x).min(p3.x) - 6.0;
        let max_x = p0.x.max(p1.x).max(p2.x).max(p3.x) + 6.0;
        let min_y = p0.y.min(p1.y).min(p2.y).min(p3.y) - 6.0;
        let max_y = p0.y.max(p1.y).max(p2.y).max(p3.y) + 6.0;
        let edge_box = ScreenRect::new(
            min_x,
            min_y,
            (max_x - min_x).max(1.0),
            (max_y - min_y).max(1.0),
        );
        if !edge_box.intersects(clip_rect) {
            return;
        }

        let steps = 12usize;
        let mut prev = p0;
        self.draw_segment.line_color = color;
        self.draw_segment.half_width = half_width;
        let pad = (half_width as f64) + 2.0;

        for i in 1..=steps {
            let t = i as f64 / steps as f64;
            let u = 1.0 - t;
            let cur = dvec2(
                u * u * u * p0.x
                    + 3.0 * u * u * t * p1.x
                    + 3.0 * u * t * t * p2.x
                    + t * t * t * p3.x,
                u * u * u * p0.y
                    + 3.0 * u * u * t * p1.y
                    + 3.0 * u * t * t * p2.y
                    + t * t * t * p3.y,
            );
            let rx0 = prev.x.min(cur.x) - pad;
            let ry0 = prev.y.min(cur.y) - pad;
            let rw = (prev.x.max(cur.x) - prev.x.min(cur.x)) + pad * 2.0;
            let rh = (prev.y.max(cur.y) - prev.y.min(cur.y)) + pad * 2.0;
            self.draw_segment.ax = (prev.x - rx0) as f32;
            self.draw_segment.ay = (prev.y - ry0) as f32;
            self.draw_segment.bx = (cur.x - rx0) as f32;
            self.draw_segment.by = (cur.y - ry0) as f32;
            self.draw_segment.draw_abs(
                cx,
                Rect {
                    pos: dvec2(rx0, ry0),
                    size: dvec2(rw, rh),
                },
            );
            prev = cur;
        }

        // Terminal port dots at endpoints:
        let dot_r = (half_width as f64 * 2.2).clamp(2.2, 4.5);
        self.draw_box.fill_color = color;
        self.draw_box.stroke_color = color;
        self.draw_box.radius = dot_r as f32;
        self.draw_box.border_width = 0.0;
        self.draw_box.has_accent = 0.0;
        for pt in [p0, p3] {
            self.draw_box.draw_abs(
                cx,
                Rect {
                    pos: dvec2(pt.x - dot_r, pt.y - dot_r),
                    size: dvec2(dot_r * 2.0, dot_r * 2.0),
                },
            );
        }
    }
}

impl Widget for KitCanvasViewport {
    fn semantics(&self, _cx: &Cx, node: &mut a11y_tree::Node) {
        node.role = a11y_tree::Role::Group;
        node.name.clear();
        let label = self.a11y_name.as_ref();
        if label.is_empty() {
            node.name.push_str("Canvas viewport");
        } else {
            node.name.push_str(label);
        }
        let pct = (self.camera_state.zoom * 100.0).round() as u32;
        node.value = format!(
            "Zoom {pct}% · Nodes {} · Selected {}",
            self.scene.nodes.len(),
            self.scene.selected_count()
        );
        if !self.enabled {
            node.states.insert(a11y_tree::States::DISABLED);
        }
    }

    fn handle_event(&mut self, cx: &mut Cx, event: &Event, _scope: &mut Scope) {
        if !self.visible {
            return;
        }

        match event {
            Event::KeyFocus(kf) => {
                let area = self.draw_surface.area();
                if kf.prev == area || kf.focus == area {
                    let show_ring =
                        self.enabled && kf.focus == area && navigation::is_keyboard_modality(cx);
                    self.draw_surface.focus = if show_ring { 1.0 } else { 0.0 };
                    self.draw_surface.redraw(cx);
                }
            }
            Event::KeyDown(ke) if self.enabled => {
                let pass_id = crate::components::host::pass_id_for_area(cx, self.area());
                if !navigation::window_receives_keys(cx, pass_id) {
                    return;
                }
                if ke.key_code == KeyCode::Space && !navigation::is_text_editor_focused(cx) {
                    self.space_held = true;
                }
                if ke.key_code == KeyCode::Escape {
                    if let Some(drag) = self.pan_drag.take() {
                        let prev = self.camera_state;
                        self.camera_state = drag.start_camera;
                        self.draw_surface.redraw(cx);
                        let change = self.build_change(ViewportChangeKind::Pan, prev, None);
                        cx.widget_action(
                            self.uid,
                            KitCanvasViewportAction::ViewportChanged(change),
                        );
                        return;
                    }
                }
                if !self.draw_surface.area().is_empty()
                    && cx.has_key_focus(self.draw_surface.area())
                    && !navigation::is_text_editor_focused(cx)
                {
                    let step_pan = if ke.modifiers.shift { 64.0 } else { 20.0 };
                    match ke.key_code {
                        KeyCode::ArrowLeft => {
                            self.apply_command_and_emit(
                                cx,
                                ViewportCommand::PanBy {
                                    dx: step_pan,
                                    dy: 0.0,
                                },
                            );
                        }
                        KeyCode::ArrowRight => {
                            self.apply_command_and_emit(
                                cx,
                                ViewportCommand::PanBy {
                                    dx: -step_pan,
                                    dy: 0.0,
                                },
                            );
                        }
                        KeyCode::ArrowUp => {
                            self.apply_command_and_emit(
                                cx,
                                ViewportCommand::PanBy {
                                    dx: 0.0,
                                    dy: step_pan,
                                },
                            );
                        }
                        KeyCode::ArrowDown => {
                            self.apply_command_and_emit(
                                cx,
                                ViewportCommand::PanBy {
                                    dx: 0.0,
                                    dy: -step_pan,
                                },
                            );
                        }
                        KeyCode::Equals | KeyCode::NumpadAdd => {
                            self.apply_command_and_emit(
                                cx,
                                ViewportCommand::ZoomIn { anchor: None },
                            );
                        }
                        KeyCode::Minus | KeyCode::NumpadSubtract => {
                            self.apply_command_and_emit(
                                cx,
                                ViewportCommand::ZoomOut { anchor: None },
                            );
                        }
                        KeyCode::Key0 | KeyCode::Numpad0 => {
                            self.apply_command_and_emit(cx, ViewportCommand::Reset);
                        }
                        KeyCode::Key1 | KeyCode::KeyF
                            if !ke.modifiers.logo && !ke.modifiers.control =>
                        {
                            self.apply_command_and_emit(cx, ViewportCommand::FitAll);
                        }
                        KeyCode::Key2 | KeyCode::KeyS
                            if !ke.modifiers.logo && !ke.modifiers.control =>
                        {
                            self.apply_command_and_emit(cx, ViewportCommand::FitSelection);
                        }
                        _ => {}
                    }
                }
            }
            Event::KeyUp(ke) => {
                if ke.key_code == KeyCode::Space {
                    self.space_held = false;
                }
            }
            Event::Scroll(se) if self.enabled => {
                let surf = self.draw_surface.area();
                if (se.handled_x.get() && se.handled_y.get())
                    || !surf.is_valid(cx)
                    || !surf.clipped_rect(cx).contains(se.abs)
                    || cx.sweep_lock_area().is_some()
                {
                    return;
                }
                if se.modifiers.logo || se.modifiers.control {
                    // Cursor-anchored zoom (pinch / Cmd+Wheel / Ctrl+Wheel):
                    let anchor = ScreenPoint::new(se.abs.x, se.abs.y);
                    let factor = (-se.scroll.y * 0.008).clamp(-0.7, 0.7).exp();
                    let target_zoom = self.camera_state.zoom * factor;
                    self.apply_command_and_emit(
                        cx,
                        ViewportCommand::ZoomTo {
                            zoom: target_zoom,
                            anchor: Some(anchor),
                        },
                    );
                    se.handled_x.set(true);
                    se.handled_y.set(true);
                } else if self.wheel_pan_enabled
                    && (!self.wheel_pan_only_when_focused
                        || cx.has_key_focus(self.draw_surface.area()))
                {
                    // Plain wheel / two-finger trackpad scroll pans viewport:
                    self.apply_command_and_emit(
                        cx,
                        ViewportCommand::PanBy {
                            dx: -se.scroll.x,
                            dy: -se.scroll.y,
                        },
                    );
                    se.handled_x.set(true);
                    se.handled_y.set(true);
                }
            }
            _ => {}
        }

        if !self.enabled {
            return;
        }

        match event.hits(cx, self.viewport_area()) {
            Hit::FingerDown(fe) => {
                let is_primary = fe.mouse_button().is_none_or(|b| b.is_primary());
                let is_middle = fe.mouse_button().is_some_and(|b| b.is_middle());
                if is_primary || is_middle {
                    if self.wheel_pan_only_when_focused {
                        cx.set_key_focus(self.draw_surface.area());
                    }
                    cx.claim_finger_drag(fe.digit_id);
                    let world_pt = self.world_at_screen(cx, ScreenPoint::new(fe.abs.x, fe.abs.y));
                    if is_primary
                        && !self.space_held
                        && self.interactive_node_click
                        && self.scene.hit_test_node(world_pt).is_some()
                    {
                        if let Some(hit_id) =
                            self.scene.hit_test_node(world_pt).map(|n| n.id.clone())
                        {
                            self.scene.toggle_node_selected(&hit_id);
                            self.draw_surface.redraw(cx);
                            cx.widget_action(
                                self.uid,
                                KitCanvasViewportAction::NodeClicked(hit_id),
                            );
                        }
                    } else if self.pan_on_drag || is_middle || self.space_held {
                        self.pan_drag = Some(ActivePanDrag {
                            start_abs: fe.abs,
                            start_camera: self.camera_state,
                            moved: false,
                        });
                    }
                }
            }
            Hit::FingerMove(fe) => {
                if let Some(mut drag) = self.pan_drag {
                    let dx = fe.abs.x - drag.start_abs.x;
                    let dy = fe.abs.y - drag.start_abs.y;
                    if dx.abs() > 0.5 || dy.abs() > 0.5 || drag.moved {
                        drag.moved = true;
                        self.pan_drag = Some(drag);
                        let prev = self.camera_state;
                        self.camera_state = CanvasCameraState::new(
                            drag.start_camera.pan_x + dx,
                            drag.start_camera.pan_y + dy,
                            drag.start_camera.zoom,
                        )
                        .sanitized(self.min_zoom, self.max_zoom);
                        self.draw_surface.redraw(cx);
                        let change = self.build_change(ViewportChangeKind::Pan, prev, None);
                        cx.widget_action(
                            self.uid,
                            KitCanvasViewportAction::ViewportChanged(change),
                        );
                    }
                }
            }
            Hit::FingerUp(_) => {
                self.pan_drag = None;
            }
            Hit::FingerLongPress(_) => {}
            _ => {}
        }
    }

    fn draw_walk(&mut self, cx: &mut Cx2d, _scope: &mut Scope, mut walk: Walk) -> DrawStep {
        if !self.visible {
            return DrawStep::done();
        }
        if let Some((ow, oh)) = self.size_override {
            walk.width = Size::Fixed(ow.max(0.0));
            walk.height = Size::Fixed(oh.max(0.0));
        }

        let show_focus = self.enabled
            && cx.has_key_focus(self.draw_surface.area())
            && navigation::is_keyboard_modality(cx);
        self.draw_surface.focus = if show_focus { 1.0 } else { 0.0 };
        self.draw_surface.disabled = if self.enabled { 0.0 } else { 1.0 };

        let grid_world = adaptive_grid_step(24.0, self.camera_state.zoom, 16.0);
        let grid_px = (grid_world * self.camera_state.zoom).max(1.0);
        self.draw_surface.grid_step = grid_px as f32;
        self.draw_surface.grid_phase_x = self.camera_state.pan_x.rem_euclid(grid_px) as f32;
        self.draw_surface.grid_phase_y = self.camera_state.pan_y.rem_euclid(grid_px) as f32;

        self.draw_surface.begin(cx, walk, self.layout);
        cx.begin_turtle(
            Walk::fill(),
            Layout {
                clip_x: true,
                clip_y: true,
                ..Layout::default()
            },
        );

        let turtle_rect = cx.turtle().rect();
        self.last_turtle_rect = turtle_rect;
        let local_view = ScreenRect::new(
            0.0,
            0.0,
            turtle_rect.size.x.max(0.0),
            turtle_rect.size.y.max(0.0),
        );
        let cam = RebasedCanvasCamera::new(local_view, self.camera_state);
        self.last_matrix_finite = cam.matrix_f32().iter().all(|v| v.is_finite());

        if local_view.has_positive_area() && self.last_matrix_finite {
            let clip_screen = ScreenRect::new(
                turtle_rect.pos.x,
                turtle_rect.pos.y,
                turtle_rect.size.x,
                turtle_rect.size.y,
            );
            let scale = cam.scale;
            let card_bg = self.card_bg;
            let card_stroke = self.card_stroke;
            let selected_stroke = self.selected_stroke;
            let group_bg = self.group_bg;
            let group_stroke = self.group_stroke;
            let edge_muted = self.edge_muted;
            let edge_active = self.edge_active;
            let badge_bg = self.badge_bg;
            let primary_accent = self.primary_accent;
            let success_accent = self.success_accent;
            let warning_accent = self.warning_accent;
            let ink_foreground = self.ink_foreground;
            let ink_muted = self.ink_muted;

            // 1. Nested groups (drawn back-to-front via rebased `f32` projection):
            let groups = self.scene.groups.clone();
            for grp in &groups {
                let (ix0, iy0) = cam.world_to_in_view_f32(WorldPoint::new(grp.rect.x, grp.rect.y));
                let (ix1, iy1) = cam.world_to_in_view_f32(WorldPoint::new(
                    grp.rect.x + grp.rect.w,
                    grp.rect.y + grp.rect.h,
                ));
                let gr = ScreenRect::new(
                    turtle_rect.pos.x + ix0,
                    turtle_rect.pos.y + iy0,
                    (ix1 - ix0).max(0.0),
                    (iy1 - iy0).max(0.0),
                );
                if !gr.intersects(clip_screen) || gr.w < 2.0 || gr.h < 2.0 {
                    continue;
                }
                self.draw_box.fill_color = Vec4f {
                    x: group_bg.x,
                    y: group_bg.y,
                    z: group_bg.z,
                    w: (group_bg.w * 0.42).clamp(0.18, 0.48),
                };
                self.draw_box.stroke_color = group_stroke;
                self.draw_box.radius = (12.0 * scale).clamp(4.0, 16.0) as f32;
                self.draw_box.border_width = 1.0;
                self.draw_box.has_accent = 0.0;
                self.draw_box.draw_abs(
                    cx,
                    Rect {
                        pos: dvec2(gr.x, gr.y),
                        size: dvec2(gr.w, gr.h),
                    },
                );

                if scale >= 0.34 && gr.w >= 48.0 && gr.h >= 24.0 && !grp.label.is_empty() {
                    let fscale = scale.clamp(0.72, 1.35) as f32;
                    self.draw_group_text.font_scale = fscale;
                    self.draw_group_text.color = ink_muted;
                    let pad_x = (10.0 * scale).clamp(6.0, 14.0);
                    let pad_y = (7.0 * scale).clamp(4.0, 10.0);
                    let max_w = (gr.w - pad_x * 2.0).max(8.0);
                    let disp = truncate_canvas_line(
                        cx.cx.cx,
                        &mut self.draw_group_text,
                        &grp.label,
                        max_w,
                    );
                    let laid = self.draw_group_text.layout(
                        cx,
                        0.0,
                        0.0,
                        None,
                        false,
                        Align::default(),
                        &disp,
                    );
                    cx.begin_turtle(
                        Walk::fixed(max_w, (gr.h - pad_y).max(1.0))
                            .with_abs_pos(dvec2(gr.x + pad_x, gr.y + pad_y)),
                        Layout {
                            clip_x: true,
                            clip_y: true,
                            ..Layout::default()
                        },
                    );
                    self.draw_group_text
                        .draw_walk_laidout(cx, Walk::fit(), &laid);
                    cx.end_turtle();
                }
            }

            // 2. Crossing edges (cubic Bezier projected via rebased `f32` coordinates):
            let edges = self.scene.edges.clone();
            let hw = (0.85 * scale.clamp(0.65, 1.6)) as f32;
            for edge in &edges {
                let (fx, fy) = cam.world_to_in_view_f32(edge.from);
                let (tx, ty) = cam.world_to_in_view_f32(edge.to);
                let col = if edge.emphasized {
                    edge_active
                } else {
                    Vec4f {
                        x: edge_muted.x,
                        y: edge_muted.y,
                        z: edge_muted.z,
                        w: (edge_muted.w * 0.72).clamp(0.35, 0.85),
                    }
                };
                self.draw_cubic_edge(
                    cx,
                    dvec2(turtle_rect.pos.x + fx, turtle_rect.pos.y + fy),
                    dvec2(turtle_rect.pos.x + tx, turtle_rect.pos.y + ty),
                    col,
                    if edge.emphasized { hw * 1.25 } else { hw },
                    clip_screen,
                );
            }

            // 3. Node cards with LOD typography clarity & selection outline:
            let nodes = self.scene.nodes.clone();
            for node in &nodes {
                let (ix0, iy0) =
                    cam.world_to_in_view_f32(WorldPoint::new(node.rect.x, node.rect.y));
                let (ix1, iy1) = cam.world_to_in_view_f32(WorldPoint::new(
                    node.rect.x + node.rect.w,
                    node.rect.y + node.rect.h,
                ));
                let nr = ScreenRect::new(
                    turtle_rect.pos.x + ix0,
                    turtle_rect.pos.y + iy0,
                    (ix1 - ix0).max(0.0),
                    (iy1 - iy0).max(0.0),
                );
                if !nr.intersects(clip_screen) || nr.w < 1.5 || nr.h < 1.5 {
                    continue;
                }

                let (has_acc, accent_col) = match node.tone {
                    ViewportNodeTone::Default => (0.0, card_stroke),
                    ViewportNodeTone::Primary => (1.0, primary_accent),
                    ViewportNodeTone::Success => (1.0, success_accent),
                    ViewportNodeTone::Warning => (1.0, warning_accent),
                };

                self.draw_box.fill_color = card_bg;
                self.draw_box.stroke_color = if node.selected {
                    selected_stroke
                } else {
                    card_stroke
                };
                self.draw_box.accent_color = accent_col;
                self.draw_box.radius = (10.0 * scale).clamp(3.0, 14.0) as f32;
                self.draw_box.border_width = if node.selected { 1.75 } else { 1.0 };
                self.draw_box.has_accent = has_acc;
                self.draw_box.draw_abs(
                    cx,
                    Rect {
                        pos: dvec2(nr.x, nr.y),
                        size: dvec2(nr.w, nr.h),
                    },
                );

                // Near/mid LOD: sharp native glyph layout; far LOD (`scale < 0.42`): clean card silhouette.
                if scale >= 0.42 && nr.w >= 44.0 && nr.h >= 22.0 {
                    let pad_l = (11.0 * scale).clamp(6.0, 16.0);
                    let pad_r = (8.0 * scale).clamp(5.0, 12.0);
                    let pad_t = (9.0 * scale).clamp(4.0, 14.0);
                    let fscale = scale.clamp(0.62, 1.85) as f32;

                    let mut badge_reserve = 0.0;
                    if scale >= 0.68 && !node.badge.is_empty() && nr.w >= 96.0 {
                        self.draw_badge_text.font_scale = fscale;
                        self.draw_badge_text.color = ink_muted;
                        let blaid = self.draw_badge_text.layout(
                            cx,
                            0.0,
                            0.0,
                            None,
                            false,
                            Align::default(),
                            &node.badge,
                        );
                        let text_w = (blaid.size_in_lpxs.width * fscale) as f64;
                        let text_h = (blaid.size_in_lpxs.height * fscale) as f64;
                        let bw = text_w + 10.0 * fscale as f64;
                        let bh = text_h + 4.0 * fscale as f64;
                        let bx = nr.x + nr.w - pad_r - bw;
                        let by = nr.y + pad_t;
                        self.draw_box.fill_color = badge_bg;
                        self.draw_box.stroke_color = group_stroke;
                        self.draw_box.radius = (4.5 * fscale).clamp(3.0, 7.0);
                        self.draw_box.border_width = 1.0;
                        self.draw_box.has_accent = 0.0;
                        self.draw_box.draw_abs(
                            cx,
                            Rect {
                                pos: dvec2(bx, by),
                                size: dvec2(bw, bh),
                            },
                        );
                        cx.begin_turtle(
                            Walk::fixed(bw, bh).with_abs_pos(dvec2(
                                bx + 5.0 * fscale as f64,
                                by + 2.0 * fscale as f64,
                            )),
                            Layout {
                                clip_x: true,
                                clip_y: true,
                                ..Layout::default()
                            },
                        );
                        self.draw_badge_text
                            .draw_walk_laidout(cx, Walk::fit(), &blaid);
                        cx.end_turtle();
                        badge_reserve = bw + (6.0 * scale).clamp(5.0, 10.0);
                    }

                    let title_max_w = (nr.w - pad_l - pad_r - badge_reserve).max(10.0);
                    self.draw_node_title.font_scale = fscale;
                    self.draw_node_title.color = ink_foreground;
                    let title_disp = truncate_canvas_line(
                        cx.cx.cx,
                        &mut self.draw_node_title,
                        &node.title,
                        title_max_w,
                    );
                    let tlaid = self.draw_node_title.layout(
                        cx,
                        0.0,
                        0.0,
                        None,
                        false,
                        Align::default(),
                        &title_disp,
                    );
                    let title_h = (tlaid.size_in_lpxs.height * fscale) as f64;
                    cx.begin_turtle(
                        Walk::fixed(title_max_w, (nr.h - pad_t).max(1.0))
                            .with_abs_pos(dvec2(nr.x + pad_l, nr.y + pad_t)),
                        Layout {
                            clip_x: true,
                            clip_y: true,
                            ..Layout::default()
                        },
                    );
                    self.draw_node_title
                        .draw_walk_laidout(cx, Walk::fit(), &tlaid);
                    cx.end_turtle();

                    if scale >= 0.62
                        && !node.subtitle.is_empty()
                        && nr.h >= pad_t + title_h + 15.0 * fscale as f64
                    {
                        let sub_max_w = (nr.w - pad_l - pad_r).max(10.0);
                        self.draw_node_sub.font_scale = fscale;
                        self.draw_node_sub.color = ink_muted;
                        let sub_disp = truncate_canvas_line(
                            cx.cx.cx,
                            &mut self.draw_node_sub,
                            &node.subtitle,
                            sub_max_w,
                        );
                        let slaid = self.draw_node_sub.layout(
                            cx,
                            0.0,
                            0.0,
                            None,
                            false,
                            Align::default(),
                            &sub_disp,
                        );
                        let sub_y = nr.y + pad_t + title_h + (4.0 * scale).clamp(2.0, 6.0);
                        cx.begin_turtle(
                            Walk::fixed(sub_max_w, (nr.y + nr.h - sub_y).max(1.0))
                                .with_abs_pos(dvec2(nr.x + pad_l, sub_y)),
                            Layout {
                                clip_x: true,
                                clip_y: true,
                                ..Layout::default()
                            },
                        );
                        self.draw_node_sub
                            .draw_walk_laidout(cx, Walk::fit(), &slaid);
                        cx.end_turtle();
                    }
                }
            }
        }

        cx.end_turtle_with_area(&mut self.viewport_area);
        self.draw_surface.end(cx);
        if self.enabled {
            cx.add_nav_stop(
                self.draw_surface.area(),
                makepad_widgets::makepad_draw::nav::NavRole::DropDown,
                Inset::default(),
            );
        }
        DrawStep::done()
    }
}

impl KitCanvasViewportRef {
    pub fn enabled(&self) -> bool {
        self.borrow().is_some_and(|v| v.enabled())
    }

    pub fn set_disabled(&self, cx: &mut Cx, disabled: bool) {
        if let Some(mut v) = self.borrow_mut() {
            v.set_disabled(cx, disabled);
        }
    }

    pub fn set_zoom_bounds(&self, cx: &mut Cx, min_zoom: f64, max_zoom: f64) {
        if let Some(mut v) = self.borrow_mut() {
            v.set_zoom_bounds(cx, min_zoom, max_zoom);
        }
    }

    pub fn camera_state(&self) -> CanvasCameraState {
        self.borrow().map(|v| v.camera_state()).unwrap_or_default()
    }

    pub fn set_default_camera(&self, default_camera: CanvasCameraState) {
        if let Some(mut v) = self.borrow_mut() {
            v.set_default_camera(default_camera);
        }
    }

    pub fn set_camera(&self, cx: &mut Cx, state: CanvasCameraState) {
        if let Some(mut v) = self.borrow_mut() {
            v.set_camera(cx, state);
        }
    }

    pub fn set_scene(&self, cx: &mut Cx, scene: ViewportScene) {
        if let Some(mut v) = self.borrow_mut() {
            v.set_scene(cx, scene);
        }
    }

    pub fn scene(&self) -> ViewportScene {
        self.borrow().map(|v| v.scene().clone()).unwrap_or_default()
    }

    pub fn set_selected_ids(&self, cx: &mut Cx, ids: &[String]) {
        if let Some(mut v) = self.borrow_mut() {
            v.set_selected_ids(cx, ids);
        }
    }

    pub fn last_matrix_is_finite(&self) -> bool {
        self.borrow().is_none_or(|v| v.last_matrix_is_finite())
    }

    pub fn set_size_override(&self, cx: &mut Cx, size: Option<(f64, f64)>) {
        if let Some(mut v) = self.borrow_mut() {
            v.set_size_override(cx, size);
        }
    }

    pub fn live_screen_rect(&self, cx: &Cx) -> ScreenRect {
        self.borrow()
            .map(|v| v.live_screen_rect(cx))
            .unwrap_or_default()
    }

    pub fn live_camera(&self, cx: &Cx) -> RebasedCanvasCamera {
        self.borrow().map(|v| v.live_camera(cx)).unwrap_or_default()
    }

    pub fn world_at_screen(&self, cx: &Cx, pt: ScreenPoint) -> WorldPoint {
        self.borrow()
            .map(|v| v.world_at_screen(cx, pt))
            .unwrap_or_default()
    }

    pub fn screen_at_world(&self, cx: &Cx, world: WorldPoint) -> ScreenPoint {
        self.borrow()
            .map(|v| v.screen_at_world(cx, world))
            .unwrap_or_default()
    }

    pub fn node_screen_rect(&self, cx: &Cx, node_id: &str) -> Option<ScreenRect> {
        self.borrow().and_then(|v| v.node_screen_rect(cx, node_id))
    }

    pub fn controls_state(&self) -> makepad_kit_model::GraphControlsState {
        self.borrow()
            .map(|v| v.controls_state())
            .unwrap_or_default()
    }

    pub fn execute_command(&self, cx: &mut Cx, cmd: ViewportCommand) -> Option<ViewportChange> {
        self.borrow_mut().map(|mut v| v.execute_command(cx, cmd))
    }

    pub fn apply_command_and_emit(
        &self,
        cx: &mut Cx,
        cmd: ViewportCommand,
    ) -> Option<ViewportChange> {
        self.borrow_mut()
            .map(|mut v| v.apply_command_and_emit(cx, cmd))
    }

    pub fn viewport_changed(&self, actions: &Actions) -> Option<ViewportChange> {
        let item = actions.find_widget_action(self.widget_uid())?;
        if let KitCanvasViewportAction::ViewportChanged(change) = item.cast() {
            Some(change)
        } else {
            None
        }
    }

    pub fn node_clicked(&self, actions: &Actions) -> Option<String> {
        let item = actions.find_widget_action(self.widget_uid())?;
        if let KitCanvasViewportAction::NodeClicked(id) = item.cast() {
            Some(id)
        } else {
            None
        }
    }
}
