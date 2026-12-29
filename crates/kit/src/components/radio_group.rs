//! Roving single-Tab-stop radio group (`K-016 KitRadioGroup`) aligned with
//! `shadcn/ui` `base-nova` (`16×16` circular item, `bg-primary` + `8×8` inner dot
//! when checked, `:focus-visible` ring, wrap-around arrow navigation skipping
//! disabled items, duplicate-label stable IDs, and echo-free option reconciliation).
use crate::{
    makepad_widgets::{makepad_draw::nav::NavRole, *},
    navigation,
};
pub use makepad_kit_model::{
    active_radio_tab_stop_index, cycle_enabled_radio_index, reconcile_radio_selected_id,
    RadioGroupMetrics, SelectOption,
};

const RG: RadioGroupMetrics = RadioGroupMetrics::DEFAULT;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum KitRadioGroupAction {
    #[default]
    None,
    Changed(String),
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct KitRadioItemClicked(usize);

script_mod! {
    use mod.prelude.widgets_internal.*
    use mod.widgets.*
    let p = mod.kit.palette

    mod.kit.DrawKitRadioCircleBase = #(DrawKitRadioCircle::script_component(vm))
    set_type_default() do #(DrawKitRadioCircle::script_shader(vm)){
        ..mod.draw.DrawQuad
    }

    mod.kit.KitRadioItemBase = #(KitRadioItem::register_widget(vm))
    mod.kit.KitRadioItem = set_type_default() do mod.kit.KitRadioItemBase{
        width: Fit
        height: Fit
        flow: Right
        spacing: #(RG.label_gap_px as f64)
        align: Align{ x: 0.0, y: 0.5 }
        clip_x: false
        clip_y: false

        draw_text +: {
            color_dither: 0.0
            color: p.foreground
            text_style: mod.kit.medium{
                font_size: #(RG.font_px * 0.75)
                line_spacing: 1.0
            }
        }

        draw_circle +: {
            unchecked_bg: uniform(p.input_bg)
            unchecked_stroke: uniform(p.input_stroke)
            checked_bg: uniform(p.primary)
            dot_color: uniform(p.primary_ink)
            focus_stroke: uniform(p.ring)
            halo_color: uniform(p.halo)
            invalid_stroke: uniform(p.invalid_stroke)
            invalid_halo: uniform(p.destructive_ring)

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
                let center = (lo + hi) * 0.5
                let r = min(hi.x - lo.x, hi.y - lo.y) * 0.5
                let dist = length(q - center) - r
                let derivative = 1.0 / max(length(dFdx(q)), 0.001)
                let aa = if abs(derivative - dpi) < 0.001 { dpi } else { derivative }

                let outside = clamp(0.5 - dist * aa, 0.0, 1.0)
                let inside = clamp(0.5 - (dist + 1.0) * aa, 0.0, 1.0)
                let halo = clamp(0.5 - (dist - 3.0) * aa, 0.0, 1.0) - outside

                let fill = mix(self.unchecked_bg, self.checked_bg, self.checked)
                let off_border_base = mix(self.unchecked_stroke, self.focus_stroke, self.focus)
                let off_border = mix(off_border_base, self.invalid_stroke, self.invalid)
                let border = mix(off_border, self.checked_bg, self.checked)

                let ring = mix(self.halo_color, self.invalid_halo, self.invalid)
                let show_ring = max(self.focus, self.invalid * (1.0 - self.disabled))

                let dot_r = max(r * 0.5, 1.0)
                let dot_cov = clamp(0.5 - (length(q - center) - dot_r) * aa, 0.0, 1.0) * self.checked * outside

                let base = Pal.premul(fill) * inside
                    + Pal.premul(border) * (outside - inside)
                    + Pal.premul(ring) * halo * show_ring
                let dot = Pal.premul(self.dot_color) * dot_cov
                let out_col = dot + base * (1.0 - dot.a)
                return out_col * (1.0 - 0.5 * self.disabled)
            }
        }
    }

    mod.kit.KitRadioGroupBase = #(KitRadioGroup::register_widget(vm))
    mod.kit.KitRadioGroup = set_type_default() do mod.kit.KitRadioGroupBase{
        width: Fit
        height: Fit
        flow: Down
        spacing: #(RG.row_gap_px as f64)
        align: Align{ x: 0.0, y: 0.0 }
        clip_x: false
        clip_y: false
        enabled: true
        invalid: false
        required: false
        controlled: false
        horizontal: false
        item_template: mod.kit.KitRadioItem{}
    }

    mod.kit.KitRadioGroupHorizontal = mod.kit.KitRadioGroup{
        flow: Right
        spacing: #(RG.horizontal_gap_px as f64)
        align: Align{ x: 0.0, y: 0.5 }
        horizontal: true
    }
}

