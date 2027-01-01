//! Semantic status & urgent alert banner (`K-024 KitAlert`, `features = ["feedback"]`)
//! aligned with `shadcn/ui` Base (`base-nova` `rounded-lg` `10px`, `1px` border, `16px` icon,
//! `14px` Medium title + `14px` Regular description).
//!
//! Combines non-color-only tone icons and readable prefixes across `Default`, `Info`,
//! `Success`, `Warning`, and `Destructive`, distinguishes polite `Role::Status` from
//! assertive `Role::Alert`, deduplicates live announcements across redraws, and wraps
//! action buttons cleanly below body text in narrow viewports or at `200%` font scale.
use crate::makepad_widgets::*;
pub use makepad_kit_model::{
    should_wrap_alert_action, AlertAnnouncementTracker, AlertMetrics, AlertTone,
};

const MD: AlertMetrics = AlertMetrics::DEFAULT;

#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub enum KitAlertAction {
    #[default]
    None,
    ActionClicked,
    Dismissed,
}

script_mod! {
    use mod.prelude.widgets_internal.*
    use mod.widgets.*
    let p = mod.kit.palette

    mod.kit.DrawKitAlertChromeBase = #(DrawKitAlertChrome::script_component(vm))
    set_type_default() do #(DrawKitAlertChrome::script_shader(vm)){
        ..mod.draw.DrawQuad
    }

    mod.kit.KitAlertBase = #(KitAlert::register_widget(vm))
    mod.kit.KitAlert = set_type_default() do mod.kit.KitAlertBase{
        width: Fill
        height: Fit
        padding: Inset{
            left: #(MD.pad_x_px as f64)
            right: #(MD.pad_x_px as f64)
            top: #(MD.pad_y_px as f64)
            bottom: #(MD.pad_y_px as f64)
        }
        flow: Down
        spacing: #(MD.action_gap_px as f64)
        clip_x: false
        clip_y: false
        visible: true
        tone_code: 0
        dismissable: false
        auto_hide_on_dismiss: true
        font_scale: 1.0
        title: ""
        description: ""
        action_text: ""
        a11y_name: ""
        title_color: p.foreground
        body_color: p.muted

        icon_slot: mod.kit.KitIcon{
            draw_icon +: {
                svg: mod.kit.icons.info
                color: p.foreground
            }
        }

        action_btn: mod.kit.KitButtonOutline{
            height: 28.0
            draw_bg +: { border_radius: 8.0 }
            text: ""
        }

        dismiss_btn: mod.kit.KitIconButtonGhost{
            width: #(MD.close_side_px as f64)
            height: #(MD.close_side_px as f64)
            draw_bg +: { border_radius: 7.0 }
            a11y_name: "Dismiss alert"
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
                font_size: #(MD.body_font_px * 0.75)
                line_spacing: 1.35
            }
        }

        draw_bg +: {
            border_radius: #(MD.radius_px as f64)
            fill_color: uniform(p.card)
            stroke_color: uniform(p.card_stroke)

            pixel: fn() {
                let q = self.pos * self.rect_size
                let dpi = max(self.draw_pass.dpi_factor, 0.001)
                let origin = self.rect_pos + self.draw_list.view_shift
                let lo = floor(origin * dpi + vec2(0.5)) / dpi - origin
                let hi = floor((origin + self.rect_size) * dpi + vec2(0.5)) / dpi - origin
                let r = min(self.border_radius, min(hi.x - lo.x, hi.y - lo.y) * 0.5)
                let d = abs(q - (lo + hi) * 0.5) - (hi - lo) * 0.5 + vec2(r)
                let dist = length(max(d, vec2(0.0))) + min(max(d.x, d.y), 0.0) - r

                let outside = clamp(0.5 - dist * dpi, 0.0, 1.0)
                let inside = clamp(0.5 - (dist + 1.0) * dpi, 0.0, 1.0)
                return Pal.premul(self.fill_color) * inside
                    + Pal.premul(self.stroke_color) * (outside - inside)
            }
        }
    }

    mod.kit.KitAlertInfo = mod.kit.KitAlert{
        tone_code: 1
        title_color: p.info_ink
        body_color: p.foreground
        icon_slot +: {
            draw_icon +: {
                svg: mod.kit.icons.info
                color: p.info_ink
            }
        }
        draw_bg +: {
            fill_color: uniform(p.info_bg)
            stroke_color: uniform(p.info_stroke)
        }
    }

    mod.kit.KitAlertSuccess = mod.kit.KitAlert{
        tone_code: 2
        title_color: p.success_ink
        body_color: p.foreground
        icon_slot +: {
            draw_icon +: {
                svg: mod.kit.icons.circle_check
                color: p.success_ink
            }
        }
        draw_bg +: {
            fill_color: uniform(p.success_bg)
            stroke_color: uniform(p.success_stroke)
        }
    }

    mod.kit.KitAlertWarning = mod.kit.KitAlert{
        tone_code: 3
        title_color: p.warning_ink
        body_color: p.foreground
        icon_slot +: {
            draw_icon +: {
                svg: mod.kit.icons.triangle_alert
                color: p.warning_ink
            }
        }
        draw_bg +: {
            fill_color: uniform(p.warning_bg)
            stroke_color: uniform(p.warning_stroke)
        }
    }

    mod.kit.KitAlertDestructive = mod.kit.KitAlert{
        tone_code: 4
        title_color: p.destructive_ink
        body_color: p.destructive_ink
        icon_slot +: {
            draw_icon +: {
                svg: mod.kit.icons.circle_alert
                color: p.destructive_ink
            }
        }
        dismiss_btn +: {
            draw_icon +: { color: p.destructive_ink }
        }
        draw_bg +: {
            fill_color: uniform(p.destructive)
            stroke_color: uniform(p.invalid_stroke)
        }
    }
}

