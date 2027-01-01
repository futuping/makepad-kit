//! Self-drawn read-only node graph projection & atomic transaction widget
//! (`K-042 KitNodeGraph`, `features = ["graph"]`, initial stability: Experimental).
//!
//! Projects host-owned `NodeGraphDocument` snapshots through `RebasedCanvasCamera` (`<= 1/16 lpx`
//! `f32` precision out to `±10^9`), enforces explicit hit priority (`Ports > Nodes > Edges /
//! Hyperedge segments > Background`) with screen-unit pick radii, stages multi-node drag previews
//! (`100` moves -> `1` `MoveCommitRequested`, `0` on `Esc`/blur/delete/revision-conflict/reject),
//! projects multi-endpoint hyperedges without saving extra nodes, and provides keyboard selection,
//! nudging, and port-to-port connection alternatives.
use crate::{
    components::{
        canvas_viewport::{DrawKitCanvasBox, DrawKitCanvasSegment, DrawKitCanvasSurface},
        host::resolved_area_rect,
    },
    makepad_widgets::*,
    navigation,
};
pub use makepad_kit_model::{
    adaptive_grid_step, apply_connect_commit_to_document, apply_move_commit_to_document,
    camera_centering_world_point, main_viewport_world_rect, sample_c2_node_graph_document,
    validate_connection, ActiveConnectPreview, CanvasCameraState, GraphAbortReason,
    GraphConnectCommit, GraphConnectReject, GraphConnectRules, GraphEdgeKind, GraphEdgeSpec,
    GraphEndpoint, GraphHitTarget, GraphMoveCommit, GraphNodeSpec, GraphPortSide, GraphPortSpec,
    GraphSpatialIndex, MarqueeSelection, NodeGraphDocument, NodeGraphState, ProjectedEdgeCurve,
    ProjectedHyperHub, RebasedCanvasCamera, ScreenPoint, ScreenRect, ViewportChange,
    ViewportChangeKind, ViewportCommand, ViewportInsets, ViewportNodeTone, VisibleGraphStats,
    WorldPoint, WorldRect, DEFAULT_MAX_VIEWPORT_ZOOM, DEFAULT_MIN_VIEWPORT_ZOOM,
    DEFAULT_ZOOM_STEP_FACTOR,
};

#[derive(Clone, Debug, PartialEq, Default)]
pub enum KitNodeGraphAction {
    #[default]
    None,
    ViewportChanged(ViewportChange),
    SelectionChanged(Vec<String>),
    EdgeSelected(String),
    MovePreviewUpdated {
        tx_id: u64,
        total_delta: WorldPoint,
    },
    MoveCommitRequested(GraphMoveCommit),
    ConnectCommitRequested(GraphConnectCommit),
    ConnectRejected {
        from: GraphEndpoint,
        to: Option<GraphEndpoint>,
        reason: GraphConnectReject,
    },
    TransactionAborted {
        tx_id: Option<u64>,
        reason: GraphAbortReason,
    },
}

