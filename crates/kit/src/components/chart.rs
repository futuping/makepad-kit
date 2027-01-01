//! Production `shadcn/ui Base` data visualization chart (`KitChart`, `KitChartLine`,
//! `KitChartArea`, `features = ["data"]`), backed by `makepad_kit_model::ChartModel`:
//! - Renders `Bar`, `Line`, and gradient `Area` charts directly on GPU using
//!   `mod.kit.palette.chart_1..5` semantic Light/Dark colors.
//! - Interactive pointer hover crosshair + floating value readout pill.
//! - Clickable series legend toggles (enforcing at least 1 visible series).
//! - Accessible `Role::Image` summary exposing active series totals to screen readers.

use crate::{
    components::{code_block::DrawKitEuclideanBox, host::resolved_area_rect},
    makepad_widgets::{makepad_platform::a11y as platform_a11y, *},
};
pub use makepad_kit_model::{ChartKind, ChartModel, ChartSeriesSpec};

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum KitChartAction {
    #[default]
    None,
    KindChanged(ChartKind),
    SeriesToggled {
        id: String,
        visible: bool,
    },
    HoveredCategory(Option<usize>),
}

#[derive(Script, ScriptHook)]
#[repr(C)]
pub struct DrawKitChartSegment {
    #[deref]
    draw_super: DrawQuad,
    #[live]
    pub seg_color: Vec4,
    #[live]
    pub p0_norm: Vec2f,
    #[live]
    pub p1_norm: Vec2f,
    #[live(2.2)]
    pub stroke_px: f32,
    #[live(0.0)]
    pub area_alpha: f32,
}

script_mod! {
    use mod.prelude.widgets_internal.*
    use mod.widgets.*
    let p = mod.kit.palette

    mod.kit.DrawKitChartSegmentBase = #(DrawKitChartSegment::script_component(vm))
    mod.kit.DrawKitChartSegment = set_type_default() do #(DrawKitChartSegment::script_shader(vm)){
        ..mod.draw.DrawQuad
        pixel: fn() {
            let sz = max(self.rect_size, vec2(1.0, 1.0))
            let q = self.pos * sz
            let a = self.p0_norm * sz
            let b = self.p1_norm * sz
            let dpi = max(self.draw_pass.dpi_factor, 0.001)

            let pa = q - a
            let ba = b - a
            let h = clamp(dot(pa, ba) / max(dot(ba, ba), 0.0001), 0.0, 1.0)
            let dist = length(pa - ba * h)
            let line_cov = clamp(0.5 - (dist - self.stroke_px * 0.5) * dpi, 0.0, 1.0)

            let min_x = min(a.x, b.x)
            let max_x = max(a.x, b.x)
            let in_x = step(min_x, q.x) * step(q.x, max_x)
            let t_x = clamp((q.x - a.x) / max(b.x - a.x, 0.001), 0.0, 1.0)
            let y_line = mix(a.y, b.y, t_x)
            let below = clamp((q.y - y_line) * dpi + 0.5, 0.0, 1.0) * in_x
            let v_grad = 1.0 - clamp((q.y - y_line) / max(sz.y - y_line, 1.0), 0.0, 1.0)
            let area_cov = below * (0.15 + 0.85 * v_grad) * self.area_alpha

            let total_a = clamp(max(line_cov, area_cov), 0.0, 1.0)
            return Pal.premul(vec4(self.seg_color.rgb, self.seg_color.a * total_a))
        }
    }

    mod.kit.KitChartBase = #(KitChart::register_widget(vm))
    mod.kit.KitChart = set_type_default() do mod.kit.KitChartBase{
        width: Fill
        height: 248.0
        clip_x: false
        clip_y: false
        kind_code: 0
        title: "Monthly Active Sessions"
        subtitle: "January – June · Click legend items to toggle series"
        c1: p.chart_1
        c2: p.chart_2
        c3: p.chart_3
        c4: p.chart_4
        c5: p.chart_5
        grid_color: p.separator
        fg_color: p.foreground
        muted_color: p.muted
        pill_bg: p.popover
        pill_stroke: p.popover_stroke

        draw_card +: {
            color: p.card
            border_color: p.card_stroke
            border_size: 1.0
            border_radius: 14.0
            top_stage_mode: 0.0
        }
        draw_bar +: {
            color: p.chart_1
            border_color: #0000
            border_size: 0.0
            border_radius: 5.0
            top_stage_mode: 0.0
        }
        draw_dot +: {
            color: p.chart_1
            border_color: p.card
            border_size: 1.5
            border_radius: 4.5
            top_stage_mode: 0.0
        }
        draw_pill +: {
            color: p.popover
            border_color: p.popover_stroke
            border_size: 1.0
            border_radius: 8.0
            top_stage_mode: 0.0
        }
        draw_grid +: {
            color: p.separator
        }
        draw_seg: mod.kit.DrawKitChartSegment{}
        draw_selection +: {
            draw_call_group: @selection
            color: p.selection
        }
        draw_title +: {
            color: p.foreground
            text_style: mod.kit.semibold{ font_size: 11.5, line_spacing: 1.15 }
        }
        draw_subtitle +: {
            color: p.muted
            text_style: mod.kit.regular{ font_size: 9.5, line_spacing: 1.2 }
        }
        draw_axis +: {
            color: p.muted
            text_style: mod.kit.mono{ font_size: 8.75, line_spacing: 1.0 }
        }
        draw_legend +: {
            color: p.foreground
            text_style: mod.kit.medium{ font_size: 9.5, line_spacing: 1.0 }
        }
    }

    mod.kit.KitChartLine = mod.kit.KitChart{ kind_code: 1 }
    mod.kit.KitChartArea = mod.kit.KitChart{ kind_code: 2 }
}

