//! Isolated Candidate Experiments (`K-057`..`K-064`, `HANDOFF.md` §10).
//!
//! Compiled **ONLY** when `features = ["candidates"]` is explicitly enabled (`default = []` keeps
//! resident `makepad-kit` and the 56-component Web Portal 100% free of experimental candidate code).

use crate::{components::host::resolved_area_rect, makepad_widgets::*, navigation};
pub use makepad_kit_model::{
    parse_math_expression, ChartPlottedVertex, ChartSample, ChartSeriesModel, ChartSummaryTable,
    CodeEditorExperiment, EdgeEditorModel, EdgeHitResult, EdgePoint, EditableEdgeSpec,
    ImageAssetMeta, ImageFitMode, ImageLoadTicket, ImageRejectError, ImageViewerModel,
    KanbanBoardModel, KanbanCard, KanbanColumn, KanbanMoveIntent, KanbanMoveReject, MathAst,
    MathErrorKind, MathEvalOutcome, RichParagraph, RichSelection, RichStyleMarks, RichStyleRange,
    RichTextEditorExperiment, SyntaxEngineStatus, TreeSelectModel, TreeSelectNodeSpec,
    TreeSelectRow, MAX_MATH_NESTING_DEPTH, MAX_MATH_SOURCE_CHARS,
};

