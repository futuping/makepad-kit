//! Tabbed workspace navigation (`K-028 KitTabs` & `KitTabsLine`, `features = ["workbench"]`)
//! aligned with `shadcn/ui` Base (`base-nova` `32px` `bg-muted` `p-[3px]` `rounded-lg` pill bar
//! and `line` underline variant).
//!
//! Tracks tabs by stable `TabId` (never cross-wiring duplicate tab titles), renders dirty dots
//! and optional close buttons, separates activation, close request (`controlled_close`), host
//! confirmation, and keyboard/programmatic reordering, selects the right enabled neighbor first
//! (else left, else actionable empty state) when closing the active tab, and maintains a single
//! roving `Tab` stop with `:focus-visible` halo.
use crate::{makepad_widgets::*, navigation};
pub use makepad_kit_model::{TabCloseOutcome, TabSpec, TabsMetrics, TabsState, TabsVariant};

const MD: TabsMetrics = TabsMetrics::DEFAULT;

#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub enum KitTabsAction {
    #[default]
    None,
    Activated(String),
    CloseRequested(String),
    Closed(TabCloseOutcome),
    Reordered {
        tab_id: String,
        from_index: usize,
        to_index: usize,
    },
    EmptyActionRequested,
}

#[derive(Clone, Debug, Default)]
enum KitTabItemEvent {
    #[default]
    None,
    Activate(String, bool),
    Close(String),
    StepArrow(String, isize),
    JumpBoundary(bool),
    ReorderDelta(String, isize),
}

