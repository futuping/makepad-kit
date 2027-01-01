//! Extended `shadcn/ui Base` overlays (`features = ["overlays"]`):
//! - `KitAlertDialog` (`KitAlertDialog`, `KitAlertDialogDestructive`, `KitAlertDialogAction`):
//!   interruptive confirmation modal that strictly blocks backdrop click-away dismissal,
//!   omits the top-right `×` close button, focuses `Cancel` first on open so destructive
//!   actions cannot be triggered accidentally, traps `Tab`, unwinds on `Escape` -> `Cancelled`,
//!   and restores opener focus via `CapturedOpener`.
//! - `KitDropdownMenu` (`KitDropdownMenu`, `KitDropdownMenuAction`, `DropdownMenuEntry`,
//!   `DropdownMenuItemKind`): anchored button-triggered command menu with headers, separators,
//!   shortcut hints, destructive items, checkable `Checkbox` items (`✓`), and mutually
//!   exclusive `Radio` group items (`•`), rendered in `OverlayTier::Popup` with `sweep_lock`
//!   and 4-corner viewport edge flip.
//! - `KitHoverCard` (`KitHoverCard`, `KitHoverCardAction`): non-modal rich profile/preview
//!   card with hover-intent open/close grace timers so the pointer can cross from the trigger
//!   onto the floating card without closing.

use crate::{
    components::{
        code_block::DrawKitEuclideanBox,
        dialog::DrawKitDialogCard,
        host::{
            first_registered_nav_stop_in, has_composing_or_dragging_in, lift_sweep_lock_for_area,
            place_anchored_overlay, resolved_area_rect, restore_sweep_lock_for_area,
            CapturedOpener, DrawKitPopupSurface, KitHost,
        },
    },
    makepad_widgets::{
        makepad_draw::DrawSvg,
        makepad_platform::a11y as platform_a11y,
        overlay_place::{claim_escape, PlaceAlign, Placement, Side},
        *,
    },
    navigation,
};
use makepad_kit_model::{avatar_initials, DialogMetrics};
use std::{cell::Cell, rc::Rc};

const DLG: DialogMetrics = DialogMetrics::DEFAULT;

// ============================================================================
// Actions & Menu Model
// ============================================================================

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum KitAlertDialogAction {
    #[default]
    None,
    Opened,
    Confirmed,
    Cancelled,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DropdownMenuItemKind {
    Header,
    Separator,
    Action { destructive: bool },
    Checkbox { checked: bool },
    Radio { group: String, selected: bool },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DropdownMenuEntry {
    pub id: String,
    pub label: String,
    pub shortcut: String,
    pub enabled: bool,
    pub kind: DropdownMenuItemKind,
}

impl DropdownMenuEntry {
    pub fn header(label: impl Into<String>) -> Self {
        Self {
            id: String::new(),
            label: label.into(),
            shortcut: String::new(),
            enabled: false,
            kind: DropdownMenuItemKind::Header,
        }
    }

    pub fn separator() -> Self {
        Self {
            id: String::new(),
            label: String::new(),
            shortcut: String::new(),
            enabled: false,
            kind: DropdownMenuItemKind::Separator,
        }
    }

    pub fn action(
        id: impl Into<String>,
        label: impl Into<String>,
        shortcut: impl Into<String>,
        destructive: bool,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            shortcut: shortcut.into(),
            enabled: true,
            kind: DropdownMenuItemKind::Action { destructive },
        }
    }

    pub fn checkbox(id: impl Into<String>, label: impl Into<String>, checked: bool) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            shortcut: String::new(),
            enabled: true,
            kind: DropdownMenuItemKind::Checkbox { checked },
        }
    }

    pub fn radio(
        id: impl Into<String>,
        group: impl Into<String>,
        label: impl Into<String>,
        selected: bool,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            shortcut: String::new(),
            enabled: true,
            kind: DropdownMenuItemKind::Radio {
                group: group.into(),
                selected,
            },
        }
    }

    pub fn is_selectable(&self) -> bool {
        self.enabled
            && !matches!(
                self.kind,
                DropdownMenuItemKind::Header | DropdownMenuItemKind::Separator
            )
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum KitDropdownMenuAction {
    #[default]
    None,
    Opened,
    Invoked(String),
    Toggled {
        id: String,
        checked: bool,
    },
    RadioChanged {
        group: String,
        id: String,
    },
    Closed,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum KitHoverCardAction {
    #[default]
    None,
    Opened,
    Closed,
}

// ============================================================================
// DSL Templates
// ============================================================================

script_mod! {
    use mod.prelude.widgets_internal.*
    use mod.widgets.*
    let p = mod.kit.palette

    // ---- 1. KitAlertDialog ----
    mod.kit.KitAlertDialogBase = #(KitAlertDialog::register_widget(vm))
    mod.kit.KitAlertDialog = set_type_default() do mod.kit.KitAlertDialogBase{
        width: 0
        height: 0
        flow: Overlay
        align: Align{ x: 0.5, y: 0.5 }
        clip_x: false
        clip_y: false
        open: false
        destructive: false
        dialog_width: #(DLG.width_px as f64)
        title: "Are you absolutely sure?"
        description: "This action requires explicit confirmation. Clicking outside the card will never dismiss an AlertDialog."
        action_text: "Continue"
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

                    let sep_y = floor((origin.y + self.rect_size.y - self.footer_h) * dpi + 0.5) / dpi - origin.y
                    let in_footer = clamp((q.y - (sep_y + 1.0)) * dpi + 0.5, 0.0, 1.0)
                    let on_sep = clamp((q.y - sep_y) * dpi + 0.5, 0.0, 1.0) - in_footer
                    let footer_rgb = mix(self.bg_color.rgb, self.footer_tint.rgb, 0.5)
                    let interior_rgb = mix(self.bg_color.rgb, footer_rgb, in_footer)
                    let base_face = vec4(interior_rgb, 1.0)
                    let sep_col = Pal.premul(self.stroke_color) * on_sep
                    let interior = sep_col + base_face * (1.0 - sep_col.a)

                    let card = interior * inside + Pal.premul(self.stroke_color) * (outside - inside)
                    let shadow = vec4(0.0, 0.0, 0.0, shadow_a) * (1.0 - outside)
                    return card + shadow
                }
            }

            header := View{
                width: Fill
                height: Fit
                flow: Down
                spacing: 8.0
                clip_x: false
                clip_y: false

                title_label := mod.kit.KitLabelTitle{
                    width: Fill
                    height: Fit
                }
                description_label := mod.kit.KitLabelMuted{
                    width: Fill
                    height: Fit
                    draw_text +: {
                        text_style +: { line_spacing: 1.38 }
                    }
                }
            }

            footer := View{
                width: Fill
                height: Fit
                margin: Inset{ top: 0.0, bottom: -20.0, left: -20.0, right: -20.0 }
                padding: Inset{ top: 14.0, bottom: 14.0, left: 20.0, right: 20.0 }
                flow: Right
                align: Align{ x: 1.0, y: 0.5 }
                spacing: #(DLG.footer_gap_px as f64)
                clip_x: false
                clip_y: false

                cancel_btn := mod.kit.KitButtonOutline{ text: "Cancel" }
                action_btn := mod.kit.KitButton{ text: "Continue" }
                action_destructive_btn := mod.kit.KitButtonDestructive{
                    visible: false
                    text: "Delete"
                }
            }
        }
    }

    mod.kit.KitAlertDialogDestructive = mod.kit.KitAlertDialog{
        destructive: true
        action_text: "Delete account"
    }

    // ---- 2. KitDropdownMenu ----
    mod.kit.KitDropdownMenuBase = #(KitDropdownMenu::register_widget(vm))
    mod.kit.KitDropdownMenu = set_type_default() do mod.kit.KitDropdownMenuBase{
        width: Fit
        height: 34.0
        clip_x: false
        clip_y: false
        padding: Inset{ left: 12.0, right: 10.0, top: 0.0, bottom: 0.0 }
        align: Align{ x: 0.0, y: 0.5 }
        spacing: 8.0
        enabled: true
        text: "Open Menu"
        menu_width: 224.0
        bg_trigger: p.outline
        bg_trigger_hover: p.outline_hover
        stroke_trigger: p.outline_stroke
        row_hover_bg: p.ghost_hover
        sep_color: p.separator
        fg_color: p.foreground
        muted_color: p.muted
        danger_color: p.destructive_ink
        danger_hover_bg: p.destructive
        ring_color: p.halo

        draw_trigger +: {
            color: p.outline
            border_color: p.outline_stroke
            border_size: 1.0
            border_radius: 9.0
            top_stage_mode: 0.0
        }
        draw_halo +: {
            color: #0000
            border_color: p.halo
            border_size: 3.0
            border_radius: 12.0
            top_stage_mode: 0.0
        }
        draw_backdrop +: {
            pixel: fn() { return vec4(0.0, 0.0, 0.0, 0.0) }
        }
        draw_popup: mod.kit.DrawKitPopupCard{
            radius: 10.0
        }
        draw_row +: {
            color: #0000
            border_color: #0000
            border_size: 0.0
            border_radius: 6.0
            top_stage_mode: 0.0
        }
        draw_sep +: {
            color: p.separator
        }
        draw_chevron +: {
            svg: mod.kit.icons.chevron_down
            color: p.muted
        }
        draw_check +: {
            svg: mod.kit.icons.check
            color: p.foreground
        }
        draw_trigger_text +: {
            color: p.foreground
            text_style: mod.kit.medium{ font_size: 10.5, line_spacing: 1.0 }
        }
        draw_header_text +: {
            color: p.muted
            text_style: mod.kit.semibold{ font_size: 9.0, line_spacing: 1.0 }
        }
        draw_item_text +: {
            color: p.foreground
            text_style: mod.kit.regular{ font_size: 10.25, line_spacing: 1.0 }
        }
        draw_shortcut_text +: {
            color: p.muted
            text_style: mod.kit.mono{ font_size: 9.0, line_spacing: 1.0 }
        }
    }

    // ---- 3. KitHoverCard ----
    mod.kit.KitHoverCardBase = #(KitHoverCard::register_widget(vm))
    mod.kit.KitHoverCard = set_type_default() do mod.kit.KitHoverCardBase{
        width: Fit
        height: 28.0
        clip_x: false
        clip_y: false
        padding: Inset{ left: 6.0, right: 6.0, top: 2.0, bottom: 2.0 }
        align: Align{ x: 0.5, y: 0.5 }
        open: false
        trigger_text: "@makepad-kit"
        card_title: "makepad-kit"
        card_handle: "@makepad-kit · Base UI"
        card_bio: "GPU-accelerated Rust + WebGL2 component system aligned with shadcn/ui Base metrics and semantic tokens."
        card_meta: "Joined December 2026 · MIT / Apache-2.0"
        card_width: 320.0
        fg_color: p.foreground
        muted_color: p.muted
        ring_color: p.halo

        draw_trigger +: {
            color: #0000
            border_color: #0000
            border_size: 0.0
            border_radius: 6.0
            top_stage_mode: 0.0
        }
        draw_underline +: {
            color: p.foreground
        }
        draw_popup: mod.kit.DrawKitPopupCard{
            radius: 12.0
        }
        draw_avatar +: {
            color: p.secondary
            border_color: p.outline_stroke
            border_size: 1.0
            border_radius: 19.0
            top_stage_mode: 0.0
        }
        draw_selection +: {
            draw_call_group: @selection
            color: p.selection
        }
        draw_trigger_text +: {
            color: p.foreground
            text_style: mod.kit.semibold{ font_size: 10.5, line_spacing: 1.0 }
        }
        draw_avatar_text +: {
            color: p.foreground
            text_style: mod.kit.semibold{ font_size: 10.0, line_spacing: 1.0 }
        }
        draw_title_text +: {
            color: p.foreground
            text_style: mod.kit.semibold{ font_size: 10.5, line_spacing: 1.15 }
        }
        draw_bio_text +: {
            color: p.foreground
            text_style: mod.kit.regular{ font_size: 9.75, line_spacing: 1.35 }
        }
        draw_meta_text +: {
            color: p.muted
            text_style: mod.kit.regular{ font_size: 9.0, line_spacing: 1.2 }
        }
    }
}