#[derive(Script, ScriptHook)]
#[repr(C)]
pub struct DrawKitRadioCircle {
    #[deref]
    draw_super: DrawQuad,
    #[live]
    checked: f32,
    #[live]
    focus: f32,
    #[live]
    disabled: f32,
    #[live]
    invalid: f32,
}

#[derive(Script, ScriptHook, Widget)]
pub struct KitRadioItem {
    #[uid]
    uid: WidgetUid,
    #[source]
    source: ScriptObjectRef,
    #[walk]
    walk: Walk,
    #[layout]
    layout: Layout,
    #[redraw]
    #[area]
    area: Area,
    #[live]
    draw_circle: DrawKitRadioCircle,
    #[live]
    draw_text: DrawText,

    #[rust]
    index: usize,
    #[rust]
    set_size: usize,
    #[rust]
    option_id: String,
    #[rust]
    label: String,
    #[rust]
    item_enabled: bool,
    #[rust]
    checked: bool,
    #[rust]
    invalid: bool,
    #[rust]
    is_roving_stop: bool,
    #[rust]
    hovered: bool,
    #[rust]
    pointer_focus_pending: bool,
    #[rust]
    focus_visible: bool,
}

impl Widget for KitRadioItem {
    fn semantics(&self, _cx: &Cx, node: &mut a11y_tree::Node) {
        node.role = a11y_tree::Role::Radio;
        node.name.clear();
        node.name.push_str(&self.label);
        node.toggle = if self.checked {
            a11y_tree::Toggle::On
        } else {
            a11y_tree::Toggle::Off
        };
        node.pos_in_set = (self.index + 1) as u32;
        node.set_size = self.set_size as u32;
        node.states = a11y_tree::States::empty();
        node.states.set(
            a11y_tree::States::FOCUSABLE,
            self.item_enabled && self.is_roving_stop,
        );
        node.states
            .set(a11y_tree::States::DISABLED, !self.item_enabled);
        node.states.set(a11y_tree::States::INVALID, self.invalid);
        node.actions = if self.item_enabled {
            a11y_tree::Actions::FOCUS | a11y_tree::Actions::TOGGLE | a11y_tree::Actions::PRESS
        } else {
            a11y_tree::Actions::empty()
        };
    }

    fn handle_action(
        &mut self,
        cx: &mut Cx,
        action: &a11y_tree::ActionRequest,
        _scope: &mut Scope,
    ) -> a11y_tree::ActionResult {
        use a11y_tree::{ActionResult, Actions as A};
        if !self.item_enabled {
            return ActionResult::Disabled;
        }
        match action.action {
            A::FOCUS => {
                navigation::set_keyboard_modality(cx, true);
                self.pointer_focus_pending = false;
                self.focus_visible = true;
                if !self.area.is_empty() {
                    cx.set_key_focus_from_user(self.area);
                    self.area.redraw(cx);
                }
                ActionResult::Handled
            }
            A::TOGGLE | A::PRESS => {
                cx.widget_action(self.uid, KitRadioItemClicked(self.index));
                ActionResult::Handled
            }
            _ => ActionResult::Unhandled,
        }
    }

