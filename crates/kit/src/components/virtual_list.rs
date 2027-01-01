//! Variable-height 10,000+ row virtualized list (`K-034 KitVirtualList`, `features = ["data"]`)
//! aligned with `shadcn/ui` Base list/scroll-area tokens.
//!
//! Mounts strictly the visible viewport plus a bounded prefetch (`overscan_rows`) window of
//! pooled `KitVirtualRowWidget`s, corrects estimated prefix heights with real multi-line text
//! layout measurements via an `O(log N)` Fenwick tree, holds `ScrollAnchor(RowId, in_row_offset_px)`
//! stationary across 10k roundtrips, head/tail insertions, late height growth, and font/width
//! changes, isolates recycled row views from stale selection/error/focus leakage, and provides a
//! built-in empty-state slot so `--no-default-features --features data` compiles solo.
use crate::{components::host::resolved_area_rect, makepad_widgets::*, navigation};
pub use makepad_kit_model::{
    FenwickHeights, MountedVirtualRow, ScrollAnchor, VirtualListError, VirtualListMetrics,
    VirtualListState, VirtualRowSpec, VirtualWindow,
};

const MD: VirtualListMetrics = VirtualListMetrics::DEFAULT;

#[derive(Clone, Debug, PartialEq, Default)]
pub enum KitVirtualListAction {
    #[default]
    None,
    Selected(String),
    Activated(String),
    Scrolled {
        scroll_y_px: f64,
        anchor: Option<ScrollAnchor>,
    },
    EmptyActionRequested,
}

#[derive(Clone, Debug, Default)]
enum KitVirtualRowEvent {
    #[default]
    None,
    Clicked {
        row_id: String,
        double_click: bool,
    },
}

script_mod! {
    use mod.prelude.widgets_internal.*
    use mod.widgets.*
    let p = mod.kit.palette

    mod.kit.DrawKitVirtualSurfaceBase = #(DrawKitVirtualSurface::script_component(vm))
    set_type_default() do #(DrawKitVirtualSurface::script_shader(vm)){
        ..mod.draw.DrawQuad
    }

    mod.kit.DrawKitVirtualRowBase = #(DrawKitVirtualRow::script_component(vm))
    set_type_default() do #(DrawKitVirtualRow::script_shader(vm)){
        ..mod.draw.DrawQuad
    }

    mod.kit.DrawKitVirtualScrollbarBase = #(DrawKitVirtualScrollbar::script_component(vm))
    set_type_default() do #(DrawKitVirtualScrollbar::script_shader(vm)){
        ..mod.draw.DrawQuad
    }

    mod.kit.KitVirtualRowWidgetBase = #(KitVirtualRowWidget::register_widget(vm))
    mod.kit.KitVirtualRowWidget = set_type_default() do mod.kit.KitVirtualRowWidgetBase{
        width: Fill
        height: 40.0

        fg_color: p.foreground
        muted_color: p.muted
        danger_color: p.destructive_ink

        draw_selection +: {
            draw_call_group: @selection
            color: p.selection
        }
        draw_title +: {
            color: p.foreground
            text_style: mod.kit.medium{
                font_size: #(MD.title_font_px * 0.75)
                line_spacing: 1.15
            }
        }
        draw_subtitle +: {
            color: p.muted
            text_style: mod.kit.regular{
                font_size: #(MD.subtitle_font_px * 0.75)
                line_spacing: 1.25
            }
        }
        draw_error +: {
            color: p.destructive_ink
            text_style: mod.kit.medium{
                font_size: #(11.5 * 0.75)
                line_spacing: 1.2
            }
        }
        draw_badge +: {
            color: p.muted
            text_style: mod.kit.medium{
                font_size: #(11.5 * 0.75)
                line_spacing: 1.0
            }
        }

        draw_bg +: {
            border_radius: #(MD.row_radius_px as f64)
            selected_fill: uniform(p.secondary)
            hover_fill: uniform(p.ghost_hover)
            focus_stroke: uniform(p.ring)
            invalid_stroke: uniform(p.invalid_stroke)
            sep_color: uniform(p.separator)

            pixel: fn() {
                let q = self.pos * self.rect_size
                let dpi = max(self.draw_pass.dpi_factor, 1.0)
                let origin = self.rect_pos + self.draw_list.view_shift
                let lo = floor(origin * dpi + vec2(0.5)) / dpi - origin
                let hi = floor((origin + self.rect_size) * dpi + vec2(0.5)) / dpi - origin
                let r = min(self.border_radius, min(hi.x - lo.x, hi.y - lo.y) * 0.5)
                let d = abs(q - (lo + hi) * 0.5) - (hi - lo) * 0.5 + vec2(r)
                let dist = length(max(d, vec2(0.0))) + min(max(d.x, d.y), 0.0) - r

                let outside = clamp(0.5 - dist * dpi, 0.0, 1.0)
                let inside = clamp(0.5 - (dist + 1.0) * dpi, 0.0, 1.0)

                let fill_alpha = max(self.selected, self.hover * (1.0 - self.disabled))
                let fill_col = mix(self.hover_fill, self.selected_fill, self.selected)
                let base = Pal.premul(fill_col) * inside * fill_alpha

                let stroke_alpha = max(self.focus, self.invalid)
                let stroke_col = mix(self.focus_stroke, self.invalid_stroke, self.invalid)
                let stroke = Pal.premul(stroke_col) * (outside - inside) * stroke_alpha

                // Subtle 1px bottom hairline when unselected & unhovered
                let one_px = max(1.0, floor(dpi + 0.5)) / dpi
                let sep_mask = step(hi.y - one_px, q.y) * step(q.y, hi.y)
                    * step(lo.x + 8.0, q.x) * step(q.x, hi.x - 8.0)
                    * (1.0 - fill_alpha) * (1.0 - stroke_alpha)
                let sep = Pal.premul(self.sep_color) * sep_mask * 0.65

                return (base + stroke + sep) * (1.0 - 0.45 * self.disabled)
            }
        }
    }

    mod.kit.KitVirtualListBase = #(KitVirtualList::register_widget(vm))
    mod.kit.KitVirtualList = set_type_default() do mod.kit.KitVirtualListBase{
        width: Fill
        height: 288.0
        visible: true
        enabled: true
        controlled: false
        estimated_row_height: #(MD.default_estimated_row_height_px)
        overscan_rows: #(MD.overscan_rows as f64)
        a11y_name: "Virtual list"
        empty_title: "No rows available"
        empty_description: "Load or insert rows to display virtualized items."
        empty_action_text: ""

        row_template: mod.kit.KitVirtualRowWidget{}
        empty_slot: View{ visible: false width: Fill height: Fit }
        empty_action_btn: mod.kit.KitButtonOutline{
            height: 28.0
            draw_bg +: { border_radius: 8.0 }
            text: "Reload"
        }

        draw_measure_title +: {
            color: p.foreground
            text_style: mod.kit.medium{
                font_size: #(MD.title_font_px * 0.75)
                line_spacing: 1.15
            }
        }
        draw_measure_subtitle +: {
            color: p.muted
            text_style: mod.kit.regular{
                font_size: #(MD.subtitle_font_px * 0.75)
                line_spacing: 1.25
            }
        }
        draw_measure_error +: {
            color: p.destructive_ink
            text_style: mod.kit.medium{
                font_size: #(11.5 * 0.75)
                line_spacing: 1.2
            }
        }
        draw_empty_title +: {
            color: p.foreground
            text_style: mod.kit.medium{
                font_size: #(14.0 * 0.75)
                line_spacing: 1.2
            }
        }
        draw_empty_desc +: {
            color: p.muted
            text_style: mod.kit.regular{
                font_size: #(12.8 * 0.75)
                line_spacing: 1.3
            }
        }

        draw_scrollbar +: {
            thumb_color: uniform(p.outline_stroke)
            thumb_active: uniform(p.muted)
            pixel: fn() {
                let q = self.pos * self.rect_size
                let r = min(self.rect_size.x, self.rect_size.y) * 0.5
                let d = abs(q - self.rect_size * 0.5) - self.rect_size * 0.5 + vec2(r)
                let dist = length(max(d, vec2(0.0))) + min(max(d.x, d.y), 0.0) - r
                let dpi = max(self.draw_pass.dpi_factor, 1.0)
                let cov = clamp(0.5 - dist * dpi, 0.0, 1.0)
                let col = mix(self.thumb_color, self.thumb_active, self.active)
                return Pal.premul(col) * cov
            }
        }

        draw_surface +: {
            border_radius: #(MD.radius_px as f64)
            fill_color: uniform(p.card)
            stroke_color: uniform(p.card_stroke)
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
                let r = min(self.border_radius, min(hi.x - lo.x, hi.y - lo.y) * 0.5)
                let d = abs(q - (lo + hi) * 0.5) - (hi - lo) * 0.5 + vec2(r)
                let dist = length(max(d, vec2(0.0))) + min(max(d.x, d.y), 0.0) - r

                let outside = clamp(0.5 - dist * dpi, 0.0, 1.0)
                let inside = clamp(0.5 - (dist + 1.0) * dpi, 0.0, 1.0)
                let halo = clamp(0.5 - (dist - 3.0) * dpi, 0.0, 1.0) - outside

                let border_col = mix(self.stroke_color, self.focus_stroke, self.focus)
                return Pal.premul(self.fill_color) * inside
                    + Pal.premul(border_col) * (outside - inside)
                    + Pal.premul(self.halo_color) * halo * self.focus
            }
        }
    }
}

