//! Modal dialog (`KitDialog`) aligned with shadcn/ui Base Dialog.
//!
//! Occupies zero layout footprint in the parent view (`Walk::empty()`), draws
//! in `OverlayTier::Popup` below `KitHost`'s menu and tooltip layers, traps
//! `Tab` / `Shift+Tab` inside the modal (`CxDraw::set_nav_trap`) using real
//! registered `NavStop` targets so container widgets (`KitField`, `KitDivider`,
//! `KitTooltip`) never deadlock `Tab`, yields `Escape` to active IME preedit
//! and open `KitSelect` popup menus before unwinding one dialog per `Escape`
//! press, clamps and scrolls tall dialog bodies inside short windows, preserves
//! runtime state across theme reloads, restores focus to the opener regardless
//! of declaration order, and blocks background pointer hits without click-through.
use crate::{
    components::host::{
        first_registered_nav_stop_in, has_composing_or_dragging_in, lift_sweep_lock_for_area,
        restore_sweep_lock_for_area, CapturedOpener, KitHost,
    },
    makepad_widgets::{overlay_place::claim_escape, *},
};
pub use makepad_kit_model::DialogMetrics;

const DLG: DialogMetrics = DialogMetrics::DEFAULT;

#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub enum KitDialogAction {
    #[default]
    None,
    Opened,
    Confirmed,
    Cancelled,
    Dismissed,
}

