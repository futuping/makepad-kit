//! Non-modal per-window notification toaster (`K-023 KitToast`, `features = ["feedback"]`)
//! aligned with `shadcn/ui` Base (`base-nova` Sonner `356px` popover card, `10px` radius,
//! `shadow-md`, `16px` tone icon, action button & close button).
//!
//! Enforces stable-ID deduplication, on-screen visible cap with FIFO excess queue,
//! deterministic & event-driven countdown pausing on pointer hover or keyboard focus and
//! resuming remaining duration on leave, single-removal guarantee on same-frame manual close
//! and timeout races, zero focus theft on show/update/timeout, and complete timer teardown
//! on queue empty, hide, or unmount/drop.
use crate::makepad_widgets::*;
pub use makepad_kit_model::{
    ToastDismissReason, ToastEnqueueOutcome, ToastEntry, ToastMetrics, ToastQueue, ToastSpec,
    ToastTone,
};

const MD: ToastMetrics = ToastMetrics::DEFAULT;
const TIMER_STEP_SECONDS: f64 = 0.100;
const TIMER_STEP_MS: u64 = 100;

#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub enum KitToastAction {
    #[default]
    None,
    Shown {
        id: String,
        outcome: ToastEnqueueOutcome,
    },
    ActionClicked {
        id: String,
    },
    Dismissed {
        id: String,
        reason: ToastDismissReason,
    },
}