#[derive(Script, ScriptHook)]
#[repr(C)]
pub struct DrawKitVirtualSurface {
    #[deref]
    draw_super: DrawQuad,
    #[live(10.0)]
    pub border_radius: f32,
    #[live]
    pub focus: f32,
}

#[derive(Script, ScriptHook)]
#[repr(C)]
pub struct DrawKitVirtualRow {
    #[deref]
    draw_super: DrawQuad,
    #[live(8.0)]
    pub border_radius: f32,
    #[live]
    pub selected: f32,
    #[live]
    pub hover: f32,
    #[live]
    pub focus: f32,
    #[live]
    pub invalid: f32,
    #[live]
    pub disabled: f32,
}

#[derive(Script, ScriptHook)]
#[repr(C)]
pub struct DrawKitVirtualScrollbar {
    #[deref]
    draw_super: DrawQuad,
    #[live]
    pub active: f32,
}

#[derive(Script, ScriptHook, WidgetRef, WidgetSet, WidgetRegister)]
pub struct KitVirtualRowWidget {
    #[uid]
    uid: WidgetUid,
    #[source]
    source: ScriptObjectRef,
    #[walk]
    walk: Walk,
    #[live]
    draw_bg: DrawKitVirtualRow,
    #[live]
    draw_selection: DrawColor,
    #[live]
    draw_title: DrawText,
    #[live]
    draw_subtitle: DrawText,
    #[live]
    draw_error: DrawText,
    #[live]
    draw_badge: DrawText,
    #[live]
    fg_color: Vec4f,
    #[live]
    muted_color: Vec4f,
    #[live]
    danger_color: Vec4f,

    #[rust]
    row_id: String,
    #[rust]
    row_index: usize,
    #[rust]
    total_rows: usize,
    #[rust]
    title: String,
    #[rust]
    subtitle: Option<String>,
    #[rust]
    badge: Option<String>,
    #[rust]
    validation_error: Option<String>,
    #[rust]
    enabled: bool,
    #[rust]
    selected: bool,
    #[rust]
    focused: bool,
    #[rust]
    hovered: bool,
    #[rust]
    text_spans: crate::selection::LaidoutSpanGroup,
}

impl KitVirtualRowWidget {
    /// Overwrites ALL transient and data fields from `mrow`, guaranteeing zero state leakage
    /// when a pooled row widget is recycled onto a new `RowId`!
    fn bind_mounted_row(
        &mut self,
        mrow: &MountedVirtualRow,
        total_rows: usize,
        parent_enabled: bool,
        show_focus: bool,
    ) {
        if self.row_id != mrow.id {
            self.hovered = false;
        }
        self.row_id = mrow.id.clone();
        self.row_index = mrow.index;
        self.total_rows = total_rows;
        self.title = mrow.title.clone();
        self.subtitle = mrow.subtitle.clone();
        self.badge = mrow.badge.clone();
        self.validation_error = mrow.validation_error.clone();
        self.enabled = parent_enabled && mrow.enabled;
        self.selected = mrow.selected;
        self.focused = self.enabled && show_focus && mrow.focused;
    }

    fn accessible_name(&self) -> String {
        let mut out = self.title.clone();
        if let Some(b) = &self.badge {
            if !b.is_empty() {
                out.push_str(" (");
                out.push_str(b);
                out.push(')');
            }
        }
        if let Some(sub) = &self.subtitle {
            if !sub.is_empty() {
                out.push_str(" — ");
                out.push_str(sub);
            }
        }
        if let Some(err) = &self.validation_error {
            if !err.is_empty() {
                out.push_str(" · Error: ");
                out.push_str(err);
            }
        }
        out
    }
}

impl WidgetNode for KitVirtualRowWidget {
    fn widget_uid(&self) -> WidgetUid {
        self.uid
    }

    fn walk(&mut self, _cx: &mut Cx) -> Walk {
        self.walk
    }

    fn area(&self) -> Area {
        self.draw_bg.area()
    }

    fn redraw(&mut self, cx: &mut Cx) {
        self.draw_bg.redraw(cx);
    }

    fn selection_text_len(&self) -> usize {
        self.text_spans.text_len(true)
    }

    fn selection_point_to_char_index(&self, cx: &Cx, abs: DVec2) -> Option<usize> {
        self.text_spans
            .point_to_char_index(cx, true, Some(self.draw_bg.area()), abs)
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
        self.text_spans.get_full_text(true)
    }
}

