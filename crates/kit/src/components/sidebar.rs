//! Collapsible navigation sidebar (`K-029 KitSidebar`, `features = ["workbench"]`)
//! aligned with `shadcn/ui` Base (`base-nova` `224px` expanded navigation & `48px` icon rail).
//!
//! Manages collapsible groups and stable navigation keys, preserves `selected_id` across group
//! collapse, rail collapse, and Light/Dark theme reloads, exposes full accessible names and
//! `KitHost` icon tooltips in collapsed rail mode, supports roving `ArrowUp`/`ArrowDown`
//! navigation, and falls back deterministically when the selected item is removed.
use crate::{
    components::host::{KitHost, TooltipRequest},
    makepad_widgets::*,
    navigation,
};
pub use makepad_kit_model::{
    SidebarGroup, SidebarItem, SidebarMetrics, SidebarRow, SidebarState, TooltipPlacement,
    WorkbenchIcon,
};
use std::{cell::Cell, rc::Rc};

const MD: SidebarMetrics = SidebarMetrics::DEFAULT;

#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub enum KitSidebarAction {
    #[default]
    None,
    Selected(String),
    CollapsedChanged(bool),
    GroupToggled {
        group_id: String,
        collapsed: bool,
    },
}

#[derive(Clone, Debug, Default)]
enum KitSidebarRowEvent {
    #[default]
    None,
    ToggleGroup(String),
    SelectItem(String, bool),
    StepArrow(String, isize),
}