script_mod! {
    use mod.prelude.widgets_internal.*
    use mod.widgets.*
    let p = mod.kit.palette

    mod.kit.DrawKitToastCardBase = #(DrawKitToastCard::script_component(vm))
    set_type_default() do #(DrawKitToastCard::script_shader(vm)){
        ..mod.draw.DrawQuad
    }

    mod.kit.KitToastCardBase = #(KitToastCard::register_widget(vm))
    mod.kit.KitToastCard = set_type_default() do mod.kit.KitToastCardBase{
        width: #(MD.width_px as f64)
        height: Fit
        padding: Inset{
            left: #(MD.pad_x_px as f64)
            right: #(MD.pad_x_px as f64)
            top: #(MD.pad_y_px as f64)
            bottom: #(MD.pad_y_px as f64)
        }
        flow: Right
        align: Align{ x: 0.0 y: 0.5 }
        spacing: #(MD.gap_px as f64)
        clip_x: false
        clip_y: false

        title_color: p.foreground
        desc_color: p.muted
        info_color: p.info_ink
        success_color: p.success_ink
        warning_color: p.warning_ink
        destructive_color: p.destructive_ink

        icon_default: mod.kit.KitIcon{
            draw_icon +: { svg: mod.kit.icons.info color: p.foreground }
        }
        icon_info: mod.kit.KitIcon{
            draw_icon +: { svg: mod.kit.icons.info color: p.info_ink }
        }
        icon_success: mod.kit.KitIcon{
            draw_icon +: { svg: mod.kit.icons.circle_check color: p.success_ink }
        }
        icon_warning: mod.kit.KitIcon{
            draw_icon +: { svg: mod.kit.icons.triangle_alert color: p.warning_ink }
        }
        icon_destructive: mod.kit.KitIcon{
            draw_icon +: { svg: mod.kit.icons.circle_alert color: p.destructive_ink }
        }

        action_btn: mod.kit.KitButtonOutline{
            height: #(MD.action_height_px as f64)
            padding: Inset{ left: 8.0 right: 8.0 top: 0.0 bottom: 0.0 }
            draw_bg +: { border_radius: #(MD.action_radius_px as f64) }
            draw_text +: { text_style: mod.kit.medium{ font_size: #(12.0 * 0.75) } }
            text: ""
        }

        close_btn: mod.kit.KitIconButtonGhost{
            width: #(MD.close_side_px as f64)
            height: #(MD.close_side_px as f64)
            draw_bg +: { border_radius: 7.0 }
            a11y_name: "Dismiss notification"
            draw_icon +: {
                svg: mod.kit.icons.close
                color: p.muted
            }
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
                font_size: #(MD.description_font_px * 0.75)
                line_spacing: 1.3
            }
        }

        draw_bg +: {
            border_radius: #(MD.radius_px as f64)
            fill_color: uniform(p.popover)
            stroke_color: uniform(p.popover_stroke)
            destructive_stroke: uniform(p.invalid_stroke)

            vertex: fn() {
                self.vertex_pos = self.clip_and_transform_vertex(
                    self.rect_pos - vec2(10.0, 6.0),
                    self.rect_size + vec2(20.0, 20.0)
                )
            }

            pixel: fn() {
                let q = self.pos * (self.rect_size + vec2(20.0, 20.0)) - vec2(10.0, 6.0)
                let dpi = max(self.draw_pass.dpi_factor, 0.001)
                let origin = self.rect_pos + self.draw_list.view_shift
                let lo = floor(origin * dpi + vec2(0.5)) / dpi - origin
                let hi = floor((origin + self.rect_size) * dpi + vec2(0.5)) / dpi - origin
                let r = min(self.border_radius, min(hi.x - lo.x, hi.y - lo.y) * 0.5)
                let d = abs(q - (lo + hi) * 0.5) - (hi - lo) * 0.5 + vec2(r)
                let dist = length(max(d, vec2(0.0))) + min(max(d.x, d.y), 0.0) - r

                let ds = abs(q - vec2(0.0, 3.0) - (lo + hi) * 0.5) - (hi - lo) * 0.5 + vec2(r)
                let sdist = length(max(ds, vec2(0.0))) + min(max(ds.x, ds.y), 0.0) - r
                let shadow_a = pow(clamp(1.0 - max(sdist, 0.0) / 10.0, 0.0, 1.0), 2.0) * 0.14

                let outside = clamp(0.5 - dist * dpi, 0.0, 1.0)
                let inside = clamp(0.5 - (dist + 1.0) * dpi, 0.0, 1.0)
                let stroke = mix(self.stroke_color, self.destructive_stroke, self.is_destructive)
                let card = Pal.premul(self.fill_color) * inside
                    + Pal.premul(stroke) * (outside - inside)
                let shadow = vec4(0.0, 0.0, 0.0, shadow_a) * (1.0 - outside)
                return card + shadow
            }
        }
    }

    mod.kit.KitToastBase = #(KitToast::register_widget(vm))
    mod.kit.KitToast = set_type_default() do mod.kit.KitToastBase{
        width: 0.0
        height: 0.0
        clip_x: false
        clip_y: false
        visible: true
        auto_timer: true
        max_visible: 3
        card_template: mod.kit.KitToastCard{}
    }

    mod.kit.KitToaster = mod.kit.KitToast{}
}

#[derive(Script, ScriptHook)]
#[repr(C)]
pub struct DrawKitToastCard {
    #[deref]
    draw_super: DrawQuad,
    #[live(10.0)]
    pub border_radius: f32,
    #[live(0.0)]
    pub is_destructive: f32,
}

#[derive(Script, ScriptHook, WidgetRef, WidgetSet, WidgetRegister)]
pub struct KitToastCard {
    #[uid]
    uid: WidgetUid,
    #[source]
    source: ScriptObjectRef,
    #[walk]
    walk: Walk,
    #[layout]
    layout: Layout,
    #[live]
    draw_bg: DrawKitToastCard,
    #[live]
    draw_selection: DrawColor,
    #[live]
    draw_title: DrawText,
    #[live]
    draw_description: DrawText,

    #[live]
    title_color: Vec4f,
    #[live]
    desc_color: Vec4f,
    #[live]
    info_color: Vec4f,
    #[live]
    success_color: Vec4f,
    #[live]
    warning_color: Vec4f,
    #[live]
    destructive_color: Vec4f,

    #[live]
    icon_default: WidgetRef,
    #[live]
    icon_info: WidgetRef,
    #[live]
    icon_success: WidgetRef,
    #[live]
    icon_warning: WidgetRef,
    #[live]
    icon_destructive: WidgetRef,
    #[live]
    action_btn: WidgetRef,
    #[live]
    close_btn: WidgetRef,

    #[rust]
    visible_flag: bool,
    #[rust]
    spec: Option<ToastSpec>,
    #[rust]
    text_spans: crate::selection::LaidoutSpanGroup,
}

impl WidgetNode for KitToastCard {
    fn widget_uid(&self) -> WidgetUid {
        self.uid
    }

    fn walk(&mut self, _cx: &mut Cx) -> Walk {
        self.walk
    }

    fn area(&self) -> Area {
        self.draw_bg.area()
    }

    fn visible(&self) -> bool {
        self.visible_flag
    }

    fn set_visible(&mut self, cx: &mut Cx, visible: bool) {
        self.visible_flag = visible;
        self.redraw(cx);
    }

    fn redraw(&mut self, cx: &mut Cx) {
        self.draw_bg.redraw(cx);
        self.action_btn.redraw(cx);
        self.close_btn.redraw(cx);
    }

    fn children(&self, visit: &mut dyn FnMut(LiveId, WidgetRef)) {
        visit(live_id!(action_btn), self.action_btn.clone());
        visit(live_id!(close_btn), self.close_btn.clone());
    }

    fn cancel_children_impl(&self, visit: &mut dyn FnMut(LiveId, WidgetRef)) -> bool {
        if !self.visible_flag {
            return true;
        }
        visit(live_id!(action_btn), self.action_btn.clone());
        visit(live_id!(close_btn), self.close_btn.clone());
        true
    }

    fn find_widgets_from_point(&self, cx: &Cx, point: DVec2, found: &mut dyn FnMut(&WidgetRef)) {
        if !self.visible_flag {
            return;
        }
        self.action_btn.find_widgets_from_point(cx, point, found);
        self.close_btn.find_widgets_from_point(cx, point, found);
    }

    fn selection_text_len(&self) -> usize {
        self.text_spans.text_len(self.visible_flag)
    }

    fn selection_point_to_char_index(&self, cx: &Cx, abs: DVec2) -> Option<usize> {
        self.text_spans
            .point_to_char_index(cx, self.visible_flag, Some(self.draw_bg.area()), abs)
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
        self.text_spans.get_full_text(self.visible_flag)
    }
}

impl KitToastCard {
    fn apply_spec(&mut self, cx: &mut Cx, spec: ToastSpec) {
        self.visible_flag = true;
        let has_action = spec
            .action_label
            .as_ref()
            .is_some_and(|s| !s.trim().is_empty());
        self.action_btn.set_visible(cx, has_action);
        if let Some(lbl) = &spec.action_label {
            self.action_btn.as_button().set_text(cx, lbl);
        }
        self.close_btn.set_visible(cx, spec.dismissable);
        self.close_btn.set_disabled(cx, !spec.dismissable);
        self.spec = Some(spec);
    }

    fn has_key_focus_inside(&self, cx: &Cx) -> bool {
        if !self.visible_flag {
            return false;
        }
        let aa = self.action_btn.area();
        let ca = self.close_btn.area();
        (!aa.is_empty() && cx.has_key_focus(aa)) || (!ca.is_empty() && cx.has_key_focus(ca))
    }

    fn active_icon(&self, tone: ToastTone) -> &WidgetRef {
        match tone {
            ToastTone::Default => &self.icon_default,
            ToastTone::Info => &self.icon_info,
            ToastTone::Success => &self.icon_success,
            ToastTone::Warning => &self.icon_warning,
            ToastTone::Destructive => &self.icon_destructive,
        }
    }
}

impl Widget for KitToastCard {
    fn semantics(&self, _cx: &Cx, node: &mut a11y_tree::Node) {
        let Some(spec) = &self.spec else {
            node.states.set(a11y_tree::States::HIDDEN, true);
            return;
        };
        if spec.tone.is_urgent() {
            node.role = a11y_tree::Role::Alert;
            node.live = a11y_tree::Live::Assertive;
        } else {
            node.role = a11y_tree::Role::Status;
            node.live = a11y_tree::Live::Polite;
        }
        node.states
            .set(a11y_tree::States::HIDDEN, !self.visible_flag);
        makepad_platform::a11y::set_string(&mut node.name, &spec.accessible_summary());
    }

    fn is_interactive(&self) -> bool {
        false
    }

    fn handle_event(&mut self, _cx: &mut Cx, _event: &Event, _scope: &mut Scope) {}

    fn draw_walk(&mut self, cx: &mut Cx2d, scope: &mut Scope, walk: Walk) -> DrawStep {
        if !self.visible_flag {
            return DrawStep::done();
        }
        let Some(spec) = self.spec.clone() else {
            return DrawStep::done();
        };
        self.text_spans.begin_draw(cx, &mut self.draw_selection);

        self.draw_bg.is_destructive = if spec.tone == ToastTone::Destructive {
            1.0
        } else {
            0.0
        };
        self.draw_title.color = if spec.tone == ToastTone::Destructive {
            self.destructive_color
        } else {
            self.title_color
        };
        self.draw_description.color = self.desc_color;

        let card_w = match walk.width {
            Size::Fixed(w) if w > 0.0 => w,
            _ => MD.width_px as f64,
        };
        let pad_x = self.layout.padding.left + self.layout.padding.right;
        let icon_w = MD.icon_px as f64;
        let gap = MD.gap_px as f64;
        let has_action = spec
            .action_label
            .as_ref()
            .is_some_and(|s| !s.trim().is_empty());
        let action_reserve = if has_action {
            let approx_text_w: f64 = spec
                .action_label
                .as_deref()
                .unwrap_or("")
                .chars()
                .map(|ch| if ch.is_ascii() { 6.8 } else { 13.5 })
                .sum();
            (approx_text_w + 20.0).max(48.0) + gap
        } else {
            0.0
        };
        let close_reserve = if spec.dismissable {
            MD.close_side_px as f64 + gap
        } else {
            0.0
        };
        let text_w = (card_w - pad_x - icon_w - gap - action_reserve - close_reserve).max(72.0);

        self.draw_bg.begin(
            cx,
            Walk {
                width: Size::Fixed(card_w),
                height: Size::fit(),
                ..Default::default()
            },
            self.layout,
        );

        cx.begin_turtle(
            Walk {
                width: Size::Fixed(icon_w),
                height: Size::Fixed(18.0),
                ..Default::default()
            },
            Layout {
                align: Align { x: 0.5, y: 0.5 },
                clip_x: false,
                clip_y: false,
                ..Default::default()
            },
        );
        let icon_ref = self.active_icon(spec.tone).clone();
        let _ = icon_ref.draw_walk(cx, scope, Walk::fit());
        cx.end_turtle();

        let deferred_text = cx.defer_walk_turtle(Walk::fill_fit());

        if has_action {
            let aw = self.action_btn.walk(cx.cx);
            let _ = self.action_btn.draw_walk(cx, scope, aw);
        }
        if spec.dismissable {
            let cw = self.close_btn.walk(cx.cx);
            let _ = self.close_btn.draw_walk(cx, scope, cw);
        }

        let text_box = deferred_text.map_or(
            Walk {
                width: Size::Fixed(text_w),
                height: Size::fit(),
                ..Default::default()
            },
            |mut dw| dw.resolve(cx),
        );
        let resolved_text_w = match text_box.width {
            Size::Fixed(w) if w.is_finite() && w > 1.0 => w,
            _ => text_w,
        };
        cx.begin_turtle(
            Walk {
                height: Size::fit(),
                ..text_box
            },
            Layout {
                flow: Flow::Down,
                spacing: 2.0,
                clip_x: false,
                clip_y: false,
                ..Default::default()
            },
        );
        if !spec.title.trim().is_empty() {
            let laid = self.draw_title.layout(
                cx,
                0.0,
                0.0,
                Some(resolved_text_w as f32),
                true,
                Align::default(),
                &spec.title,
            );
            let rect = self.draw_title.draw_walk_laidout(cx, Walk::fit(), &laid);
            self.text_spans.push_laidout(
                cx,
                &mut self.draw_selection,
                rect,
                laid,
                &spec.title,
                None,
                self.draw_title.font_scale,
                self.draw_title.ink_centered,
                "\n",
            );
        }
        if !spec.description.trim().is_empty() {
            let laid = self.draw_description.layout(
                cx,
                0.0,
                0.0,
                Some(resolved_text_w as f32),
                true,
                Align::default(),
                &spec.description,
            );
            let rect = self
                .draw_description
                .draw_walk_laidout(cx, Walk::fit(), &laid);
            self.text_spans.push_laidout(
                cx,
                &mut self.draw_selection,
                rect,
                laid,
                &spec.description,
                None,
                self.draw_description.font_scale,
                self.draw_description.ink_centered,
                "\n",
            );
        }
        cx.end_turtle();

        self.draw_bg.end(cx);
        DrawStep::done()
    }
}

#[derive(Script, WidgetRef, WidgetSet, WidgetRegister)]
pub struct KitToast {
    #[uid]
    uid: WidgetUid,
    #[source]
    source: ScriptObjectRef,
    #[walk]
    walk: Walk,
    #[layout]
    layout: Layout,
    #[rust]
    area: Area,
    #[rust]
    draw_list: Option<DrawList2d>,

    #[live(true)]
    pub visible: bool,
    #[live(true)]
    pub auto_timer: bool,
    #[live(3)]
    pub max_visible: usize,
    #[live]
    card_template: ScriptObjectRef,

    #[rust]
    seeded: bool,
    #[rust]
    runtime_visible: bool,
    #[rust]
    runtime_auto_timer: bool,
    #[rust]
    runtime_max_visible: usize,
    #[rust]
    queue: ToastQueue,
    #[rust]
    card_widgets: Vec<WidgetRef>,
    #[rust]
    pointer_hovered: bool,
    #[rust]
    tick_timer: Timer,
}

impl Drop for KitToast {
    fn drop(&mut self) {
        self.tick_timer = Timer::default();
    }
}

impl WidgetNode for KitToast {
    fn widget_uid(&self) -> WidgetUid {
        self.uid
    }

    fn walk(&mut self, _cx: &mut Cx) -> Walk {
        Walk::empty()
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
            if !visible {
                self.stop_timer(cx);
            } else {
                self.reconcile_timer(cx);
            }
            self.redraw(cx);
        }
    }

    fn redraw(&mut self, cx: &mut Cx) {
        if let Some(dl) = &self.draw_list {
            dl.redraw(cx);
        }
        self.area.redraw(cx);
    }

    fn children(&self, visit: &mut dyn FnMut(LiveId, WidgetRef)) {
        let vis_len = self.queue.visible().len();
        for (i, card) in self.card_widgets.iter().take(vis_len).enumerate() {
            visit(LiveId::from_num(live_id!(toast).0, i as u64), card.clone());
        }
    }

    fn cancel_children_impl(&self, visit: &mut dyn FnMut(LiveId, WidgetRef)) -> bool {
        if !self.visible {
            return true;
        }
        let vis_len = self.queue.visible().len();
        for (i, card) in self.card_widgets.iter().take(vis_len).enumerate() {
            visit(LiveId::from_num(live_id!(toast).0, i as u64), card.clone());
        }
        true
    }

    fn find_widgets_from_point(&self, cx: &Cx, point: DVec2, found: &mut dyn FnMut(&WidgetRef)) {
        if !self.visible {
            return;
        }
        let vis_len = self.queue.visible().len();
        for card in self.card_widgets.iter().take(vis_len) {
            card.find_widgets_from_point(cx, point, found);
        }
    }

    fn selection_text_len(&self) -> usize {
        if !self.visible
            || (crate::selection::in_selectable_host()
                && !crate::selection::in_overlay_selection_query())
        {
            return 0;
        }
        let vis_len = self.queue.visible().len();
        let parts = crate::selection::collect_child_selection_parts(
            self.card_widgets
                .iter()
                .take(vis_len)
                .map(|c| (c.clone(), "\n")),
        );
        crate::selection::parts_text_len(&parts)
    }

    fn selection_point_to_char_index(&self, cx: &Cx, abs: DVec2) -> Option<usize> {
        if !self.visible
            || (crate::selection::in_selectable_host()
                && !crate::selection::in_overlay_selection_query())
        {
            return None;
        }
        let vis_len = self.queue.visible().len();
        let parts = crate::selection::collect_child_selection_parts(
            self.card_widgets
                .iter()
                .take(vis_len)
                .map(|c| (c.clone(), "\n")),
        );
        crate::selection::parts_point_to_char_index(cx, self.area, &parts, abs)
    }

    fn selection_set(&mut self, anchor: usize, cursor: usize) {
        let vis_len = self.queue.visible().len();
        let parts = crate::selection::collect_child_selection_parts(
            self.card_widgets
                .iter()
                .take(vis_len)
                .map(|c| (c.clone(), "\n")),
        );
        crate::selection::parts_selection_set(&parts, anchor, cursor);
    }

    fn selection_clear(&mut self) {
        crate::selection::parts_selection_clear(self.card_widgets.iter().cloned());
    }

    fn selection_select_all(&mut self) {
        let vis_len = self.queue.visible().len();
        let parts = crate::selection::collect_child_selection_parts(
            self.card_widgets
                .iter()
                .take(vis_len)
                .map(|c| (c.clone(), "\n")),
        );
        crate::selection::parts_selection_select_all(&parts);
    }

    fn selection_get_text_for_range(&self, start: usize, end: usize) -> String {
        if !self.visible {
            return String::new();
        }
        let vis_len = self.queue.visible().len();
        let parts = crate::selection::collect_child_selection_parts(
            self.card_widgets
                .iter()
                .take(vis_len)
                .map(|c| (c.clone(), "\n")),
        );
        crate::selection::parts_get_text_for_range(&parts, start, end)
    }

    fn selection_get_full_text(&self) -> String {
        if !self.visible {
            return String::new();
        }
        let vis_len = self.queue.visible().len();
        let parts = crate::selection::collect_child_selection_parts(
            self.card_widgets
                .iter()
                .take(vis_len)
                .map(|c| (c.clone(), "\n")),
        );
        crate::selection::parts_get_full_text(&parts)
    }
}

