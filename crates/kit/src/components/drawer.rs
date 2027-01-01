//! Adaptive modal / docked drawer (`K-049 KitDrawer`) aligned with shadcn/ui Base Drawer / Sheet.
//!
//! Supports `Right` (`KitDrawer`), `Left` (`KitDrawerLeft`), and `Bottom` (`KitDrawerBottom`)
//! edges, safe-area insets, swipe-to-close (`cx.claim_finger_drag`) with inner-scroll edge
//! protection (never swipe-closing while inner scrollable `body` is away from its dismiss edge),
//! explicit close button, layered `Escape`/Back unwinding, `CapturedOpener` focus return, and
//! seamless live `Modal <-> Docked` transitions across `dock_breakpoint_px` preserving the exact
//! live widget instance (text draft, selection range, undo history, focus, and scroll offset)
//! while guaranteeing strictly **1** scrim `sweep_lock` in `Modal` mode and **0** in `Docked` mode.

use crate::{
    components::host::{
        first_registered_nav_stop_in, has_composing_or_dragging_in, lift_sweep_lock_for_area,
        pass_id_for_area, restore_sweep_lock_for_area, CapturedOpener, KitHost,
    },
    makepad_widgets::{overlay_place::claim_escape, *},
};
pub use makepad_kit_model::{
    DrawerCloseReason, DrawerMetrics, DrawerModeTransition, DrawerPresentationMode, DrawerSide,
    DrawerState, DrawerSwipeEnd, DrawerSwipeUpdate, SafeAreaInsets,
};

const DRW: DrawerMetrics = DrawerMetrics::DEFAULT;

#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub enum KitDrawerAction {
    #[default]
    None,
    Opened(DrawerPresentationMode),
    Confirmed,
    Cancelled,
    Dismissed(DrawerCloseReason),
    ModeChanged(DrawerPresentationMode),
}

script_mod! {
    use mod.prelude.widgets_internal.*
    use mod.widgets.*
    let p = mod.kit.palette

    mod.kit.DrawKitDrawerSheetBase = #(DrawKitDrawerSheet::script_component(vm))
    set_type_default() do #(DrawKitDrawerSheet::script_shader(vm)){
        ..mod.draw.DrawQuad
    }

    mod.kit.KitDrawerSide = {
        Left: 0
        Right: 1
        Bottom: 2
    }

    mod.kit.KitDrawerBase = #(KitDrawer::register_widget(vm))
    mod.kit.KitDrawer = set_type_default() do mod.kit.KitDrawerBase{
        width: 0
        height: 0
        flow: Overlay
        clip_x: false
        clip_y: false
        open: false
        dismissable: true
        adaptive_dock: true
        side_code: 1
        dock_breakpoint_px: #(DRW.dock_breakpoint_px)
        drawer_width: #(DRW.default_side_width_px)
        drawer_height: #(DRW.default_bottom_height_px)
        docked_min_height: 240.0
        viewport_width_override: 0.0
        safe_top: 0.0
        safe_right: 0.0
        safe_bottom: 0.0
        safe_left: 0.0
        title: ""
        description: ""
        confirm_text: ""
        cancel_text: ""

        draw_scrim +: {
            scrim_color: uniform(p.scrim)
            pixel: fn() {
                return Pal.premul(self.scrim_color)
            }
        }

        sheet := RoundedView{
            width: #(DRW.default_side_width_px)
            height: Fill
            flow: Down
            padding: #(DRW.padding_px)
            spacing: 12.0
            clip_x: false
            clip_y: false

            draw_bg +: {
                color_dither: 0.0
                color: p.popover
                border_color: p.popover_stroke
                border_size: 1.0
                border_radius: #(DRW.radius_px)
            }

            handle_bar := View{
                width: Fill
                height: 14.0
                align: Align{ x: 0.5 y: 0.5 }
                visible: false
                clip_x: false
                clip_y: false

                pill := RoundedView{
                    width: 40.0
                    height: 4.0
                    draw_bg +: {
                        color_dither: 0.0
                        color: p.separator
                        border_radius: 2.0
                    }
                }
            }

            header := View{
                width: Fill
                height: Fit
                flow: Right
                align: Align{ x: 0.0 y: 0.0 }
                spacing: 10.0
                clip_x: false
                clip_y: false

                heading_col := View{
                    width: Fill
                    height: Fit
                    flow: Down
                    spacing: 4.0
                    clip_x: false
                    clip_y: false
                    title_label := mod.kit.KitLabelTitle{
                        width: Fill
                        height: Fit
                    }
                    description_label := mod.kit.KitLabelMuted{
                        width: Fill
                        height: Fit
                        visible: false
                        draw_text +: {
                            text_style +: {
                                line_spacing: 1.35
                            }
                        }
                    }
                }

                close_btn := mod.kit.KitIconButtonGhost{
                    width: 28.0
                    height: 28.0
                    margin: Inset{ top: -4.0 right: -4.0 left: 0.0 bottom: 0.0 }
                    draw_bg +: {
                        border_radius: 8.0
                    }
                    a11y_name: "Close drawer"
                    draw_icon.svg: mod.kit.icons.close
                }
            }

            body := View{
                width: Fill
                height: Fit
                margin: Inset{ top: -4.0 bottom: -4.0 left: 0.0 right: 0.0 }
                padding: Inset{ top: 4.0 bottom: 4.0 left: 0.0 right: 8.0 }
                flow: Down
                spacing: 10.0
                clip_x: false
                clip_y: true
                scroll_bars: ScrollBars{ show_scroll_x: false show_scroll_y: true }
            }

            footer := View{
                width: Fill
                height: Fit
                padding: Inset{ top: 10.0 bottom: 0.0 left: 0.0 right: 0.0 }
                flow: Right
                align: Align{ x: 1.0 y: 0.5 }
                spacing: 8.0
                visible: false
                clip_x: false
                clip_y: false

                cancel_btn := mod.kit.KitButtonOutline{
                    text: "Cancel"
                }
                confirm_btn := mod.kit.KitButton{
                    text: "Apply"
                }
            }
        }
    }

    mod.kit.KitDrawerLeft = mod.kit.KitDrawer{
        side_code: 0
    }

    mod.kit.KitDrawerBottom = mod.kit.KitDrawer{
        side_code: 2
    }
}

