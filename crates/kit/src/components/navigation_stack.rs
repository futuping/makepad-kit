//! Adaptive route navigation stack (`K-050 KitNavigationStack`) with stable route keys,
//! route parameters, identity-based scroll/selection/focus restoration (`R812 -> Detail ->
//! Edit -> Back × 2 -> R812`), deleted-item neighbor fallback (`R812` deleted -> `R813`),
//! missing-parent deep-link recovery, anti-double-pop protection, and root non-swallowing
//! Back / `Escape` pass-through.

use crate::{
    components::host::{pass_id_for_area, KitHost},
    makepad_widgets::{overlay_place::claim_escape, *},
    navigation,
};
pub use makepad_kit_model::{
    DeepLinkRecoveryReport, NavBackOutcome, NavPageSnapshot, NavRouteEntry, NavigationStackState,
    RestoredRouteView,
};

#[derive(Clone, Debug, Default, PartialEq)]
pub enum KitNavigationStackAction {
    #[default]
    None,
    Pushed(Box<NavRouteEntry>),
    Popped {
        popped: Box<NavRouteEntry>,
        restored: Box<RestoredRouteView>,
    },
    DeepLinkOpened(DeepLinkRecoveryReport),
    ListRecordSelected(String),
    ListRecordActivated(String),
}

script_mod! {
    use mod.prelude.widgets_internal.*
    use mod.widgets.*
    let p = mod.kit.palette

    mod.kit.DrawKitNavStackCardBase = #(DrawKitNavStackCard::script_component(vm))
    set_type_default() do #(DrawKitNavStackCard::script_shader(vm)){
        ..mod.draw.DrawQuad
        halo_color: uniform(p.halo)
        focus_stroke: uniform(p.ring)

        pixel: fn() {
            let q = self.pos * self.rect_size
            let dpi = max(self.draw_pass.dpi_factor, 1.0)
            let half = self.rect_size * 0.5
            let r = min(self.radius, min(half.x, half.y))
            let d = abs(q - half) - half + vec2(r)
            let dist = length(max(d, vec2(0.0))) + min(max(d.x, d.y), 0.0) - r
            let out_cov = clamp(0.5 - dist * dpi, 0.0, 1.0)
            if self.border_width <= 0.01 {
                return Pal.premul(self.fill_color) * out_cov
            }
            let bw = max(self.border_width, 1.0 / dpi)
            let in_cov = clamp(0.5 - (dist + bw) * dpi, 0.0, 1.0)
            let sc = mix(self.stroke_color, self.focus_stroke, self.focus_ring)
            return Pal.premul(self.fill_color) * in_cov + Pal.premul(sc) * (out_cov - in_cov)
        }
    }

    mod.kit.KitNavigationStackBase = #(KitNavigationStack::register_widget(vm))
    mod.kit.KitNavigationStack = set_type_default() do mod.kit.KitNavigationStackBase{
        width: Fill
        height: 312.0
        flow: Down
        padding: 12.0
        spacing: 10.0
        clip_x: false
        clip_y: false
        enabled: true
        listen_escape_back: true
        row_height: 34.0
        a11y_name: "Navigation stack"

        page_0_key: "list"
        page_0_title: "Records"
        page_1_key: "detail"
        page_1_title: "Detail"
        page_2_key: "edit"
        page_2_title: "Edit"
        page_3_key: ""
        page_3_title: ""

        draw_card +: {
            fill_color: (p.surface)
            stroke_color: (p.separator)
            halo_color: uniform(p.halo)
            focus_stroke: uniform(p.ring)
            radius: 12.0
            border_width: 1.0
        }

        draw_row +: {
            fill_color: (p.secondary)
            stroke_color: (p.separator)
            halo_color: uniform(p.halo)
            focus_stroke: uniform(p.ring)
            radius: 8.0
            border_width: 0.0
        }

        draw_title +: {
            text_style: mod.kit.semibold {
                font_size: 10.5
                line_spacing: 1.25
            }
            color: p.foreground
        }

        draw_meta +: {
            text_style: mod.kit.regular {
                font_size: 9.25
                line_spacing: 1.25
            }
            color: p.muted
        }

        draw_row_text +: {
            text_style: mod.kit.regular {
                font_size: 10.0
                line_spacing: 1.25
            }
            color: p.foreground
        }

        fg_ink: (p.foreground)
        muted_ink: (p.muted)
        row_selected_bg: (p.secondary)
        row_hover_bg: (p.secondary)
        thumb_fill: (p.separator)
        accent_stroke: (p.ring)

        back_btn: mod.kit.KitButtonOutline{
            height: 28.0
            draw_bg +: {
                border_radius: 8.0
            }
            text: "← Back"
        }

        page_0: View{ width: Fill height: Fit flow: Down visible: false clip_x: false clip_y: false }
        page_1: View{ width: Fill height: Fill flow: Down spacing: 8.0 visible: false clip_x: false clip_y: false }
        page_2: View{ width: Fill height: Fill flow: Down spacing: 8.0 visible: false clip_x: false clip_y: false }
        page_3: View{ width: Fill height: Fill flow: Down spacing: 8.0 visible: false clip_x: false clip_y: false }
    }
}

