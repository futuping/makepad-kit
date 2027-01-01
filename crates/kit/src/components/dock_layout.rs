//! Versioned split-tree & tab-group docking workspace (`K-040 KitDockLayout`, `features = ["dock"]`)
//! aligned with `shadcn/ui` Base panel, tab, and resizable splitter tokens.
//!
//! - Renders a recursive `DockNode` split/tabs hierarchy over stable panel keys (`schema: 1`),
//!   mounting real host-supplied child widgets (`panel_0`..`panel_5` or `bind_panel_widget`)
//!   inside whichever leaf group currently activates each panel key.
//! - Supports pointer tab drag-and-drop (`Left` / `Right` / `Top` / `Bottom` split & `Center`
//!   tab merge with translucent drop-zone preview), splitter ratio drag + `Escape` cancel +
//!   double-click reset, AND a full keyboard alternative (`"Dock ▾"` per-group menu hosted by
//!   per-window `KitHost`).
//! - Surfaces degraded recovery (`missing_panels`, legacy schema/key migration, clamped ratios,
//!   corrupt snapshot fallback) via an actionable `"Reset default"` recovery bar while keeping
//!   the primary workspace panel visible and preserving `unrecovered_raw_snapshot` for the host.
use crate::{
    components::host::{KitHost, SelectMenuRequest},
    makepad_widgets::*,
    navigation,
};
use makepad_kit_model::SelectOption;
pub use makepad_kit_model::{
    DockAxis, DockDropZone, DockMetrics, DockMoveError, DockNode, DockPanelSpec,
    DockRecoveryReport, DockState, FlatDockGroup, CURRENT_DOCK_SCHEMA, MAX_DOCK_DEPTH,
    MAX_DOCK_RATIO, MIN_DOCK_RATIO,
};
use std::{cell::Cell, collections::BTreeMap, rc::Rc};

const MD: DockMetrics = DockMetrics::DEFAULT;

#[derive(Clone, Debug, PartialEq, Default)]
pub enum KitDockLayoutAction {
    #[default]
    None,
    PanelActivated(String),
    PanelClosed(String),
    PanelMoved {
        panel_id: String,
        target_group_id: String,
        zone: DockDropZone,
    },
    SplitRatioCommitted {
        split_path: String,
        ratio: f64,
    },
    /// Emits the canonical `schema: 1` JSON snapshot intent; actual persistence belongs to the host!
    LayoutChanged(String),
    DegradedRecovered(DockRecoveryReport),
    ResetToDefault(String),
}

script_mod! {
    use mod.prelude.widgets_internal.*
    use mod.widgets.*
    let p = mod.kit.palette

    mod.kit.DrawKitDockSurfaceBase = #(DrawKitDockSurface::script_component(vm))
    set_type_default() do #(DrawKitDockSurface::script_shader(vm)){
        ..mod.draw.DrawQuad
    }

    mod.kit.DrawKitDockHeaderBase = #(DrawKitDockHeader::script_component(vm))
    set_type_default() do #(DrawKitDockHeader::script_shader(vm)){
        ..mod.draw.DrawQuad
    }

    mod.kit.DrawKitDockTabBase = #(DrawKitDockTab::script_component(vm))
    set_type_default() do #(DrawKitDockTab::script_shader(vm)){
        ..mod.draw.DrawQuad
    }

    mod.kit.DrawKitDockSplitterBase = #(DrawKitDockSplitter::script_component(vm))
    set_type_default() do #(DrawKitDockSplitter::script_shader(vm)){
        ..mod.draw.DrawQuad
    }

    mod.kit.DrawKitDockDropZoneBase = #(DrawKitDockDropZone::script_component(vm))
    set_type_default() do #(DrawKitDockDropZone::script_shader(vm)){
        ..mod.draw.DrawQuad
    }

    mod.kit.KitDockMenuTriggerBtn = mod.kit.KitButtonGhost{
        width: Fit
        height: 24.0
        padding: Inset{ left: 8.0 right: 8.0 top: 0.0 bottom: 0.0 }
        draw_bg +: { border_radius: 6.0 }
        draw_text +: {
            text_style: mod.kit.medium{
                font_size: #(11.5 * 0.75)
            }
        }
        text: "Dock ▾"
    }

    mod.kit.KitDockLayoutBase = #(KitDockLayout::register_widget(vm))
    mod.kit.KitDockLayout = set_type_default() do mod.kit.KitDockLayoutBase{
        width: Fill
        height: 360.0
        visible: true
        enabled: true
        window_id: "win-main"
        a11y_name: "Dock layout"

        panel_0_id: ""
        panel_0: View{ visible: false }
        panel_1_id: ""
        panel_1: View{ visible: false }
        panel_2_id: ""
        panel_2: View{ visible: false }
        panel_3_id: ""
        panel_3: View{ visible: false }
        panel_4_id: ""
        panel_4: View{ visible: false }
        panel_5_id: ""
        panel_5: View{ visible: false }

        menu_btn_template: mod.kit.KitDockMenuTriggerBtn{}
        recovery_reset_btn: mod.kit.KitButtonOutline{
            width: Fit
            height: 24.0
            padding: Inset{ left: 9.0 right: 9.0 top: 0.0 bottom: 0.0 }
            draw_bg +: { border_radius: 6.0 }
            draw_text +: {
                text_style: mod.kit.medium{
                    font_size: #(11.5 * 0.75)
                }
            }
            text: "Reset default"
        }

        fg_color: p.foreground
        muted_color: p.muted
        warn_color: p.warning_ink

        draw_tab_text +: {
            color: p.foreground
            text_style: mod.kit.medium{
                font_size: #(MD.font_px * 0.75)
                line_spacing: 1.0
            }
        }
        draw_panel_title +: {
            color: p.foreground
            text_style: mod.kit.semibold{
                font_size: #(14.0 * 0.75)
                line_spacing: 1.2
            }
        }
        draw_panel_sub +: {
            color: p.muted
            text_style: mod.kit.regular{
                font_size: #(12.8 * 0.75)
                line_spacing: 1.35
            }
        }
        draw_banner_text +: {
            color: p.warning_ink
            text_style: mod.kit.medium{
                font_size: #(12.0 * 0.75)
                line_spacing: 1.15
            }
        }

        draw_header +: {
            bar_fill: uniform(p.secondary)
            warn_fill: uniform(p.warning_bg)
            sep_color: uniform(p.separator)
            warn_sep: uniform(p.warning_stroke)
            pixel: fn() {
                let q = self.pos * self.rect_size
                let dpi = max(self.draw_pass.dpi_factor, 1.0)
                let one_px = max(1.0, floor(dpi + 0.5)) / dpi
                let bg_col = mix(self.bar_fill, self.warn_fill, self.is_warning)
                let bg_alpha = mix(0.68, 1.0, self.is_warning)
                let line_col = mix(self.sep_color, self.warn_sep, self.is_warning)
                let bot = step(self.rect_size.y - one_px, q.y) * step(q.y, self.rect_size.y)
                return Pal.premul(bg_col) * bg_alpha * (1.0 - bot)
                    + Pal.premul(line_col) * bot
            }
        }

        draw_tab +: {
            border_radius: 6.0
            active_fill: uniform(p.card)
            hover_fill: uniform(p.ghost_hover)
            stroke_color: uniform(p.outline_stroke)
            focus_stroke: uniform(p.ring)
            pixel: fn() {
                let q = self.pos * self.rect_size
                let dpi = max(self.draw_pass.dpi_factor, 1.0)
                let r = min(self.border_radius, min(self.rect_size.x, self.rect_size.y) * 0.5)
                let d = abs(q - self.rect_size * 0.5) - self.rect_size * 0.5 + vec2(r)
                let dist = length(max(d, vec2(0.0))) + min(max(d.x, d.y), 0.0) - r
                let outside = clamp(0.5 - dist * dpi, 0.0, 1.0)
                let inside = clamp(0.5 - (dist + 1.0) * dpi, 0.0, 1.0)

                let fill_a = max(self.active, self.hover * 0.8)
                let fill_c = mix(self.hover_fill, self.active_fill, self.active)
                let stroke_a = max(self.active, self.focused)
                let stroke_c = mix(self.stroke_color, self.focus_stroke, self.focused)
                return Pal.premul(fill_c) * inside * fill_a
                    + Pal.premul(stroke_c) * (outside - inside) * stroke_a
            }
        }

        draw_splitter +: {
            line_color: uniform(p.separator)
            grip_fill: uniform(p.secondary)
            grip_stroke: uniform(p.outline_stroke)
            active_color: uniform(p.ring)
            pixel: fn() {
                let q = self.pos * self.rect_size
                let dpi = max(self.draw_pass.dpi_factor, 1.0)
                let one_px = max(1.0, floor(dpi + 0.5)) / dpi
                let mid = self.rect_size * 0.5

                var line_cov = 0.0
                var half_g = vec2(2.0, 11.0)
                if self.vertical > 0.5 {
                    let y0 = floor(mid.y * dpi + 0.5) / dpi
                    line_cov = step(y0 - one_px * 0.5, q.y) * step(q.y, y0 + one_px * 0.5)
                    half_g = vec2(11.0, 2.0)
                } else {
                    let x0 = floor(mid.x * dpi + 0.5) / dpi
                    line_cov = step(x0 - one_px * 0.5, q.x) * step(q.x, x0 + one_px * 0.5)
                }

                let lcol = mix(self.line_color, self.active_color, self.active)
                let line = Pal.premul(lcol) * line_cov

                let r = 2.0
                let d = abs(q - mid) - half_g + vec2(r)
                let dist = length(max(d, vec2(0.0))) + min(max(d.x, d.y), 0.0) - r
                let g_out = clamp(0.5 - dist * dpi, 0.0, 1.0)
                let g_in = clamp(0.5 - (dist + 1.0) * dpi, 0.0, 1.0)
                let g_str = mix(self.grip_stroke, self.active_color, self.active)
                let grip = Pal.premul(self.grip_fill) * g_in + Pal.premul(g_str) * (g_out - g_in)
                return line * (1.0 - g_out) + grip
            }
        }

        draw_drop_zone +: {
            fill_color: uniform(p.halo)
            stroke_color: uniform(p.ring)
            pixel: fn() {
                let q = self.pos * self.rect_size
                let dpi = max(self.draw_pass.dpi_factor, 1.0)
                let r = 8.0
                let d = abs(q - self.rect_size * 0.5) - self.rect_size * 0.5 + vec2(r)
                let dist = length(max(d, vec2(0.0))) + min(max(d.x, d.y), 0.0) - r
                let outside = clamp(0.5 - dist * dpi, 0.0, 1.0)
                let inside = clamp(0.5 - (dist + 1.5) * dpi, 0.0, 1.0)
                return Pal.premul(self.fill_color) * inside * 0.55
                    + Pal.premul(self.stroke_color) * (outside - inside)
            }
        }

        draw_surface +: {
            border_radius: #(MD.radius_px as f64)
            fill_color: uniform(p.card)
            stroke_color: uniform(p.card_stroke)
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
                let dpi = max(self.draw_pass.dpi_factor, 1.0)
                let origin = self.rect_pos + self.draw_list.view_shift
                let lo = floor(origin * dpi + vec2(0.5)) / dpi - origin
                let hi = floor((origin + self.rect_size) * dpi + vec2(0.5)) / dpi - origin
                let r = min(self.border_radius, min(hi.x - lo.x, hi.y - lo.y) * 0.5)
                let d = abs(q - (lo + hi) * 0.5) - (hi - lo) * 0.5 + vec2(r)
                let dist = length(max(d, vec2(0.0))) + min(max(d.x, d.y), 0.0) - r

                let outside = clamp(0.5 - dist * dpi, 0.0, 1.0)
                let inside = clamp(0.5 - (dist + 1.0) * dpi, 0.0, 1.0)
                let halo = clamp(0.5 - (dist - 3.0) * dpi, 0.0, 1.0) - outside

                let border_col = mix(self.stroke_color, self.focus_stroke, self.focus)
                return Pal.premul(self.fill_color) * inside
                    + Pal.premul(border_col) * (outside - inside)
                    + Pal.premul(self.halo_color) * halo * self.focus
            }
        }
    }
}