#[derive(Script, WidgetRef, WidgetSet, WidgetRegister)]
pub struct KitChart {
    #[uid]
    uid: WidgetUid,
    #[source]
    source: ScriptObjectRef,
    #[walk]
    walk: Walk,
    #[layout]
    layout: Layout,
    #[live(true)]
    visible: bool,
    #[live(0)]
    kind_code: u32,
    #[live]
    title: String,
    #[live]
    subtitle: String,
    #[live]
    c1: Vec4,
    #[live]
    c2: Vec4,
    #[live]
    c3: Vec4,
    #[live]
    c4: Vec4,
    #[live]
    c5: Vec4,
    #[live]
    grid_color: Vec4,
    #[live]
    fg_color: Vec4,
    #[live]
    muted_color: Vec4,
    #[live]
    pill_bg: Vec4,
    #[live]
    pill_stroke: Vec4,

    #[live]
    draw_card: DrawKitEuclideanBox,
    #[live]
    draw_bar: DrawKitEuclideanBox,
    #[live]
    draw_dot: DrawKitEuclideanBox,
    #[live]
    draw_pill: DrawKitEuclideanBox,
    #[live]
    draw_grid: DrawColor,
    #[live]
    draw_selection: DrawColor,
    #[live]
    draw_seg: DrawKitChartSegment,
    #[live]
    draw_title: DrawText,
    #[live]
    draw_subtitle: DrawText,
    #[live]
    draw_axis: DrawText,
    #[live]
    draw_legend: DrawText,

    #[rust]
    seeded: bool,
    #[rust]
    runtime_visible: bool,
    #[rust]
    model: ChartModel,
    #[rust]
    drawn_at: DVec2,
    #[rust]
    plot_rect: Rect,
    #[rust]
    legend_rects: Vec<(Rect, String)>,
    #[rust]
    hovered_cat: Option<usize>,
    #[rust]
    text_spans: crate::selection::LaidoutSpanGroup,
}

impl WidgetNode for KitChart {
    fn widget_uid(&self) -> WidgetUid {
        self.uid
    }

    fn walk(&mut self, _cx: &mut Cx) -> Walk {
        self.walk
    }

    fn area(&self) -> Area {
        self.draw_card.area()
    }

    fn visible(&self) -> bool {
        self.visible
    }

