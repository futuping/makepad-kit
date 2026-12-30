//! Hierarchical path breadcrumb (`K-033 KitBreadcrumb`, `features = ["workbench"]`)
//! aligned with `shadcn/ui` Base (`base-nova` `14px` muted ancestor links, `14px` decorative
//! `chevron-right` separators, `24×24` `…` middle-collapse dropdown button hosted by resident
//! `KitHost`, and non-reopenable `text-foreground` current page leaf).
use crate::{
    components::host::{KitHost, SelectMenuRequest},
    makepad_widgets::*,
};
pub use makepad_kit_model::{
    BreadcrumbDisplayItem, BreadcrumbMetrics, BreadcrumbSegment, BreadcrumbState,
};
use std::{cell::Cell, rc::Rc};

const MD: BreadcrumbMetrics = BreadcrumbMetrics::DEFAULT;

#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub enum KitBreadcrumbAction {
    #[default]
    None,
    Navigated(String),
    MenuOpened,
    MenuDismissed,
}

script_mod! {
    use mod.prelude.widgets_internal.*
    use mod.widgets.*
    let p = mod.kit.palette

    mod.kit.KitBreadcrumbLinkBtn = mod.kit.KitButtonGhost{
        height: 24.0
        padding: Inset{ left: 6.0 right: 6.0 top: 0.0 bottom: 0.0 }
        draw_bg +: { border_radius: 6.0 }
        draw_text +: {
            color: p.muted
            color_hover: p.foreground
            color_down: p.foreground
            color_focus: p.foreground
            text_style: mod.kit.regular{ font_size: #(MD.font_px * 0.75) }
        }
    }

    mod.kit.KitBreadcrumbSep = mod.kit.KitIconSm{
        draw_icon +: {
            svg: mod.kit.icons.chevron_right
            color: p.muted
        }
    }

    mod.kit.KitBreadcrumbCurrent = mod.kit.KitLabel{
        draw_text +: {
            color: p.foreground
            max_lines: 1
            text_overflow: TextOverflow.Ellipsis
            text_style: mod.kit.medium{ font_size: #(MD.font_px * 0.75) }
        }
    }

    mod.kit.KitBreadcrumbBase = #(KitBreadcrumb::register_widget(vm))
    mod.kit.KitBreadcrumb = set_type_default() do mod.kit.KitBreadcrumbBase{
        width: Fill
        height: #(MD.height_px as f64)
        flow: Right
        align: Align{ x: 0.0 y: 0.5 }
        spacing: #(MD.gap_px as f64)
        clip_x: false
        clip_y: false
        visible: true
        enabled: true
        a11y_name: "Breadcrumb"

        link_template: mod.kit.KitBreadcrumbLinkBtn{}
        sep_template: mod.kit.KitBreadcrumbSep{}
        current_label: mod.kit.KitBreadcrumbCurrent{}

        ellipsis_btn: mod.kit.KitIconButtonGhost{
            visible: false
            width: #(MD.ellipsis_side_px as f64)
            height: #(MD.ellipsis_side_px as f64)
            draw_bg +: { border_radius: 6.0 }
            a11y_name: "More breadcrumbs"
            draw_icon +: {
                svg: mod.kit.icons.ellipsis
                color: p.muted
            }
        }
    }
}

struct InlineBreadcrumbLink {
    segment_id: String,
    widget: WidgetRef,
}

#[derive(Script, WidgetRef, WidgetSet, WidgetRegister)]
pub struct KitBreadcrumb {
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

    #[live(true)]
    pub visible: bool,
    #[live(true)]
    pub enabled: bool,
    #[live]
    pub a11y_name: ArcStringMut,

    #[live]
    link_template: ScriptObjectRef,
    #[live]
    sep_template: ScriptObjectRef,
    #[live]
    pub current_label: WidgetRef,
    #[live]
    pub ellipsis_btn: WidgetRef,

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
    state: BreadcrumbState,
    #[rust]
    link_pool: Vec<WidgetRef>,
    #[rust]
    sep_pool: Vec<WidgetRef>,
    #[rust]
    active_links: Vec<InlineBreadcrumbLink>,
    #[rust]
    ordered_children: Vec<WidgetRef>,
    #[rust]
    alive_token: Option<Rc<Cell<bool>>>,
}

impl Drop for KitBreadcrumb {
    fn drop(&mut self) {
        if let Some(tok) = &self.alive_token {
            tok.set(false);
        }
    }
}

impl WidgetNode for KitBreadcrumb {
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
        self.area.redraw(cx);
        for child in &self.ordered_children {
            child.redraw(cx);
        }
    }

    fn children(&self, visit: &mut dyn FnMut(LiveId, WidgetRef)) {
        for (i, child) in self.ordered_children.iter().enumerate() {
            visit(
                LiveId::from_num(live_id!(bc_item).0, i as u64),
                child.clone(),
            );
        }
    }

    fn find_widgets_from_point(&self, cx: &Cx, point: DVec2, found: &mut dyn FnMut(&WidgetRef)) {
        if !self.visible {
            return;
        }
        for child in &self.ordered_children {
            child.find_widgets_from_point(cx, point, found);
        }
    }
}

impl ScriptHook for KitBreadcrumb {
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
        } else if is_reload {
            self.visible = self.runtime_visible;
            self.enabled = self.runtime_enabled;
            self.link_pool.clear();
            self.sep_pool.clear();
        } else {
            self.runtime_visible = self.visible;
            self.runtime_enabled = self.enabled;
        }
        vm.with_cx_mut(|cx| {
            let w = self.effective_width();
            self.rebuild_items(cx, w);
        });
    }
}