script_mod! {
    use mod.prelude.widgets_internal.*
    use mod.widgets.*
    let p = mod.kit.palette

    mod.kit.DrawCandidateBoxBase = #(DrawCandidateBox::script_component(vm))
    set_type_default() do #(DrawCandidateBox::script_shader(vm)){
        ..mod.draw.DrawQuad
    }

    mod.kit.DrawCandidateSegmentBase = #(DrawCandidateSegment::script_component(vm))
    set_type_default() do #(DrawCandidateSegment::script_shader(vm)){
        ..mod.draw.DrawQuad
    }

    mod.kit.KitChartExperimentBase = #(KitChartExperiment::register_widget(vm))
    mod.kit.KitChartExperiment = set_type_default() do mod.kit.KitChartExperimentBase{
        width: Fill
        height: 186.0
        clip_x: false
        clip_y: false
        buckets: 72
        naive_stride_mode: false
        a11y_name: "Telemetry extrema chart"

        draw_box +: {
            fill_color: p.surface
            stroke_color: p.border
            radius: 10.0
            border_width: 1.0
            focus: 0.0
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
                let half = self.rect_size * 0.5
                let r = min(self.radius, min(half.x, half.y))
                let d = abs(q - half) - half + vec2(r)
                let dist = length(max(d, vec2(0.0))) + min(max(d.x, d.y), 0.0) - r
                let bw = max(self.border_width, 1.0 / dpi)
                let out_cov = clamp(0.5 - dist * dpi, 0.0, 1.0)
                let in_cov = clamp(0.5 - (dist + bw) * dpi, 0.0, 1.0)
                let halo = clamp(0.5 - (dist - 3.0) * dpi, 0.0, 1.0) - out_cov
                let stroke = mix(self.stroke_color, self.focus_stroke, self.focus)
                return Pal.premul(self.fill_color) * in_cov
                    + Pal.premul(stroke) * (out_cov - in_cov)
                    + Pal.premul(self.halo_color) * halo * self.focus
            }
        }

        draw_seg +: {
            line_color: p.foreground
            half_width: 0.85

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

        draw_marker +: {
            fill_color: p.info_ink
            stroke_color: p.surface
            radius: 4.5
            border_width: 1.5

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
                return Pal.premul(self.fill_color) * in_cov
                    + Pal.premul(self.stroke_color) * (out_cov - in_cov)
            }
        }

        surface_bg: p.surface
        border_col: p.border
        series_col: p.foreground
        naive_col: p.warning_ink
        zero_col: p.separator
        cursor_col: p.info_ink
    }

    mod.kit.KitImageViewerExperimentBase = #(KitImageViewerExperiment::register_widget(vm))
    mod.kit.KitImageViewerExperiment = set_type_default() do mod.kit.KitImageViewerExperimentBase{
        width: Fill
        height: 170.0
        clip_x: false
        clip_y: false
        a11y_name: "Image viewer experiment"

        draw_frame +: {
            fill_color: p.secondary
            stroke_color: p.border
            radius: 10.0
            border_width: 1.0
            focus: 0.0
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
                let half = self.rect_size * 0.5
                let r = min(self.radius, min(half.x, half.y))
                let d = abs(q - half) - half + vec2(r)
                let dist = length(max(d, vec2(0.0))) + min(max(d.x, d.y), 0.0) - r
                let bw = max(self.border_width, 1.0 / dpi)
                let out_cov = clamp(0.5 - dist * dpi, 0.0, 1.0)
                let in_cov = clamp(0.5 - (dist + bw) * dpi, 0.0, 1.0)
                let halo = clamp(0.5 - (dist - 3.0) * dpi, 0.0, 1.0) - out_cov
                let stroke = mix(self.stroke_color, self.focus_stroke, self.focus)
                return Pal.premul(self.fill_color) * in_cov
                    + Pal.premul(stroke) * (out_cov - in_cov)
                    + Pal.premul(self.halo_color) * halo * self.focus
            }
        }

        draw_canvas +: {
            fill_color: p.card
            stroke_color: p.info_ink
            radius: 6.0
            border_width: 1.5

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
                let gx = mod(floor(q.x / 12.0) + floor(q.y / 12.0), 2.0)
                let checker = mix(self.fill_color, self.stroke_color, gx * 0.14)
                return Pal.premul(checker) * in_cov
                    + Pal.premul(self.stroke_color) * (out_cov - in_cov)
            }
        }

        draw_caption +: {
            ink_centered: false
            color_dither: 0.0
            color: p.foreground
            max_lines: 1
            text_overflow: TextOverflow.Ellipsis
            text_style: mod.kit.medium{
                font_size: 9.5
                line_spacing: 1.15
            }
        }

        bg_col: p.secondary
        border_col: p.border
        card_col: p.card
        accent_col: p.info_ink
        error_col: p.destructive
        ink_col: p.foreground
    }

    mod.kit.KitEdgeEditorExperimentBase = #(KitEdgeEditorExperiment::register_widget(vm))
    mod.kit.KitEdgeEditorExperiment = set_type_default() do mod.kit.KitEdgeEditorExperimentBase{
        width: Fill
        height: 210.0
        clip_x: false
        clip_y: false
        a11y_name: "Multi-segment edge waypoint editor"

        draw_surface +: {
            fill_color: p.surface
            stroke_color: p.border
            radius: 10.0
            border_width: 1.0
            focus: 0.0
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
                let half = self.rect_size * 0.5
                let r = min(self.radius, min(half.x, half.y))
                let d = abs(q - half) - half + vec2(r)
                let dist = length(max(d, vec2(0.0))) + min(max(d.x, d.y), 0.0) - r
                let bw = max(self.border_width, 1.0 / dpi)
                let out_cov = clamp(0.5 - dist * dpi, 0.0, 1.0)
                let in_cov = clamp(0.5 - (dist + bw) * dpi, 0.0, 1.0)
                let halo = clamp(0.5 - (dist - 3.0) * dpi, 0.0, 1.0) - out_cov
                let stroke = mix(self.stroke_color, self.focus_stroke, self.focus)
                return Pal.premul(self.fill_color) * in_cov
                    + Pal.premul(stroke) * (out_cov - in_cov)
                    + Pal.premul(self.halo_color) * halo * self.focus
            }
        }

        draw_seg +: {
            line_color: p.foreground
            half_width: 1.15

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

        draw_handle +: {
            fill_color: p.card
            stroke_color: p.info_ink
            radius: 6.0
            border_width: 2.0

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
                return Pal.premul(self.fill_color) * in_cov
                    + Pal.premul(self.stroke_color) * (out_cov - in_cov)
            }
        }

        surface_col: p.surface
        border_col: p.border
        edge_col: p.foreground
        handle_fill: p.card
        handle_stroke: p.info_ink
        endpoint_col: p.success_ink
    }
}

#[derive(Script, ScriptHook)]
#[repr(C)]
pub struct DrawCandidateBox {
    #[deref]
    draw_super: DrawQuad,
    #[live]
    pub fill_color: Vec4f,
    #[live]
    pub stroke_color: Vec4f,
    #[live(8.0)]
    pub radius: f32,
    #[live(1.0)]
    pub border_width: f32,
    #[live]
    pub focus: f32,
}

#[derive(Script, ScriptHook)]
#[repr(C)]
pub struct DrawCandidateSegment {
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
    #[live(1.0)]
    pub half_width: f32,
}

// ============================================================================
// K-057 KitChartExperiment Widget
// ============================================================================

#[derive(Clone, Debug, PartialEq, Default)]
pub enum KitChartExperimentAction {
    #[default]
    None,
    PointInspected(ChartSample),
}

