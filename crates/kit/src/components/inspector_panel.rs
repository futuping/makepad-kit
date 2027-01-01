//! Grouped property inspector container (`K-047 KitInspectorPanel`, `features = ["inspector"]`).
//!
//! Coordinates collapsible property groups, empty-selection state, dirty-draft target switch
//! confirmation (`Save & switch` / `Discard` / `Keep editing`), and `(entity_id, revision)`-bound
//! async validation tickets so late responses from target `A` never pollute target `B`.
//! Hiding and re-showing the panel preserves any pending target-switch confirmation state.
use crate::{
    components::property_grid::{
        DrawKitPropertyGridCard, KitPropertyGrid, KitPropertyGridRef, KitPropertyGridWidgetRefExt,
    },
    makepad_widgets::*,
};
pub use makepad_kit_model::{
    apply_property_patch_to_targets, InspectorAsyncOutcome, InspectorPanelState,
    InspectorSwitchChoice, InspectorValidationTicket, PartialReadOnlyPolicy, PropertyBatchPatch,
    PropertyCommitReject, PropertyDescriptor, PropertyTargetSnapshot, PropertyValue,
    ResolvedPropertyValue,
};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug, PartialEq, Default)]
pub enum KitInspectorPanelAction {
    #[default]
    None,
    ValidationRequested(InspectorValidationTicket),
    SwitchBlockedByDirtyDraft {
        pending_titles: Vec<String>,
    },
    DraftDiscarded,
    GroupToggled {
        group: String,
        collapsed: bool,
    },
}

script_mod! {
    use mod.prelude.widgets_internal.*
    use mod.widgets.*
    let p = mod.kit.palette

    mod.kit.KitInspectorPanelBase = #(KitInspectorPanel::register_widget(vm))
    mod.kit.KitInspectorPanel = set_type_default() do mod.kit.KitInspectorPanelBase{
        width: Fill
        height: Fit
        flow: Down
        padding: 12.0
        spacing: 10.0
        clip_x: false
        clip_y: false
        visible: true
        enabled: true
        a11y_name: "Property inspector"

        group_btn_template: mod.kit.KitButtonGhost{
            height: 24.0
            padding: Inset{ left: 8.0 right: 8.0 top: 0.0 bottom: 0.0 }
            spacing: 4.0
            draw_bg.border_radius: 7.0
            icon_walk: Walk{ width: 12.0 height: 12.0 }
            draw_icon +: { svg: mod.kit.icons.chevron_down color: p.muted }
            text: "Group"
        }
        group_btn_collapsed_template: mod.kit.KitButtonGhost{
            height: 24.0
            padding: Inset{ left: 8.0 right: 8.0 top: 0.0 bottom: 0.0 }
            spacing: 4.0
            draw_bg.border_radius: 7.0
            icon_walk: Walk{ width: 12.0 height: 12.0 }
            draw_icon +: { svg: mod.kit.icons.chevron_right color: p.muted }
            text: "Group"
        }

        save_btn: mod.kit.KitButtonSm{
            height: 26.0
            draw_bg.border_radius: 7.0
            text: "Apply"
        }
        reset_btn: mod.kit.KitButtonOutline{
            height: 26.0
            draw_bg.border_radius: 7.0
            text: "Discard"
        }

        switch_save_btn: mod.kit.KitButtonSm{
            height: 26.0
            draw_bg.border_radius: 7.0
            text: "Save & switch"
        }
        switch_discard_btn: mod.kit.KitButtonOutline{
            height: 26.0
            draw_bg.border_radius: 7.0
            text: "Discard"
        }
        switch_keep_btn: mod.kit.KitButtonGhost{
            height: 26.0
            draw_bg.border_radius: 7.0
            text: "Keep editing"
        }

        property_grid: mod.kit.KitPropertyGrid{
            width: Fill
        }

        draw_card +: {
            fill_color: p.surface
            stroke_color: p.border
            radius: 12.0
            border_width: 1.0

            pixel: fn() {
                let q = self.pos * self.rect_size
                let dpi = max(self.draw_pass.dpi_factor, 1.0)
                let half = self.rect_size * 0.5
                let r = min(self.radius, min(half.x, half.y))
                let d = abs(q - half) - half + vec2(r)
                let dist = length(max(d, vec2(0.0))) + min(max(d.x, d.y), 0.0) - r
                let bw = max(self.border_width, 1.0 / dpi)
                let out_cov = clamp(0.5 - dist * dpi, 0.0, 1.0)
                let in_cov = clamp(0.5 - (dist + bw) * dpi, 0.0, 1.0)
                return Pal.premul(self.fill_color) * in_cov
                    + Pal.premul(self.stroke_color) * (out_cov - in_cov)
            }
        }

        draw_banner +: {
            fill_color: p.secondary
            stroke_color: p.border
            radius: 8.0
            border_width: 1.0

            pixel: fn() {
                let q = self.pos * self.rect_size
                let dpi = max(self.draw_pass.dpi_factor, 1.0)
                let half = self.rect_size * 0.5
                let r = min(self.radius, min(half.x, half.y))
                let d = abs(q - half) - half + vec2(r)
                let dist = length(max(d, vec2(0.0))) + min(max(d.x, d.y), 0.0) - r
                let bw = max(self.border_width, 1.0 / dpi)
                let out_cov = clamp(0.5 - dist * dpi, 0.0, 1.0)
                let in_cov = clamp(0.5 - (dist + bw) * dpi, 0.0, 1.0)
                return Pal.premul(self.fill_color) * in_cov
                    + Pal.premul(self.stroke_color) * (out_cov - in_cov)
            }
        }

        draw_selection +: {
            draw_call_group: @selection
            color: p.selection
        }
        draw_title +: {
            ink_centered: false
            color_dither: 0.0
            color: p.foreground
            text_style: mod.kit.semibold{ font_size: 10.5 line_spacing: 1.2 }
        }
        draw_caption +: {
            ink_centered: false
            color_dither: 0.0
            color: p.muted
            text_style: mod.kit.regular{ font_size: 9.0 line_spacing: 1.3 }
        }

        surface_bg: p.surface
        banner_bg: p.secondary
        error_bg: p.destructive
        border_col: p.border
        error_stroke: p.invalid_stroke
        fg_ink: p.foreground
        muted_ink: p.muted
        error_ink: p.destructive_ink
    }
}