    fn set_visible(&mut self, cx: &mut Cx, visible: bool) {
        self.runtime_visible = visible;
        if self.visible != visible {
            self.visible = visible;
            self.redraw(cx);
        }
    }

    fn redraw(&mut self, cx: &mut Cx) {
        self.draw_card.redraw(cx);
    }

    fn selection_text_len(&self) -> usize {
        self.text_spans.text_len(self.visible)
    }

    fn selection_point_to_char_index(&self, cx: &Cx, abs: DVec2) -> Option<usize> {
        self.text_spans
            .point_to_char_index(cx, self.visible, Some(self.draw_card.area()), abs)
    }

    fn selection_set(&mut self, anchor: usize, cursor: usize) {
        self.text_spans.set_selection(anchor, cursor);
    }

    fn selection_clear(&mut self) {
        self.text_spans.clear_selection();
    }

    fn selection_select_all(&mut self) {
        self.text_spans.select_all();
    }

    fn selection_get_text_for_range(&self, start: usize, end: usize) -> String {
        self.text_spans.get_text_for_range(start, end)
    }

    fn selection_get_full_text(&self) -> String {
        self.text_spans.get_full_text(self.visible)
    }
}

impl ScriptHook for KitChart {
    fn on_after_apply(
        &mut self,
        _vm: &mut ScriptVm,
        apply: &Apply,
        _scope: &mut Scope,
        _value: ScriptValue,
    ) {
        if apply.is_animate() {
            return;
        }
        let kind = match self.kind_code {
            1 => ChartKind::Line,
            2 => ChartKind::Area,
            _ => ChartKind::Bar,
        };
        if !self.seeded && !apply.is_reload() {
            self.seeded = true;
            self.runtime_visible = self.visible;
            self.model = ChartModel {
                kind,
                ..ChartModel::default()
            };
        } else if apply.is_reload() {
            self.visible = self.runtime_visible;
        } else {
            self.runtime_visible = self.visible;
            self.model.kind = kind;
        }
    }
}

impl KitChart {
    fn series_color(&self, slot: usize) -> Vec4 {
        match slot % 5 {
            0 => self.c1,
            1 => self.c2,
            2 => self.c3,
            3 => self.c4,
            _ => self.c5,
        }
    }

    pub fn set_kind(&mut self, cx: &mut Cx, kind: ChartKind) {
        self.model.kind = kind;
        self.kind_code = match kind {
            ChartKind::Bar => 0,
            ChartKind::Line => 1,
            ChartKind::Area => 2,
        };
        self.draw_card.redraw(cx);
    }

    pub fn kind(&self) -> ChartKind {
        self.model.kind
    }
}

impl Widget for KitChart {
    fn is_interactive(&self) -> bool {
        false
    }

    fn semantics(&self, _cx: &Cx, node: &mut a11y_tree::Node) {
        node.role = a11y_tree::Role::Image;
        node.states.set(a11y_tree::States::HIDDEN, !self.visible);
        let summary = format!("{}: {}", self.title, self.model.summary_text());
        platform_a11y::set_string(&mut node.name, &summary);
    }