#[derive(Script, ScriptHook)]
#[repr(C)]
pub struct DrawKitAlertChrome {
    #[deref]
    draw_super: DrawQuad,
    #[live(10.0)]
    pub border_radius: f32,
}

#[derive(Script, WidgetRef, WidgetSet, WidgetRegister)]
pub struct KitAlert {
    #[uid]
    uid: WidgetUid,
    #[source]
    source: ScriptObjectRef,
    #[walk]
    walk: Walk,
    #[layout]
    layout: Layout,
    #[live]
    draw_bg: DrawKitAlertChrome,
    #[live]
    draw_selection: DrawColor,
    #[live]
    draw_title: DrawText,
    #[live]
    draw_description: DrawText,

    #[live(true)]
    pub visible: bool,
    #[live(0)]
    pub tone_code: u64,
    #[live(false)]
    pub dismissable: bool,
    #[live(true)]
    pub auto_hide_on_dismiss: bool,
    #[live(1.0)]
    pub font_scale: f64,
    #[live]
    pub title: String,
    #[live]
    pub description: String,
    #[live]
    pub action_text: String,
    #[live]
    pub a11y_name: ArcStringMut,
    #[live]
    title_color: Vec4f,
    #[live]
    body_color: Vec4f,

    #[live]
    pub icon_slot: WidgetRef,
    #[live]
    pub action_btn: WidgetRef,
    #[live]
    pub dismiss_btn: WidgetRef,

    #[rust]
    seeded: bool,
    #[rust]
    runtime_visible: bool,
    #[rust]
    runtime_tone_code: u64,
    #[rust]
    runtime_dismissable: bool,
    #[rust]
    runtime_auto_hide: bool,
    #[rust]
    runtime_font_scale: f64,
    #[rust]
    last_wrapped: bool,
    #[rust]
    announce_tracker: AlertAnnouncementTracker,
    #[rust]
    announcement_count: usize,
    #[rust]
    text_spans: crate::selection::LaidoutSpanGroup,
}