impl KitToast {
    pub fn active_selection_regions(&self) -> Vec<crate::selection::SelectableRegionSpec> {
        if !self.visible {
            return Vec::new();
        }
        let vis_len = self.queue.visible().len();
        self.card_widgets
            .iter()
            .take(vis_len)
            .filter(|c| !c.is_empty() && c.visible())
            .map(|c| {
                crate::selection::SelectableRegionSpec::overlay(c.clone(), None, None, None, false)
            })
            .collect()
    }
}

impl ScriptHook for KitToast {
    fn on_after_new(&mut self, vm: &mut ScriptVm) {
        if self.draw_list.is_none() {
            self.draw_list = Some(DrawList2d::script_new(vm));
        }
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
        if self.draw_list.is_none() {
            self.draw_list = Some(DrawList2d::script_new(vm));
        }
        let is_reload = apply.is_reload();
        if !self.seeded && !is_reload {
            self.seeded = true;
            self.runtime_visible = self.visible;
            self.runtime_auto_timer = self.auto_timer;
            self.runtime_max_visible = self.max_visible.max(1);
            self.queue = ToastQueue::new(self.runtime_max_visible);
        } else if is_reload {
            self.visible = self.runtime_visible;
            self.auto_timer = self.runtime_auto_timer;
            self.max_visible = self.runtime_max_visible;
            self.queue.set_max_visible(self.runtime_max_visible);
            // Rebuild card widgets with freshly reloaded palette shaders while preserving queue!
            self.card_widgets.clear();
        } else {
            self.runtime_visible = self.visible;
            self.runtime_auto_timer = self.auto_timer;
            self.runtime_max_visible = self.max_visible.max(1);
            self.queue.set_max_visible(self.runtime_max_visible);
        }
        self.sync_card_widgets(vm);
        vm.with_cx_mut(|cx| {
            self.reconcile_timer(cx);
            self.redraw(cx);
        });
    }
}