script_mod! {
    use mod.prelude.widgets_internal.*
    use mod.widgets.*
    let p = mod.kit.palette

    mod.kit.DrawKitSidebarPanelBase = #(DrawKitSidebarPanel::script_component(vm))
    set_type_default() do #(DrawKitSidebarPanel::script_shader(vm)){
        ..mod.draw.DrawQuad
    }

    mod.kit.DrawKitSidebarRowBase = #(DrawKitSidebarRow::script_component(vm))
    set_type_default() do #(DrawKitSidebarRow::script_shader(vm)){
        ..mod.draw.DrawQuad
    }

    mod.kit.KitSidebarRowWidgetBase = #(KitSidebarRowWidget::register_widget(vm))
    mod.kit.KitSidebarRowWidget = set_type_default() do mod.kit.KitSidebarRowWidgetBase{
        width: Fill
        height: #(MD.item_height_px as f64)
        padding: Inset{
            left: #(MD.item_pad_x_px as f64)
            right: #(MD.item_pad_x_px as f64)
            top: 0.0
            bottom: 0.0
        }
        flow: Right
        align: Align{ x: 0.0 y: 0.5 }
        spacing: #(MD.item_gap_px as f64)
        clip_x: false
        clip_y: false

        fg_color: p.foreground
        muted_color: p.muted

        icon_folder: mod.kit.KitIcon{ draw_icon +: { svg: mod.kit.icons.folder } }
        icon_file: mod.kit.KitIcon{ draw_icon +: { svg: mod.kit.icons.file } }
        icon_search: mod.kit.KitIcon{ draw_icon +: { svg: mod.kit.icons.search } }
        icon_settings: mod.kit.KitIcon{ draw_icon +: { svg: mod.kit.icons.settings } }
        icon_info: mod.kit.KitIcon{ draw_icon +: { svg: mod.kit.icons.info } }
        icon_chev_down: mod.kit.KitIconSm{ draw_icon +: { svg: mod.kit.icons.chevron_down color: p.muted } }
        icon_chev_right: mod.kit.KitIconSm{ draw_icon +: { svg: mod.kit.icons.chevron_right color: p.muted } }

        draw_group_text +: {
            color: p.muted
            text_style: mod.kit.medium{
                font_size: #(12.0 * 0.75)
                line_spacing: 1.0
            }
        }

        draw_item_text +: {
            color: p.foreground
            text_style: mod.kit.medium{
                font_size: #(MD.font_px * 0.75)
                line_spacing: 1.0
            }
        }

        draw_badge_text +: {
            color: p.muted
            text_style: mod.kit.medium{
                font_size: #(11.5 * 0.75)
                line_spacing: 1.0
            }
        }

        draw_bg +: {
            border_radius: #(MD.item_radius_px as f64)
            selected_fill: uniform(p.secondary)
            hover_fill: uniform(p.ghost_hover)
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

                let fill_alpha = max(self.selected, self.hover * (1.0 - self.disabled))
                let fill_col = mix(self.hover_fill, self.selected_fill, self.selected)
                let base = Pal.premul(fill_col) * inside * fill_alpha
                let ring = Pal.premul(self.halo_color) * halo * self.focus
                    + Pal.premul(self.focus_stroke) * (outside - inside) * self.focus
                return (base + ring) * (1.0 - 0.5 * self.disabled)
            }
        }
    }

    mod.kit.KitSidebarBase = #(KitSidebar::register_widget(vm))
    mod.kit.KitSidebar = set_type_default() do mod.kit.KitSidebarBase{
        width: #(MD.expanded_width_px as f64)
        height: Fit
        padding: Inset{
            left: #(MD.pad_px as f64)
            right: #(MD.pad_px as f64)
            top: #(MD.pad_px as f64)
            bottom: #(MD.pad_px as f64)
        }
        flow: Down
        spacing: 2.0
        clip_x: false
        clip_y: false
        visible: true
        enabled: true
        controlled: false
        collapsed: false
        header_title: "Workspace"
        a11y_name: "Sidebar navigation"

        header_color: p.foreground
        row_template: mod.kit.KitSidebarRowWidget{}

        collapse_btn: mod.kit.KitIconButtonGhost{
            width: 28.0
            height: 28.0
            draw_bg +: { border_radius: 7.0 }
            a11y_name: "Toggle sidebar"
            draw_icon +: {
                svg: mod.kit.icons.panel_left
            }
        }

        draw_header +: {
            color: p.foreground
            text_style: mod.kit.semibold{
                font_size: #(13.5 * 0.75)
                line_spacing: 1.0
            }
        }

        draw_panel +: {
            border_radius: 10.0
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
pub struct DrawKitSidebarPanel {
    #[deref]
    draw_super: DrawQuad,
    #[live(10.0)]
    pub border_radius: f32,
}

#[derive(Script, ScriptHook)]
#[repr(C)]
pub struct DrawKitSidebarRow {
    #[deref]
    draw_super: DrawQuad,
    #[live(8.0)]
    pub border_radius: f32,
    #[live]
    pub selected: f32,
    #[live]
    pub hover: f32,
    #[live]
    pub focus: f32,
    #[live]
    pub disabled: f32,
}

#[derive(Script, ScriptHook, Widget)]
pub struct KitSidebarRowWidget {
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
    #[live]
    draw_bg: DrawKitSidebarRow,
    #[live]
    draw_group_text: DrawText,
    #[live]
    draw_item_text: DrawText,
    #[live]
    draw_badge_text: DrawText,
    #[live]
    fg_color: Vec4f,
    #[live]
    muted_color: Vec4f,

    #[live]
    icon_folder: WidgetRef,
    #[live]
    icon_file: WidgetRef,
    #[live]
    icon_search: WidgetRef,
    #[live]
    icon_settings: WidgetRef,
    #[live]
    icon_info: WidgetRef,
    #[live]
    icon_chev_down: WidgetRef,
    #[live]
    icon_chev_right: WidgetRef,

    #[rust]
    visible_flag: bool,
    #[rust]
    row: Option<SidebarRow>,
    #[rust]
    hovered: bool,
    #[rust]
    focus_visible: bool,
    #[rust]
    pointer_focus_pending: bool,
    #[rust]
    alive_token: Option<Rc<Cell<bool>>>,
}

impl Drop for KitSidebarRowWidget {
    fn drop(&mut self) {
        if let Some(tok) = &self.alive_token {
            tok.set(false);
        }
    }
}

impl KitSidebarRowWidget {
    fn configure(&mut self, row: SidebarRow) {
        self.visible_flag = true;
        self.row = Some(row);
    }

    fn sync_tooltip(&mut self, cx: &mut Cx, show: bool) {
        let tip_txt = match &self.row {
            Some(SidebarRow::Item {
                tooltip: Some(t),
                enabled: true,
                ..
            }) if show && self.visible_flag => Some(t.clone()),
            _ => None,
        };
        if let Some(text) = tip_txt {
            let alive = self
                .alive_token
                .get_or_insert_with(|| Rc::new(Cell::new(true)))
                .clone();
            alive.set(true);
            let area = self.draw_bg.area();
            let rect = KitHost::resolved_area_rect(cx, area).unwrap_or_else(|| area.rect(cx));
            KitHost::show_tooltip(
                cx,
                TooltipRequest {
                    owner_uid: self.uid,
                    owner_alive: Some(Rc::downgrade(&alive)),
                    child_weak: None,
                    anchor_area: area,
                    anchor_rect: rect,
                    text,
                    placement: TooltipPlacement::Right,
                },
            );
        } else {
            KitHost::hide_tooltip(cx, self.uid);
        }
    }

    fn icon_widget(&self, icon: WorkbenchIcon) -> &WidgetRef {
        match icon {
            WorkbenchIcon::Folder => &self.icon_folder,
            WorkbenchIcon::Search => &self.icon_search,
            WorkbenchIcon::Settings => &self.icon_settings,
            WorkbenchIcon::Info | WorkbenchIcon::Warning => &self.icon_info,
            _ => &self.icon_file,
        }
    }
}

impl Widget for KitSidebarRowWidget {
    fn semantics(&self, cx: &Cx, node: &mut a11y_tree::Node) {
        if !self.visible_flag {
            node.states.set(a11y_tree::States::HIDDEN, true);
            return;
        }
        match &self.row {
            None => {
                node.states.set(a11y_tree::States::HIDDEN, true);
            }
            Some(SidebarRow::GroupHeader {
                label,
                collapsible,
                collapsed,
                ..
            }) => {
                node.role = if *collapsible {
                    a11y_tree::Role::DisclosureButton
                } else {
                    a11y_tree::Role::Heading
                };
                if *collapsible {
                    node.states.set(a11y_tree::States::EXPANDED, !*collapsed);
                    node.states.set(a11y_tree::States::COLLAPSED, *collapsed);
                    node.states.set(a11y_tree::States::FOCUSABLE, true);
                    node.actions
                        .insert(a11y_tree::Actions::PRESS | a11y_tree::Actions::FOCUS);
                }
                makepad_platform::a11y::set_string(&mut node.name, label);
            }
            Some(SidebarRow::Item {
                id,
                accessible_name,
                enabled,
                selected,
                ..
            }) => {
                node.role = a11y_tree::Role::Button;
                node.states.set(a11y_tree::States::SELECTED, *selected);
                node.states.set(a11y_tree::States::DISABLED, !*enabled);
                node.states.set(a11y_tree::States::FOCUSABLE, *enabled);
                node.states.set(
                    a11y_tree::States::FOCUSED,
                    *enabled
                        && !self.draw_bg.area().is_empty()
                        && cx.has_key_focus(self.draw_bg.area()),
                );
                if *enabled {
                    node.actions
                        .insert(a11y_tree::Actions::PRESS | a11y_tree::Actions::FOCUS);
                }
                makepad_platform::a11y::set_string(&mut node.name, accessible_name);
                makepad_platform::a11y::set_string(&mut node.value, id);
            }
        }
    }

    fn handle_action(
        &mut self,
        cx: &mut Cx,
        action: &a11y_tree::ActionRequest,
        _scope: &mut Scope,
    ) -> a11y_tree::ActionResult {
        if !self.visible_flag {
            return a11y_tree::ActionResult::Unhandled;
        }
        match &self.row {
            Some(SidebarRow::GroupHeader {
                group_id,
                collapsible: true,
                ..
            }) if action.action == a11y_tree::Actions::PRESS => {
                cx.widget_action(self.uid, KitSidebarRowEvent::ToggleGroup(group_id.clone()));
                a11y_tree::ActionResult::Handled
            }
            Some(SidebarRow::Item { id, enabled, .. }) => {
                if !*enabled {
                    return a11y_tree::ActionResult::Disabled;
                }
                match action.action {
                    a11y_tree::Actions::FOCUS => {
                        navigation::set_keyboard_modality(cx, true);
                        self.focus_visible = true;
                        cx.set_key_focus(self.draw_bg.area());
                        a11y_tree::ActionResult::Handled
                    }
                    a11y_tree::Actions::PRESS => {
                        cx.widget_action(
                            self.uid,
                            KitSidebarRowEvent::SelectItem(id.clone(), false),
                        );
                        a11y_tree::ActionResult::Handled
                    }
                    _ => a11y_tree::ActionResult::Unhandled,
                }
            }
            _ => a11y_tree::ActionResult::Unhandled,
        }
    }

    fn is_interactive(&self) -> bool {
        self.visible_flag
            && match &self.row {
                Some(SidebarRow::GroupHeader { collapsible, .. }) => *collapsible,
                Some(SidebarRow::Item { enabled, .. }) => *enabled,
                None => false,
            }
    }

    fn handle_event(&mut self, cx: &mut Cx, event: &Event, _scope: &mut Scope) {
        if !self.visible_flag {
            return;
        }
        let Some(row) = self.row.clone() else {
            return;
        };
        let area = self.draw_bg.area();

        if let Event::KeyFocus(kf) = event {
            if !area.is_empty() && kf.focus == area {
                let from_ptr = std::mem::take(&mut self.pointer_focus_pending);
                self.focus_visible = !from_ptr && navigation::is_keyboard_modality(cx);
                let show_tip = self.focus_visible;
                self.sync_tooltip(cx, show_tip);
                self.draw_bg.redraw(cx);
            } else if !area.is_empty() && kf.prev == area {
                self.pointer_focus_pending = false;
                self.focus_visible = false;
                if !self.hovered {
                    self.sync_tooltip(cx, false);
                }
                self.draw_bg.redraw(cx);
            }
        }

        let is_enabled = match &row {
            SidebarRow::GroupHeader { collapsible, .. } => *collapsible,
            SidebarRow::Item { enabled, .. } => *enabled,
        };
        if !is_enabled {
            return;
        }

        if !area.is_empty() && cx.has_key_focus(area) {
            if let Event::KeyDown(ke) = event {
                match (&row, ke.key_code) {
                    (
                        SidebarRow::GroupHeader { group_id, .. },
                        KeyCode::ReturnKey | KeyCode::NumpadEnter | KeyCode::Space,
                    ) if !ke.is_repeat => {
                        cx.widget_action(
                            self.uid,
                            KitSidebarRowEvent::ToggleGroup(group_id.clone()),
                        );
                        return;
                    }
                    (
                        SidebarRow::Item { id, .. },
                        KeyCode::ReturnKey | KeyCode::NumpadEnter | KeyCode::Space,
                    ) if !ke.is_repeat => {
                        cx.widget_action(
                            self.uid,
                            KitSidebarRowEvent::SelectItem(id.clone(), true),
                        );
                        return;
                    }
                    (SidebarRow::Item { id, .. }, KeyCode::ArrowDown) => {
                        navigation::set_keyboard_modality(cx, true);
                        cx.widget_action(self.uid, KitSidebarRowEvent::StepArrow(id.clone(), 1));
                        return;
                    }
                    (SidebarRow::Item { id, .. }, KeyCode::ArrowUp) => {
                        navigation::set_keyboard_modality(cx, true);
                        cx.widget_action(self.uid, KitSidebarRowEvent::StepArrow(id.clone(), -1));
                        return;
                    }
                    _ => {}
                }
            }
        }

        match event.hits(cx, area) {
            Hit::FingerHoverIn(_) => {
                self.hovered = true;
                cx.set_cursor(MouseCursor::Hand);
                self.sync_tooltip(cx, true);
                self.draw_bg.redraw(cx);
            }
            Hit::FingerHoverOut(_) => {
                self.hovered = false;
                self.sync_tooltip(cx, false);
                self.draw_bg.redraw(cx);
            }
            Hit::FingerDown(fe) if fe.is_primary_hit() => {
                self.pointer_focus_pending = true;
                navigation::set_keyboard_modality(cx, false);
                cx.set_key_focus(area);
            }
            Hit::FingerUp(fe) if fe.is_primary_hit() && fe.is_over && !fe.cancelled => match row {
                SidebarRow::GroupHeader { group_id, .. } => {
                    cx.widget_action(self.uid, KitSidebarRowEvent::ToggleGroup(group_id));
                }
                SidebarRow::Item { id, .. } => {
                    cx.widget_action(self.uid, KitSidebarRowEvent::SelectItem(id, false));
                }
            },
            _ => {}
        }
    }

    fn draw_walk(&mut self, cx: &mut Cx2d, scope: &mut Scope, walk: Walk) -> DrawStep {
        if !self.visible_flag {
            return DrawStep::done();
        }
        let Some(row) = self.row.clone() else {
            return DrawStep::done();
        };
        let area_before = self.draw_bg.area();

        match row {
            SidebarRow::GroupHeader {
                label,
                collapsible,
                collapsed,
                ..
            } => {
                let has_focus = collapsible
                    && !area_before.is_empty()
                    && cx.has_key_focus(area_before)
                    && self.focus_visible;
                self.draw_bg.selected = 0.0;
                self.draw_bg.hover = if self.hovered && collapsible {
                    1.0
                } else {
                    0.0
                };
                self.draw_bg.focus = if has_focus { 1.0 } else { 0.0 };
                self.draw_bg.disabled = 0.0;

                self.draw_bg.begin(
                    cx,
                    Walk {
                        width: Size::fill(),
                        height: Size::Fixed(MD.group_header_height_px as f64),
                        ..Default::default()
                    },
                    Layout {
                        flow: Flow::right(),
                        align: Align { x: 0.0, y: 0.5 },
                        padding: Inset {
                            left: 8.0,
                            right: 6.0,
                            top: 0.0,
                            bottom: 0.0,
                        },
                        spacing: 4.0,
                        clip_x: false,
                        clip_y: false,
                        ..Default::default()
                    },
                );
                let deferred = cx.defer_walk_turtle(Walk::fill_fit());
                if collapsible {
                    let chev = if collapsed {
                        &self.icon_chev_right
                    } else {
                        &self.icon_chev_down
                    };
                    let cw = chev.walk(cx.cx);
                    let _ = chev.draw_walk(cx, scope, cw);
                }
                let left = deferred.map_or(Walk::fit(), |mut dw| dw.resolve(cx));
                cx.begin_turtle(
                    Walk {
                        height: Size::fit(),
                        ..left
                    },
                    Layout {
                        align: Align { x: 0.0, y: 0.5 },
                        clip_x: true,
                        clip_y: false,
                        ..Default::default()
                    },
                );
                self.draw_group_text
                    .draw_walk(cx, Walk::fit(), Align::default(), &label);
                cx.end_turtle();
                self.draw_bg.end(cx);

                if collapsible {
                    cx.add_nav_stop(self.draw_bg.area(), NavRole::TextInput, Inset::default());
                }
            }
            SidebarRow::Item {
                label,
                icon,
                badge,
                enabled,
                selected,
                rail_mode,
                ..
            } => {
                let has_focus = enabled
                    && !area_before.is_empty()
                    && cx.has_key_focus(area_before)
                    && self.focus_visible;
                self.draw_bg.selected = if selected { 1.0 } else { 0.0 };
                self.draw_bg.hover = if self.hovered && enabled { 1.0 } else { 0.0 };
                self.draw_bg.focus = if has_focus { 1.0 } else { 0.0 };
                self.draw_bg.disabled = if enabled { 0.0 } else { 1.0 };
                self.draw_item_text.color = if selected {
                    self.fg_color
                } else {
                    self.muted_color
                };

                if rail_mode {
                    self.draw_bg.begin(
                        cx,
                        Walk {
                            width: Size::Fixed(32.0),
                            height: Size::Fixed(32.0),
                            ..Default::default()
                        },
                        Layout {
                            align: Align { x: 0.5, y: 0.5 },
                            clip_x: false,
                            clip_y: false,
                            ..Default::default()
                        },
                    );
                    let iw_ref = self.icon_widget(icon).clone();
                    let iw = iw_ref.walk(cx.cx);
                    let _ = iw_ref.draw_walk(cx, scope, iw);
                    self.draw_bg.end(cx);
                } else {
                    self.draw_bg.begin(cx, walk, self.layout);
                    let iw_ref = self.icon_widget(icon).clone();
                    let iw = iw_ref.walk(cx.cx);
                    let _ = iw_ref.draw_walk(cx, scope, iw);

                    let deferred = cx.defer_walk_turtle(Walk::fill_fit());
                    if let Some(ref b) = badge {
                        if !b.is_empty() {
                            self.draw_badge_text
                                .draw_walk(cx, Walk::fit(), Align::default(), b);
                        }
                    }
                    let mid = deferred.map_or(Walk::fit(), |mut dw| dw.resolve(cx));
                    cx.begin_turtle(
                        Walk {
                            height: Size::fit(),
                            ..mid
                        },
                        Layout {
                            align: Align { x: 0.0, y: 0.5 },
                            clip_x: true,
                            clip_y: false,
                            ..Default::default()
                        },
                    );
                    self.draw_item_text
                        .draw_walk(cx, Walk::fit(), Align::default(), &label);
                    cx.end_turtle();
                    self.draw_bg.end(cx);
                }

                KitHost::refresh_tooltip_area(cx.cx, self.uid, self.draw_bg.area());
                if enabled {
                    cx.add_nav_stop(self.draw_bg.area(), NavRole::TextInput, Inset::default());
                }
            }
        }
        DrawStep::done()
    }
}

#[derive(Script, WidgetRef, WidgetSet, WidgetRegister)]
pub struct KitSidebar {
    #[uid]
    uid: WidgetUid,
    #[source]
    source: ScriptObjectRef,
    #[walk]
    walk: Walk,
    #[layout]
    layout: Layout,
    #[live]
    draw_panel: DrawKitSidebarPanel,
    #[live]
    draw_header: DrawText,
    #[live]
    header_color: Vec4f,

    #[live(true)]
    pub visible: bool,
    #[live(true)]
    pub enabled: bool,
    #[live(false)]
    pub controlled: bool,
    #[live(false)]
    pub collapsed: bool,
    #[live]
    pub header_title: String,
    #[live]
    pub a11y_name: ArcStringMut,

    #[live]
    row_template: ScriptObjectRef,
    #[live]
    pub collapse_btn: WidgetRef,

    #[rust]
    seeded: bool,
    #[rust]
    runtime_visible: bool,
    #[rust]
    runtime_enabled: bool,
    #[rust]
    runtime_controlled: bool,
    #[rust]
    state: SidebarState,
    #[rust]
    row_widgets: Vec<WidgetRef>,
    #[rust]
    active_row_count: usize,
}

impl WidgetNode for KitSidebar {
    fn widget_uid(&self) -> WidgetUid {
        self.uid
    }

    fn walk(&mut self, _cx: &mut Cx) -> Walk {
        let w = if self.state.is_collapsed() {
            MD.collapsed_width_px as f64
        } else {
            MD.expanded_width_px as f64
        };
        Walk {
            width: Size::Fixed(w),
            ..self.walk
        }
    }

    fn area(&self) -> Area {
        self.draw_panel.area()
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
        self.draw_panel.redraw(cx);
        self.collapse_btn.redraw(cx);
        for row in self.row_widgets.iter().take(self.active_row_count) {
            row.redraw(cx);
        }
    }

    fn children(&self, visit: &mut dyn FnMut(LiveId, WidgetRef)) {
        visit(live_id!(collapse_btn), self.collapse_btn.clone());
        for (i, row) in self
            .row_widgets
            .iter()
            .take(self.active_row_count)
            .enumerate()
        {
            visit(LiveId::from_num(live_id!(sb_row).0, i as u64), row.clone());
        }
    }

    fn find_widgets_from_point(&self, cx: &Cx, point: DVec2, found: &mut dyn FnMut(&WidgetRef)) {
        if !self.visible {
            return;
        }
        self.collapse_btn.find_widgets_from_point(cx, point, found);
        for row in self.row_widgets.iter().take(self.active_row_count) {
            row.find_widgets_from_point(cx, point, found);
        }
    }
}

impl ScriptHook for KitSidebar {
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
            let _ = self.state.set_collapsed(self.collapsed);
        } else if is_reload {
            self.visible = self.runtime_visible;
            self.enabled = self.runtime_enabled;
            self.controlled = self.runtime_controlled;
            self.collapsed = self.state.is_collapsed();
            self.row_widgets.clear();
        } else {
            self.runtime_visible = self.visible;
            self.runtime_enabled = self.enabled;
            self.runtime_controlled = self.controlled;
            let _ = self.state.set_collapsed(self.collapsed);
        }
        vm.with_cx_mut(|cx| {
            self.sync_rows(cx);
        });
    }
}

