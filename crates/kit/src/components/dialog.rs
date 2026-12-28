//! Modal dialog (`KitDialog`) aligned with shadcn/ui Base Dialog.
//!
//! Occupies zero layout footprint in the parent view (`Walk::empty()`), draws
//! in `OverlayTier::Popup` below `KitHost`'s menu and tooltip layers, traps
//! `Tab` / `Shift+Tab` inside the modal (`CxDraw::set_nav_trap`), yields the
//! first `Escape` to any open `KitSelect` popup menu before dismissing on the
//! next `Escape`, restores focus to the trigger control via refreshed areas,
//! and blocks background pointer hits without click-through on close.
use crate::{
    components::host::{refresh_area_after_redraws, KitHost},
    makepad_widgets::*,
    navigation,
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
                stroke_color: uniform(p.popover_stroke)
                vertex: fn() {
                    self.vertex_pos = self.clip_and_transform_vertex(
                        self.rect_pos - vec2(14.0, 10.0),
                        self.rect_size + vec2(28.0, 28.0)
                    )
                }
                pixel: fn() {
                    let q = self.pos * (self.rect_size + vec2(28.0, 28.0)) - vec2(14.0, 10.0)
                    let dpi = max(self.draw_pass.dpi_factor, 0.001)
                    let origin = self.rect_pos + self.draw_list.view_shift
                    let lo = floor(origin * dpi + vec2(0.5)) / dpi - origin
                    let hi = floor((origin + self.rect_size) * dpi + vec2(0.5)) / dpi - origin
                    let r = min(#(DLG.radius_px as f32), min(hi.x - lo.x, hi.y - lo.y) * 0.5)
                    let d = abs(q - (lo + hi) * 0.5) - (hi - lo) * 0.5 + vec2(r)
                    let dist = length(max(d, vec2(0.0))) + min(max(d.x, d.y), 0.0) - r

                    let ds = abs(q - vec2(0.0, 4.0) - (lo + hi) * 0.5) - (hi - lo) * 0.5 + vec2(r)
                    let sdist = length(max(ds, vec2(0.0))) + min(max(ds.x, ds.y), 0.0) - r
                    let shadow_a = pow(clamp(1.0 - max(sdist, 0.0) / 12.0, 0.0, 1.0), 2.0) * 0.18

                    let outside = clamp(0.5 - dist * dpi, 0.0, 1.0)
                    let inside = clamp(0.5 - (dist + 1.0) * dpi, 0.0, 1.0)
                    let card = Pal.premul(self.bg_color) * inside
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
                    spacing: 6.0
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
                    a11y_name: "Close dialog"
                    draw_icon.svg: mod.kit.icons.close
                }
            }

            body := View{
                width: Fill
                height: Fit
                flow: Down
                spacing: 12.0
                clip_x: false
                clip_y: false
            }

            footer := View{
                width: Fill
                height: Fit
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

#[derive(Script, Widget)]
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
    seeded: bool,
    #[rust]
    is_open: bool,
    #[rust]
    locked: bool,
    #[rust]
    wants_initial_focus: bool,
    #[rust]
    opener_focus: Area,
    #[rust]
    opener_focus_from_user: bool,
    #[rust]
    cancel_scope: Option<CancelScope>,
    #[rust]
    press_started_on_card: bool,
}

impl ScriptHook for KitDialog {
    fn on_after_new(&mut self, vm: &mut ScriptVm) {
        self.draw_list = Some(DrawList2d::script_new(vm));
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
            if self.open {
                self.open_internal(cx, false);
            } else {
                self.view.widget(cx, ids!(card)).set_visible(cx, false);
            }
        } else {
            self.open = self.is_open;
            self.view
                .widget(cx, ids!(card))
                .set_visible(cx, self.is_open);
        }
        if let Some(dl) = &self.draw_list {
            dl.redraw(cx);
        }
    }
}

impl Drop for KitDialog {
    fn drop(&mut self) {
        self.locked = false;
        self.cancel_scope = None;
    }
}

impl KitDialog {
    pub fn is_open(&self) -> bool {
        self.is_open
    }

    pub fn open(&mut self, cx: &mut Cx) {
        self.open_internal(cx, true);
    }