#[derive(Script, ScriptHook)]
#[repr(C)]
pub struct DrawKitNavStackCard {
    #[deref]
    draw_super: DrawQuad,
    #[live]
    fill_color: Vec4f,
    #[live]
    stroke_color: Vec4f,
    #[live]
    radius: f32,
    #[live(1.0)]
    border_width: f32,
    #[live(0.0)]
    focus_ring: f32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NavListItem {
    pub id: String,
    pub label: String,
    pub subtitle: String,
}

impl NavListItem {
    pub fn new(id: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            subtitle: String::new(),
        }
    }

    pub fn with_subtitle(mut self, subtitle: impl Into<String>) -> Self {
        self.subtitle = subtitle.into();
        self
    }
}

#[derive(Script, WidgetRef, WidgetSet, WidgetRegister)]
pub struct KitNavigationStack {
    #[uid]
    uid: WidgetUid,
    #[source]
    source: ScriptObjectRef,
    #[walk]
    walk: Walk,
    #[layout]
    layout: Layout,

    #[live]
    draw_card: DrawKitNavStackCard,
    #[live]
    draw_row: DrawKitNavStackCard,
    #[live]
    draw_title: DrawText,
    #[live]
    draw_meta: DrawText,
    #[live]
    draw_row_text: DrawText,

    #[live]
    fg_ink: Vec4f,
    #[live]
    muted_ink: Vec4f,
    #[live]
    row_selected_bg: Vec4f,
    #[live]
    row_hover_bg: Vec4f,
    #[live]
    thumb_fill: Vec4f,
    #[live]
    accent_stroke: Vec4f,

    #[live(true)]
    pub visible: bool,
    #[live(true)]
    pub enabled: bool,
    #[live(true)]
    pub listen_escape_back: bool,
    #[live(34.0)]
    pub row_height: f64,
    #[live]
    pub a11y_name: ArcStringMut,

    #[live]
    pub page_0_key: String,
    #[live]
    pub page_0_title: String,
    #[live]
    pub page_1_key: String,
    #[live]
    pub page_1_title: String,
    #[live]
    pub page_2_key: String,
    #[live]
    pub page_2_title: String,
    #[live]
    pub page_3_key: String,
    #[live]
    pub page_3_title: String,

    #[live]
    pub back_btn: WidgetRef,
    #[live]
    pub page_0: WidgetRef,
    #[live]
    pub page_1: WidgetRef,
    #[live]
    pub page_2: WidgetRef,
    #[live]
    pub page_3: WidgetRef,

    #[rust]
    state: NavigationStackState,
    #[rust]
    list_items: Vec<NavListItem>,
    #[rust]
    selected_list_id: Option<String>,
    #[rust]
    list_scroll_y: f64,
    #[rust]
    last_list_viewport_h: f64,
    #[rust]
    list_area: Area,
    #[rust]
    drawn_rows: Vec<(String, Rect)>,
    #[rust]
    last_used_deleted_fallback: bool,

    #[rust]
    seeded: bool,
    #[rust]
    runtime_visible: bool,
    #[rust]
    runtime_enabled: bool,
    #[rust]
    runtime_listen_escape: bool,
}

impl KitNavigationStack {
    fn named_slots(&self) -> [(LiveId, &WidgetRef); 5] {
        [
            (live_id!(back_btn), &self.back_btn),
            (live_id!(page_0), &self.page_0),
            (live_id!(page_1), &self.page_1),
            (live_id!(page_2), &self.page_2),
            (live_id!(page_3), &self.page_3),
        ]
    }

    fn slot_for_key(&self, key: &str) -> Option<&WidgetRef> {
        if !self.page_0_key.is_empty() && self.page_0_key == key {
            Some(&self.page_0)
        } else if !self.page_1_key.is_empty() && self.page_1_key == key {
            Some(&self.page_1)
        } else if !self.page_2_key.is_empty() && self.page_2_key == key {
            Some(&self.page_2)
        } else if !self.page_3_key.is_empty() && self.page_3_key == key {
            Some(&self.page_3)
        } else {
            None
        }
    }