impl KitSidebar {
    pub fn set_groups(&mut self, cx: &mut Cx, groups: Vec<SidebarGroup>) {
        self.state.set_groups(groups);
        self.sync_rows(cx);
        self.redraw(cx);
    }

    pub fn is_collapsed(&self) -> bool {
        self.state.is_collapsed()
    }

    pub fn set_collapsed(&mut self, cx: &mut Cx, collapsed: bool) {
        self.collapsed = collapsed;
        if self.state.set_collapsed(collapsed) {
            self.sync_rows(cx);
            self.redraw(cx);
        }
    }

    pub fn toggle_group(&mut self, cx: &mut Cx, group_id: &str) -> Option<bool> {
        let next = self.state.toggle_group(group_id)?;
        self.sync_rows(cx);
        self.redraw(cx);
        Some(next)
    }

    pub fn selected_id(&self) -> Option<&str> {
        self.state.selected_id()
    }

    /// Echo-free programmatic setter.
    pub fn set_selected_id(&mut self, cx: &mut Cx, item_id: Option<&str>) -> bool {
        let changed = self.state.set_selected_id(item_id);
        self.sync_rows(cx);
        self.redraw(cx);
        changed
    }

    /// Removes `item_id` and applies deterministic fallback without emitting user echo actions.
    pub fn remove_item(&mut self, cx: &mut Cx, item_id: &str) -> Option<Option<String>> {
        let res = self.state.remove_item(item_id)?;
        self.sync_rows(cx);
        self.redraw(cx);
        Some(res)
    }

