//! Multi-target descriptor-driven property editor (`K-046 KitPropertyGrid`, `features = ["inspector"]`).
//!
//! Binds properties by stable `PropertyDescriptor::key` (completely decoupled from graph/DOM types),
//! composes `KitField`, `KitNumberInput`, `KitSwitchSm`, and `KitSelectSm`, displays `"Mixed"`
//! placeholders without writing `0` or `""` when opened & closed untouched, emits a single
//! `PropertyBatchPatch` intent per explicit user edit, and enforces `PartialReadOnlyPolicy`.
use crate::{
    components::{
        field::{KitField, KitFieldWidgetRefExt},
        number_input::{KitNumberInput, KitNumberInputWidgetRefExt},
        select::{KitSelect, KitSelectWidgetRefExt},
        switch::{KitSwitch, KitSwitchWidgetRefExt},
    },
    makepad_widgets::*,
};
pub use makepad_kit_model::{
    apply_property_patch_to_targets, sample_c3_property_descriptors, sample_c3_targets_mixed,
    PartialReadOnlyPolicy, PropertyBatchPatch, PropertyCommitReject, PropertyDescriptor,
    PropertyGridState, PropertyKind, PropertyTargetSnapshot, PropertyTargetStamp, PropertyValue,
    ResolvedPropertyRow, ResolvedPropertyValue,
};
use std::collections::BTreeSet;

#[derive(Clone, Debug, PartialEq, Default)]
pub enum KitPropertyGridAction {
    #[default]
    None,
    BatchEditRequested(PropertyBatchPatch),
    EditRejected {
        key: String,
        reason: PropertyCommitReject,
    },
}

script_mod! {
    use mod.prelude.widgets_internal.*
    use mod.widgets.*
    let p = mod.kit.palette

    mod.kit.DrawKitPropertyGridCardBase = #(DrawKitPropertyGridCard::script_component(vm))
    set_type_default() do #(DrawKitPropertyGridCard::script_shader(vm)){
        ..mod.draw.DrawQuad
    }

    mod.kit.KitPropertyGridBase = #(KitPropertyGrid::register_widget(vm))
    mod.kit.KitPropertyGrid = set_type_default() do mod.kit.KitPropertyGridBase{
        width: Fill
        height: Fit
        flow: Down
        padding: 12.0
        spacing: 10.0
        clip_x: false
        clip_y: false
        visible: true
        enabled: true
        a11y_name: "Property grid"

        field_template: mod.kit.KitField{
            width: Fill
        }
        number_template: mod.kit.KitNumberInput{
            width: Fill
            allow_empty: true
            start_empty: true
        }
        switch_template: mod.kit.KitSwitchSm{
            width: Fill
            label_before: true
        }
        select_template: mod.kit.KitSelectSm{
            width: Fill
        }

        draw_card +: {
            fill_color: p.card
            stroke_color: p.border
            radius: 10.0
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
        draw_label +: {
            ink_centered: false
            color_dither: 0.0
            color: p.foreground
            text_style: mod.kit.medium{ font_size: 9.75 line_spacing: 1.25 }
        }
        draw_caption +: {
            ink_centered: false
            color_dither: 0.0
            color: p.muted
            text_style: mod.kit.regular{ font_size: 8.75 line_spacing: 1.25 }
        }

        fg_ink: p.foreground
        muted_ink: p.muted
        warn_ink: p.warning_ink
    }
}

#[derive(Script, ScriptHook)]
#[repr(C)]
pub struct DrawKitPropertyGridCard {
    #[deref]
    draw_super: DrawQuad,
    #[live]
    pub fill_color: Vec4f,
    #[live]
    pub stroke_color: Vec4f,
    #[live(10.0)]
    pub radius: f32,
    #[live(1.0)]
    pub border_width: f32,
}

enum MountedPropertyControl {
    Text(WidgetRef),
    Number(WidgetRef),
    Bool(WidgetRef),
    Enum(WidgetRef),
}