    fn sync_registered_routes_from_props(&mut self) {
        let mut routes = Vec::new();
        for (k, t) in [
            (&self.page_0_key, &self.page_0_title),
            (&self.page_1_key, &self.page_1_title),
            (&self.page_2_key, &self.page_2_title),
            (&self.page_3_key, &self.page_3_title),
        ] {
            if !k.trim().is_empty() {
                let title = if t.trim().is_empty() {
                    k.clone()
                } else {
                    t.clone()
                };
                routes.push((k.clone(), title));
            }
        }
        let root_k = if self.page_0_key.trim().is_empty() {
            "list".to_owned()
        } else {
            self.page_0_key.clone()
        };
        if routes.is_empty() {
            routes.push((root_k.clone(), "Records".to_owned()));
        }
        self.state.set_registered_routes(routes, root_k);
    }

    fn sync_slot_visibility(&self, cx: &mut Cx) {
        let active_key = self.state.current().route_key.as_str();
        for (k, slot) in [
            (self.page_0_key.as_str(), &self.page_0),
            (self.page_1_key.as_str(), &self.page_1),
            (self.page_2_key.as_str(), &self.page_2),
            (self.page_3_key.as_str(), &self.page_3),
        ] {
            let show = !k.is_empty() && k == active_key;
            slot.set_visible(cx, show);
        }
        self.back_btn
            .set_disabled(cx, !self.enabled || !self.state.can_pop());
    }

    pub fn state(&self) -> &NavigationStackState {
        &self.state
    }

    pub fn depth(&self) -> usize {
        self.state.depth()
    }

    pub fn can_pop(&self) -> bool {
        self.state.can_pop()
    }

    pub fn active_route_key(&self) -> &str {
        &self.state.current().route_key
    }

    pub fn selected_list_id(&self) -> Option<&str> {
        self.selected_list_id.as_deref()
    }

    pub fn list_scroll_y(&self) -> f64 {
        self.list_scroll_y
    }

    pub fn last_used_deleted_fallback(&self) -> bool {
        self.last_used_deleted_fallback
    }

    fn ordered_list_ids(&self) -> Vec<String> {
        self.list_items.iter().map(|i| i.id.clone()).collect()
    }

    fn max_list_scroll(&self) -> f64 {
        let vh = if self.last_list_viewport_h > 1.0 {
            self.last_list_viewport_h
        } else {
            216.0
        };
        ((self.list_items.len() as f64) * self.row_height.max(20.0) - vh).max(0.0)
    }

    /// Populates the root route's virtualized scrollable record list (`Echoes: 0`).
    pub fn set_list_items(&mut self, cx: &mut Cx, items: Vec<NavListItem>) {
        self.list_items = items;
        if let Some(sel) = &self.selected_list_id {
            if !self.list_items.iter().any(|i| &i.id == sel)
                && self.active_route_key() == self.page_0_key
            {
                let ids = self.ordered_list_ids();
                let restored = self.state.resolve_active_view(
                    &ids,
                    self.row_height,
                    self.last_list_viewport_h.max(216.0),
                );
                self.selected_list_id = restored.selected_id;
                self.list_scroll_y = restored.scroll_y_px;
                self.last_used_deleted_fallback = restored.used_deleted_neighbor_fallback;
            }
        } else if let Some(first) = self.list_items.first() {
            self.selected_list_id = Some(first.id.clone());
        }
        self.list_scroll_y = self.list_scroll_y.clamp(0.0, self.max_list_scroll());
        self.save_list_snapshot_if_on_root();
        self.redraw(cx);
    }

    /// Deletes a record by ID from the root list (`Echoes: 0`). If currently on a child route
    /// (`detail` / `edit`), the saved neighbor context on `"list"` ensures popping back selects
    /// the surviving neighbor (`R813` / `R811`)!
    pub fn delete_list_item(&mut self, cx: &mut Cx, item_id: &str) -> bool {
        let before = self.list_items.len();
        self.list_items.retain(|i| i.id != item_id);
        let removed = self.list_items.len() != before;
        if removed && self.active_route_key() == self.page_0_key {
            let ids = self.ordered_list_ids();
            let restored = self.state.resolve_active_view(
                &ids,
                self.row_height,
                self.last_list_viewport_h.max(216.0),
            );
            self.selected_list_id = restored.selected_id;
            self.list_scroll_y = restored.scroll_y_px;
            self.last_used_deleted_fallback = restored.used_deleted_neighbor_fallback;
            self.save_list_snapshot_if_on_root();
        }
        if removed {
            self.redraw(cx);
        }
        removed
    }