#[derive(Script, Widget)]
pub struct KitChartExperiment {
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
    draw_box: DrawCandidateBox,
    #[live]
    draw_seg: DrawCandidateSegment,
    #[live]
    draw_marker: DrawCandidateBox,
    #[live(72)]
    buckets: usize,
    #[live(false)]
    naive_stride_mode: bool,
    #[live]
    a11y_name: ArcStringMut,
    #[live]
    surface_bg: Vec4f,
    #[live]
    border_col: Vec4f,
    #[live]
    series_col: Vec4f,
    #[live]
    naive_col: Vec4f,
    #[live]
    zero_col: Vec4f,
    #[live]
    cursor_col: Vec4f,

    #[rust]
    model: Option<ChartSeriesModel>,
    #[rust]
    runtime_naive: Option<bool>,
    #[rust]
    runtime_buckets: Option<usize>,
    #[rust]
    last_plotted_count: usize,
}

impl ScriptHook for KitChartExperiment {
    fn on_after_apply(
        &mut self,
        _vm: &mut ScriptVm,
        apply: &Apply,
        _scope: &mut Scope,
        _value: ScriptValue,
    ) {
        if self.model.is_none() {
            self.model = Some(ChartSeriesModel::sample_dense_10k_with_outliers_and_gaps());
        }
        if apply.is_reload() {
            if let Some(n) = self.runtime_naive {
                self.naive_stride_mode = n;
            }
            if let Some(b) = self.runtime_buckets {
                self.buckets = b;
            }
        }
    }
}

impl KitChartExperiment {
    fn model_mut(&mut self) -> &mut ChartSeriesModel {
        self.model
            .get_or_insert_with(ChartSeriesModel::sample_dense_10k_with_outliers_and_gaps)
    }

    pub fn model(&self) -> Option<&ChartSeriesModel> {
        self.model.as_ref()
    }

    pub const fn last_plotted_count(&self) -> usize {
        self.last_plotted_count
    }

    pub fn set_naive_stride_mode(&mut self, cx: &mut Cx, naive: bool) {
        self.naive_stride_mode = naive;
        self.runtime_naive = Some(naive);
        self.draw_box.redraw(cx);
    }

    pub fn set_zoom_range(&mut self, cx: &mut Cx, start: usize, end: usize) {
        self.model_mut().set_zoom_range(start, end);
        self.draw_box.redraw(cx);
    }

    pub fn step_cursor(&mut self, cx: &mut Cx, delta: isize) -> ChartSample {
        let s = self.model_mut().step_keyboard_cursor(delta);
        self.draw_box.redraw(cx);
        s
    }

    fn current_plotted(&self) -> Vec<ChartPlottedVertex> {
        let Some(ref m) = self.model else {
            return Vec::new();
        };
        let b = self.buckets.clamp(8, 2048);
        if self.naive_stride_mode {
            m.downsample_naive_stride(b)
        } else {
            m.downsample_extrema_preserving(b)
        }
    }
}

impl Widget for KitChartExperiment {
    fn handle_event(&mut self, cx: &mut Cx, event: &Event, _scope: &mut Scope) {
        let uid = self.widget_uid();
        let area = self.draw_box.area();
        match event {
            Event::KeyFocus(kf) if kf.prev == area || kf.focus == area => {
                self.draw_box.redraw(cx);
            }
            _ => {}
        }
        match event.hits(cx, area) {
            Hit::FingerDown(fe) if fe.is_primary_hit() => {
                navigation::set_keyboard_modality(cx, false);
                cx.set_key_focus(area);
                let rect = resolved_area_rect(cx, area).unwrap_or_default();
                let pad = 12.0;
                let inner_w = (rect.size.x - pad * 2.0).max(1.0);
                let inner_h = (rect.size.y - pad * 2.0).max(1.0);
                let nx = ((fe.abs.x - (rect.pos.x + pad)) / inner_w).clamp(0.0, 1.0);
                let ny = ((fe.abs.y - (rect.pos.y + pad)) / inner_h).clamp(0.0, 1.0);
                let plotted = self.current_plotted();
                if let Some(ref mut m) = self.model {
                    let sum = m.accessible_summary();
                    let y0 = sum.min_sample.map_or(-100.0, |(_, y)| y);
                    let y1 = sum.max_sample.map_or(100.0, |(_, y)| y);
                    if let Some(hit) = m.hit_back_original_index(&plotted, nx, ny, (y0, y1)) {
                        let delta = hit.original_index as isize - m.active_index() as isize;
                        let smp = m.step_keyboard_cursor(delta);
                        self.draw_box.redraw(cx);
                        cx.widget_action(uid, KitChartExperimentAction::PointInspected(smp));
                    }
                }
            }
            Hit::KeyDown(ke) => {
                let delta = match ke.key_code {
                    KeyCode::ArrowLeft => Some(if ke.modifiers.shift { -25 } else { -1 }),
                    KeyCode::ArrowRight => Some(if ke.modifiers.shift { 25 } else { 1 }),
                    _ => None,
                };
                if let Some(d) = delta {
                    navigation::set_keyboard_modality(cx, true);
                    let smp = self.step_cursor(cx, d);
                    cx.widget_action(uid, KitChartExperimentAction::PointInspected(smp));
                }
            }
            _ => {}
        }
    }