impl WidgetNode for KitAlert {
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
        self.draw_bg.redraw(cx);
        for (_, child) in self.named_slots() {
            child.redraw(cx);
        }
    }

    fn children(&self, visit: &mut dyn FnMut(LiveId, WidgetRef)) {
        for (id, child) in self.named_slots() {
            visit(id, child.clone());
        }
    }

    fn cancel_children_impl(&self, visit: &mut dyn FnMut(LiveId, WidgetRef)) -> bool {
        if !self.visible {
            return true;
        }
        for (id, child) in self.named_slots() {
            visit(id, child.clone());
        }
        true
    }

    fn find_widgets_from_point(&self, cx: &Cx, point: DVec2, found: &mut dyn FnMut(&WidgetRef)) {
        if !self.visible {
            return;
        }
        for (_, child) in self.named_slots() {
            child.find_widgets_from_point(cx, point, found);
        }
    }

    fn selection_text_len(&self) -> usize {
        self.text_spans.text_len(self.visible)
    }

    fn selection_point_to_char_index(&self, cx: &Cx, abs: DVec2) -> Option<usize> {
        self.text_spans
            .point_to_char_index(cx, self.visible, Some(self.draw_bg.area()), abs)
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

impl ScriptHook for KitAlert {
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
            self.runtime_tone_code = self.tone_code;
            self.runtime_dismissable = self.dismissable;
            self.runtime_auto_hide = self.auto_hide_on_dismiss;
            self.runtime_font_scale = self.font_scale;
        } else if is_reload {
            self.visible = self.runtime_visible;
            self.tone_code = self.runtime_tone_code;
            self.dismissable = self.runtime_dismissable;
            self.auto_hide_on_dismiss = self.runtime_auto_hide;
            self.font_scale = self.runtime_font_scale;
        } else {
            self.runtime_visible = self.visible;
            self.runtime_tone_code = self.tone_code;
            self.runtime_dismissable = self.dismissable;
            self.runtime_auto_hide = self.auto_hide_on_dismiss;
            self.runtime_font_scale = self.font_scale;
        }
        vm.with_cx_mut(|cx| {
            self.sync_slots(cx);
        });
    }
}

impl KitAlert {
    fn named_slots(&self) -> [(LiveId, &WidgetRef); 3] {
        [
            (live_id!(icon_slot), &self.icon_slot),
            (live_id!(action_btn), &self.action_btn),
            (live_id!(dismiss_btn), &self.dismiss_btn),
        ]
    }

    pub fn tone(&self) -> AlertTone {
        match self.tone_code {
            1 => AlertTone::Info,
            2 => AlertTone::Success,
            3 => AlertTone::Warning,
            4 => AlertTone::Destructive,
            _ => AlertTone::Default,
        }
    }

    pub fn clamped_font_scale(&self) -> f64 {
        if self.font_scale.is_finite() {
            self.font_scale.clamp(0.75, 2.5)
        } else {
            1.0
        }
    }

    pub fn is_action_wrapped(&self) -> bool {
        self.last_wrapped
    }

    pub fn announcement_count(&self) -> usize {
        self.announcement_count
    }

    fn sync_slots(&mut self, cx: &mut Cx) {
        let has_action = !self.action_text.trim().is_empty();
        self.action_btn.set_visible(cx, has_action);
        if has_action {
            self.action_btn.as_button().set_text(cx, &self.action_text);
        }
        self.dismiss_btn.set_visible(cx, self.dismissable);
        if self.visible
            && self
                .announce_tracker
                .observe(self.tone(), &self.title, &self.description)
        {
            self.announcement_count += 1;
        }
    }

    pub fn set_title(&mut self, cx: &mut Cx, title: &str) {
        self.title = title.to_owned();
        self.sync_slots(cx);
        self.redraw(cx);
    }