impl MountedPropertyControl {
    fn widget(&self) -> &WidgetRef {
        match self {
            Self::Text(w) | Self::Number(w) | Self::Bool(w) | Self::Enum(w) => w,
        }
    }
}

struct PropertyRowSlot {
    key: String,
    group: String,
    label: String,
    meta_note: String,
    is_mixed: bool,
    control: MountedPropertyControl,
}

#[derive(Script, WidgetRef, WidgetSet, WidgetRegister)]
pub struct KitPropertyGrid {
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
    draw_selection: DrawColor,
    #[live]
    draw_label: DrawText,
    #[live]
    draw_caption: DrawText,
    #[live]
    fg_ink: Vec4f,
    #[live]
    muted_ink: Vec4f,
    #[live]
    warn_ink: Vec4f,

    #[live]
    field_template: ScriptObjectRef,
    #[live]
    number_template: ScriptObjectRef,
    #[live]
    switch_template: ScriptObjectRef,
    #[live]
    select_template: ScriptObjectRef,

    #[live(true)]
    pub visible: bool,
    #[live(true)]
    pub enabled: bool,
    #[live]
    pub a11y_name: ArcStringMut,

    #[rust]
    state: PropertyGridState,
    #[rust]
    hidden_groups: BTreeSet<String>,
    #[rust]
    rows: Vec<PropertyRowSlot>,
    #[rust]
    seeded: bool,
    #[rust]
    runtime_visible: bool,
    #[rust]
    runtime_enabled: bool,
    #[rust]
    text_spans: crate::selection::LaidoutSpanGroup,
}

impl KitPropertyGrid {
    fn child_parts(&self) -> Vec<crate::selection::ChildSelectionPart> {
        crate::selection::collect_child_selection_parts(
            self.rows
                .iter()
                .filter(|r| !self.hidden_groups.contains(&r.group))
                .map(|r| (r.control.widget().clone(), "\n")),
        )
    }
}

impl WidgetNode for KitPropertyGrid {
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
        if self.visible != visible {
            self.visible = visible;
            self.redraw(cx);
        }
    }

    fn redraw(&mut self, cx: &mut Cx) {
        self.area.redraw(cx);
        for row in &self.rows {
            row.control.widget().redraw(cx);
        }
    }

    fn children(&self, visit: &mut dyn FnMut(LiveId, WidgetRef)) {
        for (i, row) in self.rows.iter().enumerate() {
            visit(live_id_num!(pg_row, i as u64), row.control.widget().clone());
        }
    }

    fn cancel_children_impl(&self, visit: &mut dyn FnMut(LiveId, WidgetRef)) -> bool {
        if !self.visible {
            return false;
        }
        self.children(visit);
        true
    }

    fn find_widgets_from_point(&self, cx: &Cx, point: DVec2, found: &mut dyn FnMut(&WidgetRef)) {
        for row in &self.rows {
            if !self.hidden_groups.contains(&row.group) {
                row.control
                    .widget()
                    .find_widgets_from_point(cx, point, found);
            }
        }
    }

    fn selection_text_len(&self) -> usize {
        if !self.visible {
            return 0;
        }
        let own = self.text_spans.text_len(true);
        let kids = crate::selection::parts_text_len(&self.child_parts());
        match (own, kids) {
            (0, k) => k,
            (o, 0) => o,
            (o, k) => o + 1 + k,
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
        let parts = self.child_parts();
        let kid_base = if own > 0 { own + 1 } else { 0 };
        for p in &parts {
            if let Some(v) = p.child.selection_point_to_char_index(cx, abs) {
                return Some(kid_base + p.offset + v);
            }
        }
        if !parts.is_empty() {
            return crate::selection::parts_point_to_char_index(cx, self.area, &parts, abs)
                .map(|v| kid_base + v);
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
        let parts = self.child_parts();
        let kid_base = if own > 0 { own + 1 } else { 0 };
        if !parts.is_empty() && b > kid_base {
            crate::selection::parts_selection_set(&parts, a.saturating_sub(kid_base), b - kid_base);
        } else {
            crate::selection::parts_selection_clear(
                self.rows.iter().map(|r| r.control.widget().clone()),
            );
        }
    }

    fn selection_clear(&mut self) {
        self.text_spans.clear_selection();
        crate::selection::parts_selection_clear(
            self.rows.iter().map(|r| r.control.widget().clone()),
        );
    }

    fn selection_select_all(&mut self) {
        self.text_spans.select_all();
        crate::selection::parts_selection_select_all(&self.child_parts());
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
        let parts = self.child_parts();
        let kids = crate::selection::parts_text_len(&parts);
        let mut out = String::new();
        if own > 0 && a < own {
            out.push_str(&self.text_spans.get_text_for_range(a, b.min(own)));
        }
        let kid_base = if own > 0 { own + 1 } else { 0 };
        if own > 0 && kids > 0 && a <= own && b > own {
            out.push('\n');
        }
        if kids > 0 && b > kid_base {
            out.push_str(&crate::selection::parts_get_text_for_range(
                &parts,
                a.saturating_sub(kid_base),
                b - kid_base,
            ));
        }
        out
    }

    fn selection_get_full_text(&self) -> String {
        let len = self.selection_text_len();
        self.selection_get_text_for_range(0, len)
    }
}

impl ScriptHook for KitPropertyGrid {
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
            self.rebuild_rows_with_vm(vm);
            self.sync_row_values(vm.cx_mut());
        } else {
            self.runtime_visible = self.visible;
            self.runtime_enabled = self.enabled;
        }
    }
}