impl KitBreadcrumb {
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
            560.0
        }
    }

    pub fn set_segments(&mut self, cx: &mut Cx, segments: Vec<BreadcrumbSegment>) {
        self.state.set_segments(segments);
        let w = self.effective_width();
        self.rebuild_items(cx, w);
        self.redraw(cx);
    }

    pub fn segments(&self) -> &[BreadcrumbSegment] {
        self.state.segments()
    }

    pub fn set_width_limit(&mut self, cx: &mut Cx, width_px: Option<f64>) {
        self.width_override = width_px.map(|w| w.max(96.0));
        if let Some(w) = self.width_override {
            self.walk.width = Size::Fixed(w);
        } else {
            self.walk.width = Size::fill();
        }
        let w = self.effective_width();
        self.last_measured_width = w;
        self.rebuild_items(cx, w);
        self.redraw(cx);
    }

    pub fn has_collapsed_ancestors(&self) -> bool {
        !self
            .state
            .collapsed_select_options(self.effective_width())
            .is_empty()
    }

    fn truncate_display(label: &str, max_chars: usize) -> String {
        let count = label.chars().count();
        if count <= max_chars {
            label.to_owned()
        } else {
            label
                .chars()
                .take(max_chars.saturating_sub(1))
                .collect::<String>()
                + "…"
        }
    }

    fn rebuild_items(&mut self, cx: &mut Cx, avail_w: f64) {
        let items = self.state.visible_items(avail_w);
        let need_links = items
            .iter()
            .filter(|i| matches!(i, BreadcrumbDisplayItem::AncestorLink { .. }))
            .count();
        let need_seps = items.len().saturating_sub(1);

        if self.link_pool.len() < need_links && !self.link_template.is_zero() {
            let tpl = self.link_template.clone();
            while self.link_pool.len() < need_links {
                let w = cx.with_vm(|vm| WidgetRef::script_from_value(vm, tpl.as_object().into()));
                self.link_pool.push(w);
            }
        }
        if self.sep_pool.len() < need_seps && !self.sep_template.is_zero() {
            let tpl = self.sep_template.clone();
            while self.sep_pool.len() < need_seps {
                let w = cx.with_vm(|vm| WidgetRef::script_from_value(vm, tpl.as_object().into()));
                self.sep_pool.push(w);
            }
        }

        self.active_links.clear();
        self.ordered_children.clear();
        self.ellipsis_btn.set_visible(cx, false);
        self.current_label.set_visible(cx, false);

        let mut li = 0usize;
        let mut si = 0usize;

        for (idx, item) in items.iter().enumerate() {
            if idx > 0 {
                if let Some(sep_w) = self.sep_pool.get(si).cloned() {
                    si += 1;
                    sep_w.set_visible(cx, true);
                    self.ordered_children.push(sep_w);
                }
            }
            match item {
                BreadcrumbDisplayItem::AncestorLink { id, label, enabled } => {
                    if let Some(lw) = self.link_pool.get(li).cloned() {
                        li += 1;
                        lw.set_visible(cx, true);
                        lw.set_disabled(cx, !self.enabled || !*enabled);
                        let short = Self::truncate_display(label, 18);
                        lw.as_button().set_text(cx, &short);
                        self.active_links.push(InlineBreadcrumbLink {
                            segment_id: id.clone(),
                            widget: lw.clone(),
                        });
                        self.ordered_children.push(lw);
                    }
                }
                BreadcrumbDisplayItem::Ellipsis { .. } => {
                    self.ellipsis_btn.set_visible(cx, true);
                    self.ellipsis_btn.set_disabled(cx, !self.enabled);
                    self.ordered_children.push(self.ellipsis_btn.clone());
                }
                BreadcrumbDisplayItem::CurrentPage { label, .. } => {
                    self.current_label.set_visible(cx, true);
                    self.current_label.as_label().set_text(cx, label);
                    self.ordered_children.push(self.current_label.clone());
                }
            }
        }
        for unused in &self.link_pool[li..] {
            unused.set_visible(cx, false);
        }
        for unused in &self.sep_pool[si..] {
            unused.set_visible(cx, false);
        }

        if KitHost::is_select_menu_open(cx, self.uid) {
            let opts = self.state.collapsed_select_options(avail_w);
            if opts.is_empty() {
                KitHost::close_select_menu(cx, Some(self.uid), true, false);
            } else {
                let trig = self.ellipsis_btn.area();
                let rect = KitHost::resolved_area_rect(cx, trig).unwrap_or_else(|| trig.rect(cx));
                KitHost::sync_select_menu_anchor(cx, self.uid, trig, Some(rect), &opts, "");
            }
        }
        cx.widget_tree_mark_dirty(self.uid);
    }

    pub fn open_collapsed_menu(&mut self, cx: &mut Cx) {
        if !self.enabled || !self.visible {
            return;
        }
        let opts = self.state.collapsed_select_options(self.effective_width());
        if opts.is_empty() {
            return;
        }
        let alive = self
            .alive_token
            .get_or_insert_with(|| Rc::new(Cell::new(true)))
            .clone();
        alive.set(true);
        let trig_area = self.ellipsis_btn.area();
        let anchor_rect =
            KitHost::resolved_area_rect(cx, trig_area).unwrap_or_else(|| trig_area.rect(cx));
        KitHost::open_select_menu(
            cx,
            SelectMenuRequest {
                owner_uid: self.uid,
                owner_alive: Some(Rc::downgrade(&alive)),
                trigger_area: trig_area,
                anchor_rect,
                options: opts,
                selected_id: String::new(),
                highlighted: None,
                scroll_y: 0.0,
                opened_by_pointer_press: false,
            },
        );
        cx.widget_action(self.uid, KitBreadcrumbAction::MenuOpened);
    }

    pub(crate) fn commit_from_host(&mut self, cx: &mut Cx, segment_id: &str) {
        if let Some(target) = self.state.try_navigate(segment_id) {
            cx.widget_action(self.uid, KitBreadcrumbAction::Navigated(target));
        }
    }

    pub fn navigated(&self, actions: &Actions) -> Option<String> {
        for act in actions.filter_widget_actions_cast::<KitBreadcrumbAction>(self.uid) {
            if let KitBreadcrumbAction::Navigated(id) = act {
                return Some(id);
            }
        }
        None
    }
}

