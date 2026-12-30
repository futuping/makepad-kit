//! Single-selection combobox (`KitSelect` `32px` and `KitSelectSm` `28px`)
//! aligned with shadcn/ui Base Select and hosted by the window's `KitHost`.
//!
//! Tracks selection by stable option ID rather than positional index so
//! reordering options preserves the chosen value, blocks disabled options from
//! user commits while still allowing programmatic rollback to grandfathered
//! disabled IDs, truncates long labels cleanly before the chevron, cancels on
//! `Escape` while returning focus to the trigger, preserves runtime state across
//! theme reloads, and skips disabled triggers during `Tab` / `Shift+Tab`.
use crate::{
    components::host::{KitHost, SelectMenuRequest},
    makepad_widgets::{makepad_draw::nav::NavRole, *},
};
pub use makepad_kit_model::{
    can_commit_select_option, resolve_selected_option, SelectMetrics, SelectOption, SelectSize,
};
use std::{cell::Cell, rc::Rc};

const SM: SelectMetrics = SelectSize::Small.metrics();
const MD: SelectMetrics = SelectSize::Default.metrics();

#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub enum KitSelectAction {
    #[default]
    None,
    Changed(String),
    Opened,
    Dismissed,
}

script_mod! {
    use mod.prelude.widgets_internal.*
    use mod.widgets.*
    let p = mod.kit.palette

    mod.kit.DrawKitSelectBase = #(DrawKitSelect::script_component(vm))
    set_type_default() do #(DrawKitSelect::script_shader(vm)){
        ..mod.draw.DrawQuad
    }

    mod.kit.KitSelectBase = #(KitSelect::register_widget(vm))
    mod.kit.KitSelect = set_type_default() do mod.kit.KitSelectBase{
        width: 200
        height: #(MD.height as f64)
        flow: Right
        spacing: #(MD.gap_px as f64)
        align: Align{x: 0.0 y: 0.5}
        padding: Inset{
            left: #(MD.padding_left as f64 + 1.0)
            right: #(MD.padding_right as f64 + MD.chevron_px as f64 + MD.gap_px as f64)
            top: 0.0
            bottom: 0.0
        }
        clip_x: false
        clip_y: false
        enabled: true
        invalid: false
        controlled: false
        options: []
        option_ids: []
        disabled_ids: []
        selected_id: ""
        placeholder: "Select an option"
        placeholder_color: p.muted

        draw_text +: {
            ink_centered: false
            color_dither: 0.0
            color: p.foreground
            max_lines: 1
            text_overflow: TextOverflow.Ellipsis
            text_style: mod.kit.regular{
                font_size: #(MD.font_px * 0.75)
                line_spacing: 1.0
            }
        }

        draw_chrome +: {
            radius: #(MD.radius as f32)
            bg_color: uniform(p.input_bg)
            disabled_bg: uniform(p.input_disabled_bg)
            stroke_color: uniform(p.input_stroke)
            focus_stroke: uniform(p.ring)
            halo_color: uniform(p.halo)
            invalid_stroke: uniform(p.invalid_stroke)
            invalid_halo: uniform(p.destructive_ring)
            chevron_color: uniform(p.muted)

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
                let r = min(self.radius, min(hi.x - lo.x, hi.y - lo.y) * 0.5)
                let d = abs(q - (lo + hi) * 0.5) - (hi - lo) * 0.5 + vec2(r)

                let dist = length(max(d, vec2(0.0))) + min(max(d.x, d.y), 0.0) - r
                let derivative = 1.0 / max(length(dFdx(q)), 0.001)
                let aa = if abs(derivative - dpi) < 0.001 { dpi } else { derivative }

                let outside = clamp(0.5 - dist * aa, 0.0, 1.0)
                let inside = clamp(0.5 - (dist + 1.0) * aa, 0.0, 1.0)
                let halo = clamp(0.5 - (dist - 3.0) * aa, 0.0, 1.0) - outside

                // Official shadcn/ui Base SelectTrigger: `focus-visible:border-ring focus-visible:ring-3 focus-visible:ring-ring/50`
                // and `dark:bg-input/30 dark:hover:bg-input/50`.
                let active_focus = self.focus
                let hover_bg = mix(
                    self.bg_color,
                    vec4(1.0, 1.0, 1.0, 0.075),
                    self.hover * step(0.01, self.bg_color.a) * (1.0 - self.disabled)
                )
                let fill = mix(hover_bg, self.disabled_bg, self.disabled)
                let stroke = mix(
                    mix(self.stroke_color, self.focus_stroke, active_focus),
                    self.invalid_stroke,
                    self.invalid
                )
                let ring = mix(self.halo_color, self.invalid_halo, self.invalid)
                let show_ring = max(active_focus, self.invalid * (1.0 - self.disabled))

                let base = Pal.premul(fill) * inside
                    + Pal.premul(stroke) * (outside - inside)
                    + Pal.premul(ring) * halo * show_ring

                // Trailing 16px Lucide chevron-down centered 16px from the right border.
                let s = Sdf2d.viewport(q)
                let cx = hi.x - 16.0
                let cy = (lo.y + hi.y) * 0.5
                s.move_to(cx - 4.0, cy - 1.8)
                s.line_to(cx, cy + 2.2)
                s.line_to(cx + 4.0, cy - 1.8)
                s.stroke(self.chevron_color, 1.5)
                let chev = s.result * outside

                let combined = chev + base * (1.0 - chev.a)
                return combined * (1.0 - 0.5 * self.disabled)
            }
        }
    }

    mod.kit.KitSelectSm = mod.kit.KitSelect{
        height: #(SM.height as f64)
        padding: Inset{
            left: #(SM.padding_left as f64 + 1.0)
            right: #(SM.padding_right as f64 + SM.chevron_px as f64 + SM.gap_px as f64)
            top: 0.0
            bottom: 0.0
        }
        draw_text +: {
            text_style: mod.kit.regular{
                font_size: #(SM.font_px * 0.75)
                line_spacing: 1.0
            }
        }
        draw_chrome +: {
            radius: #(SM.radius as f32)
        }
    }
}