impl KitPropertyGrid {
    pub fn state(&self) -> &PropertyGridState {
        &self.state
    }

    pub fn set_disabled(&mut self, cx: &mut Cx, disabled: bool) {
        let next = !disabled;
        self.runtime_enabled = next;
        if self.enabled != next {
            self.enabled = next;
            self.sync_row_values(cx);
            self.redraw(cx);
        }
    }

    pub fn set_partial_read_only_policy(&mut self, cx: &mut Cx, policy: PartialReadOnlyPolicy) {
        self.state.set_partial_read_only_policy(policy);
        self.sync_row_values(cx);
        self.redraw(cx);
    }

    pub fn set_hidden_groups(&mut self, cx: &mut Cx, hidden: BTreeSet<String>) {
        if self.hidden_groups != hidden {
            self.hidden_groups = hidden;
            self.redraw(cx);
        }
    }

    pub fn set_descriptors(&mut self, cx: &mut Cx, descriptors: Vec<PropertyDescriptor>) {
        self.state.set_descriptors(descriptors);
        cx.with_vm(|vm| {
            self.rebuild_rows_with_vm(vm);
        });
        self.sync_row_values(cx);
        cx.widget_tree_mark_dirty(self.uid);
        self.redraw(cx);
    }

    /// Echo-free target snapshot binding (`0` actions emitted; `Mixed` fields show `"Mixed"` without writing `0`).
    pub fn set_targets(&mut self, cx: &mut Cx, targets: Vec<PropertyTargetSnapshot>) {
        self.state.set_targets(targets);
        self.sync_row_values(cx);
        self.redraw(cx);
    }

    /// Overrides the displayed value of a single row (used by `KitInspectorPanel` to reflect staged drafts).
    pub fn sync_with_overrides(
        &mut self,
        cx: &mut Cx,
        overrides: &std::collections::BTreeMap<String, PropertyValue>,
    ) {
        self.sync_row_values_inner(cx, Some(overrides));
        self.redraw(cx);
    }