script_mod! {
    use mod.prelude.widgets_internal.*
    use mod.widgets.*
    let p = mod.kit.palette

    mod.kit.DrawKitTabsTrackBase = #(DrawKitTabsTrack::script_component(vm))
    set_type_default() do #(DrawKitTabsTrack::script_shader(vm)){
        ..mod.draw.DrawQuad
    }

    mod.kit.DrawKitTabTriggerBase = #(DrawKitTabTrigger::script_component(vm))
    set_type_default() do #(DrawKitTabTrigger::script_shader(vm)){
        ..mod.draw.DrawQuad
    }

    mod.kit.DrawKitDirtyDotBase = #(DrawKitDirtyDot::script_component(vm))
    set_type_default() do #(DrawKitDirtyDot::script_shader(vm)){
        ..mod.draw.DrawQuad
    }

    mod.kit.KitTabItemBase = #(KitTabItem::register_widget(vm))
    mod.kit.KitTabItem = set_type_default() do mod.kit.KitTabItemBase{
        width: Fit
        height: #(MD.tab_height_px as f64)
        padding: Inset{
            left: #(MD.tab_pad_x_px as f64)
            right: #(MD.tab_pad_x_px as f64)
            top: 0.0
            bottom: 0.0
        }
        flow: Right
        align: Align{ x: 0.5 y: 0.5 }
        spacing: #(MD.tab_gap_px as f64)
        clip_x: false
        clip_y: false

        active_fg: p.foreground
        inactive_fg: p.muted

        close_btn: mod.kit.KitIconButtonGhost{
            visible: false
            width: #(MD.close_side_px as f64)
            height: #(MD.close_side_px as f64)
            icon_walk: Walk{ width: 12.0 height: 12.0 }
            draw_bg +: { border_radius: 4.0 }
            a11y_name: "Close tab"
            draw_icon +: {
                svg: mod.kit.icons.close
                color: p.muted
            }
        }

        draw_title +: {
            color: p.foreground
            text_style: mod.kit.medium{
                font_size: #(MD.font_px * 0.75)
                line_spacing: 1.0
            }
        }

        draw_dot +: {
            dot_color: uniform(p.info_ink)
            pixel: fn() {
                let c = self.pos * self.rect_size - self.rect_size * 0.5
                let r = min(self.rect_size.x, self.rect_size.y) * 0.5
                let dpi = max(self.draw_pass.dpi_factor, 1.0)
                let cov = clamp(0.5 - (length(c) - r) * dpi, 0.0, 1.0)
                return Pal.premul(self.dot_color) * cov
            }
        }

        draw_bg +: {
            border_radius: #(MD.tab_radius_px as f64)
            active_fill: uniform(p.surface)
            active_stroke: uniform(p.outline_stroke)
            line_color: uniform(p.foreground)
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
                let dpi = max(self.draw_pass.dpi_factor, 0.001)
                let origin = self.rect_pos + self.draw_list.view_shift
                let lo = floor(origin * dpi + vec2(0.5)) / dpi - origin
                let hi = floor((origin + self.rect_size) * dpi + vec2(0.5)) / dpi - origin
                let r = min(self.border_radius, min(hi.x - lo.x, hi.y - lo.y) * 0.5)
                let d = abs(q - (lo + hi) * 0.5) - (hi - lo) * 0.5 + vec2(r)
                let dist = length(max(d, vec2(0.0))) + min(max(d.x, d.y), 0.0) - r

                let outside = clamp(0.5 - dist * dpi, 0.0, 1.0)
                let inside = clamp(0.5 - (dist + 1.0) * dpi, 0.0, 1.0)
                let halo = clamp(0.5 - (dist - 3.0) * dpi, 0.0, 1.0) - outside

                var base = vec4(0.0)
                if self.line_mode > 0.5 {
                    let bar_y0 = hi.y - 2.0
                    let in_bar = step(lo.x, q.x) * step(q.x, hi.x) * step(bar_y0, q.y) * step(q.y, hi.y + 0.5)
                    base = Pal.premul(self.line_color) * in_bar * self.active
                } else {
                    base = (Pal.premul(self.active_fill) * inside
                        + Pal.premul(self.active_stroke) * (outside - inside))
                        * self.active
                }

                let ring = Pal.premul(self.halo_color) * halo * self.focus
                    + Pal.premul(self.focus_stroke) * (outside - inside) * self.focus
                return (base + ring) * (1.0 - 0.5 * self.disabled)
            }
        }
    }

    mod.kit.KitTabsBase = #(KitTabs::register_widget(vm))
    mod.kit.KitTabs = set_type_default() do mod.kit.KitTabsBase{
        width: Fit
        height: #(MD.list_height_px as f64)
        padding: Inset{
            left: #(MD.list_pad_px as f64)
            right: #(MD.list_pad_px as f64)
            top: #(MD.list_pad_px as f64)
            bottom: #(MD.list_pad_px as f64)
        }
        flow: Right
        align: Align{ x: 0.0 y: 0.5 }
        spacing: 2.0
        clip_x: false
        clip_y: false
        visible: true
        enabled: true
        controlled: false
        controlled_close: false
        line_variant: false
        empty_action_text: "+ New Tab"
        a11y_name: "Tabs"

        tab_template: mod.kit.KitTabItem{}

        empty_btn: mod.kit.KitButtonOutline{
            visible: false
            height: #(MD.tab_height_px as f64)
            padding: Inset{ left: 10.0 right: 10.0 top: 0.0 bottom: 0.0 }
            draw_bg +: { border_radius: 6.0 }
            text: "+ New Tab"
        }

        draw_track +: {
            border_radius: #(MD.list_radius_px as f64)
            track_color: uniform(p.secondary)
            line_border_color: uniform(p.separator)

            pixel: fn() {
                let q = self.pos * self.rect_size
                let dpi = max(self.draw_pass.dpi_factor, 0.001)
                let origin = self.rect_pos + self.draw_list.view_shift
                let lo = floor(origin * dpi + vec2(0.5)) / dpi - origin
                let hi = floor((origin + self.rect_size) * dpi + vec2(0.5)) / dpi - origin
                if self.line_mode > 0.5 {
                    let y0 = hi.y - max(1.0, floor(dpi + 0.5)) / dpi
                    let cov = step(lo.x, q.x) * step(q.x, hi.x) * step(y0, q.y) * step(q.y, hi.y)
                    return Pal.premul(self.line_border_color) * cov
                }
                let r = min(self.border_radius, min(hi.x - lo.x, hi.y - lo.y) * 0.5)
                let d = abs(q - (lo + hi) * 0.5) - (hi - lo) * 0.5 + vec2(r)
                let dist = length(max(d, vec2(0.0))) + min(max(d.x, d.y), 0.0) - r
                let cov = clamp(0.5 - dist * dpi, 0.0, 1.0)
                return Pal.premul(self.track_color) * cov
            }
        }
    }

    mod.kit.KitTabsLine = mod.kit.KitTabs{
        line_variant: true
        padding: Inset{ left: 0.0 right: 0.0 top: 0.0 bottom: 0.0 }
        spacing: 6.0
    }
}

#[derive(Script, ScriptHook)]
#[repr(C)]
pub struct DrawKitTabsTrack {
    #[deref]
    draw_super: DrawQuad,
    #[live(8.0)]
    pub border_radius: f32,
    #[live(0.0)]
    pub line_mode: f32,
}

#[derive(Script, ScriptHook)]
#[repr(C)]
pub struct DrawKitTabTrigger {
    #[deref]
    draw_super: DrawQuad,
    #[live(6.0)]
    pub border_radius: f32,
    #[live]
    pub active: f32,
    #[live]
    pub focus: f32,
    #[live]
    pub disabled: f32,
    #[live]
    pub line_mode: f32,
}

#[derive(Script, ScriptHook)]
#[repr(C)]
pub struct DrawKitDirtyDot {
    #[deref]
    draw_super: DrawQuad,
}