script_mod! {
    use mod.prelude.widgets_internal.*
    use mod.widgets.*
    let p = mod.kit.palette

    mod.kit.KitNodeGraphBase = #(KitNodeGraph::register_widget(vm))
    mod.kit.KitNodeGraph = set_type_default() do mod.kit.KitNodeGraphBase{
        width: Fill
        height: 360.0
        clip_x: false
        clip_y: false
        visible: true
        enabled: true
        wheel_pan_enabled: true
        min_zoom: #(DEFAULT_MIN_VIEWPORT_ZOOM)
        max_zoom: #(DEFAULT_MAX_VIEWPORT_ZOOM)
        zoom_step: #(DEFAULT_ZOOM_STEP_FACTOR)
        fit_padding: 28.0
        a11y_name: "Node graph canvas"

        draw_surface +: {
            radius: 12.0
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
            text_style: mod.kit.medium{ font_size: 9.0 line_spacing: 1.1 }
        }
        draw_node_title +: {
            ink_centered: false
            color_dither: 0.0
            color: p.foreground
            max_lines: 1
            text_overflow: TextOverflow.Ellipsis
            text_style: mod.kit.semibold{ font_size: 10.0 line_spacing: 1.15 }
        }
        draw_node_sub +: {
            ink_centered: false
            color_dither: 0.0
            color: p.muted
            max_lines: 1
            text_overflow: TextOverflow.Ellipsis
            text_style: mod.kit.regular{ font_size: 8.5 line_spacing: 1.15 }
        }
        draw_port_text +: {
            ink_centered: false
            color_dither: 0.0
            color: p.muted
            max_lines: 1
            text_overflow: TextOverflow.Ellipsis
            text_style: mod.kit.regular{ font_size: 8.0 line_spacing: 1.0 }
        }
        draw_badge_text +: {
            ink_centered: false
            color_dither: 0.0
            color: p.secondary_ink
            max_lines: 1
            text_overflow: TextOverflow.Ellipsis
            text_style: mod.kit.semibold{ font_size: 7.5 line_spacing: 1.0 }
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
        danger_accent: p.destructive_ink
        marquee_fill: p.selection
        marquee_stroke: p.ring
        ink_foreground: p.foreground
        ink_muted: p.muted
    }
}

#[derive(Clone, Copy, Debug)]
enum PointerDragMode {
    None,
    CameraPan {
        start_abs: Vec2d,
        start_cam: CanvasCameraState,
    },
    PendingNodeDrag {
        start_abs: Vec2d,
        start_world: WorldPoint,
    },
    ActiveNodeMove {
        tx_id: u64,
    },
    ActiveConnect {
        tx_id: u64,
    },
    ActiveMarquee,
}

fn truncate_graph_line(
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
pub struct KitNodeGraph {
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
    draw_port_text: DrawText,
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
    danger_accent: Vec4f,
    #[live]
    marquee_fill: Vec4f,
    #[live]
    marquee_stroke: Vec4f,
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
    pub wheel_pan_enabled: bool,
    #[live(false)]
    pub wheel_pan_only_when_focused: bool,
    #[live(0.10)]
    pub min_zoom: f64,
    #[live(4.00)]
    pub max_zoom: f64,
    #[live(1.25)]
    pub zoom_step: f64,
    #[live(28.0)]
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
    state: NodeGraphState,
    #[rust]
    drag_mode: Option<PointerDragMode>,
    #[rust]
    space_held: bool,
    #[rust]
    additive_mode: bool,
    #[rust]
    last_stats: VisibleGraphStats,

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

impl ScriptHook for KitNodeGraph {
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

impl KitNodeGraph {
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
                let _ = self
                    .state
                    .cancel_active_interaction(GraphAbortReason::FocusLost);
                self.drag_mode = None;
            }
            self.draw_surface.redraw(cx);
        }
    }

    pub fn state(&self) -> &NodeGraphState {
        &self.state
    }

    pub fn has_active_gesture(&self) -> bool {
        self.drag_mode.is_some() || self.state.has_active_interaction()
    }

    pub fn state_mut(&mut self) -> &mut NodeGraphState {
        &mut self.state
    }

    pub fn camera_state(&self) -> CanvasCameraState {
        self.camera_state
    }

    pub fn set_default_camera(&mut self, default_camera: CanvasCameraState) {
        self.default_camera = default_camera.sanitized(self.min_zoom, self.max_zoom);
    }

    pub fn set_zoom_bounds(&mut self, cx: &mut Cx, min_zoom: f64, max_zoom: f64) {
        self.min_zoom = min_zoom.clamp(
            makepad_kit_model::MIN_ENGINE_ZOOM,
            makepad_kit_model::MAX_ENGINE_ZOOM,
        );
        self.max_zoom = max_zoom.clamp(self.min_zoom, makepad_kit_model::MAX_ENGINE_ZOOM);
        self.runtime_min_zoom = self.min_zoom;
        self.runtime_max_zoom = self.max_zoom;
        self.camera_state = self.camera_state.sanitized(self.min_zoom, self.max_zoom);
        self.default_camera = self.default_camera.sanitized(self.min_zoom, self.max_zoom);
        self.draw_surface.redraw(cx);
    }

    /// Programmatic echo-free camera update (`Echoes: 0` — emits zero `ViewportChanged` actions!).
    pub fn set_camera(&mut self, cx: &mut Cx, camera: CanvasCameraState) {
        let next = camera.sanitized(self.min_zoom, self.max_zoom);
        if self.camera_state != next {
            self.camera_state = next;
            self.draw_surface.redraw(cx);
        }
    }

    /// Centers the main camera on `world_center` echo-freely (`0` reverse actions for `KitMiniMap`!).
    pub fn center_on_world(&mut self, cx: &mut Cx, world_center: WorldPoint) {
        let view = self.live_screen_rect(cx);
        let next = camera_centering_world_point(
            view,
            self.camera_state,
            world_center,
            self.min_zoom,
            self.max_zoom,
        );
        self.set_camera(cx, next);
    }

    /// Updates projected document snapshot (`Echoes: 0`). If an active drag/connect transaction
    /// conflicts with a new external revision or deleted target, aborts the preview cleanly.
    pub fn set_document(
        &mut self,
        cx: &mut Cx,
        doc: NodeGraphDocument,
    ) -> Option<(u64, GraphAbortReason)> {
        let aborted = self.state.set_document(doc);
        if aborted.is_some() {
            self.drag_mode = None;
        }
        self.draw_surface.redraw(cx);
        aborted
    }

    pub fn accept_move(&mut self, cx: &mut Cx, tx_id: u64, updated_doc: NodeGraphDocument) -> bool {
        let ok = self.state.accept_move(tx_id, updated_doc);
        if ok {
            self.drag_mode = None;
            self.draw_surface.redraw(cx);
        }
        ok
    }

    pub fn reject_move(&mut self, cx: &mut Cx, reason: impl Into<String>) -> Option<u64> {
        let res = self
            .state
            .cancel_move(GraphAbortReason::HostRejected(reason.into()));
        self.drag_mode = None;
        self.draw_surface.redraw(cx);
        res.map(|(id, _)| id)
    }

    pub fn set_selected_nodes(&mut self, cx: &mut Cx, ids: impl IntoIterator<Item = String>) {
        self.state.set_selected_nodes(ids);
        self.draw_surface.redraw(cx);
    }

    pub fn last_render_stats(&self) -> VisibleGraphStats {
        self.last_stats
    }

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

    pub fn node_screen_rect(&self, cx: &Cx, node_id: &str) -> Option<ScreenRect> {
        let node = self.state.document().node(node_id)?;
        let wr = self.state.effective_node_rect(node);
        let cam = self.live_camera(cx);
        let tl = cam.drawn_screen_via_f32(WorldPoint::new(wr.x, wr.y));
        let br = cam.drawn_screen_via_f32(WorldPoint::new(wr.x + wr.w, wr.y + wr.h));
        Some(ScreenRect::new(
            tl.x,
            tl.y,
            (br.x - tl.x).max(0.0),
            (br.y - tl.y).max(0.0),
        ))
    }

    pub fn port_screen_point(&self, cx: &Cx, node_id: &str, port_id: &str) -> Option<ScreenPoint> {
        let node = self.state.document().node(node_id)?;
        let off = self.state.preview_offset_for(node_id);
        let (wp, _) = node.port_world_pos(port_id, off)?;
        Some(self.live_camera(cx).drawn_screen_via_f32(wp))
    }

    pub fn controls_state(&self) -> makepad_kit_model::GraphControlsState {
        makepad_kit_model::GraphControlsState {
            zoom: self.camera_state.zoom,
            min_zoom: self.min_zoom,
            max_zoom: self.max_zoom,
            has_scene: !self.state.document().is_empty(),
            has_selection: !self.state.selected_nodes().is_empty(),
            enabled: self.enabled,
        }
    }

    fn build_viewport_change(
        &self,
        kind: ViewportChangeKind,
        prev: CanvasCameraState,
        anchor_world: Option<WorldPoint>,
    ) -> ViewportChange {
        let ctrl = self.controls_state();
        ViewportChange {
            kind,
            camera: self.camera_state,
            anchor_world,
            changed: self.camera_state != prev,
            can_zoom_in: ctrl.can_zoom_in(),
            can_zoom_out: ctrl.can_zoom_out(),
            has_scene: ctrl.has_scene,
            has_selection: ctrl.has_selection,
        }
    }

    pub fn execute_viewport_command(
        &mut self,
        cx: &mut Cx,
        cmd: ViewportCommand,
    ) -> ViewportChange {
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
                let pt = anchor.unwrap_or_else(|| view.center());
                let w0 = cam.world_at(pt);
                if self.camera_state.zoom >= self.max_zoom - makepad_kit_model::ZOOM_LIMIT_EPS {
                    (cam, ViewportChangeKind::ZoomAtLimit, Some(w0))
                } else {
                    (
                        cam.zoom_about(
                            pt,
                            self.camera_state.zoom * step,
                            self.min_zoom,
                            self.max_zoom,
                        ),
                        if anchor.is_some() {
                            ViewportChangeKind::AnchorZoom
                        } else {
                            ViewportChangeKind::StepZoom
                        },
                        Some(w0),
                    )
                }
            }
            ViewportCommand::ZoomOut { anchor } => {
                let pt = anchor.unwrap_or_else(|| view.center());
                let w0 = cam.world_at(pt);
                if self.camera_state.zoom <= self.min_zoom + makepad_kit_model::ZOOM_LIMIT_EPS {
                    (cam, ViewportChangeKind::ZoomAtLimit, Some(w0))
                } else {
                    (
                        cam.zoom_about(
                            pt,
                            self.camera_state.zoom / step,
                            self.min_zoom,
                            self.max_zoom,
                        ),
                        if anchor.is_some() {
                            ViewportChangeKind::AnchorZoom
                        } else {
                            ViewportChangeKind::StepZoom
                        },
                        Some(w0),
                    )
                }
            }
            ViewportCommand::ZoomTo { zoom, anchor } => {
                let pt = anchor.unwrap_or_else(|| view.center());
                let w0 = cam.world_at(pt);
                (
                    cam.zoom_about(pt, zoom, self.min_zoom, self.max_zoom),
                    ViewportChangeKind::AnchorZoom,
                    Some(w0),
                )
            }
            ViewportCommand::PanBy { dx, dy } => {
                (cam.pan_by(dx, dy), ViewportChangeKind::Pan, None)
            }
            ViewportCommand::FitAll => {
                let (fitted, k) = RebasedCanvasCamera::fit_bounds(
                    view,
                    self.state.scene_bounds(),
                    insets,
                    self.min_zoom,
                    self.max_zoom,
                    self.default_camera,
                );
                (fitted, k, None)
            }
            ViewportCommand::FitSelection => {
                if let Some(sb) = self.state.selection_bounds() {
                    let (fitted, k) = RebasedCanvasCamera::fit_bounds(
                        view,
                        Some(sb),
                        insets,
                        self.min_zoom,
                        self.max_zoom,
                        self.default_camera,
                    );
                    (
                        fitted,
                        if k == ViewportChangeKind::Fit {
                            ViewportChangeKind::FitSelection
                        } else {
                            k
                        },
                        None,
                    )
                } else {
                    (cam, ViewportChangeKind::NoSelection, None)
                }
            }
            ViewportCommand::Reset => {
                let rc = RebasedCanvasCamera::new(
                    view,
                    self.default_camera.sanitized(self.min_zoom, self.max_zoom),
                );
                let k = if self.state.document().is_empty() {
                    ViewportChangeKind::ResetEmpty
                } else {
                    ViewportChangeKind::Reset
                };
                (rc, k, None)
            }
        };

        self.camera_state = next_cam.state();
        self.draw_surface.redraw(cx);
        self.build_viewport_change(kind, prev, anchor_world)
    }

    pub fn apply_viewport_command_and_emit(
        &mut self,
        cx: &mut Cx,
        cmd: ViewportCommand,
    ) -> ViewportChange {
        let change = self.execute_viewport_command(cx, cmd);
        cx.widget_action(self.uid, KitNodeGraphAction::ViewportChanged(change));
        change
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_curve_lod(
        draw_segment: &mut DrawKitCanvasSegment,
        cx: &mut Cx2d,
        cam: &RebasedCanvasCamera,
        points: &[WorldPoint],
        color: Vec4f,
        half_width: f32,
        clip_screen: ScreenRect,
        chord_only: bool,
    ) {
        if points.len() < 2 {
            return;
        }
        let pad = (half_width as f64) + 3.0;
        if chord_only {
            let p0 = points[0];
            let p1 = points[points.len() - 1];
            let (ix0, iy0) = cam.world_to_in_view_f32(p0);
            let (ix1, iy1) = cam.world_to_in_view_f32(p1);
            let prev = dvec2(clip_screen.x + ix0, clip_screen.y + iy0);
            let cur = dvec2(clip_screen.x + ix1, clip_screen.y + iy1);
            let rx0 = prev.x.min(cur.x) - pad;
            let ry0 = prev.y.min(cur.y) - pad;
            let rw = (prev.x.max(cur.x) - prev.x.min(cur.x)) + pad * 2.0;
            let rh = (prev.y.max(cur.y) - prev.y.min(cur.y)) + pad * 2.0;
            if !ScreenRect::new(rx0, ry0, rw.max(1.0), rh.max(1.0)).intersects(clip_screen) {
                return;
            }
            draw_segment.line_color = color;
            draw_segment.half_width = half_width;
            draw_segment.ax = (prev.x - rx0) as f32;
            draw_segment.ay = (prev.y - ry0) as f32;
            draw_segment.bx = (cur.x - rx0) as f32;
            draw_segment.by = (cur.y - ry0) as f32;
            draw_segment.draw_abs(
                cx,
                Rect {
                    pos: dvec2(rx0, ry0),
                    size: dvec2(rw, rh),
                },
            );
            return;
        }

        let mut screen_pts = [Vec2d::default(); 16];
        let n_pts = points.len().min(screen_pts.len());
        let mut min_x = f64::INFINITY;
        let mut max_x = f64::NEG_INFINITY;
        let mut min_y = f64::INFINITY;
        let mut max_y = f64::NEG_INFINITY;
        for (slot, &wp) in screen_pts[..n_pts].iter_mut().zip(points[..n_pts].iter()) {
            let (ix, iy) = cam.world_to_in_view_f32(wp);
            let sx = clip_screen.x + ix;
            let sy = clip_screen.y + iy;
            min_x = min_x.min(sx);
            max_x = max_x.max(sx);
            min_y = min_y.min(sy);
            max_y = max_y.max(sy);
            *slot = dvec2(sx, sy);
        }
        let bbox = ScreenRect::new(
            min_x - pad,
            min_y - pad,
            (max_x - min_x + pad * 2.0).max(1.0),
            (max_y - min_y + pad * 2.0).max(1.0),
        );
        if !bbox.intersects(clip_screen) {
            return;
        }

        draw_segment.line_color = color;
        draw_segment.half_width = half_width;
        for seg in screen_pts[..n_pts].windows(2) {
            let prev = seg[0];
            let cur = seg[1];
            let rx0 = prev.x.min(cur.x) - pad;
            let ry0 = prev.y.min(cur.y) - pad;
            let rw = (prev.x.max(cur.x) - prev.x.min(cur.x)) + pad * 2.0;
            let rh = (prev.y.max(cur.y) - prev.y.min(cur.y)) + pad * 2.0;
            draw_segment.ax = (prev.x - rx0) as f32;
            draw_segment.ay = (prev.y - ry0) as f32;
            draw_segment.bx = (cur.x - rx0) as f32;
            draw_segment.by = (cur.y - ry0) as f32;
            draw_segment.draw_abs(
                cx,
                Rect {
                    pos: dvec2(rx0, ry0),
                    size: dvec2(rw, rh),
                },
            );
        }
    }

    fn on_pointer_move(&mut self, cx: &mut Cx, abs: Vec2d) {
        let world_pt = self.world_at_screen(cx, ScreenPoint::new(abs.x, abs.y));
        match self.drag_mode {
            Some(PointerDragMode::CameraPan {
                start_abs,
                start_cam,
            }) => {
                let prev = self.camera_state;
                self.camera_state = CanvasCameraState::new(
                    start_cam.pan_x + (abs.x - start_abs.x),
                    start_cam.pan_y + (abs.y - start_abs.y),
                    start_cam.zoom,
                )
                .sanitized(self.min_zoom, self.max_zoom);
                self.draw_surface.redraw(cx);
                let change = self.build_viewport_change(ViewportChangeKind::Pan, prev, None);
                cx.widget_action(self.uid, KitNodeGraphAction::ViewportChanged(change));
            }
            Some(PointerDragMode::PendingNodeDrag {
                start_abs,
                start_world,
            }) => {
                if (abs - start_abs).length() >= 2.0 {
                    if let Some(tx_id) = self.state.begin_move_selected(start_world) {
                        self.drag_mode = Some(PointerDragMode::ActiveNodeMove { tx_id });
                        if let Some(total_delta) = self.state.update_move(tx_id, world_pt) {
                            self.draw_surface.redraw(cx);
                            cx.widget_action(
                                self.uid,
                                KitNodeGraphAction::MovePreviewUpdated { tx_id, total_delta },
                            );
                        }
                    } else {
                        self.drag_mode = None;
                    }
                }
            }
            Some(PointerDragMode::ActiveNodeMove { tx_id }) => {
                if let Some(total_delta) = self.state.update_move(tx_id, world_pt) {
                    self.draw_surface.redraw(cx);
                    cx.widget_action(
                        self.uid,
                        KitNodeGraphAction::MovePreviewUpdated { tx_id, total_delta },
                    );
                }
            }
            Some(PointerDragMode::ActiveConnect { tx_id }) => {
                if self
                    .state
                    .update_connect(tx_id, world_pt, self.camera_state.zoom)
                {
                    self.draw_surface.redraw(cx);
                }
            }
            Some(PointerDragMode::ActiveMarquee) => {
                self.state.update_marquee(world_pt);
                self.draw_surface.redraw(cx);
            }
            Some(PointerDragMode::None) | None => {}
        }
    }

    fn on_pointer_up(&mut self, cx: &mut Cx, abs: Vec2d, cancelled: bool) {
        if cancelled {
            if let Some((tx_id, reason)) = self
                .state
                .cancel_active_interaction(GraphAbortReason::FocusLost)
            {
                self.drag_mode = None;
                self.draw_surface.redraw(cx);
                cx.widget_action(
                    self.uid,
                    KitNodeGraphAction::TransactionAborted { tx_id, reason },
                );
                return;
            }
            self.drag_mode = None;
            return;
        }
        let world_pt = self.world_at_screen(cx, ScreenPoint::new(abs.x, abs.y));
        match self.drag_mode.take() {
            Some(PointerDragMode::ActiveNodeMove { tx_id }) => {
                let _ = self.state.update_move(tx_id, world_pt);
                match self.state.commit_move(tx_id) {
                    Ok(commit) => {
                        self.draw_surface.redraw(cx);
                        cx.widget_action(self.uid, KitNodeGraphAction::MoveCommitRequested(commit));
                    }
                    Err(reason) => {
                        self.draw_surface.redraw(cx);
                        if reason != GraphAbortReason::ZeroDisplacement {
                            cx.widget_action(
                                self.uid,
                                KitNodeGraphAction::TransactionAborted {
                                    tx_id: Some(tx_id),
                                    reason,
                                },
                            );
                        }
                    }
                }
            }
            Some(PointerDragMode::ActiveConnect { tx_id }) => {
                let _ = self
                    .state
                    .update_connect(tx_id, world_pt, self.camera_state.zoom);
                let snapshot = self.state.active_connect().cloned();
                match self.state.commit_connect(tx_id) {
                    Ok(commit) => {
                        self.draw_surface.redraw(cx);
                        cx.widget_action(
                            self.uid,
                            KitNodeGraphAction::ConnectCommitRequested(commit),
                        );
                    }
                    Err(reason) => {
                        self.draw_surface.redraw(cx);
                        if let Some(ctx) = snapshot {
                            cx.widget_action(
                                self.uid,
                                KitNodeGraphAction::ConnectRejected {
                                    from: ctx.source,
                                    to: ctx.snapped_target,
                                    reason,
                                },
                            );
                        }
                    }
                }
            }
            Some(PointerDragMode::ActiveMarquee) => {
                self.state.update_marquee(world_pt);
                if self.state.commit_marquee() {
                    self.draw_surface.redraw(cx);
                    let sel: Vec<String> = self.state.selected_nodes().iter().cloned().collect();
                    cx.widget_action(self.uid, KitNodeGraphAction::SelectionChanged(sel));
                }
            }
            _ => {}
        }
    }
}