// ============================================================================
// 1. KitAlertDialog
// ============================================================================

#[derive(Script, WidgetRef, WidgetSet, WidgetRegister)]
pub struct KitAlertDialog {
    #[source]
    source: ScriptObjectRef,
    #[deref]
    view: View,
    #[live]
    draw_scrim: DrawQuad,
    #[live(false)]
    pub open: bool,
    #[live(false)]
    pub destructive: bool,
    #[live(420.0)]
    pub dialog_width: f64,
    #[live]
    pub title: String,
    #[live]
    pub description: String,
    #[live]
    pub action_text: String,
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
    last_pass_id: Option<DrawPassId>,
    #[rust]
    alive_token: Option<Rc<Cell<bool>>>,
}

impl ScriptHook for KitAlertDialog {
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
            self.runtime_destructive = self.destructive;
            self.runtime_dialog_width = self.dialog_width;
            if self.open {
                self.open_internal(cx, false);
            } else {
                self.view.widget(cx, ids!(card)).set_visible(cx, false);
                self.dialog_area = Area::Empty;
            }
        } else if apply.is_reload() {
            self.open = self.is_open;
            self.destructive = self.runtime_destructive;
            self.dialog_width = self.runtime_dialog_width;
            self.view
                .widget(cx, ids!(card))
                .set_visible(cx, self.is_open);
        } else {
            self.open = self.is_open;
            self.runtime_destructive = self.destructive;
            self.runtime_dialog_width = self.dialog_width;
        }
        if let Some(dl) = &self.draw_list {
            dl.redraw(cx);
        }
        let _ = std::mem::size_of::<DrawKitDialogCard>();
    }
}

impl Drop for KitAlertDialog {
    fn drop(&mut self) {
        if let Some(tok) = &self.alive_token {
            tok.set(false);
        }
        self.locked = false;
        self.cancel_scope = None;
    }
}

impl WidgetNode for KitAlertDialog {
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

impl KitAlertDialog {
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
        Some(crate::selection::SelectableRegionSpec::overlay(
            self.view.widget(cx, ids!(card)),
            None,
            Some(self.draw_scrim.area()),
            None,
            true,
        ))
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
        if self.is_open {
            return;
        }
        if KitHost::has_open_menu_in_pass(cx, self.last_pass_id) {
            KitHost::close_any_menu_in_pass(cx, self.last_pass_id, false, false);
        }
        self.opener = captured.unwrap_or_else(|| CapturedOpener::capture(cx));
        self.is_open = true;
        self.open = true;
        self.view.widget(cx, ids!(card)).set_visible(cx, true);
        self.wants_initial_focus = true;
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
            cx.widget_action(self.widget_uid(), KitAlertDialogAction::Opened);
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