    fn focus_item(&self, cx: &mut Cx, target_id: &str) {
        for w in self.row_widgets.iter().take(self.active_row_count) {
            if let Some(mut cell) = w.borrow_mut::<KitSidebarRowWidget>() {
                if matches!(&cell.row, Some(SidebarRow::Item { id, .. }) if id == target_id) {
                    cell.focus_visible = true;
                    let a = cell.draw_bg.area();
                    if !a.is_empty() {
                        cx.set_key_focus(a);
                    }
                    break;
                }
            }
        }
    }

    fn sync_rows(&mut self, cx: &mut Cx) {
        let rows = self.state.visible_rows();
        self.active_row_count = rows.len();
        if self.row_widgets.len() < rows.len() && !self.row_template.is_zero() {
            let tpl = self.row_template.clone();
            while self.row_widgets.len() < rows.len() {
                let w = cx.with_vm(|vm| WidgetRef::script_from_value(vm, tpl.as_object().into()));
                self.row_widgets.push(w);
            }
        }
        for (i, w) in self.row_widgets.iter().enumerate() {
            if let Some(mut cell) = w.borrow_mut::<KitSidebarRowWidget>() {
                if let Some(r) = rows.get(i) {
                    cell.configure(r.clone());
                } else {
                    cell.visible_flag = false;
                    cell.sync_tooltip(cx, false);
                }
            }
        }
        self.collapse_btn.set_disabled(cx, !self.enabled);
        cx.widget_tree_mark_dirty(self.uid);
    }