#[derive(Script, WidgetRef, WidgetSet, WidgetRegister)]
pub struct KitInspectorPanel {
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

    #[live]
    draw_card: DrawKitPropertyGridCard,
    #[live]
    draw_banner: DrawKitPropertyGridCard,
    #[live]
    draw_selection: DrawColor,
    #[live]
    draw_title: DrawText,
    #[live]
    draw_caption: DrawText,

    #[live]
    surface_bg: Vec4f,
    #[live]
    banner_bg: Vec4f,
    #[live]
    error_bg: Vec4f,
    #[live]
    border_col: Vec4f,
    #[live]
    error_stroke: Vec4f,
    #[live]
    fg_ink: Vec4f,
    #[live]
    muted_ink: Vec4f,
    #[live]
    error_ink: Vec4f,

    #[live]
    group_btn_template: ScriptObjectRef,
    #[live]
    group_btn_collapsed_template: ScriptObjectRef,
    #[live]
    save_btn: WidgetRef,
    #[live]
    reset_btn: WidgetRef,
    #[live]
    switch_save_btn: WidgetRef,
    #[live]
    switch_discard_btn: WidgetRef,
    #[live]
    switch_keep_btn: WidgetRef,
    #[live]
    property_grid: WidgetRef,

    #[live(true)]
    pub visible: bool,
    #[live(true)]
    pub enabled: bool,
    #[live]
    pub a11y_name: ArcStringMut,

    #[rust]
    state: InspectorPanelState,
    #[rust]
    group_buttons: Vec<(String, WidgetRef)>,
    #[rust]
    seeded: bool,
    #[rust]
    runtime_visible: bool,
    #[rust]
    runtime_enabled: bool,
    #[rust]
    text_spans: crate::selection::LaidoutSpanGroup,
}