    fn rebuild_rows_with_vm(&mut self, vm: &mut ScriptVm) {
        self.rows.clear();
        let descriptors = self.state.descriptors().to_vec();
        for desc in descriptors {
            let control = match &desc.kind {
                PropertyKind::Text { .. } => {
                    let w =
                        WidgetRef::script_from_value(vm, self.field_template.as_object().into());
                    MountedPropertyControl::Text(w)
                }
                PropertyKind::Number { .. } => {
                    let w =
                        WidgetRef::script_from_value(vm, self.number_template.as_object().into());
                    MountedPropertyControl::Number(w)
                }
                PropertyKind::Bool => {
                    let w =
                        WidgetRef::script_from_value(vm, self.switch_template.as_object().into());
                    MountedPropertyControl::Bool(w)
                }
                PropertyKind::Enum { .. } => {
                    let w =
                        WidgetRef::script_from_value(vm, self.select_template.as_object().into());
                    MountedPropertyControl::Enum(w)
                }
            };
            self.rows.push(PropertyRowSlot {
                key: desc.key,
                group: desc.group,
                label: desc.label,
                meta_note: String::new(),
                is_mixed: false,
                control,
            });
        }
    }

    fn sync_row_values(&mut self, cx: &mut Cx) {
        self.sync_row_values_inner(cx, None);
    }

    fn sync_row_values_inner(
        &mut self,
        cx: &mut Cx,
        overrides: Option<&std::collections::BTreeMap<String, PropertyValue>>,
    ) {
        let resolved_rows = self.state.resolve_rows();
        let _ = cx.capture_actions(|cx| {
            for (slot, rrow) in self.rows.iter_mut().zip(resolved_rows.iter()) {
                let eff_val = overrides
                    .and_then(|m| m.get(&rrow.descriptor.key))
                    .cloned()
                    .map(ResolvedPropertyValue::Uniform)
                    .unwrap_or_else(|| rrow.value.clone());

                let row_enabled = self.enabled && !rrow.effectively_read_only;
                slot.is_mixed = matches!(eff_val, ResolvedPropertyValue::Mixed);
                slot.meta_note = if !rrow.read_only_target_ids.is_empty()
                    && !rrow.writable_target_ids.is_empty()
                {
                    format!(
                        "{} writable · {} read-only",
                        rrow.writable_target_ids.len(),
                        rrow.read_only_target_ids.len()
                    )
                } else if rrow.effectively_read_only && !self.state.targets().is_empty() {
                    "Read-only".to_owned()
                } else if slot.is_mixed {
                    "Mixed across selection".to_owned()
                } else {
                    String::new()
                };

                match (&rrow.descriptor.kind, &mut slot.control) {
                    (PropertyKind::Text { placeholder }, MountedPropertyControl::Text(w)) => {
                        if let Some(mut fld) = w.borrow_mut::<KitField>() {
                            fld.set_label(cx, &rrow.descriptor.label);
                            fld.set_description(cx, &rrow.descriptor.description);
                            fld.set_enabled(cx, row_enabled);
                            let ph = if slot.is_mixed {
                                "Mixed"
                            } else {
                                placeholder.as_str()
                            };
                            fld.set_placeholder(cx, ph);
                            let txt = match &eff_val {
                                ResolvedPropertyValue::Uniform(PropertyValue::Text(s)) => {
                                    s.as_str()
                                }
                                _ => "",
                            };
                            fld.input().set_text_reset(cx, txt);
                        }
                    }
                    (
                        PropertyKind::Number { min, max, step },
                        MountedPropertyControl::Number(w),
                    ) => {
                        if let Some(mut num) = w.borrow_mut::<KitNumberInput>() {
                            num.allow_empty = true;
                            num.a11y_name.set(&rrow.descriptor.label);
                            let ph = if slot.is_mixed { "Mixed" } else { "—" };
                            num.empty_text = ph.to_owned();
                            num.set_bounds(cx, *min, *max, *step);
                            num.set_enabled(cx, row_enabled);
                            match &eff_val {
                                ResolvedPropertyValue::Uniform(PropertyValue::Number(v)) => {
                                    num.set_value(cx, Some(*v));
                                }
                                _ => {
                                    num.set_value(cx, None);
                                }
                            }
                        }
                    }
                    (PropertyKind::Bool, MountedPropertyControl::Bool(w)) => {
                        if let Some(mut sw) = w.borrow_mut::<KitSwitch>() {
                            let title = if slot.is_mixed {
                                format!("{} (Mixed)", rrow.descriptor.label)
                            } else {
                                rrow.descriptor.label.clone()
                            };
                            sw.text.set(&title);
                            sw.set_enabled(cx, row_enabled);
                            let checked = matches!(
                                eff_val,
                                ResolvedPropertyValue::Uniform(PropertyValue::Bool(true))
                            );
                            sw.set_checked(cx, checked);
                        }
                    }
                    (PropertyKind::Enum { options }, MountedPropertyControl::Enum(w)) => {
                        if let Some(mut sel) = w.borrow_mut::<KitSelect>() {
                            sel.a11y_name.set(&rrow.descriptor.label);
                            sel.placeholder = if slot.is_mixed {
                                "Mixed".to_owned()
                            } else {
                                "Select…".to_owned()
                            };
                            sel.set_options(cx, options.clone());
                            sel.set_enabled(cx, row_enabled);
                            match &eff_val {
                                ResolvedPropertyValue::Uniform(PropertyValue::Enum(id)) => {
                                    let _ = sel.restore_selected_id(cx, id);
                                }
                                _ => {
                                    let _ = sel.restore_selected_id(cx, "");
                                }
                            }
                        }
                    }
                    _ => {}
                }
            }
        });
    }