    fn draw_walk(&mut self, cx: &mut Cx2d, _scope: &mut Scope, walk: Walk) -> DrawStep {
        let _ = self.model_mut();
        cx.begin_turtle(walk, self.layout);
        let rect = cx.turtle().rect();
        let focused =
            cx.has_key_focus(self.draw_box.area()) && navigation::is_keyboard_modality(cx);
        self.draw_box.fill_color = self.surface_bg;
        self.draw_box.stroke_color = self.border_col;
        self.draw_box.focus = if focused { 1.0 } else { 0.0 };
        self.draw_box.draw_abs(cx, rect);
        cx.add_nav_stop(
            self.draw_box.area(),
            makepad_widgets::makepad_draw::nav::NavRole::Slider,
            Inset::default(),
        );

        let pad = 12.0;
        let inner = Rect {
            pos: dvec2(rect.pos.x + pad, rect.pos.y + pad),
            size: dvec2(
                (rect.size.x - pad * 2.0).max(1.0),
                (rect.size.y - pad * 2.0).max(1.0),
            ),
        };

        let plotted = self.current_plotted();
        self.last_plotted_count = plotted.len();
        if let Some(ref m) = self.model {
            let sum = m.accessible_summary();
            let y_min = sum.min_sample.map_or(-100.0, |(_, y)| y) - 20.0;
            let y_max = sum.max_sample.map_or(100.0, |(_, y)| y) + 20.0;
            let y_span = (y_max - y_min).max(1e-6);
            let (zs, ze) = m.zoom_range();
            let x_min = m.samples()[zs].x;
            let x_span = (m.samples()[ze - 1].x - x_min).max(1e-6);

            // Zero baseline:
            if y_min <= 0.0 && y_max >= 0.0 {
                let zy = inner.pos.y + (1.0 - ((0.0 - y_min) / y_span)) * inner.size.y;
                self.draw_seg.line_color = self.zero_col;
                self.draw_seg.half_width = 0.55;
                self.draw_seg.ax = 0.0;
                self.draw_seg.ay = (zy - inner.pos.y) as f32;
                self.draw_seg.bx = inner.size.x as f32;
                self.draw_seg.by = (zy - inner.pos.y) as f32;
                self.draw_seg.draw_abs(cx, inner);
            }

            // Polyline segments (disjoint across `segment_id` gaps!):
            let line_col = if self.naive_stride_mode {
                self.naive_col
            } else {
                self.series_col
            };
            for pair in plotted.windows(2) {
                if pair[0].segment_id != pair[1].segment_id {
                    continue;
                }
                let x0 = ((pair[0].x - x_min) / x_span) * inner.size.x;
                let y0 = (1.0 - ((pair[0].y - y_min) / y_span)) * inner.size.y;
                let x1 = ((pair[1].x - x_min) / x_span) * inner.size.x;
                let y1 = (1.0 - ((pair[1].y - y_min) / y_span)) * inner.size.y;
                let min_x = x0.min(x1) - 3.0;
                let min_y = y0.min(y1) - 3.0;
                let max_x = x0.max(x1) + 3.0;
                let max_y = y0.max(y1) + 3.0;
                let seg_rect = Rect {
                    pos: dvec2(inner.pos.x + min_x, inner.pos.y + min_y),
                    size: dvec2((max_x - min_x).max(2.0), (max_y - min_y).max(2.0)),
                };
                self.draw_seg.line_color = line_col;
                self.draw_seg.half_width = 0.9;
                self.draw_seg.ax = (x0 - min_x) as f32;
                self.draw_seg.ay = (y0 - min_y) as f32;
                self.draw_seg.bx = (x1 - min_x) as f32;
                self.draw_seg.by = (y1 - min_y) as f32;
                self.draw_seg.draw_abs(cx, seg_rect);
            }

            // Active sample crosshair & marker:
            if let Some((_, ax_val, Some(ay_val))) = sum.active_sample {
                let px = inner.pos.x + ((ax_val - x_min) / x_span) * inner.size.x;
                let py = inner.pos.y + (1.0 - ((ay_val - y_min) / y_span)) * inner.size.y;
                self.draw_marker.fill_color = self.cursor_col;
                self.draw_marker.stroke_color = self.surface_bg;
                self.draw_marker.draw_abs(
                    cx,
                    Rect {
                        pos: dvec2(px - 4.5, py - 4.5),
                        size: dvec2(9.0, 9.0),
                    },
                );
            }
        }
        cx.end_turtle();
        DrawStep::done()
    }

