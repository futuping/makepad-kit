//! Responsive command toolbar (`K-027 KitToolbar`, `features = ["workbench"]`)
//! aligned with `shadcn/ui` Base (`base-nova` `36px` toolbar container, `28px` action buttons,
//! `1px` vertical dividers, and `…` priority overflow menu hosted by resident `KitHost`).
//!
//! Generates inline actions and overflow menu entries from `CommandId`s in `CommandRegistry`,
//! collapses secondary items by priority as width narrows (down to 1 or 0 inline items),
//! migrates active keyboard focus to the overflow trigger when a focused command collapses,
//! restores full width with zero duplicate entries, and emits the unified
//! `CommandInvoke(command_id, target_id, window_id)` payload.
use crate::{
    components::host::{KitHost, SelectMenuRequest},
    makepad_widgets::*,
};
pub use makepad_kit_model::{
    CommandInvoke, CommandRegistry, CommandReject, ToolbarEntry, ToolbarFocusTarget,
    ToolbarInlineItem, ToolbarMetrics, ToolbarPartition, ToolbarState, WorkbenchIcon,
};
use std::{cell::Cell, rc::Rc};

const MD: ToolbarMetrics = ToolbarMetrics::DEFAULT;

#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub enum KitToolbarAction {
    #[default]
    None,
    Invoked(CommandInvoke),
    Rejected(CommandReject),
    OverflowOpened,
    OverflowDismissed,
}