    /// Scrolls the root record list to `item_id` and selects it (`Echoes: 0`).
    pub fn scroll_to_and_select(&mut self, cx: &mut Cx, item_id: &str) -> bool {
        let Some(pos) = self.list_items.iter().position(|i| i.id == item_id) else {
            return false;
        };
        let rh = self.row_height.max(20.0);
        self.selected_list_id = Some(item_id.to_owned());
        self.list_scroll_y = ((pos as f64) * rh).clamp(0.0, self.max_list_scroll());
        self.last_used_deleted_fallback = false;
        self.save_list_snapshot_if_on_root();
        self.redraw(cx);
        true
    }

    fn save_list_snapshot_if_on_root(&mut self) {
        if self.active_route_key() == self.page_0_key && !self.list_items.is_empty() {
            let ids = self.ordered_list_ids();
            let sel = self.selected_list_id.clone();
            let foc = sel.as_ref().map(|id| format!("row:{id}"));
            self.state.save_current_list_context(
                &ids,
                sel.as_deref(),
                self.list_scroll_y,
                self.row_height.max(20.0),
                foc,
            );
        }
    }

    /// Pushes `entry`, automatically snapshotting the current root list selection/scroll/neighbors first.
    pub fn push(&mut self, cx: &mut Cx, entry: NavRouteEntry) -> Option<u64> {
        self.save_list_snapshot_if_on_root();
        let seq = self.state.push(entry)?;
        self.sync_slot_visibility(cx);
        let cur = Box::new(self.state.current().clone());
        self.redraw(cx);
        cx.widget_action(self.uid, KitNavigationStackAction::Pushed(cur));
        Some(seq)
    }

    /// Pops one route level with anti-double-pop protection (`gesture_epoch`) and restores
    /// identity-resolved scroll, selection, and neighbor fallback when returning to the list!
    pub fn pop_with_epoch(
        &mut self,
        cx: &mut Cx,
        gesture_epoch: u64,
        expected_top_seq: Option<u64>,
    ) -> NavBackOutcome {
        let out = self.state.pop_guarded(gesture_epoch, expected_top_seq);
        if let NavBackOutcome::Popped { ref popped, .. } = out {
            let ids = self.ordered_list_ids();
            let restored = self.state.resolve_active_view(
                &ids,
                self.row_height.max(20.0),
                self.last_list_viewport_h.max(216.0),
            );
            if restored.route_key == self.page_0_key && !self.list_items.is_empty() {
                self.selected_list_id = restored.selected_id.clone();
                self.list_scroll_y = restored.scroll_y_px;
                self.last_used_deleted_fallback = restored.used_deleted_neighbor_fallback;
                self.save_list_snapshot_if_on_root();
                if !self.list_area.is_empty() {
                    cx.set_key_focus(self.list_area);
                }
            }
            self.sync_slot_visibility(cx);
            self.redraw(cx);
            cx.widget_action(
                self.uid,
                KitNavigationStackAction::Popped {
                    popped: popped.clone(),
                    restored: Box::new(restored),
                },
            );
        }
        out
    }

    pub fn open_deep_link(
        &mut self,
        cx: &mut Cx,
        requested_chain: Vec<NavRouteEntry>,
        required_ancestors: Vec<NavRouteEntry>,
    ) -> DeepLinkRecoveryReport {
        let rep = self
            .state
            .open_deep_link(requested_chain, required_ancestors);
        self.sync_slot_visibility(cx);
        self.redraw(cx);
        cx.widget_action(
            self.uid,
            KitNavigationStackAction::DeepLinkOpened(rep.clone()),
        );
        rep
    }

    fn step_list_selection(&mut self, cx: &mut Cx, delta: isize) {
        if self.list_items.is_empty() {
            return;
        }
        let cur_idx = self
            .selected_list_id
            .as_deref()
            .and_then(|id| self.list_items.iter().position(|i| i.id == id))
            .unwrap_or(0);
        let next_idx =
            (cur_idx as isize + delta).clamp(0, self.list_items.len() as isize - 1) as usize;
        let next_id = self.list_items[next_idx].id.clone();
        let rh = self.row_height.max(20.0);
        let vh = self.last_list_viewport_h.max(216.0);
        let row_top = (next_idx as f64) * rh;
        let row_bot = row_top + rh;
        if row_top < self.list_scroll_y {
            self.list_scroll_y = row_top;
        } else if row_bot > self.list_scroll_y + vh {
            self.list_scroll_y = (row_bot - vh).clamp(0.0, self.max_list_scroll());
        }
        self.selected_list_id = Some(next_id.clone());
        self.last_used_deleted_fallback = false;
        self.save_list_snapshot_if_on_root();
        self.redraw(cx);
        cx.widget_action(
            self.uid,
            KitNavigationStackAction::ListRecordSelected(next_id),
        );
    }
}