impl WidgetNode for KitInspectorPanel {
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
        // Hiding the panel deliberately preserves `self.state` (including `pending_switch` & drafts)!
        self.runtime_visible = visible;
        if self.visible != visible {
            self.visible = visible;
            self.redraw(cx);
        }
    }

    fn redraw(&mut self, cx: &mut Cx) {
        self.area.redraw(cx);
        for (_, btn) in &self.group_buttons {
            btn.redraw(cx);
        }
        self.save_btn.redraw(cx);
        self.reset_btn.redraw(cx);
        self.switch_save_btn.redraw(cx);
        self.switch_discard_btn.redraw(cx);
        self.switch_keep_btn.redraw(cx);
        self.property_grid.redraw(cx);
    }

    fn children(&self, visit: &mut dyn FnMut(LiveId, WidgetRef)) {
        for (i, (_, btn)) in self.group_buttons.iter().enumerate() {
            visit(live_id_num!(insp_grp, i as u64), btn.clone());
        }
        visit(live_id!(save_btn), self.save_btn.clone());
        visit(live_id!(reset_btn), self.reset_btn.clone());
        visit(live_id!(switch_save_btn), self.switch_save_btn.clone());
        visit(
            live_id!(switch_discard_btn),
            self.switch_discard_btn.clone(),
        );
        visit(live_id!(switch_keep_btn), self.switch_keep_btn.clone());
        visit(live_id!(property_grid), self.property_grid.clone());
    }

    fn cancel_children_impl(&self, visit: &mut dyn FnMut(LiveId, WidgetRef)) -> bool {
        if !self.visible {
            return false;
        }
        self.children(visit);
        true
    }

    fn find_widgets_from_point(&self, cx: &Cx, point: DVec2, found: &mut dyn FnMut(&WidgetRef)) {
        if self.state.has_pending_target_switch() {
            self.switch_save_btn
                .find_widgets_from_point(cx, point, found);
            self.switch_discard_btn
                .find_widgets_from_point(cx, point, found);
            self.switch_keep_btn
                .find_widgets_from_point(cx, point, found);
        }
        for (_, btn) in &self.group_buttons {
            btn.find_widgets_from_point(cx, point, found);
        }
        self.save_btn.find_widgets_from_point(cx, point, found);
        self.reset_btn.find_widgets_from_point(cx, point, found);
        self.property_grid.find_widgets_from_point(cx, point, found);
    }

    fn selection_text_len(&self) -> usize {
        if !self.visible {
            return 0;
        }
        let own = self.text_spans.text_len(true);
        let grid = self.property_grid.selection_text_len();
        match (own, grid) {
            (0, g) => g,
            (o, 0) => o,
            (o, g) => o + 1 + g,
        }
    }

    fn selection_point_to_char_index(&self, cx: &Cx, abs: DVec2) -> Option<usize> {
        if !self.visible {
            return None;
        }
        let own = self.text_spans.text_len(true);
        if let Some(v) = self.text_spans.point_to_char_index(cx, true, None, abs) {
            return Some(v);
        }
        let gbase = if own > 0 { own + 1 } else { 0 };
        if let Some(gv) = self.property_grid.selection_point_to_char_index(cx, abs) {
            return Some(gbase + gv);
        }
        self.text_spans
            .point_to_char_index(cx, true, Some(self.area), abs)
    }

    fn selection_set(&mut self, anchor: usize, cursor: usize) {
        let own = self.text_spans.text_len(true);
        let (a, b) = (anchor.min(cursor), anchor.max(cursor));
        if own > 0 && a < own {
            self.text_spans.set_selection(a, b.min(own));
        } else {
            self.text_spans.clear_selection();
        }
        let gbase = if own > 0 { own + 1 } else { 0 };
        if self.property_grid.selection_text_len() > 0 && b > gbase {
            self.property_grid
                .selection_set(a.saturating_sub(gbase), b - gbase);
        } else {
            self.property_grid.selection_clear();
        }
    }

    fn selection_clear(&mut self) {
        self.text_spans.clear_selection();
        self.property_grid.selection_clear();
    }

    fn selection_select_all(&mut self) {
        self.text_spans.select_all();
        self.property_grid.selection_select_all();
    }

    fn selection_get_text_for_range(&self, start: usize, end: usize) -> String {
        if !self.visible {
            return String::new();
        }
        let total = self.selection_text_len();
        let (a, b) = (start.min(end).min(total), start.max(end).min(total));
        if a >= b {
            return String::new();
        }
        let own = self.text_spans.text_len(true);
        let grid = self.property_grid.selection_text_len();
        let mut out = String::new();
        if own > 0 && a < own {
            out.push_str(&self.text_spans.get_text_for_range(a, b.min(own)));
        }
        let gbase = if own > 0 { own + 1 } else { 0 };
        if own > 0 && grid > 0 && a <= own && b > own {
            out.push('\n');
        }
        if grid > 0 && b > gbase {
            out.push_str(
                &self
                    .property_grid
                    .selection_get_text_for_range(a.saturating_sub(gbase), b - gbase),
            );
        }
        out
    }

    fn selection_get_full_text(&self) -> String {
        let len = self.selection_text_len();
        self.selection_get_text_for_range(0, len)
    }
}