#[derive(Script, ScriptHook)]
#[repr(C)]
pub struct DrawKitSelect {
    #[deref]
    draw_super: DrawQuad,
    #[live(10.0)]
    radius: f32,
    #[live]
    hover: f32,
    #[live]
    focus: f32,
    #[live]
    expanded: f32,
    #[live]
    disabled: f32,
    #[live]
    invalid: f32,
}

#[derive(Script, Widget)]
pub struct KitSelect {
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
    draw_chrome: DrawKitSelect,
    #[live]
    draw_text: DrawText,

    #[live(true)]
    #[visible]
    pub visible: bool,
    #[live(true)]
    pub enabled: bool,
    #[live(false)]
    pub invalid: bool,
    #[live(false)]
    pub controlled: bool,
    #[live]
    pub options: Vec<String>,
    #[live]
    pub option_ids: Vec<String>,
    #[live]
    pub disabled_ids: Vec<String>,
    #[live]
    pub selected_id: String,
    #[live]
    pub placeholder: String,
    #[live]
    placeholder_color: Vec4f,
    #[live]
    pub a11y_name: ArcStringMut,

    #[rust]
    seeded: bool,
    #[rust]
    runtime_visible: bool,
    #[rust]
    runtime_enabled: bool,
    #[rust]
    runtime_invalid: bool,
    #[rust]
    runtime_controlled: bool,
    #[rust]
    hovered: bool,
    #[rust]
    pointer_focus_pending: bool,
    #[rust]
    focus_visible: bool,
    #[rust]
    active_options: Vec<SelectOption>,
    #[rust]
    active_selected_id: String,
    #[rust]
    value_ink: Option<Vec4f>,
    #[rust]
    alive_token: Option<Rc<Cell<bool>>>,
}

impl Drop for KitSelect {
    fn drop(&mut self) {
        if let Some(tok) = &self.alive_token {
            tok.set(false);
        }
    }
}

impl ScriptHook for KitSelect {
    fn on_after_new(&mut self, _vm: &mut ScriptVm) {
        self.alive_token = Some(Rc::new(Cell::new(true)));
    }