impl WidgetNode for KitNavigationStack {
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
            return false;
        }
        for (id, child) in self.named_slots() {
            visit(id, child.clone());
        }
        true
    }

    fn find_widgets_from_point(&self, cx: &Cx, point: DVec2, found: &mut dyn FnMut(&WidgetRef)) {
        self.back_btn.find_widgets_from_point(cx, point, found);
        if let Some(active_slot) = self.slot_for_key(self.active_route_key()) {
            active_slot.find_widgets_from_point(cx, point, found);
        }
    }
}

impl ScriptHook for KitNavigationStack {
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
        if !self.seeded && !apply.is_reload() {
            self.seeded = true;
            self.runtime_visible = self.visible;
            self.runtime_enabled = self.enabled;
            self.runtime_listen_escape = self.listen_escape_back;
            self.sync_registered_routes_from_props();
            self.sync_slot_visibility(vm.cx_mut());
        } else if apply.is_reload() {
            self.visible = self.runtime_visible;
            self.enabled = self.runtime_enabled;
            self.listen_escape_back = self.runtime_listen_escape;
            self.sync_slot_visibility(vm.cx_mut());
        } else {
            self.runtime_visible = self.visible;
            self.runtime_enabled = self.enabled;
            self.runtime_listen_escape = self.listen_escape_back;
            self.sync_registered_routes_from_props();
            self.sync_slot_visibility(vm.cx_mut());
        }
    }
}

impl Widget for KitNavigationStack {
    fn is_interactive(&self) -> bool {
        false
    }

    fn semantics(&self, _cx: &Cx, node: &mut a11y_tree::Node) {
        node.role = a11y_tree::Role::Navigation;
        node.name.clear();
        if self.a11y_name.as_ref().is_empty() {
            node.name.push_str("Navigation stack");
        } else {
            node.name.push_str(self.a11y_name.as_ref());
        }
        let crumbs: Vec<&str> = self
            .state
            .entries()
            .iter()
            .map(|e| e.title.as_str())
            .collect();
        node.value = format!(
            "Depth {} · {}{}",
            self.state.depth(),
            crumbs.join(" / "),
            self.selected_list_id
                .as_ref()
                .map_or(String::new(), |s| format!(" · Selected {s}"))
        );
        if !self.enabled {
            node.states.insert(a11y_tree::States::DISABLED);
        }
    }

