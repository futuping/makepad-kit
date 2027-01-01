//! Resizable split pane (`K-030 KitSplitPane` & `KitSplitPaneVertical`, `features = ["workbench"]`)
//! aligned with `shadcn/ui` Base (`base-nova` `ResizablePanelGroup` + `ResizableHandle` with
//! device-pixel-snapped `1px` hairline, optional `4×24` grip pill, and `:focus-visible` ring).
//!
//! Stores relative `ratio` (`0.0..=1.0`), clamps dynamically at layout time without overwriting
//! stored `committed_ratio` (zero shrink/expand or cross-DPI drift), prioritizes the primary
//! (`first`) pane without negative widths when `min_first + min_second > avail`, emits preview
//! updates during drag with a single commit on release, cancels cleanly on `Escape` or pointer
//! capture loss, resets on double-click or `Enter`, and supports arrow-key resize.
use crate::{makepad_widgets::*, navigation};
pub use makepad_kit_model::{SplitAxis, SplitLayout, SplitPaneMetrics, SplitPaneState};

const MD: SplitPaneMetrics = SplitPaneMetrics::DEFAULT;

#[derive(Clone, Debug, PartialEq, Default)]
pub enum KitSplitPaneAction {
    #[default]
    None,
    PreviewChanged(f64),
    Committed(f64),
    Reset(f64),
    Cancelled,
}

script_mod! {
    use mod.prelude.widgets_internal.*
    use mod.widgets.*
    let p = mod.kit.palette

    mod.kit.DrawKitSplitterHandleBase = #(DrawKitSplitterHandle::script_component(vm))
    set_type_default() do #(DrawKitSplitterHandle::script_shader(vm)){
        ..mod.draw.DrawQuad
    }

    mod.kit.KitSplitPaneBase = #(KitSplitPane::register_widget(vm))
    mod.kit.KitSplitPane = set_type_default() do mod.kit.KitSplitPaneBase{
        width: Fill
        height: Fill
        visible: true
        enabled: true
        controlled: false
        vertical: false
        with_handle: true
        ratio: 0.35
        default_ratio: 0.35
        min_first_px: 120.0
        min_second_px: 120.0
        a11y_name: "Resize panes"

        first: View{ width: Fill height: Fill clip_x: true clip_y: true }
        second: View{ width: Fill height: Fill clip_x: true clip_y: true }

        draw_handle +: {
            line_color: uniform(p.border)
            grip_color: uniform(p.outline_stroke)
            grip_fill: uniform(p.secondary)
            focus_color: uniform(p.ring)
            halo_color: uniform(p.halo)

            pixel: fn() {
                let q = self.pos * self.rect_size
                let dpi = max(self.draw_pass.dpi_factor, 1.0)
                let one_px = max(1.0, floor(dpi + 0.5)) / dpi
                let mid = self.rect_size * 0.5

                var line_cov = 0.0
                var halo_cov = 0.0
                if self.vertical > 0.5 {
                    let y0 = floor(mid.y * dpi + 0.5) / dpi
                    line_cov = step(y0 - one_px * 0.5, q.y) * step(q.y, y0 + one_px * 0.5)
                    halo_cov = step(mid.y - 2.5, q.y) * step(q.y, mid.y + 2.5)
                } else {
                    let x0 = floor(mid.x * dpi + 0.5) / dpi
                    line_cov = step(x0 - one_px * 0.5, q.x) * step(q.x, x0 + one_px * 0.5)
                    halo_cov = step(mid.x - 2.5, q.x) * step(q.x, mid.x + 2.5)
                }

                let active = max(self.focus, self.dragging)
                let lcol = mix(self.line_color, self.focus_color, max(active, self.hover * 0.65))
                var out_col = Pal.premul(self.halo_color) * halo_cov * active
                    + Pal.premul(lcol) * line_cov

                if self.with_handle > 0.5 {
                    var half_g = vec2(2.0, 12.0)
                    if self.vertical > 0.5 {
                        half_g = vec2(12.0, 2.0)
                    }
                    let r = 2.0
                    let d = abs(q - mid) - half_g + vec2(r)
                    let dist = length(max(d, vec2(0.0))) + min(max(d.x, d.y), 0.0) - r
                    let g_out = clamp(0.5 - dist * dpi, 0.0, 1.0)
                    let g_in = clamp(0.5 - (dist + 1.0) * dpi, 0.0, 1.0)
                    let g_border = mix(self.grip_color, self.focus_color, active)
                    let grip = Pal.premul(self.grip_fill) * g_in
                        + Pal.premul(g_border) * (g_out - g_in)
                    out_col = out_col * (1.0 - g_out) + grip
                }
                return out_col * (1.0 - 0.5 * self.disabled)
            }
        }
    }

    mod.kit.KitSplitPaneVertical = mod.kit.KitSplitPane{
        vertical: true
    }
}

