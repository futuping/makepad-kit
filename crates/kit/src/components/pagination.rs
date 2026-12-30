//! Host-controlled 1-indexed pagination bar (`K-039 KitPagination`, `features = ["data"]`)
//! aligned with `shadcn/ui` Base `Pagination` (`base-nova` `32px` Ghost/Outline links,
//! `Role::Navigation`, ellipsis gaps, loading lock, single fallback request on last-page item
//! deletion, stale-epoch rejection, and unknown-total `has_next` mode that never guesses a fake
//! last page).
use crate::makepad_widgets::*;
pub use makepad_kit_model::{
    PaginationMetrics, PaginationRequest, PaginationSlot, PaginationState,
};

const MD: PaginationMetrics = PaginationMetrics::DEFAULT;
const MAX_SLOT_POOL: usize = 7;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum KitPaginationAction {
    #[default]
    None,
    PageRequested(PaginationRequest),
}

script_mod! {
    use mod.prelude.widgets_internal.*
    use mod.widgets.*
    let p = mod.kit.palette

    mod.kit.KitPaginationPageActiveBtn = mod.kit.KitButtonOutline{
        width: Fit
        height: #(MD.button_height_px as f64)
        padding: Inset{ left: 11.5 right: 11.5 top: 0.0 bottom: 0.0 }
        draw_bg +: { border_radius: #(MD.radius_px as f64) }
    }

    mod.kit.KitPaginationPageGhostBtn = mod.kit.KitButtonGhost{
        width: Fit
        height: #(MD.button_height_px as f64)
        padding: Inset{ left: 11.5 right: 11.5 top: 0.0 bottom: 0.0 }
        draw_bg +: { border_radius: #(MD.radius_px as f64) }
    }

    mod.kit.KitPaginationBase = #(KitPagination::register_widget(vm))
    mod.kit.KitPagination = set_type_default() do mod.kit.KitPaginationBase{
        width: Fit
        height: #(MD.button_height_px as f64)
        visible: true
        enabled: true
        page: 1
        page_size: 10
        total_items: 0
        unknown_total: false
        has_next_when_unknown: false
        a11y_name: "Pagination"

        prev_btn: mod.kit.KitButtonGhost{
            height: #(MD.button_height_px as f64)
            padding: Inset{ left: 10.0 right: 10.0 top: 0.0 bottom: 0.0 }
            draw_bg +: { border_radius: #(MD.radius_px as f64) }
            text: "‹ Previous"
        }
        next_btn: mod.kit.KitButtonGhost{
            height: #(MD.button_height_px as f64)
            padding: Inset{ left: 10.0 right: 10.0 top: 0.0 bottom: 0.0 }
            draw_bg +: { border_radius: #(MD.radius_px as f64) }
            text: "Next ›"
        }
        active_page_template: mod.kit.KitPaginationPageActiveBtn{}
        ghost_page_template: mod.kit.KitPaginationPageGhostBtn{}

        draw_ellipsis +: {
            color: p.muted
            text_style: mod.kit.medium{
                font_size: #(MD.font_px * 0.75)
                line_spacing: 1.0
            }
        }
        draw_bg +: {
            pixel: fn() {
                return vec4(0.0, 0.0, 0.0, 0.0)
            }
        }
    }
}

#[derive(Script, WidgetRef, WidgetSet, WidgetRegister)]
pub struct KitPagination {
    #[uid]
    uid: WidgetUid,
    #[source]
    source: ScriptObjectRef,
    #[walk]
    walk: Walk,
    #[live]
    draw_bg: DrawQuad,
    #[live]
    draw_ellipsis: DrawText,

    #[live(true)]
    pub visible: bool,
    #[live(true)]
    pub enabled: bool,
    #[live(1)]
    page: usize,
    #[live(10)]
    page_size: usize,
    #[live(0)]
    total_items: usize,
    #[live(false)]
    unknown_total: bool,
    #[live(false)]
    has_next_when_unknown: bool,
    #[live]
    pub a11y_name: ArcStringMut,

    #[live]
    prev_btn: WidgetRef,
    #[live]
    next_btn: WidgetRef,
    #[live]
    active_page_template: ScriptObjectRef,
    #[live]
    ghost_page_template: ScriptObjectRef,

    #[rust]
    seeded: bool,
    #[rust]
    runtime_visible: bool,
    #[rust]
    runtime_enabled: bool,
    #[rust]
    state: PaginationState,
    #[rust]
    active_page_btn: WidgetRef,
    #[rust]
    ghost_pool: Vec<WidgetRef>,
    /// Active interactive page buttons for the current frame/state: `(page_number, widget_ref)`.
    #[rust]
    mounted_page_btns: Vec<(usize, WidgetRef)>,
}

impl KitPagination {
    fn ensure_button_pool(&mut self, cx: &mut Cx) {
        if self.active_page_btn.is_empty() && !self.active_page_template.is_zero() {
            let tpl = self.active_page_template.as_object();
            self.active_page_btn = cx.with_vm(|vm| WidgetRef::script_from_value(vm, tpl.into()));
        }
        if self.ghost_pool.len() < MAX_SLOT_POOL && !self.ghost_page_template.is_zero() {
            let tpl = self.ghost_page_template.as_object();
            while self.ghost_pool.len() < MAX_SLOT_POOL {
                let w = cx.with_vm(|vm| WidgetRef::script_from_value(vm, tpl.into()));
                self.ghost_pool.push(w);
            }
        }
    }

    fn rebuild_controls(&mut self, cx: &mut Cx) {
        self.ensure_button_pool(cx);
        let prev_disabled = !self.enabled || !self.state.can_go_prev();
        let next_disabled = !self.enabled || !self.state.can_go_next();
        self.prev_btn.as_button().set_disabled(cx, prev_disabled);
        self.next_btn.as_button().set_disabled(cx, next_disabled);

        self.mounted_page_btns.clear();
        let cur = self.state.page();
        let loading = self.state.is_loading();
        let mut ghost_cursor = 0usize;
        for slot in self.state.visible_slots() {
            if let PaginationSlot::Page(p) = slot {
                let label = p.to_string();
                if p == cur {
                    if !self.active_page_btn.is_empty() {
                        self.active_page_btn.set_text(cx, &label);
                        self.active_page_btn
                            .as_button()
                            .set_disabled(cx, !self.enabled || loading);
                        self.mounted_page_btns
                            .push((p, self.active_page_btn.clone()));
                    }
                } else if let Some(btn) = self.ghost_pool.get(ghost_cursor).cloned() {
                    ghost_cursor += 1;
                    btn.set_text(cx, &label);
                    btn.as_button().set_disabled(cx, !self.enabled || loading);
                    self.mounted_page_btns.push((p, btn));
                }
            }
        }
        cx.widget_tree_mark_dirty(self.uid);
    }

    pub fn state(&self) -> &PaginationState {
        &self.state
    }

    pub fn page(&self) -> usize {
        self.state.page()
    }

    pub fn page_size(&self) -> usize {
        self.state.page_size()
    }

    pub fn total_items(&self) -> Option<usize> {
        self.state.total_items()
    }

    pub fn total_pages(&self) -> Option<usize> {
        self.state.total_pages()
    }

    pub fn is_loading(&self) -> bool {
        self.state.is_loading()
    }

    pub fn set_enabled(&mut self, cx: &mut Cx, enabled: bool) {
        self.runtime_enabled = enabled;
        if self.enabled != enabled {
            self.enabled = enabled;
            self.rebuild_controls(cx);
            self.redraw(cx);
        }
    }

    /// Echo-free synchronization for known-total datasets (`page >= 1` 1-indexed).
    pub fn sync_known(&mut self, cx: &mut Cx, page: usize, page_size: usize, total_items: usize) {
        self.state.sync_host_known(page, page_size, total_items);
        self.rebuild_controls(cx);
        self.redraw(cx);
    }

    /// Echo-free synchronization for unknown-total datasets (`has_next` only; never guesses last page).
    pub fn sync_unknown(&mut self, cx: &mut Cx, page: usize, page_size: usize, has_next: bool) {
        self.state.sync_host_unknown(page, page_size, has_next);
        self.rebuild_controls(cx);
        self.redraw(cx);
    }

    /// Requests a specific 1-indexed page (emits `PageRequested` once if valid & not loading).
    pub fn request_page(&mut self, cx: &mut Cx, target_page: usize) -> Option<PaginationRequest> {
        if !self.enabled {
            return None;
        }
        let req = self.state.request_page(target_page)?;
        self.rebuild_controls(cx);
        self.redraw(cx);
        cx.widget_action(self.uid, KitPaginationAction::PageRequested(req));
        Some(req)
    }

    /// Requests a new `page_size` preserving the first-row anchor `(old_page - 1) * old_size`.
    pub fn request_page_size(
        &mut self,
        cx: &mut Cx,
        new_page_size: usize,
    ) -> Option<PaginationRequest> {
        if !self.enabled {
            return None;
        }
        let req = self.state.request_page_size(new_page_size)?;
        self.rebuild_controls(cx);
        self.redraw(cx);
        cx.widget_action(self.uid, KitPaginationAction::PageRequested(req));
        Some(req)
    }

    /// Reconciles `new_total_items` after item deletion (e.g. `21 -> 20` while on Page 3):
    /// emits a fallback `PageRequested` to the new last page **strictly ONCE**!
    pub fn reconcile_known_total(
        &mut self,
        cx: &mut Cx,
        new_total_items: usize,
    ) -> Option<PaginationRequest> {
        let maybe_req = self.state.reconcile_known_total(new_total_items);
        self.rebuild_controls(cx);
        self.redraw(cx);
        if let Some(req) = maybe_req {
            cx.widget_action(self.uid, KitPaginationAction::PageRequested(req));
        }
        maybe_req
    }

    /// Completes an in-flight request ONLY when `epoch` matches (echo-free; stale epochs return `false`).
    pub fn complete_request(
        &mut self,
        cx: &mut Cx,
        epoch: u64,
        confirmed_page: usize,
        confirmed_page_size: usize,
        total_items: Option<usize>,
        has_next_when_unknown: bool,
    ) -> bool {
        let ok = self.state.complete_request(
            epoch,
            confirmed_page,
            confirmed_page_size,
            total_items,
            has_next_when_unknown,
        );
        if ok {
            self.rebuild_controls(cx);
            self.redraw(cx);
        }
        ok
    }

    fn summary_label(&self) -> String {
        let base = {
            let s = self.a11y_name.as_ref().trim();
            if s.is_empty() {
                "Pagination"
            } else {
                s
            }
        };
        match self.state.total_pages() {
            Some(max_p) => format!(
                "{base}, Page {} of {}{}",
                self.state.page(),
                max_p,
                if self.state.is_loading() {
                    " (loading)"
                } else {
                    ""
                }
            ),
            None => format!(
                "{base}, Page {}{}",
                self.state.page(),
                if self.state.is_loading() {
                    " (loading)"
                } else if self.state.can_go_next() {
                    " (more available)"
                } else {
                    " (end reached)"
                }
            ),
        }
    }
}

impl ScriptHook for KitPagination {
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
            let p = self.page.max(1);
            let ps = self.page_size.max(1);
            self.state = if self.unknown_total {
                PaginationState::new_unknown(p, ps, self.has_next_when_unknown)
            } else {
                PaginationState::new_known(p, ps, self.total_items)
            };
        } else if is_reload && self.seeded {
            self.visible = self.runtime_visible;
            self.enabled = self.runtime_enabled;
            // Rebuild pooled buttons against the reloaded theme heap!
            self.active_page_btn = WidgetRef::default();
            self.ghost_pool.clear();
        } else {
            self.runtime_visible = self.visible;
            self.runtime_enabled = self.enabled;
        }
        vm.with_cx_mut(|cx| self.rebuild_controls(cx));
    }
}

impl WidgetNode for KitPagination {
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
        self.prev_btn.redraw(cx);
        for (_, btn) in &self.mounted_page_btns {
            btn.redraw(cx);
        }
        self.next_btn.redraw(cx);
    }

    fn children(&self, visit: &mut dyn FnMut(LiveId, WidgetRef)) {
        if !self.visible {
            return;
        }
        visit(live_id!(prev_btn), self.prev_btn.clone());
        for (i, (_, btn)) in self.mounted_page_btns.iter().enumerate() {
            visit(LiveId::from_num(live_id!(pbtn).0, i as u64), btn.clone());
        }
        visit(live_id!(next_btn), self.next_btn.clone());
    }

    fn find_widgets_from_point(&self, cx: &Cx, point: DVec2, found: &mut dyn FnMut(&WidgetRef)) {
        if !self.visible {
            return;
        }
        self.prev_btn.find_widgets_from_point(cx, point, found);
        for (_, btn) in &self.mounted_page_btns {
            btn.find_widgets_from_point(cx, point, found);
        }
        self.next_btn.find_widgets_from_point(cx, point, found);
    }
}

impl Widget for KitPagination {
    fn semantics(&self, _cx: &Cx, node: &mut a11y_tree::Node) {
        node.role = a11y_tree::Role::Navigation;
        node.states.set(a11y_tree::States::DISABLED, !self.enabled);
        node.states
            .set(a11y_tree::States::BUSY, self.state.is_loading());
        makepad_platform::a11y::set_string(&mut node.name, &self.summary_label());
        makepad_platform::a11y::set_string(&mut node.value, &self.state.page().to_string());
    }

    fn is_interactive(&self) -> bool {
        false
    }

    fn handle_event(&mut self, cx: &mut Cx, event: &Event, scope: &mut Scope) {
        if !self.visible || !self.enabled {
            return;
        }
        let prev_acts = cx.capture_actions(|cx| {
            self.prev_btn.handle_event(cx, event, scope);
        });
        if self.prev_btn.as_button().clicked(&prev_acts) {
            if let Some(req) = self.state.request_prev() {
                self.rebuild_controls(cx);
                self.redraw(cx);
                cx.widget_action(self.uid, KitPaginationAction::PageRequested(req));
                return;
            }
        }

        let snapshot: Vec<(usize, WidgetRef)> = self.mounted_page_btns.clone();
        for (target_page, btn) in snapshot {
            let acts = cx.capture_actions(|cx| {
                btn.handle_event(cx, event, scope);
            });
            if btn.as_button().clicked(&acts) {
                if let Some(req) = self.state.request_page(target_page) {
                    self.rebuild_controls(cx);
                    self.redraw(cx);
                    cx.widget_action(self.uid, KitPaginationAction::PageRequested(req));
                    return;
                }
            }
        }

        let next_acts = cx.capture_actions(|cx| {
            self.next_btn.handle_event(cx, event, scope);
        });
        if self.next_btn.as_button().clicked(&next_acts) {
            if let Some(req) = self.state.request_next() {
                self.rebuild_controls(cx);
                self.redraw(cx);
                cx.widget_action(self.uid, KitPaginationAction::PageRequested(req));
            }
        }
    }

    fn draw_walk(&mut self, cx: &mut Cx2d, scope: &mut Scope, walk: Walk) -> DrawStep {
        if !self.visible {
            return DrawStep::done();
        }
        if self.mounted_page_btns.is_empty() && !self.active_page_template.is_zero() {
            self.rebuild_controls(cx.cx.cx);
        }

        self.draw_bg.begin(
            cx,
            walk,
            Layout {
                flow: Flow::right(),
                align: Align { x: 0.0, y: 0.5 },
                spacing: MD.gap_px as f64,
                clip_x: false,
                clip_y: false,
                ..Default::default()
            },
        );

        let pw = self.prev_btn.walk(cx.cx.cx);
        let _ = self.prev_btn.draw_walk(cx, scope, pw);

        let slots = self.state.visible_slots();
        let mut btn_cursor = 0usize;
        let slot_h = MD.button_height_px as f64;
        for slot in slots {
            match slot {
                PaginationSlot::Page(_) => {
                    if let Some((_, btn)) = self.mounted_page_btns.get(btn_cursor) {
                        btn_cursor += 1;
                        let bw = btn.walk(cx.cx.cx);
                        let _ = btn.draw_walk(cx, scope, bw);
                    }
                }
                PaginationSlot::Ellipsis => {
                    let elaid = self.draw_ellipsis.layout(
                        cx.cx.cx,
                        0.0,
                        0.0,
                        None,
                        false,
                        Align::default(),
                        "…",
                    );
                    let th = (elaid.size_in_lpxs.height * self.draw_ellipsis.font_scale) as f64;
                    let tw = (elaid.size_in_lpxs.width * self.draw_ellipsis.font_scale) as f64;
                    let box_w = (MD.page_button_side_px as f64).max(tw + 8.0);
                    cx.begin_turtle(
                        Walk::fixed(box_w, slot_h),
                        Layout {
                            padding: Inset {
                                left: ((box_w - tw) * 0.5).max(0.0),
                                top: ((slot_h - th) * 0.5).max(0.0),
                                ..Default::default()
                            },
                            clip_x: false,
                            clip_y: false,
                            ..Default::default()
                        },
                    );
                    self.draw_ellipsis
                        .draw_walk_laidout(cx, Walk::fit(), &elaid);
                    cx.end_turtle();
                }
            }
        }

        let nw = self.next_btn.walk(cx.cx.cx);
        let _ = self.next_btn.draw_walk(cx, scope, nw);
        self.draw_bg.end(cx);
        DrawStep::done()
    }
}

impl KitPaginationRef {
    pub fn page_requested(&self, actions: &Actions) -> Option<PaginationRequest> {
        let uid = self.borrow()?.widget_uid();
        for act in actions.filter_widget_actions_cast::<KitPaginationAction>(uid) {
            if let KitPaginationAction::PageRequested(req) = act {
                return Some(req);
            }
        }
        None
    }

    pub fn page(&self) -> usize {
        self.borrow().map_or(1, |inner| inner.page())
    }

    pub fn page_size(&self) -> usize {
        self.borrow().map_or(10, |inner| inner.page_size())
    }

    pub fn total_items(&self) -> Option<usize> {
        self.borrow().and_then(|inner| inner.total_items())
    }

    pub fn total_pages(&self) -> Option<usize> {
        self.borrow().and_then(|inner| inner.total_pages())
    }

    pub fn is_loading(&self) -> bool {
        self.borrow().is_some_and(|inner| inner.is_loading())
    }

    pub fn set_enabled(&self, cx: &mut Cx, enabled: bool) {
        if let Some(mut inner) = self.borrow_mut() {
            inner.set_enabled(cx, enabled);
        }
    }

    pub fn sync_known(&self, cx: &mut Cx, page: usize, page_size: usize, total_items: usize) {
        if let Some(mut inner) = self.borrow_mut() {
            inner.sync_known(cx, page, page_size, total_items);
        }
    }

    pub fn sync_unknown(&self, cx: &mut Cx, page: usize, page_size: usize, has_next: bool) {
        if let Some(mut inner) = self.borrow_mut() {
            inner.sync_unknown(cx, page, page_size, has_next);
        }
    }

    pub fn request_page(&self, cx: &mut Cx, target_page: usize) -> Option<PaginationRequest> {
        self.borrow_mut()
            .and_then(|mut inner| inner.request_page(cx, target_page))
    }

    pub fn request_page_size(
        &self,
        cx: &mut Cx,
        new_page_size: usize,
    ) -> Option<PaginationRequest> {
        self.borrow_mut()
            .and_then(|mut inner| inner.request_page_size(cx, new_page_size))
    }

    pub fn reconcile_known_total(
        &self,
        cx: &mut Cx,
        new_total_items: usize,
    ) -> Option<PaginationRequest> {
        self.borrow_mut()
            .and_then(|mut inner| inner.reconcile_known_total(cx, new_total_items))
    }

    pub fn complete_request(
        &self,
        cx: &mut Cx,
        epoch: u64,
        confirmed_page: usize,
        confirmed_page_size: usize,
        total_items: Option<usize>,
        has_next_when_unknown: bool,
    ) -> bool {
        self.borrow_mut().is_some_and(|mut inner| {
            inner.complete_request(
                cx,
                epoch,
                confirmed_page,
                confirmed_page_size,
                total_items,
                has_next_when_unknown,
            )
        })
    }
}