#[derive(Script, ScriptHook)]
#[repr(C)]
pub struct DrawKitDockSurface {
    #[deref]
    draw_super: DrawQuad,
    #[live(10.0)]
    pub border_radius: f32,
    #[live]
    pub focus: f32,
}

#[derive(Script, ScriptHook)]
#[repr(C)]
pub struct DrawKitDockHeader {
    #[deref]
    draw_super: DrawQuad,
    #[live]
    pub is_warning: f32,
}

#[derive(Script, ScriptHook)]
#[repr(C)]
pub struct DrawKitDockTab {
    #[deref]
    draw_super: DrawQuad,
    #[live(6.0)]
    pub border_radius: f32,
    #[live]
    pub active: f32,
    #[live]
    pub hover: f32,
    #[live]
    pub focused: f32,
}

#[derive(Script, ScriptHook)]
#[repr(C)]
pub struct DrawKitDockSplitter {
    #[deref]
    draw_super: DrawQuad,
    #[live]
    pub vertical: f32,
    #[live]
    pub active: f32,
}

#[derive(Script, ScriptHook)]
#[repr(C)]
pub struct DrawKitDockDropZone {
    #[deref]
    draw_super: DrawQuad,
}

#[derive(Clone, Debug)]
struct DrawnTabHit {
    panel_id: String,
    pill_rect: Rect,
    close_rect: Option<Rect>,
}

#[derive(Clone, Debug)]
struct DrawnGroupHit {
    group_id: String,
    tabs: Vec<String>,
    full_rect: Rect,
}

#[derive(Clone, Debug)]
struct DrawnSplitterHit {
    split_path: String,
    axis: DockAxis,
    parent_rect: Rect,
    bar_rect: Rect,
    ratio: f64,
}

#[derive(Clone, Debug)]
struct SplitterDrag {
    split_path: String,
    axis: DockAxis,
    parent_rect: Rect,
    initial_ratio: f64,
    last_ratio: f64,
}

#[derive(Clone, Debug)]
struct TabDrag {
    panel_id: String,
    start_pos: DVec2,
    dragging: bool,
    hover_target: Option<(String, DockDropZone, Rect)>,
}

#[derive(Script, WidgetRef, WidgetSet, WidgetRegister)]
pub struct KitDockLayout {
    #[uid]
    uid: WidgetUid,
    #[source]
    source: ScriptObjectRef,
    #[walk]
    walk: Walk,
    #[live]
    draw_surface: DrawKitDockSurface,
    #[live]
    draw_header: DrawKitDockHeader,
    #[live]
    draw_tab: DrawKitDockTab,
    #[live]
    draw_splitter: DrawKitDockSplitter,
    #[live]
    draw_drop_zone: DrawKitDockDropZone,
    #[live]
    draw_tab_text: DrawText,
    #[live]
    draw_panel_title: DrawText,
    #[live]
    draw_panel_sub: DrawText,
    #[live]
    draw_banner_text: DrawText,
    #[live]
    fg_color: Vec4f,
    #[live]
    muted_color: Vec4f,
    #[live]
    warn_color: Vec4f,

    #[live(true)]
    pub visible: bool,
    #[live(true)]
    pub enabled: bool,
    #[live]
    pub window_id: ArcStringMut,
    #[live]
    pub a11y_name: ArcStringMut,

    #[live]
    pub panel_0_id: ArcStringMut,
    #[live]
    pub panel_0: WidgetRef,
    #[live]
    pub panel_1_id: ArcStringMut,
    #[live]
    pub panel_1: WidgetRef,
    #[live]
    pub panel_2_id: ArcStringMut,
    #[live]
    pub panel_2: WidgetRef,
    #[live]
    pub panel_3_id: ArcStringMut,
    #[live]
    pub panel_3: WidgetRef,
    #[live]
    pub panel_4_id: ArcStringMut,
    #[live]
    pub panel_4: WidgetRef,
    #[live]
    pub panel_5_id: ArcStringMut,
    #[live]
    pub panel_5: WidgetRef,

    #[live]
    menu_btn_template: ScriptObjectRef,
    #[live]
    recovery_reset_btn: WidgetRef,

    #[rust]
    seeded: bool,
    #[rust]
    runtime_visible: bool,
    #[rust]
    runtime_enabled: bool,
    #[rust]
    state: DockState,
    #[rust]
    dynamic_panels: BTreeMap<String, WidgetRef>,
    #[rust]
    menu_btn_pool: Vec<WidgetRef>,
    /// Active group menu buttons for this frame: `(group_id, active_panel_id, button_ref)`.
    #[rust]
    mounted_menu_btns: Vec<(String, String, WidgetRef)>,
    #[rust]
    mounted_panel_widgets: Vec<WidgetRef>,
    #[rust]
    drawn_tabs: Vec<DrawnTabHit>,
    #[rust]
    drawn_groups: Vec<DrawnGroupHit>,
    #[rust]
    drawn_splitters: Vec<DrawnSplitterHit>,
    #[rust]
    splitter_drag: Option<SplitterDrag>,
    #[rust]
    tab_drag: Option<TabDrag>,
    #[rust]
    hovered_tab: Option<String>,
    #[rust]
    last_splitter_click: Option<(String, f64)>,
    #[rust]
    alive_token: Option<Rc<Cell<bool>>>,
    #[rust]
    open_menu_group_id: Option<String>,
}

impl Drop for KitDockLayout {
    fn drop(&mut self) {
        if let Some(tok) = &self.alive_token {
            tok.set(false);
        }
    }
}