    fn on_before_apply(
        &mut self,
        _vm: &mut ScriptVm,
        apply: &Apply,
        _scope: &mut Scope,
        _value: ScriptValue,
    ) {
        if apply.is_reload() && self.seeded {
            self.runtime_visible = self.visible;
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
        self.value_ink = Some(self.draw_text.color);
        if !self.seeded && !apply.is_reload() {
            self.seeded = true;
            self.runtime_visible = self.visible;
            self.active_options = self.build_script_options();
            self.active_selected_id = self.selected_id.clone();
            self.runtime_enabled = self.enabled;
            self.runtime_invalid = self.invalid;
            self.runtime_controlled = self.controlled;
        } else if apply.is_reload() {
            self.visible = self.runtime_visible;
            self.selected_id = self.active_selected_id.clone();
            self.enabled = self.runtime_enabled;
            self.invalid = self.runtime_invalid;
            self.controlled = self.runtime_controlled;
        } else {
            self.runtime_visible = self.visible;
            self.selected_id = self.active_selected_id.clone();
            self.runtime_enabled = self.enabled;
            self.runtime_invalid = self.invalid;
            self.runtime_controlled = self.controlled;
        }
        if !self.enabled {
            vm.with_cx_mut(|cx| {
                if !self.area.is_empty() && cx.has_key_focus(self.area) {
                    cx.set_key_focus(Area::Empty);
                }
            });
        }
    }
}

impl KitSelect {
    fn build_script_options(&self) -> Vec<SelectOption> {
        self.options
            .iter()
            .enumerate()
            .map(|(i, label)| {
                let id = self
                    .option_ids
                    .get(i)
                    .filter(|s| !s.is_empty())
                    .cloned()
                    .unwrap_or_else(|| label.clone());
                let enabled = !self.disabled_ids.iter().any(|d| d == &id);
                SelectOption {
                    id,
                    label: label.clone(),
                    enabled,
                }
            })
            .collect()
    }

    pub fn enabled(&self) -> bool {
        self.enabled
    }

    pub fn set_enabled(&mut self, cx: &mut Cx, enabled: bool) {
        self.runtime_enabled = enabled;
        if self.enabled != enabled {
            self.enabled = enabled;
            if let Some(tok) = &self.alive_token {
                tok.set(self.visible && enabled);
            }
            if !enabled {
                if self.hovered {
                    self.hovered = false;
                    cx.set_cursor(MouseCursor::Default);
                }
                if !self.area.is_empty() && cx.has_key_focus(self.area) {
                    cx.set_key_focus(Area::Empty);
                }
                KitHost::close_select_menu(cx, Some(self.uid), false, false);
            }
            self.draw_chrome.redraw(cx);
        }
    }

    pub fn invalid(&self) -> bool {
        self.invalid
    }

    pub fn set_invalid(&mut self, cx: &mut Cx, invalid: bool) {
        self.runtime_invalid = invalid;
        if self.invalid != invalid {
            self.invalid = invalid;
            self.draw_chrome.redraw(cx);
        }
    }

    pub fn set_controlled(&mut self, controlled: bool) {
        self.runtime_controlled = controlled;
        self.controlled = controlled;
    }

    pub fn options(&self) -> &[SelectOption] {
        &self.active_options
    }

    /// Replaces the option list (including arbitrary reordering) while preserving
    /// `selected_id` by its stable ID without emitting echo actions. If the previous
    /// ID is no longer present in `options`, clears the selection cleanly.
    pub fn set_options(&mut self, cx: &mut Cx, options: Vec<SelectOption>) {
        self.active_options = options;
        if !self.active_selected_id.is_empty()
            && resolve_selected_option(&self.active_options, &self.active_selected_id).is_none()
        {
            self.active_selected_id.clear();
            self.selected_id.clear();
        }
        if self.active_options.is_empty() {
            KitHost::close_select_menu(cx, Some(self.uid), false, false);
        } else if KitHost::is_select_menu_open(cx, self.uid) {
            KitHost::sync_select_menu_anchor(
                cx,
                self.uid,
                self.area,
                KitHost::resolved_area_rect(cx, self.area),
                &self.active_options,
                &self.active_selected_id,
            );
        }
        self.draw_chrome.redraw(cx);
    }