impl KitToast {
    fn stop_timer(&mut self, cx: &mut Cx) {
        if !self.tick_timer.is_empty() {
            cx.stop_timer(self.tick_timer);
            self.tick_timer = Timer::default();
        }
    }

    fn reconcile_timer(&mut self, cx: &mut Cx) {
        if self.visible && self.auto_timer && self.queue.needs_timer_tick() {
            if self.tick_timer.is_empty() {
                self.tick_timer = cx.start_interval(TIMER_STEP_SECONDS);
            }
        } else {
            self.stop_timer(cx);
        }
    }

    pub fn set_auto_timer(&mut self, cx: &mut Cx, auto_timer: bool) {
        self.auto_timer = auto_timer;
        self.runtime_auto_timer = auto_timer;
        self.reconcile_timer(cx);
    }

    pub fn is_auto_timer(&self) -> bool {
        self.auto_timer
    }

    fn ensure_card_widgets(&mut self, cx: &mut Cx) {
        let needed = self.queue.visible().len();
        if self.card_widgets.len() < needed && !self.card_template.is_zero() {
            let tpl = self.card_template.clone();
            while self.card_widgets.len() < needed {
                let card =
                    cx.with_vm(|vm| WidgetRef::script_from_value(vm, tpl.as_object().into()));
                self.card_widgets.push(card);
            }
        }
        for (i, card) in self.card_widgets.iter().enumerate() {
            if let Some(mut c) = card.borrow_mut::<KitToastCard>() {
                if let Some(entry) = self.queue.visible().get(i) {
                    c.apply_spec(cx, entry.spec.clone());
                } else {
                    c.visible_flag = false;
                }
            }
        }
        cx.widget_tree_mark_dirty(self.uid);
    }