    pub fn selected(&self, actions: &Actions) -> Option<String> {
        for act in actions.filter_widget_actions_cast::<KitSidebarAction>(self.uid) {
            if let KitSidebarAction::Selected(id) = act {
                return Some(id);
            }
        }
        None
    }

    pub fn collapsed_changed(&self, actions: &Actions) -> Option<bool> {
        for act in actions.filter_widget_actions_cast::<KitSidebarAction>(self.uid) {
            if let KitSidebarAction::CollapsedChanged(c) = act {
                return Some(c);
            }
        }
        None
    }
}

impl Widget for KitSidebar {
    fn semantics(&self, _cx: &Cx, node: &mut a11y_tree::Node) {
        node.role = a11y_tree::Role::Navigation;
        node.states.set(a11y_tree::States::HIDDEN, !self.visible);
        node.states
            .set(a11y_tree::States::EXPANDED, !self.state.is_collapsed());
        node.states
            .set(a11y_tree::States::COLLAPSED, self.state.is_collapsed());
        let name = self.a11y_name.as_ref();
        makepad_platform::a11y::set_string(
            &mut node.name,
            if name.is_empty() {
                "Sidebar navigation"
            } else {
                name
            },
        );
        if let Some(sel) = self.state.selected_id() {
            makepad_platform::a11y::set_string(&mut node.value, sel);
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
            self.collapse_btn.handle_event(cx, event, scope);
            for row in self.row_widgets.iter().take(self.active_row_count) {
                row.handle_event(cx, event, scope);
            }
        });