    fn close_with_action(&mut self, cx: &mut Cx, action: Option<KitAlertDialogAction>) {
        if !self.is_open {
            return;
        }
        self.is_open = false;
        self.open = false;
        if let Some(tok) = &self.alive_token {
            tok.set(false);
        }
        self.wants_initial_focus = false;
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

    fn sync_chrome(&self, cx: &mut Cx) {
        let header = self.view.widget(cx, ids!(card.header));
        header
            .label(cx, ids!(title_label))
            .set_text(cx, &self.title);
        let desc = header.label(cx, ids!(description_label));
        let has_desc = !self.description.is_empty();
        desc.set_visible(cx, has_desc);
        if has_desc {
            desc.set_text(cx, &self.description);
        }
        let footer = self.view.widget(cx, ids!(card.footer));
        footer
            .button(cx, ids!(cancel_btn))
            .set_text(cx, &self.cancel_text);
        let act = footer.button(cx, ids!(action_btn));
        let danger = footer.button(cx, ids!(action_destructive_btn));
        act.set_visible(cx, !self.destructive);
        danger.set_visible(cx, self.destructive);
        if self.destructive {
            danger.set_text(cx, &self.action_text);
        } else {
            act.set_text(cx, &self.action_text);
        }
    }
}

impl Widget for KitAlertDialog {
    fn semantics(&self, _cx: &Cx, node: &mut a11y_tree::Node) {
        node.role = a11y_tree::Role::Dialog;
        platform_a11y::set_string(&mut node.name, &self.title);
        if !self.description.is_empty() {
            platform_a11y::set_string(&mut node.description, &self.description);
        }
        node.states.set(a11y_tree::States::MODAL, true);
        node.states.set(a11y_tree::States::HIDDEN, !self.is_open);
    }

    fn handle_event(&mut self, cx: &mut Cx, event: &Event, scope: &mut Scope) {
        if !self.is_open {
            return;
        }
        let card = self.view.widget(cx, ids!(card));
        if let Event::KeyDown(key) = event {
            if key.key_code == KeyCode::Escape
                && !key.is_repeat
                && navigation::window_receives_keys(cx, self.last_pass_id)
                && !KitHost::menu_blocks_dialog_escape(cx, self.last_pass_id)
                && !has_composing_or_dragging_in(cx, &card)
                && KitHost::is_topmost_dialog(cx, self.last_pass_id, self.widget_uid())
            {
                if KitHost::claim_dialog_escape(cx, self.last_pass_id) {
                    let _ = claim_escape(cx);
                    self.close_with_action(cx, Some(KitAlertDialogAction::Cancelled));
                }
                return;
            }
        }

        let lifted = lift_sweep_lock_for_area(cx, self.draw_scrim.area(), &mut self.locked);
        let inner_actions = cx.capture_actions(|cx| {
            card.handle_event(cx, event, scope);
        });
        let footer = self.view.widget(cx, ids!(card.footer));
        let cancel_clicked = footer.button(cx, ids!(cancel_btn)).clicked(&inner_actions);
        let action_clicked = footer.button(cx, ids!(action_btn)).clicked(&inner_actions)
            || footer
                .button(cx, ids!(action_destructive_btn))
                .clicked(&inner_actions);
        cx.extend_actions(inner_actions);

        if cancel_clicked {
            restore_sweep_lock_for_area(cx, self.draw_scrim.area(), self.is_open, lifted);
            self.close_with_action(cx, Some(KitAlertDialogAction::Cancelled));
            return;
        }
        if action_clicked {
            restore_sweep_lock_for_area(cx, self.draw_scrim.area(), self.is_open, lifted);
            self.close_with_action(cx, Some(KitAlertDialogAction::Confirmed));
            return;
        }

        // Absorb scrim hits so clicks outside never leak through AND never dismiss the AlertDialog!
        let _ = event.hits(cx, self.draw_scrim.area());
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
                dvec2(640.0, 480.0)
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
            let scrim_area = self.draw_scrim.area();
            if !self.locked && scrim_area.is_valid(cx.cx) {
                cx.cx.sweep_lock(scrim_area);
                self.locked = true;
            }
            if self.wants_initial_focus {
                self.wants_initial_focus = false;
                // Focus `footer` (`Cancel` button) first on open!
                let footer = self.view.widget(cx.cx, ids!(card.footer));
                let target = first_registered_nav_stop_in(cx.cx, draw_list_id, &[&footer])
                    .unwrap_or(Area::Empty);
                cx.set_key_focus(target);
            }
        }
        DrawStep::done()
    }
}

impl KitAlertDialogRef {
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

    pub fn confirmed(&self, actions: &Actions) -> bool {
        actions
            .find_widget_action(self.widget_uid())
            .is_some_and(|wa| {
                matches!(
                    wa.cast::<KitAlertDialogAction>(),
                    KitAlertDialogAction::Confirmed
                )
            })
    }

    pub fn cancelled(&self, actions: &Actions) -> bool {
        actions
            .find_widget_action(self.widget_uid())
            .is_some_and(|wa| {
                matches!(
                    wa.cast::<KitAlertDialogAction>(),
                    KitAlertDialogAction::Cancelled
                )
            })
    }
}

// ============================================================================
// 2. KitDropdownMenu
// ============================================================================

#[derive(Script, Widget)]
pub struct KitDropdownMenu {
    #[uid]
    uid: WidgetUid,
    #[source]
    source: ScriptObjectRef,
    #[walk]
    walk: Walk,
    #[layout]
    layout: Layout,
    #[live(true)]
    #[visible]
    visible: bool,
    #[live(true)]
    enabled: bool,
    #[live]
    text: String,
    #[live(224.0)]
    menu_width: f64,
    #[live]
    bg_trigger: Vec4,
    #[live]
    bg_trigger_hover: Vec4,
    #[live]
    stroke_trigger: Vec4,
    #[live]
    row_hover_bg: Vec4,
    #[live]
    sep_color: Vec4,
    #[live]
    fg_color: Vec4,
    #[live]
    muted_color: Vec4,
    #[live]
    danger_color: Vec4,
    #[live]
    danger_hover_bg: Vec4,
    #[live]
    ring_color: Vec4,

    #[live]
    #[redraw]
    draw_trigger: DrawKitEuclideanBox,
    #[live]
    draw_halo: DrawKitEuclideanBox,
    #[live]
    draw_backdrop: DrawQuad,
    #[live]
    draw_popup: DrawKitPopupSurface,
    #[live]
    draw_row: DrawKitEuclideanBox,
    #[live]
    draw_sep: DrawColor,
    #[live]
    draw_chevron: DrawSvg,
    #[live]
    draw_check: DrawSvg,
    #[live]
    draw_trigger_text: DrawText,
    #[live]
    draw_header_text: DrawText,
    #[live]
    draw_item_text: DrawText,
    #[live]
    draw_shortcut_text: DrawText,