    pub fn selected_id(&self) -> Option<&str> {
        resolve_selected_option(&self.active_options, &self.active_selected_id)
            .map(|(_, opt)| opt.id.as_str())
    }

    pub fn selected_label(&self) -> Option<&str> {
        resolve_selected_option(&self.active_options, &self.active_selected_id)
            .map(|(_, opt)| opt.label.as_str())
    }

    /// Programmatically sets `selected_id` without emitting echo actions.
    /// Accepts `""` (clear selection) or any enabled option ID in `options`.
    /// Returns `false` if `id` is unknown or disabled (use [`Self::restore_selected_id`]
    /// when rolling back to a grandfathered disabled business value).
    pub fn set_selected_id(&mut self, cx: &mut Cx, id: &str) -> bool {
        if !id.is_empty() && !can_commit_select_option(&self.active_options, id) {
            return false;
        }
        self.apply_selected_id_no_echo(cx, id);
        true
    }

    /// Restores a saved `selected_id` without emitting echo actions, accepting `""`
    /// or any existing option ID in `options` — including grandfathered disabled
    /// options so form Cancel/Reset can always restore the committed business value.
    pub fn restore_selected_id(&mut self, cx: &mut Cx, id: &str) -> bool {
        if !id.is_empty() && resolve_selected_option(&self.active_options, id).is_none() {
            return false;
        }
        self.apply_selected_id_no_echo(cx, id);
        true
    }

    fn apply_selected_id_no_echo(&mut self, cx: &mut Cx, id: &str) {
        if self.active_selected_id != id {
            self.active_selected_id.clear();
            self.active_selected_id.push_str(id);
            self.selected_id = self.active_selected_id.clone();
            if KitHost::is_select_menu_open(cx, self.uid) {
                KitHost::sync_select_menu_anchor(
                    cx,
                    self.uid,
                    self.area,
                    KitHost::resolved_area_rect(cx, self.area),
                    &self.active_options,
                    &self.active_selected_id,
                );
            }
            self.draw_chrome.redraw(cx);
        }
    }

    pub fn is_open(&self, cx: &Cx) -> bool {
        KitHost::is_select_menu_open(cx, self.uid)
    }

    pub fn open(&mut self, cx: &mut Cx) {
        self.open_internal(cx, false);
    }

    fn open_internal(&mut self, cx: &mut Cx, opened_by_pointer_press: bool) {
        if !self.enabled || !self.visible || self.active_options.is_empty() {
            return;
        }
        if !self.area.is_empty() {
            cx.set_key_focus(self.area);
        }
        let owner_alive = self
            .alive_token
            .get_or_insert_with(|| Rc::new(Cell::new(true)))
            .clone();
        owner_alive.set(self.visible && self.enabled);
        let anchor_rect =
            KitHost::resolved_area_rect(cx, self.area).unwrap_or_else(|| self.area.rect(cx));
        KitHost::open_select_menu(
            cx,
            SelectMenuRequest {
                owner_uid: self.uid,
                owner_alive: Some(Rc::downgrade(&owner_alive)),
                trigger_area: self.area,
                anchor_rect,
                options: self.active_options.clone(),
                selected_id: self.active_selected_id.clone(),
                highlighted: None,
                scroll_y: 0.0,
                opened_by_pointer_press,
            },
        );
        cx.widget_action(self.uid, KitSelectAction::Opened);
        self.draw_chrome.redraw(cx);
    }

    pub fn close(&mut self, cx: &mut Cx) {
        if self.is_open(cx) {
            KitHost::close_select_menu(cx, Some(self.uid), true, true);
            self.draw_chrome.redraw(cx);
        }
    }

    pub fn focus(&self, cx: &mut Cx) {
        if self.enabled && !self.area.is_empty() {
            cx.set_key_focus(self.area);
        }
    }