    fn sync_card_widgets(&mut self, vm: &mut ScriptVm) {
        let needed = self.queue.visible().len();
        if self.card_widgets.len() < needed && !self.card_template.is_zero() {
            let tpl = self.card_template.clone();
            while self.card_widgets.len() < needed {
                let card = WidgetRef::script_from_value(vm, tpl.as_object().into());
                self.card_widgets.push(card);
            }
        }
        vm.with_cx_mut(|cx| {
            for (i, card) in self.card_widgets.iter().enumerate() {
                if let Some(mut c) = card.borrow_mut::<KitToastCard>() {
                    if let Some(entry) = self.queue.visible().get(i) {
                        c.apply_spec(cx, entry.spec.clone());
                    } else {
                        c.visible_flag = false;
                    }
                }
            }
            cx.widget_tree_mark_dirty(self.uid);
        });
    }

    fn any_card_has_key_focus(&self, cx: &Cx) -> bool {
        let vis_len = self.queue.visible().len();
        self.card_widgets.iter().take(vis_len).any(|w| {
            w.borrow::<KitToastCard>()
                .is_some_and(|c| c.has_key_focus_inside(cx))
        })
    }

    fn refresh_pause_state(&mut self, cx: &mut Cx) {
        if self.queue.visible().is_empty() {
            self.pointer_hovered = false;
        }
        let should_pause = self.pointer_hovered || self.any_card_has_key_focus(cx);
        if self.queue.is_paused() != should_pause {
            self.queue.set_paused(should_pause);
            self.reconcile_timer(cx);
        }
    }