script_mod! {
    use mod.prelude.widgets_internal.*
    use mod.widgets.*
    let p = mod.kit.palette

    mod.kit.DrawKitToolbarSurfaceBase = #(DrawKitToolbarSurface::script_component(vm))
    set_type_default() do #(DrawKitToolbarSurface::script_shader(vm)){
        ..mod.draw.DrawQuad
    }

    mod.kit.KitToolbarActionBtn = mod.kit.KitButtonGhost{
        height: #(MD.button_height_px as f64)
        padding: Inset{ left: 10.0 right: 10.0 top: 0.0 bottom: 0.0 }
        draw_bg +: { border_radius: 7.0 }
        draw_text +: {
            text_style: mod.kit.medium{ font_size: #(13.0 * 0.75) }
        }
        animator +: {
            disabled +: {
                on +: { from: { all: Forward{ duration: 0.0 } } }
            }
        }
    }

    mod.kit.KitToolbarSep = mod.kit.KitDividerVertical{
        height: 18.0
        margin: Inset{ left: 2.0 right: 2.0 top: 0.0 bottom: 0.0 }
    }

    mod.kit.KitToolbarBase = #(KitToolbar::register_widget(vm))
    mod.kit.KitToolbar = set_type_default() do mod.kit.KitToolbarBase{
        width: Fill
        height: #(MD.height_px as f64)
        padding: Inset{
            left: #(MD.pad_x_px as f64)
            right: #(MD.pad_x_px as f64)
            top: 0.0
            bottom: 0.0
        }
        flow: Right
        align: Align{ x: 0.0 y: 0.5 }
        spacing: #(MD.gap_px as f64)
        clip_x: false
        clip_y: false
        visible: true
        enabled: true
        window_id: "main"
        target_id: "workspace"
        a11y_name: "Toolbar"

        button_template: mod.kit.KitToolbarActionBtn{}
        sep_template: mod.kit.KitToolbarSep{}

        overflow_btn: mod.kit.KitIconButtonOutline{
            visible: false
            width: #(MD.icon_button_side_px as f64)
            height: #(MD.icon_button_side_px as f64)
            draw_bg +: { border_radius: 7.0 }
            a11y_name: "More actions"
            draw_icon +: {
                svg: mod.kit.icons.ellipsis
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
}

#[derive(Script, ScriptHook)]
#[repr(C)]
pub struct DrawKitToolbarSurface {
    #[deref]
    draw_super: DrawQuad,
    #[live(10.0)]
    pub border_radius: f32,
}

struct InlineToolbarWidget {
    command_id: String,
    widget: WidgetRef,
}

#[derive(Script, WidgetRef, WidgetSet, WidgetRegister)]
pub struct KitToolbar {
    #[uid]
    uid: WidgetUid,
    #[source]
    source: ScriptObjectRef,
    #[walk]
    walk: Walk,
    #[layout]
    layout: Layout,
    #[live]
    draw_bg: DrawKitToolbarSurface,

    #[live(true)]
    pub visible: bool,
    #[live(true)]
    pub enabled: bool,
    #[live]
    pub window_id: String,
    #[live]
    pub target_id: String,
    #[live]
    pub a11y_name: ArcStringMut,

    #[live]
    button_template: ScriptObjectRef,
    #[live]
    sep_template: ScriptObjectRef,
    #[live]
    pub overflow_btn: WidgetRef,

    #[rust]
    seeded: bool,
    #[rust]
    runtime_visible: bool,
    #[rust]
    runtime_enabled: bool,
    #[rust]
    width_override: Option<f64>,
    #[rust]
    last_measured_width: f64,
    #[rust]
    last_unconstrained_width: f64,
    #[rust]
    registry: CommandRegistry,
    #[rust]
    state: ToolbarState,
    #[rust]
    partition: ToolbarPartition,
    #[rust]
    btn_pool: Vec<WidgetRef>,
    #[rust]
    sep_pool: Vec<WidgetRef>,
    #[rust]
    active_buttons: Vec<InlineToolbarWidget>,
    #[rust]
    active_children: Vec<WidgetRef>,
    #[rust]
    alive_token: Option<Rc<Cell<bool>>>,
}

impl Drop for KitToolbar {
    fn drop(&mut self) {
        if let Some(tok) = &self.alive_token {
            tok.set(false);
        }
    }
}

impl WidgetNode for KitToolbar {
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
        if let Some(tok) = &self.alive_token {
            tok.set(visible && self.enabled);
        }
        if self.visible != visible {
            self.visible = visible;
            if !visible {
                KitHost::close_select_menu(cx, Some(self.uid), false, false);
            }
            self.redraw(cx);
        }
    }

    fn redraw(&mut self, cx: &mut Cx) {
        self.draw_bg.redraw(cx);
        for child in &self.active_children {
            child.redraw(cx);
        }
        self.overflow_btn.redraw(cx);
    }

    fn children(&self, visit: &mut dyn FnMut(LiveId, WidgetRef)) {
        for (i, child) in self.active_children.iter().enumerate() {
            visit(
                LiveId::from_num(live_id!(tb_item).0, i as u64),
                child.clone(),
            );
        }
        visit(live_id!(overflow_btn), self.overflow_btn.clone());
    }

    fn find_widgets_from_point(&self, cx: &Cx, point: DVec2, found: &mut dyn FnMut(&WidgetRef)) {
        if !self.visible {
            return;
        }
        for child in &self.active_children {
            child.find_widgets_from_point(cx, point, found);
        }
        if self.overflow_btn.visible() {
            self.overflow_btn.find_widgets_from_point(cx, point, found);
        }
    }
}

impl ScriptHook for KitToolbar {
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
            self.state
                .set_context(self.window_id.clone(), self.target_id.clone());
        } else if is_reload {
            self.visible = self.runtime_visible;
            self.enabled = self.runtime_enabled;
            self.btn_pool.clear();
            self.sep_pool.clear();
        } else {
            self.runtime_visible = self.visible;
            self.runtime_enabled = self.enabled;
            self.state
                .set_context(self.window_id.clone(), self.target_id.clone());
        }
        vm.with_cx_mut(|cx| {
            let w = self.effective_width();
            self.rebuild_partition(cx, w);
        });
    }
}

impl KitToolbar {
    fn effective_width(&self) -> f64 {
        if let Some(w) = self.width_override {
            return w;
        }
        if let Size::Fixed(w) = self.walk.width {
            return w;
        }
        if self.last_unconstrained_width > 1.0 {
            self.last_unconstrained_width
        } else if self.last_measured_width > 1.0 {
            self.last_measured_width
        } else {
            640.0
        }
    }

    pub fn set_context(
        &mut self,
        cx: &mut Cx,
        window_id: impl Into<String>,
        target_id: impl Into<String>,
    ) {
        let wid = window_id.into();
        let tid = target_id.into();
        self.window_id = wid.clone();
        self.target_id = tid.clone();
        self.state.set_context(wid, tid);
        self.redraw(cx);
    }

    pub fn set_commands_and_entries(
        &mut self,
        cx: &mut Cx,
        registry: CommandRegistry,
        entries: Vec<ToolbarEntry>,
    ) {
        self.registry = registry;
        self.state.set_entries(entries);
        let w = self.effective_width();
        self.rebuild_partition(cx, w);
        self.redraw(cx);
    }