#[derive(Script, ScriptHook)]
#[repr(C)]
pub struct DrawKitDrawerSheet {
    #[deref]
    draw_super: DrawQuad,
}

#[derive(Clone, Copy)]
struct ActiveSwipePress {
    start_abs: Vec2d,
}

#[derive(Script, WidgetRef, WidgetSet, WidgetRegister)]
pub struct KitDrawer {
    #[source]
    source: ScriptObjectRef,
    #[deref]
    view: View,

    #[live]
    draw_scrim: DrawQuad,

    #[live(false)]
    pub open: bool,
    #[live(true)]
    pub dismissable: bool,
    #[live(true)]
    pub adaptive_dock: bool,
    #[live(1)]
    pub side_code: u32,
    #[live(900.0)]
    pub dock_breakpoint_px: f64,
    #[live(360.0)]
    pub drawer_width: f64,
    #[live(320.0)]
    pub drawer_height: f64,
    #[live(240.0)]
    pub docked_min_height: f64,
    #[live(0.0)]
    pub viewport_width_override: f64,
    #[live(0.0)]
    pub safe_top: f64,
    #[live(0.0)]
    pub safe_right: f64,
    #[live(0.0)]
    pub safe_bottom: f64,
    #[live(0.0)]
    pub safe_left: f64,
    #[live]
    pub title: String,
    #[live]
    pub description: String,
    #[live]
    pub confirm_text: String,
    #[live]
    pub cancel_text: String,

    #[rust]
    state: DrawerState,
    #[rust]
    draw_list: Option<DrawList2d>,
    #[rust]
    sheet_area: Area,
    #[rust]
    seeded: bool,
    #[rust]
    runtime_dismissable: bool,
    #[rust]
    runtime_adaptive_dock: bool,
    #[rust]
    runtime_side_code: u32,
    #[rust]
    runtime_dock_breakpoint_px: f64,
    #[rust]
    runtime_drawer_width: f64,
    #[rust]
    runtime_drawer_height: f64,
    #[rust]
    runtime_viewport_override: f64,
    #[rust]
    runtime_safe: SafeAreaInsets,
    #[rust]
    locked: bool,
    #[rust]
    registered_modal: bool,
    #[rust]
    overlay_dirty: bool,
    #[rust]
    wants_initial_focus: bool,
    #[rust]
    pending_scroll_restore: bool,
    #[rust]
    opener: CapturedOpener,
    #[rust]
    cancel_scope: Option<CancelScope>,
    #[rust]
    press_started_on_sheet: bool,
    #[rust]
    swipe_press: Option<ActiveSwipePress>,
    #[rust]
    last_pass_id: Option<DrawPassId>,
    #[rust]
    alive_token: Option<std::rc::Rc<std::cell::Cell<bool>>>,
}

impl ScriptHook for KitDrawer {
    fn on_after_new(&mut self, vm: &mut ScriptVm) {
        self.draw_list = Some(DrawList2d::script_new(vm));
        self.alive_token = Some(std::rc::Rc::new(std::cell::Cell::new(false)));
    }

    fn on_after_apply(
        &mut self,
        vm: &mut ScriptVm,
        apply: &Apply,
        _scope: &mut Scope,
        _value: ScriptValue,
    ) {
        if apply.is_animate() {
            return;
        }
        let cx = vm.cx_mut();
        if !self.seeded && !apply.is_reload() {
            self.seeded = true;
            self.runtime_dismissable = self.dismissable;
            self.runtime_adaptive_dock = self.adaptive_dock;
            self.runtime_side_code = self.side_code;
            self.runtime_dock_breakpoint_px = self.dock_breakpoint_px;
            self.runtime_drawer_width = self.drawer_width;
            self.runtime_drawer_height = self.drawer_height;
            self.runtime_viewport_override = self.viewport_width_override;
            self.runtime_safe = SafeAreaInsets::new(
                self.safe_top,
                self.safe_right,
                self.safe_bottom,
                self.safe_left,
            )
            .sanitized();

            self.state.set_side(Self::decode_side(self.side_code));
            self.state.set_dismissable(self.dismissable);
            self.state
                .configure_adaptive(self.adaptive_dock, self.dock_breakpoint_px);
            if self.viewport_width_override > 0.0 {
                self.state
                    .update_viewport_width(self.viewport_width_override);
            }
            if self.open {
                self.open_internal(cx, false);
            } else {
                self.view.widget(cx, ids!(sheet)).set_visible(cx, false);
                self.sheet_area = Area::Empty;
            }
        } else if apply.is_reload() {
            self.open = self.state.is_open();
            self.dismissable = self.runtime_dismissable;
            self.adaptive_dock = self.runtime_adaptive_dock;
            self.side_code = self.runtime_side_code;
            self.dock_breakpoint_px = self.runtime_dock_breakpoint_px;
            self.drawer_width = self.runtime_drawer_width;
            self.drawer_height = self.runtime_drawer_height;
            self.viewport_width_override = self.runtime_viewport_override;
            self.safe_top = self.runtime_safe.top;
            self.safe_right = self.runtime_safe.right;
            self.safe_bottom = self.runtime_safe.bottom;
            self.safe_left = self.runtime_safe.left;
            self.view
                .widget(cx, ids!(sheet))
                .set_visible(cx, self.state.is_open());
        } else {
            self.open = self.state.is_open();
            self.runtime_dismissable = self.dismissable;
            self.runtime_adaptive_dock = self.adaptive_dock;
            self.runtime_side_code = self.side_code;
            self.runtime_dock_breakpoint_px = self.dock_breakpoint_px;
            self.runtime_drawer_width = self.drawer_width;
            self.runtime_drawer_height = self.drawer_height;
            self.runtime_viewport_override = self.viewport_width_override;
            self.runtime_safe = SafeAreaInsets::new(
                self.safe_top,
                self.safe_right,
                self.safe_bottom,
                self.safe_left,
            )
            .sanitized();
            self.state.set_side(Self::decode_side(self.side_code));
            self.state.set_dismissable(self.dismissable);
            self.state
                .configure_adaptive(self.adaptive_dock, self.dock_breakpoint_px);
        }
        if let Some(dl) = &self.draw_list {
            dl.redraw(cx);
        }
    }
}