impl Widget for KitNodeGraph {
    fn semantics(&self, _cx: &Cx, node: &mut a11y_tree::Node) {
        node.role = a11y_tree::Role::Group;
        node.name.clear();
        let label = self.a11y_name.as_ref();
        if label.is_empty() {
            node.name.push_str("Node graph canvas");
        } else {
            node.name.push_str(label);
        }
        node.value = self.state.relationship_summary();
        if !self.enabled {
            node.states.insert(a11y_tree::States::DISABLED);
        }
    }

    fn handle_event(&mut self, cx: &mut Cx, event: &Event, _scope: &mut Scope) {
        if !self.visible {
            return;
        }

        match event {
            Event::WindowLostFocus(_) | Event::FingerCancel(_) => {
                if let Some((tx_id, reason)) = self
                    .state
                    .cancel_active_interaction(GraphAbortReason::FocusLost)
                {
                    self.drag_mode = None;
                    self.draw_surface.redraw(cx);
                    cx.widget_action(
                        self.uid,
                        KitNodeGraphAction::TransactionAborted { tx_id, reason },
                    );
                } else {
                    self.drag_mode = None;
                }
            }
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
                if cx.sweep_lock_area().is_some() && !cx.has_key_focus(self.draw_surface.area()) {
                    return;
                }
                if ke.key_code == KeyCode::Space && !navigation::is_text_editor_focused(cx) {
                    self.space_held = true;
                }
                if ke.key_code == KeyCode::Escape {
                    if let Some(PointerDragMode::CameraPan { start_cam, .. }) =
                        self.drag_mode.take()
                    {
                        let prev = self.camera_state;
                        self.camera_state = start_cam;
                        self.draw_surface.redraw(cx);
                        let change =
                            self.build_viewport_change(ViewportChangeKind::Pan, prev, None);
                        cx.widget_action(self.uid, KitNodeGraphAction::ViewportChanged(change));
                        return;
                    }
                    if let Some((tx_id, reason)) = self
                        .state
                        .cancel_active_interaction(GraphAbortReason::Escape)
                    {
                        self.drag_mode = None;
                        self.draw_surface.redraw(cx);
                        cx.widget_action(
                            self.uid,
                            KitNodeGraphAction::TransactionAborted { tx_id, reason },
                        );
                        return;
                    }
                }
                if !self.draw_surface.area().is_empty()
                    && cx.has_key_focus(self.draw_surface.area())
                    && !navigation::is_text_editor_focused(cx)
                {
                    let step = if ke.modifiers.shift { 36.0 } else { 12.0 };
                    match ke.key_code {
                        KeyCode::RBracket | KeyCode::KeyN
                            if !ke.modifiers.logo && !ke.modifiers.control =>
                        {
                            if self
                                .state
                                .cycle_keyboard_node(true, ke.modifiers.shift)
                                .is_some()
                            {
                                self.draw_surface.redraw(cx);
                                let sel: Vec<String> =
                                    self.state.selected_nodes().iter().cloned().collect();
                                cx.widget_action(
                                    self.uid,
                                    KitNodeGraphAction::SelectionChanged(sel),
                                );
                            }
                        }
                        KeyCode::LBracket | KeyCode::KeyP
                            if !ke.modifiers.logo && !ke.modifiers.control =>
                        {
                            if self
                                .state
                                .cycle_keyboard_node(false, ke.modifiers.shift)
                                .is_some()
                            {
                                self.draw_surface.redraw(cx);
                                let sel: Vec<String> =
                                    self.state.selected_nodes().iter().cloned().collect();
                                cx.widget_action(
                                    self.uid,
                                    KitNodeGraphAction::SelectionChanged(sel),
                                );
                            }
                        }
                        KeyCode::KeyC if !ke.modifiers.logo && !ke.modifiers.control => {
                            if self.state.start_keyboard_connect().is_some() {
                                self.draw_surface.redraw(cx);
                            }
                        }
                        KeyCode::ReturnKey | KeyCode::NumpadEnter => {
                            if let Some(ctx) = self.state.active_connect().cloned() {
                                match self.state.commit_connect(ctx.tx_id) {
                                    Ok(commit) => {
                                        self.draw_surface.redraw(cx);
                                        cx.widget_action(
                                            self.uid,
                                            KitNodeGraphAction::ConnectCommitRequested(commit),
                                        );
                                    }
                                    Err(reason) => {
                                        self.draw_surface.redraw(cx);
                                        cx.widget_action(
                                            self.uid,
                                            KitNodeGraphAction::ConnectRejected {
                                                from: ctx.source,
                                                to: ctx.snapped_target,
                                                reason,
                                            },
                                        );
                                    }
                                }
                            }
                        }
                        KeyCode::ArrowDown | KeyCode::ArrowUp
                            if self.state.active_connect().is_some() =>
                        {
                            if self
                                .state
                                .step_keyboard_connect_target(ke.key_code == KeyCode::ArrowDown)
                            {
                                self.draw_surface.redraw(cx);
                            }
                        }
                        KeyCode::ArrowLeft => {
                            if let Some(commit) = self.state.keyboard_nudge_selected(-step, 0.0) {
                                self.draw_surface.redraw(cx);
                                cx.widget_action(
                                    self.uid,
                                    KitNodeGraphAction::MoveCommitRequested(commit),
                                );
                            } else {
                                self.apply_viewport_command_and_emit(
                                    cx,
                                    ViewportCommand::PanBy { dx: 20.0, dy: 0.0 },
                                );
                            }
                        }
                        KeyCode::ArrowRight => {
                            if let Some(commit) = self.state.keyboard_nudge_selected(step, 0.0) {
                                self.draw_surface.redraw(cx);
                                cx.widget_action(
                                    self.uid,
                                    KitNodeGraphAction::MoveCommitRequested(commit),
                                );
                            } else {
                                self.apply_viewport_command_and_emit(
                                    cx,
                                    ViewportCommand::PanBy { dx: -20.0, dy: 0.0 },
                                );
                            }
                        }
                        KeyCode::ArrowUp => {
                            if let Some(commit) = self.state.keyboard_nudge_selected(0.0, -step) {
                                self.draw_surface.redraw(cx);
                                cx.widget_action(
                                    self.uid,
                                    KitNodeGraphAction::MoveCommitRequested(commit),
                                );
                            } else {
                                self.apply_viewport_command_and_emit(
                                    cx,
                                    ViewportCommand::PanBy { dx: 0.0, dy: 20.0 },
                                );
                            }
                        }
                        KeyCode::ArrowDown => {
                            if let Some(commit) = self.state.keyboard_nudge_selected(0.0, step) {
                                self.draw_surface.redraw(cx);
                                cx.widget_action(
                                    self.uid,
                                    KitNodeGraphAction::MoveCommitRequested(commit),
                                );
                            } else {
                                self.apply_viewport_command_and_emit(
                                    cx,
                                    ViewportCommand::PanBy { dx: 0.0, dy: -20.0 },
                                );
                            }
                        }
                        KeyCode::Equals | KeyCode::NumpadAdd => {
                            self.apply_viewport_command_and_emit(
                                cx,
                                ViewportCommand::ZoomIn { anchor: None },
                            );
                        }
                        KeyCode::Minus | KeyCode::NumpadSubtract => {
                            self.apply_viewport_command_and_emit(
                                cx,
                                ViewportCommand::ZoomOut { anchor: None },
                            );
                        }
                        KeyCode::Key0 | KeyCode::Numpad0 => {
                            self.apply_viewport_command_and_emit(cx, ViewportCommand::Reset);
                        }
                        KeyCode::Key1 | KeyCode::KeyF
                            if !ke.modifiers.logo && !ke.modifiers.control =>
                        {
                            self.apply_viewport_command_and_emit(cx, ViewportCommand::FitAll);
                        }
                        KeyCode::Key2 | KeyCode::KeyS
                            if !ke.modifiers.logo && !ke.modifiers.control =>
                        {
                            self.apply_viewport_command_and_emit(cx, ViewportCommand::FitSelection);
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
                    let anchor = ScreenPoint::new(se.abs.x, se.abs.y);
                    let factor = (-se.scroll.y * 0.008).clamp(-0.7, 0.7).exp();
                    self.apply_viewport_command_and_emit(
                        cx,
                        ViewportCommand::ZoomTo {
                            zoom: self.camera_state.zoom * factor,
                            anchor: Some(anchor),
                        },
                    );
                    se.handled_x.set(true);
                    se.handled_y.set(true);
                } else if self.wheel_pan_enabled
                    && (!self.wheel_pan_only_when_focused
                        || cx.has_key_focus(self.draw_surface.area()))
                {
                    self.apply_viewport_command_and_emit(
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

        let hit_area = self.viewport_area();
        match event.hits(cx, hit_area) {
            Hit::FingerDown(fe) => {
                let is_primary = fe.mouse_button().is_none_or(|b| b.is_primary());
                let is_middle = fe.mouse_button().is_some_and(|b| b.is_middle());
                if is_primary || is_middle {
                    cx.claim_finger_drag(fe.digit_id);
                }
                if is_middle || (is_primary && self.space_held) {
                    self.drag_mode = Some(PointerDragMode::CameraPan {
                        start_abs: fe.abs,
                        start_cam: self.camera_state,
                    });
                    return;
                }
                if !is_primary {
                    return;
                }
                cx.set_key_focus(self.draw_surface.area());

                let world_pt = self.world_at_screen(cx, ScreenPoint::new(fe.abs.x, fe.abs.y));
                let additive = self.additive_mode
                    || fe.modifiers.shift
                    || fe.modifiers.logo
                    || fe.modifiers.control;
                match self.state.hit_test(world_pt, self.camera_state.zoom) {
                    GraphHitTarget::Port { endpoint, .. } => {
                        if let Some(tx_id) = self.state.begin_connect(endpoint) {
                            self.drag_mode = Some(PointerDragMode::ActiveConnect { tx_id });
                            self.draw_surface.redraw(cx);
                        }
                    }
                    GraphHitTarget::Node { node_id } => {
                        if additive {
                            self.state.select_single_node(&node_id, true);
                            self.drag_mode = Some(PointerDragMode::None);
                            self.draw_surface.redraw(cx);
                            let sel: Vec<String> =
                                self.state.selected_nodes().iter().cloned().collect();
                            cx.widget_action(self.uid, KitNodeGraphAction::SelectionChanged(sel));
                        } else {
                            if !self.state.selected_nodes().contains(&node_id) {
                                self.state.select_single_node(&node_id, false);
                                let sel: Vec<String> =
                                    self.state.selected_nodes().iter().cloned().collect();
                                cx.widget_action(
                                    self.uid,
                                    KitNodeGraphAction::SelectionChanged(sel),
                                );
                            }
                            self.drag_mode = Some(PointerDragMode::PendingNodeDrag {
                                start_abs: fe.abs,
                                start_world: world_pt,
                            });
                            self.draw_surface.redraw(cx);
                        }
                    }
                    GraphHitTarget::Edge { edge_id } => {
                        self.state.select_edge(Some(&edge_id));
                        self.drag_mode = Some(PointerDragMode::None);
                        self.draw_surface.redraw(cx);
                        cx.widget_action(self.uid, KitNodeGraphAction::EdgeSelected(edge_id));
                    }
                    GraphHitTarget::Background => {
                        self.state.begin_marquee(world_pt, additive);
                        self.drag_mode = Some(PointerDragMode::ActiveMarquee);
                        self.draw_surface.redraw(cx);
                    }
                }
                return;
            }
            Hit::FingerMove(fe) => {
                self.on_pointer_move(cx, fe.abs);
                return;
            }
            Hit::FingerUp(fe) => {
                self.on_pointer_up(cx, fe.abs, fe.cancelled);
                return;
            }
            _ => {}
        }

        // Headless test fallback when `root.handle_event` is invoked directly without `Cx::call_event_handler`.
        if self.drag_mode.is_some() && cx.fingers.is_area_captured(hit_area) {
            match event {
                Event::MouseMove(mm) => {
                    self.on_pointer_move(cx, mm.abs);
                }
                Event::MouseUp(mu) => {
                    self.on_pointer_up(cx, mu.abs, false);
                }
                _ => {}
            }
        }
    }

    fn draw_walk(&mut self, cx: &mut Cx2d, _scope: &mut Scope, walk: Walk) -> DrawStep {
        if !self.visible {
            return DrawStep::done();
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

        let mut stats = VisibleGraphStats {
            total_nodes: self.state.document().nodes.len(),
            visible_nodes: 0,
            drawn_labels: 0,
            total_edges: self.state.document().edges.len(),
            visible_edges: 0,
            drawn_edges: 0,
            lod_tier: 0,
        };

        if local_view.has_positive_area() && cam.matrix_f32().iter().all(|v| v.is_finite()) {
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
            let danger_accent = self.danger_accent;
            let marquee_fill = self.marquee_fill;
            let marquee_stroke = self.marquee_stroke;
            let ink_foreground = self.ink_foreground;
            let ink_muted = self.ink_muted;

            // 1. Groups (zero heap clones):
            let group_count = self.state.document().groups.len();
            for gi in 0..group_count {
                let grp_rect = self.state.document().groups[gi].rect;
                let (ix0, iy0) = cam.world_to_in_view_f32(WorldPoint::new(grp_rect.x, grp_rect.y));
                let (ix1, iy1) = cam.world_to_in_view_f32(WorldPoint::new(
                    grp_rect.x + grp_rect.w,
                    grp_rect.y + grp_rect.h,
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
                let grp_label = self.state.document().groups[gi].label.as_str();
                if scale >= 0.34 && gr.w >= 48.0 && gr.h >= 24.0 && !grp_label.is_empty() {
                    let grp_label_owned = grp_label.to_owned();
                    let fscale = scale.clamp(0.72, 1.35) as f32;
                    self.draw_group_text.font_scale = fscale;
                    self.draw_group_text.color = ink_muted;
                    let pad_x = (10.0 * scale).clamp(6.0, 14.0);
                    let pad_y = (7.0 * scale).clamp(4.0, 10.0);
                    let max_w = (gr.w - pad_x * 2.0).max(8.0);
                    let disp = truncate_graph_line(
                        cx.cx.cx,
                        &mut self.draw_group_text,
                        &grp_label_owned,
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

            let frustum_tl = cam.world_at(ScreenPoint::new(0.0, 0.0));
            let frustum_br = cam.world_at(ScreenPoint::new(local_view.w, local_view.h));
            let frustum = WorldRect::new(
                frustum_tl.x.min(frustum_br.x) - 32.0,
                frustum_tl.y.min(frustum_br.y) - 32.0,
                (frustum_br.x - frustum_tl.x).abs() + 64.0,
                (frustum_br.y - frustum_tl.y).abs() + 64.0,
            );
            let lod_tier: u8 = if scale >= 0.42 {
                0
            } else if scale >= 0.14 {
                1
            } else {
                2
            };
            stats.lod_tier = lod_tier;
            let chord_only = lod_tier >= 1;

            // 2. Spatially culled Binary Edges & Hyperedge Branches + Hubs (zero per-edge clones!):
            let base_hw = (0.9 * scale.clamp(0.65, 1.6)) as f32;
            let visible_edge_indices = self.state.query_visible_edge_indices(frustum);
            let macro_edge_stride = if lod_tier == 2 && visible_edge_indices.len() > 2048 {
                visible_edge_indices.len().div_ceil(2048)
            } else {
                1
            };
            for (ord, &ei) in visible_edge_indices.iter().enumerate() {
                let edge_id_str = self.state.document().edges[ei].id.as_str();
                let is_sel = self.state.selected_edge() == Some(edge_id_str);
                let hub_opt = self.state.cached_hyper_hub(ei);
                let has_hub = hub_opt.is_some();
                let hub_center = hub_opt.map(|h| h.center);
                let curves = self.state.cached_edge_curves(ei);
                let mut any_visible = false;
                let should_draw_wire = is_sel || has_hub || ord.is_multiple_of(macro_edge_stride);
                let col = if is_sel {
                    primary_accent
                } else if has_hub {
                    edge_active
                } else {
                    Vec4f {
                        x: edge_muted.x,
                        y: edge_muted.y,
                        z: edge_muted.z,
                        w: (edge_muted.w * 0.78).clamp(0.38, 0.88),
                    }
                };
                let hw = if is_sel { base_hw * 1.5 } else { base_hw };
                for curve in curves {
                    let (bx0, by0) =
                        cam.world_to_in_view_f32(WorldPoint::new(curve.bounds.x, curve.bounds.y));
                    let (bx1, by1) = cam.world_to_in_view_f32(WorldPoint::new(
                        curve.bounds.x + curve.bounds.w,
                        curve.bounds.y + curve.bounds.h,
                    ));
                    let sr = ScreenRect::new(
                        turtle_rect.pos.x + bx0 - 6.0,
                        turtle_rect.pos.y + by0 - 6.0,
                        (bx1 - bx0 + 12.0).max(1.0),
                        (by1 - by0 + 12.0).max(1.0),
                    );
                    if sr.intersects(clip_screen) {
                        any_visible = true;
                        if should_draw_wire {
                            Self::draw_curve_lod(
                                &mut self.draw_segment,
                                cx,
                                &cam,
                                &curve.points,
                                col,
                                hw,
                                clip_screen,
                                chord_only,
                            );
                        }
                    }
                }
                if any_visible {
                    stats.visible_edges += 1;
                    if should_draw_wire {
                        stats.drawn_edges += 1;
                    }
                }
                if let Some(h_center) = hub_center {
                    if scale >= 0.14 || is_sel {
                        let (hx, hy) = cam.world_to_in_view_f32(h_center);
                        let hr = (5.5 * scale).clamp(3.0, 8.0);
                        let hsx = turtle_rect.pos.x + hx;
                        let hsy = turtle_rect.pos.y + hy;
                        self.draw_box.fill_color = card_bg;
                        self.draw_box.stroke_color =
                            if is_sel { primary_accent } else { edge_active };
                        self.draw_box.radius = hr as f32;
                        self.draw_box.border_width = 1.75;
                        self.draw_box.has_accent = 0.0;
                        self.draw_box.draw_abs(
                            cx,
                            Rect {
                                pos: dvec2(hsx - hr, hsy - hr),
                                size: dvec2(hr * 2.0, hr * 2.0),
                            },
                        );
                    }
                }
            }

            // 3. Spatially queried visible nodes + ports (near/mid/macro LOD, zero node clones in far/macro!):
            let visible_indices = self.state.query_visible_node_indices(frustum);
            let active_conn = self.state.active_connect().cloned();

            for idx in visible_indices {
                let wr = self
                    .state
                    .effective_node_rect(&self.state.document().nodes[idx]);
                let (ix0, iy0) = cam.world_to_in_view_f32(WorldPoint::new(wr.x, wr.y));
                let (ix1, iy1) =
                    cam.world_to_in_view_f32(WorldPoint::new(wr.x + wr.w, wr.y + wr.h));
                let nr = ScreenRect::new(
                    turtle_rect.pos.x + ix0,
                    turtle_rect.pos.y + iy0,
                    (ix1 - ix0).max(0.0),
                    (iy1 - iy0).max(0.0),
                );
                if !nr.intersects(clip_screen) || nr.w < 1.0 || nr.h < 1.0 {
                    continue;
                }
                stats.visible_nodes += 1;

                let is_sel = self
                    .state
                    .selected_nodes()
                    .contains(&self.state.document().nodes[idx].id);
                let tone = self.state.document().nodes[idx].tone;
                let (has_acc, accent_col) = match tone {
                    ViewportNodeTone::Default => (0.0, card_stroke),
                    ViewportNodeTone::Primary => (1.0, primary_accent),
                    ViewportNodeTone::Success => (1.0, success_accent),
                    ViewportNodeTone::Warning => (1.0, warning_accent),
                };

                if lod_tier == 2 && !is_sel {
                    self.draw_box.fill_color = if has_acc > 0.5 {
                        accent_col
                    } else {
                        card_stroke
                    };
                    self.draw_box.stroke_color = card_stroke;
                    self.draw_box.accent_color = accent_col;
                    self.draw_box.radius = 1.5;
                    self.draw_box.border_width = 0.0;
                    self.draw_box.has_accent = 0.0;
                    self.draw_box.draw_abs(
                        cx,
                        Rect {
                            pos: dvec2(nr.x, nr.y),
                            size: dvec2(nr.w.max(1.5), nr.h.max(1.5)),
                        },
                    );
                    continue;
                }

                self.draw_box.fill_color = card_bg;
                self.draw_box.stroke_color = if is_sel { selected_stroke } else { card_stroke };
                self.draw_box.accent_color = accent_col;
                self.draw_box.radius = (10.0 * scale).clamp(3.0, 14.0) as f32;
                self.draw_box.border_width = if is_sel { 1.85 } else { 1.0 };
                self.draw_box.has_accent = has_acc;
                self.draw_box.draw_abs(
                    cx,
                    Rect {
                        pos: dvec2(nr.x, nr.y),
                        size: dvec2(nr.w, nr.h),
                    },
                );

                if scale < 0.30 {
                    continue;
                }
                let node = self.state.document().nodes[idx].clone();

                // Near/mid LOD labels (`scale >= 0.42`):
                if scale >= 0.42 && nr.w >= 48.0 && nr.h >= 24.0 {
                    stats.drawn_labels += 1;
                    let pad_l = (11.0 * scale).clamp(6.0, 15.0);
                    let pad_r = (9.0 * scale).clamp(5.0, 13.0);
                    let pad_t = (8.0 * scale).clamp(4.0, 12.0);
                    let fscale = scale.clamp(0.62, 1.8) as f32;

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
                        let bw =
                            ((blaid.size_in_lpxs.width * fscale) as f64) + 10.0 * fscale as f64;
                        let bh =
                            ((blaid.size_in_lpxs.height * fscale) as f64) + 4.0 * fscale as f64;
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
                    let tdisp = truncate_graph_line(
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
                        &tdisp,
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

                    if scale >= 0.62 && !node.subtitle.is_empty() {
                        let sub_max_w = (nr.w - pad_l - pad_r).max(10.0);
                        self.draw_node_sub.font_scale = fscale;
                        self.draw_node_sub.color = ink_muted;
                        let sdisp = truncate_graph_line(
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
                            &sdisp,
                        );
                        let sub_y = nr.y + pad_t + title_h + (2.5 * scale).clamp(1.5, 5.0);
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

                    // Subtle header divider above ports:
                    if scale >= 0.55 && (!node.inputs.is_empty() || !node.outputs.is_empty()) {
                        let hdr_y = nr.y + GraphNodeSpec::HEADER_HEIGHT * scale - 2.0 * scale;
                        self.draw_box.fill_color = group_stroke;
                        self.draw_box.stroke_color = group_stroke;
                        self.draw_box.radius = 0.0;
                        self.draw_box.border_width = 0.0;
                        self.draw_box.has_accent = 0.0;
                        self.draw_box.draw_abs(
                            cx,
                            Rect {
                                pos: dvec2(nr.x + 1.0, hdr_y),
                                size: dvec2((nr.w - 2.0).max(1.0), 1.0),
                            },
                        );
                    }
                }

                // Ports (drawn on card left/right borders):
                if scale >= 0.30 {
                    let off = self.state.preview_offset_for(&node.id);
                    let pr = (4.6 * scale).clamp(2.8, 6.5);
                    let fscale = scale.clamp(0.65, 1.65) as f32;
                    for p in node.inputs.iter().chain(node.outputs.iter()) {
                        let Some((pw, _)) = node.port_world_pos(&p.id, off) else {
                            continue;
                        };
                        let (pix, piy) = cam.world_to_in_view_f32(pw);
                        let psx = turtle_rect.pos.x + pix;
                        let psy = turtle_rect.pos.y + piy;
                        let ep = GraphEndpoint::new(&node.id, &p.id);
                        let port_stroke = if let Some(conn) = &active_conn {
                            if conn.source == ep {
                                primary_accent
                            } else if conn.snapped_target.as_ref() == Some(&ep) {
                                if conn.candidate_status.as_ref().is_some_and(Result::is_ok) {
                                    success_accent
                                } else {
                                    danger_accent
                                }
                            } else {
                                selected_stroke
                            }
                        } else {
                            selected_stroke
                        };
                        self.draw_box.fill_color = card_bg;
                        self.draw_box.stroke_color = port_stroke;
                        self.draw_box.radius = pr as f32;
                        self.draw_box.border_width = 1.6;
                        self.draw_box.has_accent = 0.0;
                        self.draw_box.draw_abs(
                            cx,
                            Rect {
                                pos: dvec2(psx - pr, psy - pr),
                                size: dvec2(pr * 2.0, pr * 2.0),
                            },
                        );

                        if scale >= 0.72 && nr.w >= 110.0 && !p.label.is_empty() {
                            self.draw_port_text.font_scale = fscale;
                            self.draw_port_text.color = ink_muted;
                            let slot_w = (nr.w * 0.45 - 10.0 * scale).max(16.0);
                            let pdisp = truncate_graph_line(
                                cx.cx.cx,
                                &mut self.draw_port_text,
                                &p.label,
                                slot_w,
                            );
                            let plaid = self.draw_port_text.layout(
                                cx,
                                0.0,
                                0.0,
                                None,
                                false,
                                Align::default(),
                                &pdisp,
                            );
                            let pw_px = (plaid.size_in_lpxs.width * fscale) as f64;
                            let ph_px = (plaid.size_in_lpxs.height * fscale) as f64;
                            let lx = match p.side {
                                GraphPortSide::Input => psx + pr + 4.0 * scale,
                                GraphPortSide::Output => {
                                    (psx - pr - 4.0 * scale - pw_px).max(nr.x + 6.0)
                                }
                            };
                            cx.begin_turtle(
                                Walk::fixed(slot_w + 4.0, ph_px + 2.0)
                                    .with_abs_pos(dvec2(lx, psy - ph_px * 0.5)),
                                Layout {
                                    clip_x: true,
                                    clip_y: true,
                                    ..Layout::default()
                                },
                            );
                            self.draw_port_text
                                .draw_walk_laidout(cx, Walk::fit(), &plaid);
                            cx.end_turtle();
                        }
                    }
                }
            }

            // 4. Active connection preview cable:
            if let Some(conn) = active_conn {
                let (p0, p3) = match conn.source_side {
                    GraphPortSide::Output => (conn.source_world, conn.cursor_world),
                    GraphPortSide::Input => (conn.cursor_world, conn.source_world),
                };
                let preview_curve = ProjectedEdgeCurve::cubic("preview".to_owned(), p0, p3, false);
                let col = match &conn.candidate_status {
                    Some(Ok(_)) => success_accent,
                    Some(Err(_)) => danger_accent,
                    None => primary_accent,
                };
                Self::draw_curve_lod(
                    &mut self.draw_segment,
                    cx,
                    &cam,
                    &preview_curve.points,
                    col,
                    base_hw * 1.35,
                    clip_screen,
                    false,
                );
            }

            // 5. Active marquee selection box:
            if let Some(m) = self.state.active_marquee() {
                let mr = m.world_rect();
                let (mx0, my0) = cam.world_to_in_view_f32(WorldPoint::new(mr.x, mr.y));
                let (mx1, my1) =
                    cam.world_to_in_view_f32(WorldPoint::new(mr.x + mr.w, mr.y + mr.h));
                let sx = turtle_rect.pos.x + mx0.min(mx1);
                let sy = turtle_rect.pos.y + my0.min(my1);
                let sw = (mx1 - mx0).abs().max(1.0);
                let sh = (my1 - my0).abs().max(1.0);
                self.draw_box.fill_color = marquee_fill;
                self.draw_box.stroke_color = marquee_stroke;
                self.draw_box.radius = 4.0;
                self.draw_box.border_width = 1.0;
                self.draw_box.has_accent = 0.0;
                self.draw_box.draw_abs(
                    cx,
                    Rect {
                        pos: dvec2(sx, sy),
                        size: dvec2(sw, sh),
                    },
                );
            }
        }

        self.last_stats = stats;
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

impl KitNodeGraphRef {
    pub fn focus(&self, cx: &mut Cx) {
        if let Some(g) = self.borrow() {
            let area = g.draw_surface.area();
            if g.enabled && !area.is_empty() {
                cx.set_key_focus(area);
            }
        }
    }

    pub fn focused(&self, cx: &Cx) -> bool {
        self.borrow().is_some_and(|g| {
            !g.draw_surface.area().is_empty() && cx.has_key_focus(g.draw_surface.area())
        })
    }

    pub fn with_state<R>(&self, f: impl FnOnce(&NodeGraphState) -> R) -> Option<R> {
        self.borrow().map(|g| f(g.state()))
    }

    pub fn with_state_mut<R>(
        &self,
        cx: &mut Cx,
        f: impl FnOnce(&mut NodeGraphState) -> R,
    ) -> Option<R> {
        self.borrow_mut().map(|mut g| {
            let out = f(&mut g.state);
            g.draw_surface.redraw(cx);
            out
        })
    }

    pub fn enabled(&self) -> bool {
        self.borrow().is_some_and(|g| g.enabled())
    }

    pub fn additive_mode(&self) -> bool {
        self.borrow().is_some_and(|g| g.additive_mode)
    }

    pub fn set_additive_mode(&self, additive: bool) {
        if let Some(mut g) = self.borrow_mut() {
            g.additive_mode = additive;
        }
    }

    pub fn set_disabled(&self, cx: &mut Cx, disabled: bool) {
        if let Some(mut g) = self.borrow_mut() {
            g.set_disabled(cx, disabled);
        }
    }

    pub fn camera_state(&self) -> CanvasCameraState {
        self.borrow().map(|g| g.camera_state()).unwrap_or_default()
    }

    pub fn set_default_camera(&self, default_camera: CanvasCameraState) {
        if let Some(mut g) = self.borrow_mut() {
            g.set_default_camera(default_camera);
        }
    }

    pub fn set_zoom_bounds(&self, cx: &mut Cx, min_zoom: f64, max_zoom: f64) {
        if let Some(mut g) = self.borrow_mut() {
            g.set_zoom_bounds(cx, min_zoom, max_zoom);
        }
    }

    pub fn set_camera(&self, cx: &mut Cx, camera: CanvasCameraState) {
        if let Some(mut g) = self.borrow_mut() {
            g.set_camera(cx, camera);
        }
    }

    pub fn center_on_world(&self, cx: &mut Cx, world_center: WorldPoint) {
        if let Some(mut g) = self.borrow_mut() {
            g.center_on_world(cx, world_center);
        }
    }

    pub fn set_document(
        &self,
        cx: &mut Cx,
        doc: NodeGraphDocument,
    ) -> Option<(u64, GraphAbortReason)> {
        self.borrow_mut().and_then(|mut g| g.set_document(cx, doc))
    }

    pub fn document(&self) -> NodeGraphDocument {
        self.borrow()
            .map(|g| g.state().document().clone())
            .unwrap_or_default()
    }

    pub fn selected_nodes(&self) -> Vec<String> {
        self.borrow()
            .map(|g| g.state().selected_nodes().iter().cloned().collect())
            .unwrap_or_default()
    }

    pub fn selected_edge(&self) -> Option<String> {
        self.borrow()
            .and_then(|g| g.state().selected_edge().map(str::to_owned))
    }

    pub fn set_selected_nodes(&self, cx: &mut Cx, ids: impl IntoIterator<Item = String>) {
        if let Some(mut g) = self.borrow_mut() {
            g.set_selected_nodes(cx, ids);
        }
    }

    pub fn accept_move(&self, cx: &mut Cx, tx_id: u64, updated_doc: NodeGraphDocument) -> bool {
        self.borrow_mut()
            .is_some_and(|mut g| g.accept_move(cx, tx_id, updated_doc))
    }

    pub fn reject_move(&self, cx: &mut Cx, reason: impl Into<String>) -> Option<u64> {
        self.borrow_mut()
            .and_then(|mut g| g.reject_move(cx, reason))
    }

    pub fn last_render_stats(&self) -> VisibleGraphStats {
        self.borrow()
            .map(|g| g.last_render_stats())
            .unwrap_or_default()
    }

    pub fn live_screen_rect(&self, cx: &Cx) -> ScreenRect {
        self.borrow()
            .map(|g| g.live_screen_rect(cx))
            .unwrap_or_default()
    }

    pub fn node_screen_rect(&self, cx: &Cx, node_id: &str) -> Option<ScreenRect> {
        self.borrow().and_then(|g| g.node_screen_rect(cx, node_id))
    }

    pub fn port_screen_point(&self, cx: &Cx, node_id: &str, port_id: &str) -> Option<ScreenPoint> {
        self.borrow()
            .and_then(|g| g.port_screen_point(cx, node_id, port_id))
    }

    pub fn controls_state(&self) -> makepad_kit_model::GraphControlsState {
        self.borrow()
            .map(|g| g.controls_state())
            .unwrap_or_default()
    }

    pub fn execute_viewport_command(
        &self,
        cx: &mut Cx,
        cmd: ViewportCommand,
    ) -> Option<ViewportChange> {
        self.borrow_mut()
            .map(|mut g| g.execute_viewport_command(cx, cmd))
    }

    pub fn apply_viewport_command_and_emit(
        &self,
        cx: &mut Cx,
        cmd: ViewportCommand,
    ) -> Option<ViewportChange> {
        self.borrow_mut()
            .map(|mut g| g.apply_viewport_command_and_emit(cx, cmd))
    }

    pub fn viewport_changed(&self, actions: &Actions) -> Option<ViewportChange> {
        for act in actions.filter_widget_actions(self.widget_uid()) {
            if let KitNodeGraphAction::ViewportChanged(vc) = act.cast() {
                return Some(vc);
            }
        }
        None
    }

    pub fn selection_changed(&self, actions: &Actions) -> Option<Vec<String>> {
        for act in actions.filter_widget_actions(self.widget_uid()) {
            if let KitNodeGraphAction::SelectionChanged(ids) = act.cast() {
                return Some(ids);
            }
        }
        None
    }

    pub fn edge_selected(&self, actions: &Actions) -> Option<String> {
        for act in actions.filter_widget_actions(self.widget_uid()) {
            if let KitNodeGraphAction::EdgeSelected(eid) = act.cast() {
                return Some(eid);
            }
        }
        None
    }

    pub fn move_commit_requested(&self, actions: &Actions) -> Option<GraphMoveCommit> {
        for act in actions.filter_widget_actions(self.widget_uid()) {
            if let KitNodeGraphAction::MoveCommitRequested(c) = act.cast() {
                return Some(c);
            }
        }
        None
    }

    pub fn connect_commit_requested(&self, actions: &Actions) -> Option<GraphConnectCommit> {
        for act in actions.filter_widget_actions(self.widget_uid()) {
            if let KitNodeGraphAction::ConnectCommitRequested(c) = act.cast() {
                return Some(c);
            }
        }
        None
    }

    pub fn connect_rejected(
        &self,
        actions: &Actions,
    ) -> Option<(GraphEndpoint, Option<GraphEndpoint>, GraphConnectReject)> {
        for act in actions.filter_widget_actions(self.widget_uid()) {
            if let KitNodeGraphAction::ConnectRejected { from, to, reason } = act.cast() {
                return Some((from, to, reason));
            }
        }
        None
    }

    pub fn transaction_aborted(
        &self,
        actions: &Actions,
    ) -> Option<(Option<u64>, GraphAbortReason)> {
        for act in actions.filter_widget_actions(self.widget_uid()) {
            if let KitNodeGraphAction::TransactionAborted { tx_id, reason } = act.cast() {
                return Some((tx_id, reason));
            }
        }
        None
    }
}