#[derive(Script, ScriptHook)]
#[repr(C)]
pub struct DrawKitSplitterHandle {
    #[deref]
    draw_super: DrawQuad,
    #[live]
    pub vertical: f32,
    #[live(1.0)]
    pub with_handle: f32,
    #[live]
    pub hover: f32,
    #[live]
    pub focus: f32,
    #[live]
    pub dragging: f32,
    #[live]
    pub disabled: f32,
}

#[derive(Script, WidgetRef, WidgetSet, WidgetRegister)]
pub struct KitSplitPane {
    #[uid]
    uid: WidgetUid,
    #[source]
    source: ScriptObjectRef,
    #[walk]
    walk: Walk,
    #[rust]
    container_area: Area,
    #[live]
    draw_handle: DrawKitSplitterHandle,

    #[live(true)]
    pub visible: bool,
    #[live(true)]
    pub enabled: bool,
    #[live(false)]
    pub controlled: bool,
    #[live(false)]
    pub vertical: bool,
    #[live(true)]
    pub with_handle: bool,
    #[live(0.35)]
    pub ratio: f64,
    #[live(0.35)]
    pub default_ratio: f64,
    #[live(120.0)]
    pub min_first_px: f64,
    #[live(120.0)]
    pub min_second_px: f64,
    #[live]
    pub a11y_name: ArcStringMut,

    #[live]
    pub first: WidgetRef,
    #[live]
    pub second: WidgetRef,

    #[rust]
    seeded: bool,
    #[rust]
    runtime_visible: bool,
    #[rust]
    runtime_enabled: bool,
    #[rust]
    runtime_controlled: bool,
    #[rust]
    runtime_vertical: bool,
    #[rust]
    runtime_with_handle: bool,
    #[rust]
    state: SplitPaneState,
    #[rust]
    last_total_lpx: f64,
    #[rust]
    last_layout: Option<SplitLayout>,
    #[rust]
    hovered: bool,
    #[rust]
    focus_visible: bool,
    #[rust]
    pointer_focus_pending: bool,
}

impl WidgetNode for KitSplitPane {
    fn widget_uid(&self) -> WidgetUid {
        self.uid
    }

    fn walk(&mut self, _cx: &mut Cx) -> Walk {
        self.walk
    }

    fn area(&self) -> Area {
        self.draw_handle.area()
    }

    fn visible(&self) -> bool {
        self.visible
    }

    fn set_visible(&mut self, cx: &mut Cx, visible: bool) {
        self.runtime_visible = visible;
        if self.visible != visible {
            self.visible = visible;
            if !visible {
                let _ = self.state.cancel_drag();
            }
            self.redraw(cx);
        }
    }

    fn redraw(&mut self, cx: &mut Cx) {
        self.container_area.redraw(cx);
        self.draw_handle.redraw(cx);
        self.first.redraw(cx);
        self.second.redraw(cx);
    }

    fn children(&self, visit: &mut dyn FnMut(LiveId, WidgetRef)) {
        visit(live_id!(first), self.first.clone());
        visit(live_id!(second), self.second.clone());
    }

    fn find_widgets_from_point(&self, cx: &Cx, point: DVec2, found: &mut dyn FnMut(&WidgetRef)) {
        if !self.visible {
            return;
        }
        self.first.find_widgets_from_point(cx, point, found);
        self.second.find_widgets_from_point(cx, point, found);
    }

    fn selection_text_len(&self) -> usize {
        if !self.visible {
            return 0;
        }
        crate::selection::parts_text_len(&crate::selection::collect_child_selection_parts([
            (self.first.clone(), "\n"),
            (self.second.clone(), "\n"),
        ]))
    }

    fn selection_point_to_char_index(&self, cx: &Cx, abs: DVec2) -> Option<usize> {
        if !self.visible {
            return None;
        }
        let parts = crate::selection::collect_child_selection_parts([
            (self.first.clone(), "\n"),
            (self.second.clone(), "\n"),
        ]);
        crate::selection::parts_point_to_char_index(cx, self.container_area, &parts, abs)
    }