impl Widget for KitVirtualRowWidget {
    fn semantics(&self, _cx: &Cx, node: &mut a11y_tree::Node) {
        node.role = a11y_tree::Role::ListItem;
        node.states.set(a11y_tree::States::DISABLED, !self.enabled);
        node.states.set(a11y_tree::States::SELECTED, self.selected);
        node.states
            .set(a11y_tree::States::FOCUSED, self.enabled && self.focused);
        node.states.set(
            a11y_tree::States::INVALID,
            self.validation_error
                .as_ref()
                .is_some_and(|e| !e.is_empty()),
        );
        makepad_platform::a11y::set_string(&mut node.name, &self.accessible_name());
        makepad_platform::a11y::set_string(&mut node.value, &self.row_id);
        node.actions = if self.enabled {
            a11y_tree::Actions::PRESS | a11y_tree::Actions::SELECT
        } else {
            a11y_tree::Actions::empty()
        };
    }

    fn handle_action(
        &mut self,
        cx: &mut Cx,
        action: &a11y_tree::ActionRequest,
        _scope: &mut Scope,
    ) -> a11y_tree::ActionResult {
        if !self.enabled {
            return a11y_tree::ActionResult::Disabled;
        }
        match action.action {
            a11y_tree::Actions::PRESS | a11y_tree::Actions::SELECT => {
                cx.widget_action(
                    self.uid,
                    KitVirtualRowEvent::Clicked {
                        row_id: self.row_id.clone(),
                        double_click: false,
                    },
                );
                a11y_tree::ActionResult::Handled
            }
            _ => a11y_tree::ActionResult::Unhandled,
        }
    }

    fn is_interactive(&self) -> bool {
        false
    }

    fn handle_event(&mut self, cx: &mut Cx, event: &Event, _scope: &mut Scope) {
        if !self.enabled {
            return;
        }
        match event.hits(cx, self.draw_bg.area()) {
            Hit::FingerHoverIn(_) => {
                self.hovered = true;
                cx.set_cursor(MouseCursor::Hand);
                self.draw_bg.redraw(cx);
            }
            Hit::FingerHoverOut(_) => {
                self.hovered = false;
                self.draw_bg.redraw(cx);
            }
            Hit::FingerDown(fe) if fe.is_primary_hit() => {
                cx.widget_action(
                    self.uid,
                    KitVirtualRowEvent::Clicked {
                        row_id: self.row_id.clone(),
                        double_click: fe.tap_count >= 2,
                    },
                );
            }
            _ => {}
        }
    }

    fn draw_walk(&mut self, cx: &mut Cx2d, _scope: &mut Scope, walk: Walk) -> DrawStep {
        self.text_spans.begin_draw(cx, &mut self.draw_selection);
        let pad_x = MD.row_pad_x_px as f64;
        let pad_y = MD.row_pad_y_px as f64;
        self.draw_bg.selected = if self.selected { 1.0 } else { 0.0 };
        self.draw_bg.hover = if self.hovered && self.enabled {
            1.0
        } else {
            0.0
        };
        self.draw_bg.focus = if self.focused && self.enabled {
            1.0
        } else {
            0.0
        };
        self.draw_bg.invalid = if self
            .validation_error
            .as_ref()
            .is_some_and(|e| !e.is_empty())
        {
            1.0
        } else {
            0.0
        };
        self.draw_bg.disabled = if self.enabled { 0.0 } else { 1.0 };

        self.draw_bg.begin(
            cx,
            walk,
            Layout {
                flow: Flow::Down,
                padding: Inset {
                    left: pad_x,
                    right: pad_x,
                    top: pad_y,
                    bottom: pad_y,
                },
                spacing: 3.0,
                clip_x: true,
                clip_y: true,
                ..Default::default()
            },
        );

        let avail_w = cx.turtle().inner_width().max(24.0);
        let alpha = if self.enabled { 1.0 } else { 0.55 };

        // Top line: title + optional right-aligned badge
        let badge_w = if let Some(b) = &self.badge {
            if !b.is_empty() {
                let blaid =
                    self.draw_badge
                        .layout(cx.cx.cx, 0.0, 0.0, None, false, Align::default(), b);
                (blaid.size_in_lpxs.width * self.draw_badge.font_scale) as f64 + 8.0
            } else {
                0.0
            }
        } else {
            0.0
        };

        let title_col_w = (avail_w - badge_w).max(16.0);
        cx.begin_turtle(
            Walk::fill_fit(),
            Layout {
                flow: Flow::right(),
                align: Align { x: 0.0, y: 0.5 },
                clip_x: true,
                clip_y: true,
                ..Default::default()
            },
        );
        self.draw_title.color = Vec4f {
            w: self.fg_color.w * alpha,
            ..self.fg_color
        };
        let tlaid = self.draw_title.layout(
            cx.cx.cx,
            0.0,
            0.0,
            Some((title_col_w as f32) / self.draw_title.font_scale.max(0.0001)),
            false,
            Align::default(),
            &self.title,
        );
        cx.begin_turtle(
            Walk::fixed(
                title_col_w,
                ((tlaid.size_in_lpxs.height * self.draw_title.font_scale) as f64).max(16.0),
            ),
            Layout {
                clip_x: true,
                clip_y: true,
                ..Default::default()
            },
        );
        let trect = self.draw_title.draw_walk_laidout(cx, Walk::fit(), &tlaid);
        self.text_spans.push_laidout(
            cx,
            &mut self.draw_selection,
            trect,
            tlaid,
            &self.title,
            None,
            self.draw_title.font_scale,
            self.draw_title.ink_centered,
            "\n",
        );
        cx.end_turtle();

        if let Some(b) = &self.badge {
            if !b.is_empty() {
                self.draw_badge.color = Vec4f {
                    w: self.muted_color.w * alpha,
                    ..self.muted_color
                };
                let (brect, blaid) =
                    self.draw_badge
                        .draw_walk_keep(cx, Walk::fit(), Align::default(), b);
                self.text_spans.push_laidout(
                    cx,
                    &mut self.draw_selection,
                    brect,
                    blaid,
                    b,
                    None,
                    self.draw_badge.font_scale,
                    self.draw_badge.ink_centered,
                    " · ",
                );
            }
        }
        cx.end_turtle();

        if let Some(sub) = &self.subtitle {
            if !sub.is_empty() {
                self.draw_subtitle.color = Vec4f {
                    w: self.muted_color.w * alpha,
                    ..self.muted_color
                };
                let slaid = self.draw_subtitle.layout(
                    cx.cx.cx,
                    0.0,
                    0.0,
                    Some((avail_w as f32) / self.draw_subtitle.font_scale.max(0.0001)),
                    true,
                    Align::default(),
                    sub,
                );
                let srect = self
                    .draw_subtitle
                    .draw_walk_laidout(cx, Walk::fit(), &slaid);
                self.text_spans.push_laidout(
                    cx,
                    &mut self.draw_selection,
                    srect,
                    slaid,
                    sub,
                    None,
                    self.draw_subtitle.font_scale,
                    self.draw_subtitle.ink_centered,
                    "\n",
                );
            }
        }

        if let Some(err) = &self.validation_error {
            if !err.is_empty() {
                self.draw_error.color = Vec4f {
                    w: self.danger_color.w * alpha,
                    ..self.danger_color
                };
                let elaid = self.draw_error.layout(
                    cx.cx.cx,
                    0.0,
                    0.0,
                    Some((avail_w as f32) / self.draw_error.font_scale.max(0.0001)),
                    true,
                    Align::default(),
                    err,
                );
                let erect = self.draw_error.draw_walk_laidout(cx, Walk::fit(), &elaid);
                self.text_spans.push_laidout(
                    cx,
                    &mut self.draw_selection,
                    erect,
                    elaid,
                    err,
                    None,
                    self.draw_error.font_scale,
                    self.draw_error.ink_centered,
                    "\n",
                );
            }
        }

        self.draw_bg.end(cx);
        DrawStep::done()
    }
}