    fn handle_event(&mut self, cx: &mut Cx, event: &Event, scope: &mut Scope) {
        if !self.visible {
            return;
        }

        if let Event::KeyFocus(kf) = event {
            if kf.prev == self.list_area || kf.focus == self.list_area {
                self.redraw(cx);
            }
        }

        // 1. Layered Back / Escape & `Alt+ArrowLeft` (yields to IME/text editor, open `KitHost`
        //    menus/popovers, and open `KitDialog` / modal `KitDrawer`, and passes through at root!):
        if self.enabled {
            if let Event::KeyDown(ke) = event {
                let is_back_chord = (self.listen_escape_back && ke.key_code == KeyCode::Escape)
                    || (ke.modifiers.alt && ke.key_code == KeyCode::ArrowLeft);
                if is_back_chord
                    && !ke.is_repeat
                    && self.state.can_pop()
                    && !navigation::is_text_editor_focused(cx)
                {
                    let pass_id = pass_id_for_area(cx, self.area());
                    if navigation::window_receives_keys(cx, pass_id)
                        && !KitHost::menu_blocks_dialog_escape(cx, pass_id)
                        && KitHost::topmost_dialog_uid(cx, pass_id).is_none()
                    {
                        let epoch = cx.redraw_id.max(1);
                        if matches!(
                            self.pop_with_epoch(cx, epoch, None),
                            NavBackOutcome::Popped { .. }
                        ) {
                            let _ = KitHost::claim_dialog_escape(cx, pass_id);
                            let _ = claim_escape(cx);
                            return;
                        }
                    }
                }

                // Keyboard navigation inside the built-in virtualized root record list:
                if self.active_route_key() == self.page_0_key
                    && !self.list_items.is_empty()
                    && !self.list_area.is_empty()
                    && cx.has_key_focus(self.list_area)
                {
                    match ke.key_code {
                        KeyCode::ArrowDown => {
                            self.step_list_selection(cx, 1);
                            return;
                        }
                        KeyCode::ArrowUp => {
                            self.step_list_selection(cx, -1);
                            return;
                        }
                        KeyCode::ReturnKey | KeyCode::NumpadEnter | KeyCode::Space
                            if !ke.is_repeat =>
                        {
                            if let Some(sel) = self.selected_list_id.clone() {
                                cx.widget_action(
                                    self.uid,
                                    KitNavigationStackAction::ListRecordActivated(sel),
                                );
                                return;
                            }
                        }
                        _ => {}
                    }
                }
            }
        }

        // 2. Forward events to `back_btn` and active page slot:
        let child_acts = cx.capture_actions(|cx| {
            self.back_btn.handle_event(cx, event, scope);
            if let Some(slot) = self.slot_for_key(self.active_route_key()).cloned() {
                slot.handle_event(cx, event, scope);
            }
        });

        let back_clicked = self.enabled && self.back_btn.as_button().clicked(&child_acts);
        cx.extend_actions(child_acts);

        if back_clicked {
            let epoch = cx.redraw_id.max(1);
            let _ = self.pop_with_epoch(cx, epoch, None);
            return;
        }

        // 3. Built-in root virtualized list wheel scroll & row pointer selection:
        if self.enabled
            && self.active_route_key() == self.page_0_key
            && !self.list_items.is_empty()
            && !self.list_area.is_empty()
        {
            match event.hits(cx, self.list_area) {
                Hit::FingerScroll(se) => {
                    let next =
                        (self.list_scroll_y - se.scroll.y).clamp(0.0, self.max_list_scroll());
                    if (next - self.list_scroll_y).abs() > 0.01 {
                        self.list_scroll_y = next;
                        self.save_list_snapshot_if_on_root();
                        self.redraw(cx);
                    }
                }
                Hit::FingerDown(fe) if fe.is_primary_hit() => {
                    cx.set_key_focus(self.list_area);
                    if let Some((hit_id, _)) = self
                        .drawn_rows
                        .iter()
                        .find(|(_, r)| r.contains(fe.abs))
                        .cloned()
                    {
                        self.selected_list_id = Some(hit_id.clone());
                        self.last_used_deleted_fallback = false;
                        self.save_list_snapshot_if_on_root();
                        self.redraw(cx);
                        cx.widget_action(
                            self.uid,
                            KitNavigationStackAction::ListRecordSelected(hit_id.clone()),
                        );
                        if fe.tap_count >= 2 {
                            cx.widget_action(
                                self.uid,
                                KitNavigationStackAction::ListRecordActivated(hit_id),
                            );
                        }
                    }
                }
                _ => {}
            }
        }
    }