    fn selection_set(&mut self, anchor: usize, cursor: usize) {
        let parts = crate::selection::collect_child_selection_parts([
            (self.first.clone(), "\n"),
            (self.second.clone(), "\n"),
        ]);
        crate::selection::parts_selection_set(&parts, anchor, cursor);
    }

    fn selection_clear(&mut self) {
        crate::selection::parts_selection_clear([self.first.clone(), self.second.clone()]);
    }

    fn selection_select_all(&mut self) {
        let parts = crate::selection::collect_child_selection_parts([
            (self.first.clone(), "\n"),
            (self.second.clone(), "\n"),
        ]);
        crate::selection::parts_selection_select_all(&parts);
    }

    fn selection_get_text_for_range(&self, start: usize, end: usize) -> String {
        if !self.visible {
            return String::new();
        }
        let parts = crate::selection::collect_child_selection_parts([
            (self.first.clone(), "\n"),
            (self.second.clone(), "\n"),
        ]);
        crate::selection::parts_get_text_for_range(&parts, start, end)
    }

    fn selection_get_full_text(&self) -> String {
        if !self.visible {
            return String::new();
        }
        let parts = crate::selection::collect_child_selection_parts([
            (self.first.clone(), "\n"),
            (self.second.clone(), "\n"),
        ]);
        crate::selection::parts_get_full_text(&parts)
    }
}

impl ScriptHook for KitSplitPane {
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
            self.runtime_vertical = self.vertical;
            self.runtime_with_handle = self.with_handle;
            let axis = if self.vertical {
                SplitAxis::Vertical
            } else {
                SplitAxis::Horizontal
            };
            self.state = SplitPaneState::new(
                axis,
                self.default_ratio,
                self.min_first_px,
                self.min_second_px,
            );
            self.state.set_ratio(self.ratio);
        } else if is_reload {
            self.visible = self.runtime_visible;
            self.enabled = self.runtime_enabled;
            self.controlled = self.runtime_controlled;
            self.vertical = self.runtime_vertical;
            self.with_handle = self.runtime_with_handle;
            self.ratio = self.state.committed_ratio();
        } else {
            self.runtime_visible = self.visible;
            self.runtime_enabled = self.enabled;
            self.runtime_controlled = self.controlled;
            self.runtime_vertical = self.vertical;
            self.runtime_with_handle = self.with_handle;
            self.state.set_axis(if self.vertical {
                SplitAxis::Vertical
            } else {
                SplitAxis::Horizontal
            });
            self.state
                .set_constraints(self.min_first_px, self.min_second_px);
            self.state.set_default_ratio(self.default_ratio);
            self.state.set_ratio(self.ratio);
        }
    }
}

impl KitSplitPane {
    pub fn enabled(&self) -> bool {
        self.enabled
    }

    pub fn set_enabled(&mut self, cx: &mut Cx, enabled: bool) {
        self.enabled = enabled;
        self.runtime_enabled = enabled;
        if !enabled {
            let _ = self.state.cancel_drag();
            self.focus_visible = false;
            let area = self.draw_handle.area();
            if !area.is_empty() && cx.has_key_focus(area) {
                cx.set_key_focus(Area::Empty);
            }
        }
        self.redraw(cx);
    }

    /// Echo-free programmatic setter.
    pub fn set_ratio(&mut self, cx: &mut Cx, ratio: f64) {
        self.state.set_ratio(ratio);
        self.ratio = self.state.committed_ratio();
        self.redraw(cx);
    }

    pub fn set_constraints(&mut self, cx: &mut Cx, min_first_px: f64, min_second_px: f64) {
        self.min_first_px = min_first_px;
        self.min_second_px = min_second_px;
        self.state.set_constraints(min_first_px, min_second_px);
        self.redraw(cx);
    }

    pub fn committed_ratio(&self) -> f64 {
        self.state.committed_ratio()
    }

    pub fn active_ratio(&self) -> f64 {
        self.state.active_ratio()
    }

    pub fn is_dragging(&self) -> bool {
        self.state.is_dragging()
    }

    pub fn last_layout(&self) -> Option<SplitLayout> {
        self.last_layout
    }

    fn effective_total_lpx(&self, cx: &Cx) -> f64 {
        if self.last_total_lpx > 1.0 {
            return self.last_total_lpx;
        }
        let r = self.container_area.rect(cx);
        let v = if self.vertical { r.size.y } else { r.size.x };
        if v > 1.0 {
            v
        } else {
            600.0
        }
    }