impl Drop for KitDrawer {
    fn drop(&mut self) {
        if let Some(tok) = &self.alive_token {
            tok.set(false);
        }
        self.locked = false;
        self.registered_modal = false;
        self.cancel_scope = None;
    }
}

impl WidgetNode for KitDrawer {
    fn widget_uid(&self) -> WidgetUid {
        self.view.widget_uid()
    }

    fn walk(&mut self, _cx: &mut Cx) -> Walk {
        if self.state.is_open() && self.state.mode() == DrawerPresentationMode::Docked {
            match self.state.side() {
                DrawerSide::Left | DrawerSide::Right => Walk {
                    width: Size::Fixed(self.drawer_width.max(DRW.min_panel_size_px)),
                    height: Size::Fit {
                        min: Some(FitBound::Abs(self.docked_min_height.max(120.0))),
                        max: None,
                    },
                    ..Walk::default()
                },
                DrawerSide::Bottom => Walk {
                    width: Size::fill(),
                    height: Size::Fit {
                        min: Some(FitBound::Abs(self.drawer_height.max(140.0))),
                        max: None,
                    },
                    ..Walk::default()
                },
            }
        } else {
            Walk::empty()
        }
    }

    fn area(&self) -> Area {
        if self.state.is_open() {
            self.sheet_area
        } else {
            Area::Empty
        }
    }

    fn visible(&self) -> bool {
        self.view.visible()
    }

    fn set_visible(&mut self, cx: &mut Cx, visible: bool) {
        if !visible && self.state.is_open() {
            self.close(cx);
        }
        self.view.set_visible(cx, visible);
    }

    fn redraw(&mut self, cx: &mut Cx) {
        if let Some(dl) = &self.draw_list {
            dl.redraw(cx);
        }
        self.view.redraw(cx);
    }

    fn set_scroll_pos(&mut self, cx: &mut Cx, v: Vec2d) {
        self.state.record_scroll_y(v.y);
        self.sheet_direct_child(cx, live_id!(body))
            .set_scroll_pos(cx, v);
    }

    fn children(&self, visit: &mut dyn FnMut(LiveId, WidgetRef)) {
        self.view.children(visit);
    }

    fn search_scope(&self) -> bool {
        self.view.search_scope()
    }

    fn find_widgets_from_point(&self, cx: &Cx, point: DVec2, found: &mut dyn FnMut(&WidgetRef)) {
        self.view.find_widgets_from_point(cx, point, found);
    }

    fn selection_text_len(&self) -> usize {
        let active = self.state.is_open()
            && (self.state.mode() == DrawerPresentationMode::Docked
                || !crate::selection::in_selectable_host()
                || crate::selection::in_overlay_selection_query());
        if active {
            self.view.selection_text_len()
        } else {
            0
        }
    }

    fn selection_point_to_char_index(&self, cx: &Cx, abs: DVec2) -> Option<usize> {
        let active = self.state.is_open()
            && (self.state.mode() == DrawerPresentationMode::Docked
                || !crate::selection::in_selectable_host()
                || crate::selection::in_overlay_selection_query());
        if active {
            self.view.selection_point_to_char_index(cx, abs)
        } else {
            None
        }
    }

    fn selection_set(&mut self, anchor: usize, cursor: usize) {
        if self.state.is_open() {
            self.view.selection_set(anchor, cursor);
        }
    }

    fn selection_clear(&mut self) {
        self.view.selection_clear();
    }

    fn selection_select_all(&mut self) {
        if self.state.is_open() {
            self.view.selection_select_all();
        }
    }

    fn selection_get_text_for_range(&self, start: usize, end: usize) -> String {
        if self.state.is_open() {
            self.view.selection_get_text_for_range(start, end)
        } else {
            String::new()
        }
    }

    fn selection_get_full_text(&self) -> String {
        let active = self.state.is_open()
            && (self.state.mode() == DrawerPresentationMode::Docked
                || !crate::selection::in_selectable_host()
                || crate::selection::in_overlay_selection_query());
        if active {
            self.view.selection_get_full_text()
        } else {
            String::new()
        }
    }
}

impl KitDrawer {
    pub fn active_selection_region(
        &self,
        cx: &mut Cx,
    ) -> Option<crate::selection::SelectableRegionSpec> {
        if !self.state.is_open() || self.state.mode() != DrawerPresentationMode::Modal {
            return None;
        }
        let sheet = self.view.widget(cx, ids!(sheet));
        let body = self.sheet_direct_child(cx, live_id!(body));
        Some(crate::selection::SelectableRegionSpec::overlay(
            sheet,
            (!body.is_empty()).then_some(body),
            Some(self.draw_scrim.area()),
            None,
            true,
        ))
    }
    fn decode_side(code: u32) -> DrawerSide {
        match code {
            0 => DrawerSide::Left,
            2 => DrawerSide::Bottom,
            _ => DrawerSide::Right,
        }
    }

    fn encode_side(side: DrawerSide) -> u32 {
        match side {
            DrawerSide::Left => 0,
            DrawerSide::Right => 1,
            DrawerSide::Bottom => 2,
        }
    }

    pub fn state(&self) -> &DrawerState {
        &self.state
    }

    pub fn is_open(&self) -> bool {
        self.state.is_open()
    }

    pub fn mode(&self) -> DrawerPresentationMode {
        self.state.mode()
    }

    pub fn side(&self) -> DrawerSide {
        self.state.side()
    }

    /// True iff this drawer currently holds an active `cx.sweep_lock` on `self.draw_scrim.area()`.
    pub fn holds_scrim_lock(&self) -> bool {
        self.locked
    }

    pub fn set_side(&mut self, cx: &mut Cx, side: DrawerSide) {
        let code = Self::encode_side(side);
        self.side_code = code;
        self.runtime_side_code = code;
        self.swipe_press = None;
        self.state.set_side(side);
        self.redraw(cx);
    }

    pub fn set_safe_area_insets(&mut self, cx: &mut Cx, insets: SafeAreaInsets) {
        let s = insets.sanitized();
        self.runtime_safe = s;
        self.safe_top = s.top;
        self.safe_right = s.right;
        self.safe_bottom = s.bottom;
        self.safe_left = s.left;
        self.redraw(cx);
    }