    fn handle_event(&mut self, cx: &mut Cx, event: &Event, _scope: &mut Scope) {
        if let Event::KeyFocus(kf) = event {
            if !self.area.is_empty() && kf.focus == self.area {
                let from_pointer = std::mem::take(&mut self.pointer_focus_pending);
                self.focus_visible = !from_pointer && navigation::is_keyboard_modality(cx);
                self.area.redraw(cx);
            } else if !self.area.is_empty() && kf.prev == self.area {
                self.pointer_focus_pending = false;
                self.focus_visible = false;
                self.area.redraw(cx);
            }
        }
        if !self.item_enabled {
            if self.hovered {
                self.hovered = false;
                cx.set_cursor(MouseCursor::Default);
            }
            return;
        }

        match event.hits(cx, self.area) {
            Hit::FingerHoverIn(_) | Hit::FingerHoverOver(_) => {
                self.hovered = true;
                cx.set_cursor(MouseCursor::Hand);
            }
            Hit::FingerHoverOut(_) => {
                self.hovered = false;
                cx.set_cursor(MouseCursor::Default);
            }
            Hit::FingerDown(fe) if fe.is_primary_hit() => {
                navigation::set_keyboard_modality(cx, false);
                self.pointer_focus_pending = true;
                self.focus_visible = false;
                cx.set_key_focus_from_user(self.area);
                self.area.redraw(cx);
            }
            Hit::FingerUp(fe) if fe.is_primary_hit() && !fe.cancelled && fe.is_over => {
                cx.widget_action(self.uid, KitRadioItemClicked(self.index));
            }
            _ => {}
        }
    }

    fn draw_walk(&mut self, cx: &mut Cx2d, _scope: &mut Scope, walk: Walk) -> DrawStep {
        let focused = !self.area.is_empty() && cx.cx.cx.has_key_focus(self.area);
        self.draw_circle.checked = if self.checked { 1.0 } else { 0.0 };
        self.draw_circle.focus = if focused && self.focus_visible && self.item_enabled {
            1.0
        } else {
            0.0
        };
        self.draw_circle.disabled = if self.item_enabled { 0.0 } else { 1.0 };
        self.draw_circle.invalid = if self.invalid { 1.0 } else { 0.0 };

        let row_layout = Layout {
            clip_x: false,
            clip_y: false,
            ..self.layout
        };
        cx.begin_turtle(walk, row_layout);
        let side = RG.circle_px as f64;
        self.draw_circle.draw_walk(cx, Walk::fixed(side, side));

        if !self.label.is_empty() {
            let base = self.draw_text.color;
            self.draw_text.color = if self.item_enabled {
                base
            } else {
                Vec4f {
                    w: base.w * 0.5,
                    ..base
                }
            };
            self.draw_text
                .draw_walk(cx, Walk::fit(), Align { x: 0.0, y: 0.5 }, &self.label);
            self.draw_text.color = base;
        }
        cx.end_turtle_with_area(&mut self.area);
        if self.item_enabled && self.is_roving_stop {
            cx.add_nav_stop(self.area, NavRole::TextInput, Inset::default());
        }
        DrawStep::done()
    }
}

#[derive(Script, WidgetRef, WidgetSet, WidgetRegister)]
pub struct KitRadioGroup {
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
    #[live(false)]
    pub invalid: bool,
    #[live(false)]
    pub required: bool,
    #[live(false)]
    pub controlled: bool,
    #[live(false)]
    pub horizontal: bool,
    #[live]
    pub options: Vec<String>,
    #[live]
    pub option_ids: Vec<String>,
    #[live]
    pub disabled_ids: Vec<String>,
    #[live]
    pub selected_id: String,
    #[live]
    pub a11y_name: ArcStringMut,
    #[live]
    item_template: ScriptObjectRef,

    #[rust]
    seeded: bool,
    #[rust]
    runtime_visible: bool,
    #[rust]
    runtime_enabled: bool,
    #[rust]
    runtime_invalid: bool,
    #[rust]
    runtime_required: bool,
    #[rust]
    runtime_controlled: bool,
    #[rust]
    runtime_horizontal: bool,
    #[rust]
    active_options: Vec<SelectOption>,
    #[rust]
    active_selected_id: Option<String>,
    #[rust]
    focused_index: Option<usize>,
    #[rust]
    pending_focus_index: Option<usize>,
    #[rust]
    item_widgets: Vec<WidgetRef>,
}

impl WidgetNode for KitRadioGroup {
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
        for child in &self.item_widgets {
            child.redraw(cx);
        }
    }

    fn children(&self, visit: &mut dyn FnMut(LiveId, WidgetRef)) {
        for (idx, child) in self.item_widgets.iter().enumerate() {
            let key = format!("item_{idx}");
            let id = LiveId::from_str_with_lut(&key).unwrap_or_else(|_| LiveId::from_str(&key));
            visit(id, child.clone());
        }
    }

    fn find_widgets_from_point(&self, cx: &Cx, point: DVec2, found: &mut dyn FnMut(&WidgetRef)) {
        for child in &self.item_widgets {
            child.find_widgets_from_point(cx, point, found);
        }
    }
}