    pub fn changed(&self, actions: &Actions) -> Option<String> {
        actions
            .find_widget_action(self.uid)
            .and_then(|wa| match wa.cast::<KitSelectAction>() {
                KitSelectAction::Changed(id) => Some(id),
                _ => None,
            })
    }

    pub fn dismissed(&self, actions: &Actions) -> bool {
        actions
            .find_widget_action(self.uid)
            .is_some_and(|wa| matches!(wa.cast::<KitSelectAction>(), KitSelectAction::Dismissed))
    }

    pub(crate) fn commit_from_host(&mut self, cx: &mut Cx, id: &str) {
        if !self.enabled || !can_commit_select_option(&self.active_options, id) {
            return;
        }
        let changed = self.active_selected_id != id;
        if !self.controlled && changed {
            self.active_selected_id.clear();
            self.active_selected_id.push_str(id);
            self.selected_id = self.active_selected_id.clone();
        }
        self.draw_chrome.redraw(cx);
        if changed {
            cx.widget_action(self.uid, KitSelectAction::Changed(id.to_owned()));
        }
    }

    fn accessible_label(&self) -> &str {
        let explicit = self.a11y_name.as_ref().trim();
        if !explicit.is_empty() {
            explicit
        } else if !self.placeholder.is_empty() {
            self.placeholder.as_str()
        } else {
            "Select"
        }
    }
}

impl Widget for KitSelect {
    fn is_interactive(&self) -> bool {
        self.enabled
    }

    fn semantics(&self, cx: &Cx, node: &mut a11y_tree::Node) {
        use a11y_tree::{Actions, Role, States};
        node.role = Role::ComboBox;
        makepad_platform::a11y::set_string(&mut node.name, self.accessible_label());
        makepad_platform::a11y::set_string(&mut node.placeholder, &self.placeholder);
        if let Some(label) = self.selected_label() {
            makepad_platform::a11y::set_string(&mut node.value, label);
        }
        let open = self.is_open(cx);
        node.states.insert(States::HAS_POPUP);
        node.states.set(States::EXPANDED, open);
        node.states.set(States::COLLAPSED, !open);
        node.states.set(States::DISABLED, !self.enabled);
        node.states.set(States::INVALID, self.invalid);
        if self.enabled {
            node.states.insert(States::FOCUSABLE);
            node.actions = Actions::FOCUS | Actions::PRESS | Actions::EXPAND | Actions::COLLAPSE;
        }
    }

    fn handle_action(
        &mut self,
        cx: &mut Cx,
        action: &a11y_tree::ActionRequest,
        _scope: &mut Scope,
    ) -> a11y_tree::ActionResult {
        use a11y_tree::{ActionArg, ActionResult, Actions as A};
        if !self.enabled {
            return ActionResult::Disabled;
        }
        match action.action {
            A::FOCUS => {
                crate::navigation::set_keyboard_modality(cx, true);
                self.pointer_focus_pending = false;
                self.focus_visible = true;
                self.focus(cx);
                self.draw_chrome.redraw(cx);
                ActionResult::Handled
            }
            A::PRESS | A::EXPAND => {
                self.open(cx);
                ActionResult::Handled
            }
            A::COLLAPSE => {
                self.close(cx);
                ActionResult::Handled
            }
            A::SELECT | A::SET_VALUE => {
                let ActionArg::Text(target) = &action.arg else {
                    return ActionResult::Unsupported;
                };
                let matched = self
                    .active_options
                    .iter()
                    .find(|o| o.id == *target || o.label == *target)
                    .map(|o| (o.id.clone(), o.enabled));
                match matched {
                    Some((id, true)) => {
                        self.commit_from_host(cx, &id);
                        ActionResult::Handled
                    }
                    Some((_, false)) => ActionResult::Disabled,
                    None => ActionResult::Unsupported,
                }
            }
            _ => ActionResult::Unhandled,
        }
    }