        let toggle_rail = self.collapse_btn.as_button().clicked(&child_acts);
        let mut row_ev = KitSidebarRowEvent::None;
        for row in self.row_widgets.iter().take(self.active_row_count) {
            if let Some(ev) = child_acts
                .filter_widget_actions_cast::<KitSidebarRowEvent>(row.widget_uid())
                .next()
            {
                row_ev = ev;
                break;
            }
        }
        cx.extend_actions(child_acts);

        if toggle_rail {
            let next = !self.state.is_collapsed();
            self.set_collapsed(cx, next);
            cx.widget_action(self.uid, KitSidebarAction::CollapsedChanged(next));
            return;
        }

        match row_ev {
            KitSidebarRowEvent::None => {}
            KitSidebarRowEvent::ToggleGroup(gid) => {
                if let Some(col) = self.toggle_group(cx, &gid) {
                    cx.widget_action(
                        self.uid,
                        KitSidebarAction::GroupToggled {
                            group_id: gid,
                            collapsed: col,
                        },
                    );
                }
            }
            KitSidebarRowEvent::SelectItem(id, from_kbd) => {
                if let Some(sel) = self.state.select_by_user(&id, self.controlled) {
                    self.sync_rows(cx);
                    if from_kbd {
                        self.focus_item(cx, &id);
                    }
                    cx.widget_action(self.uid, KitSidebarAction::Selected(sel));
                    self.redraw(cx);
                }
            }
            KitSidebarRowEvent::StepArrow(from_id, delta) => {
                if let Some(next_id) = self.state.step_visible_item(Some(&from_id), delta) {
                    self.focus_item(cx, &next_id);
                    self.redraw(cx);
                }
            }
        }
    }

    fn draw_walk(&mut self, cx: &mut Cx2d, scope: &mut Scope, _walk: Walk) -> DrawStep {
        if !self.visible {
            return DrawStep::done();
        }
        let is_rail = self.state.is_collapsed();
        let target_w = if is_rail {
            MD.collapsed_width_px as f64
        } else {
            MD.expanded_width_px as f64
        };

        self.draw_panel.begin(
            cx,
            Walk {
                width: Size::Fixed(target_w),
                height: self.walk.height,
                ..Default::default()
            },
            Layout {
                align: Align {
                    x: if is_rail { 0.5 } else { 0.0 },
                    y: 0.0,
                },
                ..self.layout
            },
        );

        // Header row (`header_title` + `collapse_btn`)
        cx.begin_turtle(
            Walk::fill_fit(),
            Layout {
                flow: Flow::right(),
                align: Align {
                    x: if is_rail { 0.5 } else { 0.0 },
                    y: 0.5,
                },
                padding: Inset {
                    left: if is_rail { 0.0 } else { 6.0 },
                    right: 0.0,
                    top: 0.0,
                    bottom: 4.0,
                },
                clip_x: false,
                clip_y: false,
                ..Default::default()
            },
        );
        if is_rail {
            let cw = self.collapse_btn.walk(cx.cx);
            let _ = self.collapse_btn.draw_walk(cx, scope, cw);
        } else {
            let deferred = cx.defer_walk_turtle(Walk::fill_fit());
            let cw = self.collapse_btn.walk(cx.cx);
            let _ = self.collapse_btn.draw_walk(cx, scope, cw);
            let left = deferred.map_or(Walk::fit(), |mut dw| dw.resolve(cx));
            cx.begin_turtle(
                Walk {
                    height: Size::fit(),
                    ..left
                },
                Layout {
                    align: Align { x: 0.0, y: 0.5 },
                    clip_x: true,
                    clip_y: false,
                    ..Default::default()
                },
            );
            self.draw_header.color = self.header_color;
            self.draw_header
                .draw_walk(cx, Walk::fit(), Align::default(), &self.header_title);
            cx.end_turtle();
        }
        cx.end_turtle();

        for row in self.row_widgets.iter().take(self.active_row_count) {
            let rw = row.walk(cx.cx);
            let _ = row.draw_walk(cx, scope, rw);
        }

        self.draw_panel.end(cx);
        DrawStep::done()
    }
}