    pub fn set_description(&mut self, cx: &mut Cx, description: &str) {
        self.description = description.to_owned();
        self.sync_slots(cx);
        self.redraw(cx);
    }

    pub fn set_action_text(&mut self, cx: &mut Cx, action_text: &str) {
        self.action_text = action_text.to_owned();
        self.sync_slots(cx);
        self.redraw(cx);
    }

    pub fn set_dismissable(&mut self, cx: &mut Cx, dismissable: bool) {
        self.dismissable = dismissable;
        self.runtime_dismissable = dismissable;
        self.sync_slots(cx);
        self.redraw(cx);
    }

    pub fn set_font_scale(&mut self, cx: &mut Cx, scale: f64) {
        let clamped = if scale.is_finite() {
            scale.clamp(0.75, 2.5)
        } else {
            1.0
        };
        self.font_scale = clamped;
        self.runtime_font_scale = clamped;
        self.redraw(cx);
    }

    pub fn accessible_summary(&self) -> String {
        let custom = self.a11y_name.as_ref();
        if !custom.is_empty() {
            return custom.to_owned();
        }
        let prefix = self.tone().readable_prefix();
        match (
            self.title.trim().is_empty(),
            self.description.trim().is_empty(),
        ) {
            (false, false) => format!(
                "{prefix}: {} — {}",
                self.title.trim(),
                self.description.trim()
            ),
            (false, true) => format!("{prefix}: {}", self.title.trim()),
            (true, false) => format!("{prefix}: {}", self.description.trim()),
            (true, true) => prefix.to_owned(),
        }
    }

    pub fn action_clicked(&self, actions: &Actions) -> bool {
        actions
            .filter_widget_actions_cast::<KitAlertAction>(self.uid)
            .any(|a| matches!(a, KitAlertAction::ActionClicked))
    }

    pub fn dismissed(&self, actions: &Actions) -> bool {
        actions
            .filter_widget_actions_cast::<KitAlertAction>(self.uid)
            .any(|a| matches!(a, KitAlertAction::Dismissed))
    }
}

impl Widget for KitAlert {
    fn semantics(&self, _cx: &Cx, node: &mut a11y_tree::Node) {
        let tone = self.tone();
        if tone.is_urgent() {
            node.role = a11y_tree::Role::Alert;
            node.live = a11y_tree::Live::Assertive;
        } else {
            node.role = a11y_tree::Role::Status;
            node.live = a11y_tree::Live::Polite;
        }
        node.states.set(a11y_tree::States::HIDDEN, !self.visible);
        let summary = self.accessible_summary();
        makepad_platform::a11y::set_string(&mut node.name, &summary);
    }

    fn is_interactive(&self) -> bool {
        false
    }

    fn handle_event(&mut self, cx: &mut Cx, event: &Event, scope: &mut Scope) {
        if !self.visible {
            return;
        }
        let has_action = !self.action_text.trim().is_empty();
        if has_action {
            let act = cx.capture_actions(|cx| {
                self.action_btn.handle_event(cx, event, scope);
            });
            let clicked = self.action_btn.as_button().clicked(&act);
            cx.extend_actions(act);
            if clicked {
                cx.widget_action(self.uid, KitAlertAction::ActionClicked);
                return;
            }
        }
        if self.dismissable {
            let act = cx.capture_actions(|cx| {
                self.dismiss_btn.handle_event(cx, event, scope);
            });
            let clicked = self.dismiss_btn.as_button().clicked(&act);
            cx.extend_actions(act);
            if clicked {
                if self.auto_hide_on_dismiss {
                    let dis_area = self.dismiss_btn.area();
                    if !dis_area.is_empty() && cx.has_key_focus(dis_area) {
                        cx.set_key_focus(Area::Empty);
                    }
                    self.visible = false;
                    self.runtime_visible = false;
                    self.announce_tracker.reset();
                }
                cx.widget_action(self.uid, KitAlertAction::Dismissed);
                self.redraw(cx);
            }
        }
    }