#[derive(Script, ScriptHook, WidgetRef, WidgetSet, WidgetRegister)]
pub struct KitTabItem {
    #[uid]
    uid: WidgetUid,
    #[source]
    source: ScriptObjectRef,
    #[walk]
    walk: Walk,
    #[layout]
    layout: Layout,
    #[live]
    draw_bg: DrawKitTabTrigger,
    #[live]
    draw_title: DrawText,
    #[live]
    draw_dot: DrawKitDirtyDot,
    #[live]
    active_fg: Vec4f,
    #[live]
    inactive_fg: Vec4f,
    #[live]
    pub close_btn: WidgetRef,

    #[rust]
    visible_flag: bool,
    #[rust]
    spec: Option<TabSpec>,
    #[rust]
    is_active: bool,
    #[rust]
    is_roving_stop: bool,
    #[rust]
    line_mode: bool,
    #[rust]
    focus_visible: bool,
    #[rust]
    pointer_focus_pending: bool,
}

impl WidgetNode for KitTabItem {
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
        if self.visible_flag != visible {
            self.visible_flag = visible;
            self.redraw(cx);
        }
    }

    fn redraw(&mut self, cx: &mut Cx) {
        self.draw_bg.redraw(cx);
        self.close_btn.redraw(cx);
    }

    fn children(&self, visit: &mut dyn FnMut(LiveId, WidgetRef)) {
        if self.visible_flag && self.close_btn.visible() {
            visit(live_id!(close_btn), self.close_btn.clone());
        }
    }

    fn find_widgets_from_point(&self, cx: &Cx, point: DVec2, found: &mut dyn FnMut(&WidgetRef)) {
        if !self.visible_flag {
            return;
        }
        if self.close_btn.visible() {
            self.close_btn.find_widgets_from_point(cx, point, found);
        }
    }
}

impl KitTabItem {
    fn configure(
        &mut self,
        cx: &mut Cx,
        spec: TabSpec,
        is_active: bool,
        is_roving_stop: bool,
        line_mode: bool,
        parent_enabled: bool,
    ) {
        self.visible_flag = true;
        let show_close = spec.closable && spec.enabled && parent_enabled;
        self.close_btn.set_visible(cx, show_close);
        self.is_active = is_active;
        self.is_roving_stop = is_roving_stop;
        self.line_mode = line_mode;
        self.spec = Some(TabSpec {
            enabled: spec.enabled && parent_enabled,
            ..spec
        });
    }
}

impl Widget for KitTabItem {
    fn semantics(&self, cx: &Cx, node: &mut a11y_tree::Node) {
        let Some(ref spec) = self.spec else {
            node.states.set(a11y_tree::States::HIDDEN, true);
            return;
        };
        if !self.visible_flag {
            node.states.set(a11y_tree::States::HIDDEN, true);
            return;
        }
        node.role = a11y_tree::Role::Tab;
        node.states.set(a11y_tree::States::SELECTED, self.is_active);
        node.states.set(a11y_tree::States::SELECTABLE, spec.enabled);
        node.states.set(a11y_tree::States::DISABLED, !spec.enabled);
        node.states.set(
            a11y_tree::States::FOCUSABLE,
            spec.enabled && self.is_roving_stop,
        );
        node.states.set(
            a11y_tree::States::FOCUSED,
            spec.enabled
                && !self.draw_bg.area().is_empty()
                && cx.has_key_focus(self.draw_bg.area()),
        );
        if spec.enabled {
            node.actions.insert(
                a11y_tree::Actions::SELECT | a11y_tree::Actions::PRESS | a11y_tree::Actions::FOCUS,
            );
        }
        let label = if spec.dirty {
            format!("{} (Modified)", spec.title)
        } else {
            spec.title.clone()
        };
        makepad_platform::a11y::set_string(&mut node.name, &label);
        makepad_platform::a11y::set_string(&mut node.value, &spec.id);
    }

    fn handle_action(
        &mut self,
        cx: &mut Cx,
        action: &a11y_tree::ActionRequest,
        _scope: &mut Scope,
    ) -> a11y_tree::ActionResult {
        let Some(ref spec) = self.spec else {
            return a11y_tree::ActionResult::Unhandled;
        };
        if !self.visible_flag {
            return a11y_tree::ActionResult::Unhandled;
        }
        if !spec.enabled {
            return a11y_tree::ActionResult::Disabled;
        }
        match action.action {
            a11y_tree::Actions::FOCUS => {
                navigation::set_keyboard_modality(cx, true);
                self.focus_visible = true;
                cx.set_key_focus(self.draw_bg.area());
                a11y_tree::ActionResult::Handled
            }
            a11y_tree::Actions::PRESS | a11y_tree::Actions::SELECT => {
                cx.widget_action(self.uid, KitTabItemEvent::Activate(spec.id.clone(), false));
                a11y_tree::ActionResult::Handled
            }
            _ => a11y_tree::ActionResult::Unhandled,
        }
    }

