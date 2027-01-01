//! Extended `shadcn/ui Base` adaptive surfaces (`features = ["adaptive"]`):
//! - `KitSheet` (`KitSheet`, `KitSheetLeft`, `KitSheetTop`, `KitSheetBottom`, `KitSheetSide`,
//!   `KitSheetAction`): 4-side (`Top`, `Right`, `Bottom`, `Left`) modal slide-over sheet
//!   extending Dialog with scrim `sweep_lock`, `Tab` focus trap, `Escape` & scrim dismissal,
//!   and live inner draft preservation across side changes and theme reloads.
//! - `KitCarousel` (`KitCarousel`, `KitCarouselAction`, `CarouselSlideSpec`): interactive
//!   horizontal slide deck backed by `makepad_kit_model::CarouselState`, with circular `‹`/`›`
//!   buttons, pill pagination indicators, pointer drag/swipe, keyboard `ArrowLeft`/`ArrowRight`,
//!   loop wrap toggle, and `reduced_motion` instant snap.

use crate::{
    components::{
        code_block::DrawKitEuclideanBox,
        host::{
            first_registered_nav_stop_in, has_composing_or_dragging_in, lift_sweep_lock_for_area,
            resolved_area_rect, restore_sweep_lock_for_area, CapturedOpener, KitHost,
        },
    },
    makepad_widgets::{
        makepad_draw::DrawSvg, makepad_platform::a11y as platform_a11y,
        overlay_place::claim_escape, *,
    },
    navigation,
};
pub use makepad_kit_model::CarouselState;
use std::{cell::Cell, rc::Rc};