impl ScriptHook for KitInspectorPanel {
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
        if !self.seeded {
            self.seeded = true;
            self.runtime_visible = self.visible;
            self.runtime_enabled = self.enabled;
        } else if apply.is_reload() {
            self.visible = self.runtime_visible;
            self.enabled = self.runtime_enabled;
            self.rebuild_group_buttons_with_vm(vm);
            self.sync_all(vm.cx_mut());
        } else {
            self.runtime_visible = self.visible;
            self.runtime_enabled = self.enabled;
        }
    }
}

fn truncate_inspector_header(dt: &mut DrawText, cx: &mut Cx, text: &str, max_w: f64) -> String {
    let full = dt.layout(cx, 0.0, 0.0, None, false, Align::default(), text);
    if (full.size_in_lpxs.width as f64) <= max_w {
        return text.to_owned();
    }
    let chars: Vec<char> = text.chars().collect();
    let mut lo = 0usize;
    let mut hi = chars.len();
    let mut best = "…".to_owned();
    while lo <= hi {
        let mid = (lo + hi) / 2;
        let cand: String = chars[..mid].iter().collect::<String>() + "…";
        let laid = dt.layout(cx, 0.0, 0.0, None, false, Align::default(), &cand);
        if (laid.size_in_lpxs.width as f64) <= max_w {
            best = cand;
            if mid == chars.len() {
                break;
            }
            lo = mid + 1;
        } else {
            if mid == 0 {
                break;
            }
            hi = mid - 1;
        }
    }
    best
}

impl KitInspectorPanel {
    pub fn state(&self) -> &InspectorPanelState {
        &self.state
    }

    pub fn grid(&self) -> KitPropertyGridRef {
        self.property_grid.as_kit_property_grid()
    }

    fn rebuild_group_buttons_with_vm(&mut self, vm: &mut ScriptVm) {
        self.group_buttons.clear();
        for grp in self.state.grid().groups() {
            let collapsed = self.state.is_group_collapsed(&grp);
            let tpl = if collapsed {
                self.group_btn_collapsed_template.as_object()
            } else {
                self.group_btn_template.as_object()
            };
            let btn = WidgetRef::script_from_value(vm, tpl.into());
            btn.set_text(vm.cx_mut(), &grp);
            self.group_buttons.push((grp, btn));
        }
    }

    pub fn set_descriptors(&mut self, cx: &mut Cx, descriptors: Vec<PropertyDescriptor>) {
        self.state.set_descriptors(descriptors.clone());
        cx.with_vm(|vm| {
            self.rebuild_group_buttons_with_vm(vm);
        });
        if let Some(mut g) = self.property_grid.borrow_mut::<KitPropertyGrid>() {
            g.set_descriptors(cx, descriptors);
        }
        self.sync_all(cx);
        cx.widget_tree_mark_dirty(self.uid);
        self.redraw(cx);
    }

    pub fn force_set_targets(&mut self, cx: &mut Cx, targets: Vec<PropertyTargetSnapshot>) {
        self.state.force_set_targets(targets.clone());
        if let Some(mut g) = self.property_grid.borrow_mut::<KitPropertyGrid>() {
            g.set_targets(cx, targets);
        }
        self.sync_all(cx);
        self.redraw(cx);
    }

    /// Requests switching targets. If dirty edits or an in-flight ticket exist on the current
    /// target, displays the inline confirmation prompt (`Save & switch` / `Discard` / `Keep editing`)
    /// and returns `false`.
    pub fn request_select_targets(
        &mut self,
        cx: &mut Cx,
        next_targets: Vec<PropertyTargetSnapshot>,
    ) -> bool {
        let switched = self.state.request_select_targets(next_targets);
        if switched {
            let cur = self.state.grid().targets().to_vec();
            if let Some(mut g) = self.property_grid.borrow_mut::<KitPropertyGrid>() {
                g.set_targets(cx, cur);
            }
        } else {
            let pending_titles = self.state.pending_switch_titles();
            cx.widget_action(
                self.uid,
                KitInspectorPanelAction::SwitchBlockedByDirtyDraft { pending_titles },
            );
        }
        self.sync_all(cx);
        self.redraw(cx);
        switched
    }

