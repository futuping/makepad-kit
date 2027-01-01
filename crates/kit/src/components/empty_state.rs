//! Four-mode empty state card (`K-038 KitEmptyState`, `features = ["feedback"]`)
//! aligned with `shadcn/ui` Base `Empty` (`base-nova` `rounded-xl` `12px` dashed `1px` border,
//! `36×36` `rounded-[10px]` `bg-muted` icon badge, `14px` Medium title, `13.5px` Regular description).
//!
//! Distinguishes `InitialEmpty`, `FilteredEmpty`, `NoPermission`, and `Error`, suppresses
//! premature `"No data"` flashes while `loading == true`, strictly hides unauthorized CTAs in
//! `NoPermission` (or when `action_permitted == false`), and optionally restores keyboard focus
//! to a registered filter/search widget after `ClearFilter` is triggered.
use crate::{
    components::{icon::KitIconWidgetRefExt, text_input::KitTextInputWidgetRefExt},
    makepad_widgets::{widget::WidgetWeakRef, *},
};
pub use makepad_kit_model::{
    resolve_empty_state, EmptyStateActionIntent, EmptyStateKind, EmptyStateMetrics,
    EmptyStateResolution,
};

const MD: EmptyStateMetrics = EmptyStateMetrics::DEFAULT;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum KitEmptyStateAction {
    #[default]
    None,
    ActionTriggered(EmptyStateActionIntent),
}