    pub fn set_registry(&mut self, cx: &mut Cx, registry: CommandRegistry) {
        self.registry = registry;
        let w = self.effective_width();
        self.rebuild_partition(cx, w);
        self.redraw(cx);
    }

    pub fn set_width_limit(&mut self, cx: &mut Cx, width_px: Option<f64>) {
        self.width_override = width_px.map(|w| w.max(40.0));
        if let Some(w) = self.width_override {
            self.walk.width = Size::Fixed(w);
        } else {
            self.walk.width = Size::fill();
        }
        let w = self.effective_width();
        self.last_measured_width = w;
        self.rebuild_partition(cx, w);
        self.redraw(cx);
    }

    pub fn inline_command_ids(&self) -> Vec<String> {
        self.partition
            .inline_command_ids()
            .into_iter()
            .map(str::to_owned)
            .collect()
    }

    pub fn overflow_command_ids(&self) -> Vec<String> {
        self.partition
            .overflow
            .iter()
            .map(|o| o.id.clone())
            .collect()
    }

    pub fn has_overflow(&self) -> bool {
        self.partition.has_overflow()
    }

    fn focused_inline_command(&self, cx: &Cx) -> Option<String> {
        self.active_buttons.iter().find_map(|b| {
            let a = b.widget.area();
            (!a.is_empty() && cx.has_key_focus(a)).then(|| b.command_id.clone())
        })
    }

    fn rebuild_partition(&mut self, cx: &mut Cx, avail_w: f64) {
        let prev_focused_cmd = self.focused_inline_command(cx);
        let prev_overflow_focused = {
            let a = self.overflow_btn.area();
            !a.is_empty() && cx.has_key_focus(a)
        };

        let next_part = self.state.partition(&self.registry, avail_w);
        let focus_action = ToolbarState::reconcile_focus_on_repartition(
            prev_focused_cmd.as_deref(),
            prev_overflow_focused,
            &next_part,
        );

        let need_btns = next_part
            .inline
            .iter()
            .filter(|i| matches!(i, ToolbarInlineItem::Command { .. }))
            .count();
        let need_seps = next_part
            .inline
            .iter()
            .filter(|i| matches!(i, ToolbarInlineItem::Separator))
            .count();

        if self.btn_pool.len() < need_btns && !self.button_template.is_zero() {
            let tpl = self.button_template.clone();
            while self.btn_pool.len() < need_btns {
                let w = cx.with_vm(|vm| WidgetRef::script_from_value(vm, tpl.as_object().into()));
                self.btn_pool.push(w);
            }
        }
        if self.sep_pool.len() < need_seps && !self.sep_template.is_zero() {
            let tpl = self.sep_template.clone();
            while self.sep_pool.len() < need_seps {
                let w = cx.with_vm(|vm| WidgetRef::script_from_value(vm, tpl.as_object().into()));
                self.sep_pool.push(w);
            }
        }

        self.active_buttons.clear();
        self.active_children.clear();
        let mut bi = 0usize;
        let mut si = 0usize;

        for item in &next_part.inline {
            match item {
                ToolbarInlineItem::Command {
                    command_id,
                    title,
                    enabled,
                    ..
                } => {
                    if let Some(bw) = self.btn_pool.get(bi).cloned() {
                        bi += 1;
                        bw.set_visible(cx, true);
                        bw.set_disabled(cx, !self.enabled || !*enabled);
                        bw.as_button().set_text(cx, title);
                        self.active_buttons.push(InlineToolbarWidget {
                            command_id: command_id.clone(),
                            widget: bw.clone(),
                        });
                        self.active_children.push(bw);
                    }
                }
                ToolbarInlineItem::Separator => {
                    if let Some(sw) = self.sep_pool.get(si).cloned() {
                        si += 1;
                        sw.set_visible(cx, true);
                        self.active_children.push(sw);
                    }
                }
            }
        }
        for unused in &self.btn_pool[bi..] {
            unused.set_visible(cx, false);
        }
        for unused in &self.sep_pool[si..] {
            unused.set_visible(cx, false);
        }

        let show_overflow = next_part.has_overflow();
        self.overflow_btn.set_visible(cx, show_overflow);
        self.overflow_btn.set_disabled(cx, !self.enabled);
        self.partition = next_part;

        // If overflow menu is currently open in KitHost, sync its live option list or close it!
        if KitHost::is_select_menu_open(cx, self.uid) {
            if self.partition.overflow.is_empty() {
                KitHost::close_select_menu(cx, Some(self.uid), true, false);
            } else {
                let trig = self.overflow_btn.area();
                let rect = KitHost::resolved_area_rect(cx, trig).unwrap_or_else(|| trig.rect(cx));
                KitHost::sync_select_menu_anchor(
                    cx,
                    self.uid,
                    trig,
                    Some(rect),
                    &self.partition.overflow,
                    "",
                );
            }
        }

        match focus_action {
            ToolbarFocusTarget::Unchanged => {}
            ToolbarFocusTarget::MoveToOverflowTrigger => {
                let a = self.overflow_btn.area();
                if !a.is_empty() {
                    cx.set_key_focus(a);
                }
            }
            ToolbarFocusTarget::MoveToInlineCommand(cid) => {
                if let Some(b) = self.active_buttons.iter().find(|b| b.command_id == cid) {
                    let a = b.widget.area();
                    if !a.is_empty() {
                        cx.set_key_focus(a);
                    }
                }
            }
            ToolbarFocusTarget::Clear => {
                cx.set_key_focus(Area::Empty);
            }
        }
        cx.widget_tree_mark_dirty(self.uid);
    }