    fn handle_event(&mut self, cx: &mut Cx, event: &Event, _scope: &mut Scope) {
        if !self.visible {
            return;
        }

        if let Event::KeyFocus(kf) = event {
            if kf.focus == self.area {
                let from_pointer = std::mem::take(&mut self.pointer_focus_pending);
                self.focus_visible = !from_pointer && crate::navigation::is_keyboard_modality(cx);
                self.draw_chrome.redraw(cx);
            } else if kf.prev == self.area {
                self.pointer_focus_pending = false;
                self.focus_visible = false;
                self.draw_chrome.redraw(cx);
            }
        }

        if !self.enabled {
            if !self.area.is_empty() && cx.has_key_focus(self.area) {
                cx.set_key_focus(Area::Empty);
            }
            return;
        }

        if !self.is_open(cx)
            && !KitHost::menu_just_closed_for(cx, self.uid)
            && cx.has_key_focus(self.area)
        {
            if let Event::KeyDown(key) = event {
                if !key.is_repeat
                    && matches!(
                        key.key_code,
                        KeyCode::Space
                            | KeyCode::ReturnKey
                            | KeyCode::NumpadEnter
                            | KeyCode::ArrowDown
                            | KeyCode::ArrowUp
                    )
                {
                    self.open(cx);
                    return;
                }
            }
        }

        match event.hits(cx, self.area) {
            Hit::FingerHoverIn(_) | Hit::FingerHoverOver(_) => {
                if !self.hovered {
                    self.hovered = true;
                    self.draw_chrome.redraw(cx);
                }
                cx.set_cursor(MouseCursor::Hand);
            }
            Hit::FingerHoverOut(_) => {
                if self.hovered {
                    self.hovered = false;
                    self.draw_chrome.redraw(cx);
                }
            }
            Hit::FingerDown(fe) if fe.is_primary_hit() => {
                self.pointer_focus_pending = !cx.has_key_focus(self.area);
                self.focus_visible = false;
                self.focus(cx);
                if self.is_open(cx) {
                    self.close(cx);
                } else {
                    self.open_internal(cx, true);
                }
            }
            _ => {}
        }
    }

    fn draw_walk(&mut self, cx: &mut Cx2d, _scope: &mut Scope, walk: Walk) -> DrawStep {
        if !self.visible {
            if let Some(tok) = &self.alive_token {
                tok.set(false);
            }
            return DrawStep::done();
        }
        if let Some(tok) = &self.alive_token {
            tok.set(self.enabled);
        }

        let focused = self.enabled && self.focus_visible && cx.has_key_focus(self.area);
        let open = self.is_open(cx.cx);
        self.draw_chrome.hover = if self.hovered && self.enabled {
            1.0
        } else {
            0.0
        };
        self.draw_chrome.focus = if focused { 1.0 } else { 0.0 };
        self.draw_chrome.expanded = if open { 1.0 } else { 0.0 };
        self.draw_chrome.disabled = if self.enabled { 0.0 } else { 1.0 };
        self.draw_chrome.invalid = if self.invalid { 1.0 } else { 0.0 };

        let chrome_layout = Layout {
            clip_x: false,
            clip_y: false,
            ..self.layout
        };
        self.draw_chrome.begin(cx, walk, chrome_layout);

        let val_ink = self.value_ink.unwrap_or(self.draw_text.color);
        let muted_ink = self.placeholder_color;
        let dim = if self.enabled { 1.0 } else { 0.5 };
        let inner_rect = cx.turtle().inner_rect();
        let text_col_w = inner_rect.size.x.max(1.0);
        let slot_h = inner_rect.size.y.max(1.0);

        let (display_text, ink) = if let Some(label) = self.selected_label() {
            (
                label.to_owned(),
                Vec4f {
                    x: val_ink.x,
                    y: val_ink.y,
                    z: val_ink.z,
                    w: val_ink.w * dim,
                },
            )
        } else {
            (
                self.placeholder.clone(),
                Vec4f {
                    x: muted_ink.x,
                    y: muted_ink.y,
                    z: muted_ink.z,
                    w: muted_ink.w * dim,
                },
            )
        };
        self.draw_text.color = ink;
        let laid = self.draw_text.layout(
            cx.cx.cx,
            0.0,
            0.0,
            Some((text_col_w as f32) / self.draw_text.font_scale.max(0.0001)),
            false,
            Align::default(),
            &display_text,
        );
        let text_h = (laid.size_in_lpxs.height * self.draw_text.font_scale) as f64;
        let y_off = ((slot_h - text_h) * 0.5).max(0.0);

        // Inner sub-turtle constrained to the padded label slot before the chevron so
        // single-line ellipsis & clipping stop strictly before the chevron column
        // without clipping the outer 3px focus halo.
        cx.begin_turtle(
            Walk::fixed(text_col_w, slot_h),
            Layout {
                padding: Inset {
                    top: y_off,
                    ..Inset::default()
                },
                clip_x: true,
                clip_y: true,
                ..Layout::default()
            },
        );
        self.draw_text.draw_walk_laidout(cx, Walk::fit(), &laid);
        cx.end_turtle();
        self.draw_text.color = val_ink;

        self.draw_chrome.end(cx);
        self.area = self.draw_chrome.area();

        if self.enabled {
            cx.add_nav_stop(self.area, NavRole::DropDown, Inset::default());
        }

        if open {
            // Only refresh `trigger_area` + options during `draw_walk`; parent `Align`
            // containers have not called `end_turtle()` yet, so `KitHost` resolves the
            // final post-`end_turtle` screen rect after the frame finishes.
            KitHost::sync_select_menu_anchor(
                cx.cx,
                self.uid,
                self.area,
                None,
                &self.active_options,
                &self.active_selected_id,
            );
        }

        DrawStep::done()
    }
}

impl KitSelectRef {
    pub fn enabled(&self) -> bool {
        self.borrow().is_some_and(|s| s.enabled())
    }