    fn handle_event(&mut self, cx: &mut Cx, event: &Event, _scope: &mut Scope) {
        if !self.visible {
            return;
        }
        let plot_rect = self.plot_rect;
        let legends = self.legend_rects.clone();
        let shift = resolved_area_rect(cx, self.draw_card.area())
            .map_or(DVec2::default(), |r| r.pos - self.drawn_at);
        match event.hits_with_test(cx, self.draw_card.area(), move |abs, rect, _| {
            if !rect.contains(abs) {
                return false;
            }
            let pt = abs - shift;
            plot_rect.contains(pt) || legends.iter().any(|(r, _)| r.contains(pt))
        }) {
            Hit::FingerHoverIn(fh) | Hit::FingerHoverOver(fh) => {
                let shift = resolved_area_rect(cx, self.draw_card.area())
                    .map_or(DVec2::default(), |r| r.pos - self.drawn_at);
                let pt = fh.abs - shift;
                if self.legend_rects.iter().any(|(r, _)| r.contains(pt)) {
                    cx.set_cursor(MouseCursor::Hand);
                }
                let next_cat = if self.plot_rect.contains(pt) && self.plot_rect.size.x > 1.0 {
                    let norm_x =
                        ((pt.x - self.plot_rect.pos.x) / self.plot_rect.size.x).clamp(0.0, 1.0);
                    self.model.hit_category(norm_x)
                } else {
                    None
                };
                if self.hovered_cat != next_cat {
                    self.hovered_cat = next_cat;
                    cx.widget_action(self.uid, KitChartAction::HoveredCategory(next_cat));
                    self.draw_card.redraw(cx);
                }
            }
            Hit::FingerHoverOut(_) => {
                if self.hovered_cat.take().is_some() {
                    cx.widget_action(self.uid, KitChartAction::HoveredCategory(None));
                    self.draw_card.redraw(cx);
                }
            }
            Hit::FingerUp(fe) if fe.is_primary_hit() && fe.is_over => {
                let shift = resolved_area_rect(cx, self.draw_card.area())
                    .map_or(DVec2::default(), |r| r.pos - self.drawn_at);
                let pt = fe.abs - shift;
                let hit_id = self
                    .legend_rects
                    .iter()
                    .find(|(r, _)| r.contains(pt))
                    .map(|(_, id)| id.clone());
                if let Some(id) = hit_id {
                    if self.model.toggle_series(&id) {
                        let vis = self
                            .model
                            .series
                            .iter()
                            .find(|s| s.id == id)
                            .is_some_and(|s| s.visible);
                        cx.widget_action(
                            self.uid,
                            KitChartAction::SeriesToggled { id, visible: vis },
                        );
                        self.draw_card.redraw(cx);
                    }
                }
            }
            _ => {}
        }
    }