    fn draw_walk(&mut self, cx: &mut Cx2d, scope: &mut Scope, walk: Walk) -> DrawStep {
        if !self.visible {
            return DrawStep::done();
        }
        self.text_spans.begin_draw(cx, &mut self.draw_selection);
        self.sync_slots(cx.cx);

        let scale = self.clamped_font_scale();
        self.draw_title.color = self.title_color;
        self.draw_description.color = self.body_color;
        self.draw_title.text_style.font_size = MD.title_font_px * 0.75 * (scale as f32);
        self.draw_description.text_style.font_size = MD.body_font_px * 0.75 * (scale as f32);

        let outer_avail_w = match walk.width {
            Size::Fixed(w) if w.is_finite() && w > 0.0 => w,
            _ => {
                let tw = cx.turtle().inner_width();
                if tw.is_finite() && tw > 0.0 {
                    tw
                } else {
                    440.0
                }
            }
        };
        let has_action = !self.action_text.trim().is_empty();
        let wrap_action = should_wrap_alert_action(outer_avail_w, scale, has_action);
        self.last_wrapped = wrap_action;

        let pad_x = self.layout.padding.left + self.layout.padding.right;
        let icon_w = MD.icon_px as f64;
        let col_gap = MD.col_gap_px as f64;
        let dismiss_reserve = if self.dismissable {
            MD.close_side_px as f64 + col_gap
        } else {
            0.0
        };
        let inline_action_reserve = if has_action && !wrap_action {
            let approx_text_w: f64 = self
                .action_text
                .chars()
                .map(|ch| if ch.is_ascii() { 7.5 } else { 14.5 })
                .sum();
            let approx_btn_w = (approx_text_w + 26.0).max(64.0);
            approx_btn_w + col_gap
        } else {
            0.0
        };
        let text_max_w =
            (outer_avail_w - pad_x - icon_w - col_gap - dismiss_reserve - inline_action_reserve)
                .max(64.0);

        self.draw_bg.begin(cx, walk, self.layout);

        // Top row: [Icon] [Title + Description] [Inline Action (when wide & 100%)] [Dismiss ×]
        cx.begin_turtle(
            Walk::fill_fit(),
            Layout {
                flow: Flow::right(),
                align: Align { x: 0.0, y: 0.0 },
                spacing: col_gap,
                clip_x: false,
                clip_y: false,
                ..Default::default()
            },
        );

        cx.begin_turtle(
            Walk {
                width: Size::Fixed(icon_w),
                height: Size::Fixed((20.0 * scale).max(18.0)),
                ..Default::default()
            },
            Layout {
                align: Align { x: 0.5, y: 0.5 },
                clip_x: false,
                clip_y: false,
                ..Default::default()
            },
        );
        let _ = self.icon_slot.draw_walk(cx, scope, Walk::fit());
        cx.end_turtle();

        let deferred_text = cx.defer_walk_turtle(Walk::fill_fit());

        if has_action && !wrap_action {
            let btn_walk = self.action_btn.walk(cx.cx);
            let _ = self.action_btn.draw_walk(cx, scope, btn_walk);
        }
        if self.dismissable {
            let dis_walk = self.dismiss_btn.walk(cx.cx);
            let _ = self.dismiss_btn.draw_walk(cx, scope, dis_walk);
        }

        let text_box = deferred_text.map_or(
            Walk {
                width: Size::Fixed(text_max_w),
                height: Size::fit(),
                ..Default::default()
            },
            |mut dw| dw.resolve(cx),
        );
        let resolved_text_w = match text_box.width {
            Size::Fixed(w) if w.is_finite() && w > 1.0 => w,
            _ => text_max_w,
        };
        cx.begin_turtle(
            Walk {
                height: Size::fit(),
                ..text_box
            },
            Layout {
                flow: Flow::Down,
                spacing: MD.row_gap_px as f64,
                clip_x: false,
                clip_y: false,
                ..Default::default()
            },
        );
        if !self.title.trim().is_empty() {
            let laid = self.draw_title.layout(
                cx,
                0.0,
                0.0,
                Some(resolved_text_w as f32),
                true,
                Align::default(),
                &self.title,
            );
            let rect = self.draw_title.draw_walk_laidout(cx, Walk::fit(), &laid);
            self.text_spans.push_laidout(
                cx,
                &mut self.draw_selection,
                rect,
                laid,
                &self.title,
                None,
                self.draw_title.font_scale,
                self.draw_title.ink_centered,
                "\n",
            );
        }
        if !self.description.trim().is_empty() {
            let laid = self.draw_description.layout(
                cx,
                0.0,
                0.0,
                Some(resolved_text_w as f32),
                true,
                Align::default(),
                &self.description,
            );
            let rect = self
                .draw_description
                .draw_walk_laidout(cx, Walk::fit(), &laid);
            self.text_spans.push_laidout(
                cx,
                &mut self.draw_selection,
                rect,
                laid,
                &self.description,
                None,
                self.draw_description.font_scale,
                self.draw_description.ink_centered,
                "\n",
            );
        }
        cx.end_turtle();

        cx.end_turtle();

        // Wrapped action row for narrow viewports or >= 135% / 200% font scale:
        if has_action && wrap_action {
            cx.begin_turtle(
                Walk::fill_fit(),
                Layout {
                    flow: Flow::right_wrap(),
                    padding: Inset {
                        left: icon_w + col_gap,
                        right: 0.0,
                        top: 2.0,
                        bottom: 0.0,
                    },
                    clip_x: false,
                    clip_y: false,
                    ..Default::default()
                },
            );
            let btn_walk = self.action_btn.walk(cx.cx);
            let _ = self.action_btn.draw_walk(cx, scope, btn_walk);
            cx.end_turtle();
        }

        self.draw_bg.end(cx);
        DrawStep::done()
    }
}