    fn draw_walk(&mut self, cx: &mut Cx2d, scope: &mut Scope, walk: Walk) -> DrawStep {
        if !self.visible {
            return DrawStep::done();
        }

        self.draw_card.focus_ring = 0.0;
        self.draw_card.begin(cx, walk, self.layout);

        // 1. Top Navigation Header Bar (`← Back` + Breadcrumb Title + Depth Indicator):
        cx.begin_turtle(
            Walk::fill_fit(),
            Layout {
                flow: Flow::right(),
                align: Align { x: 0.0, y: 0.5 },
                spacing: 10.0,
                clip_x: false,
                clip_y: false,
                ..Layout::default()
            },
        );
        let bw = self.back_btn.walk(cx);
        let _ = self.back_btn.draw_walk(cx, scope, bw);

        let crumbs: Vec<&str> = self
            .state
            .entries()
            .iter()
            .map(|e| e.title.as_str())
            .collect();
        let title_str = crumbs.join("  /  ");
        let depth_str = format!("Depth {}", self.state.depth());

        let title_slot = cx.defer_walk_turtle(Walk::fill_fit());
        self.draw_meta.color = self.muted_ink;
        let mlaid = self
            .draw_meta
            .layout(cx, 0.0, 0.0, None, false, Align::default(), &depth_str);
        self.draw_meta.draw_walk_laidout(cx, Walk::fit(), &mlaid);

        if let Some(mut d) = title_slot {
            let dw_walk = d.resolve(cx);
            cx.begin_turtle(
                dw_walk,
                Layout {
                    align: Align { x: 0.0, y: 0.5 },
                    clip_x: true,
                    clip_y: false,
                    ..Layout::default()
                },
            );
            let max_w = cx.turtle().inner_width().max(48.0);
            self.draw_title.color = self.fg_ink;
            let tlaid = self.draw_title.layout(
                cx,
                0.0,
                0.0,
                Some(max_w as f32),
                false,
                Align::default(),
                &title_str,
            );
            self.draw_title.draw_walk_laidout(cx, Walk::fit(), &tlaid);
            cx.end_turtle();
        }
        cx.end_turtle();

        // 2. Active Route Body:
        let active_key = self.state.current().route_key.clone();
        self.drawn_rows.clear();

        if active_key == self.page_0_key && !self.list_items.is_empty() {
            // Optional slot header inside `page_0` above the virtualized list:
            let p0w = self.page_0.walk(cx);
            let _ = self.page_0.draw_walk(cx, scope, p0w);

            let list_focus = self.enabled
                && cx.has_key_focus(self.list_area)
                && navigation::is_keyboard_modality(cx);

            cx.begin_turtle(
                Walk::fill(),
                Layout {
                    clip_x: true,
                    clip_y: true,
                    ..Layout::default()
                },
            );
            let vr = cx.turtle().rect();
            self.last_list_viewport_h = vr.size.y.max(40.0);
            self.list_scroll_y = self.list_scroll_y.clamp(0.0, self.max_list_scroll());

            let rh = self.row_height.max(20.0);
            let total = self.list_items.len();
            let first_idx =
                ((self.list_scroll_y / rh).floor() as usize).min(total.saturating_sub(1));
            let last_idx = (((self.list_scroll_y + vr.size.y) / rh).ceil() as usize + 1).min(total);

            for idx in first_idx..last_idx {
                let item = &self.list_items[idx];
                let y = vr.pos.y + (idx as f64) * rh - self.list_scroll_y;
                let row_rect = Rect {
                    pos: dvec2(vr.pos.x + 2.0, y + 1.0),
                    size: dvec2((vr.size.x - 12.0).max(20.0), (rh - 2.0).max(16.0)),
                };
                let is_sel = self.selected_list_id.as_deref() == Some(item.id.as_str());
                if is_sel {
                    self.draw_row.fill_color = self.row_selected_bg;
                    self.draw_row.stroke_color = self.accent_stroke;
                    self.draw_row.border_width = if list_focus { 1.5 } else { 1.0 };
                    self.draw_row.radius = 8.0;
                    self.draw_row.focus_ring = if list_focus { 1.0 } else { 0.0 };
                    self.draw_row.draw_abs(cx, row_rect);
                }

                let text_line = if item.subtitle.is_empty() {
                    format!("{}  ·  {}", item.id, item.label)
                } else {
                    format!("{}  ·  {}  —  {}", item.id, item.label, item.subtitle)
                };
                self.draw_row_text.color = self.fg_ink;
                let rlaid = self.draw_row_text.layout(
                    cx,
                    0.0,
                    0.0,
                    Some((row_rect.size.x - 20.0).max(24.0) as f32),
                    false,
                    Align::default(),
                    &text_line,
                );
                let th = rlaid.size_in_lpxs.height as f64;
                cx.begin_turtle(
                    Walk::fixed((row_rect.size.x - 20.0).max(24.0), row_rect.size.y).with_abs_pos(
                        dvec2(
                            row_rect.pos.x + 10.0,
                            row_rect.pos.y + ((row_rect.size.y - th) * 0.5).max(0.0),
                        ),
                    ),
                    Layout {
                        clip_x: true,
                        clip_y: true,
                        ..Layout::default()
                    },
                );
                self.draw_row_text
                    .draw_walk_laidout(cx, Walk::fit(), &rlaid);
                cx.end_turtle();

                self.drawn_rows.push((item.id.clone(), row_rect));
            }

            // Proportional scrollbar thumb:
            let content_h = (total as f64) * rh;
            if content_h > vr.size.y + 1.0 {
                let track_h = (vr.size.y - 4.0).max(16.0);
                let thumb_h = ((vr.size.y / content_h) * track_h).clamp(18.0, track_h);
                let max_s = self.max_list_scroll().max(1.0);
                let thumb_y = vr.pos.y + 2.0 + (self.list_scroll_y / max_s) * (track_h - thumb_h);
                self.draw_row.fill_color = self.thumb_fill;
                self.draw_row.border_width = 0.0;
                self.draw_row.radius = 2.5;
                self.draw_row.focus_ring = 0.0;
                self.draw_row.draw_abs(
                    cx,
                    Rect {
                        pos: dvec2(vr.pos.x + vr.size.x - 6.0, thumb_y),
                        size: dvec2(5.0, thumb_h),
                    },
                );
            }

            cx.end_turtle_with_area(&mut self.list_area);
            if self.enabled && !self.list_area.is_empty() {
                cx.add_nav_stop(
                    self.list_area,
                    makepad_widgets::makepad_draw::nav::NavRole::DropDown,
                    Inset::default(),
                );
            }
        } else {
            self.list_area = Area::Empty;
            if let Some(slot) = self.slot_for_key(&active_key).cloned() {
                let sw = slot.walk(cx);
                let _ = slot.draw_walk(cx, scope, sw);
            }
        }

        self.draw_card.end(cx);
        DrawStep::done()
    }
}