    pub fn open_overflow_menu(&mut self, cx: &mut Cx) {
        if !self.enabled || !self.visible || self.partition.overflow.is_empty() {
            return;
        }
        let alive = self
            .alive_token
            .get_or_insert_with(|| Rc::new(Cell::new(true)))
            .clone();
        alive.set(true);
        let trig_area = self.overflow_btn.area();
        let anchor_rect =
            KitHost::resolved_area_rect(cx, trig_area).unwrap_or_else(|| trig_area.rect(cx));
        KitHost::open_select_menu(
            cx,
            SelectMenuRequest {
                owner_uid: self.uid,
                owner_alive: Some(Rc::downgrade(&alive)),
                trigger_area: trig_area,
                anchor_rect,
                options: self.partition.overflow.clone(),
                selected_id: String::new(),
                highlighted: None,
                scroll_y: 0.0,
                opened_by_pointer_press: false,
            },
        );
        cx.widget_action(self.uid, KitToolbarAction::OverflowOpened);
    }

    pub(crate) fn commit_from_host(&mut self, cx: &mut Cx, command_id: &str) {
        self.dispatch_command(cx, command_id);
    }

    fn dispatch_command(&mut self, cx: &mut Cx, command_id: &str) {
        match self.state.invoke(&self.registry, command_id) {
            Ok(inv) => {
                cx.widget_action(self.uid, KitToolbarAction::Invoked(inv));
            }
            Err(rej) => {
                cx.widget_action(self.uid, KitToolbarAction::Rejected(rej));
            }
        }
    }

    pub fn invoked(&self, actions: &Actions) -> Option<CommandInvoke> {
        for act in actions.filter_widget_actions_cast::<KitToolbarAction>(self.uid) {
            if let KitToolbarAction::Invoked(inv) = act {
                return Some(inv);
            }
        }
        None
    }

    pub fn rejected(&self, actions: &Actions) -> Option<CommandReject> {
        for act in actions.filter_widget_actions_cast::<KitToolbarAction>(self.uid) {
            if let KitToolbarAction::Rejected(rej) = act {
                return Some(rej);
            }
        }
        None
    }
}

impl Widget for KitToolbar {
    fn semantics(&self, _cx: &Cx, node: &mut a11y_tree::Node) {
        node.role = a11y_tree::Role::Toolbar;
        node.states.set(a11y_tree::States::HIDDEN, !self.visible);
        node.states.set(a11y_tree::States::DISABLED, !self.enabled);
        let name = self.a11y_name.as_ref();
        makepad_platform::a11y::set_string(
            &mut node.name,
            if name.is_empty() { "Toolbar" } else { name },
        );
    }

    fn is_interactive(&self) -> bool {
        false
    }