impl KitDockLayout {
    pub fn state(&self) -> &DockState {
        &self.state
    }

    pub fn window_id(&self) -> &str {
        self.window_id.as_ref()
    }

    pub fn groups(&self) -> Vec<FlatDockGroup> {
        self.state.groups()
    }

    pub fn last_recovery(&self) -> Option<&DockRecoveryReport> {
        self.state.last_recovery()
    }

    pub fn to_json_pretty(&self) -> String {
        self.state.to_json_pretty()
    }

    pub fn set_enabled(&mut self, cx: &mut Cx, enabled: bool) {
        self.runtime_enabled = enabled;
        if let Some(tok) = &self.alive_token {
            tok.set(self.visible && enabled);
        }
        if self.enabled != enabled {
            self.enabled = enabled;
            if !enabled {
                self.splitter_drag = None;
                self.tab_drag = None;
                KitHost::close_select_menu(cx, Some(self.uid), false, false);
            }
            self.redraw(cx);
        }
    }

    pub fn configure(
        &mut self,
        cx: &mut Cx,
        panels: Vec<DockPanelSpec>,
        primary_panel_id: &str,
        default_root: DockNode,
    ) {
        self.state.set_panels(panels, primary_panel_id);
        self.state.set_default_root(default_root);
        cx.widget_tree_mark_dirty(self.uid);
        self.redraw(cx);
    }

    pub fn set_panels(&mut self, cx: &mut Cx, panels: Vec<DockPanelSpec>, primary_panel_id: &str) {
        self.state.set_panels(panels, primary_panel_id);
        cx.widget_tree_mark_dirty(self.uid);
        self.redraw(cx);
    }

    pub fn set_key_migrations(&mut self, migrations: BTreeMap<String, String>) {
        self.state.set_key_migrations(migrations);
    }

    pub fn bind_panel_widget(
        &mut self,
        cx: &mut Cx,
        panel_id: impl Into<String>,
        widget: WidgetRef,
    ) {
        self.dynamic_panels.insert(panel_id.into(), widget);
        cx.widget_tree_mark_dirty(self.uid);
        self.redraw(cx);
    }

    pub fn restore_from_json(&mut self, cx: &mut Cx, raw_json: &str) -> DockRecoveryReport {
        let rep = self.state.restore_from_json(raw_json);
        if rep.degraded {
            cx.widget_action(
                self.uid,
                KitDockLayoutAction::DegradedRecovered(rep.clone()),
            );
        }
        cx.widget_tree_mark_dirty(self.uid);
        self.redraw(cx);
        rep
    }

    pub fn reset_to_default(&mut self, cx: &mut Cx) -> String {
        self.state.reset_to_default();
        let json = self.state.to_json_pretty();
        cx.widget_action(self.uid, KitDockLayoutAction::ResetToDefault(json.clone()));
        cx.widget_action(self.uid, KitDockLayoutAction::LayoutChanged(json.clone()));
        cx.widget_tree_mark_dirty(self.uid);
        self.redraw(cx);
        json
    }

    pub fn activate_panel(&mut self, cx: &mut Cx, panel_id: &str) -> bool {
        let changed = self.state.activate_panel(panel_id);
        if changed {
            let json = self.state.to_json_pretty();
            cx.widget_action(
                self.uid,
                KitDockLayoutAction::PanelActivated(panel_id.to_owned()),
            );
            cx.widget_action(self.uid, KitDockLayoutAction::LayoutChanged(json));
            cx.widget_tree_mark_dirty(self.uid);
            self.redraw(cx);
        }
        changed
    }

    pub fn move_panel(
        &mut self,
        cx: &mut Cx,
        panel_id: &str,
        target_group_id: &str,
        zone: DockDropZone,
        split_ratio: f64,
    ) -> Result<String, DockMoveError> {
        self.state
            .move_panel(panel_id, target_group_id, zone, split_ratio)?;
        let json = self.state.to_json_pretty();
        cx.widget_action(
            self.uid,
            KitDockLayoutAction::PanelMoved {
                panel_id: panel_id.to_owned(),
                target_group_id: target_group_id.to_owned(),
                zone,
            },
        );
        cx.widget_action(self.uid, KitDockLayoutAction::LayoutChanged(json.clone()));
        cx.widget_tree_mark_dirty(self.uid);
        self.redraw(cx);
        Ok(json)
    }

    pub fn close_panel(&mut self, cx: &mut Cx, panel_id: &str) -> bool {
        let closed = self.state.close_panel(panel_id);
        if closed {
            let json = self.state.to_json_pretty();
            cx.widget_action(
                self.uid,
                KitDockLayoutAction::PanelClosed(panel_id.to_owned()),
            );
            cx.widget_action(self.uid, KitDockLayoutAction::LayoutChanged(json));
            cx.widget_tree_mark_dirty(self.uid);
            self.redraw(cx);
        }
        closed
    }

    pub fn set_split_ratio(&mut self, cx: &mut Cx, split_path: &str, ratio: f64) -> Option<f64> {
        let out = self.state.set_split_ratio(split_path, ratio)?;
        let json = self.state.to_json_pretty();
        cx.widget_action(
            self.uid,
            KitDockLayoutAction::SplitRatioCommitted {
                split_path: split_path.to_owned(),
                ratio: out,
            },
        );
        cx.widget_action(self.uid, KitDockLayoutAction::LayoutChanged(json));
        self.redraw(cx);
        Some(out)
    }

    fn slot_widget_for_panel(&self, panel_id: &str) -> Option<WidgetRef> {
        if panel_id.is_empty() {
            return None;
        }
        if let Some(w) = self.dynamic_panels.get(panel_id) {
            return Some(w.clone());
        }
        for (id_ref, w_ref) in [
            (self.panel_0_id.as_ref(), &self.panel_0),
            (self.panel_1_id.as_ref(), &self.panel_1),
            (self.panel_2_id.as_ref(), &self.panel_2),
            (self.panel_3_id.as_ref(), &self.panel_3),
            (self.panel_4_id.as_ref(), &self.panel_4),
            (self.panel_5_id.as_ref(), &self.panel_5),
        ] {
            if id_ref == panel_id && !w_ref.is_empty() {
                return Some(w_ref.clone());
            }
        }
        None
    }

    fn has_degraded_banner(&self) -> bool {
        self.state.last_recovery().is_some_and(|r| r.degraded)
    }

    fn build_group_menu_options(&self, group_id: &str, active_panel: &str) -> Vec<SelectOption> {
        let mut opts = Vec::new();
        let groups = self.state.groups();
        let cur_group = groups.iter().find(|g| g.group_id == group_id);

        // If current group has > 1 tab, allow splitting `active_panel` out of its current group!
        if cur_group.is_some_and(|g| g.tabs.len() > 1) {
            for (zone, tag) in [
                (DockDropZone::Right, "right"),
                (DockDropZone::Bottom, "bottom"),
                (DockDropZone::Left, "left"),
                (DockDropZone::Top, "top"),
            ] {
                opts.push(SelectOption::new(
                    format!("move:{active_panel}:{group_id}:{tag}"),
                    format!("{} (current pane)", zone.label()),
                ));
            }
        }

        // Allow moving/splitting onto any sibling group!
        for other in groups.iter().filter(|g| g.group_id != group_id) {
            let target_title = self
                .state
                .panel_spec(&other.active)
                .map_or(other.active.as_str(), |s| s.title.as_str());
            opts.push(SelectOption::new(
                format!("move:{active_panel}:{}:center", other.group_id),
                format!("Dock as Tab in {target_title}"),
            ));
            opts.push(SelectOption::new(
                format!("move:{active_panel}:{}:right", other.group_id),
                format!("Split Right of {target_title}"),
            ));
            opts.push(SelectOption::new(
                format!("move:{active_panel}:{}:bottom", other.group_id),
                format!("Split Bottom of {target_title}"),
            ));
        }

        // Re-open any closed registered panel into this group!
        for spec in self.state.registered_panels() {
            if !self.state.root().contains_panel(&spec.id) {
                opts.push(SelectOption::new(
                    format!("reopen:{}:{group_id}", spec.id),
                    format!("Reopen panel: {}", spec.title),
                ));
            }
        }

        if active_panel != self.state.primary_panel_id()
            && self
                .state
                .panel_spec(active_panel)
                .is_none_or(|s| s.closable)
        {
            opts.push(SelectOption::new(
                format!("close:{active_panel}"),
                "Close active panel",
            ));
        }

        opts.push(SelectOption::new(
            "reset:default".to_owned(),
            "Reset layout to default",
        ));
        opts
    }