    fn semantics(&self, _cx: &Cx, node: &mut a11y_tree::Node) {
        node.role = a11y_tree::Role::Group;
        node.name = self.a11y_name.as_ref().to_owned();
        if let Some(ref m) = self.model {
            let s = m.accessible_summary();
            node.value = format!(
                "range={}..{} gaps={} active={:?}",
                s.visible_range.0, s.visible_range.1, s.gap_count, s.active_sample
            );
        }
    }
}

impl KitChartExperimentRef {
    pub fn point_inspected(&self, actions: &Actions) -> Option<ChartSample> {
        let item = actions.find_widget_action(self.widget_uid())?;
        match item.cast::<KitChartExperimentAction>() {
            KitChartExperimentAction::PointInspected(s) => Some(s),
            KitChartExperimentAction::None => None,
        }
    }
}

// ============================================================================
// K-061 KitImageViewerExperiment Widget
// ============================================================================

#[derive(Script, Widget)]
pub struct KitImageViewerExperiment {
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
    draw_frame: DrawCandidateBox,
    #[live]
    draw_canvas: DrawCandidateBox,
    #[live]
    draw_caption: DrawText,
    #[live]
    a11y_name: ArcStringMut,
    #[live]
    bg_col: Vec4f,
    #[live]
    border_col: Vec4f,
    #[live]
    card_col: Vec4f,
    #[live]
    accent_col: Vec4f,
    #[live]
    error_col: Vec4f,
    #[live]
    ink_col: Vec4f,

    #[rust]
    viewer: Option<ImageViewerModel>,
    #[rust]
    drag_last: Option<Vec2d>,
}

impl ScriptHook for KitImageViewerExperiment {
    fn on_after_apply(
        &mut self,
        _vm: &mut ScriptVm,
        _apply: &Apply,
        _scope: &mut Scope,
        _value: ScriptValue,
    ) {
        if self.viewer.is_none() {
            let mut v = ImageViewerModel::new(4096, 32 * 1024 * 1024, 48 * 1024 * 1024);
            let t = v.begin_load("telemetry-heatmap-1600x900");
            let _ = v.complete_load(
                &t,
                Ok(ImageAssetMeta::new("telemetry-heatmap-1600x900", 1600, 900)),
            );
            v.set_fit_to_window((360.0, 140.0));
            self.viewer = Some(v);
        }
    }
}

impl KitImageViewerExperiment {
    pub fn viewer_mut(&mut self) -> &mut ImageViewerModel {
        self.viewer.get_or_insert_with(ImageViewerModel::default)
    }

    pub fn redraw(&mut self, cx: &mut Cx) {
        self.draw_frame.redraw(cx);
    }
}

impl Widget for KitImageViewerExperiment {
    fn handle_event(&mut self, cx: &mut Cx, event: &Event, _scope: &mut Scope) {
        let area = self.draw_frame.area();
        if let Event::KeyFocus(kf) = event {
            if kf.prev == area || kf.focus == area {
                self.draw_frame.redraw(cx);
            }
        }
        match event.hits(cx, area) {
            Hit::FingerDown(fe) if fe.is_primary_hit() => {
                navigation::set_keyboard_modality(cx, false);
                cx.set_key_focus(area);
                self.drag_last = Some(fe.abs);
            }
            Hit::FingerMove(fe) => {
                if let Some(prev) = self.drag_last {
                    let dx = fe.abs.x - prev.x;
                    let dy = fe.abs.y - prev.y;
                    self.drag_last = Some(fe.abs);
                    self.viewer_mut().pan_by(dx, dy);
                    self.draw_frame.redraw(cx);
                }
            }
            Hit::FingerUp(_) => {
                self.drag_last = None;
            }
            Hit::KeyDown(ke) => {
                navigation::set_keyboard_modality(cx, true);
                match ke.key_code {
                    KeyCode::Equals | KeyCode::NumpadAdd => {
                        self.viewer_mut().zoom_by(1.25);
                        self.draw_frame.redraw(cx);
                    }
                    KeyCode::Minus | KeyCode::NumpadSubtract => {
                        self.viewer_mut().zoom_by(0.8);
                        self.draw_frame.redraw(cx);
                    }
                    KeyCode::Key0 => {
                        self.viewer_mut().set_original_1_to_1();
                        self.draw_frame.redraw(cx);
                    }
                    KeyCode::ArrowLeft => {
                        self.viewer_mut().pan_by(-16.0, 0.0);
                        self.draw_frame.redraw(cx);
                    }
                    KeyCode::ArrowRight => {
                        self.viewer_mut().pan_by(16.0, 0.0);
                        self.draw_frame.redraw(cx);
                    }
                    _ => {}
                }
            }
            _ => {}
        }
    }