impl ScriptHook for KitRadioGroup {
    fn on_after_apply(
        &mut self,
        vm: &mut ScriptVm,
        apply: &Apply,
        scope: &mut Scope,
        _value: ScriptValue,
    ) {
        if apply.is_animate() {
            return;
        }
        let is_reload = apply.is_reload();
        if !self.seeded && !is_reload {
            self.runtime_visible = self.visible;
            self.runtime_enabled = self.enabled;
            self.runtime_invalid = self.invalid;
            self.runtime_required = self.required;
            self.runtime_controlled = self.controlled;
            self.runtime_horizontal = self.horizontal;
            self.active_options = self.build_dsl_options();
            self.active_selected_id = reconcile_radio_selected_id(
                &self.active_options,
                (!self.selected_id.is_empty()).then_some(self.selected_id.as_str()),
            );
        } else if is_reload {
            self.visible = self.runtime_visible;
            self.enabled = self.runtime_enabled;
            self.invalid = self.runtime_invalid;
            self.required = self.runtime_required;
            self.controlled = self.runtime_controlled;
            self.horizontal = self.runtime_horizontal;
            let tpl_val: ScriptValue = self.item_template.as_object().into();
            for item in &mut self.item_widgets {
                item.script_apply(vm, apply, scope, tpl_val);
            }
        } else {
            self.runtime_visible = self.visible;
            self.runtime_enabled = self.enabled;
            self.runtime_invalid = self.invalid;
            self.runtime_required = self.required;
            self.runtime_controlled = self.controlled;
            self.runtime_horizontal = self.horizontal;
            self.active_options = self.build_dsl_options();
            self.active_selected_id = reconcile_radio_selected_id(
                &self.active_options,
                (!self.selected_id.is_empty()).then_some(self.selected_id.as_str()),
            );
        }
        self.ensure_item_widgets_vm(vm);
        self.seeded = true;
    }
}

impl KitRadioGroup {
    fn build_dsl_options(&self) -> Vec<SelectOption> {
        let len = self.options.len().max(self.option_ids.len());
        let mut out = Vec::with_capacity(len);
        for idx in 0..len {
            let label = self
                .options
                .get(idx)
                .cloned()
                .or_else(|| self.option_ids.get(idx).cloned())
                .unwrap_or_default();
            let id = self
                .option_ids
                .get(idx)
                .cloned()
                .unwrap_or_else(|| label.clone());
            let enabled = !self.disabled_ids.iter().any(|d| d == &id);
            out.push(SelectOption { id, label, enabled });
        }
        out
    }

    fn ensure_item_widgets_vm(&mut self, vm: &mut ScriptVm) {
        let prev_len = self.item_widgets.len();
        let tpl_val: ScriptValue = self.item_template.as_object().into();
        while self.item_widgets.len() < self.active_options.len() {
            let w = WidgetRef::script_from_value(vm, tpl_val);
            self.item_widgets.push(w);
        }
        self.item_widgets.truncate(self.active_options.len());
        if self.item_widgets.len() != prev_len {
            let uid = self.uid;
            vm.with_cx_mut(|cx| cx.widget_tree_mark_dirty(uid));
        }
        self.sync_item_props();
    }

    fn ensure_item_widgets_cx(&mut self, cx: &mut Cx) {
        let need = self.active_options.len();
        if self.item_widgets.len() != need {
            let tpl_obj = self.item_template.as_object();
            if self.item_widgets.len() < need {
                let extra = need - self.item_widgets.len();
                let created: Vec<WidgetRef> = cx.with_vm(|vm| {
                    let tpl_val: ScriptValue = tpl_obj.into();
                    (0..extra)
                        .map(|_| WidgetRef::script_from_value(vm, tpl_val))
                        .collect()
                });
                self.item_widgets.extend(created);
            } else {
                self.item_widgets.truncate(need);
            }
            cx.widget_tree_mark_dirty(self.uid);
        }
        self.sync_item_props();
    }

    fn effective_options(&self) -> Vec<SelectOption> {
        self.active_options
            .iter()
            .map(|o| SelectOption {
                id: o.id.clone(),
                label: o.label.clone(),
                enabled: self.enabled && o.enabled,
            })
            .collect()
    }