    fn open_dock_menu_for_group(
        &mut self,
        cx: &mut Cx,
        group_id: &str,
        active_panel: &str,
        btn: &WidgetRef,
    ) {
        if !self.enabled || !self.visible {
            return;
        }
        let options = self.build_group_menu_options(group_id, active_panel);
        if options.is_empty() {
            return;
        }
        let alive = self
            .alive_token
            .get_or_insert_with(|| Rc::new(Cell::new(true)))
            .clone();
        alive.set(true);
        self.open_menu_group_id = Some(group_id.to_owned());
        let trig_area = btn.area();
        let anchor_rect =
            KitHost::resolved_area_rect(cx, trig_area).unwrap_or_else(|| trig_area.rect(cx));
        KitHost::open_select_menu(
            cx,
            SelectMenuRequest {
                owner_uid: self.uid,
                owner_alive: Some(Rc::downgrade(&alive)),
                trigger_area: trig_area,
                anchor_rect,
                options,
                selected_id: String::new(),
                highlighted: Some(0),
                scroll_y: 0.0,
                opened_by_pointer_press: false,
            },
        );
    }

    pub(crate) fn commit_from_host(&mut self, cx: &mut Cx, chosen_id: &str) {
        self.open_menu_group_id = None;
        if chosen_id == "reset:default" {
            let _ = self.reset_to_default(cx);
            return;
        }
        if let Some(pid) = chosen_id.strip_prefix("close:") {
            let _ = self.close_panel(cx, pid);
            return;
        }
        if let Some(rest) = chosen_id.strip_prefix("reopen:") {
            let parts: Vec<&str> = rest.splitn(2, ':').collect();
            if parts.len() == 2 {
                let panel_id = parts[0];
                let group_id = parts[1];
                // Reinsert closed panel into `group_id` as active tab
                self.reopen_panel_in_group(cx, panel_id, group_id);
            }
            return;
        }
        if let Some(rest) = chosen_id.strip_prefix("move:") {
            let parts: Vec<&str> = rest.splitn(3, ':').collect();
            if parts.len() == 3 {
                let panel_id = parts[0];
                let target_group = parts[1];
                let zone = match parts[2] {
                    "left" => DockDropZone::Left,
                    "right" => DockDropZone::Right,
                    "top" => DockDropZone::Top,
                    "bottom" => DockDropZone::Bottom,
                    _ => DockDropZone::Center,
                };
                let _ = self.move_panel(cx, panel_id, target_group, zone, 0.38);
            }
        }
    }

    fn reopen_panel_in_group(&mut self, cx: &mut Cx, panel_id: &str, group_id: &str) {
        if self.state.panel_spec(panel_id).is_none() || self.state.root().contains_panel(panel_id) {
            return;
        }
        // Snapshot JSON, or mutate via restore / direct group append:
        let mut root = self.state.root().clone();
        if Self::append_to_group_node(&mut root, "root", group_id, panel_id) {
            let panels = self.state.registered_panels().to_vec();
            let prim = self.state.primary_panel_id().to_owned();
            let def = self.state.default_root().clone();
            let mut next = DockState::new(panels, prim, def);
            let tmp_state = DockState::new(
                self.state.registered_panels().to_vec(),
                self.state.primary_panel_id(),
                root,
            );
            let _ = next.restore_from_json(&tmp_state.to_json_pretty());
            self.state = next;
            let json = self.state.to_json_pretty();
            cx.widget_action(
                self.uid,
                KitDockLayoutAction::PanelActivated(panel_id.to_owned()),
            );
            cx.widget_action(self.uid, KitDockLayoutAction::LayoutChanged(json));
            cx.widget_tree_mark_dirty(self.uid);
            self.redraw(cx);
        }
    }

    fn append_to_group_node(
        node: &mut DockNode,
        cur_path: &str,
        target_path: &str,
        panel_id: &str,
    ) -> bool {
        match node {
            DockNode::Tabs { tabs, active } => {
                if cur_path == target_path {
                    tabs.push(panel_id.to_owned());
                    *active = panel_id.to_owned();
                    true
                } else {
                    false
                }
            }
            DockNode::Split { first, second, .. } => {
                Self::append_to_group_node(first, &format!("{cur_path}.0"), target_path, panel_id)
                    || Self::append_to_group_node(
                        second,
                        &format!("{cur_path}.1"),
                        target_path,
                        panel_id,
                    )
            }
        }
    }

    fn resolve_drop_target(
        &self,
        panel_id: &str,
        abs: DVec2,
    ) -> Option<(String, DockDropZone, Rect)> {
        for g in &self.drawn_groups {
            if !g.full_rect.contains(abs) {
                continue;
            }
            if g.tabs.len() == 1 && g.tabs[0] == panel_id {
                return None;
            }
            let r = g.full_rect;
            let rx = ((abs.x - r.pos.x) / r.size.x.max(1.0)).clamp(0.0, 1.0);
            let ry = ((abs.y - r.pos.y) / r.size.y.max(1.0)).clamp(0.0, 1.0);
            let (zone, preview) = if rx < 0.23 {
                (
                    DockDropZone::Left,
                    Rect {
                        pos: r.pos,
                        size: dvec2(r.size.x * 0.42, r.size.y),
                    },
                )
            } else if rx > 0.77 {
                (
                    DockDropZone::Right,
                    Rect {
                        pos: dvec2(r.pos.x + r.size.x * 0.58, r.pos.y),
                        size: dvec2(r.size.x * 0.42, r.size.y),
                    },
                )
            } else if ry < 0.26 {
                (
                    DockDropZone::Top,
                    Rect {
                        pos: r.pos,
                        size: dvec2(r.size.x, r.size.y * 0.42),
                    },
                )
            } else if ry > 0.74 {
                (
                    DockDropZone::Bottom,
                    Rect {
                        pos: dvec2(r.pos.x, r.pos.y + r.size.y * 0.58),
                        size: dvec2(r.size.x, r.size.y * 0.42),
                    },
                )
            } else if g.tabs.iter().any(|t| t == panel_id) {
                return None;
            } else {
                (
                    DockDropZone::Center,
                    Rect {
                        pos: dvec2(r.pos.x + 6.0, r.pos.y + 6.0),
                        size: dvec2((r.size.x - 12.0).max(20.0), (r.size.y - 12.0).max(20.0)),
                    },
                )
            };
            return Some((g.group_id.clone(), zone, preview));
        }
        None
    }

    fn ensure_menu_btn_pool(&mut self, cx: &mut Cx, needed: usize) {
        if self.menu_btn_pool.len() >= needed || self.menu_btn_template.is_zero() {
            return;
        }
        let tpl = self.menu_btn_template.as_object();
        while self.menu_btn_pool.len() < needed {
            let w = cx.with_vm(|vm| WidgetRef::script_from_value(vm, tpl.into()));
            self.menu_btn_pool.push(w);
        }
    }