    fn draw_walk(&mut self, cx: &mut Cx2d, _scope: &mut Scope, walk: Walk) -> DrawStep {
        let _ = self.viewer_mut();
        cx.begin_turtle(walk, self.layout);
        let rect = cx.turtle().rect();
        let focused =
            cx.has_key_focus(self.draw_frame.area()) && navigation::is_keyboard_modality(cx);
        self.draw_frame.fill_color = self.bg_col;
        self.draw_frame.stroke_color = self.border_col;
        self.draw_frame.focus = if focused { 1.0 } else { 0.0 };
        self.draw_frame.draw_abs(cx, rect);
        cx.add_nav_stop(
            self.draw_frame.area(),
            makepad_widgets::makepad_draw::nav::NavRole::Slider,
            Inset::default(),
        );

        if let Some(ref v) = self.viewer {
            if let Some(img) = v.active_image() {
                let avail_h = (rect.size.y - 38.0).max(28.0);
                let disp_w = ((img.width_px as f64) * v.zoom()).clamp(36.0, rect.size.x - 24.0);
                let disp_h = ((img.height_px as f64) * v.zoom()).clamp(28.0, avail_h);
                let cx_pt =
                    rect.pos.x + (rect.size.x - disp_w) * 0.5 + v.pan().0.clamp(-80.0, 80.0);
                let cy_pt =
                    rect.pos.y + 28.0 + (avail_h - disp_h) * 0.5 + v.pan().1.clamp(-30.0, 30.0);
                self.draw_canvas.fill_color = self.card_col;
                self.draw_canvas.stroke_color = self.accent_col;
                self.draw_canvas.draw_abs(
                    cx,
                    Rect {
                        pos: dvec2(cx_pt, cy_pt),
                        size: dvec2(disp_w, disp_h),
                    },
                );
                let label = format!(
                    "{} ({}×{} · {:.0}%)",
                    img.id,
                    img.width_px,
                    img.height_px,
                    v.zoom() * 100.0
                );
                self.draw_caption.color = self.ink_col;
                self.draw_caption
                    .draw_abs(cx, dvec2(rect.pos.x + 12.0, rect.pos.y + 10.0), &label);
            } else if let Some(err) = v.last_error() {
                self.draw_canvas.fill_color = self.card_col;
                self.draw_canvas.stroke_color = self.error_col;
                self.draw_canvas.draw_abs(
                    cx,
                    Rect {
                        pos: dvec2(rect.pos.x + 16.0, rect.pos.y + 30.0),
                        size: dvec2(
                            (rect.size.x - 32.0).max(40.0),
                            (rect.size.y - 46.0).max(32.0),
                        ),
                    },
                );
                let msg = format!("Image Rejected: {err:?}");
                self.draw_caption.color = self.error_col;
                self.draw_caption
                    .draw_abs(cx, dvec2(rect.pos.x + 24.0, rect.pos.y + 42.0), &msg);
            } else {
                self.draw_caption.color = self.ink_col;
                self.draw_caption.draw_abs(
                    cx,
                    dvec2(rect.pos.x + 14.0, rect.pos.y + 14.0),
                    "Viewer closed · LRU cache released (0 B)",
                );
            }
        }
        cx.end_turtle();
        DrawStep::done()
    }

    fn semantics(&self, _cx: &Cx, node: &mut a11y_tree::Node) {
        node.role = a11y_tree::Role::Group;
        node.name = self.a11y_name.as_ref().to_owned();
    }
}

// ============================================================================
// K-062 KitEdgeEditorExperiment Widget
// ============================================================================

#[derive(Clone, Debug, PartialEq, Default)]
pub enum KitEdgeEditorAction {
    #[default]
    None,
    Committed {
        undo_depth: usize,
    },
    Cancelled,
}

#[derive(Script, Widget)]
pub struct KitEdgeEditorExperiment {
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
    draw_surface: DrawCandidateBox,
    #[live]
    draw_seg: DrawCandidateSegment,
    #[live]
    draw_handle: DrawCandidateBox,
    #[live]
    a11y_name: ArcStringMut,
    #[live]
    surface_col: Vec4f,
    #[live]
    border_col: Vec4f,
    #[live]
    edge_col: Vec4f,
    #[live]
    handle_fill: Vec4f,
    #[live]
    handle_stroke: Vec4f,
    #[live]
    endpoint_col: Vec4f,

