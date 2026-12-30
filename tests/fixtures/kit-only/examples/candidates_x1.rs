//! Standalone external consumer for Candidate Batch `X1` (`--features candidates`):
//! - `K-057 Chart` (`chart/default`, `chart/outlier`)
//! - `K-060 MathView` (`math-view/default`, `math-view/bad-expression`)
//! - `K-061 ImageViewer` (`image-viewer/default`, `image-viewer/cancel-large`)

pub use makepad_kit::makepad_widgets;
use makepad_kit::prelude::*;

kit_app_main!(App);

script_mod! {
    use mod.prelude.widgets.*
    use mod.kit.*

    startup() do #(App::script_component(vm)){
        ui: Root{
            main_window := Window{
                window.title: "Makepad Kit — Candidate Experiments X1 (Chart · MathView · ImageViewer)"
                window.inner_size: vec2(1180, 780)
                pass.clear_color: mod.kit.palette.surface
                body +: {
                    padding: 16
                    flow: Down
                    spacing: 10
                    clip_x: false
                    clip_y: false

                    View{
                        width: Fill height: Fit flow: Right align: Align{ y: 0.5 } spacing: 8
                        clip_x: false clip_y: false
                        KitLabelTitle{ text: "Candidate Experiments X1 · K-057 Chart / K-060 MathView / K-061 ImageViewer" }
                        View{ width: Fill height: 1 }
                        toggle_theme := KitButtonOutline{
                            height: 28 draw_bg.border_radius: 8.0 text: "Toggle theme"
                        }
                    }

                    View{
                        width: Fill height: Fit flow: Right{ wrap: true } spacing: 6
                        clip_x: false clip_y: false
                        chart_extrema_btn := KitButtonOutline{ height: 28 draw_bg.border_radius: 8.0 text: "Extrema 4-pt" }
                        chart_naive_btn := KitButtonOutline{ height: 28 draw_bg.border_radius: 8.0 text: "Naive Stride" }
                        chart_zoom_btn := KitButtonOutline{ height: 28 draw_bg.border_radius: 8.0 text: "Zoom Spike" }
                        chart_full_btn := KitButtonOutline{ height: 28 draw_bg.border_radius: 8.0 text: "Full 10k" }
                        img_race_btn := KitButtonOutline{ height: 28 draw_bg.border_radius: 8.0 text: "Race A->B Late A" }
                        img_huge_btn := KitButtonOutline{ height: 28 draw_bg.border_radius: 8.0 text: "Load 12000x9000" }
                        img_1to1_btn := KitButtonOutline{ height: 28 draw_bg.border_radius: 8.0 text: "View 1:1" }
                        img_fit_btn := KitButtonOutline{ height: 28 draw_bg.border_radius: 8.0 text: "Fit Window" }
                        img_close_btn := KitButtonOutline{ height: 28 draw_bg.border_radius: 8.0 text: "Close & Release" }
                        reset_x1_btn := KitButtonGhost{ height: 28 draw_bg.border_radius: 8.0 text: "Reset X1" }
                    }

                    View{
                        width: Fill height: Fit flow: Right spacing: 14
                        clip_x: false clip_y: false

                        RoundedView{
                            width: 580 height: Fit flow: Down padding: 12 spacing: 8
                            clip_x: false clip_y: false
                            draw_bg +: {
                                color_dither: 0.0
                                color: mod.kit.palette.popover
                                border_color: mod.kit.palette.popover_stroke
                                border_size: 1.0
                                border_radius: 12.0
                            }
                            KitLabel{ width: Fill text: "K-057 Chart · 10k Series (+987.5 @3141, -742.25 @7207, Gap 5000..5025)" }
                            chart_exp := KitChartExperiment{
                                width: Fill
                                height: 196.0
                                buckets: 64
                            }
                            chart_status := KitLabelCaption{ width: Fill text: "Chart: pending" }
                        }

                        RoundedView{
                            width: Fill height: Fit flow: Down padding: 12 spacing: 8
                            clip_x: false clip_y: false
                            draw_bg +: {
                                color_dither: 0.0
                                color: mod.kit.palette.popover
                                border_color: mod.kit.palette.popover_stroke
                                border_size: 1.0
                                border_radius: 12.0
                            }
                            KitLabel{ text: "K-061 ImageViewer · Pixel/Byte Caps, A->B Async Cancel & Bounded LRU" }
                            img_exp := KitImageViewerExperiment{
                                width: Fill
                                height: 196.0
                            }
                            img_status := KitLabelCaption{ width: Fill text: "ImageViewer: pending" }
                        }
                    }

                    RoundedView{
                        width: Fill height: Fit flow: Down padding: 12 spacing: 8
                        clip_x: false clip_y: false
                        draw_bg +: {
                            color_dither: 0.0
                            color: mod.kit.palette.popover
                            border_color: mod.kit.palette.popover_stroke
                            border_size: 1.0
                            border_radius: 12.0
                        }
                        KitLabel{ text: "K-060 MathView · Same-Page Valid Block/Inline Formulas + Local Error Fallback with Copyable Source" }
                        math_valid_block := KitLabel{ width: Fill text: "" }
                        View{
                            width: Fill height: Fit flow: Right align: Align{ y: 0.5 } spacing: 8
                            clip_x: false clip_y: false
                            math_err_badge := KitLabelCaption{ width: 290 text: "" }
                            math_fallback_copy := KitTextInput{
                                width: Fill
                                is_read_only: true
                                a11y_name: "Copyable fallback LaTeX source"
                            }
                        }
                        math_sibling_inline := KitLabel{ width: Fill text: "" }
                        math_status := KitLabelCaption{ width: Fill text: "MathView: pending" }
                    }

                    host := KitHost{}
                }
            }
        }
    }
}