    fn is_interactive(&self) -> bool {
        self.visible_flag && self.spec.as_ref().is_some_and(|s| s.enabled)
    }

    fn handle_event(&mut self, cx: &mut Cx, event: &Event, scope: &mut Scope) {
        if !self.visible_flag {
            return;
        }
        let Some(spec) = self.spec.clone() else {
            return;
        };
        let area = self.draw_bg.area();

        if let Event::KeyFocus(kf) = event {
            if !area.is_empty() && kf.focus == area {
                let from_ptr = std::mem::take(&mut self.pointer_focus_pending);
                self.focus_visible = !from_ptr && navigation::is_keyboard_modality(cx);
                self.redraw(cx);
            } else if !area.is_empty() && kf.prev == area {
                self.pointer_focus_pending = false;
                self.focus_visible = false;
                self.redraw(cx);
            }
        }
        if !spec.enabled {
            return;
        }

        if self.close_btn.visible() {
            let btn_acts = cx.capture_actions(|cx| {
                self.close_btn.handle_event(cx, event, scope);
            });
            let clicked = self.close_btn.as_button().clicked(&btn_acts);
            cx.extend_actions(btn_acts);
            if clicked {
                cx.widget_action(self.uid, KitTabItemEvent::Close(spec.id));
                return;
            }
        }

        if !area.is_empty() && cx.has_key_focus(area) {
            if let Event::KeyDown(ke) = event {
                match ke.key_code {
                    KeyCode::ArrowRight if ke.modifiers.alt => {
                        cx.widget_action(self.uid, KitTabItemEvent::ReorderDelta(spec.id, 1));
                        return;
                    }
                    KeyCode::ArrowLeft if ke.modifiers.alt => {
                        cx.widget_action(self.uid, KitTabItemEvent::ReorderDelta(spec.id, -1));
                        return;
                    }
                    KeyCode::ArrowRight => {
                        navigation::set_keyboard_modality(cx, true);
                        cx.widget_action(self.uid, KitTabItemEvent::StepArrow(spec.id, 1));
                        return;
                    }
                    KeyCode::ArrowLeft => {
                        navigation::set_keyboard_modality(cx, true);
                        cx.widget_action(self.uid, KitTabItemEvent::StepArrow(spec.id, -1));
                        return;
                    }
                    KeyCode::Home => {
                        navigation::set_keyboard_modality(cx, true);
                        cx.widget_action(self.uid, KitTabItemEvent::JumpBoundary(false));
                        return;
                    }
                    KeyCode::End => {
                        navigation::set_keyboard_modality(cx, true);
                        cx.widget_action(self.uid, KitTabItemEvent::JumpBoundary(true));
                        return;
                    }
                    KeyCode::ReturnKey | KeyCode::NumpadEnter | KeyCode::Space if !ke.is_repeat => {
                        navigation::set_keyboard_modality(cx, true);
                        cx.widget_action(self.uid, KitTabItemEvent::Activate(spec.id, true));
                        return;
                    }
                    KeyCode::Delete | KeyCode::Backspace if !ke.is_repeat && spec.closable => {
                        cx.widget_action(self.uid, KitTabItemEvent::Close(spec.id));
                        return;
                    }
                    _ => {}
                }
            }
        }

        match event.hits(cx, area) {
            Hit::FingerHoverIn(_) => {
                cx.set_cursor(MouseCursor::Hand);
            }
            Hit::FingerDown(fe) if fe.is_primary_hit() => {
                let over_close =
                    self.close_btn.visible() && self.close_btn.area().rect(cx).contains(fe.abs);
                if !over_close {
                    self.pointer_focus_pending = true;
                    navigation::set_keyboard_modality(cx, false);
                    cx.set_key_focus(area);
                }
            }
            Hit::FingerUp(fe) if fe.is_primary_hit() && fe.is_over && !fe.cancelled => {
                let over_close =
                    self.close_btn.visible() && self.close_btn.area().rect(cx).contains(fe.abs);
                if !over_close {
                    cx.widget_action(self.uid, KitTabItemEvent::Activate(spec.id, false));
                }
            }
            _ => {}
        }
    }