    #[rust]
    editor: Option<EdgeEditorModel>,
    #[rust]
    zoom: f64,
    #[rust]
    pan: (f64, f64),
    #[rust]
    drag_start_abs: Option<Vec2d>,
}

impl ScriptHook for KitEdgeEditorExperiment {
    fn on_after_apply(
        &mut self,
        _vm: &mut ScriptVm,
        _apply: &Apply,
        _scope: &mut Scope,
        _value: ScriptValue,
    ) {
        if self.editor.is_none() {
            self.editor = Some(EdgeEditorModel::default());
            self.zoom = 1.0;
            self.pan = (16.0, -8.0);
        }
    }
}

impl KitEdgeEditorExperiment {
    pub fn editor_mut(&mut self) -> &mut EdgeEditorModel {
        self.editor.get_or_insert_with(EdgeEditorModel::default)
    }

    pub const fn zoom(&self) -> f64 {
        if self.zoom <= 0.0 {
            1.0
        } else {
            self.zoom
        }
    }

    pub const fn pan(&self) -> (f64, f64) {
        self.pan
    }

    pub fn set_zoom(&mut self, cx: &mut Cx, zoom: f64) {
        self.zoom = zoom.clamp(0.25, 4.0);
        self.draw_surface.redraw(cx);
    }

    pub fn redraw(&mut self, cx: &mut Cx) {
        self.draw_surface.redraw(cx);
    }
}

impl Widget for KitEdgeEditorExperiment {
    fn handle_event(&mut self, cx: &mut Cx, event: &Event, _scope: &mut Scope) {
        let uid = self.widget_uid();
        let area = self.draw_surface.area();
        if let Event::KeyFocus(kf) = event {
            if kf.prev == area && self.editor_mut().cancel_drag() {
                self.drag_start_abs = None;
                cx.widget_action(uid, KitEdgeEditorAction::Cancelled);
            }
            if kf.prev == area || kf.focus == area {
                self.draw_surface.redraw(cx);
            }
        }
        match event.hits(cx, area) {
            Hit::FingerDown(fe) if fe.is_primary_hit() => {
                navigation::set_keyboard_modality(cx, false);
                cx.set_key_focus(area);
                let rect = resolved_area_rect(cx, area).unwrap_or_default();
                let local = (fe.abs.x - rect.pos.x, fe.abs.y - rect.pos.y);
                let z = self.zoom();
                let pan = self.pan;
                if let Some(hit) =
                    self.editor_mut()
                        .hit_test_screen("e-ingest-norm", local, pan, z, 10.0, 7.0)
                {
                    match hit {
                        EdgeHitResult::BendHandle { bend_index } => {
                            if self
                                .editor_mut()
                                .begin_drag_bend("e-ingest-norm", bend_index)
                            {
                                self.drag_start_abs = Some(fe.abs);
                                self.draw_surface.redraw(cx);
                            }
                        }
                        EdgeHitResult::Segment { segment_index } if fe.tap_count >= 2 => {
                            let wp = EdgePoint::from_screen(local, pan, z);
                            if self
                                .editor_mut()
                                .insert_bend("e-ingest-norm", segment_index, wp)
                            {
                                let d = self.editor_mut().undo_depth();
                                self.draw_surface.redraw(cx);
                                cx.widget_action(
                                    uid,
                                    KitEdgeEditorAction::Committed { undo_depth: d },
                                );
                            }
                        }
                        _ => {}
                    }
                }
            }
            Hit::FingerMove(fe) => {
                if let Some(start) = self.drag_start_abs {
                    let z = self.zoom();
                    let dx = (fe.abs.x - start.x) / z;
                    let dy = (fe.abs.y - start.y) / z;
                    if self.editor_mut().update_drag_bend((dx, dy)) {
                        self.draw_surface.redraw(cx);
                    }
                }
            }
            Hit::FingerUp(_) => {
                if self.drag_start_abs.take().is_some() {
                    if self.editor_mut().commit_drag_bend() {
                        let d = self.editor_mut().undo_depth();
                        cx.widget_action(uid, KitEdgeEditorAction::Committed { undo_depth: d });
                    }
                    self.draw_surface.redraw(cx);
                }
            }
            Hit::KeyDown(ke) => {
                navigation::set_keyboard_modality(cx, true);
                match ke.key_code {
                    KeyCode::Escape => {
                        if self.editor_mut().cancel_drag() {
                            self.drag_start_abs = None;
                            self.draw_surface.redraw(cx);
                            cx.widget_action(uid, KitEdgeEditorAction::Cancelled);
                        }
                    }
                    KeyCode::ArrowLeft => {
                        if self.editor_mut().nudge_selected_keyboard(-8.0, 0.0) {
                            let d = self.editor_mut().undo_depth();
                            self.draw_surface.redraw(cx);
                            cx.widget_action(uid, KitEdgeEditorAction::Committed { undo_depth: d });
                        }
                    }
                    KeyCode::ArrowRight => {
                        if self.editor_mut().nudge_selected_keyboard(8.0, 0.0) {
                            let d = self.editor_mut().undo_depth();
                            self.draw_surface.redraw(cx);
                            cx.widget_action(uid, KitEdgeEditorAction::Committed { undo_depth: d });
                        }
                    }
                    KeyCode::ArrowUp => {
                        if self.editor_mut().nudge_selected_keyboard(0.0, -8.0) {
                            let d = self.editor_mut().undo_depth();
                            self.draw_surface.redraw(cx);
                            cx.widget_action(uid, KitEdgeEditorAction::Committed { undo_depth: d });
                        }
                    }
                    KeyCode::ArrowDown => {
                        if self.editor_mut().nudge_selected_keyboard(0.0, 8.0) {
                            let d = self.editor_mut().undo_depth();
                            self.draw_surface.redraw(cx);
                            cx.widget_action(uid, KitEdgeEditorAction::Committed { undo_depth: d });
                        }
                    }
                    _ => {}
                }
            }
            _ => {}
        }
    }