    pub fn set_adaptive_dock(&mut self, cx: &mut Cx, adaptive_dock: bool, breakpoint_px: f64) {
        self.adaptive_dock = adaptive_dock;
        self.runtime_adaptive_dock = adaptive_dock;
        if breakpoint_px.is_finite() && breakpoint_px >= 240.0 {
            self.dock_breakpoint_px = breakpoint_px;
            self.runtime_dock_breakpoint_px = breakpoint_px;
        }
        let trans = self
            .state
            .configure_adaptive(self.adaptive_dock, self.dock_breakpoint_px);
        self.apply_mode_transition(cx, trans, true);
        self.redraw(cx);
    }

    /// Programmatically overrides the measured viewport width (`0.0` restores automatic `pass_size.x`).
    /// Used by responsive previews and multi-breakpoint tests to drive `Modal <-> Docked` transitions
    /// without resetting live drafts, selections, or scroll positions!
    pub fn set_viewport_width_override(&mut self, cx: &mut Cx, width_px: f64) {
        let clean = if width_px.is_finite() && width_px > 0.0 {
            width_px
        } else {
            0.0
        };
        self.viewport_width_override = clean;
        self.runtime_viewport_override = clean;
        if clean > 0.0 {
            let body_sy = self.body_scroll_pos(cx).y;
            self.state.record_scroll_y(body_sy);
            let trans = self.state.update_viewport_width(clean);
            self.apply_mode_transition(cx, trans, true);
        }
        self.redraw(cx);
        cx.redraw_all();
    }

    pub fn body_scroll_pos(&self, cx: &mut Cx) -> Vec2d {
        if self.pending_scroll_restore {
            return dvec2(0.0, self.state.saved_scroll_y());
        }
        let body = self.sheet_direct_child(cx, live_id!(body));
        body.borrow::<View>()
            .and_then(|v| v.scroll_extent().map(|ext| ext.pos))
            .unwrap_or_else(|| dvec2(0.0, self.state.saved_scroll_y()))
    }

    pub fn set_body_scroll_y(&mut self, cx: &mut Cx, scroll_y: f64) {
        let sy = if scroll_y.is_finite() {
            scroll_y.max(0.0)
        } else {
            0.0
        };
        self.state.record_scroll_y(sy);
        self.pending_scroll_restore = true;
        self.sheet_direct_child(cx, live_id!(body))
            .set_scroll_pos(cx, dvec2(0.0, sy));
        self.redraw(cx);
    }

    fn apply_mode_transition(
        &mut self,
        cx: &mut Cx,
        trans: DrawerModeTransition,
        emit_mode_action: bool,
    ) {
        if trans.cancelled_active_swipe {
            self.swipe_press = None;
        }
        if trans.must_release_scrim_lock || !trans.should_hold_scrim_lock {
            self.release_modal_resources(cx);
        }
        if trans.mode_changed && self.state.is_open() {
            self.sheet_area = Area::Empty;
            self.pending_scroll_restore = true;
            if trans.next_mode == DrawerPresentationMode::Modal {
                self.ensure_modal_registered(cx);
            }
            if emit_mode_action {
                cx.widget_action(
                    self.widget_uid(),
                    KitDrawerAction::ModeChanged(trans.next_mode),
                );
            }
        }
    }

    fn ensure_modal_registered(&mut self, cx: &mut Cx) {
        if self.registered_modal {
            return;
        }
        let alive = self
            .alive_token
            .get_or_insert_with(|| std::rc::Rc::new(std::cell::Cell::new(true)))
            .clone();
        alive.set(true);
        KitHost::register_open_dialog(
            cx,
            self.last_pass_id,
            self.widget_uid(),
            std::rc::Rc::downgrade(&alive),
        );
        self.registered_modal = true;
        self.overlay_dirty = true;
    }

    fn release_modal_resources(&mut self, cx: &mut Cx) {
        if let Some(tok) = &self.alive_token {
            tok.set(false);
        }
        if self.registered_modal {
            KitHost::unregister_open_dialog(cx, self.last_pass_id, self.widget_uid());
            self.registered_modal = false;
        }
        if !self.sheet_area.is_empty() {
            cx.unblock_scrolling_within_area(self.sheet_area);
        }
        if let Some(dl) = &self.draw_list {
            CxDraw::set_nav_trap(cx, dl.id(), false);
            dl.redraw(cx);
        }
        if std::mem::take(&mut self.locked) {
            cx.sweep_unlock(self.draw_scrim.area());
        }
    }

    pub fn open(&mut self, cx: &mut Cx) {
        self.open_internal(cx, true);
    }

    fn open_internal(&mut self, cx: &mut Cx, emit_action: bool) {
        let pre = (!self.state.is_open()).then(|| CapturedOpener::capture(cx));
        self.open_with_captured(cx, emit_action, pre);
    }

    pub(crate) fn open_with_captured(
        &mut self,
        cx: &mut Cx,
        emit_action: bool,
        captured: Option<CapturedOpener>,
    ) {
        if self.state.is_open() {
            return;
        }
        if KitHost::has_open_menu_in_pass(cx, self.last_pass_id) {
            KitHost::close_any_menu_in_pass(cx, self.last_pass_id, false, false);
        }
        self.opener = captured.unwrap_or_else(|| CapturedOpener::capture(cx));

        let trans = self.state.open();
        self.open = true;
        self.swipe_press = None;
        self.press_started_on_sheet = false;
        self.view.widget(cx, ids!(sheet)).set_visible(cx, true);
        self.sheet_direct_child(cx, live_id!(body))
            .set_scroll_pos(cx, dvec2(0.0, 0.0));
        self.wants_initial_focus = true;
        self.cancel_scope = Some(cx.begin_cancel_scope());

        if trans.next_mode == DrawerPresentationMode::Modal {
            self.ensure_modal_registered(cx);
        } else {
            self.release_modal_resources(cx);
        }

        if emit_action {
            cx.widget_action(
                self.widget_uid(),
                KitDrawerAction::Opened(self.state.mode()),
            );
        }
        self.redraw(cx);
        cx.redraw_all();
    }

    pub fn close(&mut self, cx: &mut Cx) {
        self.close_with_action(
            cx,
            Some(KitDrawerAction::Dismissed(DrawerCloseReason::Programmatic)),
        );
    }