    #[rust]
    popup_list: Option<DrawList2d>,
    #[rust]
    seeded: bool,
    #[rust]
    runtime_visible: bool,
    #[rust]
    runtime_enabled: bool,
    #[rust]
    is_open: bool,
    #[rust]
    locked: bool,
    #[rust]
    hovered_trigger: bool,
    #[rust]
    focus_visible: bool,
    #[rust]
    entries: Vec<DropdownMenuEntry>,
    #[rust]
    highlighted: Option<usize>,
    #[rust]
    row_rects: Vec<Option<Rect>>,
    #[rust]
    popup_rect: Rect,
    #[rust]
    anchor_rect: Rect,
    #[rust]
    opener: CapturedOpener,
    #[rust]
    track_next_frame: NextFrame,
}

impl ScriptHook for KitDropdownMenu {
    fn on_after_new(&mut self, vm: &mut ScriptVm) {
        self.popup_list = Some(DrawList2d::script_new(vm));
    }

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
            self.runtime_enabled = self.enabled;
            self.entries = vec![
                DropdownMenuEntry::header("My Account"),
                DropdownMenuEntry::action("profile", "Profile", "⇧⌘P", false),
                DropdownMenuEntry::action("billing", "Billing", "⌘B", false),
                DropdownMenuEntry::separator(),
                DropdownMenuEntry::header("Appearance"),
                DropdownMenuEntry::checkbox("status-bar", "Status Bar", true),
                DropdownMenuEntry::checkbox("activity-bar", "Activity Bar", false),
                DropdownMenuEntry::separator(),
                DropdownMenuEntry::header("Panel Position"),
                DropdownMenuEntry::radio("pos-bottom", "panel", "Bottom", true),
                DropdownMenuEntry::radio("pos-right", "panel", "Right", false),
                DropdownMenuEntry::separator(),
                DropdownMenuEntry::action("logout", "Log out", "⇧⌘Q", true),
            ];
        } else if apply.is_reload() {
            self.visible = self.runtime_visible;
            self.enabled = self.runtime_enabled;
        } else {
            self.runtime_visible = self.visible;
            self.runtime_enabled = self.enabled;
        }
    }
}

impl Drop for KitDropdownMenu {
    fn drop(&mut self) {
        self.locked = false;
    }
}

impl KitDropdownMenu {
    pub fn set_entries(&mut self, cx: &mut Cx, entries: Vec<DropdownMenuEntry>) {
        self.entries = entries;
        self.highlighted = None;
        self.draw_trigger.redraw(cx);
        if let Some(dl) = &self.popup_list {
            dl.redraw(cx);
        }
    }

    pub fn entries(&self) -> &[DropdownMenuEntry] {
        &self.entries
    }

    pub fn is_open(&self) -> bool {
        self.is_open
    }

    fn first_selectable(&self) -> Option<usize> {
        self.entries
            .iter()
            .position(DropdownMenuEntry::is_selectable)
    }

    fn step_highlight(&mut self, delta: isize) {
        let selectable: Vec<usize> = self
            .entries
            .iter()
            .enumerate()
            .filter_map(|(i, e)| e.is_selectable().then_some(i))
            .collect();
        if selectable.is_empty() {
            self.highlighted = None;
            return;
        }
        let cur = self
            .highlighted
            .and_then(|h| selectable.iter().position(|&s| s == h));
        let next = match cur {
            Some(pos) => {
                selectable[(pos as isize + delta).rem_euclid(selectable.len() as isize) as usize]
            }
            None => {
                if delta >= 0 {
                    selectable[0]
                } else {
                    *selectable.last().unwrap()
                }
            }
        };
        self.highlighted = Some(next);
    }

    pub fn open_menu(&mut self, cx: &mut Cx, highlight_first: bool) {
        if !self.enabled || !self.visible || self.is_open {
            return;
        }
        self.opener = CapturedOpener::capture(cx);
        self.anchor_rect = resolved_area_rect(cx, self.draw_trigger.area())
            .unwrap_or_else(|| self.draw_trigger.area().rect(cx));
        self.is_open = true;
        self.highlighted = if highlight_first {
            self.first_selectable()
        } else {
            None
        };
        self.track_next_frame = cx.new_next_frame();
        cx.widget_action(self.uid, KitDropdownMenuAction::Opened);
        self.draw_trigger.redraw(cx);
        if let Some(dl) = &self.popup_list {
            dl.redraw(cx);
        }
    }

    pub fn close_menu(&mut self, cx: &mut Cx, restore_focus: bool) {
        if !self.is_open {
            return;
        }
        self.is_open = false;
        self.highlighted = None;
        if std::mem::take(&mut self.locked) {
            cx.sweep_unlock(self.draw_backdrop.area());
        }
        if restore_focus {
            let mut op = std::mem::take(&mut self.opener);
            op.restore(cx);
        }
        cx.widget_action(self.uid, KitDropdownMenuAction::Closed);
        self.draw_trigger.redraw(cx);
        if let Some(dl) = &self.popup_list {
            dl.redraw(cx);
        }
    }

    fn activate_index(&mut self, cx: &mut Cx, idx: usize) {
        let Some(entry) = self.entries.get(idx).cloned() else {
            return;
        };
        if !entry.is_selectable() {
            return;
        }
        match entry.kind {
            DropdownMenuItemKind::Action { .. } => {
                self.close_menu(cx, true);
                cx.widget_action(self.uid, KitDropdownMenuAction::Invoked(entry.id));
            }
            DropdownMenuItemKind::Checkbox { checked } => {
                let next = !checked;
                if let Some(slot) = self.entries.get_mut(idx) {
                    slot.kind = DropdownMenuItemKind::Checkbox { checked: next };
                }
                self.close_menu(cx, true);
                cx.widget_action(
                    self.uid,
                    KitDropdownMenuAction::Toggled {
                        id: entry.id,
                        checked: next,
                    },
                );
            }
            DropdownMenuItemKind::Radio { group, .. } => {
                for item in &mut self.entries {
                    if let DropdownMenuItemKind::Radio {
                        group: ref g,
                        ref mut selected,
                    } = item.kind
                    {
                        if g == &group {
                            *selected = item.id == entry.id;
                        }
                    }
                }
                self.close_menu(cx, true);
                cx.widget_action(
                    self.uid,
                    KitDropdownMenuAction::RadioChanged {
                        group,
                        id: entry.id,
                    },
                );
            }
            DropdownMenuItemKind::Header | DropdownMenuItemKind::Separator => {}
        }
    }

    fn estimate_popup_height(&self) -> f64 {
        let mut h = 8.0;
        for e in &self.entries {
            h += match e.kind {
                DropdownMenuItemKind::Header => 24.0,
                DropdownMenuItemKind::Separator => 9.0,
                _ => 28.0,
            };
        }
        h
    }
}

impl Widget for KitDropdownMenu {
    fn semantics(&self, _cx: &Cx, node: &mut a11y_tree::Node) {
        node.role = a11y_tree::Role::Button;
        node.states
            .set(a11y_tree::States::FOCUSABLE, self.enabled && self.visible);
        node.states.set(a11y_tree::States::DISABLED, !self.enabled);
        node.states.set(a11y_tree::States::HIDDEN, !self.visible);
        node.states.insert(a11y_tree::States::HAS_POPUP);
        node.states.set(a11y_tree::States::EXPANDED, self.is_open);
        node.states.set(a11y_tree::States::COLLAPSED, !self.is_open);
        if self.enabled {
            node.actions = a11y_tree::Actions::PRESS
                | a11y_tree::Actions::EXPAND
                | a11y_tree::Actions::SHOW_MENU
                | a11y_tree::Actions::FOCUS;
        }
        platform_a11y::set_string(&mut node.name, &self.text);
    }