#[derive(Script, WidgetRef, WidgetSet, WidgetRegister)]
pub struct KitVirtualList {
    #[uid]
    uid: WidgetUid,
    #[source]
    source: ScriptObjectRef,
    #[walk]
    walk: Walk,
    #[live]
    draw_surface: DrawKitVirtualSurface,
    #[live]
    draw_scrollbar: DrawKitVirtualScrollbar,
    #[live]
    draw_measure_title: DrawText,
    #[live]
    draw_measure_subtitle: DrawText,
    #[live]
    draw_measure_error: DrawText,
    #[live]
    draw_empty_title: DrawText,
    #[live]
    draw_empty_desc: DrawText,

    #[live(true)]
    pub visible: bool,
    #[live(true)]
    pub enabled: bool,
    #[live(false)]
    pub controlled: bool,
    #[live(40.0)]
    pub estimated_row_height: f64,
    #[live(3.0)]
    pub overscan_rows: f64,
    #[live]
    pub a11y_name: ArcStringMut,
    #[live]
    pub empty_title: ArcStringMut,
    #[live]
    pub empty_description: ArcStringMut,
    #[live]
    pub empty_action_text: ArcStringMut,

    #[live]
    row_template: ScriptObjectRef,
    #[live]
    pub empty_slot: WidgetRef,
    #[live]
    pub empty_action_btn: WidgetRef,

    #[rust]
    seeded: bool,
    #[rust]
    runtime_visible: bool,
    #[rust]
    runtime_enabled: bool,
    #[rust]
    runtime_controlled: bool,
    #[rust]
    state: VirtualListState,
    #[rust]
    row_pool: Vec<WidgetRef>,
    #[rust]
    active_rows: Vec<WidgetRef>,
    #[rust]
    last_window: VirtualWindow,
    #[rust]
    last_font_gen: Option<(u64, u64)>,
    #[rust]
    last_layout_width: f64,
    #[rust]
    last_viewport_rect: Rect,
    #[rust]
    drawn_surface_pos: DVec2,
    #[rust]
    last_thumb_rect: Option<Rect>,
    #[rust]
    scrollbar_drag: Option<(f64, f64)>,
    #[rust]
    focus_visible: bool,
    #[rust]
    pointer_focus_pending: bool,
}

impl WidgetNode for KitVirtualList {
    fn widget_uid(&self) -> WidgetUid {
        self.uid
    }

    fn walk(&mut self, _cx: &mut Cx) -> Walk {
        self.walk
    }

    fn area(&self) -> Area {
        self.draw_surface.area()
    }

    fn visible(&self) -> bool {
        self.visible
    }

    fn set_visible(&mut self, cx: &mut Cx, visible: bool) {
        self.runtime_visible = visible;
        if self.visible != visible {
            self.visible = visible;
            self.scrollbar_drag = None;
            self.redraw(cx);
        }
    }

    fn redraw(&mut self, cx: &mut Cx) {
        self.draw_surface.redraw(cx);
        for r in &self.active_rows {
            r.redraw(cx);
        }
        self.empty_slot.redraw(cx);
        self.empty_action_btn.redraw(cx);
    }

    fn children(&self, visit: &mut dyn FnMut(LiveId, WidgetRef)) {
        if self.state.is_empty() {
            if self.empty_slot.visible() {
                visit(live_id!(empty_slot), self.empty_slot.clone());
            } else if !self.empty_action_text.as_ref().is_empty() {
                visit(live_id!(empty_action_btn), self.empty_action_btn.clone());
            }
        } else {
            for (i, row) in self.active_rows.iter().enumerate() {
                visit(LiveId::from_num(live_id!(vrow).0, i as u64), row.clone());
            }
        }
    }

    fn find_widgets_from_point(&self, cx: &Cx, point: DVec2, found: &mut dyn FnMut(&WidgetRef)) {
        if !self.visible {
            return;
        }
        if self.state.is_empty() {
            if self.empty_slot.visible() {
                self.empty_slot.find_widgets_from_point(cx, point, found);
            } else if !self.empty_action_text.as_ref().is_empty() {
                self.empty_action_btn
                    .find_widgets_from_point(cx, point, found);
            }
        } else {
            for row in &self.active_rows {
                row.find_widgets_from_point(cx, point, found);
            }
        }
    }

    fn selection_text_len(&self) -> usize {
        if !self.visible {
            return 0;
        }
        let parts = crate::selection::collect_child_selection_parts(
            self.active_rows.iter().map(|r| (r.clone(), "\n")),
        );
        crate::selection::parts_text_len(&parts)
    }

    fn selection_point_to_char_index(&self, cx: &Cx, abs: DVec2) -> Option<usize> {
        if !self.visible {
            return None;
        }
        let parts = crate::selection::collect_child_selection_parts(
            self.active_rows.iter().map(|r| (r.clone(), "\n")),
        );
        crate::selection::parts_point_to_char_index(cx, self.draw_surface.area(), &parts, abs)
    }

    fn selection_set(&mut self, anchor: usize, cursor: usize) {
        let parts = crate::selection::collect_child_selection_parts(
            self.active_rows.iter().map(|r| (r.clone(), "\n")),
        );
        crate::selection::parts_selection_set(&parts, anchor, cursor);
    }

    fn selection_clear(&mut self) {
        crate::selection::parts_selection_clear(self.active_rows.iter().cloned());
    }

    fn selection_select_all(&mut self) {
        let parts = crate::selection::collect_child_selection_parts(
            self.active_rows.iter().map(|r| (r.clone(), "\n")),
        );
        crate::selection::parts_selection_select_all(&parts);
    }

    fn selection_get_text_for_range(&self, start: usize, end: usize) -> String {
        if !self.visible {
            return String::new();
        }
        let parts = crate::selection::collect_child_selection_parts(
            self.active_rows.iter().map(|r| (r.clone(), "\n")),
        );
        crate::selection::parts_get_text_for_range(&parts, start, end)
    }

    fn selection_get_full_text(&self) -> String {
        if !self.visible {
            return String::new();
        }
        let parts = crate::selection::collect_child_selection_parts(
            self.active_rows.iter().map(|r| (r.clone(), "\n")),
        );
        crate::selection::parts_get_full_text(&parts)
    }
}