    fn close_with_action(&mut self, cx: &mut Cx, action: Option<KitDrawerAction>) {
        if !self.state.is_open() {
            return;
        }
        if KitHost::has_open_menu_in_pass(cx, self.last_pass_id) {
            KitHost::close_any_menu_in_pass(cx, self.last_pass_id, false, false);
        }
        let _ = self.state.close();
        self.open = false;
        self.wants_initial_focus = false;
        self.press_started_on_sheet = false;
        self.swipe_press = None;

        let sheet_w = self.view.widget(cx, ids!(sheet));
        sheet_w.set_visible(cx, false);
        if let Some(scope) = self.cancel_scope.take() {
            cx.end_cancel_scope(scope);
        }
        self.release_modal_resources(cx);
        self.sheet_area = Area::Empty;
        self.draw_scrim.redraw(cx);

        let mut opener = std::mem::take(&mut self.opener);
        opener.restore(cx);

        if let Some(act) = action {
            cx.widget_action(self.widget_uid(), act);
        }
        cx.redraw_all();
    }

    fn take_lock(&mut self, cx: &mut Cx) {
        let area = self.draw_scrim.area();
        if self.state.is_open()
            && self.state.mode() == DrawerPresentationMode::Modal
            && !self.locked
            && area.is_valid(cx)
        {
            cx.sweep_lock(area);
            self.locked = true;
        }
    }

    fn lift_lock(&mut self, cx: &mut Cx) -> Option<Vec<Area>> {
        lift_sweep_lock_for_area(cx, self.draw_scrim.area(), &mut self.locked)
    }

    fn restore_lock(&mut self, cx: &mut Cx, lifted: Option<Vec<Area>>) {
        let keep = self.state.is_open() && self.state.mode() == DrawerPresentationMode::Modal;
        restore_sweep_lock_for_area(cx, self.draw_scrim.area(), keep, lifted);
    }

    fn sheet_direct_child(&self, cx: &mut Cx, target: LiveId) -> WidgetRef {
        let sheet = self.view.widget(cx, ids!(sheet));
        let mut found = WidgetRef::empty();
        sheet.children(&mut |id, child| {
            if id == target && found.is_empty() {
                found = child;
            }
        });
        found
    }

    fn sync_chrome(&self, cx: &mut Cx) {
        let is_modal = self.state.mode() == DrawerPresentationMode::Modal;
        let is_bottom = self.state.side() == DrawerSide::Bottom;

        let handle_w = self.sheet_direct_child(cx, live_id!(handle_bar));
        handle_w.set_visible(cx, is_modal && is_bottom && self.dismissable);

        let header_w = self.sheet_direct_child(cx, live_id!(header));
        header_w
            .label(cx, ids!(title_label))
            .set_text(cx, &self.title);
        let desc = header_w.widget(cx, ids!(description_label));
        desc.set_visible(cx, !self.description.is_empty());
        if !self.description.is_empty() {
            header_w
                .label(cx, ids!(description_label))
                .set_text(cx, &self.description);
        }
        header_w
            .widget(cx, ids!(close_btn))
            .set_visible(cx, self.dismissable);

        let has_cancel = !self.cancel_text.is_empty();
        let has_confirm = !self.confirm_text.is_empty();
        let footer_w = self.sheet_direct_child(cx, live_id!(footer));
        footer_w.set_visible(cx, has_cancel || has_confirm);
        footer_w
            .widget(cx, ids!(cancel_btn))
            .set_visible(cx, has_cancel);
        if has_cancel {
            footer_w
                .button(cx, ids!(cancel_btn))
                .set_text(cx, &self.cancel_text);
        }
        footer_w
            .widget(cx, ids!(confirm_btn))
            .set_visible(cx, has_confirm);
        if has_confirm {
            footer_w
                .button(cx, ids!(confirm_btn))
                .set_text(cx, &self.confirm_text);
        }
    }

    fn first_registered_drawer_stop(&self, cx: &mut Cx, draw_list_id: DrawListId) -> Option<Area> {
        let body = self.sheet_direct_child(cx, live_id!(body));
        let footer = self.sheet_direct_child(cx, live_id!(footer));
        let header = self.sheet_direct_child(cx, live_id!(header));
        first_registered_nav_stop_in(cx, draw_list_id, &[&body, &footer, &header])
    }
}

impl Widget for KitDrawer {
    fn semantics(&self, _cx: &Cx, node: &mut a11y_tree::Node) {
        let is_modal = self.state.mode() == DrawerPresentationMode::Modal;
        node.role = if is_modal {
            a11y_tree::Role::Dialog
        } else {
            a11y_tree::Role::Group
        };
        makepad_platform::a11y::set_string(&mut node.name, &self.title);
        if !self.description.is_empty() {
            makepad_platform::a11y::set_string(&mut node.description, &self.description);
        }
        node.states
            .set(a11y_tree::States::MODAL, self.state.is_open() && is_modal);
        node.states
            .set(a11y_tree::States::HIDDEN, !self.state.is_open());
    }