    pub fn stage_edit(
        &mut self,
        cx: &mut Cx,
        key: &str,
        new_value: PropertyValue,
    ) -> Result<bool, PropertyCommitReject> {
        let res = self.state.stage_edit(key, new_value);
        self.sync_all(cx);
        self.redraw(cx);
        res
    }

    pub fn begin_save_validation(&mut self, cx: &mut Cx) -> Option<InspectorValidationTicket> {
        let ticket = self.state.begin_save_validation()?;
        self.sync_all(cx);
        self.redraw(cx);
        cx.widget_action(
            self.uid,
            KitInspectorPanelAction::ValidationRequested(ticket.clone()),
        );
        Some(ticket)
    }

    pub fn resolve_pending_switch(
        &mut self,
        cx: &mut Cx,
        choice: InspectorSwitchChoice,
    ) -> Option<InspectorValidationTicket> {
        let maybe_ticket = self.state.resolve_pending_switch(choice);
        if choice == InspectorSwitchChoice::DiscardAndSwitch {
            let cur = self.state.grid().targets().to_vec();
            if let Some(mut g) = self.property_grid.borrow_mut::<KitPropertyGrid>() {
                g.set_targets(cx, cur);
            }
            cx.widget_action(self.uid, KitInspectorPanelAction::DraftDiscarded);
        } else if let Some(ref ticket) = maybe_ticket {
            cx.widget_action(
                self.uid,
                KitInspectorPanelAction::ValidationRequested(ticket.clone()),
            );
        }
        self.sync_all(cx);
        self.redraw(cx);
        maybe_ticket
    }

    pub fn complete_validation(
        &mut self,
        cx: &mut Cx,
        ticket: &InspectorValidationTicket,
        result: Result<Vec<PropertyTargetSnapshot>, String>,
    ) -> InspectorAsyncOutcome {
        let outcome = self.state.complete_validation(ticket, result);
        if matches!(outcome, InspectorAsyncOutcome::Applied { .. }) {
            let cur = self.state.grid().targets().to_vec();
            if let Some(mut g) = self.property_grid.borrow_mut::<KitPropertyGrid>() {
                g.set_targets(cx, cur);
            }
        }
        self.sync_all(cx);
        self.redraw(cx);
        outcome
    }

    fn sync_all(&mut self, cx: &mut Cx) {
        let dirty = self.state.has_dirty_draft();
        let in_flight = self.state.in_flight_ticket().is_some();
        let has_targets = !self.state.is_empty_selection();

        self.save_btn
            .set_disabled(cx, !self.enabled || !has_targets || !dirty || in_flight);
        self.save_btn
            .set_text(cx, if in_flight { "Validating…" } else { "Apply" });
        self.reset_btn
            .set_disabled(cx, !self.enabled || !has_targets || !dirty);

        let mut hidden = BTreeSet::new();
        for (grp, btn) in &self.group_buttons {
            let collapsed = self.state.is_group_collapsed(grp);
            if collapsed {
                hidden.insert(grp.clone());
            }
            btn.set_text(cx, grp);
        }

        let overrides: BTreeMap<String, PropertyValue> = self
            .state
            .dirty_patches()
            .iter()
            .map(|(k, p)| (k.clone(), p.value.clone()))
            .collect();

        if let Some(mut g) = self.property_grid.borrow_mut::<KitPropertyGrid>() {
            g.set_disabled(cx, !self.enabled || in_flight);
            g.set_hidden_groups(cx, hidden);
            g.sync_with_overrides(cx, &overrides);
        }
    }
}

impl Widget for KitInspectorPanel {
    fn is_interactive(&self) -> bool {
        false
    }

    fn semantics(&self, _cx: &Cx, node: &mut a11y_tree::Node) {
        node.role = a11y_tree::Role::Group;
        node.name.clear();
        if self.a11y_name.as_ref().is_empty() {
            node.name.push_str("Property inspector");
        } else {
            node.name.push_str(self.a11y_name.as_ref());
        }
        node.value = format!(
            "Targets {} · Dirty {} · PendingSwitch {}",
            self.state.grid().targets().len(),
            self.state.has_dirty_draft(),
            self.state.has_pending_target_switch()
        );
    }