    fn draw_walk(&mut self, cx: &mut Cx2d, scope: &mut Scope, walk: Walk) -> DrawStep {
        if !self.visible_flag {
            return DrawStep::done();
        }
        let Some(ref spec) = self.spec else {
            return DrawStep::done();
        };
        let area_before = self.draw_bg.area();
        let has_focus = spec.enabled
            && !area_before.is_empty()
            && cx.has_key_focus(area_before)
            && self.focus_visible;

        self.draw_bg.active = if self.is_active { 1.0 } else { 0.0 };
        self.draw_bg.focus = if has_focus { 1.0 } else { 0.0 };
        self.draw_bg.disabled = if spec.enabled { 0.0 } else { 1.0 };
        self.draw_bg.line_mode = if self.line_mode { 1.0 } else { 0.0 };
        self.draw_title.color = if self.is_active {
            self.active_fg
        } else {
            self.inactive_fg
        };

        self.draw_bg.begin(cx, walk, self.layout);
        if spec.dirty {
            let dot = MD.dirty_dot_px as f64;
            self.draw_dot.draw_walk(
                cx,
                Walk {
                    width: Size::Fixed(dot),
                    height: Size::Fixed(dot),
                    ..Default::default()
                },
            );
        }
        self.draw_title
            .draw_walk(cx, Walk::fit(), Align::default(), &spec.title);
        if self.close_btn.visible() {
            // Do NOT let individual tab close icons bloat the outer roving Tab ring (`Delete` key
            // closes the focused tab directly, while pointer click hits `close_btn`).
            let cw = self.close_btn.walk(cx.cx);
            let _ = self.close_btn.draw_walk(cx, scope, cw);
        }
        self.draw_bg.end(cx);

        if spec.enabled && self.is_roving_stop {
            cx.add_nav_stop(self.draw_bg.area(), NavRole::TextInput, Inset::default());
        }
        DrawStep::done()
    }
}

#[derive(Script, WidgetRef, WidgetSet, WidgetRegister)]
pub struct KitTabs {
    #[uid]
    uid: WidgetUid,
    #[source]
    source: ScriptObjectRef,
    #[walk]
    walk: Walk,
    #[layout]
    layout: Layout,
    #[live]
    draw_track: DrawKitTabsTrack,

    #[live(true)]
    pub visible: bool,
    #[live(true)]
    pub enabled: bool,
    #[live(false)]
    pub controlled: bool,
    #[live(false)]
    pub controlled_close: bool,
    #[live(false)]
    pub line_variant: bool,
    #[live]
    pub empty_action_text: String,
    #[live]
    pub a11y_name: ArcStringMut,

    #[live]
    tab_template: ScriptObjectRef,
    #[live]
    pub empty_btn: WidgetRef,

    #[rust]
    seeded: bool,
    #[rust]
    runtime_visible: bool,
    #[rust]
    runtime_enabled: bool,
    #[rust]
    runtime_controlled: bool,
    #[rust]
    runtime_controlled_close: bool,
    #[rust]
    runtime_line_variant: bool,
    #[rust]
    state: TabsState,
    #[rust]
    roving_id: Option<String>,
    #[rust]
    item_widgets: Vec<WidgetRef>,
    #[rust]
    active_item_count: usize,
}

impl WidgetNode for KitTabs {
    fn widget_uid(&self) -> WidgetUid {
        self.uid
    }

    fn walk(&mut self, _cx: &mut Cx) -> Walk {
        self.walk
    }

    fn area(&self) -> Area {
        self.draw_track.area()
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
        self.draw_track.redraw(cx);
        for item in self.item_widgets.iter().take(self.active_item_count) {
            item.redraw(cx);
        }
        self.empty_btn.redraw(cx);
    }

    fn children(&self, visit: &mut dyn FnMut(LiveId, WidgetRef)) {
        for (i, item) in self
            .item_widgets
            .iter()
            .take(self.active_item_count)
            .enumerate()
        {
            visit(
                LiveId::from_num(live_id!(tab_item).0, i as u64),
                item.clone(),
            );
        }
        if self.empty_btn.visible() {
            visit(live_id!(empty_btn), self.empty_btn.clone());
        }
    }

    fn find_widgets_from_point(&self, cx: &Cx, point: DVec2, found: &mut dyn FnMut(&WidgetRef)) {
        if !self.visible {
            return;
        }
        for item in self.item_widgets.iter().take(self.active_item_count) {
            item.find_widgets_from_point(cx, point, found);
        }
        if self.empty_btn.visible() {
            self.empty_btn.find_widgets_from_point(cx, point, found);
        }
    }
}

impl ScriptHook for KitTabs {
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
            self.runtime_controlled = self.controlled;
            self.runtime_controlled_close = self.controlled_close;
            self.runtime_line_variant = self.line_variant;
        } else if is_reload {
            self.visible = self.runtime_visible;
            self.enabled = self.runtime_enabled;
            self.controlled = self.runtime_controlled;
            self.controlled_close = self.runtime_controlled_close;
            self.line_variant = self.runtime_line_variant;
            self.item_widgets.clear();
        } else {
            self.runtime_visible = self.visible;
            self.runtime_enabled = self.enabled;
            self.runtime_controlled = self.controlled;
            self.runtime_controlled_close = self.controlled_close;
            self.runtime_line_variant = self.line_variant;
        }
        vm.with_cx_mut(|cx| {
            if !self.empty_action_text.is_empty() {
                self.empty_btn
                    .as_button()
                    .set_text(cx, &self.empty_action_text);
            }
            self.sync_items(cx);
        });
    }
}