    fn draw_node_recursive(
        &mut self,
        cx: &mut Cx2d,
        scope: &mut Scope,
        node: &DockNode,
        path: &str,
        rect: Rect,
        btn_cursor: &mut usize,
    ) {
        if rect.size.x < 12.0 || rect.size.y < 12.0 {
            return;
        }
        match node {
            DockNode::Split {
                axis,
                ratio,
                first,
                second,
            } => {
                let hit_px = MD.splitter_hit_px as f64;
                let (r_first, r_bar, r_second) = match axis {
                    DockAxis::Horizontal => {
                        let usable = (rect.size.x - hit_px).max(16.0);
                        let min_p = MD.min_pane_px.min(usable * 0.45);
                        let w1 = (usable * (*ratio)).clamp(min_p, (usable - min_p).max(min_p));
                        let w2 = (usable - w1).max(8.0);
                        (
                            Rect {
                                pos: rect.pos,
                                size: dvec2(w1, rect.size.y),
                            },
                            Rect {
                                pos: dvec2(rect.pos.x + w1, rect.pos.y),
                                size: dvec2(hit_px, rect.size.y),
                            },
                            Rect {
                                pos: dvec2(rect.pos.x + w1 + hit_px, rect.pos.y),
                                size: dvec2(w2, rect.size.y),
                            },
                        )
                    }
                    DockAxis::Vertical => {
                        let usable = (rect.size.y - hit_px).max(16.0);
                        let min_p = (MD.min_pane_px * 0.75).min(usable * 0.45);
                        let h1 = (usable * (*ratio)).clamp(min_p, (usable - min_p).max(min_p));
                        let h2 = (usable - h1).max(8.0);
                        (
                            Rect {
                                pos: rect.pos,
                                size: dvec2(rect.size.x, h1),
                            },
                            Rect {
                                pos: dvec2(rect.pos.x, rect.pos.y + h1),
                                size: dvec2(rect.size.x, hit_px),
                            },
                            Rect {
                                pos: dvec2(rect.pos.x, rect.pos.y + h1 + hit_px),
                                size: dvec2(rect.size.x, h2),
                            },
                        )
                    }
                };

                self.draw_node_recursive(
                    cx,
                    scope,
                    first,
                    &format!("{path}.0"),
                    r_first,
                    btn_cursor,
                );

                let is_dragging = self
                    .splitter_drag
                    .as_ref()
                    .is_some_and(|d| d.split_path == path);
                self.draw_splitter.vertical = if *axis == DockAxis::Vertical {
                    1.0
                } else {
                    0.0
                };
                self.draw_splitter.active = if is_dragging { 1.0 } else { 0.0 };
                self.draw_splitter.draw_abs(cx, r_bar);
                self.drawn_splitters.push(DrawnSplitterHit {
                    split_path: path.to_owned(),
                    axis: *axis,
                    parent_rect: rect,
                    bar_rect: r_bar,
                    ratio: *ratio,
                });

                self.draw_node_recursive(
                    cx,
                    scope,
                    second,
                    &format!("{path}.1"),
                    r_second,
                    btn_cursor,
                );
            }
            DockNode::Tabs { tabs, active } => {
                self.drawn_groups.push(DrawnGroupHit {
                    group_id: path.to_owned(),
                    tabs: tabs.clone(),
                    full_rect: rect,
                });

                let bar_h = (MD.tab_bar_height_px as f64).min(rect.size.y);
                let header_rect = Rect {
                    pos: rect.pos,
                    size: dvec2(rect.size.x, bar_h),
                };
                self.draw_header.is_warning = 0.0;
                self.draw_header.draw_abs(cx, header_rect);

                // Draw tabs on left + keyboard-accessible `"Dock ▾"` button on right
                let tabs_right = rect.pos.x + (rect.size.x - 62.0).max(42.0);
                let mut tx = rect.pos.x + 6.0;
                let tab_h = MD.tab_height_px as f64;
                let ty = rect.pos.y + ((bar_h - tab_h) * 0.5).max(1.0);

                for pid in tabs {
                    if tx >= tabs_right {
                        break;
                    }
                    let title = self
                        .state
                        .panel_spec(pid)
                        .map_or(pid.as_str(), |s| s.title.as_str());
                    let can_close = pid != self.state.primary_panel_id()
                        && self.state.panel_spec(pid).is_none_or(|s| s.closable);
                    let is_act = pid == active;
                    let is_hov = self.hovered_tab.as_deref() == Some(pid.as_str());

                    let tlaid = self.draw_tab_text.layout(
                        cx.cx.cx,
                        0.0,
                        0.0,
                        None,
                        false,
                        Align::default(),
                        title,
                    );
                    let tw = (tlaid.size_in_lpxs.width * self.draw_tab_text.font_scale) as f64;
                    let th = (tlaid.size_in_lpxs.height * self.draw_tab_text.font_scale) as f64;
                    let close_extra = if can_close { 18.0 } else { 0.0 };
                    let pill_w = (tw + 18.0 + close_extra).min((tabs_right - tx).max(28.0));
                    let show_close = can_close && pill_w >= 48.0;
                    let text_right_pad = if show_close { 22.0 } else { 8.0 };
                    let pill_rect = Rect {
                        pos: dvec2(tx, ty),
                        size: dvec2(pill_w, tab_h),
                    };

                    self.draw_tab.active = if is_act { 1.0 } else { 0.0 };
                    self.draw_tab.hover = if is_hov && self.enabled { 1.0 } else { 0.0 };
                    self.draw_tab.focused = 0.0;
                    self.draw_tab.draw_abs(cx, pill_rect);

                    self.draw_tab_text.color = if is_act {
                        self.fg_color
                    } else {
                        self.muted_color
                    };
                    cx.begin_turtle(
                        Walk {
                            abs_pos: Some(pill_rect.pos),
                            width: Size::Fixed((pill_w - text_right_pad).max(12.0)),
                            height: Size::Fixed(tab_h),
                            ..Default::default()
                        },
                        Layout {
                            padding: Inset {
                                left: 9.0,
                                top: ((tab_h - th) * 0.5).max(0.0),
                                ..Default::default()
                            },
                            clip_x: true,
                            clip_y: true,
                            ..Default::default()
                        },
                    );
                    self.draw_tab_text
                        .draw_walk_laidout(cx, Walk::fit(), &tlaid);
                    cx.end_turtle();

                    let close_rect = if show_close {
                        let cx_pos = pill_rect.pos.x + pill_w - 17.0;
                        let cy_pos = pill_rect.pos.y + (tab_h - 14.0) * 0.5;
                        let xlaid = self.draw_tab_text.layout(
                            cx.cx.cx,
                            0.0,
                            0.0,
                            None,
                            false,
                            Align::default(),
                            "×",
                        );
                        let xh = (xlaid.size_in_lpxs.height * self.draw_tab_text.font_scale) as f64;
                        self.draw_tab_text.color = self.muted_color;
                        cx.begin_turtle(
                            Walk {
                                abs_pos: Some(dvec2(cx_pos + 3.0, pill_rect.pos.y)),
                                width: Size::Fixed(14.0),
                                height: Size::Fixed(tab_h),
                                ..Default::default()
                            },
                            Layout {
                                padding: Inset {
                                    top: ((tab_h - xh) * 0.5).max(0.0),
                                    ..Default::default()
                                },
                                ..Default::default()
                            },
                        );
                        self.draw_tab_text
                            .draw_walk_laidout(cx, Walk::fit(), &xlaid);
                        cx.end_turtle();
                        Some(Rect {
                            pos: dvec2(cx_pos, cy_pos),
                            size: dvec2(14.0, 14.0),
                        })
                    } else {
                        None
                    };

                    self.drawn_tabs.push(DrawnTabHit {
                        panel_id: pid.clone(),
                        pill_rect,
                        close_rect,
                    });
                    tx += pill_w + 4.0;
                }

                // Right-aligned keyboard-focusable `"Dock ▾"` menu button for this group
                self.ensure_menu_btn_pool(cx.cx.cx, *btn_cursor + 1);
                if let Some(btn) = self.menu_btn_pool.get(*btn_cursor).cloned() {
                    *btn_cursor += 1;
                    btn.as_button().set_disabled(cx.cx.cx, !self.enabled);
                    let btn_x = (rect.pos.x + rect.size.x - 64.0).max(rect.pos.x + 4.0);
                    let btn_y = rect.pos.y + ((bar_h - 24.0) * 0.5).max(1.0);
                    cx.begin_turtle(
                        Walk {
                            abs_pos: Some(dvec2(btn_x, btn_y)),
                            width: Size::Fixed(58.0),
                            height: Size::Fixed(24.0),
                            ..Default::default()
                        },
                        Layout {
                            align: Align { x: 1.0, y: 0.5 },
                            clip_x: false,
                            clip_y: false,
                            ..Default::default()
                        },
                    );
                    let bw = btn.walk(cx.cx.cx);
                    let _ = btn.draw_walk(cx, scope, bw);
                    cx.end_turtle();
                    self.mounted_menu_btns
                        .push((path.to_owned(), active.clone(), btn));
                }

                // Active panel content body
                let body_y = rect.pos.y + bar_h;
                let body_h = (rect.size.y - bar_h).max(12.0);
                let body_rect = Rect {
                    pos: dvec2(rect.pos.x, body_y),
                    size: dvec2(rect.size.x, body_h),
                };

                if let Some(slot_w) = self.slot_widget_for_panel(active) {
                    slot_w.set_visible(cx.cx.cx, true);
                    cx.begin_turtle(
                        Walk {
                            abs_pos: Some(body_rect.pos),
                            width: Size::Fixed(body_rect.size.x),
                            height: Size::Fixed(body_rect.size.y),
                            ..Default::default()
                        },
                        Layout {
                            padding: Inset {
                                left: 8.0,
                                right: 8.0,
                                top: 8.0,
                                bottom: 8.0,
                            },
                            clip_x: true,
                            clip_y: true,
                            ..Default::default()
                        },
                    );
                    let sw = Walk::fill();
                    let _ = slot_w.draw_walk(cx, scope, sw);
                    cx.end_turtle();
                    self.mounted_panel_widgets.push(slot_w);
                } else {
                    let (title, sub) = match self.state.panel_spec(active) {
                        Some(spec) => (
                            format!("{} ({})", spec.title, spec.id),
                            if spec.subtitle.is_empty() {
                                format!(
                                    "Pane {} · Drag tab pill to split/re-dock, or use Dock ▾ via keyboard.",
                                    path
                                )
                            } else {
                                spec.subtitle.clone()
                            },
                        ),
                        None => (active.clone(), format!("Pane {path}")),
                    };
                    cx.begin_turtle(
                        Walk {
                            abs_pos: Some(body_rect.pos),
                            width: Size::Fixed(body_rect.size.x),
                            height: Size::Fixed(body_rect.size.y),
                            ..Default::default()
                        },
                        Layout {
                            flow: Flow::Down,
                            padding: Inset {
                                left: 14.0,
                                right: 14.0,
                                top: 12.0,
                                bottom: 12.0,
                            },
                            spacing: 6.0,
                            clip_x: true,
                            clip_y: true,
                            ..Default::default()
                        },
                    );
                    let max_w = (body_rect.size.x - 28.0).max(24.0);
                    let tlaid = self.draw_panel_title.layout(
                        cx.cx.cx,
                        0.0,
                        0.0,
                        Some((max_w as f32) / self.draw_panel_title.font_scale.max(0.0001)),
                        false,
                        Align::default(),
                        &title,
                    );
                    self.draw_panel_title
                        .draw_walk_laidout(cx, Walk::fit(), &tlaid);

                    let slaid = self.draw_panel_sub.layout(
                        cx.cx.cx,
                        0.0,
                        0.0,
                        Some((max_w as f32) / self.draw_panel_sub.font_scale.max(0.0001)),
                        true,
                        Align::default(),
                        &sub,
                    );
                    self.draw_panel_sub
                        .draw_walk_laidout(cx, Walk::fit(), &slaid);
                    cx.end_turtle();
                }
            }
        }
    }
}