impl KitAlertRef {
    pub fn tone(&self) -> AlertTone {
        self.borrow().map_or(AlertTone::Default, |a| a.tone())
    }

    pub fn is_action_wrapped(&self) -> bool {
        self.borrow().is_some_and(|a| a.is_action_wrapped())
    }

    pub fn announcement_count(&self) -> usize {
        self.borrow().map_or(0, |a| a.announcement_count())
    }

    pub fn accessible_summary(&self) -> String {
        self.borrow()
            .map_or_else(String::new, |a| a.accessible_summary())
    }

    pub fn set_title(&self, cx: &mut Cx, title: &str) {
        if let Some(mut a) = self.borrow_mut() {
            a.set_title(cx, title);
        }
    }

    pub fn set_description(&self, cx: &mut Cx, description: &str) {
        if let Some(mut a) = self.borrow_mut() {
            a.set_description(cx, description);
        }
    }

    pub fn set_action_text(&self, cx: &mut Cx, action_text: &str) {
        if let Some(mut a) = self.borrow_mut() {
            a.set_action_text(cx, action_text);
        }
    }

    pub fn set_dismissable(&self, cx: &mut Cx, dismissable: bool) {
        if let Some(mut a) = self.borrow_mut() {
            a.set_dismissable(cx, dismissable);
        }
    }

    pub fn set_font_scale(&self, cx: &mut Cx, scale: f64) {
        if let Some(mut a) = self.borrow_mut() {
            a.set_font_scale(cx, scale);
        }
    }

    pub fn action_clicked(&self, actions: &Actions) -> bool {
        self.borrow().is_some_and(|a| a.action_clicked(actions))
    }

    pub fn dismissed(&self, actions: &Actions) -> bool {
        self.borrow().is_some_and(|a| a.dismissed(actions))
    }
}