impl KitTabs {
    pub fn set_tabs(&mut self, cx: &mut Cx, tabs: Vec<TabSpec>) {
        self.state.set_tabs(tabs);
        self.sync_items(cx);
        self.redraw(cx);
    }

    pub fn tabs(&self) -> &[TabSpec] {
        self.state.tabs()
    }

    pub fn is_empty(&self) -> bool {
        self.state.is_empty()
    }

    pub fn active_id(&self) -> Option<&str> {
        self.state.active_id()
    }

    /// Echo-free programmatic setter.
    pub fn set_active_id(&mut self, cx: &mut Cx, id: Option<&str>) -> bool {
        let changed = self.state.set_active_id(id);
        if let Some(target) = id {
            if self.state.active_id() == Some(target) {
                self.roving_id = Some(target.to_owned());
            }
        }
        self.sync_items(cx);
        self.redraw(cx);
        changed
    }

    pub fn set_dirty(&mut self, cx: &mut Cx, id: &str, dirty: bool) -> bool {
        let changed = self.state.set_dirty(id, dirty);
        if changed {
            self.sync_items(cx);
            self.redraw(cx);
        }
        changed
    }

    pub fn set_controlled_close(&mut self, controlled_close: bool) {
        self.controlled_close = controlled_close;
        self.runtime_controlled_close = controlled_close;
    }

    /// Host confirms closing `id` (used when `controlled_close: true` or programmatic close).
    pub fn confirm_close(&mut self, cx: &mut Cx, id: &str) -> Option<TabCloseOutcome> {
        let had_focus = self.any_tab_has_focus(cx);
        let outcome = self.state.confirm_close(id)?;
        self.roving_id = outcome.next_active_id.clone();
        self.sync_items(cx);
        if had_focus {
            if let Some(ref next_id) = outcome.next_active_id {
                self.focus_tab(cx, next_id, navigation::is_keyboard_modality(cx));
            } else if self.empty_btn.visible() {
                let a = self.empty_btn.area();
                if !a.is_empty() {
                    cx.set_key_focus(a);
                }
            }
        }
        cx.widget_action(self.uid, KitTabsAction::Closed(outcome.clone()));
        if outcome.active_changed {
            if let Some(ref next_id) = outcome.next_active_id {
                cx.widget_action(self.uid, KitTabsAction::Activated(next_id.clone()));
            }
        }
        self.redraw(cx);
        Some(outcome)
    }

    pub fn reorder(&mut self, cx: &mut Cx, id: &str, to_index: usize) -> Option<(usize, usize)> {
        let (from_index, final_to) = self.state.reorder(id, to_index)?;
        self.sync_items(cx);
        cx.widget_action(
            self.uid,
            KitTabsAction::Reordered {
                tab_id: id.to_owned(),
                from_index,
                to_index: final_to,
            },
        );
        self.redraw(cx);
        Some((from_index, final_to))
    }

    fn any_tab_has_focus(&self, cx: &Cx) -> bool {
        self.item_widgets
            .iter()
            .take(self.active_item_count)
            .any(|w| {
                let a = w.area();
                !a.is_empty() && cx.has_key_focus(a)
            })
    }

    fn focus_tab(&mut self, cx: &mut Cx, target_id: &str, keyboard_ring: bool) {
        for w in self.item_widgets.iter().take(self.active_item_count) {
            if let Some(mut item) = w.borrow_mut::<KitTabItem>() {
                if item.spec.as_ref().is_some_and(|s| s.id == target_id) {
                    item.focus_visible = keyboard_ring;
                    let a = item.draw_bg.area();
                    if !a.is_empty() {
                        cx.set_key_focus(a);
                    }
                    break;
                }
            }
        }
    }

    fn sync_items(&mut self, cx: &mut Cx) {
        let specs = self.state.tabs().to_vec();
        self.active_item_count = specs.len();

        let valid_roving = self
            .roving_id
            .as_deref()
            .filter(|id| specs.iter().any(|s| s.id == *id && s.enabled))
            .map(str::to_owned)
            .or_else(|| self.state.active_id().map(str::to_owned))
            .or_else(|| specs.iter().find(|s| s.enabled).map(|s| s.id.clone()));
        self.roving_id = valid_roving.clone();

        if self.item_widgets.len() < specs.len() && !self.tab_template.is_zero() {
            let tpl = self.tab_template.clone();
            while self.item_widgets.len() < specs.len() {
                let w = cx.with_vm(|vm| WidgetRef::script_from_value(vm, tpl.as_object().into()));
                self.item_widgets.push(w);
            }
        }

        let active_id = self.state.active_id().map(str::to_owned);
        for (i, w) in self.item_widgets.iter().enumerate() {
            if let Some(mut cell) = w.borrow_mut::<KitTabItem>() {
                if let Some(spec) = specs.get(i) {
                    let is_act = active_id.as_deref() == Some(spec.id.as_str());
                    let is_rov = valid_roving.as_deref() == Some(spec.id.as_str());
                    cell.configure(
                        cx,
                        spec.clone(),
                        is_act,
                        is_rov,
                        self.line_variant,
                        self.enabled,
                    );
                } else {
                    cell.visible_flag = false;
                }
            }
        }
        self.empty_btn
            .set_visible(cx, specs.is_empty() && !self.empty_action_text.is_empty());
        self.empty_btn.set_disabled(cx, !self.enabled);
        cx.widget_tree_mark_dirty(self.uid);
    }