impl ScriptHook for KitDockLayout {
    fn on_after_apply(
        &mut self,
        _vm: &mut ScriptVm,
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
            self.state = DockState::default();
        } else if is_reload && self.seeded {
            self.visible = self.runtime_visible;
            self.enabled = self.runtime_enabled;
            self.menu_btn_pool.clear();
            self.mounted_menu_btns.clear();
        } else {
            self.runtime_visible = self.visible;
            self.runtime_enabled = self.enabled;
        }
        if let Some(tok) = &self.alive_token {
            tok.set(self.visible && self.enabled);
        }
    }
}

impl WidgetNode for KitDockLayout {
    fn widget_uid(&self) -> WidgetUid {
        self.uid
    }

    fn walk(&mut self, _cx: &mut Cx) -> Walk {
        self.walk
    }

    fn area(&self) -> Area {
        self.draw_surface.area()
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
                self.splitter_drag = None;
                self.tab_drag = None;
                KitHost::close_select_menu(cx, Some(self.uid), false, false);
            }
            self.redraw(cx);
        }
    }

    fn redraw(&mut self, cx: &mut Cx) {
        self.draw_surface.redraw(cx);
        self.recovery_reset_btn.redraw(cx);
        for (_, _, btn) in &self.mounted_menu_btns {
            btn.redraw(cx);
        }
        for pw in &self.mounted_panel_widgets {
            pw.redraw(cx);
        }
    }

    fn children(&self, visit: &mut dyn FnMut(LiveId, WidgetRef)) {
        if !self.visible {
            return;
        }
        if self.has_degraded_banner() {
            visit(
                live_id!(recovery_reset_btn),
                self.recovery_reset_btn.clone(),
            );
        }
        for (i, (_, _, btn)) in self.mounted_menu_btns.iter().enumerate() {
            visit(LiveId::from_num(live_id!(dmenu).0, i as u64), btn.clone());
        }
        for (slot_id, w_ref) in [
            (live_id!(panel_0), &self.panel_0),
            (live_id!(panel_1), &self.panel_1),
            (live_id!(panel_2), &self.panel_2),
            (live_id!(panel_3), &self.panel_3),
            (live_id!(panel_4), &self.panel_4),
            (live_id!(panel_5), &self.panel_5),
        ] {
            if !w_ref.is_empty() {
                visit(slot_id, w_ref.clone());
            }
        }
        for (i, pw) in self.dynamic_panels.values().enumerate() {
            if !pw.is_empty() {
                visit(LiveId::from_num(live_id!(dpanel).0, i as u64), pw.clone());
            }
        }
    }

    fn find_widgets_from_point(&self, cx: &Cx, point: DVec2, found: &mut dyn FnMut(&WidgetRef)) {
        if !self.visible {
            return;
        }
        if self.has_degraded_banner() {
            self.recovery_reset_btn
                .find_widgets_from_point(cx, point, found);
        }
        for (_, _, btn) in &self.mounted_menu_btns {
            btn.find_widgets_from_point(cx, point, found);
        }
        for pw in &self.mounted_panel_widgets {
            pw.find_widgets_from_point(cx, point, found);
        }
    }

    fn selection_text_len(&self) -> usize {
        if !self.visible {
            return 0;
        }
        let parts = crate::selection::collect_child_selection_parts(
            self.mounted_panel_widgets
                .iter()
                .map(|pw| (pw.clone(), "\n")),
        );
        crate::selection::parts_text_len(&parts)
    }

    fn selection_point_to_char_index(&self, cx: &Cx, abs: DVec2) -> Option<usize> {
        if !self.visible {
            return None;
        }
        let parts = crate::selection::collect_child_selection_parts(
            self.mounted_panel_widgets
                .iter()
                .map(|pw| (pw.clone(), "\n")),
        );
        crate::selection::parts_point_to_char_index(cx, self.draw_surface.area(), &parts, abs)
    }

    fn selection_set(&mut self, anchor: usize, cursor: usize) {
        let parts = crate::selection::collect_child_selection_parts(
            self.mounted_panel_widgets
                .iter()
                .map(|pw| (pw.clone(), "\n")),
        );
        crate::selection::parts_selection_set(&parts, anchor, cursor);
    }

    fn selection_clear(&mut self) {
        crate::selection::parts_selection_clear(self.mounted_panel_widgets.iter().cloned());
    }

    fn selection_select_all(&mut self) {
        let parts = crate::selection::collect_child_selection_parts(
            self.mounted_panel_widgets
                .iter()
                .map(|pw| (pw.clone(), "\n")),
        );
        crate::selection::parts_selection_select_all(&parts);
    }

    fn selection_get_text_for_range(&self, start: usize, end: usize) -> String {
        if !self.visible {
            return String::new();
        }
        let parts = crate::selection::collect_child_selection_parts(
            self.mounted_panel_widgets
                .iter()
                .map(|pw| (pw.clone(), "\n")),
        );
        crate::selection::parts_get_text_for_range(&parts, start, end)
    }

    fn selection_get_full_text(&self) -> String {
        if !self.visible {
            return String::new();
        }
        let parts = crate::selection::collect_child_selection_parts(
            self.mounted_panel_widgets
                .iter()
                .map(|pw| (pw.clone(), "\n")),
        );
        crate::selection::parts_get_full_text(&parts)
    }
}

impl Widget for KitDockLayout {
    fn semantics(&self, _cx: &Cx, node: &mut a11y_tree::Node) {
        node.role = a11y_tree::Role::Group;
        node.states.set(a11y_tree::States::HIDDEN, !self.visible);
        node.states.set(a11y_tree::States::DISABLED, !self.enabled);
        let base = {
            let s = self.a11y_name.as_ref().trim();
            if s.is_empty() {
                "Dock layout"
            } else {
                s
            }
        };
        let groups = self.state.groups();
        let active_list: Vec<&str> = groups.iter().map(|g| g.active.as_str()).collect();
        let summary = format!(
            "{base} ({} panes: {}{})",
            groups.len(),
            active_list.join(", "),
            if self.has_degraded_banner() {
                " · degraded recovery"
            } else {
                ""
            }
        );
        makepad_platform::a11y::set_string(&mut node.name, &summary);
    }

    fn is_interactive(&self) -> bool {
        false
    }