script_mod! {
    use mod.prelude.widgets_internal.*
    use mod.widgets.*
    let p = mod.kit.palette

    mod.kit.DrawKitEmptyCardBase = #(DrawKitEmptyCard::script_component(vm))
    set_type_default() do #(DrawKitEmptyCard::script_shader(vm)){
        ..mod.draw.DrawQuad
    }

    mod.kit.DrawKitEmptyIconBoxBase = #(DrawKitEmptyIconBox::script_component(vm))
    set_type_default() do #(DrawKitEmptyIconBox::script_shader(vm)){
        ..mod.draw.DrawQuad
    }

    mod.kit.KitEmptyStateBase = #(KitEmptyState::register_widget(vm))
    mod.kit.KitEmptyState = set_type_default() do mod.kit.KitEmptyStateBase{
        width: Fill
        height: Fit
        visible: true
        enabled: true
        loading: false
        action_permitted: true
        kind_code: 0
        title: ""
        description: ""
        action_text: ""
        a11y_name: ""

        icon_initial: mod.kit.KitIcon{
            size: #(MD.icon_px as f64)
            icon_walk: Walk{ width: #(MD.icon_px as f64) height: #(MD.icon_px as f64) }
            draw_icon +: { svg: mod.kit.icons.folder_open color: p.foreground }
        }
        icon_filtered: mod.kit.KitIcon{
            size: #(MD.icon_px as f64)
            icon_walk: Walk{ width: #(MD.icon_px as f64) height: #(MD.icon_px as f64) }
            draw_icon +: { svg: mod.kit.icons.search color: p.foreground }
        }
        icon_no_perm: mod.kit.KitIcon{
            size: #(MD.icon_px as f64)
            icon_walk: Walk{ width: #(MD.icon_px as f64) height: #(MD.icon_px as f64) }
            draw_icon +: { svg: mod.kit.icons.eye_off color: p.muted }
        }
        icon_error: mod.kit.KitIcon{
            size: #(MD.icon_px as f64)
            icon_walk: Walk{ width: #(MD.icon_px as f64) height: #(MD.icon_px as f64) }
            draw_icon +: { svg: mod.kit.icons.triangle_alert color: p.destructive_ink }
        }

        action_btn: mod.kit.KitButtonOutline{
            height: 32.0
            draw_bg +: { border_radius: 8.0 }
            text: ""
        }

        draw_selection +: {
            draw_call_group: @selection
            color: p.selection
        }

        draw_title +: {
            color: p.foreground
            text_style: mod.kit.medium{
                font_size: #(MD.title_font_px * 0.75)
                line_spacing: 1.25
            }
        }

        draw_description +: {
            color: p.muted
            text_style: mod.kit.regular{
                font_size: #(MD.desc_font_px * 0.75)
                line_spacing: 1.35
            }
        }

        draw_icon_box +: {
            border_radius: #(MD.icon_radius_px as f64)
            fill_color: uniform(p.secondary)
            error_fill: uniform(p.destructive)
            pixel: fn() {
                let q = self.pos * self.rect_size
                let dpi = max(self.draw_pass.dpi_factor, 1.0)
                let r = min(self.border_radius, min(self.rect_size.x, self.rect_size.y) * 0.5)
                let d = abs(q - self.rect_size * 0.5) - self.rect_size * 0.5 + vec2(r)
                let dist = length(max(d, vec2(0.0))) + min(max(d.x, d.y), 0.0) - r
                let cov = clamp(0.5 - dist * dpi, 0.0, 1.0)
                let col = mix(self.fill_color, self.error_fill, self.is_error)
                return Pal.premul(col) * cov
            }
        }

        draw_card +: {
            border_radius: #(MD.radius_px as f64)
            fill_color: uniform(p.card)
            stroke_color: uniform(p.card_stroke)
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

                // Clean dashed 1px border (`border-dashed` per shadcn/ui `Empty`)
                let perim = q.x + q.y
                let dash_phase = fract(perim / 10.0)
                let dash_mask = mix(1.0, step(dash_phase, 0.62), self.dashed)
                let fill_alpha = mix(1.0, 0.35, self.loading)
                let stroke_alpha = mix(1.0, 0.45, self.loading) * dash_mask

                return Pal.premul(self.fill_color) * inside * fill_alpha
                    + Pal.premul(self.stroke_color) * (outside - inside) * stroke_alpha
            }
        }
    }

    mod.kit.KitEmptyStateFiltered = mod.kit.KitEmptyState{
        kind_code: 1
    }

    mod.kit.KitEmptyStateNoPermission = mod.kit.KitEmptyState{
        kind_code: 2
        action_permitted: false
    }

    mod.kit.KitEmptyStateError = mod.kit.KitEmptyState{
        kind_code: 3
    }
}

#[derive(Script, ScriptHook)]
#[repr(C)]
pub struct DrawKitEmptyCard {
    #[deref]
    draw_super: DrawQuad,
    #[live(12.0)]
    pub border_radius: f32,
    #[live(1.0)]
    pub dashed: f32,
    #[live]
    pub loading: f32,
}

#[derive(Script, ScriptHook)]
#[repr(C)]
pub struct DrawKitEmptyIconBox {
    #[deref]
    draw_super: DrawQuad,
    #[live(10.0)]
    pub border_radius: f32,
    #[live]
    pub is_error: f32,
}

#[derive(Script, WidgetRef, WidgetSet, WidgetRegister)]
pub struct KitEmptyState {
    #[uid]
    uid: WidgetUid,
    #[source]
    source: ScriptObjectRef,
    #[walk]
    walk: Walk,
    #[live]
    draw_card: DrawKitEmptyCard,
    #[live]
    draw_icon_box: DrawKitEmptyIconBox,
    #[live]
    draw_selection: DrawColor,
    #[live]
    draw_title: DrawText,
    #[live]
    draw_description: DrawText,

    #[live(true)]
    pub visible: bool,
    #[live(true)]
    pub enabled: bool,
    #[live(false)]
    pub loading: bool,
    #[live(true)]
    pub action_permitted: bool,
    #[live(0)]
    kind_code: u64,
    #[live]
    pub title: ArcStringMut,
    #[live]
    pub description: ArcStringMut,
    #[live]
    pub action_text: ArcStringMut,
    #[live]
    pub a11y_name: ArcStringMut,

    #[live]
    icon_initial: WidgetRef,
    #[live]
    icon_filtered: WidgetRef,
    #[live]
    icon_no_perm: WidgetRef,
    #[live]
    icon_error: WidgetRef,
    #[live]
    action_btn: WidgetRef,

    #[rust]
    seeded: bool,
    #[rust]
    runtime_visible: bool,
    #[rust]
    runtime_enabled: bool,
    #[rust]
    runtime_loading: bool,
    #[rust]
    runtime_action_permitted: bool,
    #[rust]
    runtime_kind: EmptyStateKind,
    #[rust]
    focus_return_target: WidgetWeakRef,
    #[rust]
    text_spans: crate::selection::LaidoutSpanGroup,
}

impl KitEmptyState {
    fn decode_kind(code: u64) -> EmptyStateKind {
        match code {
            1 => EmptyStateKind::FilteredEmpty,
            2 => EmptyStateKind::NoPermission,
            3 => EmptyStateKind::Error,
            _ => EmptyStateKind::InitialEmpty,
        }
    }

    fn encode_kind(kind: EmptyStateKind) -> u64 {
        match kind {
            EmptyStateKind::InitialEmpty => 0,
            EmptyStateKind::FilteredEmpty => 1,
            EmptyStateKind::NoPermission => 2,
            EmptyStateKind::Error => 3,
        }
    }

    pub fn kind(&self) -> EmptyStateKind {
        self.runtime_kind
    }

    pub fn resolution(&self) -> EmptyStateResolution {
        resolve_empty_state(
            self.runtime_kind,
            self.loading,
            self.action_permitted,
            self.title.as_ref(),
            self.description.as_ref(),
            self.action_text.as_ref(),
        )
    }

    fn has_active_action(&self) -> bool {
        self.visible && !self.loading && self.resolution().action_intent.is_some()
    }

    fn sync_action_button(&mut self, cx: &mut Cx) {
        let res = self.resolution();
        let active = !res.suppress_for_loading && res.action_intent.is_some();
        if let Some(label) = res.action_label.as_deref() {
            self.action_btn.set_text(cx, label);
        }
        self.action_btn
            .as_button()
            .set_disabled(cx, !active || !self.enabled);
        cx.widget_tree_mark_dirty(self.uid);
    }

    pub fn set_kind(&mut self, cx: &mut Cx, kind: EmptyStateKind) {
        self.runtime_kind = kind;
        self.kind_code = Self::encode_kind(kind);
        self.sync_action_button(cx);
        self.redraw(cx);
    }

    pub fn set_loading(&mut self, cx: &mut Cx, loading: bool) {
        self.runtime_loading = loading;
        if self.loading != loading {
            self.loading = loading;
            self.sync_action_button(cx);
            self.redraw(cx);
        }
    }

    pub fn set_action_permitted(&mut self, cx: &mut Cx, permitted: bool) {
        self.runtime_action_permitted = permitted;
        if self.action_permitted != permitted {
            self.action_permitted = permitted;
            self.sync_action_button(cx);
            self.redraw(cx);
        }
    }

    pub fn set_enabled(&mut self, cx: &mut Cx, enabled: bool) {
        self.runtime_enabled = enabled;
        if self.enabled != enabled {
            self.enabled = enabled;
            self.sync_action_button(cx);
            self.redraw(cx);
        }
    }

    pub fn set_copy(&mut self, cx: &mut Cx, title: &str, description: &str, action_text: &str) {
        self.title.set(title);
        self.description.set(description);
        self.action_text.set(action_text);
        self.sync_action_button(cx);
        self.redraw(cx);
    }

    /// Registers an optional widget (such as a `KitTextInput` or `KitSearchInput`) that receives
    /// keyboard focus after `ClearFilter` is activated.
    pub fn set_focus_return_target(&mut self, target: &WidgetRef) {
        self.focus_return_target = target.downgrade();
    }

    fn restore_registered_focus(&self, cx: &mut Cx) {
        let Some(target) = self.focus_return_target.upgrade() else {
            return;
        };
        if !target.visible() {
            return;
        }
        let kit_in = target.as_kit_text_input();
        if kit_in.borrow().is_some() {
            kit_in.focus(cx);
            return;
        }
        #[cfg(feature = "forms")]
        {
            use crate::components::search_input::KitSearchInputWidgetRefExt;
            let srch = target.as_kit_search_input();
            if srch.borrow().is_some() {
                srch.focus(cx);
                return;
            }
        }
        let area = target.area();
        if !area.is_empty() && area.is_valid(cx) {
            cx.set_key_focus(area);
        }
    }
}

impl ScriptHook for KitEmptyState {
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
        let is_reload = apply.is_reload();
        if !self.seeded && !is_reload {
            self.seeded = true;
            self.runtime_visible = self.visible;
            self.runtime_enabled = self.enabled;
            self.runtime_loading = self.loading;
            self.runtime_action_permitted = self.action_permitted;
            self.runtime_kind = Self::decode_kind(self.kind_code);
        } else if is_reload && self.seeded {
            self.visible = self.runtime_visible;
            self.enabled = self.runtime_enabled;
            self.loading = self.runtime_loading;
            self.action_permitted = self.runtime_action_permitted;
            self.kind_code = Self::encode_kind(self.runtime_kind);
        } else {
            self.runtime_visible = self.visible;
            self.runtime_enabled = self.enabled;
            self.runtime_loading = self.loading;
            self.runtime_action_permitted = self.action_permitted;
            self.runtime_kind = Self::decode_kind(self.kind_code);
        }
        vm.with_cx_mut(|cx| self.sync_action_button(cx));
    }
}

impl WidgetNode for KitEmptyState {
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
        self.action_btn.redraw(cx);
    }

    fn children(&self, visit: &mut dyn FnMut(LiveId, WidgetRef)) {
        if self.has_active_action() {
            visit(live_id!(action_btn), self.action_btn.clone());
        }
    }

    fn find_widgets_from_point(&self, cx: &Cx, point: DVec2, found: &mut dyn FnMut(&WidgetRef)) {
        if self.has_active_action() {
            self.action_btn.find_widgets_from_point(cx, point, found);
        }
    }

    fn selection_text_len(&self) -> usize {
        self.text_spans.text_len(self.visible && !self.loading)
    }

    fn selection_point_to_char_index(&self, cx: &Cx, abs: DVec2) -> Option<usize> {
        self.text_spans.point_to_char_index(
            cx,
            self.visible && !self.loading,
            Some(self.draw_card.area()),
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
        self.text_spans.get_full_text(self.visible && !self.loading)
    }
}

impl Widget for KitEmptyState {
    fn semantics(&self, _cx: &Cx, node: &mut a11y_tree::Node) {
        let res = self.resolution();
        node.role = if !res.suppress_for_loading && self.runtime_kind == EmptyStateKind::Error {
            a11y_tree::Role::Alert
        } else {
            a11y_tree::Role::Status
        };
        node.states
            .set(a11y_tree::States::BUSY, res.suppress_for_loading);
        node.states.set(a11y_tree::States::HIDDEN, !self.visible);
        if res.suppress_for_loading {
            // Never announce premature "No data" while loading!
            let custom = self.a11y_name.as_ref().trim();
            let loading_name = if custom.is_empty() {
                "Loading content"
            } else {
                custom
            };
            makepad_platform::a11y::set_string(&mut node.name, loading_name);
        } else {
            let summary = if res.description.is_empty() {
                res.title
            } else {
                format!("{} — {}", res.title, res.description)
            };
            makepad_platform::a11y::set_string(&mut node.name, &summary);
        }
    }

    fn is_interactive(&self) -> bool {
        false
    }

    fn handle_event(&mut self, cx: &mut Cx, event: &Event, scope: &mut Scope) {
        if !self.visible || self.loading {
            return;
        }
        let Some(intent) = self.resolution().action_intent else {
            return;
        };
        let btn_acts = cx.capture_actions(|cx| {
            self.action_btn.handle_event(cx, event, scope);
        });
        if self.enabled && self.action_btn.as_button().clicked(&btn_acts) {
            if intent == EmptyStateActionIntent::ClearFilter {
                self.restore_registered_focus(cx);
            }
            cx.widget_action(self.uid, KitEmptyStateAction::ActionTriggered(intent));
        }
    }

    fn draw_walk(&mut self, cx: &mut Cx2d, scope: &mut Scope, walk: Walk) -> DrawStep {
        if !self.visible {
            return DrawStep::done();
        }
        self.text_spans.begin_draw(cx, &mut self.draw_selection);
        let res = self.resolution();
        self.draw_card.loading = if res.suppress_for_loading { 1.0 } else { 0.0 };

        self.draw_card.begin(
            cx,
            walk,
            Layout {
                flow: Flow::Down,
                align: Align { x: 0.5, y: 0.5 },
                padding: Inset {
                    left: MD.pad_x_px as f64,
                    right: MD.pad_x_px as f64,
                    top: MD.pad_y_px as f64,
                    bottom: MD.pad_y_px as f64,
                },
                spacing: MD.gap_px as f64,
                clip_x: false,
                clip_y: false,
                ..Default::default()
            },
        );

        if res.suppress_for_loading {
            // Quiet loading frame: reserves stable vertical footprint without flashing "No data"!
            cx.walk_turtle(Walk::fixed(120.0, 76.0));
            self.draw_card.end(cx);
            return DrawStep::done();
        }

        // 36×36 rounded icon badge
        self.draw_icon_box.is_error = if self.runtime_kind == EmptyStateKind::Error {
            1.0
        } else {
            0.0
        };
        let box_side = MD.icon_box_px as f64;
        self.draw_icon_box.begin(
            cx,
            Walk::fixed(box_side, box_side),
            Layout {
                align: Align { x: 0.5, y: 0.5 },
                clip_x: false,
                clip_y: false,
                ..Default::default()
            },
        );
        let icon_ref = match self.runtime_kind {
            EmptyStateKind::InitialEmpty => &mut self.icon_initial,
            EmptyStateKind::FilteredEmpty => &mut self.icon_filtered,
            EmptyStateKind::NoPermission => &mut self.icon_no_perm,
            EmptyStateKind::Error => &mut self.icon_error,
        };
        let _ = icon_ref.as_kit_icon().borrow();
        let _ = icon_ref.draw_walk(cx, scope, Walk::fit());
        self.draw_icon_box.end(cx);

        let max_text_w = cx.turtle().inner_width().clamp(80.0, 380.0);

        // Centered title (single centered fixed-width box prevents double-centering!)
        let tlaid = self.draw_title.layout(
            cx.cx.cx,
            0.0,
            0.0,
            Some((max_text_w as f32) / self.draw_title.font_scale.max(0.0001)),
            true,
            Align { x: 0.5, y: 0.0 },
            &res.title,
        );
        let title_h = ((tlaid.size_in_lpxs.height * self.draw_title.font_scale) as f64).max(18.0);
        let trect = self
            .draw_title
            .draw_walk_laidout(cx, Walk::fixed(max_text_w, title_h), &tlaid);
        self.text_spans.push_laidout(
            cx,
            &mut self.draw_selection,
            trect,
            tlaid,
            &res.title,
            None,
            self.draw_title.font_scale,
            self.draw_title.ink_centered,
            "\n",
        );

        // Centered description
        if !res.description.is_empty() {
            let dlaid = self.draw_description.layout(
                cx.cx.cx,
                0.0,
                0.0,
                Some((max_text_w as f32) / self.draw_description.font_scale.max(0.0001)),
                true,
                Align { x: 0.5, y: 0.0 },
                &res.description,
            );
            let desc_h =
                ((dlaid.size_in_lpxs.height * self.draw_description.font_scale) as f64).max(18.0);
            let drect = self.draw_description.draw_walk_laidout(
                cx,
                Walk::fixed(max_text_w, desc_h),
                &dlaid,
            );
            self.text_spans.push_laidout(
                cx,
                &mut self.draw_selection,
                drect,
                dlaid,
                &res.description,
                None,
                self.draw_description.font_scale,
                self.draw_description.ink_centered,
                "\n",
            );
        }

        // Permitted CTA button (preserve its configured 32px height via `action_btn.walk`!)
        if let Some(label) = res.action_label.as_deref() {
            cx.walk_turtle(Walk::fixed(1.0, 4.0));
            self.action_btn.set_text(cx.cx.cx, label);
            self.action_btn
                .as_button()
                .set_disabled(cx.cx.cx, !self.enabled);
            let bw = self.action_btn.walk(cx.cx.cx);
            let _ = self.action_btn.draw_walk(cx, scope, bw);
        }

        self.draw_card.end(cx);
        DrawStep::done()
    }
}

impl KitEmptyStateRef {
    pub fn action_triggered(&self, actions: &Actions) -> Option<EmptyStateActionIntent> {
        let uid = self.borrow()?.widget_uid();
        for act in actions.filter_widget_actions_cast::<KitEmptyStateAction>(uid) {
            if let KitEmptyStateAction::ActionTriggered(intent) = act {
                return Some(intent);
            }
        }
        None
    }

    pub fn kind(&self) -> EmptyStateKind {
        self.borrow()
            .map(|inner| inner.kind())
            .unwrap_or(EmptyStateKind::InitialEmpty)
    }

    pub fn is_loading(&self) -> bool {
        self.borrow().is_some_and(|inner| inner.loading)
    }

    pub fn set_kind(&self, cx: &mut Cx, kind: EmptyStateKind) {
        if let Some(mut inner) = self.borrow_mut() {
            inner.set_kind(cx, kind);
        }
    }

    pub fn set_loading(&self, cx: &mut Cx, loading: bool) {
        if let Some(mut inner) = self.borrow_mut() {
            inner.set_loading(cx, loading);
        }
    }

    pub fn set_action_permitted(&self, cx: &mut Cx, permitted: bool) {
        if let Some(mut inner) = self.borrow_mut() {
            inner.set_action_permitted(cx, permitted);
        }
    }

    pub fn set_enabled(&self, cx: &mut Cx, enabled: bool) {
        if let Some(mut inner) = self.borrow_mut() {
            inner.set_enabled(cx, enabled);
        }
    }

    pub fn set_copy(&self, cx: &mut Cx, title: &str, description: &str, action_text: &str) {
        if let Some(mut inner) = self.borrow_mut() {
            inner.set_copy(cx, title, description, action_text);
        }
    }

    pub fn set_focus_return_target(&self, target: &WidgetRef) {
        if let Some(mut inner) = self.borrow_mut() {
            inner.set_focus_return_target(target);
        }
    }
}