    /// Programmatically triggers the same validated user batch-edit pipeline as an interactive widget commit.
    pub fn commit_property_edit(
        &mut self,
        cx: &mut Cx,
        key: &str,
        new_value: PropertyValue,
    ) -> Result<Option<PropertyBatchPatch>, PropertyCommitReject> {
        match self.state.build_batch_edit(key, new_value) {
            Ok(Some(patch)) => {
                cx.widget_action(
                    self.uid,
                    KitPropertyGridAction::BatchEditRequested(patch.clone()),
                );
                Ok(Some(patch))
            }
            Ok(None) => Ok(None),
            Err(reason) => {
                self.sync_row_values(cx);
                cx.widget_action(
                    self.uid,
                    KitPropertyGridAction::EditRejected {
                        key: key.to_owned(),
                        reason: reason.clone(),
                    },
                );
                Err(reason)
            }
        }
    }
}

impl Widget for KitPropertyGrid {
    fn is_interactive(&self) -> bool {
        false
    }

    fn semantics(&self, _cx: &Cx, node: &mut a11y_tree::Node) {
        node.role = a11y_tree::Role::Group;
        node.name.clear();
        if self.a11y_name.as_ref().is_empty() {
            node.name.push_str("Property grid");
        } else {
            node.name.push_str(self.a11y_name.as_ref());
        }
        node.value = format!(
            "{} targets · {} properties",
            self.state.targets().len(),
            self.rows.len()
        );
        if !self.enabled {
            node.states.insert(a11y_tree::States::DISABLED);
        }
    }