    fn handle_event(&mut self, cx: &mut Cx, event: &Event, scope: &mut Scope) {
        if let Event::WindowGeomChange(geom) = event {
            if self.viewport_width_override <= 0.0 && geom.new_geom.inner_size.x > 0.0 {
                if self.state.is_open() {
                    let body_sy = self.body_scroll_pos(cx).y;
                    self.state.record_scroll_y(body_sy);
                }
                let trans = self.state.update_viewport_width(geom.new_geom.inner_size.x);
                self.apply_mode_transition(cx, trans, true);
            }
        }
        if !self.state.is_open() {
            return;
        }

        if matches!(event, Event::WindowLostFocus(_) | Event::FingerCancel(_))
            && self.state.cancel_swipe()
        {
            self.swipe_press = None;
            self.redraw(cx);
        }

        let sheet = self.view.widget(cx, ids!(sheet));
        let pass_id = self
            .last_pass_id
            .or_else(|| pass_id_for_area(cx, sheet.area()));

        // Layered Escape / Back:
        if let Event::KeyDown(key) = event {
            if key.key_code == KeyCode::Escape
                && !key.is_repeat
                && crate::navigation::window_receives_keys(cx, pass_id)
            {
                if self.state.swipe_active() {
                    let _ = self.state.cancel_swipe();
                    self.swipe_press = None;
                    let _ = claim_escape(cx);
                    self.redraw(cx);
                    return;
                }
                let menu_blocks = KitHost::menu_blocks_dialog_escape(cx, pass_id);
                let composing = has_composing_or_dragging_in(cx, &sheet);
                let topmost = KitHost::is_topmost_dialog(cx, pass_id, self.widget_uid());
                if self
                    .state
                    .should_consume_back_or_escape(composing, menu_blocks, topmost, false)
                {
                    if KitHost::claim_dialog_escape(cx, pass_id) {
                        let _ = claim_escape(cx);
                        if self.dismissable {
                            self.close_with_action(
                                cx,
                                Some(KitDrawerAction::Dismissed(DrawerCloseReason::EscapeOrBack)),
                            );
                        }
                    }
                    return;
                }
            }
        }

        let is_modal = self.state.mode() == DrawerPresentationMode::Modal;
        let sheet_rect =
            KitHost::resolved_area_rect(cx, sheet.area()).unwrap_or_else(|| sheet.area().rect(cx));
        if is_modal {
            match event {
                Event::MouseDown(me) if me.button.is_primary() => {
                    self.press_started_on_sheet = sheet_rect.contains(me.abs);
                }
                Event::TouchUpdate(tu) => {
                    for t in &tu.touches {
                        if matches!(
                            t.state,
                            makepad_widgets::makepad_platform::event::finger::TouchState::Start
                        ) {
                            self.press_started_on_sheet = sheet_rect.contains(t.abs);
                        }
                    }
                }
                _ => {}
            }
        }
        let lifted = if is_modal { self.lift_lock(cx) } else { None };

        let inner_actions = cx.capture_actions(|cx| {
            sheet.handle_event(cx, event, scope);
        });

        // Keep live body scroll mirrored in `self.state` so any sudden breakpoint resize preserves it!
        let cur_scroll = self.body_scroll_pos(cx);
        self.state.record_scroll_y(cur_scroll.y);

        let header_w = self.sheet_direct_child(cx, live_id!(header));
        let footer_w = self.sheet_direct_child(cx, live_id!(footer));
        let close_clicked =
            self.dismissable && header_w.button(cx, ids!(close_btn)).clicked(&inner_actions);
        let cancel_clicked = !self.cancel_text.is_empty()
            && footer_w
                .button(cx, ids!(cancel_btn))
                .clicked(&inner_actions);
        let confirm_clicked = !self.confirm_text.is_empty()
            && footer_w
                .button(cx, ids!(confirm_btn))
                .clicked(&inner_actions);

        cx.extend_actions(inner_actions);

        if close_clicked {
            self.restore_lock(cx, lifted);
            self.close_with_action(
                cx,
                Some(KitDrawerAction::Dismissed(DrawerCloseReason::CloseButton)),
            );
            return;
        }
        if cancel_clicked {
            self.restore_lock(cx, lifted);
            self.close_with_action(cx, Some(KitDrawerAction::Cancelled));
            return;
        }
        if confirm_clicked {
            self.restore_lock(cx, lifted);
            self.close_with_action(cx, Some(KitDrawerAction::Confirmed));
            return;
        }

        if is_modal {
            // Swipe-to-close on drag handle (or non-scrolled sheet surface) + scrim outside dismiss:
            let handle_area = self.sheet_direct_child(cx, live_id!(handle_bar)).area();
            if !handle_area.is_empty() {
                match event.hits(cx, handle_area) {
                    Hit::FingerDown(fe) if fe.is_primary_hit() => {
                        cx.claim_finger_drag(fe.digit_id);
                        let scroll = self.body_scroll_pos(cx);
                        if self.state.begin_swipe(true, scroll.x, scroll.y) {
                            self.swipe_press = Some(ActiveSwipePress { start_abs: fe.abs });
                        }
                    }
                    Hit::FingerMove(fe) => {
                        if let Some(press) = self.swipe_press {
                            let scroll = self.body_scroll_pos(cx);
                            let d = fe.abs - press.start_abs;
                            if matches!(
                                self.state.update_swipe(d.x, d.y, scroll.x, scroll.y),
                                DrawerSwipeUpdate::PreviewOffset(_)
                            ) {
                                self.redraw(cx);
                            }
                        }
                    }
                    Hit::FingerUp(fe) => {
                        if self.swipe_press.take().is_some() {
                            match self.state.end_swipe(fe.cancelled) {
                                DrawerSwipeEnd::Dismiss => {
                                    self.restore_lock(cx, lifted);
                                    self.close_with_action(
                                        cx,
                                        Some(KitDrawerAction::Dismissed(DrawerCloseReason::Swipe)),
                                    );
                                    return;
                                }
                                DrawerSwipeEnd::SnapBack | DrawerSwipeEnd::NoOp => {
                                    self.redraw(cx);
                                }
                            }
                        }
                    }
                    _ => {}
                }
            }

            let scrim_hit = event.hits(cx, self.draw_scrim.area());
            match scrim_hit {
                Hit::FingerDown(fe) if fe.is_primary_hit() => {
                    self.press_started_on_sheet =
                        self.press_started_on_sheet || sheet_rect.contains(fe.abs);
                    let selecting_text = crate::selection::in_selectable_host()
                        && crate::selection::widget_hits_selectable_text_directly(
                            cx, &sheet, fe.abs,
                        );
                    if self.press_started_on_sheet && self.swipe_press.is_none() && !selecting_text
                    {
                        let scroll = self.body_scroll_pos(cx);
                        if self.state.begin_swipe(false, scroll.x, scroll.y) {
                            cx.claim_finger_drag(fe.digit_id);
                            self.swipe_press = Some(ActiveSwipePress { start_abs: fe.abs });
                        }
                    }
                }
                Hit::FingerMove(fe) => {
                    if let Some(press) = self.swipe_press {
                        let scroll = self.body_scroll_pos(cx);
                        let d = fe.abs - press.start_abs;
                        if matches!(
                            self.state.update_swipe(d.x, d.y, scroll.x, scroll.y),
                            DrawerSwipeUpdate::PreviewOffset(_)
                        ) {
                            self.redraw(cx);
                        }
                    }
                }
                Hit::FingerUp(fe)
                    if fe.is_primary_hit()
                        && !KitHost::has_open_menu_in_pass(cx, self.last_pass_id) =>
                {
                    if self.swipe_press.take().is_some() {
                        if self.state.end_swipe(fe.cancelled) == DrawerSwipeEnd::Dismiss {
                            self.restore_lock(cx, lifted);
                            self.close_with_action(
                                cx,
                                Some(KitDrawerAction::Dismissed(DrawerCloseReason::Swipe)),
                            );
                            return;
                        }
                        self.redraw(cx);
                    }
                    let on_sheet = self.press_started_on_sheet || sheet_rect.contains(fe.abs);
                    self.press_started_on_sheet = false;
                    if !fe.cancelled && self.dismissable && !on_sheet {
                        self.restore_lock(cx, lifted);
                        self.close_with_action(
                            cx,
                            Some(KitDrawerAction::Dismissed(DrawerCloseReason::Scrim)),
                        );
                        return;
                    }
                }
                _ => {}
            }
        }

        self.restore_lock(cx, lifted);
    }