    fn draw_walk(&mut self, cx: &mut Cx2d, _scope: &mut Scope, mut walk: Walk) -> DrawStep {
        if !self.visible {
            return DrawStep::done();
        }
        self.text_spans.begin_draw(cx, &mut self.draw_selection);
        self.legend_rects.clear();
        walk.height = Size::Fixed(248.0);
        self.draw_card.begin(cx, walk, Layout::default());
        let o = cx.turtle().pos();
        let w = cx.turtle().inner_width().max(260.0);
        let h = 248.0;

        // Header + Legend
        let tl = self
            .draw_title
            .layout(cx, 0.0, 0.0, None, false, Align::default(), &self.title);
        let trect = self.draw_title.draw_walk_laidout(
            cx,
            Walk {
                abs_pos: Some(dvec2(o.x + 18.0, o.y + 16.0)),
                ..Walk::fit()
            },
            &tl,
        );
        self.text_spans.push_laidout(
            cx,
            &mut self.draw_selection,
            trect,
            tl,
            &self.title,
            None,
            self.draw_title.font_scale,
            self.draw_title.ink_centered,
            "\n",
        );
        let sl =
            self.draw_subtitle
                .layout(cx, 0.0, 0.0, None, false, Align::default(), &self.subtitle);
        let srect = self.draw_subtitle.draw_walk_laidout(
            cx,
            Walk {
                abs_pos: Some(dvec2(o.x + 18.0, o.y + 34.0)),
                ..Walk::fit()
            },
            &sl,
        );
        self.text_spans.push_laidout(
            cx,
            &mut self.draw_selection,
            srect,
            sl,
            &self.subtitle,
            None,
            self.draw_subtitle.font_scale,
            self.draw_subtitle.ink_centered,
            "\n",
        );

        let mut lx = o.x + w - 18.0;
        for s in self.model.series.iter().rev() {
            let ll = self
                .draw_legend
                .layout(cx, 0.0, 0.0, None, false, Align::default(), &s.label);
            let lw = (ll.size_in_lpxs.width * self.draw_legend.font_scale) as f64;
            let lh = (ll.size_in_lpxs.height * self.draw_legend.font_scale) as f64;
            let item_w = lw + 18.0;
            lx -= item_w;
            let lr = Rect {
                pos: dvec2(lx, o.y + 16.0),
                size: dvec2(item_w, 20.0),
            };
            let col = self.series_color(s.color_slot);
            self.draw_bar.color = if s.visible {
                col
            } else {
                Vec4f { w: 0.25, ..col }
            };
            self.draw_bar.draw_abs(
                cx,
                Rect {
                    pos: dvec2(lx, o.y + 21.0),
                    size: dvec2(10.0, 10.0),
                },
            );
            self.draw_legend.color = if s.visible {
                self.fg_color
            } else {
                self.muted_color
            };
            self.draw_legend.draw_walk_laidout(
                cx,
                Walk {
                    abs_pos: Some(dvec2(lx + 15.0, o.y + 16.0 + (20.0 - lh) * 0.5)),
                    ..Walk::fit()
                },
                &ll,
            );
            self.legend_rects.push((lr, s.id.clone()));
            lx -= 12.0;
        }

        // Plot bounds
        let px0 = o.x + 48.0;
        let py0 = o.y + 62.0;
        let pw = (w - 68.0).max(120.0);
        let ph = h - 94.0;
        self.plot_rect = Rect {
            pos: dvec2(px0, py0),
            size: dvec2(pw, ph),
        };

        let (y_min, y_max) = self.model.y_domain();
        let y_span = (y_max - y_min).max(1.0);
        self.draw_grid.color = self.grid_color;
        for step in 0..=4 {
            let t = step as f64 / 4.0;
            let gy = py0 + ph - t * ph;
            self.draw_grid.draw_abs(
                cx,
                Rect {
                    pos: dvec2(px0, gy),
                    size: dvec2(pw, 1.0),
                },
            );
            let val_txt = format!("{:.0}", y_min + t * y_span);
            let al = self
                .draw_axis
                .layout(cx, 0.0, 0.0, None, false, Align::default(), &val_txt);
            let aw = (al.size_in_lpxs.width * self.draw_axis.font_scale) as f64;
            let ah = (al.size_in_lpxs.height * self.draw_axis.font_scale) as f64;
            self.draw_axis.draw_walk_laidout(
                cx,
                Walk {
                    abs_pos: Some(dvec2(px0 - aw - 8.0, gy - ah * 0.5)),
                    ..Walk::fit()
                },
                &al,
            );
        }

        let n_cat = self.model.categories.len().max(1);
        let slot_w = pw / n_cat as f64;
        for (ci, cat) in self.model.categories.iter().enumerate() {
            let cx_mid = px0 + (ci as f64 + 0.5) * slot_w;
            let cl = self
                .draw_axis
                .layout(cx, 0.0, 0.0, None, false, Align::default(), cat);
            let cw = (cl.size_in_lpxs.width * self.draw_axis.font_scale) as f64;
            self.draw_axis.draw_walk_laidout(
                cx,
                Walk {
                    abs_pos: Some(dvec2(cx_mid - cw * 0.5, py0 + ph + 8.0)),
                    ..Walk::fit()
                },
                &cl,
            );
        }

        // Hover vertical crosshair
        if let Some(hc) = self.hovered_cat {
            if hc < n_cat {
                let hx = px0 + (hc as f64 + 0.5) * slot_w;
                self.draw_grid.draw_abs(
                    cx,
                    Rect {
                        pos: dvec2(hx, py0),
                        size: dvec2(1.0, ph),
                    },
                );
            }
        }

        // Data Marks
        let vis_series: Vec<&ChartSeriesSpec> =
            self.model.series.iter().filter(|s| s.visible).collect();
        match self.model.kind {
            ChartKind::Bar => {
                let ns = vis_series.len().max(1);
                let group_w = (slot_w * 0.68).max(8.0);
                let gap = 3.0;
                let bar_w = ((group_w - gap * (ns.saturating_sub(1) as f64)) / ns as f64).max(4.0);
                for ci in 0..n_cat {
                    let gx0 = px0 + (ci as f64 + 0.5) * slot_w - group_w * 0.5;
                    for (si, s) in vis_series.iter().enumerate() {
                        let v = s.values.get(ci).copied().unwrap_or(0.0);
                        let norm = ((v - y_min) / y_span).clamp(0.0, 1.0);
                        let bh = (norm * ph).max(2.0);
                        self.draw_bar.color = self.series_color(s.color_slot);
                        self.draw_bar.draw_abs(
                            cx,
                            Rect {
                                pos: dvec2(gx0 + si as f64 * (bar_w + gap), py0 + ph - bh),
                                size: dvec2(bar_w, bh),
                            },
                        );
                    }
                }
            }
            ChartKind::Line | ChartKind::Area => {
                let is_area = self.model.kind == ChartKind::Area;
                for s in &vis_series {
                    let col = self.series_color(s.color_slot);
                    let mut pts = Vec::with_capacity(n_cat);
                    for ci in 0..n_cat {
                        let v = s.values.get(ci).copied().unwrap_or(0.0);
                        let nx = ((ci as f64 + 0.5) / n_cat as f64) as f32;
                        let ny = (1.0 - ((v - y_min) / y_span).clamp(0.0, 1.0)) as f32;
                        pts.push(vec2(nx, ny));
                    }
                    for pair in pts.windows(2) {
                        self.draw_seg.seg_color = col;
                        self.draw_seg.p0_norm = pair[0];
                        self.draw_seg.p1_norm = pair[1];
                        self.draw_seg.area_alpha = if is_area { 0.34 } else { 0.0 };
                        self.draw_seg.draw_abs(cx, self.plot_rect);
                    }
                    for pt in &pts {
                        let dx = px0 + pt.x as f64 * pw;
                        let dy = py0 + pt.y as f64 * ph;
                        self.draw_dot.color = col;
                        self.draw_dot.draw_abs(
                            cx,
                            Rect {
                                pos: dvec2(dx - 4.0, dy - 4.0),
                                size: dvec2(8.0, 8.0),
                            },
                        );
                    }
                }
            }
        }

        // Hover Readout Pill
        if let Some(hc) = self.hovered_cat {
            if let Some(cat_lbl) = self.model.categories.get(hc) {
                let mut parts = vec![cat_lbl.clone()];
                for s in &vis_series {
                    let v = s.values.get(hc).copied().unwrap_or(0.0);
                    parts.push(format!("{}: {:.0}", s.label, v));
                }
                let readout = parts.join(" · ");
                self.draw_legend.color = self.fg_color;
                let rl =
                    self.draw_legend
                        .layout(cx, 0.0, 0.0, None, false, Align::default(), &readout);
                let rw = (rl.size_in_lpxs.width * self.draw_legend.font_scale) as f64 + 18.0;
                let rh = 24.0;
                let hx = (px0 + (hc as f64 + 0.5) * slot_w - rw * 0.5)
                    .clamp(px0, (px0 + pw - rw).max(px0));
                let pr = Rect {
                    pos: dvec2(hx, py0 - 6.0),
                    size: dvec2(rw, rh),
                };
                self.draw_pill.draw_abs(cx, pr);
                let th = (rl.size_in_lpxs.height * self.draw_legend.font_scale) as f64;
                self.draw_legend.draw_walk_laidout(
                    cx,
                    Walk {
                        abs_pos: Some(dvec2(pr.pos.x + 9.0, pr.pos.y + (rh - th) * 0.5)),
                        ..Walk::fit()
                    },
                    &rl,
                );
            }
        }

        self.draw_card.end(cx);
        self.drawn_at = self.draw_card.area().rect(cx).pos;
        DrawStep::done()
    }
}

impl KitChartRef {
    pub fn set_kind(&self, cx: &mut Cx, kind: ChartKind) {
        if let Some(mut inner) = self.borrow_mut() {
            inner.set_kind(cx, kind);
        }
    }

    pub fn action(&self, actions: &Actions) -> Option<KitChartAction> {
        actions
            .find_widget_action(self.widget_uid())
            .map(|item| item.cast::<KitChartAction>())
            .filter(|a| !matches!(a, KitChartAction::None))
    }
}