impl ScriptHook for KitVirtualList {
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
        let is_reload = apply.is_reload();
        if !self.seeded && !is_reload {
            self.seeded = true;
            self.runtime_visible = self.visible;
            self.runtime_enabled = self.enabled;
            self.runtime_controlled = self.controlled;
            self.state = VirtualListState::new(
                self.estimated_row_height,
                (self.overscan_rows.round() as usize).min(32),
            );
        } else if is_reload {
            self.visible = self.runtime_visible;
            self.enabled = self.runtime_enabled;
            self.controlled = self.runtime_controlled;
            self.row_pool.clear();
            self.active_rows.clear();
        } else {
            self.runtime_visible = self.visible;
            self.runtime_enabled = self.enabled;
            self.runtime_controlled = self.controlled;
            self.state
                .set_estimated_row_height(self.estimated_row_height);
            self.state
                .set_overscan_rows((self.overscan_rows.round() as usize).min(32));
        }
    }
}

impl KitVirtualList {
    pub fn set_enabled(&mut self, cx: &mut Cx, enabled: bool) {
        self.runtime_enabled = enabled;
        if self.enabled != enabled {
            self.enabled = enabled;
            if !enabled {
                self.scrollbar_drag = None;
                let a = self.draw_surface.area();
                if !a.is_empty() && cx.has_key_focus(a) {
                    cx.set_key_focus(Area::Empty);
                }
            }
            self.redraw(cx);
        }
    }

    pub fn try_set_rows(
        &mut self,
        cx: &mut Cx,
        rows: Vec<VirtualRowSpec>,
    ) -> Result<(), VirtualListError> {
        self.state.try_set_rows(rows)?;
        self.redraw(cx);
        cx.widget_tree_mark_dirty(self.uid);
        Ok(())
    }

    pub fn try_insert_rows(
        &mut self,
        cx: &mut Cx,
        at_index: usize,
        new_rows: Vec<VirtualRowSpec>,
    ) -> Result<(), VirtualListError> {
        self.state.try_insert_rows(at_index, new_rows)?;
        self.redraw(cx);
        cx.widget_tree_mark_dirty(self.uid);
        Ok(())
    }

    pub fn remove_row(&mut self, cx: &mut Cx, row_id: &str) -> bool {
        let removed = self.state.remove_row(row_id);
        if removed {
            self.redraw(cx);
            cx.widget_tree_mark_dirty(self.uid);
        }
        removed
    }

    pub fn set_selected_id(&mut self, cx: &mut Cx, id: Option<&str>) -> bool {
        let changed = self.state.set_selected_id(id);
        if changed {
            self.redraw(cx);
        }
        changed
    }

    pub fn set_focused_id(&mut self, cx: &mut Cx, id: Option<&str>) -> bool {
        let changed = self.state.set_focused_id(id);
        if changed {
            self.redraw(cx);
        }
        changed
    }

    pub fn set_row_validation_error(
        &mut self,
        cx: &mut Cx,
        row_id: &str,
        error: Option<String>,
    ) -> bool {
        let changed = self.state.set_row_validation_error(row_id, error);
        if changed {
            self.redraw(cx);
        }
        changed
    }

    pub fn record_measured_height(
        &mut self,
        cx: &mut Cx,
        row_id: &str,
        measured_height_px: f64,
    ) -> bool {
        let changed = self
            .state
            .record_measured_height(row_id, measured_height_px);
        if changed {
            self.redraw(cx);
        }
        changed
    }

    pub fn scroll_to(&mut self, cx: &mut Cx, scroll_y_px: f64) -> bool {
        let changed = self.state.scroll_to(scroll_y_px);
        if changed {
            self.redraw(cx);
        }
        changed
    }

    pub fn scroll_to_row_offset(
        &mut self,
        cx: &mut Cx,
        row_id: &str,
        in_row_offset_px: f64,
    ) -> bool {
        let changed = self.state.scroll_to_row_offset(row_id, in_row_offset_px);
        if changed {
            self.redraw(cx);
        }
        changed
    }

    pub fn scroll_row_into_view(&mut self, cx: &mut Cx, row_id: &str) -> bool {
        let changed = self.state.scroll_row_into_view(row_id);
        if changed {
            self.redraw(cx);
        }
        changed
    }

    pub fn selected_id(&self) -> Option<&str> {
        self.state.selected_id()
    }

    pub fn focused_id(&self) -> Option<&str> {
        self.state.focused_id()
    }

    pub fn anchor(&self) -> Option<ScrollAnchor> {
        self.state.anchor().cloned()
    }

    pub fn scroll_y_px(&self) -> f64 {
        self.state.scroll_y_px()
    }

    pub fn max_scroll_y_px(&self) -> f64 {
        self.state.max_scroll_y_px()
    }

    pub fn total_row_count(&self) -> usize {
        self.state.len()
    }

    /// Actual number of pooled `KitVirtualRowWidget` instances currently mounted in the widget tree!
    pub fn mounted_row_count(&self) -> usize {
        self.active_rows.len()
    }

    pub fn last_window(&self) -> &VirtualWindow {
        &self.last_window
    }

    pub fn selected(&self, actions: &Actions) -> Option<String> {
        for act in actions.filter_widget_actions_cast::<KitVirtualListAction>(self.uid) {
            if let KitVirtualListAction::Selected(id) = act {
                return Some(id);
            }
        }
        None
    }

    pub fn activated(&self, actions: &Actions) -> Option<String> {
        for act in actions.filter_widget_actions_cast::<KitVirtualListAction>(self.uid) {
            if let KitVirtualListAction::Activated(id) = act {
                return Some(id);
            }
        }
        None
    }

    pub fn empty_action_requested(&self, actions: &Actions) -> bool {
        actions
            .filter_widget_actions_cast::<KitVirtualListAction>(self.uid)
            .any(|a| matches!(a, KitVirtualListAction::EmptyActionRequested))
    }

    fn measure_row_height(&mut self, cx: &mut Cx, mrow: &MountedVirtualRow, row_w: f64) -> f64 {
        let content_w = (row_w - 2.0 * (MD.row_pad_x_px as f64)).max(24.0);
        let tlaid = self.draw_measure_title.layout(
            cx,
            0.0,
            0.0,
            Some((content_w as f32) / self.draw_measure_title.font_scale.max(0.0001)),
            false,
            Align::default(),
            &mrow.title,
        );
        let mut h = 2.0 * (MD.row_pad_y_px as f64)
            + ((tlaid.size_in_lpxs.height * self.draw_measure_title.font_scale) as f64).max(16.0);

        if let Some(sub) = &mrow.subtitle {
            if !sub.is_empty() {
                let slaid = self.draw_measure_subtitle.layout(
                    cx,
                    0.0,
                    0.0,
                    Some((content_w as f32) / self.draw_measure_subtitle.font_scale.max(0.0001)),
                    true,
                    Align::default(),
                    sub,
                );
                h += 3.0
                    + (slaid.size_in_lpxs.height * self.draw_measure_subtitle.font_scale) as f64;
            }
        }
        if let Some(err) = &mrow.validation_error {
            if !err.is_empty() {
                let elaid = self.draw_measure_error.layout(
                    cx,
                    0.0,
                    0.0,
                    Some((content_w as f32) / self.draw_measure_error.font_scale.max(0.0001)),
                    true,
                    Align::default(),
                    err,
                );
                h += 3.0 + (elaid.size_in_lpxs.height * self.draw_measure_error.font_scale) as f64;
            }
        }
        h.max(MD.min_row_height_px)
    }
}