    pub fn preview_changed(&self, actions: &Actions) -> Option<f64> {
        for act in actions.filter_widget_actions_cast::<KitSplitPaneAction>(self.uid) {
            if let KitSplitPaneAction::PreviewChanged(r) = act {
                return Some(r);
            }
        }
        None
    }

    pub fn committed(&self, actions: &Actions) -> Option<f64> {
        for act in actions.filter_widget_actions_cast::<KitSplitPaneAction>(self.uid) {
            match act {
                KitSplitPaneAction::Committed(r) | KitSplitPaneAction::Reset(r) => return Some(r),
                _ => {}
            }
        }
        None
    }

    pub fn cancelled(&self, actions: &Actions) -> bool {
        actions
            .filter_widget_actions_cast::<KitSplitPaneAction>(self.uid)
            .any(|a| matches!(a, KitSplitPaneAction::Cancelled))
    }
}

impl Widget for KitSplitPane {
    fn semantics(&self, cx: &Cx, node: &mut a11y_tree::Node) {
        node.role = a11y_tree::Role::Splitter;
        node.states.set(a11y_tree::States::HIDDEN, !self.visible);
        node.states.set(a11y_tree::States::DISABLED, !self.enabled);
        node.states
            .set(a11y_tree::States::FOCUSABLE, self.enabled && self.visible);
        node.states.set(
            a11y_tree::States::FOCUSED,
            self.enabled
                && !self.draw_handle.area().is_empty()
                && cx.has_key_focus(self.draw_handle.area()),
        );
        if self.enabled && self.visible {
            node.actions.insert(
                a11y_tree::Actions::FOCUS
                    | a11y_tree::Actions::INCREMENT
                    | a11y_tree::Actions::DECREMENT,
            );
        }
        let pct = (self.state.active_ratio() * 100.0).round();
        node.range = Some(a11y_tree::RangeValue {
            now: pct,
            min: 0.0,
            max: 100.0,
            step: 5.0,
        });
        let name = self.a11y_name.as_ref();
        makepad_platform::a11y::set_string(
            &mut node.name,
            if name.is_empty() {
                "Resize panes"
            } else {
                name
            },
        );
        makepad_platform::a11y::set_string(&mut node.value, &format!("{pct:.0}%"));
    }