    fn handle_action(
        &mut self,
        cx: &mut Cx,
        request: &a11y_tree::ActionRequest,
        _scope: &mut Scope,
    ) -> a11y_tree::ActionResult {
        if !self.enabled {
            return a11y_tree::ActionResult::Disabled;
        }
        if matches!(
            request.action,
            a11y_tree::Actions::PRESS | a11y_tree::Actions::EXPAND | a11y_tree::Actions::SHOW_MENU
        ) {
            if self.is_open {
                self.close_menu(cx, true);
            } else {
                self.open_menu(cx, true);
            }
            return a11y_tree::ActionResult::Handled;
        }
        a11y_tree::ActionResult::Unhandled
    }

    fn handle_event(&mut self, cx: &mut Cx, event: &Event, _scope: &mut Scope) {
        if !self.visible {
            if self.is_open {
                self.close_menu(cx, false);
            }
            return;
        }
        if self.is_open && self.track_next_frame.is_event(event).is_some() {
            if let Some(rect) = resolved_area_rect(cx, self.draw_trigger.area()) {
                if (rect.pos - self.anchor_rect.pos).length() > 0.5
                    || (rect.size - self.anchor_rect.size).length() > 0.5
                {
                    self.anchor_rect = rect;
                    if let Some(dl) = &self.popup_list {
                        dl.redraw(cx);
                    }
                }
            }
            self.track_next_frame = cx.new_next_frame();
        }
        if let Event::KeyFocus(kf) = event {
            let area = self.draw_trigger.area();
            if kf.focus == area || kf.prev == area {
                self.focus_visible = kf.focus == area && navigation::is_keyboard_modality(cx);
                self.draw_trigger.redraw(cx);
            }
        }
        if self.is_open {
            if let Event::KeyDown(ke) = event {
                if !ke.is_repeat {
                    match ke.key_code {
                        KeyCode::Escape => {
                            let _ = claim_escape(cx);
                            self.close_menu(cx, true);
                            return;
                        }
                        KeyCode::ArrowDown => {
                            self.step_highlight(1);
                            if let Some(dl) = &self.popup_list {
                                dl.redraw(cx);
                            }
                            return;
                        }
                        KeyCode::ArrowUp => {
                            self.step_highlight(-1);
                            if let Some(dl) = &self.popup_list {
                                dl.redraw(cx);
                            }
                            return;
                        }
                        KeyCode::Home => {
                            self.highlighted = self.first_selectable();
                            if let Some(dl) = &self.popup_list {
                                dl.redraw(cx);
                            }
                            return;
                        }
                        KeyCode::ReturnKey | KeyCode::Space => {
                            if let Some(idx) = self.highlighted {
                                self.activate_index(cx, idx);
                            }
                            return;
                        }
                        _ => {}
                    }
                }
            }
            let bd = self.draw_backdrop.area();
            match event.hits_with_sweep_area(cx, bd, bd) {
                Hit::FingerHoverIn(fh) | Hit::FingerHoverOver(fh) => {
                    let next = self.row_rects.iter().enumerate().find_map(|(i, r)| {
                        r.is_some_and(|rr| rr.contains(fh.abs) && self.entries[i].is_selectable())
                            .then_some(i)
                    });
                    if next.is_some() {
                        cx.set_cursor(MouseCursor::Hand);
                    }
                    if self.highlighted != next {
                        self.highlighted = next;
                        if let Some(dl) = &self.popup_list {
                            dl.redraw(cx);
                        }
                    }
                }
                Hit::FingerDown(fe) if fe.is_primary_hit() => {
                    if !self.popup_rect.contains(fe.abs) {
                        self.close_menu(cx, false);
                    }
                }
                Hit::FingerUp(fe) if fe.is_primary_hit() && !fe.cancelled => {
                    if let Some(idx) = self.row_rects.iter().enumerate().find_map(|(i, r)| {
                        r.is_some_and(|rr| rr.contains(fe.abs) && self.entries[i].is_selectable())
                            .then_some(i)
                    }) {
                        self.activate_index(cx, idx);
                    }
                }
                _ => {}
            }
            return;
        }

        if !self.enabled {
            return;
        }
        match event.hits(cx, self.draw_trigger.area()) {
            Hit::FingerHoverIn(_) => {
                cx.set_cursor(MouseCursor::Hand);
                self.hovered_trigger = true;
                self.draw_trigger.redraw(cx);
            }
            Hit::FingerHoverOut(_) => {
                self.hovered_trigger = false;
                self.draw_trigger.redraw(cx);
            }
            Hit::FingerDown(fe) if fe.is_primary_hit() => {
                self.focus_visible = false;
                cx.set_key_focus(self.draw_trigger.area());
            }
            Hit::FingerUp(fe) if fe.is_primary_hit() && fe.is_over => {
                self.open_menu(cx, false);
            }
            Hit::KeyDown(ke)
                if matches!(
                    ke.key_code,
                    KeyCode::ReturnKey | KeyCode::Space | KeyCode::ArrowDown
                ) && !ke.is_repeat =>
            {
                self.open_menu(cx, true);
            }
            _ => {}
        }
    }