impl Widget for KitVirtualList {
    fn semantics(&self, cx: &Cx, node: &mut a11y_tree::Node) {
        node.role = a11y_tree::Role::List;
        node.states.set(a11y_tree::States::HIDDEN, !self.visible);
        node.states.set(a11y_tree::States::DISABLED, !self.enabled);
        let focusable = self.enabled && self.visible && !self.state.is_empty();
        node.states.set(a11y_tree::States::FOCUSABLE, focusable);
        let surf = self.draw_surface.area();
        node.states.set(
            a11y_tree::States::FOCUSED,
            focusable && !surf.is_empty() && cx.has_key_focus(surf),
        );
        let name = self.a11y_name.as_ref();
        makepad_platform::a11y::set_string(
            &mut node.name,
            if name.is_empty() {
                "Virtual list"
            } else {
                name
            },
        );
        if let Some(sel) = self.state.selected_id() {
            makepad_platform::a11y::set_string(&mut node.value, sel);
        }
        node.actions = if focusable {
            a11y_tree::Actions::FOCUS | a11y_tree::Actions::SCROLL
        } else {
            a11y_tree::Actions::empty()
        };
    }

    fn handle_action(
        &mut self,
        cx: &mut Cx,
        action: &a11y_tree::ActionRequest,
        _scope: &mut Scope,
    ) -> a11y_tree::ActionResult {
        if !self.enabled {
            return a11y_tree::ActionResult::Disabled;
        }
        match action.action {
            a11y_tree::Actions::FOCUS => {
                navigation::set_keyboard_modality(cx, true);
                self.focus_visible = true;
                cx.set_key_focus(self.draw_surface.area());
                self.redraw(cx);
                a11y_tree::ActionResult::Handled
            }
            a11y_tree::Actions::SCROLL => {
                let step = (self.state.viewport_height_px() * 0.8).max(40.0);
                if self.state.scroll_by(step) {
                    cx.widget_action(
                        self.uid,
                        KitVirtualListAction::Scrolled {
                            scroll_y_px: self.state.scroll_y_px(),
                            anchor: self.state.anchor().cloned(),
                        },
                    );
                    self.redraw(cx);
                }
                a11y_tree::ActionResult::Handled
            }
            _ => a11y_tree::ActionResult::Unhandled,
        }
    }

    fn is_interactive(&self) -> bool {
        false
    }

    fn handle_event(&mut self, cx: &mut Cx, event: &Event, scope: &mut Scope) {
        if !self.visible {
            return;
        }
        let surf = self.draw_surface.area();
        if let Event::KeyFocus(kf) = event {
            if !surf.is_empty() && kf.focus == surf {
                let from_ptr = std::mem::take(&mut self.pointer_focus_pending);
                self.focus_visible = !from_ptr && navigation::is_keyboard_modality(cx);
                if self.state.focused_id().is_none() {
                    let _ = self.state.step_focus(0);
                }
                self.redraw(cx);
            } else if !surf.is_empty() && kf.prev == surf {
                self.pointer_focus_pending = false;
                self.focus_visible = false;
                self.redraw(cx);
            }
        }
        if !self.enabled {
            return;
        }

        if self.state.is_empty() {
            if self.empty_slot.visible() {
                self.empty_slot.handle_event(cx, event, scope);
            } else if !self.empty_action_text.as_ref().is_empty() {
                let btn_acts = cx.capture_actions(|cx| {
                    self.empty_action_btn.handle_event(cx, event, scope);
                });
                let clicked = self.empty_action_btn.as_button().clicked(&btn_acts);
                cx.extend_actions(btn_acts);
                if clicked {
                    cx.widget_action(self.uid, KitVirtualListAction::EmptyActionRequested);
                }
            }
            return;
        }

        // Wheel / trackpad scrolling inside the virtual list viewport.
        if let Event::Scroll(se) = event {
            let shift = resolved_area_rect(cx, surf)
                .map_or(DVec2::default(), |r| r.pos - self.drawn_surface_pos);
            let local_pt = se.abs - shift;
            if !se.handled_y.get()
                && cx.sweep_lock_area().is_none()
                && surf.is_valid(cx)
                && surf.clipped_rect(cx).contains(se.abs)
                && self.last_viewport_rect.contains(local_pt)
            {
                let max_sy = self.state.max_scroll_y_px();
                if max_sy > 0.5 && self.state.scroll_by(se.scroll.y) {
                    se.handled_y.set(true);
                    cx.widget_action(
                        self.uid,
                        KitVirtualListAction::Scrolled {
                            scroll_y_px: self.state.scroll_y_px(),
                            anchor: self.state.anchor().cloned(),
                        },
                    );
                    self.redraw(cx);
                }
            }
        }

        // Keyboard roving navigation & clipboard copy on the single `KitVirtualList` focus stop.
        if !surf.is_empty() && cx.has_key_focus(surf) {
            if let Event::TextCopy(tc) = event {
                if tc.response.borrow().is_none() {
                    let target_id = self.state.selected_id().or_else(|| self.state.focused_id());
                    if let Some(tid) = target_id {
                        for rw in &self.active_rows {
                            if let Some(r) = rw.borrow::<KitVirtualRowWidget>() {
                                if r.row_id == tid {
                                    *tc.response.borrow_mut() = Some(r.accessible_name());
                                    break;
                                }
                            }
                        }
                    }
                }
            }
            if let Event::KeyDown(ke) = event {
                if ke.key_code == KeyCode::KeyC
                    && (ke.modifiers.logo || ke.modifiers.control)
                    && !ke.modifiers.alt
                {
                    let target_id = self.state.selected_id().or_else(|| self.state.focused_id());
                    if let Some(tid) = target_id {
                        for rw in &self.active_rows {
                            if let Some(r) = rw.borrow::<KitVirtualRowWidget>() {
                                if r.row_id == tid {
                                    cx.copy_to_clipboard(&r.accessible_name());
                                    break;
                                }
                            }
                        }
                    }
                    return;
                }
                let page_rows = ((self.state.viewport_height_px()
                    / self.estimated_row_height.max(20.0))
                .floor() as isize)
                    .max(1);
                let delta = match ke.key_code {
                    KeyCode::ArrowDown => Some(1isize),
                    KeyCode::ArrowUp => Some(-1isize),
                    KeyCode::PageDown => Some(page_rows),
                    KeyCode::PageUp => Some(-page_rows),
                    KeyCode::Home => Some(-(self.state.len() as isize)),
                    KeyCode::End => Some(self.state.len() as isize),
                    _ => None,
                };
                if let Some(d) = delta {
                    navigation::set_keyboard_modality(cx, true);
                    self.focus_visible = true;
                    if self.state.step_focus(d).is_some() {
                        self.redraw(cx);
                    }
                    return;
                }
                if !ke.is_repeat
                    && matches!(
                        ke.key_code,
                        KeyCode::ReturnKey | KeyCode::NumpadEnter | KeyCode::Space
                    )
                {
                    if let Some(fid) = self.state.focused_id().map(str::to_owned) {
                        if let Some(sel) = self.state.select_user(&fid, self.controlled) {
                            cx.widget_action(self.uid, KitVirtualListAction::Selected(sel));
                        }
                        cx.widget_action(self.uid, KitVirtualListAction::Activated(fid));
                        self.redraw(cx);
                    }
                    return;
                }
            }
        }

        // Scrollbar thumb drag handling.
        if let Some(thumb) = self.last_thumb_rect {
            match event.hits(cx, self.draw_scrollbar.area()) {
                Hit::FingerDown(fe) if fe.is_primary_hit() => {
                    cx.claim_finger_drag(fe.digit_id);
                    self.scrollbar_drag = Some((fe.abs.y, self.state.scroll_y_px()));
                    self.draw_scrollbar.redraw(cx);
                    return;
                }
                Hit::FingerMove(fe) => {
                    if let Some((start_y, start_scroll)) = self.scrollbar_drag {
                        let track_h = (self.last_viewport_rect.size.y - 4.0).max(12.0);
                        let travel = (track_h - thumb.size.y).max(1.0);
                        let max_sy = self.state.max_scroll_y_px();
                        let next_sy = start_scroll + ((fe.abs.y - start_y) / travel) * max_sy;
                        if self.state.scroll_to(next_sy) {
                            cx.widget_action(
                                self.uid,
                                KitVirtualListAction::Scrolled {
                                    scroll_y_px: self.state.scroll_y_px(),
                                    anchor: self.state.anchor().cloned(),
                                },
                            );
                            self.redraw(cx);
                        }
                        return;
                    }
                }
                Hit::FingerUp(_) => {
                    if self.scrollbar_drag.take().is_some() {
                        self.draw_scrollbar.redraw(cx);
                    }
                }
                _ => {}
            }
        }

        // Mounted row hit dispatch (strictly `<= active_rows.len()`!).
        let row_acts = cx.capture_actions(|cx| {
            for r in &self.active_rows {
                r.handle_event(cx, event, scope);
            }
        });
        for act in row_acts {
            if let Some(wa) = act.as_widget_action() {
                if let KitVirtualRowEvent::Clicked {
                    row_id,
                    double_click,
                } = wa.cast()
                {
                    self.pointer_focus_pending = true;
                    self.focus_visible = false;
                    navigation::set_keyboard_modality(cx, false);
                    cx.set_key_focus_from_user(surf);
                    if let Some(sel) = self.state.select_user(&row_id, self.controlled) {
                        cx.widget_action(self.uid, KitVirtualListAction::Selected(sel));
                    }
                    if double_click {
                        cx.widget_action(self.uid, KitVirtualListAction::Activated(row_id));
                    }
                    self.redraw(cx);
                    return;
                }
            }
        }
    }