impl Widget for KitBreadcrumb {
    fn semantics(&self, _cx: &Cx, node: &mut a11y_tree::Node) {
        node.role = a11y_tree::Role::Navigation;
        node.states.set(a11y_tree::States::HIDDEN, !self.visible);
        let name = self.a11y_name.as_ref();
        makepad_platform::a11y::set_string(
            &mut node.name,
            if name.is_empty() { "Breadcrumb" } else { name },
        );
        let full_trail = self
            .state
            .segments()
            .iter()
            .map(|s| s.label.as_str())
            .collect::<Vec<_>>()
            .join(" / ");
        makepad_platform::a11y::set_string(&mut node.value, &full_trail);
    }

    fn is_interactive(&self) -> bool {
        false
    }

    fn handle_event(&mut self, cx: &mut Cx, event: &Event, scope: &mut Scope) {
        if !self.visible || !self.enabled {
            return;
        }
        let suppress_ellipsis_key = matches!(event, Event::KeyDown(_) | Event::KeyUp(_))
            && (KitHost::is_select_menu_open(cx, self.uid)
                || KitHost::menu_just_closed_for(cx, self.uid));
        let child_acts = cx.capture_actions(|cx| {
            for child in &self.ordered_children {
                if suppress_ellipsis_key && *child == self.ellipsis_btn {
                    continue;
                }
                child.handle_event(cx, event, scope);
            }
        });

        let mut clicked_seg: Option<String> = None;
        for link in &self.active_links {
            if link.widget.as_button().clicked(&child_acts) {
                clicked_seg = Some(link.segment_id.clone());
                break;
            }
        }
        let ellipsis_clicked =
            self.ellipsis_btn.visible() && self.ellipsis_btn.as_button().clicked(&child_acts);
        cx.extend_actions(child_acts);

        if let Some(seg_id) = clicked_seg {
            if let Some(valid) = self.state.try_navigate(&seg_id) {
                cx.widget_action(self.uid, KitBreadcrumbAction::Navigated(valid));
            }
            return;
        }
        if ellipsis_clicked && !KitHost::menu_just_closed_for(cx, self.uid) {
            if KitHost::is_select_menu_open(cx, self.uid) {
                KitHost::close_select_menu(cx, Some(self.uid), true, true);
            } else {
                self.open_collapsed_menu(cx);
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
            self.rebuild_items(cx.cx, measured_w);
        }

        cx.begin_turtle(walk, self.layout);
        for child in &self.ordered_children {
            let cw = child.walk(cx.cx);
            let _ = child.draw_walk(cx, scope, cw);
        }
        cx.end_turtle_with_area(&mut self.area);
        DrawStep::done()
    }
}

impl KitBreadcrumbRef {
    pub fn set_segments(&self, cx: &mut Cx, segments: Vec<BreadcrumbSegment>) {
        if let Some(mut bc) = self.borrow_mut() {
            bc.set_segments(cx, segments);
        }
    }

    pub fn set_width_limit(&self, cx: &mut Cx, width_px: Option<f64>) {
        if let Some(mut bc) = self.borrow_mut() {
            bc.set_width_limit(cx, width_px);
        }
    }

    pub fn open_collapsed_menu(&self, cx: &mut Cx) {
        if let Some(mut bc) = self.borrow_mut() {
            bc.open_collapsed_menu(cx);
        }
    }

    pub fn has_collapsed_ancestors(&self) -> bool {
        self.borrow().is_some_and(|bc| bc.has_collapsed_ancestors())
    }

    pub fn navigated(&self, actions: &Actions) -> Option<String> {
        self.borrow().and_then(|bc| bc.navigated(actions))
    }
}