    fn draw_walk(&mut self, cx: &mut Cx2d, scope: &mut Scope, walk: Walk) -> DrawStep {
        let Some(mut draw_list) = self.draw_list.take() else {
            return DrawStep::done();
        };
        let draw_list_id = draw_list.id();

        let pass_id = cx.inside_pass().then(|| cx.current_pass_id());
        if self.last_pass_id != pass_id {
            if self.registered_modal {
                KitHost::migrate_open_dialog_pass(
                    cx.cx,
                    self.last_pass_id,
                    pass_id,
                    self.widget_uid(),
                );
            }
            self.last_pass_id = pass_id;
        }

        let pass_size = {
            let s = cx.current_pass_size();
            if s.x > 0.0 && s.y > 0.0 {
                s
            } else {
                let t = cx.turtle().rect().size;
                if t.x > 0.0 && t.y > 0.0 {
                    t
                } else {
                    dvec2(640.0, 480.0)
                }
            }
        };

        let eff_vw = if self.viewport_width_override > 0.0 {
            self.viewport_width_override
        } else {
            pass_size.x
        };
        let trans = self.state.update_viewport_width(eff_vw);
        self.apply_mode_transition(cx.cx, trans, true);

        let is_open = self.state.is_open();
        let is_modal = self.state.mode() == DrawerPresentationMode::Modal;

        // 1. Always clear or draw `draw_list` so transitioning `Modal -> Docked` (or closing)
        //    leaves ZERO ghost overlay pixels or stale nav traps in the popup overlay layer!
        let trap_here =
            is_open && is_modal && KitHost::is_topmost_dialog(cx.cx, pass_id, self.widget_uid());
        CxDraw::set_nav_trap(cx, draw_list_id, trap_here);

        if is_open && is_modal {
            self.ensure_modal_registered(cx.cx);
            self.sync_chrome(cx.cx);
            let safe = self.runtime_safe;
            let swipe = self.state.swipe_offset_px();
            let side = self.state.side();

            let modal_align = match side {
                DrawerSide::Left => Align { x: 0.0, y: 0.0 },
                DrawerSide::Right => Align { x: 1.0, y: 0.0 },
                DrawerSide::Bottom => Align { x: 0.5, y: 1.0 },
            };

            if cx.has_overlay() {
                draw_list.begin_popup_overlay(cx);
            } else {
                draw_list.begin_always(cx);
            }
            cx.begin_root_turtle(
                pass_size,
                Layout {
                    align: modal_align,
                    clip_x: true,
                    clip_y: true,
                    ..Layout::default()
                },
            );

            let (sheet_w, sheet_h, sheet_margin, max_body_h) = match side {
                DrawerSide::Right => {
                    let w = (pass_size.x - DRW.viewport_margin_px)
                        .max(DRW.min_panel_size_px)
                        .min(self.drawer_width + safe.right);
                    let h = pass_size.y.max(160.0);
                    (
                        Size::Fixed(w),
                        Size::Fixed(h),
                        Inset {
                            right: -swipe,
                            ..Inset::default()
                        },
                        (h - 216.0 - safe.top - safe.bottom).max(64.0),
                    )
                }
                DrawerSide::Left => {
                    let w = (pass_size.x - DRW.viewport_margin_px)
                        .max(DRW.min_panel_size_px)
                        .min(self.drawer_width + safe.left);
                    let h = pass_size.y.max(160.0);
                    (
                        Size::Fixed(w),
                        Size::Fixed(h),
                        Inset {
                            left: -swipe,
                            ..Inset::default()
                        },
                        (h - 216.0 - safe.top - safe.bottom).max(64.0),
                    )
                }
                DrawerSide::Bottom => {
                    let w = pass_size.x.max(200.0);
                    let h = (pass_size.y - DRW.viewport_margin_px)
                        .max(160.0)
                        .min(self.drawer_height + safe.bottom);
                    (
                        Size::Fixed(w),
                        Size::Fit {
                            min: Some(FitBound::Abs(h.min(200.0))),
                            max: Some(FitBound::Abs(h)),
                        },
                        Inset {
                            bottom: -swipe,
                            ..Inset::default()
                        },
                        (h - 136.0 - safe.bottom).max(56.0),
                    )
                }
            };

            let body = self.sheet_direct_child(cx.cx, live_id!(body));
            if let Some(mut bv) = body.borrow_mut::<View>() {
                bv.walk.height = Size::Fit {
                    min: None,
                    max: Some(FitBound::Abs(max_body_h)),
                };
            }

            let sheet = self.view.widget(cx.cx, ids!(sheet));
            if let Some(mut sv) = sheet.borrow_mut::<View>() {
                sv.walk.width = sheet_w;
                sv.walk.height = sheet_h;
                sv.walk.margin = sheet_margin;
                sv.layout.padding = Inset {
                    top: DRW.padding_px + safe.top,
                    right: DRW.padding_px + safe.right,
                    bottom: DRW.padding_px + safe.bottom,
                    left: DRW.padding_px + safe.left,
                };
            }

            self.draw_scrim.begin(
                cx,
                Walk::fill(),
                Layout {
                    align: modal_align,
                    clip_x: true,
                    clip_y: true,
                    ..Layout::default()
                },
            );
            sheet.draw_all(cx, scope);
            self.draw_scrim.end(cx);

            cx.end_pass_sized_turtle();
            draw_list.end(cx);
            self.draw_list = Some(draw_list);

            let s_area = self.view.widget(cx.cx, ids!(sheet)).area();
            self.sheet_area = s_area;
            if !s_area.is_empty() {
                cx.block_scrolling_except_within(s_area);
            }
            self.take_lock(cx.cx);
            if self.pending_scroll_restore {
                self.pending_scroll_restore = false;
                let sy = self.state.saved_scroll_y();
                self.sheet_direct_child(cx.cx, live_id!(body))
                    .set_scroll_pos(cx.cx, dvec2(0.0, sy));
            }
            if self.wants_initial_focus {
                self.wants_initial_focus = false;
                let target = self
                    .first_registered_drawer_stop(cx.cx, draw_list_id)
                    .unwrap_or(Area::Empty);
                cx.set_key_focus(target);
            }
            return DrawStep::done();
        }

        // Clear any previously populated overlay `DrawList2d` when closed or in `Docked` mode:
        if self.overlay_dirty {
            self.overlay_dirty = false;
            if cx.has_overlay() {
                draw_list.begin_popup_overlay(cx);
            } else {
                draw_list.begin_always(cx);
            }
            cx.begin_root_turtle(pass_size, Layout::default());
            cx.end_pass_sized_turtle();
            draw_list.end(cx);
        }
        self.draw_list = Some(draw_list);

        if is_open && !is_modal {
            // Inline `Docked` panel mode (`0` scrim locks, `100%` live content instance preserved!):
            self.sync_chrome(cx.cx);
            let body = self.sheet_direct_child(cx.cx, live_id!(body));
            if let Some(mut bv) = body.borrow_mut::<View>() {
                bv.walk.height = Size::Fit {
                    min: None,
                    max: Some(FitBound::Abs(280.0)),
                };
            }
            let sheet = self.view.widget(cx.cx, ids!(sheet));
            if let Some(mut sv) = sheet.borrow_mut::<View>() {
                sv.walk = walk;
                sv.layout.padding = Inset {
                    top: DRW.padding_px,
                    right: DRW.padding_px,
                    bottom: DRW.padding_px,
                    left: DRW.padding_px,
                };
            }
            let _ = sheet.draw_walk(cx, scope, walk);
            self.sheet_area = sheet.area();
            if self.pending_scroll_restore {
                self.pending_scroll_restore = false;
                let sy = self.state.saved_scroll_y();
                self.sheet_direct_child(cx.cx, live_id!(body))
                    .set_scroll_pos(cx.cx, dvec2(0.0, sy));
            }
            if self.wants_initial_focus {
                self.wants_initial_focus = false;
            }
        } else {
            self.sheet_area = Area::Empty;
        }

        DrawStep::done()
    }
}