    fn handle_event(&mut self, cx: &mut Cx, event: &Event, scope: &mut Scope) {
        if !self.visible {
            return;
        }

        let child_acts = cx.capture_actions(|cx| {
            for row in &self.rows {
                if !self.hidden_groups.contains(&row.group) {
                    row.control.widget().handle_event(cx, event, scope);
                }
            }
        });

        let mut pending_commits: Vec<(String, PropertyValue)> = Vec::new();
        for row in &self.rows {
            if self.hidden_groups.contains(&row.group) {
                continue;
            }
            match &row.control {
                MountedPropertyControl::Text(w) => {
                    let fld = w.as_kit_field();
                    if let Some((txt, _)) = fld.returned(&child_acts) {
                        // Pressing Enter on an untouched empty `Mixed` field must NOT overwrite with `""`!
                        if !(row.is_mixed && txt.is_empty()) {
                            pending_commits.push((row.key.clone(), PropertyValue::Text(txt)));
                        }
                    }
                }
                MountedPropertyControl::Number(w) => {
                    let num = w.as_kit_number_input();
                    if let Some(Some(val)) = num.committed(&child_acts) {
                        pending_commits.push((row.key.clone(), PropertyValue::Number(val)));
                    }
                }
                MountedPropertyControl::Bool(w) => {
                    let sw = w.as_kit_switch();
                    if let Some(checked) = sw.changed(&child_acts) {
                        pending_commits.push((row.key.clone(), PropertyValue::Bool(checked)));
                    }
                }
                MountedPropertyControl::Enum(w) => {
                    let sel = w.as_kit_select();
                    if let Some(id) = sel.changed(&child_acts) {
                        pending_commits.push((row.key.clone(), PropertyValue::Enum(id)));
                    }
                }
            }
        }

        for (key, val) in pending_commits {
            let _ = self.commit_property_edit(cx, &key, val);
        }
    }

    fn draw_walk(&mut self, cx: &mut Cx2d, scope: &mut Scope, walk: Walk) -> DrawStep {
        if !self.visible {
            return DrawStep::done();
        }
        self.text_spans.begin_draw(cx, &mut self.draw_selection);

        self.draw_card.begin(cx, walk, self.layout);
        let avail_w = cx.turtle().inner_width().max(120.0);

        if self.state.targets().is_empty() {
            let empty_msg = "Select one or more items to inspect and batch-edit properties.";
            self.draw_caption.color = self.muted_ink;
            let laid = self.draw_caption.layout(
                cx,
                0.0,
                0.0,
                Some(avail_w as f32),
                true,
                Align::default(),
                empty_msg,
            );
            let rect = self.draw_caption.draw_walk_laidout(cx, Walk::fit(), &laid);
            self.text_spans.push_laidout(
                cx,
                &mut self.draw_selection,
                rect,
                laid,
                empty_msg,
                None,
                self.draw_caption.font_scale,
                self.draw_caption.ink_centered,
                "\n",
            );
        } else {
            let row_count = self.rows.len();
            for idx in 0..row_count {
                let group = self.rows[idx].group.clone();
                if self.hidden_groups.contains(&group) {
                    continue;
                }
                let label = self.rows[idx].label.clone();
                let note = self.rows[idx].meta_note.clone();
                let is_mixed = self.rows[idx].is_mixed;
                let needs_external_label = !matches!(
                    self.rows[idx].control,
                    MountedPropertyControl::Text(_) | MountedPropertyControl::Bool(_)
                );

                cx.begin_turtle(
                    Walk::fill_fit(),
                    Layout {
                        flow: Flow::Down,
                        spacing: 4.0,
                        clip_x: false,
                        clip_y: false,
                        ..Layout::default()
                    },
                );

                if needs_external_label {
                    cx.begin_turtle(
                        Walk::fill_fit(),
                        Layout {
                            flow: Flow::right(),
                            align: Align { x: 0.0, y: 0.5 },
                            spacing: 6.0,
                            clip_x: false,
                            clip_y: false,
                            ..Layout::default()
                        },
                    );
                    self.draw_label.color = self.fg_ink;
                    let llaid =
                        self.draw_label
                            .layout(cx, 0.0, 0.0, None, false, Align::default(), &label);
                    let lrect = self.draw_label.draw_walk_laidout(cx, Walk::fit(), &llaid);
                    self.text_spans.push_laidout(
                        cx,
                        &mut self.draw_selection,
                        lrect,
                        llaid,
                        &label,
                        None,
                        self.draw_label.font_scale,
                        self.draw_label.ink_centered,
                        "\n",
                    );

                    if !note.is_empty() {
                        self.draw_caption.color = if is_mixed {
                            self.warn_ink
                        } else {
                            self.muted_ink
                        };
                        let nlaid = self.draw_caption.layout(
                            cx,
                            0.0,
                            0.0,
                            None,
                            false,
                            Align::default(),
                            &note,
                        );
                        let nrect = self.draw_caption.draw_walk_laidout(cx, Walk::fit(), &nlaid);
                        self.text_spans.push_laidout(
                            cx,
                            &mut self.draw_selection,
                            nrect,
                            nlaid,
                            &note,
                            None,
                            self.draw_caption.font_scale,
                            self.draw_caption.ink_centered,
                            " · ",
                        );
                    }
                    cx.end_turtle();
                } else if !note.is_empty() {
                    self.draw_caption.color = if is_mixed {
                        self.warn_ink
                    } else {
                        self.muted_ink
                    };
                    let nlaid = self.draw_caption.layout(
                        cx,
                        0.0,
                        0.0,
                        None,
                        false,
                        Align::default(),
                        &note,
                    );
                    let nrect = self.draw_caption.draw_walk_laidout(cx, Walk::fit(), &nlaid);
                    self.text_spans.push_laidout(
                        cx,
                        &mut self.draw_selection,
                        nrect,
                        nlaid,
                        &note,
                        None,
                        self.draw_caption.font_scale,
                        self.draw_caption.ink_centered,
                        "\n",
                    );
                }

                let ctrl = self.rows[idx].control.widget().clone();
                let cw = ctrl.walk(cx);
                let _ = ctrl.draw_walk(cx, scope, cw);
                cx.end_turtle();
            }
        }

        self.draw_card.end(cx);
        self.area = self.draw_card.area();
        DrawStep::done()
    }
}