    fn handle_event(&mut self, cx: &mut Cx, event: &Event, scope: &mut Scope) {
        if !self.visible {
            return;
        }

        let child_acts = cx.capture_actions(|cx| {
            if self.state.has_pending_target_switch() {
                self.switch_save_btn.handle_event(cx, event, scope);
                self.switch_discard_btn.handle_event(cx, event, scope);
                self.switch_keep_btn.handle_event(cx, event, scope);
            }
            for (_, btn) in &self.group_buttons {
                btn.handle_event(cx, event, scope);
            }
            self.save_btn.handle_event(cx, event, scope);
            self.reset_btn.handle_event(cx, event, scope);
            self.property_grid.handle_event(cx, event, scope);
        });

        if self.state.has_pending_target_switch() {
            if self.switch_save_btn.as_button().clicked(&child_acts) {
                let _ = self.resolve_pending_switch(cx, InspectorSwitchChoice::SaveAndSwitch);
                return;
            }
            if self.switch_discard_btn.as_button().clicked(&child_acts) {
                let _ = self.resolve_pending_switch(cx, InspectorSwitchChoice::DiscardAndSwitch);
                return;
            }
            if self.switch_keep_btn.as_button().clicked(&child_acts) {
                let _ = self.resolve_pending_switch(cx, InspectorSwitchChoice::KeepEditing);
                return;
            }
        }

        let mut toggled_group = None;
        for (grp, btn) in &self.group_buttons {
            if btn.as_button().clicked(&child_acts) {
                toggled_group = Some(grp.clone());
                break;
            }
        }
        if let Some(grp) = toggled_group {
            let collapsed = self.state.toggle_group_collapsed(&grp);
            cx.with_vm(|vm| {
                self.rebuild_group_buttons_with_vm(vm);
            });
            cx.widget_tree_mark_dirty(self.uid);
            self.sync_all(cx);
            self.redraw(cx);
            cx.widget_action(
                self.uid,
                KitInspectorPanelAction::GroupToggled {
                    group: grp,
                    collapsed,
                },
            );
            return;
        }

        if self.save_btn.as_button().clicked(&child_acts) {
            let _ = self.begin_save_validation(cx);
            return;
        }
        if self.reset_btn.as_button().clicked(&child_acts) {
            self.state.discard_draft();
            let cur = self.state.grid().targets().to_vec();
            if let Some(mut g) = self.property_grid.borrow_mut::<KitPropertyGrid>() {
                g.set_targets(cx, cur);
            }
            self.sync_all(cx);
            self.redraw(cx);
            cx.widget_action(self.uid, KitInspectorPanelAction::DraftDiscarded);
            return;
        }

        if let Some(patch) = self
            .property_grid
            .as_kit_property_grid()
            .batch_edit_requested(&child_acts)
        {
            let _ = self.stage_edit(cx, &patch.key, patch.value);
        }
    }