    fn roving_stop_index(&self) -> Option<usize> {
        if !self.enabled {
            return None;
        }
        let eff = self.effective_options();
        active_radio_tab_stop_index(&eff, self.active_selected_id.as_deref(), self.focused_index)
    }

    fn sync_item_props(&mut self) {
        let stop = self.roving_stop_index();
        let total = self.active_options.len();
        let sel = self.active_selected_id.as_deref();
        for (idx, (opt, widget)) in self
            .active_options
            .iter()
            .zip(self.item_widgets.iter())
            .enumerate()
        {
            if let Some(mut item) = widget.borrow_mut::<KitRadioItem>() {
                item.index = idx;
                item.set_size = total;
                item.option_id.clear();
                item.option_id.push_str(&opt.id);
                item.label.clear();
                item.label.push_str(&opt.label);
                item.item_enabled = self.enabled && opt.enabled;
                item.checked = sel == Some(opt.id.as_str());
                item.invalid = self.invalid;
                item.is_roving_stop = stop == Some(idx);
            }
        }
    }

    pub fn options(&self) -> &[SelectOption] {
        &self.active_options
    }

    /// Echo-free option update; reconciles deleted `selected_id` to `None` without spurious `Changed`.
    pub fn set_options(&mut self, cx: &mut Cx, options: Vec<SelectOption>) {
        self.seeded = true;
        self.active_options = options;
        self.active_selected_id =
            reconcile_radio_selected_id(&self.active_options, self.active_selected_id.as_deref());
        self.selected_id = self.active_selected_id.clone().unwrap_or_default();
        if self
            .focused_index
            .is_some_and(|i| i >= self.active_options.len())
        {
            self.focused_index = None;
        }
        self.ensure_item_widgets_cx(cx);
        self.redraw(cx);
    }

    pub fn selected_id(&self) -> Option<String> {
        self.active_selected_id.clone()
    }

    pub fn selected_label(&self) -> Option<String> {
        let id = self.active_selected_id.as_deref()?;
        self.active_options
            .iter()
            .find(|o| o.id == id)
            .map(|o| o.label.clone())
    }

    /// Sets `selected_id` programmatically without echo actions; rejects disabled or unknown IDs.
    pub fn set_selected_id(&mut self, cx: &mut Cx, id: &str) -> bool {
        self.seeded = true;
        let Some((idx, opt)) = self
            .active_options
            .iter()
            .enumerate()
            .find(|(_, o)| o.id == id)
        else {
            return false;
        };
        if !opt.enabled {
            return false;
        }
        self.active_selected_id = Some(id.to_owned());
        self.selected_id = id.to_owned();
        self.focused_index = Some(idx);
        self.sync_item_props();
        self.redraw(cx);
        true
    }

    /// Echo-free rollback allowing grandfathered disabled IDs or `None` clearing.
    pub fn restore_selected_id(&mut self, cx: &mut Cx, id: Option<&str>) -> bool {
        self.seeded = true;
        match id.filter(|s| !s.is_empty()) {
            None => {
                self.active_selected_id = None;
                self.selected_id.clear();
                self.sync_item_props();
                self.redraw(cx);
                true
            }
            Some(target) => {
                if !self.active_options.iter().any(|o| o.id == target) {
                    return false;
                }
                self.active_selected_id = Some(target.to_owned());
                self.selected_id = target.to_owned();
                self.sync_item_props();
                self.redraw(cx);
                true
            }
        }
    }

    pub fn enabled(&self) -> bool {
        self.enabled
    }

    pub fn set_enabled(&mut self, cx: &mut Cx, enabled: bool) {
        self.runtime_enabled = enabled;
        if self.enabled != enabled {
            self.enabled = enabled;
            self.sync_item_props();
            self.redraw(cx);
        }
    }

    pub fn invalid(&self) -> bool {
        self.invalid
    }

    pub fn set_invalid(&mut self, cx: &mut Cx, invalid: bool) {
        self.runtime_invalid = invalid;
        if self.invalid != invalid {
            self.invalid = invalid;
            self.sync_item_props();
            self.redraw(cx);
        }
    }

    pub fn set_controlled(&mut self, controlled: bool) {
        self.runtime_controlled = controlled;
        self.controlled = controlled;
    }