    fn handle_event(&mut self, cx: &mut Cx, event: &Event, scope: &mut Scope) {
        if !self.visible || !self.enabled {
            return;
        }

        // 1. Degraded recovery banner "Reset default" button
        if self.has_degraded_banner() {
            let r_acts = cx.capture_actions(|cx| {
                self.recovery_reset_btn.handle_event(cx, event, scope);
            });
            if self.recovery_reset_btn.as_button().clicked(&r_acts) {
                let _ = self.reset_to_default(cx);
                return;
            }
        }

        // 2. Per-group `"Dock ▾"` keyboard/pointer menu buttons (suppress KeyDown/KeyUp while
        //    KitHost menu is open or just closed so ReturnKey KeyUp doesn't re-open the menu!)
        let suppress_btn_keys = (KitHost::is_select_menu_open(cx, self.uid)
            || KitHost::menu_just_closed_for(cx, self.uid))
            && matches!(event, Event::KeyDown(_) | Event::KeyUp(_));
        if !suppress_btn_keys {
            let btns_snapshot = self.mounted_menu_btns.clone();
            for (gid, active_pid, btn) in btns_snapshot {
                let b_acts = cx.capture_actions(|cx| {
                    btn.handle_event(cx, event, scope);
                });
                if btn.as_button().clicked(&b_acts) {
                    if KitHost::is_select_menu_open(cx, self.uid) {
                        KitHost::close_select_menu(cx, Some(self.uid), true, false);
                    } else {
                        self.open_dock_menu_for_group(cx, &gid, &active_pid, &btn);
                    }
                    return;
                }
            }
        }

        // 3. Forward events to mounted live panel child widgets first (when not dragging splitter/tab)
        if self.splitter_drag.is_none() && !self.tab_drag.as_ref().is_some_and(|d| d.dragging) {
            let panels_snapshot = self.mounted_panel_widgets.clone();
            for pw in panels_snapshot {
                pw.handle_event(cx, event, scope);
            }
        }

        // 4. Splitter drag, tab drag-to-dock, Escape cancel, tab click & close
        match event {
            Event::KeyDown(ke) if ke.key_code == KeyCode::Escape && !ke.is_repeat => {
                if let Some(drag) = self.splitter_drag.take() {
                    let _ = self
                        .state
                        .set_split_ratio(&drag.split_path, drag.initial_ratio);
                    self.redraw(cx);
                    return;
                }
                if self.tab_drag.take().is_some() {
                    self.redraw(cx);
                }
            }
            Event::MouseMove(mm) => {
                if let Some(mut drag) = self.splitter_drag.clone() {
                    let hit_px = MD.splitter_hit_px as f64;
                    let ratio = match drag.axis {
                        DockAxis::Horizontal => {
                            let usable = (drag.parent_rect.size.x - hit_px).max(16.0);
                            (mm.abs.x - drag.parent_rect.pos.x - hit_px * 0.5) / usable
                        }
                        DockAxis::Vertical => {
                            let usable = (drag.parent_rect.size.y - hit_px).max(16.0);
                            (mm.abs.y - drag.parent_rect.pos.y - hit_px * 0.5) / usable
                        }
                    }
                    .clamp(MIN_DOCK_RATIO, MAX_DOCK_RATIO);
                    if let Some(applied) = self.state.set_split_ratio(&drag.split_path, ratio) {
                        drag.last_ratio = applied;
                        self.splitter_drag = Some(drag.clone());
                        self.redraw(cx);
                    }
                    cx.set_cursor(match drag.axis {
                        DockAxis::Horizontal => MouseCursor::ColResize,
                        DockAxis::Vertical => MouseCursor::RowResize,
                    });
                    return;
                }
                if let Some(mut tdrag) = self.tab_drag.clone() {
                    if !tdrag.dragging && (mm.abs - tdrag.start_pos).length() >= 6.0 {
                        tdrag.dragging = true;
                    }
                    if tdrag.dragging {
                        tdrag.hover_target = self.resolve_drop_target(&tdrag.panel_id, mm.abs);
                        self.tab_drag = Some(tdrag);
                        cx.set_cursor(MouseCursor::Grabbing);
                        self.redraw(cx);
                        return;
                    }
                }

                // Hover cursor feedback on splitters & tabs
                if let Some(sp) = self
                    .drawn_splitters
                    .iter()
                    .find(|s| s.bar_rect.contains(mm.abs))
                {
                    cx.set_cursor(match sp.axis {
                        DockAxis::Horizontal => MouseCursor::ColResize,
                        DockAxis::Vertical => MouseCursor::RowResize,
                    });
                }
                let next_hov = self
                    .drawn_tabs
                    .iter()
                    .find(|t| t.pill_rect.contains(mm.abs))
                    .map(|t| t.panel_id.clone());
                if next_hov != self.hovered_tab {
                    self.hovered_tab = next_hov;
                    self.redraw(cx);
                }
            }
            Event::MouseDown(md) if md.button.is_primary() && cx.sweep_lock_area().is_none() => {
                // Ignore clicks hitting `"Dock ▾"` or `"Reset default"` buttons
                if self
                    .mounted_menu_btns
                    .iter()
                    .any(|(_, _, b)| b.area().rect(cx).contains(md.abs))
                    || (self.has_degraded_banner()
                        && self.recovery_reset_btn.area().rect(cx).contains(md.abs))
                {
                    return;
                }
                // Check splitter hit (including double-click 0.5 reset!)
                if let Some(sp) = self
                    .drawn_splitters
                    .iter()
                    .find(|s| s.bar_rect.contains(md.abs))
                    .cloned()
                {
                    let is_dbl =
                        self.last_splitter_click
                            .as_ref()
                            .is_some_and(|(prev_p, prev_t)| {
                                prev_p == &sp.split_path
                                    && md.time >= *prev_t
                                    && (md.time - *prev_t) <= 0.42
                            });
                    self.last_splitter_click = Some((sp.split_path.clone(), md.time));
                    if is_dbl {
                        self.last_splitter_click = None;
                        let _ = self.set_split_ratio(cx, &sp.split_path, 0.5);
                    } else {
                        cx.claim_finger_drag(live_id!(mouse).into());
                        self.splitter_drag = Some(SplitterDrag {
                            split_path: sp.split_path,
                            axis: sp.axis,
                            parent_rect: sp.parent_rect,
                            initial_ratio: sp.ratio,
                            last_ratio: sp.ratio,
                        });
                        self.redraw(cx);
                    }
                    return;
                }
                // Check tab close `×` or tab activate + drag-to-dock start!
                if let Some(thit) = self
                    .drawn_tabs
                    .iter()
                    .find(|t| t.pill_rect.contains(md.abs))
                    .cloned()
                {
                    if thit.close_rect.is_some_and(|cr| cr.contains(md.abs)) {
                        let _ = self.close_panel(cx, &thit.panel_id);
                        return;
                    }
                    let _ = self.activate_panel(cx, &thit.panel_id);
                    cx.claim_finger_drag(live_id!(mouse).into());
                    self.tab_drag = Some(TabDrag {
                        panel_id: thit.panel_id,
                        start_pos: md.abs,
                        dragging: false,
                        hover_target: None,
                    });
                }
            }
            Event::MouseUp(_) => {
                if let Some(drag) = self.splitter_drag.take() {
                    if (drag.last_ratio - drag.initial_ratio).abs() > 1e-4 {
                        let json = self.state.to_json_pretty();
                        cx.widget_action(
                            self.uid,
                            KitDockLayoutAction::SplitRatioCommitted {
                                split_path: drag.split_path,
                                ratio: drag.last_ratio,
                            },
                        );
                        cx.widget_action(self.uid, KitDockLayoutAction::LayoutChanged(json));
                    }
                    self.redraw(cx);
                }
                if let Some(tdrag) = self.tab_drag.take() {
                    if tdrag.dragging {
                        if let Some((target_gid, zone, _)) = tdrag.hover_target {
                            let _ = self.move_panel(cx, &tdrag.panel_id, &target_gid, zone, 0.38);
                        }
                        self.redraw(cx);
                    }
                }
            }
            Event::WindowLostFocus(_) => {
                if let Some(drag) = self.splitter_drag.take() {
                    let _ = self
                        .state
                        .set_split_ratio(&drag.split_path, drag.initial_ratio);
                    self.redraw(cx);
                }
                if self.tab_drag.take().is_some() {
                    self.redraw(cx);
                }
            }
            _ => {}
        }
    }