// ============================================================================
// Models & Actions
// ============================================================================

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Script, ScriptHook)]
#[repr(u32)]
pub enum KitSheetSide {
    Top = 0,
    #[default]
    #[pick]
    Right = 1,
    Bottom = 2,
    Left = 3,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum KitSheetAction {
    #[default]
    None,
    Opened(KitSheetSide),
    Confirmed,
    Cancelled,
    Dismissed,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CarouselSlideSpec {
    pub eyebrow: String,
    pub title: String,
    pub description: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum KitCarouselAction {
    #[default]
    None,
    Changed(usize),
}

// ============================================================================
// DSL Templates
// ============================================================================

script_mod! {
    use mod.prelude.widgets_internal.*
    mod.kit.KitSheetSide = set_type_default() do #(KitSheetSide::script_api(vm))

    use mod.widgets.*
    let p = mod.kit.palette

    // ---- 1. KitSheet ----
    mod.kit.KitSheetBase = #(KitSheet::register_widget(vm))
    mod.kit.KitSheet = set_type_default() do mod.kit.KitSheetBase{
        width: 0
        height: 0
        flow: Overlay
        clip_x: false
        clip_y: false
        open: false
        side: mod.kit.KitSheetSide.Right
        sheet_width: 384.0
        sheet_height: 300.0
        title: "Edit profile"
        description: "Make changes to your profile here. Click save when you're done."
        confirm_text: "Save changes"
        cancel_text: "Close"

        draw_scrim +: {
            scrim_color: uniform(p.scrim)
            pixel: fn() {
                return Pal.premul(self.scrim_color)
            }
        }

        panel := RoundedView{
            width: 384.0
            height: Fill
            flow: Down
            padding: 20.0
            spacing: 14.0
            clip_x: false
            clip_y: false
            draw_bg +: {
                color_dither: 0.0
                color: p.popover
                border_color: p.popover_stroke
                border_size: 1.0
                border_radius: 0.0
            }

            header := View{
                width: Fill
                height: Fit
                flow: Right
                align: Align{ x: 0.0, y: 0.0 }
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
                    title_label := mod.kit.KitLabelTitle{ width: Fill, height: Fit }
                    description_label := mod.kit.KitLabelMuted{
                        width: Fill
                        height: Fit
                        draw_text +: { text_style +: { line_spacing: 1.35 } }
                    }
                }

                close_btn := mod.kit.KitIconButtonGhost{
                    width: 28.0
                    height: 28.0
                    margin: Inset{ top: -4.0, right: -4.0, left: 0.0, bottom: 0.0 }
                    draw_bg +: { border_radius: 8.0 }
                    a11y_name: "Close sheet"
                    draw_icon.svg: mod.kit.icons.close
                }
            }

            body := View{
                width: Fill
                height: Fill
                margin: Inset{ top: -4.0, bottom: -4.0, left: 0.0, right: 0.0 }
                padding: Inset{ top: 4.0, bottom: 4.0, left: 0.0, right: 0.0 }
                flow: Down
                spacing: 12.0
                clip_x: false
                clip_y: true
                scroll_bars: ScrollBars{ show_scroll_x: false, show_scroll_y: true }
            }

            footer := View{
                width: Fill
                height: Fit
                flow: Right
                align: Align{ x: 1.0, y: 0.5 }
                spacing: 8.0
                clip_x: false
                clip_y: false
                cancel_btn := mod.kit.KitButtonOutline{ text: "Close" }
                confirm_btn := mod.kit.KitButton{ text: "Save changes" }
            }
        }
    }

    mod.kit.KitSheetLeft = mod.kit.KitSheet{ side: mod.kit.KitSheetSide.Left }
    mod.kit.KitSheetTop = mod.kit.KitSheet{ side: mod.kit.KitSheetSide.Top }
    mod.kit.KitSheetBottom = mod.kit.KitSheet{ side: mod.kit.KitSheetSide.Bottom }

    // ---- 2. KitCarousel ----
    mod.kit.KitCarouselBase = #(KitCarousel::register_widget(vm))
    mod.kit.KitCarousel = set_type_default() do mod.kit.KitCarouselBase{
        width: Fill
        height: 204.0
        clip_x: false
        clip_y: false
        loop_slides: false
        reduced_motion: false
        card_bg: p.card
        card_stroke: p.card_stroke
        btn_bg: p.outline
        btn_hover: p.outline_hover
        btn_stroke: p.outline_stroke
        dot_on: p.primary
        dot_off: p.separator
        fg_color: p.foreground
        muted_color: p.muted
        ring_color: p.halo

        draw_card +: {
            color: p.card
            border_color: p.card_stroke
            border_size: 1.0
            border_radius: 14.0
            top_stage_mode: 0.0
        }
        draw_nav_btn +: {
            color: p.outline
            border_color: p.outline_stroke
            border_size: 1.0
            border_radius: 16.0
            top_stage_mode: 0.0
        }
        draw_dot +: {
            color: p.separator
            border_color: #0000
            border_size: 0.0
            border_radius: 4.0
            top_stage_mode: 0.0
        }
        draw_prev +: {
            svg: mod.kit.icons.chevron_left
            color: p.foreground
        }
        draw_next +: {
            svg: mod.kit.icons.chevron_right
            color: p.foreground
        }
        draw_selection +: {
            draw_call_group: @selection
            color: p.selection
        }
        draw_eyebrow +: {
            color: p.muted
            text_style: mod.kit.mono{ font_size: 9.0, line_spacing: 1.0 }
        }
        draw_number +: {
            color: p.foreground
            text_style: mod.kit.semibold{ font_size: 22.0, line_spacing: 1.05 }
        }
        draw_title +: {
            color: p.foreground
            text_style: mod.kit.semibold{ font_size: 12.0, line_spacing: 1.2 }
        }
        draw_desc +: {
            color: p.muted
            text_style: mod.kit.regular{ font_size: 10.0, line_spacing: 1.35 }
        }
    }
}

// ============================================================================
// 1. KitSheet
// ============================================================================

#[derive(Script, WidgetRef, WidgetSet, WidgetRegister)]
pub struct KitSheet {
    #[source]
    source: ScriptObjectRef,
    #[deref]
    view: View,
    #[live]
    draw_scrim: DrawQuad,
    #[live(false)]
    pub open: bool,
    #[live]
    pub side: KitSheetSide,
    #[live(384.0)]
    pub sheet_width: f64,
    #[live(300.0)]
    pub sheet_height: f64,
    #[live]
    pub title: String,
    #[live]
    pub description: String,
    #[live]
    pub confirm_text: String,
    #[live]
    pub cancel_text: String,

    #[rust]
    draw_list: Option<DrawList2d>,
    #[rust]
    panel_area: Area,
    #[rust]
    seeded: bool,
    #[rust]
    is_open: bool,
    #[rust]
    runtime_side: KitSheetSide,
    #[rust]
    locked: bool,
    #[rust]
    wants_initial_focus: bool,
    #[rust]
    press_on_panel: bool,
    #[rust]
    opener: CapturedOpener,
    #[rust]
    cancel_scope: Option<CancelScope>,
    #[rust]
    last_pass_id: Option<DrawPassId>,
    #[rust]
    alive_token: Option<Rc<Cell<bool>>>,
}

impl ScriptHook for KitSheet {
    fn on_after_new(&mut self, vm: &mut ScriptVm) {
        self.draw_list = Some(DrawList2d::script_new(vm));
        self.alive_token = Some(Rc::new(Cell::new(false)));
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
        self.view.walk = Walk::empty();
        let cx = vm.cx_mut();
        if !self.seeded && !apply.is_reload() {
            self.seeded = true;
            self.runtime_side = self.side;
            if self.open {
                self.open_with_captured(cx, false, None);
            } else {
                self.view.widget(cx, ids!(panel)).set_visible(cx, false);
            }
        } else if apply.is_reload() {
            self.open = self.is_open;
            self.side = self.runtime_side;
            self.view
                .widget(cx, ids!(panel))
                .set_visible(cx, self.is_open);
        } else {
            self.open = self.is_open;
            self.runtime_side = self.side;
        }
        if let Some(dl) = &self.draw_list {
            dl.redraw(cx);
        }
    }
}

impl Drop for KitSheet {
    fn drop(&mut self) {
        if let Some(tok) = &self.alive_token {
            tok.set(false);
        }
        self.locked = false;
        self.cancel_scope = None;
    }
}

impl WidgetNode for KitSheet {
    fn widget_uid(&self) -> WidgetUid {
        self.view.widget_uid()
    }
    fn walk(&mut self, _cx: &mut Cx) -> Walk {
        Walk::empty()
    }
    fn area(&self) -> Area {
        if self.is_open {
            self.panel_area
        } else {
            Area::Empty
        }
    }
    fn visible(&self) -> bool {
        self.view.visible()
    }
    fn set_visible(&mut self, cx: &mut Cx, visible: bool) {
        if !visible && self.is_open {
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
    fn children(&self, visit: &mut dyn FnMut(LiveId, WidgetRef)) {
        self.view.children(visit);
    }
    fn find_widgets_from_point(&self, cx: &Cx, point: DVec2, found: &mut dyn FnMut(&WidgetRef)) {
        self.view.find_widgets_from_point(cx, point, found);
    }
    fn selection_text_len(&self) -> usize {
        if self.is_open {
            self.view.selection_text_len()
        } else {
            0
        }
    }
    fn selection_point_to_char_index(&self, cx: &Cx, abs: DVec2) -> Option<usize> {
        if self.is_open {
            self.view.selection_point_to_char_index(cx, abs)
        } else {
            None
        }
    }
    fn selection_set(&mut self, anchor: usize, cursor: usize) {
        if self.is_open {
            self.view.selection_set(anchor, cursor);
        }
    }
    fn selection_clear(&mut self) {
        self.view.selection_clear();
    }
    fn selection_select_all(&mut self) {
        if self.is_open {
            self.view.selection_select_all();
        }
    }
    fn selection_get_text_for_range(&self, start: usize, end: usize) -> String {
        if self.is_open {
            self.view.selection_get_text_for_range(start, end)
        } else {
            String::new()
        }
    }
    fn selection_get_full_text(&self) -> String {
        if self.is_open {
            self.view.selection_get_full_text()
        } else {
            String::new()
        }
    }
}

impl KitSheet {
    pub fn active_selection_region(
        &self,
        cx: &mut Cx,
    ) -> Option<crate::selection::SelectableRegionSpec> {
        if !self.is_open {
            return None;
        }
        let panel = self.view.widget(cx, ids!(panel));
        let body = self.panel_direct_child(cx, live_id!(body));
        Some(crate::selection::SelectableRegionSpec::overlay(
            panel,
            (!body.is_empty()).then_some(body),
            Some(self.draw_scrim.area()),
            None,
            true,
        ))
    }

    pub fn set_side(&mut self, cx: &mut Cx, side: KitSheetSide) {
        self.runtime_side = side;
        self.side = side;
        if let Some(dl) = &self.draw_list {
            dl.redraw(cx);
        }
    }

    fn open_with_captured(
        &mut self,
        cx: &mut Cx,
        emit_action: bool,
        captured: Option<CapturedOpener>,
    ) {
        if self.is_open {
            return;
        }
        if KitHost::has_open_menu_in_pass(cx, self.last_pass_id) {
            KitHost::close_any_menu_in_pass(cx, self.last_pass_id, false, false);
        }
        self.opener = captured.unwrap_or_else(|| CapturedOpener::capture(cx));
        self.is_open = true;
        self.open = true;
        self.wants_initial_focus = true;
        self.press_on_panel = false;
        self.view.widget(cx, ids!(panel)).set_visible(cx, true);
        self.cancel_scope = Some(cx.begin_cancel_scope());
        let alive = self
            .alive_token
            .get_or_insert_with(|| Rc::new(Cell::new(true)))
            .clone();
        alive.set(true);
        KitHost::register_open_dialog(
            cx,
            self.last_pass_id,
            self.widget_uid(),
            Rc::downgrade(&alive),
        );
        if emit_action {
            cx.widget_action(self.widget_uid(), KitSheetAction::Opened(self.side));
        }
        if let Some(dl) = &self.draw_list {
            dl.redraw(cx);
        }
        cx.redraw_all();
    }

    pub fn close(&mut self, cx: &mut Cx) {
        self.close_with_action(cx, None);
    }

    fn close_with_action(&mut self, cx: &mut Cx, action: Option<KitSheetAction>) {
        if !self.is_open {
            return;
        }
        self.is_open = false;
        self.open = false;
        if let Some(tok) = &self.alive_token {
            tok.set(false);
        }
        let panel = self.view.widget(cx, ids!(panel));
        let pa = panel.area();
        panel.set_visible(cx, false);
        self.panel_area = Area::Empty;
        if let Some(scope) = self.cancel_scope.take() {
            cx.end_cancel_scope(scope);
        }
        KitHost::unregister_open_dialog(cx, self.last_pass_id, self.widget_uid());
        if !pa.is_empty() {
            cx.unblock_scrolling_within_area(pa);
        }
        if let Some(dl) = &self.draw_list {
            CxDraw::set_nav_trap(cx, dl.id(), false);
            dl.redraw(cx);
        }
        if std::mem::take(&mut self.locked) {
            cx.sweep_unlock(self.draw_scrim.area());
        }
        let mut op = std::mem::take(&mut self.opener);
        op.restore(cx);
        if let Some(act) = action {
            cx.widget_action(self.widget_uid(), act);
        }
        cx.redraw_all();
    }

    fn panel_direct_child(&self, cx: &mut Cx, target: LiveId) -> WidgetRef {
        let panel = self.view.widget(cx, ids!(panel));
        let mut found = WidgetRef::empty();
        panel.children(&mut |id, child| {
            if id == target && found.is_empty() {
                found = child;
            }
        });
        found
    }

    fn sync_chrome(&self, cx: &mut Cx) {
        let header = self.panel_direct_child(cx, live_id!(header));
        header
            .label(cx, ids!(title_label))
            .set_text(cx, &self.title);
        let desc = header.label(cx, ids!(description_label));
        desc.set_visible(cx, !self.description.is_empty());
        if !self.description.is_empty() {
            desc.set_text(cx, &self.description);
        }
        let footer = self.panel_direct_child(cx, live_id!(footer));
        footer
            .button(cx, ids!(cancel_btn))
            .set_text(cx, &self.cancel_text);
        footer
            .button(cx, ids!(confirm_btn))
            .set_text(cx, &self.confirm_text);
    }
}

impl Widget for KitSheet {
    fn semantics(&self, _cx: &Cx, node: &mut a11y_tree::Node) {
        node.role = a11y_tree::Role::Dialog;
        platform_a11y::set_string(&mut node.name, &self.title);
        node.states.set(a11y_tree::States::MODAL, true);
        node.states.set(a11y_tree::States::HIDDEN, !self.is_open);
    }

    fn handle_event(&mut self, cx: &mut Cx, event: &Event, scope: &mut Scope) {
        if !self.is_open {
            return;
        }
        let panel = self.view.widget(cx, ids!(panel));
        if let Event::KeyDown(ke) = event {
            if ke.key_code == KeyCode::Escape
                && !ke.is_repeat
                && navigation::window_receives_keys(cx, self.last_pass_id)
                && !KitHost::menu_blocks_dialog_escape(cx, self.last_pass_id)
                && !has_composing_or_dragging_in(cx, &panel)
                && KitHost::is_topmost_dialog(cx, self.last_pass_id, self.widget_uid())
            {
                if KitHost::claim_dialog_escape(cx, self.last_pass_id) {
                    let _ = claim_escape(cx);
                    self.close_with_action(cx, Some(KitSheetAction::Dismissed));
                }
                return;
            }
        }

        let lifted = lift_sweep_lock_for_area(cx, self.draw_scrim.area(), &mut self.locked);
        let sub = cx.capture_actions(|cx| {
            panel.handle_event(cx, event, scope);
        });
        let header = self.panel_direct_child(cx, live_id!(header));
        let footer = self.panel_direct_child(cx, live_id!(footer));
        let close_clicked = header.button(cx, ids!(close_btn)).clicked(&sub);
        let cancel_clicked = footer.button(cx, ids!(cancel_btn)).clicked(&sub);
        let confirm_clicked = footer.button(cx, ids!(confirm_btn)).clicked(&sub);
        cx.extend_actions(sub);

        if close_clicked {
            restore_sweep_lock_for_area(cx, self.draw_scrim.area(), self.is_open, lifted);
            self.close_with_action(cx, Some(KitSheetAction::Dismissed));
            return;
        }
        if cancel_clicked {
            restore_sweep_lock_for_area(cx, self.draw_scrim.area(), self.is_open, lifted);
            self.close_with_action(cx, Some(KitSheetAction::Cancelled));
            return;
        }
        if confirm_clicked {
            restore_sweep_lock_for_area(cx, self.draw_scrim.area(), self.is_open, lifted);
            self.close_with_action(cx, Some(KitSheetAction::Confirmed));
            return;
        }

        let pr = panel.area().rect(cx);
        match event.hits(cx, self.draw_scrim.area()) {
            Hit::FingerDown(fe) if fe.is_primary_hit() => {
                self.press_on_panel = pr.contains(fe.abs);
            }
            Hit::FingerUp(fe)
                if fe.is_primary_hit()
                    && !fe.cancelled
                    && !KitHost::has_open_menu_in_pass(cx, self.last_pass_id) =>
            {
                let on_panel = self.press_on_panel || pr.contains(fe.abs);
                self.press_on_panel = false;
                if !on_panel {
                    restore_sweep_lock_for_area(cx, self.draw_scrim.area(), self.is_open, lifted);
                    self.close_with_action(cx, Some(KitSheetAction::Dismissed));
                    return;
                }
            }
            _ => {}
        }
        restore_sweep_lock_for_area(cx, self.draw_scrim.area(), self.is_open, lifted);
    }

    fn draw_walk(&mut self, cx: &mut Cx2d, scope: &mut Scope, _walk: Walk) -> DrawStep {
        let Some(mut draw_list) = self.draw_list.take() else {
            return DrawStep::done();
        };
        let draw_list_id = draw_list.id();
        let pass_id = cx.inside_pass().then(|| cx.current_pass_id());
        if self.last_pass_id != pass_id {
            if self.is_open {
                KitHost::migrate_open_dialog_pass(
                    cx.cx,
                    self.last_pass_id,
                    pass_id,
                    self.widget_uid(),
                );
            }
            self.last_pass_id = pass_id;
        }
        let trap_here =
            self.is_open && KitHost::is_topmost_dialog(cx.cx, pass_id, self.widget_uid());
        CxDraw::set_nav_trap(cx, draw_list_id, trap_here);

        let pass_size = {
            let s = cx.current_pass_size();
            if s.x > 0.0 && s.y > 0.0 {
                s
            } else {
                dvec2(800.0, 600.0)
            }
        };
        if cx.has_overlay() {
            draw_list.begin_popup_overlay(cx);
        } else {
            draw_list.begin_always(cx);
        }
        let scrim_align = match self.side {
            KitSheetSide::Right => Align { x: 1.0, y: 0.0 },
            KitSheetSide::Left => Align { x: 0.0, y: 0.0 },
            KitSheetSide::Top => Align { x: 0.0, y: 0.0 },
            KitSheetSide::Bottom => Align { x: 0.0, y: 1.0 },
        };
        let root_layout = Layout {
            align: scrim_align,
            ..self.view.layout
        };
        cx.begin_root_turtle(pass_size, root_layout);

        if self.is_open {
            self.sync_chrome(cx.cx);
            let panel = self.view.widget(cx.cx, ids!(panel));
            if let Some(mut v) = panel.borrow_mut::<View>() {
                match self.side {
                    KitSheetSide::Right | KitSheetSide::Left => {
                        v.walk.width =
                            Size::Fixed(self.sheet_width.min((pass_size.x - 32.0).max(220.0)));
                        v.walk.height = Size::fill();
                    }
                    KitSheetSide::Top | KitSheetSide::Bottom => {
                        v.walk.width = Size::fill();
                        v.walk.height =
                            Size::Fixed(self.sheet_height.min((pass_size.y - 48.0).max(180.0)));
                    }
                }
            }
            self.draw_scrim.begin(cx, Walk::fill(), root_layout);
            panel.draw_all(cx, scope);
            self.draw_scrim.end(cx);
        } else {
            self.panel_area = Area::Empty;
        }

        cx.end_pass_sized_turtle();
        draw_list.end(cx);
        self.draw_list = Some(draw_list);

        if self.is_open {
            let pa = self.view.widget(cx.cx, ids!(panel)).area();
            self.panel_area = pa;
            if !pa.is_empty() {
                cx.block_scrolling_except_within(pa);
            }
            let sa = self.draw_scrim.area();
            if !self.locked && sa.is_valid(cx.cx) {
                cx.cx.sweep_lock(sa);
                self.locked = true;
            }
            if self.wants_initial_focus {
                self.wants_initial_focus = false;
                let body = self.panel_direct_child(cx.cx, live_id!(body));
                let footer = self.panel_direct_child(cx.cx, live_id!(footer));
                let header = self.panel_direct_child(cx.cx, live_id!(header));
                let target =
                    first_registered_nav_stop_in(cx.cx, draw_list_id, &[&body, &footer, &header])
                        .unwrap_or(Area::Empty);
                cx.set_key_focus(target);
            }
        }
        DrawStep::done()
    }
}

impl KitSheetRef {
    pub fn open_on_side(&self, cx: &mut Cx, side: KitSheetSide) {
        let captured = CapturedOpener::capture(cx);
        if let Some(mut s) = self.borrow_mut() {
            s.set_side(cx, side);
            s.open_with_captured(cx, true, Some(captured));
        }
    }

    pub fn close(&self, cx: &mut Cx) {
        if let Some(mut s) = self.borrow_mut() {
            s.close(cx);
        }
    }

    pub fn action(&self, actions: &Actions) -> Option<KitSheetAction> {
        actions
            .find_widget_action(self.widget_uid())
            .map(|item| item.cast::<KitSheetAction>())
            .filter(|a| !matches!(a, KitSheetAction::None))
    }
}

// ============================================================================
// 2. KitCarousel
// ============================================================================

#[derive(Script, WidgetRef, WidgetSet, WidgetRegister)]
pub struct KitCarousel {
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
    #[live(false)]
    loop_slides: bool,
    #[live(false)]
    reduced_motion: bool,
    #[live]
    card_bg: Vec4,
    #[live]
    card_stroke: Vec4,
    #[live]
    btn_bg: Vec4,
    #[live]
    btn_hover: Vec4,
    #[live]
    btn_stroke: Vec4,
    #[live]
    dot_on: Vec4,
    #[live]
    dot_off: Vec4,
    #[live]
    fg_color: Vec4,
    #[live]
    muted_color: Vec4,
    #[live]
    ring_color: Vec4,

    #[live]
    draw_card: DrawKitEuclideanBox,
    #[live]
    draw_nav_btn: DrawKitEuclideanBox,
    #[live]
    draw_dot: DrawKitEuclideanBox,
    #[live]
    draw_selection: DrawColor,
    #[live]
    draw_prev: DrawSvg,
    #[live]
    draw_next: DrawSvg,
    #[live]
    draw_eyebrow: DrawText,
    #[live]
    draw_number: DrawText,
    #[live]
    draw_title: DrawText,
    #[live]
    draw_desc: DrawText,

    #[rust]
    area: Area,
    #[rust]
    seeded: bool,
    #[rust]
    runtime_visible: bool,
    #[rust]
    runtime_loop: bool,
    #[rust]
    slides: Vec<CarouselSlideSpec>,
    #[rust]
    state: CarouselState,
    #[rust]
    drawn_at: DVec2,
    #[rust]
    prev_rect: Rect,
    #[rust]
    next_rect: Rect,
    #[rust]
    dot_rects: Vec<Rect>,
    #[rust]
    drag_start_x: Option<f64>,
    #[rust]
    hovered_prev: bool,
    #[rust]
    hovered_next: bool,
    #[rust]
    focus_visible: bool,
    #[rust]
    text_spans: crate::selection::LaidoutSpanGroup,
}

impl WidgetNode for KitCarousel {
    fn widget_uid(&self) -> WidgetUid {
        self.uid
    }

    fn walk(&mut self, _cx: &mut Cx) -> Walk {
        self.walk
    }

    fn area(&self) -> Area {
        self.area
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
        self.area.redraw(cx);
        self.draw_card.redraw(cx);
    }

    fn selection_text_len(&self) -> usize {
        self.text_spans.text_len(self.visible)
    }

    fn selection_point_to_char_index(&self, cx: &Cx, abs: DVec2) -> Option<usize> {
        self.text_spans
            .point_to_char_index(cx, self.visible, Some(self.area), abs)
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

impl ScriptHook for KitCarousel {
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
        if !self.seeded && !apply.is_reload() {
            self.seeded = true;
            self.runtime_visible = self.visible;
            self.runtime_loop = self.loop_slides;
            self.slides = vec![
                CarouselSlideSpec {
                    eyebrow: "SLIDE 01 / 05".into(),
                    title: "Single-Pass Euclidean SDF Geometry".into(),
                    description: "Device-pixel-snapped 14px circular arcs with zero top/bottom curvature mismatch.".into(),
                },
                CarouselSlideSpec {
                    eyebrow: "SLIDE 02 / 05".into(),
                    title: "120fps Apple HIG Momentum Scrolling".into(),
                    description: "Sub-3ms p95 pointer latency with bypassed fenceSync watchdogs on WebGL2.".into(),
                },
                CarouselSlideSpec {
                    eyebrow: "SLIDE 03 / 05".into(),
                    title: "First-Class CJK + Latin + Emoji Editing".into(),
                    description: "Inline pinyin preedit underlines, Return commit guard, and subpixel word drag.".into(),
                },
                CarouselSlideSpec {
                    eyebrow: "SLIDE 04 / 05".into(),
                    title: "Zero-Echo Controlled State Contracts".into(),
                    description: "Programmatic setters and theme LiveEdit reloads never emit spurious user events.".into(),
                },
                CarouselSlideSpec {
                    eyebrow: "SLIDE 05 / 05".into(),
                    title: "Full 66/66 shadcn/ui Base Coverage".into(),
                    description: "Every Base primitive, overlay, chart, calendar, and conversational surface included.".into(),
                },
            ];
            self.state = CarouselState::new(self.slides.len(), self.loop_slides);
        } else if apply.is_reload() {
            self.visible = self.runtime_visible;
            self.loop_slides = self.runtime_loop;
        } else {
            self.runtime_visible = self.visible;
            self.runtime_loop = self.loop_slides;
            self.state.loop_slides = self.loop_slides;
        }
    }
}

impl KitCarousel {
    pub fn set_loop_slides(&mut self, cx: &mut Cx, loop_slides: bool) {
        self.runtime_loop = loop_slides;
        self.loop_slides = loop_slides;
        self.state.loop_slides = loop_slides;
        self.area.redraw(cx);
    }

    pub fn set_active(&mut self, cx: &mut Cx, index: usize) {
        let prev = self.state.index();
        self.state.set_index(index);
        if self.state.index() != prev {
            self.area.redraw(cx);
        }
    }

    pub fn active(&self) -> usize {
        self.state.index()
    }

    fn local_point(&self, cx: &Cx, abs: DVec2) -> DVec2 {
        let shift =
            resolved_area_rect(cx, self.area).map_or(DVec2::default(), |r| r.pos - self.drawn_at);
        abs - shift
    }
}

impl Widget for KitCarousel {
    fn semantics(&self, _cx: &Cx, node: &mut a11y_tree::Node) {
        node.role = a11y_tree::Role::Group;
        node.states.set(a11y_tree::States::FOCUSABLE, self.visible);
        node.states.set(a11y_tree::States::HIDDEN, !self.visible);
        platform_a11y::set_string(
            &mut node.name,
            &format!(
                "Carousel slide {} of {}",
                self.state.index() + 1,
                self.state.count()
            ),
        );
    }

    fn handle_event(&mut self, cx: &mut Cx, event: &Event, _scope: &mut Scope) {
        if !self.visible {
            return;
        }
        if let Event::KeyFocus(kf) = event {
            if kf.focus == self.area || kf.prev == self.area {
                self.focus_visible = kf.focus == self.area && navigation::is_keyboard_modality(cx);
                self.area.redraw(cx);
            }
        }
        let is_touch = matches!(event, Event::TouchUpdate(_));
        let prev_rect = self.prev_rect;
        let next_rect = self.next_rect;
        let dots = self.dot_rects.clone();
        let shift =
            resolved_area_rect(cx, self.area).map_or(DVec2::default(), |r| r.pos - self.drawn_at);
        match event.hits_with_test(cx, self.area, move |abs, rect, _| {
            if !rect.contains(abs) {
                return false;
            }
            if is_touch {
                return true;
            }
            let pt = abs - shift;
            prev_rect.contains(pt) || next_rect.contains(pt) || dots.iter().any(|r| r.contains(pt))
        }) {
            Hit::FingerHoverIn(fh) | Hit::FingerHoverOver(fh) => {
                let pt = self.local_point(cx, fh.abs);
                let hp = self.prev_rect.contains(pt) && self.state.can_prev();
                let hn = self.next_rect.contains(pt) && self.state.can_next();
                let hd = self.dot_rects.iter().any(|r| r.contains(pt));
                if hp || hn || hd {
                    cx.set_cursor(MouseCursor::Hand);
                }
                if hp != self.hovered_prev || hn != self.hovered_next {
                    self.hovered_prev = hp;
                    self.hovered_next = hn;
                    self.area.redraw(cx);
                }
            }
            Hit::FingerHoverOut(_) => {
                if self.hovered_prev || self.hovered_next {
                    self.hovered_prev = false;
                    self.hovered_next = false;
                    self.area.redraw(cx);
                }
            }
            Hit::FingerDown(fe) if fe.is_primary_hit() => {
                self.focus_visible = false;
                cx.set_key_focus(self.area);
                self.drag_start_x = Some(fe.abs.x);
            }
            Hit::FingerUp(fe) if fe.is_primary_hit() => {
                let start_x = self.drag_start_x.take();
                let pt = self.local_point(cx, fe.abs);
                if self.prev_rect.contains(pt) {
                    if self.state.step_prev() {
                        cx.widget_action(self.uid, KitCarouselAction::Changed(self.state.index()));
                        self.area.redraw(cx);
                    }
                } else if self.next_rect.contains(pt) {
                    if self.state.step_next() {
                        cx.widget_action(self.uid, KitCarouselAction::Changed(self.state.index()));
                        self.area.redraw(cx);
                    }
                } else if let Some(di) = self.dot_rects.iter().position(|r| r.contains(pt)) {
                    let prev = self.state.index();
                    self.state.set_index(di);
                    if self.state.index() != prev {
                        cx.widget_action(self.uid, KitCarouselAction::Changed(self.state.index()));
                        self.area.redraw(cx);
                    }
                } else if let Some(sx) = start_x {
                    let dx = fe.abs.x - sx;
                    let moved = if dx <= -36.0 {
                        self.state.step_next()
                    } else if dx >= 36.0 {
                        self.state.step_prev()
                    } else {
                        false
                    };
                    if moved {
                        cx.widget_action(self.uid, KitCarouselAction::Changed(self.state.index()));
                        self.area.redraw(cx);
                    }
                }
            }
            Hit::KeyDown(ke) if !ke.is_repeat => match ke.key_code {
                KeyCode::ArrowLeft => {
                    self.focus_visible = true;
                    if self.state.step_prev() {
                        cx.widget_action(self.uid, KitCarouselAction::Changed(self.state.index()));
                    }
                    self.area.redraw(cx);
                }
                KeyCode::ArrowRight => {
                    self.focus_visible = true;
                    if self.state.step_next() {
                        cx.widget_action(self.uid, KitCarouselAction::Changed(self.state.index()));
                    }
                    self.area.redraw(cx);
                }
                _ => {}
            },
            _ => {}
        }
    }

    fn draw_walk(&mut self, cx: &mut Cx2d, _scope: &mut Scope, walk: Walk) -> DrawStep {
        if !self.visible {
            return DrawStep::done();
        }
        self.text_spans.begin_draw(cx, &mut self.draw_selection);
        self.dot_rects.clear();
        let focused =
            self.focus_visible && !self.area.is_empty() && cx.cx.cx.has_key_focus(self.area);
        cx.begin_turtle(walk, Layout::default());
        let total_w = cx.turtle().inner_width().max(260.0);
        let total_h = 204.0;
        let o = cx.turtle().pos();

        let btn_s = 32.0;
        let card_x = o.x + btn_s + 12.0;
        let card_w = (total_w - (btn_s + 12.0) * 2.0).max(160.0);
        let card_h = 166.0;
        let card_rect = Rect {
            pos: dvec2(card_x, o.y + 4.0),
            size: dvec2(card_w, card_h),
        };

        self.draw_card.border_color = if focused {
            self.ring_color
        } else {
            self.card_stroke
        };
        self.draw_card.border_size = if focused { 2.0 } else { 1.0 };
        self.draw_card.draw_abs(cx, card_rect);

        let active_idx = self.state.index();
        if let Some(slide) = self.slides.get(active_idx) {
            let num_txt = format!("{}", active_idx + 1);
            let nl = self
                .draw_number
                .layout(cx, 0.0, 0.0, None, false, Align::default(), &num_txt);
            let nrect = self.draw_number.draw_walk_laidout(
                cx,
                Walk {
                    abs_pos: Some(dvec2(card_x + 22.0, card_rect.pos.y + 20.0)),
                    ..Walk::fit()
                },
                &nl,
            );
            self.text_spans.push_laidout(
                cx,
                &mut self.draw_selection,
                nrect,
                nl,
                &num_txt,
                None,
                self.draw_number.font_scale,
                self.draw_number.ink_centered,
                " ",
            );
            let el = self.draw_eyebrow.layout(
                cx,
                0.0,
                0.0,
                None,
                false,
                Align::default(),
                &slide.eyebrow,
            );
            let erect = self.draw_eyebrow.draw_walk_laidout(
                cx,
                Walk {
                    abs_pos: Some(dvec2(card_x + 54.0, card_rect.pos.y + 29.0)),
                    ..Walk::fit()
                },
                &el,
            );
            self.text_spans.push_laidout(
                cx,
                &mut self.draw_selection,
                erect,
                el,
                &slide.eyebrow,
                None,
                self.draw_eyebrow.font_scale,
                self.draw_eyebrow.ink_centered,
                " ",
            );
            let tl = self.draw_title.layout(
                cx,
                0.0,
                0.0,
                Some((card_w - 44.0) as f32),
                false,
                Align::default(),
                &slide.title,
            );
            let trect = self.draw_title.draw_walk_laidout(
                cx,
                Walk {
                    abs_pos: Some(dvec2(card_x + 22.0, card_rect.pos.y + 66.0)),
                    ..Walk::fit()
                },
                &tl,
            );
            self.text_spans.push_laidout(
                cx,
                &mut self.draw_selection,
                trect,
                tl,
                &slide.title,
                None,
                self.draw_title.font_scale,
                self.draw_title.ink_centered,
                "\n",
            );
            let dl = self.draw_desc.layout(
                cx,
                0.0,
                0.0,
                Some((card_w - 44.0) as f32),
                true,
                Align::default(),
                &slide.description,
            );
            let drect = self.draw_desc.draw_walk_laidout(
                cx,
                Walk {
                    abs_pos: Some(dvec2(card_x + 22.0, card_rect.pos.y + 92.0)),
                    ..Walk::fit()
                },
                &dl,
            );
            self.text_spans.push_laidout(
                cx,
                &mut self.draw_selection,
                drect,
                dl,
                &slide.description,
                None,
                self.draw_desc.font_scale,
                self.draw_desc.ink_centered,
                "\n",
            );
        }

        // Prev / Next circular buttons
        let btn_y = card_rect.pos.y + (card_h - btn_s) * 0.5;
        self.prev_rect = Rect {
            pos: dvec2(o.x, btn_y),
            size: dvec2(btn_s, btn_s),
        };
        self.next_rect = Rect {
            pos: dvec2(o.x + total_w - btn_s, btn_y),
            size: dvec2(btn_s, btn_s),
        };
        self.draw_nav_btn.color = if self.hovered_prev {
            self.btn_hover
        } else {
            self.btn_bg
        };
        self.draw_nav_btn.draw_abs(cx, self.prev_rect);
        self.draw_prev.color = if self.state.can_prev() {
            self.fg_color
        } else {
            self.muted_color
        };
        self.draw_prev.draw_abs(
            cx,
            Rect {
                pos: dvec2(self.prev_rect.pos.x + 8.5, self.prev_rect.pos.y + 8.5),
                size: dvec2(15.0, 15.0),
            },
        );

        self.draw_nav_btn.color = if self.hovered_next {
            self.btn_hover
        } else {
            self.btn_bg
        };
        self.draw_nav_btn.draw_abs(cx, self.next_rect);
        self.draw_next.color = if self.state.can_next() {
            self.fg_color
        } else {
            self.muted_color
        };
        self.draw_next.draw_abs(
            cx,
            Rect {
                pos: dvec2(self.next_rect.pos.x + 8.5, self.next_rect.pos.y + 8.5),
                size: dvec2(15.0, 15.0),
            },
        );

        // Indicator dots
        let count = self.state.count();
        let dots_w: f64 = (0..count)
            .map(|i| if i == active_idx { 18.0 } else { 7.0 })
            .sum::<f64>()
            + (count.saturating_sub(1) as f64) * 6.0;
        let mut dx = o.x + (total_w - dots_w) * 0.5;
        let dy = o.y + total_h - 14.0;
        for i in 0..count {
            let dw = if i == active_idx { 18.0 } else { 7.0 };
            let dr = Rect {
                pos: dvec2(dx, dy),
                size: dvec2(dw, 7.0),
            };
            self.draw_dot.color = if i == active_idx {
                self.dot_on
            } else {
                self.dot_off
            };
            self.draw_dot.draw_abs(cx, dr);
            self.dot_rects.push(dr);
            dx += dw + 6.0;
        }

        cx.end_turtle_with_area(&mut self.area);
        self.drawn_at = self.area.rect(cx).pos;
        cx.add_nav_stop(self.area, NavRole::TextInput, Inset::default());
        DrawStep::done()
    }
}

impl KitCarouselRef {
    pub fn set_loop_slides(&self, cx: &mut Cx, loop_slides: bool) {
        if let Some(mut inner) = self.borrow_mut() {
            inner.set_loop_slides(cx, loop_slides);
        }
    }

    pub fn set_active(&self, cx: &mut Cx, index: usize) {
        if let Some(mut inner) = self.borrow_mut() {
            inner.set_active(cx, index);
        }
    }

    pub fn changed(&self, actions: &Actions) -> Option<usize> {
        if let Some(item) = actions.find_widget_action(self.widget_uid()) {
            if let KitCarouselAction::Changed(idx) = item.cast() {
                return Some(idx);
            }
        }
        None
    }
}