script_mod! {
    use mod.prelude.widgets_internal.*
    use mod.widgets.*
    let p = mod.kit.palette

    mod.kit.DrawKitDialogCardBase = #(DrawKitDialogCard::script_component(vm))
    set_type_default() do #(DrawKitDialogCard::script_shader(vm)){
        ..mod.draw.DrawQuad
    }

    mod.kit.KitDialogBase = #(KitDialog::register_widget(vm))
    mod.kit.KitDialog = set_type_default() do mod.kit.KitDialogBase{
        width: 0
        height: 0
        flow: Overlay
        align: Align{x: 0.5 y: 0.5}
        clip_x: false
        clip_y: false
        open: false
        dismissable: true
        destructive: false
        dialog_width: #(DLG.width_px as f64)
        title: ""
        description: ""
        confirm_text: "Confirm"
        cancel_text: "Cancel"

        draw_scrim +: {
            scrim_color: uniform(p.scrim)
            pixel: fn() {
                return Pal.premul(self.scrim_color)
            }
        }

        card := View{
            width: #(DLG.width_px as f64)
            height: Fit
            flow: Down
            padding: #(DLG.padding_px as f64)
            spacing: #(DLG.gap_px as f64)
            show_bg: true
            clip_x: false
            clip_y: false

            draw_bg +: {
                bg_color: uniform(p.popover)
                footer_tint: uniform(p.secondary)
                stroke_color: uniform(p.popover_stroke)
                footer_h: uniform(60.0)
                vertex: fn() {
                    self.vertex_pos = self.clip_and_transform_vertex(
                        self.rect_pos - vec2(16.0, 12.0),
                        self.rect_size + vec2(32.0, 32.0)
                    )
                }
                pixel: fn() {
                    let q = self.pos * (self.rect_size + vec2(32.0, 32.0)) - vec2(16.0, 12.0)
                    let dpi = max(self.draw_pass.dpi_factor, 0.001)
                    let origin = self.rect_pos + self.draw_list.view_shift
                    let lo = floor(origin * dpi + vec2(0.5)) / dpi - origin
                    let hi = floor((origin + self.rect_size) * dpi + vec2(0.5)) / dpi - origin
                    let r = min(#(DLG.radius_px as f32), min(hi.x - lo.x, hi.y - lo.y) * 0.5)
                    let d = abs(q - (lo + hi) * 0.5) - (hi - lo) * 0.5 + vec2(r)
                    let dist = length(max(d, vec2(0.0))) + min(max(d.x, d.y), 0.0) - r

                    let ds = abs(q - vec2(0.0, 5.0) - (lo + hi) * 0.5) - (hi - lo) * 0.5 + vec2(r)
                    let sdist = length(max(ds, vec2(0.0))) + min(max(ds.x, ds.y), 0.0) - r
                    let shadow_a = pow(clamp(1.0 - max(sdist, 0.0) / 14.0, 0.0, 1.0), 2.0) * 0.16

                    let outside = clamp(0.5 - dist * dpi, 0.0, 1.0)
                    let inside = clamp(0.5 - (dist + 1.0) * dpi, 0.0, 1.0)

                    // Official shadcn/ui Base (`base-nova`) DialogFooter:
                    // `-mx-4 -mb-4 rounded-b-xl border-t bg-muted/50 p-4`
                    let has_ft = step(0.5, self.footer_h)
                    let sep_y = floor((origin.y + self.rect_size.y - self.footer_h) * dpi + 0.5) / dpi - origin.y
                    let in_footer = clamp((q.y - (sep_y + 1.0)) * dpi + 0.5, 0.0, 1.0) * has_ft
                    let on_sep = (clamp((q.y - sep_y) * dpi + 0.5, 0.0, 1.0) - in_footer) * has_ft
                    let footer_rgb = mix(self.bg_color.rgb, self.footer_tint.rgb, 0.5)
                    let interior_rgb = mix(self.bg_color.rgb, footer_rgb, in_footer)
                    let base_face = vec4(interior_rgb, 1.0)
                    let sep_col = Pal.premul(self.stroke_color) * on_sep
                    let interior = sep_col + base_face * (1.0 - sep_col.a)

                    let card = interior * inside
                        + Pal.premul(self.stroke_color) * (outside - inside)
                    let shadow = vec4(0.0, 0.0, 0.0, shadow_a) * (1.0 - outside)
                    return card + shadow
                }
            }

            header := View{
                width: Fill
                height: Fit
                flow: Right
                align: Align{x: 0.0 y: 0.0}
                spacing: 12.0
                clip_x: false
                clip_y: false

                heading_col := View{
                    width: Fill
                    height: Fit
                    flow: Down
                    spacing: 8.0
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
                    margin: Inset{top: -8.0 right: -8.0 left: 0.0 bottom: 0.0}
                    draw_bg +: {
                        border_radius: 8.0
                    }
                    a11y_name: "Close dialog"
                    draw_icon.svg: mod.kit.icons.close
                }
            }

            body := View{
                width: Fill
                height: Fit
                margin: Inset{top: -4.0 bottom: -4.0 left: 0.0 right: 0.0}
                padding: Inset{top: 4.0 bottom: 4.0 left: 0.0 right: 0.0}
                flow: Down
                spacing: 12.0
                clip_x: false
                clip_y: true
                scroll_bars: ScrollBars{show_scroll_x: false show_scroll_y: true}
            }

            footer := View{
                width: Fill
                height: Fit
                margin: Inset{top: 0.0 bottom: -20.0 left: -20.0 right: -20.0}
                padding: Inset{top: 14.0 bottom: 14.0 left: 20.0 right: 20.0}
                flow: Right
                align: Align{x: 1.0 y: 0.5}
                spacing: #(DLG.footer_gap_px as f64)
                clip_x: false
                clip_y: false

                cancel_btn := mod.kit.KitButtonOutline{
                    text: "Cancel"
                }
                confirm_btn := mod.kit.KitButton{
                    text: "Confirm"
                }
                confirm_destructive_btn := mod.kit.KitButtonDestructive{
                    text: "Delete"
                    visible: false
                }
            }
        }
    }
}

#[derive(Script, ScriptHook)]
#[repr(C)]
pub struct DrawKitDialogCard {
    #[deref]
    draw_super: DrawQuad,
}