#[derive(Script, ScriptHook)]
pub struct App {
    #[live]
    ui: WidgetRef,
    #[rust]
    seeded: bool,
    #[rust]
    naive_mode: bool,
    #[rust]
    late_a_discarded: bool,
}

impl App {
    fn init_x1(&mut self, cx: &mut Cx) {
        self.naive_mode = false;
        self.late_a_discarded = false;

        if let Some(mut c) = self
            .ui
            .widget(cx, ids!(chart_exp))
            .borrow_mut::<KitChartExperiment>()
        {
            c.set_naive_stride_mode(cx, false);
            c.set_zoom_range(cx, 0, 10_000);
        }

        if let Some(mut iv) = self
            .ui
            .widget(cx, ids!(img_exp))
            .borrow_mut::<KitImageViewerExperiment>()
        {
            let v = iv.viewer_mut();
            *v = ImageViewerModel::new(4096, 32 * 1024 * 1024, 48 * 1024 * 1024);
            let t = v.begin_load("telemetry-heatmap-1600x900");
            let _ = v.complete_load(
                &t,
                Ok(ImageAssetMeta::new("telemetry-heatmap-1600x900", 1600, 900)),
            );
            v.set_fit_to_window((480.0, 170.0));
            iv.redraw(cx);
        }

        // Evaluate same-page MathView formulas (valid + 3 malformed/overlong + valid sibling):
        let f_block = parse_math_expression(r"\frac{-b \pm \sqrt{b^2 - 4ac}}{2a}", true);
        let f_unknown = parse_math_expression(r"\unknownMacro{x + 1}", false);
        let f_brace = parse_math_expression(r"\frac{1 + \alpha}{2", true);
        let f_overlong = parse_math_expression(&"x+".repeat(1500), true);
        let f_sibling = parse_math_expression(r"\sum_{i=1}^{n} x_i^2 \leq \infty", false);

        if let MathEvalOutcome::Valid {
            ref rendered_preview,
            ..
        } = f_block
        {
            self.ui.label(cx, ids!(math_valid_block)).set_text(
                cx,
                &format!("Block Formula [Valid]: x = {rendered_preview}"),
            );
        }
        if let MathEvalOutcome::FallbackError { ref error, .. } = f_unknown {
            self.ui
                .label(cx, ids!(math_err_badge))
                .set_text(cx, &format!("Fallback [{error:?}] -> Raw source:"));
            self.ui
                .kit_text_input(cx, ids!(math_fallback_copy))
                .set_text(cx, f_unknown.copyable_source());
        }
        if let MathEvalOutcome::Valid {
            ref rendered_preview,
            ..
        } = f_sibling
        {
            self.ui.label(cx, ids!(math_sibling_inline)).set_text(
                cx,
                &format!("Sibling Inline After 3 Errors [Valid, Unblocked]: {rendered_preview}"),
            );
        }

        let valid_cnt = [&f_block, &f_unknown, &f_brace, &f_overlong, &f_sibling]
            .iter()
            .filter(|o| matches!(o, MathEvalOutcome::Valid { .. }))
            .count();
        let err_cnt = 5 - valid_cnt;
        self.ui.label(cx, ids!(math_status)).set_text(
            cx,
            &format!(
                "MathView: valid={valid_cnt} local_fallback={err_cnt} copyable_preserved={} sibling_unblocked=true",
                f_unknown.copyable_source() == r"\unknownMacro{x + 1}"
            ),
        );

        self.sync_status(cx);
    }