    pub fn activated(&self, actions: &Actions) -> Option<String> {
        for act in actions.filter_widget_actions_cast::<KitTabsAction>(self.uid) {
            if let KitTabsAction::Activated(id) = act {
                return Some(id);
            }
        }
        None
    }

    pub fn close_requested(&self, actions: &Actions) -> Option<String> {
        for act in actions.filter_widget_actions_cast::<KitTabsAction>(self.uid) {
            if let KitTabsAction::CloseRequested(id) = act {
                return Some(id);
            }
        }
        None
    }

    pub fn closed(&self, actions: &Actions) -> Option<TabCloseOutcome> {
        for act in actions.filter_widget_actions_cast::<KitTabsAction>(self.uid) {
            if let KitTabsAction::Closed(out) = act {
                return Some(out);
            }
        }
        None
    }

    pub fn reordered(&self, actions: &Actions) -> Option<(String, usize, usize)> {
        for act in actions.filter_widget_actions_cast::<KitTabsAction>(self.uid) {
            if let KitTabsAction::Reordered {
                tab_id,
                from_index,
                to_index,
            } = act
            {
                return Some((tab_id, from_index, to_index));
            }
        }
        None
    }

    pub fn empty_action_requested(&self, actions: &Actions) -> bool {
        actions
            .filter_widget_actions_cast::<KitTabsAction>(self.uid)
            .any(|a| matches!(a, KitTabsAction::EmptyActionRequested))
    }
}

impl Widget for KitTabs {
    fn semantics(&self, _cx: &Cx, node: &mut a11y_tree::Node) {
        node.role = a11y_tree::Role::TabList;
        node.states.set(a11y_tree::States::HIDDEN, !self.visible);
        node.states.set(a11y_tree::States::DISABLED, !self.enabled);
        let name = self.a11y_name.as_ref();
        makepad_platform::a11y::set_string(
            &mut node.name,
            if name.is_empty() { "Tabs" } else { name },
        );
        if let Some(act) = self.state.active_id() {
            makepad_platform::a11y::set_string(&mut node.value, act);
        }
    }

    fn is_interactive(&self) -> bool {
        false
    }

    fn handle_event(&mut self, cx: &mut Cx, event: &Event, scope: &mut Scope) {
        if !self.visible || !self.enabled {
            return;
        }
        let child_acts = cx.capture_actions(|cx| {
            for item in self.item_widgets.iter().take(self.active_item_count) {
                item.handle_event(cx, event, scope);
            }
            if self.empty_btn.visible() {
                self.empty_btn.handle_event(cx, event, scope);
            }
        });

        let empty_clicked =
            self.empty_btn.visible() && self.empty_btn.as_button().clicked(&child_acts);
        let mut item_event = KitTabItemEvent::None;
        for item in self.item_widgets.iter().take(self.active_item_count) {
            if let Some(ev) = child_acts
                .filter_widget_actions_cast::<KitTabItemEvent>(item.widget_uid())
                .next()
            {
                item_event = ev;
                break;
            }
        }
        cx.extend_actions(child_acts);

        if empty_clicked {
            cx.widget_action(self.uid, KitTabsAction::EmptyActionRequested);
            return;
        }

        match item_event {
            KitTabItemEvent::None => {}
            KitTabItemEvent::Activate(id, from_kbd) => {
                self.roving_id = Some(id.clone());
                if let Some(activated) = self.state.request_activate(&id, self.controlled) {
                    self.sync_items(cx);
                    if from_kbd {
                        self.focus_tab(cx, &id, true);
                    }
                    cx.widget_action(self.uid, KitTabsAction::Activated(activated));
                    self.redraw(cx);
                }
            }
            KitTabItemEvent::Close(id) => {
                if self.state.can_request_close(&id) {
                    cx.widget_action(self.uid, KitTabsAction::CloseRequested(id.clone()));
                    if !self.controlled_close {
                        let _ = self.confirm_close(cx, &id);
                    }
                }
            }
            KitTabItemEvent::StepArrow(from_id, delta) => {
                if let Some(next_id) = self.state.step_enabled(Some(&from_id), delta) {
                    self.roving_id = Some(next_id.clone());
                    if let Some(activated) = self.state.request_activate(&next_id, self.controlled)
                    {
                        cx.widget_action(self.uid, KitTabsAction::Activated(activated));
                    }
                    self.sync_items(cx);
                    self.focus_tab(cx, &next_id, true);
                    self.redraw(cx);
                }
            }
            KitTabItemEvent::JumpBoundary(last) => {
                if let Some(next_id) = self.state.boundary_enabled(last) {
                    self.roving_id = Some(next_id.clone());
                    if let Some(activated) = self.state.request_activate(&next_id, self.controlled)
                    {
                        cx.widget_action(self.uid, KitTabsAction::Activated(activated));
                    }
                    self.sync_items(cx);
                    self.focus_tab(cx, &next_id, true);
                    self.redraw(cx);
                }
            }
            KitTabItemEvent::ReorderDelta(id, delta) => {
                if let Some(cur_idx) = self.state.tabs().iter().position(|t| t.id == id) {
                    let target = (cur_idx as isize + delta)
                        .clamp(0, (self.state.tabs().len().saturating_sub(1)) as isize)
                        as usize;
                    if self.reorder(cx, &id, target).is_some() {
                        self.focus_tab(cx, &id, true);
                    }
                }
            }
        }
    }