    fn handle_action(
        &mut self,
        cx: &mut Cx,
        action: &a11y_tree::ActionRequest,
        _scope: &mut Scope,
    ) -> a11y_tree::ActionResult {
        if !self.visible {
            return a11y_tree::ActionResult::Unhandled;
        }
        if !self.enabled {
            return a11y_tree::ActionResult::Disabled;
        }
        let total = self.effective_total_lpx(cx);
        match action.action {
            a11y_tree::Actions::FOCUS => {
                navigation::set_keyboard_modality(cx, true);
                self.focus_visible = true;
                cx.set_key_focus(self.draw_handle.area());
                a11y_tree::ActionResult::Handled
            }
            a11y_tree::Actions::INCREMENT => {
                if let Some(next) = self.state.step_keyboard(1, total, self.controlled) {
                    self.ratio = self.state.committed_ratio();
                    cx.widget_action(self.uid, KitSplitPaneAction::Committed(next));
                    self.redraw(cx);
                }
                a11y_tree::ActionResult::Handled
            }
            a11y_tree::Actions::DECREMENT => {
                if let Some(next) = self.state.step_keyboard(-1, total, self.controlled) {
                    self.ratio = self.state.committed_ratio();
                    cx.widget_action(self.uid, KitSplitPaneAction::Committed(next));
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
        // Always dispatch events to both child panes first!
        self.first.handle_event(cx, event, scope);
        self.second.handle_event(cx, event, scope);

        if matches!(
            event,
            Event::WindowLostFocus(_) | Event::Pause | Event::Background | Event::FingerCancel(_)
        ) && self.state.cancel_drag()
        {
            cx.widget_action(self.uid, KitSplitPaneAction::Cancelled);
            self.redraw(cx);
            return;
        }

        let handle_area = self.draw_handle.area();
        if let Event::KeyFocus(kf) = event {
            if !handle_area.is_empty() && kf.focus == handle_area {
                let from_ptr = std::mem::take(&mut self.pointer_focus_pending);
                self.focus_visible = !from_ptr && navigation::is_keyboard_modality(cx);
                self.draw_handle.redraw(cx);
            } else if !handle_area.is_empty() && kf.prev == handle_area {
                self.pointer_focus_pending = false;
                self.focus_visible = false;
                if self.state.cancel_drag() {
                    cx.widget_action(self.uid, KitSplitPaneAction::Cancelled);
                }
                self.redraw(cx);
            }
        }
        if !self.enabled {
            return;
        }

        let total = self.effective_total_lpx(cx);
        let has_focus = !handle_area.is_empty() && cx.has_key_focus(handle_area);

        if has_focus || self.state.is_dragging() {
            if let Event::KeyDown(ke) = event {
                if ke.key_code == KeyCode::Escape && self.state.cancel_drag() {
                    cx.widget_action(self.uid, KitSplitPaneAction::Cancelled);
                    self.redraw(cx);
                    return;
                }
                if has_focus {
                    let step = match (self.vertical, ke.key_code) {
                        (false, KeyCode::ArrowRight) | (true, KeyCode::ArrowDown) => Some(1isize),
                        (false, KeyCode::ArrowLeft) | (true, KeyCode::ArrowUp) => Some(-1isize),
                        (_, KeyCode::Home) => Some(-20isize),
                        (_, KeyCode::End) => Some(20isize),
                        _ => None,
                    };
                    if let Some(delta) = step {
                        navigation::set_keyboard_modality(cx, true);
                        self.focus_visible = true;
                        if let Some(next) = self.state.step_keyboard(delta, total, self.controlled)
                        {
                            self.ratio = self.state.committed_ratio();
                            cx.widget_action(self.uid, KitSplitPaneAction::Committed(next));
                            self.redraw(cx);
                        }
                        return;
                    }
                    if !ke.is_repeat
                        && matches!(ke.key_code, KeyCode::ReturnKey | KeyCode::NumpadEnter)
                    {
                        if let Some(rst) = self.state.reset_to_default(self.controlled) {
                            self.ratio = self.state.committed_ratio();
                            cx.widget_action(self.uid, KitSplitPaneAction::Reset(rst));
                            self.redraw(cx);
                        }
                        return;
                    }
                }
            }
        }

        let cursor = if self.vertical {
            MouseCursor::RowResize
        } else {
            MouseCursor::ColResize
        };
        match event.hits(cx, handle_area) {
            Hit::FingerHoverIn(_) => {
                self.hovered = true;
                cx.set_cursor(cursor);
                self.draw_handle.redraw(cx);
            }
            Hit::FingerHoverOut(_) => {
                self.hovered = false;
                self.draw_handle.redraw(cx);
            }
            Hit::FingerDown(fe) if fe.is_primary_hit() => {
                cx.claim_finger_drag(fe.digit_id);
                cx.set_cursor(cursor);
                self.pointer_focus_pending = true;
                self.focus_visible = false;
                navigation::set_keyboard_modality(cx, false);
                cx.set_key_focus_from_user(handle_area);
                if fe.tap_count >= 2 {
                    if let Some(rst) = self.state.reset_to_default(self.controlled) {
                        self.ratio = self.state.committed_ratio();
                        cx.widget_action(self.uid, KitSplitPaneAction::Reset(rst));
                        self.redraw(cx);
                    }
                    return;
                }
                let coord = if self.vertical { fe.abs.y } else { fe.abs.x };
                let _ = self.state.begin_drag(coord, total);
                self.draw_handle.redraw(cx);
            }
            Hit::FingerMove(fe) if self.state.is_dragging() => {
                cx.set_cursor(cursor);
                let coord = if self.vertical { fe.abs.y } else { fe.abs.x };
                if let Some(prev) = self.state.update_drag(coord) {
                    cx.widget_action(self.uid, KitSplitPaneAction::PreviewChanged(prev));
                    self.redraw(cx);
                }
            }
            Hit::FingerUp(fe) if self.state.is_dragging() => {
                if fe.cancelled {
                    if self.state.cancel_drag() {
                        cx.widget_action(self.uid, KitSplitPaneAction::Cancelled);
                        self.redraw(cx);
                    }
                } else if let Some(comm) = self.state.commit_drag(self.controlled) {
                    self.ratio = self.state.committed_ratio();
                    cx.widget_action(self.uid, KitSplitPaneAction::Committed(comm));
                    self.redraw(cx);
                } else {
                    self.draw_handle.redraw(cx);
                }
            }
            _ => {}
        }
    }

    fn draw_walk(&mut self, cx: &mut Cx2d, scope: &mut Scope, walk: Walk) -> DrawStep {
        if !self.visible {
            return DrawStep::done();
        }
        let flow = if self.vertical {
            Flow::Down
        } else {
            Flow::right()
        };
        cx.begin_turtle(
            walk,
            Layout {
                flow,
                spacing: 0.0,
                clip_x: false,
                clip_y: false,
                ..Default::default()
            },
        );

        let inner_w = {
            let w = cx.turtle().inner_width();
            if w.is_finite() && w > 0.0 {
                w
            } else if let Size::Fixed(fw) = walk.width {
                fw.max(0.0)
            } else {
                600.0
            }
        };
        let inner_h = {
            let h = cx.turtle().inner_height();
            if h.is_finite() && h > 0.0 {
                h
            } else if let Size::Fixed(fh) = walk.height {
                fh.max(0.0)
            } else {
                320.0
            }
        };

        let total = if self.vertical { inner_h } else { inner_w };
        self.last_total_lpx = total;
        let layout = self.state.compute_layout(total);
        self.last_layout = Some(layout);

        let (first_walk, handle_walk, second_walk) = if self.vertical {
            (
                Walk {
                    width: Size::fill(),
                    height: Size::Fixed(layout.first_px),
                    ..Default::default()
                },
                Walk {
                    width: Size::fill(),
                    height: Size::Fixed(layout.handle_px),
                    ..Default::default()
                },
                Walk {
                    width: Size::fill(),
                    height: Size::Fixed(layout.second_px),
                    ..Default::default()
                },
            )
        } else {
            (
                Walk {
                    width: Size::Fixed(layout.first_px),
                    height: Size::fill(),
                    ..Default::default()
                },
                Walk {
                    width: Size::Fixed(layout.handle_px),
                    height: Size::fill(),
                    ..Default::default()
                },
                Walk {
                    width: Size::Fixed(layout.second_px),
                    height: Size::fill(),
                    ..Default::default()
                },
            )
        };

        let _ = self.first.draw_walk(cx, scope, first_walk);

        let area_before = self.draw_handle.area();
        let has_focus = self.enabled
            && !area_before.is_empty()
            && cx.has_key_focus(area_before)
            && self.focus_visible;
        self.draw_handle.vertical = if self.vertical { 1.0 } else { 0.0 };
        self.draw_handle.with_handle = if self.with_handle { 1.0 } else { 0.0 };
        self.draw_handle.hover = if self.hovered && self.enabled {
            1.0
        } else {
            0.0
        };
        self.draw_handle.focus = if has_focus { 1.0 } else { 0.0 };
        self.draw_handle.dragging = if self.state.is_dragging() { 1.0 } else { 0.0 };
        self.draw_handle.disabled = if self.enabled { 0.0 } else { 1.0 };
        self.draw_handle.draw_walk(cx, handle_walk);
        if self.enabled {
            let _ = MD.handle_hit_px;
            cx.add_nav_stop(self.draw_handle.area(), NavRole::Slider, Inset::default());
        }

        let _ = self.second.draw_walk(cx, scope, second_walk);
        cx.end_turtle_with_area(&mut self.container_area);
        DrawStep::done()
    }
}

impl KitSplitPaneRef {
    pub fn set_enabled(&self, cx: &mut Cx, enabled: bool) {
        if let Some(mut sp) = self.borrow_mut() {
            sp.set_enabled(cx, enabled);
        }
    }

    pub fn set_ratio(&self, cx: &mut Cx, ratio: f64) {
        if let Some(mut sp) = self.borrow_mut() {
            sp.set_ratio(cx, ratio);
        }
    }

    pub fn set_constraints(&self, cx: &mut Cx, min_first_px: f64, min_second_px: f64) {
        if let Some(mut sp) = self.borrow_mut() {
            sp.set_constraints(cx, min_first_px, min_second_px);
        }
    }

    pub fn committed_ratio(&self) -> f64 {
        self.borrow().map_or(0.5, |sp| sp.committed_ratio())
    }

    pub fn active_ratio(&self) -> f64 {
        self.borrow().map_or(0.5, |sp| sp.active_ratio())
    }

    pub fn last_layout(&self) -> Option<SplitLayout> {
        self.borrow().and_then(|sp| sp.last_layout())
    }

    pub fn preview_changed(&self, actions: &Actions) -> Option<f64> {
        self.borrow().and_then(|sp| sp.preview_changed(actions))
    }

    pub fn committed(&self, actions: &Actions) -> Option<f64> {
        self.borrow().and_then(|sp| sp.committed(actions))
    }

    pub fn cancelled(&self, actions: &Actions) -> bool {
        self.borrow().is_some_and(|sp| sp.cancelled(actions))
    }
}