    fn draw_walk(&mut self, cx: &mut Cx2d, scope: &mut Scope, walk: Walk) -> DrawStep {
        if !self.visible {
            return DrawStep::done();
        }
        let surf_before = self.draw_surface.area();
        let list_focused = self.enabled && !surf_before.is_empty() && cx.has_key_focus(surf_before);
        self.draw_surface.focus = if list_focused && self.focus_visible {
            1.0
        } else {
            0.0
        };

        let pad = MD.pad_px as f64;
        self.draw_surface.begin(
            cx,
            walk,
            Layout {
                flow: Flow::Down,
                padding: Inset {
                    left: pad,
                    right: pad,
                    top: pad,
                    bottom: pad,
                },
                clip_x: true,
                clip_y: true,
                ..Default::default()
            },
        );

        let inner_pos = cx.turtle().pos() + dvec2(pad, pad);
        let inner_w = cx.turtle().inner_width().max(48.0);
        let inner_h = {
            let h = cx.turtle().inner_height();
            if h.is_finite() && h > 1.0 {
                h
            } else {
                280.0
            }
        };
        self.last_viewport_rect = Rect {
            pos: inner_pos,
            size: dvec2(inner_w, inner_h),
        };

        if self.state.is_empty() {
            self.active_rows.clear();
            self.last_window = VirtualWindow::default();
            self.last_thumb_rect = None;

            if self.empty_slot.visible() {
                let ew = self.empty_slot.walk(cx.cx);
                let _ = self.empty_slot.draw_walk(cx, scope, ew);
            } else {
                cx.begin_turtle(
                    Walk::fixed(inner_w, inner_h),
                    Layout {
                        flow: Flow::Down,
                        align: Align { x: 0.5, y: 0.5 },
                        spacing: 8.0,
                        padding: Inset {
                            left: 16.0,
                            right: 16.0,
                            top: 16.0,
                            bottom: 16.0,
                        },
                        ..Default::default()
                    },
                );
                let et = self.empty_title.as_ref();
                if !et.is_empty() {
                    self.draw_empty_title
                        .draw_walk(cx, Walk::fit(), Align::default(), et);
                }
                let ed = self.empty_description.as_ref();
                if !ed.is_empty() {
                    self.draw_empty_desc
                        .draw_walk(cx, Walk::fit(), Align::default(), ed);
                }
                let eat = self.empty_action_text.as_ref();
                if !eat.is_empty() {
                    self.empty_action_btn.set_visible(cx.cx, true);
                    self.empty_action_btn.as_button().set_text(cx.cx, eat);
                    let bw = self.empty_action_btn.walk(cx.cx);
                    let _ = self.empty_action_btn.draw_walk(cx, scope, bw);
                } else {
                    self.empty_action_btn.set_visible(cx.cx, false);
                }
                cx.end_turtle();
            }

            self.draw_surface.end(cx);
            self.drawn_surface_pos = self.draw_surface.area().rect(cx).pos;
            return DrawStep::done();
        }

        // Detect font arrival or container width change -> invalidate stale heights while keeping ScrollAnchor!
        let font_gen = {
            let cx_ref: &mut Cx = cx.cx.cx;
            let family_gen = if cx_ref
                .has_global::<std::rc::Rc<std::cell::RefCell<makepad_draw::text::fonts::Fonts>>>()
            {
                cx_ref
                    .get_global::<std::rc::Rc<std::cell::RefCell<makepad_draw::text::fonts::Fonts>>>()
                    .borrow()
                    .font_family_generation()
            } else {
                0
            };
            (family_gen, cx_ref.script_resource_generation())
        };
        if self.last_font_gen.is_some()
            && (self.last_font_gen != Some(font_gen)
                || (inner_w - self.last_layout_width).abs() > 1.0)
        {
            self.state.invalidate_measurements_for_layout_change();
        }
        self.last_font_gen = Some(font_gen);
        self.last_layout_width = inner_w;
        self.state.set_viewport_height(inner_h);

        let scrollbar_gutter = if self.state.total_height_px() > inner_h + 1.0 {
            (MD.scrollbar_width_px as f64) + 4.0
        } else {
            0.0
        };
        let row_w = (inner_w - scrollbar_gutter).max(32.0);

        // First pass: measure actual laid-out height of visible + overscan rows and correct Fenwick!
        let probe = self.state.compute_window();
        for mrow in &probe.mounted {
            if !mrow.is_measured {
                let actual_h = self.measure_row_height(cx.cx.cx, mrow, row_w);
                let _ = self.state.record_measured_height(&mrow.id, actual_h);
            }
        }
        let window = self.state.compute_window();
        let mount_len = window.mounted.len();

        if self.row_pool.len() < mount_len && !self.row_template.is_zero() {
            let tpl = self.row_template.clone();
            while self.row_pool.len() < mount_len {
                let w = cx
                    .cx
                    .with_vm(|vm| WidgetRef::script_from_value(vm, tpl.as_object().into()));
                self.row_pool.push(w);
            }
        }

        let prev_mounted_len = self.active_rows.len();
        self.active_rows.clear();
        let show_row_focus = list_focused && self.focus_visible;

        for (slot_i, mrow) in window.mounted.iter().enumerate() {
            let Some(rw) = self.row_pool.get(slot_i).cloned() else {
                break;
            };
            if let Some(mut inner) = rw.borrow_mut::<KitVirtualRowWidget>() {
                inner.bind_mounted_row(mrow, window.total_rows, self.enabled, show_row_focus);
            }
            let y = inner_pos.y + (mrow.top_px - window.scroll_y_px);
            let rwalk = Walk::fixed(row_w, mrow.height_px).with_abs_pos(dvec2(inner_pos.x, y));
            let _ = rw.draw_walk(cx, scope, rwalk);
            self.active_rows.push(rw);
        }

        if self.active_rows.len() != prev_mounted_len {
            cx.cx.widget_tree_mark_dirty(self.uid);
        }

        // Draw rounded vertical scrollbar thumb when content exceeds viewport.
        if window.max_scroll_y_px > 0.5 && window.total_height_px > inner_h {
            let track_h = (inner_h - 4.0).max(12.0);
            let ratio = (inner_h / window.total_height_px).clamp(0.08, 0.92);
            let thumb_h = (track_h * ratio).max(20.0).min(track_h);
            let travel = (track_h - thumb_h).max(0.0);
            let progress = (window.scroll_y_px / window.max_scroll_y_px).clamp(0.0, 1.0);
            let thumb_rect = Rect {
                pos: dvec2(
                    inner_pos.x + inner_w - (MD.scrollbar_width_px as f64) - 1.0,
                    inner_pos.y + 2.0 + travel * progress,
                ),
                size: dvec2(MD.scrollbar_width_px as f64, thumb_h),
            };
            self.draw_scrollbar.active = if self.scrollbar_drag.is_some() {
                1.0
            } else {
                0.0
            };
            self.draw_scrollbar.draw_abs(cx, thumb_rect);
            self.last_thumb_rect = Some(thumb_rect);
        } else {
            self.last_thumb_rect = None;
        }

        self.last_window = window;
        self.draw_surface.end(cx);
        self.drawn_surface_pos = self.draw_surface.area().rect(cx).pos;

        if self.enabled {
            cx.add_nav_stop(
                self.draw_surface.area(),
                NavRole::TextInput,
                Inset::default(),
            );
        }
        DrawStep::done()
    }
}