    fn draw_walk(&mut self, cx: &mut Cx2d, scope: &mut Scope, walk: Walk) -> DrawStep {
        if !self.visible {
            return DrawStep::done();
        }
        self.draw_track.line_mode = if self.line_variant { 1.0 } else { 0.0 };
        self.draw_track.begin(cx, walk, self.layout);
        if self.active_item_count == 0 {
            if self.empty_btn.visible() {
                let ew = self.empty_btn.walk(cx.cx);
                let _ = self.empty_btn.draw_walk(cx, scope, ew);
            }
        } else {
            for item in self.item_widgets.iter().take(self.active_item_count) {
                let iw = item.walk(cx.cx);
                let _ = item.draw_walk(cx, scope, iw);
            }
        }
        self.draw_track.end(cx);
        DrawStep::done()
    }
}

impl KitTabsRef {
    pub fn set_tabs(&self, cx: &mut Cx, tabs: Vec<TabSpec>) {
        if let Some(mut t) = self.borrow_mut() {
            t.set_tabs(cx, tabs);
        }
    }

    pub fn active_id(&self) -> Option<String> {
        self.borrow().and_then(|t| t.active_id().map(str::to_owned))
    }

    pub fn set_active_id(&self, cx: &mut Cx, id: Option<&str>) -> bool {
        self.borrow_mut()
            .is_some_and(|mut t| t.set_active_id(cx, id))
    }

    pub fn set_dirty(&self, cx: &mut Cx, id: &str, dirty: bool) -> bool {
        self.borrow_mut()
            .is_some_and(|mut t| t.set_dirty(cx, id, dirty))
    }

    pub fn set_controlled_close(&self, controlled_close: bool) {
        if let Some(mut t) = self.borrow_mut() {
            t.set_controlled_close(controlled_close);
        }
    }

    pub fn confirm_close(&self, cx: &mut Cx, id: &str) -> Option<TabCloseOutcome> {
        self.borrow_mut().and_then(|mut t| t.confirm_close(cx, id))
    }

    pub fn reorder(&self, cx: &mut Cx, id: &str, to_index: usize) -> Option<(usize, usize)> {
        self.borrow_mut()
            .and_then(|mut t| t.reorder(cx, id, to_index))
    }

    pub fn tab_ids(&self) -> Vec<String> {
        self.borrow().map_or_else(Vec::new, |t| {
            t.tabs().iter().map(|s| s.id.clone()).collect()
        })
    }

    pub fn is_empty(&self) -> bool {
        self.borrow().is_some_and(|t| t.is_empty())
    }

    pub fn activated(&self, actions: &Actions) -> Option<String> {
        self.borrow().and_then(|t| t.activated(actions))
    }

    pub fn close_requested(&self, actions: &Actions) -> Option<String> {
        self.borrow().and_then(|t| t.close_requested(actions))
    }

    pub fn closed(&self, actions: &Actions) -> Option<TabCloseOutcome> {
        self.borrow().and_then(|t| t.closed(actions))
    }

    pub fn reordered(&self, actions: &Actions) -> Option<(String, usize, usize)> {
        self.borrow().and_then(|t| t.reordered(actions))
    }

    pub fn empty_action_requested(&self, actions: &Actions) -> bool {
        self.borrow()
            .is_some_and(|t| t.empty_action_requested(actions))
    }
}