impl KitPropertyGridRef {
    pub fn set_descriptors(&self, cx: &mut Cx, descriptors: Vec<PropertyDescriptor>) {
        if let Some(mut g) = self.borrow_mut() {
            g.set_descriptors(cx, descriptors);
        }
    }

    pub fn set_targets(&self, cx: &mut Cx, targets: Vec<PropertyTargetSnapshot>) {
        if let Some(mut g) = self.borrow_mut() {
            g.set_targets(cx, targets);
        }
    }

    pub fn set_partial_read_only_policy(&self, cx: &mut Cx, policy: PartialReadOnlyPolicy) {
        if let Some(mut g) = self.borrow_mut() {
            g.set_partial_read_only_policy(cx, policy);
        }
    }

    pub fn resolve_value(&self, key: &str) -> ResolvedPropertyValue {
        self.borrow()
            .map(|g| g.state().resolve_value(key))
            .unwrap_or(ResolvedPropertyValue::Missing)
    }

    pub fn commit_property_edit(
        &self,
        cx: &mut Cx,
        key: &str,
        new_value: PropertyValue,
    ) -> Option<Result<Option<PropertyBatchPatch>, PropertyCommitReject>> {
        self.borrow_mut()
            .map(|mut g| g.commit_property_edit(cx, key, new_value))
    }

    pub fn batch_edit_requested(&self, actions: &Actions) -> Option<PropertyBatchPatch> {
        for act in actions.filter_widget_actions(self.widget_uid()) {
            if let KitPropertyGridAction::BatchEditRequested(p) = act.cast() {
                return Some(p);
            }
        }
        None
    }

    pub fn edit_rejected(&self, actions: &Actions) -> Option<(String, PropertyCommitReject)> {
        for act in actions.filter_widget_actions(self.widget_uid()) {
            if let KitPropertyGridAction::EditRejected { key, reason } = act.cast() {
                return Some((key, reason));
            }
        }
        None
    }
}