impl KitNavigationStackRef {
    pub fn depth(&self) -> usize {
        self.borrow().map_or(1, |s| s.depth())
    }

    pub fn can_pop(&self) -> bool {
        self.borrow().is_some_and(|s| s.can_pop())
    }

    pub fn active_route_key(&self) -> String {
        self.borrow()
            .map_or_else(|| "list".to_owned(), |s| s.active_route_key().to_owned())
    }

    pub fn selected_list_id(&self) -> Option<String> {
        self.borrow()
            .and_then(|s| s.selected_list_id().map(str::to_owned))
    }

    pub fn list_scroll_y(&self) -> f64 {
        self.borrow().map_or(0.0, |s| s.list_scroll_y())
    }

    pub fn last_used_deleted_fallback(&self) -> bool {
        self.borrow()
            .is_some_and(|s| s.last_used_deleted_fallback())
    }

    pub fn set_list_items(&self, cx: &mut Cx, items: Vec<NavListItem>) {
        if let Some(mut s) = self.borrow_mut() {
            s.set_list_items(cx, items);
        }
    }

    pub fn delete_list_item(&self, cx: &mut Cx, item_id: &str) -> bool {
        self.borrow_mut()
            .is_some_and(|mut s| s.delete_list_item(cx, item_id))
    }

    pub fn scroll_to_and_select(&self, cx: &mut Cx, item_id: &str) -> bool {
        self.borrow_mut()
            .is_some_and(|mut s| s.scroll_to_and_select(cx, item_id))
    }

    pub fn push(&self, cx: &mut Cx, entry: NavRouteEntry) -> Option<u64> {
        self.borrow_mut().and_then(|mut s| s.push(cx, entry))
    }

    pub fn pop(&self, cx: &mut Cx) -> Option<NavBackOutcome> {
        let epoch = cx.redraw_id.max(1);
        self.borrow_mut()
            .map(|mut s| s.pop_with_epoch(cx, epoch, None))
    }

    pub fn pop_with_epoch(
        &self,
        cx: &mut Cx,
        gesture_epoch: u64,
        expected_top_seq: Option<u64>,
    ) -> Option<NavBackOutcome> {
        self.borrow_mut()
            .map(|mut s| s.pop_with_epoch(cx, gesture_epoch, expected_top_seq))
    }

    pub fn open_deep_link(
        &self,
        cx: &mut Cx,
        requested_chain: Vec<NavRouteEntry>,
        required_ancestors: Vec<NavRouteEntry>,
    ) -> Option<DeepLinkRecoveryReport> {
        self.borrow_mut()
            .map(|mut s| s.open_deep_link(cx, requested_chain, required_ancestors))
    }

    pub fn pushed(&self, actions: &Actions) -> Option<NavRouteEntry> {
        for act in actions.filter_widget_actions(self.widget_uid()) {
            if let KitNavigationStackAction::Pushed(e) = act.cast() {
                return Some(*e);
            }
        }
        None
    }

    pub fn popped(&self, actions: &Actions) -> Option<(NavRouteEntry, RestoredRouteView)> {
        for act in actions.filter_widget_actions(self.widget_uid()) {
            if let KitNavigationStackAction::Popped { popped, restored } = act.cast() {
                return Some((*popped, *restored));
            }
        }
        None
    }

    pub fn list_record_selected(&self, actions: &Actions) -> Option<String> {
        for act in actions.filter_widget_actions(self.widget_uid()) {
            if let KitNavigationStackAction::ListRecordSelected(id) = act.cast() {
                return Some(id);
            }
        }
        None
    }

    pub fn list_record_activated(&self, actions: &Actions) -> Option<String> {
        for act in actions.filter_widget_actions(self.widget_uid()) {
            if let KitNavigationStackAction::ListRecordActivated(id) = act.cast() {
                return Some(id);
            }
        }
        None
    }
}