    /// Enqueues or updates a toast by stable `ToastSpec::id`.
    /// Never steals keyboard focus from the user's active control.
    pub fn show(&mut self, cx: &mut Cx, spec: ToastSpec) -> ToastEnqueueOutcome {
        let id = spec.id.clone();
        let outcome = self.queue.enqueue(spec);
        if outcome != ToastEnqueueOutcome::IgnoredEmptyId {
            self.ensure_card_widgets(cx);
            self.refresh_pause_state(cx);
            self.reconcile_timer(cx);
            cx.widget_action(self.uid, KitToastAction::Shown { id, outcome });
            self.redraw(cx);
        }
        outcome
    }

    pub fn dismiss(&mut self, cx: &mut Cx, id: &str) -> bool {
        self.dismiss_with_reason(cx, id, ToastDismissReason::ManualClose)
    }

    fn dismiss_with_reason(&mut self, cx: &mut Cx, id: &str, reason: ToastDismissReason) -> bool {
        let focused_this_card = self
            .queue
            .visible()
            .iter()
            .position(|e| e.spec.id == id)
            .and_then(|idx| self.card_widgets.get(idx))
            .and_then(|w| {
                w.borrow::<KitToastCard>()
                    .map(|c| c.has_key_focus_inside(cx))
            })
            .unwrap_or(false);

        let Some(removed) = self.queue.dismiss(id, reason) else {
            return false;
        };
        if focused_this_card {
            cx.set_key_focus(Area::Empty);
        }
        self.ensure_card_widgets(cx);
        self.refresh_pause_state(cx);
        self.reconcile_timer(cx);
        cx.widget_action(
            self.uid,
            KitToastAction::Dismissed {
                id: removed.id,
                reason,
            },
        );
        self.redraw(cx);
        true
    }

    pub fn clear_all(&mut self, cx: &mut Cx) -> usize {
        let had_focus = self.any_card_has_key_focus(cx);
        let removed = self.queue.clear_all();
        if had_focus {
            cx.set_key_focus(Area::Empty);
        }
        self.pointer_hovered = false;
        self.stop_timer(cx);
        self.ensure_card_widgets(cx);
        let count = removed.len();
        for (spec, reason) in removed {
            cx.widget_action(
                self.uid,
                KitToastAction::Dismissed {
                    id: spec.id,
                    reason,
                },
            );
        }
        self.redraw(cx);
        count
    }