#[derive(Script, WidgetRef, WidgetSet, WidgetRegister)]
pub struct KitDialog {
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
    #[live(false)]
    pub destructive: bool,
    #[live(420.0)]
    pub dialog_width: f64,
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
    dialog_area: Area,
    #[rust]
    seeded: bool,
    #[rust]
    is_open: bool,
    #[rust]
    runtime_dismissable: bool,
    #[rust]
    runtime_destructive: bool,
    #[rust]
    runtime_dialog_width: f64,
    #[rust]
    locked: bool,
    #[rust]
    wants_initial_focus: bool,
    #[rust]
    opener: CapturedOpener,
    #[rust]
    cancel_scope: Option<CancelScope>,
    #[rust]
    press_started_on_card: bool,
    #[rust]
    last_pass_id: Option<DrawPassId>,
    #[rust]
    alive_token: Option<std::rc::Rc<std::cell::Cell<bool>>>,
    #[rust]
    last_has_footer: Option<bool>,
}

impl ScriptHook for KitDialog {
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
        self.view.walk = Walk::empty();
        let cx = vm.cx_mut();
        if !self.seeded && !apply.is_reload() {
            self.seeded = true;
            self.runtime_dismissable = self.dismissable;
            self.runtime_destructive = self.destructive;
            self.runtime_dialog_width = self.dialog_width;
            if self.open {
                self.open_internal(cx, false);
            } else {
                self.view.widget(cx, ids!(card)).set_visible(cx, false);
                self.dialog_area = Area::Empty;
            }
        } else if apply.is_reload() {
            self.last_has_footer = None;
            self.open = self.is_open;
            self.dismissable = self.runtime_dismissable;
            self.destructive = self.runtime_destructive;
            self.dialog_width = self.runtime_dialog_width;
            self.view
                .widget(cx, ids!(card))
                .set_visible(cx, self.is_open);
        } else {
            self.open = self.is_open;
            self.runtime_dismissable = self.dismissable;
            self.runtime_destructive = self.destructive;
            self.runtime_dialog_width = self.dialog_width;
        }
        if let Some(dl) = &self.draw_list {
            dl.redraw(cx);
        }
    }
}

impl Drop for KitDialog {
    fn drop(&mut self) {
        if let Some(tok) = &self.alive_token {
            tok.set(false);
        }
        self.locked = false;
        self.cancel_scope = None;
    }
}

impl WidgetNode for KitDialog {
    fn widget_uid(&self) -> WidgetUid {
        self.view.widget_uid()
    }

    fn walk(&mut self, _cx: &mut Cx) -> Walk {
        Walk::empty()
    }