    pub fn focused_item_index(&self, cx: &Cx) -> Option<usize> {
        for (idx, w) in self.item_widgets.iter().enumerate() {
            let a = w.area();
            if !a.is_empty() && cx.has_key_focus(a) {
                return Some(idx);
            }
        }
        None
    }

    pub fn focus(&mut self, cx: &mut Cx) {
        if !self.enabled {
            return;
        }
        let Some(stop_idx) = self.roving_stop_index() else {
            return;
        };
        self.focused_index = Some(stop_idx);
        self.sync_item_props();
        if let Some(w) = self.item_widgets.get(stop_idx) {
            let a = w.area();
            if !a.is_empty() {
                cx.set_key_focus_from_user(a);
                self.redraw(cx);
                return;
            }
        }
        self.pending_focus_index = Some(stop_idx);
        self.redraw(cx);
    }

    fn commit_user_index(&mut self, cx: &mut Cx, idx: usize, via_keyboard: bool) {
        let Some(opt) = self.active_options.get(idx) else {
            return;
        };
        if !self.enabled || !opt.enabled {
            return;
        }
        let next_id = opt.id.clone();
        self.focused_index = Some(idx);
        if via_keyboard {
            navigation::set_keyboard_modality(cx, true);
            if let Some(w) = self.item_widgets.get(idx) {
                if let Some(mut item) = w.borrow_mut::<KitRadioItem>() {
                    item.pointer_focus_pending = false;
                    item.focus_visible = true;
                }
                let a = w.area();
                if !a.is_empty() {
                    cx.set_key_focus_from_user(a);
                } else {
                    self.pending_focus_index = Some(idx);
                }
            }
        }
        let already_selected = self.active_selected_id.as_deref() == Some(next_id.as_str());
        if !self.controlled {
            self.active_selected_id = Some(next_id.clone());
            self.selected_id = next_id.clone();
        }
        self.sync_item_props();
        self.redraw(cx);
        if !already_selected {
            cx.widget_action(self.uid, KitRadioGroupAction::Changed(next_id));
        }
    }
}

impl Widget for KitRadioGroup {
    fn is_interactive(&self) -> bool {
        false
    }

    fn semantics(&self, _cx: &Cx, node: &mut a11y_tree::Node) {
        node.role = a11y_tree::Role::RadioGroup;
        node.name.clear();
        node.name.push_str(self.a11y_name.as_ref());
        node.states = a11y_tree::States::empty();
        node.states.set(a11y_tree::States::DISABLED, !self.enabled);
        node.states.set(a11y_tree::States::INVALID, self.invalid);
        node.states.set(a11y_tree::States::REQUIRED, self.required);
        if self.horizontal {
            node.states.insert(a11y_tree::States::HORIZONTAL);
        } else {
            node.states.insert(a11y_tree::States::VERTICAL);
        }
    }

    fn handle_event(&mut self, cx: &mut Cx, event: &Event, scope: &mut Scope) {
        if !self.visible {
            return;
        }
        self.ensure_item_widgets_cx(cx);

        if let Some(cur_idx) = self.focused_item_index(cx) {
            self.focused_index = Some(cur_idx);
            if self.enabled {
                if let Event::KeyDown(ke) = event {
                    let eff = self.effective_options();
                    let target = match ke.key_code {
                        KeyCode::ArrowDown | KeyCode::ArrowRight => {
                            cycle_enabled_radio_index(&eff, Some(cur_idx), 1)
                        }
                        KeyCode::ArrowUp | KeyCode::ArrowLeft => {
                            cycle_enabled_radio_index(&eff, Some(cur_idx), -1)
                        }
                        KeyCode::Home => eff.iter().position(|o| o.enabled),
                        KeyCode::End => eff.iter().rposition(|o| o.enabled),
                        KeyCode::Space if !ke.is_repeat => Some(cur_idx),
                        _ => None,
                    };
                    if let Some(next_idx) = target {
                        self.commit_user_index(cx, next_idx, true);
                        return;
                    }
                }
            }
        }

        let mut clicked_idx = None;
        for child in &self.item_widgets {
            let uid = child.widget_uid();
            let acts = cx.capture_actions(|cx| {
                child.handle_event(cx, event, scope);
            });
            for act in acts.filter_widget_actions_cast::<KitRadioItemClicked>(uid) {
                clicked_idx = Some(act.0);
            }
        }
        if let Some(idx) = clicked_idx {
            let via_kb = navigation::is_keyboard_modality(cx)
                && !matches!(
                    event,
                    Event::MouseDown(_) | Event::MouseUp(_) | Event::TouchUpdate(_)
                );
            self.commit_user_index(cx, idx, via_kb);
        }
    }