    /// Advances toast countdowns deterministically by `delta_ms` (respecting hover/focus pause).
    pub fn advance_time_ms(&mut self, cx: &mut Cx, delta_ms: u64) -> Vec<String> {
        self.refresh_pause_state(cx);
        let expired = self.queue.advance_ms(delta_ms);
        if expired.is_empty() {
            self.reconcile_timer(cx);
            return Vec::new();
        }
        let mut ids = Vec::with_capacity(expired.len());
        for (spec, reason) in expired {
            ids.push(spec.id.clone());
            cx.widget_action(
                self.uid,
                KitToastAction::Dismissed {
                    id: spec.id,
                    reason,
                },
            );
        }
        self.ensure_card_widgets(cx);
        self.refresh_pause_state(cx);
        self.reconcile_timer(cx);
        self.redraw(cx);
        ids
    }

    /// Tears down all active timers and clears the queue on window/host shutdown.
    pub fn teardown(&mut self, cx: &mut Cx) {
        self.stop_timer(cx);
        let _ = self.queue.clear_all();
        self.pointer_hovered = false;
        self.ensure_card_widgets(cx);
        self.redraw(cx);
    }

    pub fn visible_toasts(&self) -> &[ToastEntry] {
        self.queue.visible()
    }

    pub fn pending_count(&self) -> usize {
        self.queue.pending_len()
    }

    pub fn is_paused(&self) -> bool {
        self.queue.is_paused()
    }

    pub fn is_timer_active(&self) -> bool {
        !self.tick_timer.is_empty()
    }

    pub fn action_clicked(&self, actions: &Actions) -> Option<String> {
        for act in actions.filter_widget_actions_cast::<KitToastAction>(self.uid) {
            if let KitToastAction::ActionClicked { id } = act {
                return Some(id);
            }
        }
        None
    }

    pub fn dismissed(&self, actions: &Actions) -> Vec<(String, ToastDismissReason)> {
        actions
            .filter_widget_actions_cast::<KitToastAction>(self.uid)
            .filter_map(|act| match act {
                KitToastAction::Dismissed { id, reason } => Some((id, reason)),
                _ => None,
            })
            .collect()
    }
}

impl Widget for KitToast {
    fn is_interactive(&self) -> bool {
        false
    }

    fn handle_event(&mut self, cx: &mut Cx, event: &Event, scope: &mut Scope) {
        if matches!(event, Event::WindowClosed(_) | Event::Shutdown) {
            self.teardown(cx);
            return;
        }
        if !self.visible {
            self.stop_timer(cx);
            return;
        }
        if self.queue.visible().is_empty() {
            self.pointer_hovered = false;
            self.stop_timer(cx);
            return;
        }

        // 1. Track pointer hover over any visible toast card to pause/resume countdowns.
        if let Event::MouseMove(mm) = event {
            let vis_len = self.queue.visible().len();
            let over_any = self.card_widgets.iter().take(vis_len).any(|w| {
                let a = w.area();
                !a.is_empty() && a.rect(cx).contains(mm.abs)
            });
            if self.pointer_hovered != over_any {
                self.pointer_hovered = over_any;
                self.refresh_pause_state(cx);
            }
        }

        if matches!(event, Event::KeyFocus(_)) {
            self.refresh_pause_state(cx);
        }

        // 2. Process manual Action / Close button activations BEFORE timer ticks so a same-frame
        //    close + timeout removes the toast strictly ONCE with the user's explicit reason!
        let vis_ids: Vec<String> = self
            .queue
            .visible()
            .iter()
            .map(|e| e.spec.id.clone())
            .collect();
        let mut clicked_action_id = None;
        let mut clicked_close_id = None;
        for (idx, toast_id) in vis_ids.iter().enumerate() {
            let Some(card_w) = self.card_widgets.get(idx).cloned() else {
                continue;
            };
            let (action_btn, close_btn, has_action, dismissable) =
                if let Some(c) = card_w.borrow::<KitToastCard>() {
                    let has_act = c
                        .spec
                        .as_ref()
                        .and_then(|s| s.action_label.as_ref())
                        .is_some_and(|l| !l.trim().is_empty());
                    let dis = c.spec.as_ref().is_none_or(|s| s.dismissable);
                    (c.action_btn.clone(), c.close_btn.clone(), has_act, dis)
                } else {
                    continue;
                };
            if has_action {
                let acts = cx.capture_actions(|cx| {
                    action_btn.handle_event(cx, event, scope);
                });
                let did = action_btn.as_button().clicked(&acts);
                cx.extend_actions(acts);
                if did {
                    clicked_action_id = Some(toast_id.clone());
                    break;
                }
            }
            if dismissable {
                let acts = cx.capture_actions(|cx| {
                    close_btn.handle_event(cx, event, scope);
                });
                let did = close_btn.as_button().clicked(&acts);
                cx.extend_actions(acts);
                if did {
                    clicked_close_id = Some(toast_id.clone());
                    break;
                }
            }
        }

        if let Some(id) = clicked_action_id {
            cx.widget_action(self.uid, KitToastAction::ActionClicked { id: id.clone() });
            let _ = self.dismiss_with_reason(cx, &id, ToastDismissReason::ActionInvoked);
            return;
        }
        if let Some(id) = clicked_close_id {
            let _ = self.dismiss_with_reason(cx, &id, ToastDismissReason::ManualClose);
            return;
        }

        // 3. Real-time interval tick (only fires while `!paused && has_timed_toast`).
        if let Event::Timer(te) = event {
            if self.tick_timer.is_timer(te).is_some() {
                let _ = self.advance_time_ms(cx, TIMER_STEP_MS);
            }
        }
    }