    pub fn set_enabled(&self, cx: &mut Cx, enabled: bool) {
        if let Some(mut s) = self.borrow_mut() {
            s.set_enabled(cx, enabled);
        }
    }

    pub fn invalid(&self) -> bool {
        self.borrow().is_some_and(|s| s.invalid())
    }

    pub fn set_invalid(&self, cx: &mut Cx, invalid: bool) {
        if let Some(mut s) = self.borrow_mut() {
            s.set_invalid(cx, invalid);
        }
    }

    pub fn set_controlled(&self, controlled: bool) {
        if let Some(mut s) = self.borrow_mut() {
            s.set_controlled(controlled);
        }
    }

    pub fn options(&self) -> Vec<SelectOption> {
        self.borrow()
            .map_or_else(Vec::new, |s| s.options().to_vec())
    }

    pub fn set_options(&self, cx: &mut Cx, options: Vec<SelectOption>) {
        if let Some(mut s) = self.borrow_mut() {
            s.set_options(cx, options);
        }
    }

    pub fn selected_id(&self) -> Option<String> {
        self.borrow()
            .and_then(|s| s.selected_id().map(str::to_owned))
    }

    pub fn selected_label(&self) -> Option<String> {
        self.borrow()
            .and_then(|s| s.selected_label().map(str::to_owned))
    }

    pub fn set_selected_id(&self, cx: &mut Cx, id: &str) -> bool {
        self.borrow_mut()
            .is_some_and(|mut s| s.set_selected_id(cx, id))
    }

    pub fn restore_selected_id(&self, cx: &mut Cx, id: &str) -> bool {
        self.borrow_mut()
            .is_some_and(|mut s| s.restore_selected_id(cx, id))
    }

    pub fn is_open(&self, cx: &Cx) -> bool {
        self.borrow().is_some_and(|s| s.is_open(cx))
    }

    pub fn open(&self, cx: &mut Cx) {
        if let Some(mut s) = self.borrow_mut() {
            s.open(cx);
        }
    }

    pub fn close(&self, cx: &mut Cx) {
        if let Some(mut s) = self.borrow_mut() {
            s.close(cx);
        }
    }

    pub fn focus(&self, cx: &mut Cx) {
        if let Some(s) = self.borrow() {
            s.focus(cx);
        }
    }

    pub fn changed(&self, actions: &Actions) -> Option<String> {
        self.borrow().and_then(|s| s.changed(actions))
    }

    pub fn dismissed(&self, actions: &Actions) -> bool {
        self.borrow().is_some_and(|s| s.dismissed(actions))
    }
}