    fn draw_walk(&mut self, cx: &mut Cx2d, scope: &mut Scope, walk: Walk) -> DrawStep {
        self.runtime_visible = self.visible;
        if !self.visible {
            return DrawStep::done();
        }
        self.seeded = true;
        self.ensure_item_widgets_cx(cx.cx.cx);

        let flow = if self.horizontal {
            Flow::right_wrap()
        } else {
            Flow::Down
        };
        let spacing = if self.horizontal {
            RG.horizontal_gap_px as f64
        } else {
            self.layout.spacing
        };
        let layout = Layout {
            flow,
            spacing,
            clip_x: false,
            clip_y: false,
            ..self.layout
        };
        cx.begin_turtle(walk, layout);
        for item in &self.item_widgets {
            let child = item.clone();
            let cw = child.walk(cx.cx.cx);
            let _ = child.draw_walk(cx, scope, cw);
        }
        cx.end_turtle_with_area(&mut self.area);

        if let Some(idx) = self.pending_focus_index.take() {
            if let Some(w) = self.item_widgets.get(idx) {
                let a = w.area();
                if !a.is_empty() {
                    cx.cx.cx.set_key_focus_from_user(a);
                }
            }
        }
        DrawStep::done()
    }

    fn set_disabled(&mut self, cx: &mut Cx, disabled: bool) {
        self.set_enabled(cx, !disabled);
    }

    fn disabled(&self, _cx: &Cx) -> bool {
        !self.enabled
    }
}

impl KitRadioGroupRef {
    pub fn changed(&self, actions: &Actions) -> Option<String> {
        let uid = self.borrow()?.uid;
        for action in actions.filter_widget_actions_cast::<KitRadioGroupAction>(uid) {
            if let KitRadioGroupAction::Changed(id) = action {
                return Some(id);
            }
        }
        None
    }

    pub fn selected_id(&self) -> Option<String> {
        self.borrow().and_then(|inner| inner.selected_id())
    }

    pub fn selected_label(&self) -> Option<String> {
        self.borrow().and_then(|inner| inner.selected_label())
    }

    pub fn set_selected_id(&self, cx: &mut Cx, id: &str) -> bool {
        self.borrow_mut()
            .is_some_and(|mut inner| inner.set_selected_id(cx, id))
    }

    pub fn restore_selected_id(&self, cx: &mut Cx, id: Option<&str>) -> bool {
        self.borrow_mut()
            .is_some_and(|mut inner| inner.restore_selected_id(cx, id))
    }

    pub fn set_options(&self, cx: &mut Cx, options: Vec<SelectOption>) {
        if let Some(mut inner) = self.borrow_mut() {
            inner.set_options(cx, options);
        }
    }

    pub fn enabled(&self) -> bool {
        self.borrow().is_some_and(|inner| inner.enabled())
    }

    pub fn set_enabled(&self, cx: &mut Cx, enabled: bool) {
        if let Some(mut inner) = self.borrow_mut() {
            inner.set_enabled(cx, enabled);
        }
    }

    pub fn invalid(&self) -> bool {
        self.borrow().is_some_and(|inner| inner.invalid())
    }

    pub fn set_invalid(&self, cx: &mut Cx, invalid: bool) {
        if let Some(mut inner) = self.borrow_mut() {
            inner.set_invalid(cx, invalid);
        }
    }

    pub fn set_controlled(&self, controlled: bool) {
        if let Some(mut inner) = self.borrow_mut() {
            inner.set_controlled(controlled);
        }
    }

    pub fn focus(&self, cx: &mut Cx) {
        if let Some(mut inner) = self.borrow_mut() {
            inner.focus(cx);
        }
    }

    pub fn focused(&self, cx: &Cx) -> bool {
        self.borrow()
            .is_some_and(|inner| inner.focused_item_index(cx).is_some())
    }
}