impl KitDrawerRef {
    pub fn is_open(&self) -> bool {
        self.borrow().is_some_and(|d| d.is_open())
    }

    pub fn mode(&self) -> DrawerPresentationMode {
        self.borrow()
            .map_or(DrawerPresentationMode::Modal, |d| d.mode())
    }

    pub fn side(&self) -> DrawerSide {
        self.borrow().map_or(DrawerSide::Right, |d| d.side())
    }

    pub fn holds_scrim_lock(&self) -> bool {
        self.borrow().is_some_and(|d| d.holds_scrim_lock())
    }

    pub fn open(&self, cx: &mut Cx) {
        if self.is_open() {
            return;
        }
        let captured = CapturedOpener::capture(cx);
        if let Some(mut d) = self.borrow_mut() {
            d.open_with_captured(cx, true, Some(captured));
        }
    }

    pub fn close(&self, cx: &mut Cx) {
        if let Some(mut d) = self.borrow_mut() {
            d.close(cx);
        }
    }

    pub fn set_side(&self, cx: &mut Cx, side: DrawerSide) {
        if let Some(mut d) = self.borrow_mut() {
            d.set_side(cx, side);
        }
    }

    pub fn set_safe_area_insets(&self, cx: &mut Cx, insets: SafeAreaInsets) {
        if let Some(mut d) = self.borrow_mut() {
            d.set_safe_area_insets(cx, insets);
        }
    }

    pub fn set_adaptive_dock(&self, cx: &mut Cx, adaptive_dock: bool, breakpoint_px: f64) {
        if let Some(mut d) = self.borrow_mut() {
            d.set_adaptive_dock(cx, adaptive_dock, breakpoint_px);
        }
    }

    pub fn set_viewport_width_override(&self, cx: &mut Cx, width_px: f64) {
        if let Some(mut d) = self.borrow_mut() {
            d.set_viewport_width_override(cx, width_px);
        }
    }

    pub fn body_scroll_pos(&self, cx: &mut Cx) -> Vec2d {
        self.borrow()
            .map_or(dvec2(0.0, 0.0), |d| d.body_scroll_pos(cx))
    }

    pub fn set_body_scroll_y(&self, cx: &mut Cx, scroll_y: f64) {
        if let Some(mut d) = self.borrow_mut() {
            d.set_body_scroll_y(cx, scroll_y);
        }
    }

    pub fn opened(&self, actions: &Actions) -> Option<DrawerPresentationMode> {
        for act in actions.filter_widget_actions(self.widget_uid()) {
            if let KitDrawerAction::Opened(m) = act.cast() {
                return Some(m);
            }
        }
        None
    }

    pub fn mode_changed(&self, actions: &Actions) -> Option<DrawerPresentationMode> {
        for act in actions.filter_widget_actions(self.widget_uid()) {
            if let KitDrawerAction::ModeChanged(m) = act.cast() {
                return Some(m);
            }
        }
        None
    }

    pub fn confirmed(&self, actions: &Actions) -> bool {
        actions
            .filter_widget_actions(self.widget_uid())
            .any(|a| matches!(a.cast(), KitDrawerAction::Confirmed))
    }

    pub fn cancelled(&self, actions: &Actions) -> bool {
        actions
            .filter_widget_actions(self.widget_uid())
            .any(|a| matches!(a.cast(), KitDrawerAction::Cancelled))
    }

    pub fn dismissed(&self, actions: &Actions) -> Option<DrawerCloseReason> {
        for act in actions.filter_widget_actions(self.widget_uid()) {
            if let KitDrawerAction::Dismissed(r) = act.cast() {
                return Some(r);
            }
        }
        None
    }
}