    fn draw_walk(&mut self, cx: &mut Cx2d, scope: &mut Scope, walk: Walk) -> DrawStep {
        if !self.visible {
            return DrawStep::done();
        }
        self.text_spans.begin_draw(cx, &mut self.draw_selection);

        self.draw_card.fill_color = self.surface_bg;
        self.draw_card.stroke_color = self.border_col;
        self.draw_card.radius = 12.0;
        self.draw_card.border_width = 1.0;
        self.draw_card.begin(cx, walk, self.layout);

        let avail_w = cx.turtle().inner_width().max(160.0);

        // 1. Header row (Target summary + Apply / Discard):
        cx.begin_turtle(
            Walk::fill_fit(),
            Layout {
                flow: Flow::right(),
                align: Align { x: 0.0, y: 0.5 },
                spacing: 8.0,
                clip_x: false,
                clip_y: false,
                ..Layout::default()
            },
        );
        let title_slot = cx.defer_walk_turtle(Walk::fill_fit());
        let rw = self.reset_btn.walk(cx);
        let _ = self.reset_btn.draw_walk(cx, scope, rw);
        let sw = self.save_btn.walk(cx);
        let _ = self.save_btn.draw_walk(cx, scope, sw);
        let targets = self.state.grid().targets();
        let header_txt = match targets.len() {
            0 => "Inspector · No selection".to_owned(),
            1 => format!(
                "Inspector · {} (rev {})",
                targets[0].title, targets[0].revision
            ),
            n => format!("Inspector · {n} items selected (Batch)"),
        };
        if let Some(mut d) = title_slot {
            let d_walk = d.resolve(cx);
            cx.begin_turtle(
                d_walk,
                Layout {
                    align: Align { x: 0.0, y: 0.5 },
                    clip_x: true,
                    clip_y: false,
                    ..Layout::default()
                },
            );
            let dw = cx.turtle().inner_width().max(60.0);
            self.draw_title.color = self.fg_ink;
            let disp_hdr =
                truncate_inspector_header(&mut self.draw_title, cx.cx.cx, &header_txt, dw);
            let hlaid =
                self.draw_title
                    .layout(cx, 0.0, 0.0, None, false, Align::default(), &disp_hdr);
            let hrect = self.draw_title.draw_walk_laidout(cx, Walk::fit(), &hlaid);
            self.text_spans.push_laidout(
                cx,
                &mut self.draw_selection,
                hrect,
                hlaid,
                &disp_hdr,
                Some(header_txt),
                self.draw_title.font_scale,
                self.draw_title.ink_centered,
                "\n",
            );
            cx.end_turtle();
        }
        cx.end_turtle();

        // 2. Dirty-draft target switch confirmation guard banner:
        if self.state.has_pending_target_switch() {
            let next_names = self.state.pending_switch_titles().join(", ");
            self.draw_banner.fill_color = self.banner_bg;
            self.draw_banner.stroke_color = self.border_col;
            self.draw_banner.radius = 8.0;
            self.draw_banner.border_width = 1.0;
            self.draw_banner.begin(
                cx,
                Walk::fill_fit(),
                Layout {
                    flow: Flow::Down,
                    padding: Inset {
                        left: 10.0,
                        right: 10.0,
                        top: 10.0,
                        bottom: 10.0,
                    },
                    spacing: 8.0,
                    clip_x: false,
                    clip_y: false,
                    ..Layout::default()
                },
            );
            self.draw_caption.color = self.fg_ink;
            let msg =
                format!("Unsaved edits on current target before switching to `{next_names}`:");
            let mlaid = self.draw_caption.layout(
                cx,
                0.0,
                0.0,
                Some((avail_w - 24.0).max(80.0) as f32),
                true,
                Align::default(),
                &msg,
            );
            let mrect = self.draw_caption.draw_walk_laidout(cx, Walk::fit(), &mlaid);
            self.text_spans.push_laidout(
                cx,
                &mut self.draw_selection,
                mrect,
                mlaid,
                &msg,
                None,
                self.draw_caption.font_scale,
                self.draw_caption.ink_centered,
                "\n",
            );

            cx.begin_turtle(
                Walk::fill_fit(),
                Layout {
                    flow: Flow::right_wrap(),
                    spacing: 6.0,
                    clip_x: false,
                    clip_y: false,
                    ..Layout::default()
                },
            );
            for btn in [
                &self.switch_save_btn,
                &self.switch_discard_btn,
                &self.switch_keep_btn,
            ] {
                let bw = btn.walk(cx);
                let _ = btn.draw_walk(cx, scope, bw);
            }
            cx.end_turtle();
            self.draw_banner.end(cx);
        }

        // 3. Validation failure alert banner (bound solely to matching target & revision):
        if let Some(err) = self.state.banner_error() {
            self.draw_banner.fill_color = self.error_bg;
            self.draw_banner.stroke_color = self.error_stroke;
            self.draw_banner.radius = 8.0;
            self.draw_banner.border_width = 1.0;
            self.draw_banner.begin(
                cx,
                Walk::fill_fit(),
                Layout {
                    padding: Inset {
                        left: 10.0,
                        right: 10.0,
                        top: 10.0,
                        bottom: 10.0,
                    },
                    clip_x: false,
                    clip_y: false,
                    ..Layout::default()
                },
            );
            self.draw_caption.color = self.error_ink;
            let elaid = self.draw_caption.layout(
                cx,
                0.0,
                0.0,
                Some((avail_w - 24.0).max(80.0) as f32),
                true,
                Align::default(),
                err,
            );
            let erect = self.draw_caption.draw_walk_laidout(cx, Walk::fit(), &elaid);
            self.text_spans.push_laidout(
                cx,
                &mut self.draw_selection,
                erect,
                elaid,
                err,
                None,
                self.draw_caption.font_scale,
                self.draw_caption.ink_centered,
                "\n",
            );
            self.draw_banner.end(cx);
        }

        // 4. Collapsible group toggle pills:
        if !self.group_buttons.is_empty() && !self.state.is_empty_selection() {
            cx.begin_turtle(
                Walk::fill_fit(),
                Layout {
                    flow: Flow::right_wrap(),
                    spacing: 6.0,
                    clip_x: false,
                    clip_y: false,
                    ..Layout::default()
                },
            );
            for (_, btn) in &self.group_buttons {
                let bw = btn.walk(cx);
                let _ = btn.draw_walk(cx, scope, bw);
            }
            cx.end_turtle();
        }

        // 5. Embedded `KitPropertyGrid`:
        let gw = self.property_grid.walk(cx);
        let _ = self.property_grid.draw_walk(cx, scope, gw);

        self.draw_card.end(cx);
        self.area = self.draw_card.area();
        DrawStep::done()
    }
}