    fn draw_walk(&mut self, cx: &mut Cx2d, _scope: &mut Scope, walk: Walk) -> DrawStep {
        if !self.visible {
            return DrawStep::done();
        }
        let focused = self.focus_visible
            && self.enabled
            && !self.is_open
            && !self.draw_trigger.area().is_empty()
            && cx.cx.cx.has_key_focus(self.draw_trigger.area());
        self.draw_trigger.color = if self.hovered_trigger && self.enabled {
            self.bg_trigger_hover
        } else {
            self.bg_trigger
        };
        self.draw_trigger.border_color = self.stroke_trigger;
        self.draw_trigger.begin(
            cx,
            walk,
            Layout {
                flow: Flow::right(),
                align: Align { x: 0.0, y: 0.5 },
                clip_x: false,
                clip_y: false,
                ..self.layout
            },
        );
        self.draw_trigger_text.color = if self.enabled {
            self.fg_color
        } else {
            self.muted_color
        };
        self.draw_trigger_text
            .draw_walk(cx, Walk::fit(), Align { x: 0.0, y: 0.5 }, &self.text);
        self.draw_chevron.draw_walk(cx, Walk::fixed(14.0, 14.0));
        self.draw_trigger.end(cx);

        if focused {
            let r = self.draw_trigger.area().rect(cx);
            self.draw_halo.draw_abs(
                cx,
                Rect {
                    pos: dvec2(r.pos.x - 3.0, r.pos.y - 3.0),
                    size: dvec2(r.size.x + 6.0, r.size.y + 6.0),
                },
            );
        }
        if self.enabled {
            cx.add_nav_stop(
                self.draw_trigger.area(),
                NavRole::DropDown,
                Inset::default(),
            );
        }

        if let Some(mut popup_list) = self.popup_list.take() {
            let pass_size = {
                let s = cx.current_pass_size();
                if s.x > 0.0 && s.y > 0.0 {
                    s
                } else {
                    dvec2(800.0, 600.0)
                }
            };
            if cx.has_overlay() {
                popup_list.begin_popup_overlay(cx);
            } else {
                popup_list.begin_always(cx);
            }
            cx.begin_root_turtle(pass_size, Layout::default());

            if self.is_open {
                self.draw_backdrop.draw_abs(
                    cx,
                    Rect {
                        pos: dvec2(0.0, 0.0),
                        size: pass_size,
                    },
                );
                let pop_w = self.menu_width.max(160.0);
                let pop_h = self.estimate_popup_height();
                let placed = place_anchored_overlay(
                    self.anchor_rect,
                    dvec2(pop_w, pop_h),
                    pass_size,
                    8.0,
                    4.0,
                    Placement::new(Side::Bottom, PlaceAlign::Start),
                    false,
                );
                self.popup_rect = placed.rect;
                self.draw_popup.draw_abs(cx, self.popup_rect);

                self.row_rects.clear();
                let mut y = self.popup_rect.pos.y + 4.0;
                let rx = self.popup_rect.pos.x + 4.0;
                let rw = pop_w - 8.0;
                for (i, entry) in self.entries.iter().enumerate() {
                    match &entry.kind {
                        DropdownMenuItemKind::Header => {
                            let laid = self.draw_header_text.layout(
                                cx,
                                0.0,
                                0.0,
                                None,
                                false,
                                Align::default(),
                                &entry.label,
                            );
                            let th = (laid.size_in_lpxs.height * self.draw_header_text.font_scale)
                                as f64;
                            self.draw_header_text.draw_walk_laidout(
                                cx,
                                Walk {
                                    abs_pos: Some(dvec2(rx + 8.0, y + (24.0 - th) * 0.5)),
                                    ..Walk::fit()
                                },
                                &laid,
                            );
                            self.row_rects.push(None);
                            y += 24.0;
                        }
                        DropdownMenuItemKind::Separator => {
                            self.draw_sep.draw_abs(
                                cx,
                                Rect {
                                    pos: dvec2(self.popup_rect.pos.x, y + 4.0),
                                    size: dvec2(pop_w, 1.0),
                                },
                            );
                            self.row_rects.push(None);
                            y += 9.0;
                        }
                        kind => {
                            let rr = Rect {
                                pos: dvec2(rx, y),
                                size: dvec2(rw, 28.0),
                            };
                            let is_hl = self.highlighted == Some(i) && entry.enabled;
                            let is_danger =
                                matches!(kind, DropdownMenuItemKind::Action { destructive: true });
                            self.draw_row.color = if is_hl {
                                if is_danger {
                                    self.danger_hover_bg
                                } else {
                                    self.row_hover_bg
                                }
                            } else {
                                vec4(0.0, 0.0, 0.0, 0.0)
                            };
                            self.draw_row.draw_abs(cx, rr);

                            let mut label_x = rx + 8.0;
                            match kind {
                                DropdownMenuItemKind::Checkbox { checked } => {
                                    label_x = rx + 26.0;
                                    if *checked {
                                        self.draw_check.draw_abs(
                                            cx,
                                            Rect {
                                                pos: dvec2(rx + 7.0, y + 7.0),
                                                size: dvec2(14.0, 14.0),
                                            },
                                        );
                                    }
                                }
                                DropdownMenuItemKind::Radio { selected, .. } => {
                                    label_x = rx + 26.0;
                                    if *selected {
                                        self.draw_item_text.color = self.fg_color;
                                        let bullet = self.draw_item_text.layout(
                                            cx,
                                            0.0,
                                            0.0,
                                            None,
                                            false,
                                            Align::default(),
                                            "•",
                                        );
                                        let bh = (bullet.size_in_lpxs.height
                                            * self.draw_item_text.font_scale)
                                            as f64;
                                        self.draw_item_text.draw_walk_laidout(
                                            cx,
                                            Walk {
                                                abs_pos: Some(dvec2(
                                                    rx + 10.0,
                                                    y + (28.0 - bh) * 0.5,
                                                )),
                                                ..Walk::fit()
                                            },
                                            &bullet,
                                        );
                                    }
                                }
                                DropdownMenuItemKind::Action { .. }
                                | DropdownMenuItemKind::Header
                                | DropdownMenuItemKind::Separator => {}
                            }

                            self.draw_item_text.color = if !entry.enabled {
                                self.muted_color
                            } else if is_danger {
                                self.danger_color
                            } else {
                                self.fg_color
                            };
                            let laid = self.draw_item_text.layout(
                                cx,
                                0.0,
                                0.0,
                                None,
                                false,
                                Align::default(),
                                &entry.label,
                            );
                            let th =
                                (laid.size_in_lpxs.height * self.draw_item_text.font_scale) as f64;
                            self.draw_item_text.draw_walk_laidout(
                                cx,
                                Walk {
                                    abs_pos: Some(dvec2(label_x, y + (28.0 - th) * 0.5)),
                                    ..Walk::fit()
                                },
                                &laid,
                            );

                            if !entry.shortcut.is_empty() {
                                let sl = self.draw_shortcut_text.layout(
                                    cx,
                                    0.0,
                                    0.0,
                                    None,
                                    false,
                                    Align::default(),
                                    &entry.shortcut,
                                );
                                let sw = (sl.size_in_lpxs.width
                                    * self.draw_shortcut_text.font_scale)
                                    as f64;
                                let sh = (sl.size_in_lpxs.height
                                    * self.draw_shortcut_text.font_scale)
                                    as f64;
                                self.draw_shortcut_text.draw_walk_laidout(
                                    cx,
                                    Walk {
                                        abs_pos: Some(dvec2(
                                            rx + rw - sw - 8.0,
                                            y + (28.0 - sh) * 0.5,
                                        )),
                                        ..Walk::fit()
                                    },
                                    &sl,
                                );
                            }
                            self.row_rects.push(Some(rr));
                            y += 28.0;
                        }
                    }
                }
            }

            cx.end_pass_sized_turtle();
            popup_list.end(cx);
            self.popup_list = Some(popup_list);

            if self.is_open {
                let bd = self.draw_backdrop.area();
                if !self.locked && bd.is_valid(cx.cx) {
                    cx.cx.sweep_lock(bd);
                    self.locked = true;
                }
            }
        }
        DrawStep::done()
    }
}

impl KitDropdownMenuRef {
    pub fn set_entries(&self, cx: &mut Cx, entries: Vec<DropdownMenuEntry>) {
        if let Some(mut inner) = self.borrow_mut() {
            inner.set_entries(cx, entries);
        }
    }

    pub fn open_menu(&self, cx: &mut Cx) {
        if let Some(mut inner) = self.borrow_mut() {
            inner.open_menu(cx, true);
        }
    }

    pub fn action(&self, actions: &Actions) -> Option<KitDropdownMenuAction> {
        actions
            .find_widget_action(self.widget_uid())
            .map(|item| item.cast::<KitDropdownMenuAction>())
            .filter(|a| !matches!(a, KitDropdownMenuAction::None))
    }
}

// ============================================================================
// 3. KitHoverCard
// ============================================================================

#[derive(Script, WidgetRef, WidgetSet, WidgetRegister)]
pub struct KitHoverCard {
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
    open: bool,
    #[live]
    trigger_text: String,
    #[live]
    card_title: String,
    #[live]
    card_handle: String,
    #[live]
    card_bio: String,
    #[live]
    card_meta: String,
    #[live(304.0)]
    card_width: f64,
    #[live]
    fg_color: Vec4,
    #[live]
    muted_color: Vec4,
    #[live]
    ring_color: Vec4,