    fn draw_walk(&mut self, cx: &mut Cx2d, _scope: &mut Scope, walk: Walk) -> DrawStep {
        let _ = self.editor_mut();
        cx.begin_turtle(walk, self.layout);
        let rect = cx.turtle().rect();
        let focused =
            cx.has_key_focus(self.draw_surface.area()) && navigation::is_keyboard_modality(cx);
        self.draw_surface.fill_color = self.surface_col;
        self.draw_surface.stroke_color = self.border_col;
        self.draw_surface.focus = if focused { 1.0 } else { 0.0 };
        self.draw_surface.draw_abs(cx, rect);
        cx.add_nav_stop(
            self.draw_surface.area(),
            makepad_widgets::makepad_draw::nav::NavRole::Slider,
            Inset::default(),
        );

        let z = self.zoom();
        let pan = self.pan;
        cx.begin_turtle(
            Walk::fixed((rect.size.x - 4.0).max(1.0), (rect.size.y - 4.0).max(1.0))
                .with_abs_pos(dvec2(rect.pos.x + 2.0, rect.pos.y + 2.0)),
            Layout {
                clip_x: true,
                clip_y: true,
                ..Layout::default()
            },
        );
        if let Some(verts) = self
            .editor
            .as_ref()
            .and_then(|e| e.effective_vertices("e-ingest-norm"))
        {
            for pair in verts.windows(2) {
                let a = pair[0].to_screen(pan, z);
                let b = pair[1].to_screen(pan, z);
                let min_x = a.0.min(b.0) - 3.0;
                let min_y = a.1.min(b.1) - 3.0;
                let max_x = a.0.max(b.0) + 3.0;
                let max_y = a.1.max(b.1) + 3.0;
                let srect = Rect {
                    pos: dvec2(rect.pos.x + min_x, rect.pos.y + min_y),
                    size: dvec2((max_x - min_x).max(2.0), (max_y - min_y).max(2.0)),
                };
                self.draw_seg.line_color = self.edge_col;
                self.draw_seg.ax = (a.0 - min_x) as f32;
                self.draw_seg.ay = (a.1 - min_y) as f32;
                self.draw_seg.bx = (b.0 - min_x) as f32;
                self.draw_seg.by = (b.1 - min_y) as f32;
                self.draw_seg.draw_abs(cx, srect);
            }
            for (idx, wp) in verts.iter().enumerate() {
                let sp = wp.to_screen(pan, z);
                let is_endpoint = idx == 0 || idx + 1 == verts.len();
                self.draw_handle.fill_color = if is_endpoint {
                    self.endpoint_col
                } else {
                    self.handle_fill
                };
                self.draw_handle.stroke_color = if is_endpoint {
                    self.surface_col
                } else {
                    self.handle_stroke
                };
                self.draw_handle.draw_abs(
                    cx,
                    Rect {
                        pos: dvec2(rect.pos.x + sp.0 - 6.0, rect.pos.y + sp.1 - 6.0),
                        size: dvec2(12.0, 12.0),
                    },
                );
            }
        }
        cx.end_turtle();
        cx.end_turtle();
        DrawStep::done()
    }

    fn semantics(&self, _cx: &Cx, node: &mut a11y_tree::Node) {
        node.role = a11y_tree::Role::Group;
        node.name = self.a11y_name.as_ref().to_owned();
    }
}