impl KitInspectorPanelRef {
    pub fn set_descriptors(&self, cx: &mut Cx, descriptors: Vec<PropertyDescriptor>) {
        if let Some(mut p) = self.borrow_mut() {
            p.set_descriptors(cx, descriptors);
        }
    }

    pub fn force_set_targets(&self, cx: &mut Cx, targets: Vec<PropertyTargetSnapshot>) {
        if let Some(mut p) = self.borrow_mut() {
            p.force_set_targets(cx, targets);
        }
    }

    pub fn request_select_targets(
        &self,
        cx: &mut Cx,
        next_targets: Vec<PropertyTargetSnapshot>,
    ) -> bool {
        self.borrow_mut()
            .is_some_and(|mut p| p.request_select_targets(cx, next_targets))
    }

    pub fn stage_edit(
        &self,
        cx: &mut Cx,
        key: &str,
        new_value: PropertyValue,
    ) -> Option<Result<bool, PropertyCommitReject>> {
        self.borrow_mut()
            .map(|mut p| p.stage_edit(cx, key, new_value))
    }

    pub fn begin_save_validation(&self, cx: &mut Cx) -> Option<InspectorValidationTicket> {
        self.borrow_mut()
            .and_then(|mut p| p.begin_save_validation(cx))
    }

    pub fn resolve_pending_switch(
        &self,
        cx: &mut Cx,
        choice: InspectorSwitchChoice,
    ) -> Option<InspectorValidationTicket> {
        self.borrow_mut()
            .and_then(|mut p| p.resolve_pending_switch(cx, choice))
    }

    pub fn complete_validation(
        &self,
        cx: &mut Cx,
        ticket: &InspectorValidationTicket,
        result: Result<Vec<PropertyTargetSnapshot>, String>,
    ) -> Option<InspectorAsyncOutcome> {
        self.borrow_mut()
            .map(|mut p| p.complete_validation(cx, ticket, result))
    }

    pub fn has_dirty_draft(&self) -> bool {
        self.borrow().is_some_and(|p| p.state().has_dirty_draft())
    }

    pub fn has_pending_target_switch(&self) -> bool {
        self.borrow()
            .is_some_and(|p| p.state().has_pending_target_switch())
    }

    pub fn banner_error(&self) -> Option<String> {
        self.borrow()
            .and_then(|p| p.state().banner_error().map(str::to_owned))
    }

    pub fn effective_value(&self, key: &str) -> ResolvedPropertyValue {
        self.borrow()
            .map(|p| p.state().effective_value(key))
            .unwrap_or(ResolvedPropertyValue::Missing)
    }

    pub fn target_ids(&self) -> Vec<String> {
        self.borrow()
            .map(|p| {
                p.state()
                    .grid()
                    .targets()
                    .iter()
                    .map(|t| t.target_id.clone())
                    .collect()
            })
            .unwrap_or_default()
    }

    pub fn validation_requested(&self, actions: &Actions) -> Option<InspectorValidationTicket> {
        for act in actions.filter_widget_actions(self.widget_uid()) {
            if let KitInspectorPanelAction::ValidationRequested(t) = act.cast() {
                return Some(t);
            }
        }
        None
    }
}