    fn handle_event(&mut self, cx: &mut Cx, event: &Event, scope: &mut Scope) {
        if !self.visible || !self.enabled {
            return;
        }
        let suppress_overflow_key = matches!(event, Event::KeyDown(_) | Event::KeyUp(_))
            && (KitHost::is_select_menu_open(cx, self.uid)
                || KitHost::menu_just_closed_for(cx, self.uid));
        let child_acts = cx.capture_actions(|cx| {
            for child in &self.active_children {
                child.handle_event(cx, event, scope);
            }
            if self.overflow_btn.visible() && !suppress_overflow_key {
                self.overflow_btn.handle_event(cx, event, scope);
            }
        });

        let mut clicked_cmd: Option<String> = None;
        for b in &self.active_buttons {
            if b.widget.as_button().clicked(&child_acts) {
                clicked_cmd = Some(b.command_id.clone());
                break;
            }
        }
        let overflow_clicked =
            self.overflow_btn.visible() && self.overflow_btn.as_button().clicked(&child_acts);
        cx.extend_actions(child_acts);

        if let Some(cid) = clicked_cmd {
            self.dispatch_command(cx, &cid);
            return;
        }
        if overflow_clicked && !KitHost::menu_just_closed_for(cx, self.uid) {
            if KitHost::is_select_menu_open(cx, self.uid) {
                KitHost::close_select_menu(cx, Some(self.uid), true, true);
            } else {
                self.open_overflow_menu(cx);
            }
        }
    }

    fn draw_walk(&mut self, cx: &mut Cx2d, scope: &mut Scope, walk: Walk) -> DrawStep {
        if !self.visible {
            return DrawStep::done();
        }
        let parent_w = cx.turtle().inner_width();
        if parent_w.is_finite() && parent_w > 1.0 {
            self.last_unconstrained_width = parent_w;
        }
        let measured_w = match self.width_override {
            Some(w) => w,
            None => match walk.width {
                Size::Fixed(w) => w,
                _ => {
                    if parent_w.is_finite() && parent_w > 1.0 {
                        parent_w
                    } else {
                        self.effective_width()
                    }
                }
            },
        };
        if (measured_w - self.last_measured_width).abs() > 1.0 {
            self.last_measured_width = measured_w;
            self.rebuild_partition(cx.cx, measured_w);
        }

        self.draw_bg.begin(cx, walk, self.layout);
        for child in &self.active_children {
            let cw = child.walk(cx.cx);
            let _ = child.draw_walk(cx, scope, cw);
        }
        if self.overflow_btn.visible() {
            let ow = self.overflow_btn.walk(cx.cx);
            let _ = self.overflow_btn.draw_walk(cx, scope, ow);
        }
        self.draw_bg.end(cx);
        DrawStep::done()
    }
}

impl KitToolbarRef {
    pub fn set_context(
        &self,
        cx: &mut Cx,
        window_id: impl Into<String>,
        target_id: impl Into<String>,
    ) {
        if let Some(mut tb) = self.borrow_mut() {
            tb.set_context(cx, window_id, target_id);
        }
    }

    pub fn set_commands_and_entries(
        &self,
        cx: &mut Cx,
        registry: CommandRegistry,
        entries: Vec<ToolbarEntry>,
    ) {
        if let Some(mut tb) = self.borrow_mut() {
            tb.set_commands_and_entries(cx, registry, entries);
        }
    }

    pub fn set_registry(&self, cx: &mut Cx, registry: CommandRegistry) {
        if let Some(mut tb) = self.borrow_mut() {
            tb.set_registry(cx, registry);
        }
    }

    pub fn set_width_limit(&self, cx: &mut Cx, width_px: Option<f64>) {
        if let Some(mut tb) = self.borrow_mut() {
            tb.set_width_limit(cx, width_px);
        }
    }

    pub fn open_overflow_menu(&self, cx: &mut Cx) {
        if let Some(mut tb) = self.borrow_mut() {
            tb.open_overflow_menu(cx);
        }
    }

    pub fn inline_command_ids(&self) -> Vec<String> {
        self.borrow()
            .map_or_else(Vec::new, |tb| tb.inline_command_ids())
    }

    pub fn overflow_command_ids(&self) -> Vec<String> {
        self.borrow()
            .map_or_else(Vec::new, |tb| tb.overflow_command_ids())
    }

    pub fn has_overflow(&self) -> bool {
        self.borrow().is_some_and(|tb| tb.has_overflow())
    }

    pub fn invoked(&self, actions: &Actions) -> Option<CommandInvoke> {
        self.borrow().and_then(|tb| tb.invoked(actions))
    }

    pub fn rejected(&self, actions: &Actions) -> Option<CommandReject> {
        self.borrow().and_then(|tb| tb.rejected(actions))
    }
}