    #[live]
    draw_trigger: DrawKitEuclideanBox,
    #[live]
    draw_underline: DrawColor,
    #[live]
    draw_popup: DrawKitPopupSurface,
    #[live]
    draw_avatar: DrawKitEuclideanBox,
    #[live]
    draw_selection: DrawColor,
    #[live]
    draw_trigger_text: DrawText,
    #[live]
    draw_avatar_text: DrawText,
    #[live]
    draw_title_text: DrawText,
    #[live]
    draw_bio_text: DrawText,
    #[live]
    draw_meta_text: DrawText,

    #[rust]
    popup_list: Option<DrawList2d>,
    #[rust]
    seeded: bool,
    #[rust]
    runtime_visible: bool,
    #[rust]
    is_open: bool,
    #[rust]
    over_trigger: bool,
    #[rust]
    over_card: bool,
    #[rust]
    focus_visible: bool,
    #[rust]
    open_timer: Timer,
    #[rust]
    close_timer: Timer,
    #[rust]
    anchor_rect: Rect,
    #[rust]
    card_rect: Rect,
    #[rust]
    popup_area: Area,
    #[rust]
    text_spans: crate::selection::LaidoutSpanGroup,
}

impl WidgetNode for KitHoverCard {
    fn widget_uid(&self) -> WidgetUid {
        self.uid
    }

    fn walk(&mut self, _cx: &mut Cx) -> Walk {
        self.walk
    }

    fn area(&self) -> Area {
        if self.is_open && !self.popup_area.is_empty() {
            self.popup_area
        } else {
            self.draw_trigger.area()
        }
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
        self.draw_trigger.redraw(cx);
        if let Some(dl) = &self.popup_list {
            dl.redraw(cx);
        }
    }

    fn selection_text_len(&self) -> usize {
        let active = self.visible
            && self.is_open
            && (!crate::selection::in_selectable_host()
                || crate::selection::in_overlay_selection_query());
        self.text_spans.text_len(active)
    }

    fn selection_point_to_char_index(&self, cx: &Cx, abs: DVec2) -> Option<usize> {
        let active = self.visible
            && self.is_open
            && (!crate::selection::in_selectable_host()
                || crate::selection::in_overlay_selection_query());
        self.text_spans.point_to_char_index(
            cx,
            active,
            (!self.popup_area.is_empty()).then_some(self.popup_area),
            abs,
        )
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
        let active = self.visible
            && self.is_open
            && (!crate::selection::in_selectable_host()
                || crate::selection::in_overlay_selection_query());
        self.text_spans.get_full_text(active)
    }
}

impl ScriptHook for KitHoverCard {
    fn on_after_new(&mut self, vm: &mut ScriptVm) {
        self.popup_list = Some(DrawList2d::script_new(vm));
    }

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
            self.is_open = self.open;
        } else if apply.is_reload() {
            self.visible = self.runtime_visible;
            self.open = self.is_open;
        } else {
            self.runtime_visible = self.visible;
            self.is_open = self.open;
        }
    }
}

impl KitHoverCard {
    pub fn set_open(&mut self, cx: &mut Cx, open: bool) {
        if self.is_open == open {
            return;
        }
        self.open_timer = Timer::empty();
        self.close_timer = Timer::empty();
        self.is_open = open;
        self.open = open;
        if open {
            self.anchor_rect = resolved_area_rect(cx, self.draw_trigger.area())
                .unwrap_or_else(|| self.draw_trigger.area().rect(cx));
        }
        self.draw_trigger.redraw(cx);
        if let Some(dl) = &self.popup_list {
            dl.redraw(cx);
        }
    }

    pub fn is_open(&self) -> bool {
        self.is_open
    }

    pub fn active_selection_region(
        &self,
        self_ref: &WidgetRef,
    ) -> Option<crate::selection::SelectableRegionSpec> {
        if !self.visible || !self.is_open || self.popup_area.is_empty() {
            return None;
        }
        Some(crate::selection::SelectableRegionSpec::overlay(
            self_ref.clone(),
            None,
            None,
            Some(self.popup_area),
            false,
        ))
    }
}

impl Widget for KitHoverCard {
    fn semantics(&self, _cx: &Cx, node: &mut a11y_tree::Node) {
        node.role = a11y_tree::Role::Button;
        node.states.set(a11y_tree::States::FOCUSABLE, self.visible);
        node.states.set(a11y_tree::States::HIDDEN, !self.visible);
        node.states.insert(a11y_tree::States::HAS_POPUP);
        node.states.set(a11y_tree::States::EXPANDED, self.is_open);
        platform_a11y::set_string(&mut node.name, &self.trigger_text);
    }

    fn handle_event(&mut self, cx: &mut Cx, event: &Event, _scope: &mut Scope) {
        if !self.visible {
            return;
        }
        if self.open_timer.is_event(event).is_some() {
            self.open_timer = Timer::empty();
            if self.over_trigger && !self.is_open {
                self.set_open(cx, true);
                cx.widget_action(self.uid, KitHoverCardAction::Opened);
            }
        }
        if self.close_timer.is_event(event).is_some() {
            self.close_timer = Timer::empty();
            if !self.over_trigger
                && !self.over_card
                && !self.text_spans.has_selection()
                && self.is_open
            {
                self.set_open(cx, false);
                cx.widget_action(self.uid, KitHoverCardAction::Closed);
            }
        }
        if let Event::KeyFocus(kf) = event {
            let area = self.draw_trigger.area();
            if kf.focus == area {
                self.focus_visible = navigation::is_keyboard_modality(cx);
                if self.focus_visible && !self.is_open {
                    self.set_open(cx, true);
                    cx.widget_action(self.uid, KitHoverCardAction::Opened);
                }
                self.draw_trigger.redraw(cx);
            } else if kf.prev == area {
                self.focus_visible = false;
                if !self.over_trigger && !self.over_card && self.is_open {
                    self.set_open(cx, false);
                    cx.widget_action(self.uid, KitHoverCardAction::Closed);
                }
                self.draw_trigger.redraw(cx);
            }
        }
        if self.is_open {
            if let Event::KeyDown(ke) = event {
                if ke.key_code == KeyCode::Escape && !ke.is_repeat {
                    self.set_open(cx, false);
                    cx.widget_action(self.uid, KitHoverCardAction::Closed);
                    return;
                }
            }
            if let Event::MouseMove(mm) = event {
                let in_card = self.card_rect.contains(mm.abs);
                if in_card != self.over_card {
                    self.over_card = in_card;
                    if in_card {
                        self.close_timer = Timer::empty();
                    } else if !self.over_trigger {
                        self.close_timer = cx.start_timeout(0.16);
                    }
                }
            }
        }

        match event.hits(cx, self.draw_trigger.area()) {
            Hit::FingerHoverIn(_) => {
                cx.set_cursor(MouseCursor::Hand);
                self.over_trigger = true;
                self.close_timer = Timer::empty();
                if !self.is_open {
                    self.open_timer = cx.start_timeout(0.18);
                }
                self.draw_trigger.redraw(cx);
            }
            Hit::FingerHoverOut(_) => {
                self.over_trigger = false;
                self.open_timer = Timer::empty();
                if self.is_open && !self.over_card {
                    self.close_timer = cx.start_timeout(0.16);
                }
                self.draw_trigger.redraw(cx);
            }
            Hit::FingerUp(fe) if fe.is_primary_hit() && fe.is_over => {
                let next = !self.is_open;
                self.set_open(cx, next);
                cx.widget_action(
                    self.uid,
                    if next {
                        KitHoverCardAction::Opened
                    } else {
                        KitHoverCardAction::Closed
                    },
                );
            }
            _ => {}
        }
    }