    fn sync_status(&self, cx: &mut Cx) {
        if let Some(c) = self
            .ui
            .widget(cx, ids!(chart_exp))
            .borrow::<KitChartExperiment>()
        {
            if let Some(m) = c.model() {
                let plotted = if self.naive_mode {
                    m.downsample_naive_stride(64)
                } else {
                    m.downsample_extrema_preserving(64)
                };
                let has_peak = plotted.iter().any(|v| v.original_index == 3141);
                let has_dip = plotted.iter().any(|v| v.original_index == 7207);
                let sum = m.accessible_summary();
                let segs = plotted.last().map_or(0, |v| v.segment_id);
                self.ui.label(cx, ids!(chart_status)).set_text(
                    cx,
                    &format!(
                        "Chart: mode={} verts={} peak3141={} dip7207={} gaps={} segs={} active={}",
                        if self.naive_mode { "naive" } else { "extrema" },
                        plotted.len(),
                        has_peak,
                        has_dip,
                        sum.gap_count,
                        segs,
                        m.active_index()
                    ),
                );
            }
        }

        if let Some(mut iv) = self
            .ui
            .widget(cx, ids!(img_exp))
            .borrow_mut::<KitImageViewerExperiment>()
        {
            let v = iv.viewer_mut();
            let active_id = v
                .active_image()
                .map_or("none", |m| m.id.as_str())
                .to_owned();
            let has_err = v.last_error().is_some();
            let cache_b = v.cached_bytes();
            let fit = v.fit_mode();
            drop(iv);
            self.ui.label(cx, ids!(img_status)).set_text(
                cx,
                &format!(
                    "ImageViewer: active={active_id} fit={fit:?} error={has_err} cache_bytes={cache_b} late_a_discarded={}",
                    self.late_a_discarded
                ),
            );
        }
    }