impl KitVirtualListRef {
    pub fn set_enabled(&self, cx: &mut Cx, enabled: bool) {
        if let Some(mut vl) = self.borrow_mut() {
            vl.set_enabled(cx, enabled);
        }
    }

    pub fn try_set_rows(
        &self,
        cx: &mut Cx,
        rows: Vec<VirtualRowSpec>,
    ) -> Result<(), VirtualListError> {
        self.borrow_mut()
            .map_or(Ok(()), |mut vl| vl.try_set_rows(cx, rows))
    }

    pub fn try_insert_rows(
        &self,
        cx: &mut Cx,
        at_index: usize,
        new_rows: Vec<VirtualRowSpec>,
    ) -> Result<(), VirtualListError> {
        self.borrow_mut()
            .map_or(Ok(()), |mut vl| vl.try_insert_rows(cx, at_index, new_rows))
    }

    pub fn remove_row(&self, cx: &mut Cx, row_id: &str) -> bool {
        self.borrow_mut()
            .is_some_and(|mut vl| vl.remove_row(cx, row_id))
    }

    pub fn set_selected_id(&self, cx: &mut Cx, id: Option<&str>) -> bool {
        self.borrow_mut()
            .is_some_and(|mut vl| vl.set_selected_id(cx, id))
    }

    pub fn set_focused_id(&self, cx: &mut Cx, id: Option<&str>) -> bool {
        self.borrow_mut()
            .is_some_and(|mut vl| vl.set_focused_id(cx, id))
    }

    pub fn set_row_validation_error(
        &self,
        cx: &mut Cx,
        row_id: &str,
        error: Option<String>,
    ) -> bool {
        self.borrow_mut()
            .is_some_and(|mut vl| vl.set_row_validation_error(cx, row_id, error))
    }

    pub fn record_measured_height(&self, cx: &mut Cx, row_id: &str, height_px: f64) -> bool {
        self.borrow_mut()
            .is_some_and(|mut vl| vl.record_measured_height(cx, row_id, height_px))
    }

    pub fn scroll_to(&self, cx: &mut Cx, scroll_y_px: f64) -> bool {
        self.borrow_mut()
            .is_some_and(|mut vl| vl.scroll_to(cx, scroll_y_px))
    }

    pub fn scroll_to_row_offset(&self, cx: &mut Cx, row_id: &str, in_row_offset_px: f64) -> bool {
        self.borrow_mut()
            .is_some_and(|mut vl| vl.scroll_to_row_offset(cx, row_id, in_row_offset_px))
    }

    pub fn scroll_row_into_view(&self, cx: &mut Cx, row_id: &str) -> bool {
        self.borrow_mut()
            .is_some_and(|mut vl| vl.scroll_row_into_view(cx, row_id))
    }

    pub fn selected_id(&self) -> Option<String> {
        self.borrow()
            .and_then(|vl| vl.selected_id().map(str::to_owned))
    }

    pub fn focused_id(&self) -> Option<String> {
        self.borrow()
            .and_then(|vl| vl.focused_id().map(str::to_owned))
    }

    pub fn anchor(&self) -> Option<ScrollAnchor> {
        self.borrow().and_then(|vl| vl.anchor())
    }

    pub fn scroll_y_px(&self) -> f64 {
        self.borrow().map_or(0.0, |vl| vl.scroll_y_px())
    }

    pub fn max_scroll_y_px(&self) -> f64 {
        self.borrow().map_or(0.0, |vl| vl.max_scroll_y_px())
    }

    pub fn total_row_count(&self) -> usize {
        self.borrow().map_or(0, |vl| vl.total_row_count())
    }

    pub fn mounted_row_count(&self) -> usize {
        self.borrow().map_or(0, |vl| vl.mounted_row_count())
    }

    pub fn selected(&self, actions: &Actions) -> Option<String> {
        self.borrow().and_then(|vl| vl.selected(actions))
    }

    pub fn activated(&self, actions: &Actions) -> Option<String> {
        self.borrow().and_then(|vl| vl.activated(actions))
    }

    pub fn empty_action_requested(&self, actions: &Actions) -> bool {
        self.borrow()
            .is_some_and(|vl| vl.empty_action_requested(actions))
    }
}