    fn draw_walk(&mut self, cx: &mut Cx2d, scope: &mut Scope, walk: Walk) -> DrawStep {
        if !self.visible {
            return DrawStep::done();
        }
        let prev_btns = self.mounted_menu_btns.len();
        let prev_panels = self.mounted_panel_widgets.len();
        self.mounted_menu_btns.clear();
        self.mounted_panel_widgets.clear();
        self.drawn_tabs.clear();
        self.drawn_groups.clear();
        self.drawn_splitters.clear();

        for slot_w in [
            &self.panel_0,
            &self.panel_1,
            &self.panel_2,
            &self.panel_3,
            &self.panel_4,
            &self.panel_5,
        ]
        .into_iter()
        .chain(self.dynamic_panels.values())
        {
            if !slot_w.is_empty() {
                slot_w.set_visible(cx.cx.cx, false);
            }
        }

        self.draw_surface.focus = 0.0;
        self.draw_surface.begin(
            cx,
            walk,
            Layout {
                flow: Flow::Down,
                padding: Inset {
                    left: 1.0,
                    right: 1.0,
                    top: 1.0,
                    bottom: 1.0,
                },
                clip_x: true,
                clip_y: true,
                ..Default::default()
            },
        );

        let inner_origin = cx.turtle().pos();
        let inner_w = cx.turtle().inner_width().max(80.0);
        let inner_h = cx.turtle().inner_height().max(80.0);

        // Optional degraded recovery banner at top (`"Reset default"`)
        let banner_h = if self.has_degraded_banner() {
            36.0
        } else {
            0.0
        };
        if let Some(rep) = self.state.last_recovery().filter(|r| r.degraded).cloned() {
            let banner_rect = Rect {
                pos: inner_origin,
                size: dvec2(inner_w, banner_h),
            };
            self.draw_header.is_warning = 1.0;
            self.draw_header.draw_abs(cx, banner_rect);

            let detail = if let Some(reason) = &rep.fatal_reason {
                format!("Recovered degraded layout ({reason}) — core workspace preserved")
            } else if !rep.missing_panels.is_empty() {
                format!(
                    "Recovered degraded layout (missing plugin: {}) — core workspace preserved",
                    rep.missing_panels.join(", ")
                )
            } else {
                "Recovered migrated/clamped dock snapshot — core workspace preserved".to_owned()
            };
            let max_tw = (inner_w - 130.0).max(40.0);
            let blaid = self.draw_banner_text.layout(
                cx.cx.cx,
                0.0,
                0.0,
                Some((max_tw as f32) / self.draw_banner_text.font_scale.max(0.0001)),
                false,
                Align::default(),
                &detail,
            );
            let bth = (blaid.size_in_lpxs.height * self.draw_banner_text.font_scale) as f64;
            cx.begin_turtle(
                Walk {
                    abs_pos: Some(inner_origin),
                    width: Size::Fixed(max_tw + 12.0),
                    height: Size::Fixed(banner_h),
                    ..Default::default()
                },
                Layout {
                    padding: Inset {
                        left: 12.0,
                        top: ((banner_h - bth) * 0.5).max(0.0),
                        ..Default::default()
                    },
                    clip_x: true,
                    clip_y: true,
                    ..Default::default()
                },
            );
            self.draw_banner_text
                .draw_walk_laidout(cx, Walk::fit(), &blaid);
            cx.end_turtle();

            self.recovery_reset_btn
                .as_button()
                .set_disabled(cx.cx.cx, !self.enabled);
            cx.begin_turtle(
                Walk {
                    abs_pos: Some(dvec2(
                        (inner_origin.x + inner_w - 114.0).max(inner_origin.x + 8.0),
                        inner_origin.y + (banner_h - 24.0) * 0.5,
                    )),
                    width: Size::Fixed(106.0),
                    height: Size::Fixed(24.0),
                    ..Default::default()
                },
                Layout {
                    align: Align { x: 1.0, y: 0.5 },
                    clip_x: false,
                    clip_y: false,
                    ..Default::default()
                },
            );
            let rw = self.recovery_reset_btn.walk(cx.cx.cx);
            let _ = self.recovery_reset_btn.draw_walk(cx, scope, rw);
            cx.end_turtle();
        }

        let tree_rect = Rect {
            pos: dvec2(inner_origin.x, inner_origin.y + banner_h),
            size: dvec2(inner_w, (inner_h - banner_h).max(24.0)),
        };
        let root_clone = self.state.root().clone();
        let mut btn_cursor = 0usize;
        self.draw_node_recursive(cx, scope, &root_clone, "root", tree_rect, &mut btn_cursor);

        // Draw live drag-and-drop preview overlay when dragging a tab onto a drop zone!
        if let Some((_, _, preview_rect)) = self
            .tab_drag
            .as_ref()
            .filter(|d| d.dragging)
            .and_then(|d| d.hover_target.as_ref())
        {
            self.draw_drop_zone.draw_abs(cx, *preview_rect);
        }

        if self.mounted_menu_btns.len() != prev_btns
            || self.mounted_panel_widgets.len() != prev_panels
        {
            cx.cx.widget_tree_mark_dirty(self.uid);
        }

        let _ = navigation::is_keyboard_modality(cx.cx.cx);
        self.draw_surface.end(cx);
        DrawStep::done()
    }
}

impl KitDockLayoutRef {
    pub fn panel_activated(&self, actions: &Actions) -> Option<String> {
        let uid = self.borrow()?.widget_uid();
        for act in actions.filter_widget_actions_cast::<KitDockLayoutAction>(uid) {
            if let KitDockLayoutAction::PanelActivated(id) = act {
                return Some(id);
            }
        }
        None
    }

    pub fn panel_closed(&self, actions: &Actions) -> Option<String> {
        let uid = self.borrow()?.widget_uid();
        for act in actions.filter_widget_actions_cast::<KitDockLayoutAction>(uid) {
            if let KitDockLayoutAction::PanelClosed(id) = act {
                return Some(id);
            }
        }
        None
    }

    pub fn panel_moved(&self, actions: &Actions) -> Option<(String, String, DockDropZone)> {
        let uid = self.borrow()?.widget_uid();
        for act in actions.filter_widget_actions_cast::<KitDockLayoutAction>(uid) {
            if let KitDockLayoutAction::PanelMoved {
                panel_id,
                target_group_id,
                zone,
            } = act
            {
                return Some((panel_id, target_group_id, zone));
            }
        }
        None
    }

    pub fn split_ratio_committed(&self, actions: &Actions) -> Option<(String, f64)> {
        let uid = self.borrow()?.widget_uid();
        for act in actions.filter_widget_actions_cast::<KitDockLayoutAction>(uid) {
            if let KitDockLayoutAction::SplitRatioCommitted { split_path, ratio } = act {
                return Some((split_path, ratio));
            }
        }
        None
    }

    pub fn layout_changed(&self, actions: &Actions) -> Option<String> {
        let uid = self.borrow()?.widget_uid();
        for act in actions.filter_widget_actions_cast::<KitDockLayoutAction>(uid) {
            if let KitDockLayoutAction::LayoutChanged(json) = act {
                return Some(json);
            }
        }
        None
    }

    pub fn degraded_recovered(&self, actions: &Actions) -> Option<DockRecoveryReport> {
        let uid = self.borrow()?.widget_uid();
        for act in actions.filter_widget_actions_cast::<KitDockLayoutAction>(uid) {
            if let KitDockLayoutAction::DegradedRecovered(rep) = act {
                return Some(rep);
            }
        }
        None
    }

    pub fn reset_triggered(&self, actions: &Actions) -> Option<String> {
        let uid = self.borrow()?.widget_uid();
        for act in actions.filter_widget_actions_cast::<KitDockLayoutAction>(uid) {
            if let KitDockLayoutAction::ResetToDefault(json) = act {
                return Some(json);
            }
        }
        None
    }

    pub fn groups(&self) -> Vec<FlatDockGroup> {
        self.borrow().map_or_else(Vec::new, |inner| inner.groups())
    }

    pub fn last_recovery(&self) -> Option<DockRecoveryReport> {
        self.borrow()
            .and_then(|inner| inner.last_recovery().cloned())
    }

    pub fn to_json_pretty(&self) -> String {
        self.borrow()
            .map_or_else(String::new, |inner| inner.to_json_pretty())
    }

    pub fn set_enabled(&self, cx: &mut Cx, enabled: bool) {
        if let Some(mut inner) = self.borrow_mut() {
            inner.set_enabled(cx, enabled);
        }
    }

    pub fn configure(
        &self,
        cx: &mut Cx,
        panels: Vec<DockPanelSpec>,
        primary_panel_id: &str,
        default_root: DockNode,
    ) {
        if let Some(mut inner) = self.borrow_mut() {
            inner.configure(cx, panels, primary_panel_id, default_root);
        }
    }

    pub fn set_panels(&self, cx: &mut Cx, panels: Vec<DockPanelSpec>, primary_panel_id: &str) {
        if let Some(mut inner) = self.borrow_mut() {
            inner.set_panels(cx, panels, primary_panel_id);
        }
    }

    pub fn set_key_migrations(&self, migrations: BTreeMap<String, String>) {
        if let Some(mut inner) = self.borrow_mut() {
            inner.set_key_migrations(migrations);
        }
    }

    pub fn bind_panel_widget(&self, cx: &mut Cx, panel_id: impl Into<String>, widget: WidgetRef) {
        if let Some(mut inner) = self.borrow_mut() {
            inner.bind_panel_widget(cx, panel_id, widget);
        }
    }

    pub fn restore_from_json(&self, cx: &mut Cx, raw_json: &str) -> DockRecoveryReport {
        self.borrow_mut()
            .map_or_else(DockRecoveryReport::default, |mut inner| {
                inner.restore_from_json(cx, raw_json)
            })
    }

    pub fn reset_to_default(&self, cx: &mut Cx) -> String {
        self.borrow_mut()
            .map_or_else(String::new, |mut inner| inner.reset_to_default(cx))
    }

    pub fn activate_panel(&self, cx: &mut Cx, panel_id: &str) -> bool {
        self.borrow_mut()
            .is_some_and(|mut inner| inner.activate_panel(cx, panel_id))
    }

    pub fn move_panel(
        &self,
        cx: &mut Cx,
        panel_id: &str,
        target_group_id: &str,
        zone: DockDropZone,
        split_ratio: f64,
    ) -> Result<String, DockMoveError> {
        let Some(mut inner) = self.borrow_mut() else {
            return Err(DockMoveError::UnknownPanel(panel_id.to_owned()));
        };
        inner.move_panel(cx, panel_id, target_group_id, zone, split_ratio)
    }

    pub fn close_panel(&self, cx: &mut Cx, panel_id: &str) -> bool {
        self.borrow_mut()
            .is_some_and(|mut inner| inner.close_panel(cx, panel_id))
    }

    pub fn set_split_ratio(&self, cx: &mut Cx, split_path: &str, ratio: f64) -> Option<f64> {
        self.borrow_mut()
            .and_then(|mut inner| inner.set_split_ratio(cx, split_path, ratio))
    }
}