impl KitSidebarRef {
    pub fn set_groups(&self, cx: &mut Cx, groups: Vec<SidebarGroup>) {
        if let Some(mut sb) = self.borrow_mut() {
            sb.set_groups(cx, groups);
        }
    }

    pub fn is_collapsed(&self) -> bool {
        self.borrow().is_some_and(|sb| sb.is_collapsed())
    }

    pub fn set_collapsed(&self, cx: &mut Cx, collapsed: bool) {
        if let Some(mut sb) = self.borrow_mut() {
            sb.set_collapsed(cx, collapsed);
        }
    }

    pub fn toggle_group(&self, cx: &mut Cx, group_id: &str) -> Option<bool> {
        self.borrow_mut()
            .and_then(|mut sb| sb.toggle_group(cx, group_id))
    }

    pub fn selected_id(&self) -> Option<String> {
        self.borrow()
            .and_then(|sb| sb.selected_id().map(str::to_owned))
    }

    pub fn set_selected_id(&self, cx: &mut Cx, item_id: Option<&str>) -> bool {
        self.borrow_mut()
            .is_some_and(|mut sb| sb.set_selected_id(cx, item_id))
    }

    pub fn remove_item(&self, cx: &mut Cx, item_id: &str) -> Option<Option<String>> {
        self.borrow_mut()
            .and_then(|mut sb| sb.remove_item(cx, item_id))
    }

    pub fn selected(&self, actions: &Actions) -> Option<String> {
        self.borrow().and_then(|sb| sb.selected(actions))
    }

    pub fn collapsed_changed(&self, actions: &Actions) -> Option<bool> {
        self.borrow().and_then(|sb| sb.collapsed_changed(actions))
    }
}