    fn draw_walk(&mut self, cx: &mut Cx2d, scope: &mut Scope, _walk: Walk) -> DrawStep {
        if !self.visible || self.queue.visible().is_empty() {
            return DrawStep::done();
        }
        self.ensure_card_widgets(cx.cx);

        let Some(mut draw_list) = self.draw_list.take() else {
            return DrawStep::done();
        };
        let pass_size = {
            let s = cx.current_pass_size();
            if s.x > 0.0 && s.y > 0.0 {
                s
            } else {
                let t = cx.turtle().rect().size;
                if t.x > 0.0 && t.y > 0.0 {
                    t
                } else {
                    dvec2(800.0, 600.0)
                }
            }
        };

        if cx.has_overlay() {
            draw_list.begin_popup_overlay(cx);
        } else {
            draw_list.begin_always(cx);
        }

        let margin = MD.viewport_margin_px as f64;
        let card_w = (pass_size.x - 2.0 * margin)
            .max(180.0)
            .min(MD.width_px as f64);

        cx.begin_root_turtle(pass_size, Layout::flow_down());
        cx.begin_turtle(
            Walk::fill(),
            Layout {
                flow: Flow::Down,
                align: Align { x: 1.0, y: 1.0 },
                padding: Inset {
                    left: margin,
                    right: margin,
                    top: margin,
                    bottom: margin,
                },
                spacing: MD.stack_gap_px as f64,
                clip_x: false,
                clip_y: false,
                ..Default::default()
            },
        );

        let vis_len = self.queue.visible().len();
        for card in self.card_widgets.iter().take(vis_len) {
            let _ = card.draw_walk(
                cx,
                scope,
                Walk {
                    width: Size::Fixed(card_w),
                    height: Size::fit(),
                    ..Default::default()
                },
            );
        }

        cx.end_turtle();
        cx.end_pass_sized_turtle();
        draw_list.end(cx);
        self.draw_list = Some(draw_list);
        DrawStep::done()
    }
}

impl KitToastRef {
    pub fn show(&self, cx: &mut Cx, spec: ToastSpec) -> ToastEnqueueOutcome {
        self.borrow_mut()
            .map_or(ToastEnqueueOutcome::IgnoredEmptyId, |mut t| {
                t.show(cx, spec)
            })
    }

    pub fn dismiss(&self, cx: &mut Cx, id: &str) -> bool {
        self.borrow_mut().is_some_and(|mut t| t.dismiss(cx, id))
    }

    pub fn clear_all(&self, cx: &mut Cx) -> usize {
        self.borrow_mut().map_or(0, |mut t| t.clear_all(cx))
    }

    pub fn advance_time_ms(&self, cx: &mut Cx, delta_ms: u64) -> Vec<String> {
        self.borrow_mut()
            .map_or_else(Vec::new, |mut t| t.advance_time_ms(cx, delta_ms))
    }

    pub fn teardown(&self, cx: &mut Cx) {
        if let Some(mut t) = self.borrow_mut() {
            t.teardown(cx);
        }
    }

    pub fn set_auto_timer(&self, cx: &mut Cx, auto_timer: bool) {
        if let Some(mut t) = self.borrow_mut() {
            t.set_auto_timer(cx, auto_timer);
        }
    }

    pub fn is_auto_timer(&self) -> bool {
        self.borrow().is_some_and(|t| t.is_auto_timer())
    }

    pub fn visible_count(&self) -> usize {
        self.borrow().map_or(0, |t| t.visible_toasts().len())
    }

    pub fn visible_ids(&self) -> Vec<String> {
        self.borrow().map_or_else(Vec::new, |t| {
            t.visible_toasts()
                .iter()
                .map(|e| e.spec.id.clone())
                .collect()
        })
    }

    pub fn remaining_ms(&self, id: &str) -> Option<u64> {
        self.borrow().and_then(|t| {
            t.visible_toasts()
                .iter()
                .find(|e| e.spec.id == id)
                .map(|e| e.remaining_ms)
        })
    }

    pub fn pending_count(&self) -> usize {
        self.borrow().map_or(0, |t| t.pending_count())
    }

    pub fn is_paused(&self) -> bool {
        self.borrow().is_some_and(|t| t.is_paused())
    }

    pub fn is_timer_active(&self) -> bool {
        self.borrow().is_some_and(|t| t.is_timer_active())
    }

    pub fn action_clicked(&self, actions: &Actions) -> Option<String> {
        self.borrow().and_then(|t| t.action_clicked(actions))
    }

    pub fn dismissed(&self, actions: &Actions) -> Vec<(String, ToastDismissReason)> {
        self.borrow()
            .map_or_else(Vec::new, |t| t.dismissed(actions))
    }
}