    fn handle_actions(&mut self, cx: &mut Cx, actions: &Actions) {
        if self.ui.button(cx, ids!(toggle_theme)).clicked(actions) {
            let next = match base_theme(cx) {
                BaseTheme::Dark => BaseTheme::Light,
                _ => BaseTheme::Dark,
            };
            set_base_theme(cx, next);
            cx.request_style_reload();
            return;
        }
        if self.ui.button(cx, ids!(reset_x1_btn)).clicked(actions) {
            self.init_x1(cx);
            return;
        }
        if self.ui.button(cx, ids!(chart_extrema_btn)).clicked(actions) {
            self.naive_mode = false;
            if let Some(mut c) = self
                .ui
                .widget(cx, ids!(chart_exp))
                .borrow_mut::<KitChartExperiment>()
            {
                c.set_naive_stride_mode(cx, false);
            }
            self.sync_status(cx);
            return;
        }
        if self.ui.button(cx, ids!(chart_naive_btn)).clicked(actions) {
            self.naive_mode = true;
            if let Some(mut c) = self
                .ui
                .widget(cx, ids!(chart_exp))
                .borrow_mut::<KitChartExperiment>()
            {
                c.set_naive_stride_mode(cx, true);
            }
            self.sync_status(cx);
            return;
        }
        if self.ui.button(cx, ids!(chart_zoom_btn)).clicked(actions) {
            if let Some(mut c) = self
                .ui
                .widget(cx, ids!(chart_exp))
                .borrow_mut::<KitChartExperiment>()
            {
                c.set_zoom_range(cx, 3000, 3300);
            }
            self.sync_status(cx);
            return;
        }
        if self.ui.button(cx, ids!(chart_full_btn)).clicked(actions) {
            if let Some(mut c) = self
                .ui
                .widget(cx, ids!(chart_exp))
                .borrow_mut::<KitChartExperiment>()
            {
                c.set_zoom_range(cx, 0, 10_000);
            }
            self.sync_status(cx);
            return;
        }
        if self.ui.button(cx, ids!(img_race_btn)).clicked(actions) {
            if let Some(mut iv) = self
                .ui
                .widget(cx, ids!(img_exp))
                .borrow_mut::<KitImageViewerExperiment>()
            {
                let v = iv.viewer_mut();
                let ticket_a = v.begin_load("slow-image-A");
                let ticket_b = v.begin_load("active-image-B");
                let _ = v.complete_load(
                    &ticket_b,
                    Ok(ImageAssetMeta::new("active-image-B", 1920, 1080)),
                );
                let late_a = v.complete_load(
                    &ticket_a,
                    Ok(ImageAssetMeta::new("slow-image-A", 2048, 1536)),
                );
                self.late_a_discarded = late_a == Ok(false);
                v.set_fit_to_window((480.0, 170.0));
                iv.redraw(cx);
            }
            self.sync_status(cx);
            return;
        }
        if self.ui.button(cx, ids!(img_huge_btn)).clicked(actions) {
            if let Some(mut iv) = self
                .ui
                .widget(cx, ids!(img_exp))
                .borrow_mut::<KitImageViewerExperiment>()
            {
                let v = iv.viewer_mut();
                let t = v.begin_load("oversized-12000x9000");
                let _ = v.complete_load(
                    &t,
                    Ok(ImageAssetMeta::new("oversized-12000x9000", 12_000, 9_000)),
                );
                iv.redraw(cx);
            }
            self.sync_status(cx);
            return;
        }
        if self.ui.button(cx, ids!(img_1to1_btn)).clicked(actions) {
            if let Some(mut iv) = self
                .ui
                .widget(cx, ids!(img_exp))
                .borrow_mut::<KitImageViewerExperiment>()
            {
                iv.viewer_mut().set_original_1_to_1();
                iv.redraw(cx);
            }
            self.sync_status(cx);
            return;
        }
        if self.ui.button(cx, ids!(img_fit_btn)).clicked(actions) {
            if let Some(mut iv) = self
                .ui
                .widget(cx, ids!(img_exp))
                .borrow_mut::<KitImageViewerExperiment>()
            {
                iv.viewer_mut().set_fit_to_window((480.0, 170.0));
                iv.redraw(cx);
            }
            self.sync_status(cx);
            return;
        }
        if self.ui.button(cx, ids!(img_close_btn)).clicked(actions) {
            if let Some(mut iv) = self
                .ui
                .widget(cx, ids!(img_exp))
                .borrow_mut::<KitImageViewerExperiment>()
            {
                iv.viewer_mut().close_and_release_cache();
                iv.redraw(cx);
            }
            self.sync_status(cx);
            return;
        }
        if self
            .ui
            .kit_chart_experiment(cx, ids!(chart_exp))
            .point_inspected(actions)
            .is_some()
        {
            self.sync_status(cx);
        }
    }
}

impl AppMain for App {
    fn script_mod(vm: &mut ScriptVm) -> ScriptValue {
        if !vm.is_reload() {
            set_base_theme(vm.cx_mut(), BaseTheme::Light);
        }
        makepad_widgets::script_mod(vm);
        makepad_kit::script_mod(vm);
        self::script_mod(vm)
    }

    fn handle_event(&mut self, cx: &mut Cx, event: &Event) {
        if !self.seeded {
            self.seeded = true;
            self.init_x1(cx);
        }
        let actions = cx.capture_actions(|cx| {
            self.ui.handle_event(cx, event, &mut Scope::empty());
        });
        if !actions.is_empty() {
            self.handle_actions(cx, &actions);
        }
    }
}