    fn open_internal(&mut self, cx: &mut Cx, emit_action: bool) {
        if !self.is_open {
            let current = cx.key_focus();
            self.opener_focus = if !current.is_empty() {
                current
            } else {
                cx.next_key_focus()
            };
            self.opener_focus_from_user = cx.has_key_focus_from_user(self.opener_focus);
        }
        self.is_open = true;
        self.open = true;
        self.view.widget(cx, ids!(card)).set_visible(cx, true);
        self.wants_initial_focus = true;
        self.press_started_on_card = false;
        self.cancel_scope = Some(cx.begin_cancel_scope());
        KitHost::register_open_dialog(cx, self.widget_uid());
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
        // Close any popup menu opened from inside this dialog before tearing down.
        if KitHost::has_any_open_menu(cx) {
            KitHost::close_select_menu(cx, None, false);
        }
        self.is_open = false;
        self.open = false;
        self.wants_initial_focus = false;
        self.press_started_on_card = false;
        if let Some(scope) = self.cancel_scope.take() {
            cx.end_cancel_scope(scope);
        }
        KitHost::unregister_open_dialog(cx, self.widget_uid());

        let card_w = self.view.widget(cx, ids!(card));
        let card_area = card_w.area();
        card_w.set_visible(cx, false);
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

        let restore = refresh_area_after_redraws(cx, std::mem::take(&mut self.opener_focus));
        if !restore.is_empty() {
            if self.opener_focus_from_user {
                cx.restore_key_focus(restore, true);
            } else {
                cx.set_key_focus(restore);
            }
        } else {
            cx.set_key_focus(Area::Empty);
        }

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

    /// Lifts this dialog's sweep lock and locks beneath it while preserving any
    /// locks *above* this dialog (such as `KitHost`'s open `KitSelect` menu lock).
    fn lift_lock(&mut self, cx: &mut Cx) -> Option<Vec<Area>> {
        if !self.locked {
            return None;
        }
        let ours = self.draw_scrim.area();
        let mut above = Vec::new();
        let mut found = false;
        while let Some(top) = cx.sweep_lock_area() {
            if top.draw_list_id() == ours.draw_list_id() {
                cx.sweep_unlock(top);
                found = true;
                break;
            }
            cx.sweep_unlock(top);
            above.push(top);
        }
        let mut lifted = Vec::new();
        if found {
            lifted.push(ours);
            while let Some(top) = cx.sweep_lock_area() {
                cx.sweep_unlock(top);
                lifted.push(top);
            }
        } else {
            self.locked = false;
        }
        for area in above.into_iter().rev() {
            cx.sweep_lock(area);
        }
        found.then_some(lifted)
    }

    fn restore_lock(&mut self, cx: &mut Cx, lifted: Option<Vec<Area>>) {
        let Some(lifted) = lifted else {
            return;
        };
        let mut now = Vec::new();
        while let Some(top) = cx.sweep_lock_area() {
            cx.sweep_unlock(top);
            now.push(top);
        }
        let ours = self.draw_scrim.area();
        for area in lifted.into_iter().rev() {
            if !self.is_open && area.draw_list_id() == ours.draw_list_id() {
                continue;
            }
            cx.sweep_lock(area);
        }
        for area in now.into_iter().rev() {
            cx.sweep_lock(area);
        }
    }

    fn sync_chrome(&self, cx: &mut Cx) {
        self.view
            .label(cx, ids!(title_label))
            .set_text(cx, &self.title);
        let desc = self.view.widget(cx, ids!(description_label));
        desc.set_visible(cx, !self.description.is_empty());
        if !self.description.is_empty() {
            self.view
                .label(cx, ids!(description_label))
                .set_text(cx, &self.description);
        }

        let close_btn = self.view.widget(cx, ids!(close_btn));
        close_btn.set_visible(cx, self.dismissable);

        let has_cancel = !self.cancel_text.is_empty();
        let cancel_w = self.view.widget(cx, ids!(cancel_btn));
        cancel_w.set_visible(cx, has_cancel);
        if has_cancel {
            self.view
                .button(cx, ids!(cancel_btn))
                .set_text(cx, &self.cancel_text);
        }

        let has_confirm = !self.confirm_text.is_empty();
        let confirm_w = self.view.widget(cx, ids!(confirm_btn));
        let danger_w = self.view.widget(cx, ids!(confirm_destructive_btn));
        confirm_w.set_visible(cx, has_confirm && !self.destructive);
        danger_w.set_visible(cx, has_confirm && self.destructive);
        if has_confirm {
            if self.destructive {
                self.view
                    .button(cx, ids!(confirm_destructive_btn))
                    .set_text(cx, &self.confirm_text);
            } else {
                self.view
                    .button(cx, ids!(confirm_btn))
                    .set_text(cx, &self.confirm_text);
            }
        }
    }

    fn find_first_focusable_in(cx: &Cx, subtree: &WidgetRef) -> Option<Area> {
        if !subtree.visible() {
            return None;
        }
        if subtree.is_interactive() && !navigation::is_unavailable_kit(cx, subtree) {
            let area = subtree.area();
            if area.is_valid(cx) {
                return Some(area);
            }
        }
        let mut found = None;
        subtree.children(&mut |_, child| {
            if found.is_none() {
                found = Self::find_first_focusable_in(cx, &child);
            }
        });
        found
    }

    fn first_dialog_focus_target(&self, cx: &Cx) -> Option<Area> {
        let body = self.view.widget(cx, ids!(body));
        let footer = self.view.widget(cx, ids!(footer));
        let header = self.view.widget(cx, ids!(header));
        Self::find_first_focusable_in(cx, &body)
            .or_else(|| Self::find_first_focusable_in(cx, &footer))
            .or_else(|| Self::find_first_focusable_in(cx, &header))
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

        // Layered Escape: if `KitHost` currently has an open `KitSelect` menu (or already
        // consumed this Escape press to close that menu), yield completely to `KitHost`.
        if let Event::KeyDown(key) = event {
            if key.key_code == KeyCode::Escape
                && !key.is_repeat
                && self.dismissable
                && !KitHost::menu_blocks_dialog_escape(cx)
                && KitHost::is_topmost_dialog(cx, self.widget_uid())
            {
                self.close_with_action(cx, Some(KitDialogAction::Dismissed));
                return;
            }
        }

        let lifted = self.lift_lock(cx);

        let card = self.view.widget(cx, ids!(card));
        let inner_actions = cx.capture_actions(|cx| {
            card.handle_event(cx, event, scope);
        });

        let close_clicked = self.dismissable
            && self
                .view
                .button(cx, ids!(close_btn))
                .clicked(&inner_actions);
        let cancel_clicked = !self.cancel_text.is_empty()
            && self
                .view
                .button(cx, ids!(cancel_btn))
                .clicked(&inner_actions);
        let confirm_clicked = !self.confirm_text.is_empty()
            && (self
                .view
                .button(cx, ids!(confirm_btn))
                .clicked(&inner_actions)
                || self
                    .view
                    .button(cx, ids!(confirm_destructive_btn))
                    .clicked(&inner_actions));

        // Re-emit inner actions so callers observing custom body/footer widgets receive them.
        for act in inner_actions {
            cx.action(act);
        }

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
                    && !KitHost::has_any_open_menu(cx) =>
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

        CxDraw::set_nav_trap(cx, draw_list.id(), self.is_open);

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
            self.opener_focus = refresh_area_after_redraws(cx.cx, self.opener_focus);

            let clamped_w = (pass_size.x - 2.0 * DLG.viewport_margin_px as f64)
                .max(200.0)
                .min(self.dialog_width);
            let card = self.view.widget(cx.cx, ids!(card));
            if let Some(mut v) = card.borrow_mut::<View>() {
                v.walk.width = Size::Fixed(clamped_w);
            }

            self.draw_scrim.begin(cx, Walk::fill(), self.view.layout);
            card.draw_all(cx, scope);
            self.draw_scrim.end(cx);
        }

        cx.end_pass_sized_turtle();
        draw_list.end(cx);
        self.draw_list = Some(draw_list);

        if self.is_open {
            let card_area = self.view.widget(cx.cx, ids!(card)).area();
            if !card_area.is_empty() {
                cx.block_scrolling_except_within(card_area);
            }
            self.take_lock(cx.cx);
            if self.wants_initial_focus {
                self.wants_initial_focus = false;
                if let Some(target) = self.first_dialog_focus_target(cx.cx) {
                    cx.set_key_focus(target);
                } else if !card_area.is_empty() {
                    cx.set_key_focus(card_area);
                }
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
        if let Some(mut d) = self.borrow_mut() {
            d.open(cx);
        }
    }

    pub fn close(&self, cx: &mut Cx) {
        if let Some(mut d) = self.borrow_mut() {
            d.close(cx);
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