    fn draw_walk(&mut self, cx: &mut Cx2d, _scope: &mut Scope, walk: Walk) -> DrawStep {
        if !self.visible {
            return DrawStep::done();
        }
        let focused = self.focus_visible
            && !self.draw_trigger.area().is_empty()
            && cx.cx.cx.has_key_focus(self.draw_trigger.area());
        self.draw_trigger.border_color = if focused {
            self.ring_color
        } else {
            vec4(0.0, 0.0, 0.0, 0.0)
        };
        self.draw_trigger.border_size = if focused { 2.0 } else { 0.0 };
        self.draw_trigger.begin(cx, walk, self.layout);
        self.draw_trigger_text.draw_walk(
            cx,
            Walk::fit(),
            Align { x: 0.5, y: 0.5 },
            &self.trigger_text,
        );
        self.draw_trigger.end(cx);
        let tr = self.draw_trigger.area().rect(cx);
        if self.over_trigger || self.is_open {
            self.draw_underline.draw_abs(
                cx,
                Rect {
                    pos: dvec2(tr.pos.x + 6.0, tr.pos.y + tr.size.y - 4.0),
                    size: dvec2((tr.size.x - 12.0).max(8.0), 1.0),
                },
            );
        }
        cx.add_nav_stop(
            self.draw_trigger.area(),
            NavRole::TextInput,
            Inset::default(),
        );

        if let Some(mut popup_list) = self.popup_list.take() {
            let pass_size = {
                let s = cx.current_pass_size();
                if s.x > 0.0 && s.y > 0.0 {
                    s
                } else {
                    dvec2(800.0, 600.0)
                }
            };
            if cx.has_overlay() {
                popup_list.begin_popup_overlay(cx);
            } else {
                popup_list.begin_always(cx);
            }
            cx.begin_root_turtle(pass_size, Layout::default());

            if self.is_open {
                self.text_spans.begin_draw(cx, &mut self.draw_selection);
                let anchor =
                    resolved_area_rect(cx.cx, self.draw_trigger.area()).unwrap_or(self.anchor_rect);
                self.anchor_rect = anchor;
                let cw = self.card_width.max(240.0);
                let col_w = (cw - 82.0).max(120.0) as f32;
                let bio_laid = self.draw_bio_text.layout(
                    cx,
                    0.0,
                    0.0,
                    Some(col_w / self.draw_bio_text.font_scale.max(0.0001)),
                    true,
                    Align::default(),
                    &self.card_bio,
                );
                let bio_h = (bio_laid.size_in_lpxs.height * self.draw_bio_text.font_scale) as f64;
                let ml = self.draw_meta_text.layout(
                    cx,
                    0.0,
                    0.0,
                    Some(col_w / self.draw_meta_text.font_scale.max(0.0001)),
                    true,
                    Align::default(),
                    &self.card_meta,
                );
                let meta_h = (ml.size_in_lpxs.height * self.draw_meta_text.font_scale) as f64;
                let ch = (58.0 + bio_h + meta_h).max(108.0);
                let placed = place_anchored_overlay(
                    anchor,
                    dvec2(cw, ch),
                    pass_size,
                    8.0,
                    6.0,
                    Placement::new(Side::Bottom, PlaceAlign::Start),
                    false,
                );
                self.card_rect = placed.rect;
                self.draw_popup.draw_abs(cx, self.card_rect);
                self.popup_area = Area::Empty;
                cx.add_rect_area(&mut self.popup_area, self.card_rect);

                let ox = self.card_rect.pos.x + 16.0;
                let oy = self.card_rect.pos.y + 14.0;
                self.draw_avatar.begin(
                    cx,
                    Walk {
                        abs_pos: Some(dvec2(ox, oy)),
                        width: Size::Fixed(38.0),
                        height: Size::Fixed(38.0),
                        ..Default::default()
                    },
                    Layout {
                        clip_x: false,
                        clip_y: false,
                        ..Layout::default()
                    },
                );
                let ini = avatar_initials(&self.card_title);
                if !ini.is_empty() {
                    let av_laid = self.draw_avatar_text.layout(
                        cx,
                        0.0,
                        0.0,
                        None,
                        false,
                        Align::default(),
                        &ini,
                    );
                    let aw = (av_laid.size_in_lpxs.width * self.draw_avatar_text.font_scale) as f64;
                    let ah =
                        (av_laid.size_in_lpxs.height * self.draw_avatar_text.font_scale) as f64;
                    self.draw_avatar_text.draw_walk_laidout(
                        cx,
                        Walk {
                            abs_pos: Some(dvec2(ox + (38.0 - aw) * 0.5, oy + (38.0 - ah) * 0.5)),
                            ..Walk::fit()
                        },
                        &av_laid,
                    );
                }
                self.draw_avatar.end(cx);

                let tx = ox + 50.0;
                let tl = self.draw_title_text.layout(
                    cx,
                    0.0,
                    0.0,
                    Some(col_w / self.draw_title_text.font_scale.max(0.0001)),
                    false,
                    Align::default(),
                    &self.card_handle,
                );
                let trect = self.draw_title_text.draw_walk_laidout(
                    cx,
                    Walk {
                        abs_pos: Some(dvec2(tx, oy)),
                        ..Walk::fit()
                    },
                    &tl,
                );
                self.text_spans.push_laidout(
                    cx,
                    &mut self.draw_selection,
                    trect,
                    tl,
                    &self.card_handle,
                    None,
                    self.draw_title_text.font_scale,
                    self.draw_title_text.ink_centered,
                    "\n",
                );
                let brect = self.draw_bio_text.draw_walk_laidout(
                    cx,
                    Walk {
                        abs_pos: Some(dvec2(tx, oy + 20.0)),
                        ..Walk::fit()
                    },
                    &bio_laid,
                );
                self.text_spans.push_laidout(
                    cx,
                    &mut self.draw_selection,
                    brect,
                    bio_laid,
                    &self.card_bio,
                    None,
                    self.draw_bio_text.font_scale,
                    self.draw_bio_text.ink_centered,
                    "\n",
                );
                let mrect = self.draw_meta_text.draw_walk_laidout(
                    cx,
                    Walk {
                        abs_pos: Some(dvec2(tx, oy + 26.0 + bio_h)),
                        ..Walk::fit()
                    },
                    &ml,
                );
                self.text_spans.push_laidout(
                    cx,
                    &mut self.draw_selection,
                    mrect,
                    ml,
                    &self.card_meta,
                    None,
                    self.draw_meta_text.font_scale,
                    self.draw_meta_text.ink_centered,
                    "\n",
                );
            } else {
                self.popup_area = Area::Empty;
                self.text_spans.clear();
            }

            cx.end_pass_sized_turtle();
            popup_list.end(cx);
            self.popup_list = Some(popup_list);
        }
        DrawStep::done()
    }
}

impl KitHoverCardRef {
    pub fn set_open(&self, cx: &mut Cx, open: bool) {
        if let Some(mut inner) = self.borrow_mut() {
            inner.set_open(cx, open);
        }
    }

    pub fn is_open(&self) -> bool {
        self.borrow().is_some_and(|inner| inner.is_open())
    }
}