    fn area(&self) -> Area {
        if self.is_open {
            self.dialog_area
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
        self.view.set_visible(cx, visible)
    }

    fn redraw(&mut self, cx: &mut Cx) {
        if let Some(dl) = &self.draw_list {
            dl.redraw(cx);
        }
        self.view.redraw(cx)
    }

    fn set_scroll_pos(&mut self, cx: &mut Cx, v: Vec2d) {
        self.view.set_scroll_pos(cx, v)
    }

    fn children(&self, visit: &mut dyn FnMut(LiveId, WidgetRef)) {
        self.view.children(visit)
    }

    fn search_scope(&self) -> bool {
        self.view.search_scope()
    }

    fn find_widgets_from_point(&self, cx: &Cx, point: DVec2, found: &mut dyn FnMut(&WidgetRef)) {
        self.view.find_widgets_from_point(cx, point, found)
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
        self.view.selection_clear()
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

impl KitDialog {
    pub fn is_open(&self) -> bool {
        self.is_open
    }

    pub fn active_selection_region(
        &self,
        cx: &mut Cx,
    ) -> Option<crate::selection::SelectableRegionSpec> {
        if !self.is_open {
            return None;
        }
        let card = self.view.widget(cx, ids!(card));
        let body = self.card_direct_child(cx, live_id!(body));
        Some(crate::selection::SelectableRegionSpec::overlay(
            card,
            (!body.is_empty()).then_some(body),
            Some(self.draw_scrim.area()),
            None,
            true,
        ))
    }

    pub fn set_dismissable(&mut self, cx: &mut Cx, dismissable: bool) {
        self.runtime_dismissable = dismissable;
        if self.dismissable != dismissable {
            self.dismissable = dismissable;
            if let Some(dl) = &self.draw_list {
                dl.redraw(cx);
            }
        }
    }

    pub fn set_destructive(&mut self, cx: &mut Cx, destructive: bool) {
        self.runtime_destructive = destructive;
        if self.destructive != destructive {
            self.destructive = destructive;
            if let Some(dl) = &self.draw_list {
                dl.redraw(cx);
            }
        }
    }

    pub fn open(&mut self, cx: &mut Cx) {
        self.open_internal(cx, true);
    }

    fn open_internal(&mut self, cx: &mut Cx, emit_action: bool) {
        let pre = (!self.is_open).then(|| CapturedOpener::capture(cx));
        self.open_with_captured(cx, emit_action, pre);
    }

    fn open_with_captured(
        &mut self,
        cx: &mut Cx,
        emit_action: bool,
        captured: Option<CapturedOpener>,
    ) {
        // Idempotent when already open: never overwrite `opener` or steal inner focus.
        if self.is_open {
            return;
        }
        if KitHost::has_open_menu_in_pass(cx, self.last_pass_id) {
            KitHost::close_any_menu_in_pass(cx, self.last_pass_id, false, false);
        }
        #[cfg(feature = "pickers")]
        super::host::popup_controller::supersede_active_popups_in_pass(self.last_pass_id);
        self.opener = captured.unwrap_or_else(|| CapturedOpener::capture(cx));

        self.is_open = true;
        self.open = true;
        self.view.widget(cx, ids!(card)).set_visible(cx, true);
        self.card_direct_child(cx, live_id!(body))
            .set_scroll_pos(cx, dvec2(0.0, 0.0));
        self.wants_initial_focus = true;
        self.press_started_on_card = false;
        self.cancel_scope = Some(cx.begin_cancel_scope());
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
        if emit_action {
            cx.widget_action(self.widget_uid(), KitDialogAction::Opened);
        }
        if let Some(dl) = &self.draw_list {
            dl.redraw(cx);
        }
        self.draw_scrim.redraw(cx);
        cx.redraw_all();
    }

    pub fn close(&mut self, cx: &mut Cx) {
        self.close_with_action(cx, None);
    }

    fn close_with_action(&mut self, cx: &mut Cx, action: Option<KitDialogAction>) {
        if !self.is_open {
            return;
        }
        if KitHost::has_open_menu_in_pass(cx, self.last_pass_id) {
            KitHost::close_any_menu_in_pass(cx, self.last_pass_id, false, false);
        }
        #[cfg(feature = "pickers")]
        super::host::popup_controller::supersede_active_popups_in_pass(self.last_pass_id);
        self.is_open = false;
        self.open = false;
        if let Some(tok) = &self.alive_token {
            tok.set(false);
        }
        self.wants_initial_focus = false;
        self.press_started_on_card = false;
        let card_w = self.view.widget(cx, ids!(card));
        let card_area = card_w.area();
        card_w.set_visible(cx, false);
        self.dialog_area = Area::Empty;
        if let Some(scope) = self.cancel_scope.take() {
            cx.end_cancel_scope(scope);
        }
        KitHost::unregister_open_dialog(cx, self.last_pass_id, self.widget_uid());

        if !card_area.is_empty() {
            cx.unblock_scrolling_within_area(card_area);
        }
        if let Some(dl) = &self.draw_list {
            CxDraw::set_nav_trap(cx, dl.id(), false);
            dl.redraw(cx);
        }
        if std::mem::take(&mut self.locked) {
            cx.sweep_unlock(self.draw_scrim.area());
        }
        self.draw_scrim.redraw(cx);

        let mut opener = std::mem::take(&mut self.opener);
        opener.restore(cx);

        if let Some(act) = action {
            cx.widget_action(self.widget_uid(), act);
        }
        cx.redraw_all();
    }

    pub fn confirmed(&self, actions: &Actions) -> bool {
        actions
            .find_widget_action(self.widget_uid())
            .is_some_and(|wa| matches!(wa.cast::<KitDialogAction>(), KitDialogAction::Confirmed))
    }

    pub fn cancelled(&self, actions: &Actions) -> bool {
        actions
            .find_widget_action(self.widget_uid())
            .is_some_and(|wa| matches!(wa.cast::<KitDialogAction>(), KitDialogAction::Cancelled))
    }

    pub fn dismissed(&self, actions: &Actions) -> bool {
        actions
            .find_widget_action(self.widget_uid())
            .is_some_and(|wa| matches!(wa.cast::<KitDialogAction>(), KitDialogAction::Dismissed))
    }

    fn take_lock(&mut self, cx: &mut Cx) {
        let area = self.draw_scrim.area();
        if self.is_open && !self.locked && area.is_valid(cx) {
            cx.sweep_lock(area);
            self.locked = true;
        }
    }

    fn lift_lock(&mut self, cx: &mut Cx) -> Option<Vec<Area>> {
        lift_sweep_lock_for_area(cx, self.draw_scrim.area(), &mut self.locked)
    }

    fn restore_lock(&mut self, cx: &mut Cx, lifted: Option<Vec<Area>>) {
        restore_sweep_lock_for_area(cx, self.draw_scrim.area(), self.is_open, lifted);
    }

    fn card_direct_child(&self, cx: &mut Cx, target: LiveId) -> WidgetRef {
        let card = self.view.widget(cx, ids!(card));
        let mut found = WidgetRef::empty();
        card.children(&mut |id, child| {
            if id == target && found.is_empty() {
                found = child;
            }
        });
        found
    }

    fn sync_chrome(&self, cx: &mut Cx) {
        let header_w = self.card_direct_child(cx, live_id!(header));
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

        let close_btn = header_w.widget(cx, ids!(close_btn));
        close_btn.set_visible(cx, self.dismissable);

        let has_cancel = !self.cancel_text.is_empty();
        let has_confirm = !self.confirm_text.is_empty();
        let footer_w = self.card_direct_child(cx, live_id!(footer));
        footer_w.set_visible(cx, has_cancel || has_confirm);

        let cancel_w = footer_w.widget(cx, ids!(cancel_btn));
        cancel_w.set_visible(cx, has_cancel);
        if has_cancel {
            footer_w
                .button(cx, ids!(cancel_btn))
                .set_text(cx, &self.cancel_text);
        }

        let confirm_w = footer_w.widget(cx, ids!(confirm_btn));
        let danger_w = footer_w.widget(cx, ids!(confirm_destructive_btn));
        confirm_w.set_visible(cx, has_confirm && !self.destructive);
        danger_w.set_visible(cx, has_confirm && self.destructive);
        if has_confirm {
            if self.destructive {
                footer_w
                    .button(cx, ids!(confirm_destructive_btn))
                    .set_text(cx, &self.confirm_text);
            } else {
                footer_w
                    .button(cx, ids!(confirm_btn))
                    .set_text(cx, &self.confirm_text);
            }
        }
    }

    fn first_registered_dialog_stop(&self, cx: &mut Cx, draw_list_id: DrawListId) -> Option<Area> {
        let body = self.card_direct_child(cx, live_id!(body));
        let footer = self.card_direct_child(cx, live_id!(footer));
        let header = self.card_direct_child(cx, live_id!(header));
        first_registered_nav_stop_in(cx, draw_list_id, &[&body, &footer, &header])
    }
}

impl Widget for KitDialog {
    fn semantics(&self, _cx: &Cx, node: &mut a11y_tree::Node) {
        node.role = a11y_tree::Role::Dialog;
        makepad_platform::a11y::set_string(&mut node.name, &self.title);
        if !self.description.is_empty() {
            makepad_platform::a11y::set_string(&mut node.description, &self.description);
        }
        node.states.set(a11y_tree::States::MODAL, true);
        node.states.set(a11y_tree::States::HIDDEN, !self.is_open);
    }

    fn handle_event(&mut self, cx: &mut Cx, event: &Event, scope: &mut Scope) {
        if !self.is_open {
            return;
        }

        let card = self.view.widget(cx, ids!(card));

        // Layered Escape:
        // 1. Yield to `KitHost` if a `KitSelect` popup menu is open (or consumed this Escape).
        // 2. Yield to a focused `KitTextInput` inside `card` if it has an active IME preedit.
        // 3. Only the topmost open `KitDialog` in this window claims `Escape` (even when
        //    `dismissable: false`, so an underlying dismissable dialog never closes behind it!).
        if let Event::KeyDown(key) = event {
            if key.key_code == KeyCode::Escape
                && !key.is_repeat
                && crate::navigation::window_receives_keys(cx, self.last_pass_id)
                && !KitHost::menu_blocks_dialog_escape(cx, self.last_pass_id)
                && !has_composing_or_dragging_in(cx, &card)
                && KitHost::is_topmost_dialog(cx, self.last_pass_id, self.widget_uid())
            {
                if KitHost::claim_dialog_escape(cx, self.last_pass_id) {
                    let _ = claim_escape(cx);
                    if self.dismissable {
                        self.close_with_action(cx, Some(KitDialogAction::Dismissed));
                    }
                }
                return;
            }
        }

        let lifted = self.lift_lock(cx);

        let inner_actions = cx.capture_actions(|cx| {
            card.handle_event(cx, event, scope);
        });

        let header_w = self.card_direct_child(cx, live_id!(header));
        let footer_w = self.card_direct_child(cx, live_id!(footer));
        let close_clicked =
            self.dismissable && header_w.button(cx, ids!(close_btn)).clicked(&inner_actions);
        let cancel_clicked = !self.cancel_text.is_empty()
            && footer_w
                .button(cx, ids!(cancel_btn))
                .clicked(&inner_actions);
        let confirm_clicked = !self.confirm_text.is_empty()
            && (footer_w
                .button(cx, ids!(confirm_btn))
                .clicked(&inner_actions)
                || footer_w
                    .button(cx, ids!(confirm_destructive_btn))
                    .clicked(&inner_actions));

        cx.extend_actions(inner_actions);

        if close_clicked {
            self.restore_lock(cx, lifted);
            self.close_with_action(cx, Some(KitDialogAction::Dismissed));
            return;
        }
        if cancel_clicked {
            self.restore_lock(cx, lifted);
            self.close_with_action(cx, Some(KitDialogAction::Cancelled));
            return;
        }
        if confirm_clicked {
            self.restore_lock(cx, lifted);
            self.close_with_action(cx, Some(KitDialogAction::Confirmed));
            return;
        }

        let scrim_hit = event.hits(cx, self.draw_scrim.area());
        let card_rect = card.area().rect(cx);
        match scrim_hit {
            Hit::FingerDown(fe) if fe.is_primary_hit() => {
                self.press_started_on_card = card_rect.contains(fe.abs);
            }
            Hit::FingerUp(fe)
                if fe.is_primary_hit()
                    && !fe.cancelled
                    && self.dismissable
                    && !KitHost::has_open_menu_in_pass(cx, self.last_pass_id) =>
            {
                let on_card = self.press_started_on_card || card_rect.contains(fe.abs);
                self.press_started_on_card = false;
                if !on_card {
                    self.restore_lock(cx, lifted);
                    self.close_with_action(cx, Some(KitDialogAction::Dismissed));
                    return;
                }
            }
            _ => {}
        }

        self.restore_lock(cx, lifted);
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

        // Only trap Tab in the topmost open dialog of this window so stacked modals focus the front one.
        let trap_here =
            self.is_open && KitHost::is_topmost_dialog(cx.cx, pass_id, self.widget_uid());
        CxDraw::set_nav_trap(cx, draw_list_id, trap_here);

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

        if cx.has_overlay() {
            draw_list.begin_popup_overlay(cx);
        } else {
            draw_list.begin_always(cx);
        }
        cx.begin_root_turtle(pass_size, self.view.layout);

        if self.is_open {
            self.sync_chrome(cx.cx);
            let has_footer = !self.cancel_text.is_empty() || !self.confirm_text.is_empty();
            if self.last_has_footer != Some(has_footer) {
                self.last_has_footer = Some(has_footer);
                let fh: f64 = if has_footer { 60.0 } else { 0.0 };
                let mut card_for_ft = self.view.widget(cx.cx, ids!(card));
                cx.cx.with_vm(|vm| {
                    script_apply_eval!(vm, card_for_ft, {
                        draw_bg +: { footer_h: #(fh) }
                    });
                });
            }

            let clamped_w = (pass_size.x - 2.0 * DLG.viewport_margin_px as f64)
                .max(200.0)
                .min(self.dialog_width);
            let max_card_h = (pass_size.y - 2.0 * DLG.viewport_margin_px as f64).max(160.0);
            let max_body_h = (max_card_h - 140.0).max(56.0);

            let body = self.card_direct_child(cx.cx, live_id!(body));
            if let Some(mut bv) = body.borrow_mut::<View>() {
                bv.walk.height = Size::Fit {
                    min: None,
                    max: Some(FitBound::Abs(max_body_h)),
                };
            }

            let card = self.view.widget(cx.cx, ids!(card));
            if let Some(mut v) = card.borrow_mut::<View>() {
                v.walk.width = Size::Fixed(clamped_w);
            }

            self.draw_scrim.begin(cx, Walk::fill(), self.view.layout);
            card.draw_all(cx, scope);
            self.draw_scrim.end(cx);
        } else {
            self.dialog_area = Area::Empty;
        }

        cx.end_pass_sized_turtle();
        draw_list.end(cx);
        self.draw_list = Some(draw_list);

        if self.is_open {
            let card_area = self.view.widget(cx.cx, ids!(card)).area();
            self.dialog_area = card_area;
            if !card_area.is_empty() {
                cx.block_scrolling_except_within(card_area);
            }
            self.take_lock(cx.cx);
            if self.wants_initial_focus {
                self.wants_initial_focus = false;
                let target = self
                    .first_registered_dialog_stop(cx.cx, draw_list_id)
                    .unwrap_or(Area::Empty);
                cx.set_key_focus(target);
            }
        }

        DrawStep::done()
    }
}

impl KitDialogRef {
    pub fn is_open(&self) -> bool {
        self.borrow().is_some_and(|d| d.is_open())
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

    pub fn set_dismissable(&self, cx: &mut Cx, dismissable: bool) {
        if let Some(mut d) = self.borrow_mut() {
            d.set_dismissable(cx, dismissable);
        }
    }

    pub fn set_destructive(&self, cx: &mut Cx, destructive: bool) {
        if let Some(mut d) = self.borrow_mut() {
            d.set_destructive(cx, destructive);
        }
    }

    pub fn confirmed(&self, actions: &Actions) -> bool {
        self.borrow().is_some_and(|d| d.confirmed(actions))
    }

    pub fn cancelled(&self, actions: &Actions) -> bool {
        self.borrow().is_some_and(|d| d.cancelled(actions))
    }

    pub fn dismissed(&self, actions: &Actions) -> bool {
        self.borrow().is_some_and(|d| d.dismissed(actions))
    }
}
