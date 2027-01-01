//! World-bounds overview projection & one-way viewport navigator
//! (`K-043 KitMiniMap`, `features = ["graph"]`, initial stability: Experimental).
//!
//! Projects node & group bounding boxes into a compact `shadcn/ui Base` card and overlays the
//! active main-viewport window rectangle. The main `KitNodeGraph` / `KitCanvasViewport` camera
//! remains the single source of truth:
//! - Programmatic `sync_from_node_graph` / `sync_from_viewport` updates emit **0** actions
//!   (preventing recursive camera feedback loops).
//! - Clicking empty or occupied regions or dragging the overlaid viewport rectangle freezes
//!   `MiniMapTransform` at drag start and emits one-way `NavigateCenter(WorldPoint)` intents.
use crate::{
    components::{
        canvas_viewport::{DrawKitCanvasBox, KitCanvasViewportRef},
        host::resolved_area_rect,
        node_graph::KitNodeGraphRef,
    },
    makepad_widgets::*,
    navigation,
};
pub use makepad_kit_model::{
    main_viewport_world_rect, MiniMapTransform, ScreenPoint, ScreenRect, WorldPoint, WorldRect,
};

#[derive(Clone, Debug, PartialEq, Default)]
pub enum KitMiniMapAction {
    #[default]
    None,
    NavigateCenter(WorldPoint),
    NavigateEmptyReset,
}

#[derive(Clone, Debug, PartialEq)]
pub struct MiniMapNodeItem {
    pub rect: WorldRect,
    pub selected: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct MiniMapSnapshot {
    pub groups: Vec<WorldRect>,
    pub nodes: Vec<MiniMapNodeItem>,
    pub scene_bounds: Option<WorldRect>,
    pub viewport_world_rect: Option<WorldRect>,
}

script_mod! {
    use mod.prelude.widgets_internal.*
    use mod.widgets.*
    let p = mod.kit.palette

    mod.kit.DrawKitMiniMapFrameBase = #(DrawKitMiniMapFrame::script_component(vm))
    set_type_default() do #(DrawKitMiniMapFrame::script_shader(vm)){
        ..mod.draw.DrawQuad
    }

    mod.kit.KitMiniMapBase = #(KitMiniMap::register_widget(vm))
    mod.kit.KitMiniMap = set_type_default() do mod.kit.KitMiniMapBase{
        width: 176.0
        height: 118.0
        clip_x: false
        clip_y: false
        visible: true
        enabled: true
        inner_padding: 8.0
        a11y_name: "Graph minimap"

        draw_frame +: {
            radius: 10.0
            bg_color: uniform(p.popover)
            disabled_bg: uniform(p.input_disabled_bg)
            stroke_color: uniform(p.popover_stroke)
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
                let r = min(self.radius, min(hi.x - lo.x, hi.y - lo.y) * 0.5)
                let d = abs(q - (lo + hi) * 0.5) - (hi - lo) * 0.5 + vec2(r)
                let dist = length(max(d, vec2(0.0))) + min(max(d.x, d.y), 0.0) - r

                let outside = clamp(0.5 - dist * dpi, 0.0, 1.0)
                let inside = clamp(0.5 - (dist + 1.0) * dpi, 0.0, 1.0)
                let halo = clamp(0.5 - (dist - 3.0) * dpi, 0.0, 1.0) - outside

                let bg = mix(self.bg_color, self.disabled_bg, self.disabled)
                let stroke = mix(self.stroke_color, self.focus_stroke, self.focus)
                return Pal.premul(bg) * inside
                    + Pal.premul(stroke) * (outside - inside)
                    + Pal.premul(self.halo_color) * halo * self.focus
            }
        }

        draw_box +: {
            fill_color: #x00000000
            stroke_color: #x00000000
            accent_color: #x00000000
            radius: 3.0
            border_width: 1.0
            has_accent: 0.0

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

        draw_empty_text +: {
            ink_centered: false
            color_dither: 0.0
            color: p.muted
            max_lines: 1
            text_style: mod.kit.regular{ font_size: 8.5 line_spacing: 1.0 }
        }

        group_fill: p.secondary
        node_fill: p.muted
        selected_fill: p.foreground
        lens_fill: p.selection
        lens_stroke: p.foreground
    }
}

#[derive(Script, ScriptHook)]
#[repr(C)]
pub struct DrawKitMiniMapFrame {
    #[deref]
    draw_super: DrawQuad,
    #[live(10.0)]
    pub radius: f32,
    #[live]
    pub focus: f32,
    #[live]
    pub disabled: f32,
}

#[derive(Script, Widget)]
pub struct KitMiniMap {
    #[uid]
    uid: WidgetUid,
    #[source]
    source: ScriptObjectRef,
    #[walk]
    walk: Walk,
    #[layout]
    layout: Layout,

    #[redraw]
    #[live]
    draw_frame: DrawKitMiniMapFrame,
    #[live]
    draw_box: DrawKitCanvasBox,
    #[live]
    draw_empty_text: DrawText,

    #[live]
    group_fill: Vec4f,
    #[live]
    node_fill: Vec4f,
    #[live]
    selected_fill: Vec4f,
    #[live]
    lens_fill: Vec4f,
    #[live]
    lens_stroke: Vec4f,

    #[live(true)]
    #[visible]
    pub visible: bool,
    #[live(true)]
    pub enabled: bool,
    #[live(8.0)]
    pub inner_padding: f64,
    #[live]
    pub a11y_name: ArcStringMut,

    #[rust]
    map_area: Area,
    #[rust]
    last_turtle_rect: Rect,
    #[rust]
    snapshot: MiniMapSnapshot,
    #[rust]
    frozen_drag_tf: Option<MiniMapTransform>,
    #[rust]
    intent_count: usize,
    #[rust]
    sync_count: usize,

    #[rust]
    seeded: bool,
    #[rust]
    runtime_visible: bool,
    #[rust]
    runtime_enabled: bool,
}

impl ScriptHook for KitMiniMap {
    fn on_after_apply(
        &mut self,
        _vm: &mut ScriptVm,
        apply: &Apply,
        _scope: &mut Scope,
        _value: ScriptValue,
    ) {
        if !self.seeded {
            self.seeded = true;
            self.runtime_visible = self.visible;
            self.runtime_enabled = self.enabled;
        } else if apply.is_reload() {
            self.visible = self.runtime_visible;
            self.enabled = self.runtime_enabled;
        } else {
            self.runtime_visible = self.visible;
            self.runtime_enabled = self.enabled;
        }
    }
}

impl KitMiniMap {
    pub fn area(&self) -> Area {
        self.draw_frame.area()
    }

    pub fn map_area(&self) -> Area {
        if !self.map_area.is_empty() {
            self.map_area
        } else {
            self.draw_frame.area()
        }
    }

    pub fn enabled(&self) -> bool {
        self.enabled
    }

    pub fn set_disabled(&mut self, cx: &mut Cx, disabled: bool) {
        let next = !disabled;
        self.runtime_enabled = next;
        if self.enabled != next {
            self.enabled = next;
            if disabled {
                self.frozen_drag_tf = None;
            }
            self.draw_frame.redraw(cx);
        }
    }

    /// Returns `(intent_count_emitted_by_minimap, sync_count_received_from_main_graph)`.
    pub fn telemetry(&self) -> (usize, usize) {
        (self.intent_count, self.sync_count)
    }

    /// One-way programmatic projection update (`0` actions emitted — zero feedback loop!).
    pub fn set_snapshot(&mut self, cx: &mut Cx, snapshot: MiniMapSnapshot) {
        self.sync_count += 1;
        if self.snapshot != snapshot {
            self.snapshot = snapshot;
            self.draw_frame.redraw(cx);
        }
    }

    pub fn live_screen_rect(&self, cx: &Cx) -> ScreenRect {
        let rect = resolved_area_rect(cx, self.map_area)
            .or_else(|| resolved_area_rect(cx, self.draw_frame.area()))
            .unwrap_or(self.last_turtle_rect);
        ScreenRect::new(rect.pos.x, rect.pos.y, rect.size.x, rect.size.y)
    }

    pub fn live_transform(&self, cx: &Cx) -> MiniMapTransform {
        MiniMapTransform::compute(
            self.live_screen_rect(cx),
            self.snapshot.scene_bounds,
            self.snapshot.viewport_world_rect,
            self.inner_padding,
        )
    }

    fn emit_navigate_at(&mut self, cx: &mut Cx, tf: &MiniMapTransform, abs: Vec2d) {
        if tf.is_empty_scene {
            self.intent_count += 1;
            cx.widget_action(self.uid, KitMiniMapAction::NavigateEmptyReset);
            return;
        }
        let target_world = tf.minimap_to_world(ScreenPoint::new(abs.x, abs.y));
        if target_world.is_finite() {
            self.intent_count += 1;
            cx.widget_action(self.uid, KitMiniMapAction::NavigateCenter(target_world));
        }
    }
}

impl Widget for KitMiniMap {
    fn semantics(&self, _cx: &Cx, node: &mut a11y_tree::Node) {
        node.role = a11y_tree::Role::Group;
        node.name.clear();
        let label = self.a11y_name.as_ref();
        if label.is_empty() {
            node.name.push_str("Graph minimap");
        } else {
            node.name.push_str(label);
        }
        node.value = format!(
            "{} nodes projected · Intents {}",
            self.snapshot.nodes.len(),
            self.intent_count
        );
        if !self.enabled {
            node.states.insert(a11y_tree::States::DISABLED);
        }
    }

    fn handle_event(&mut self, cx: &mut Cx, event: &Event, _scope: &mut Scope) {
        if !self.visible {
            return;
        }

        match event {
            Event::KeyFocus(kf) => {
                let area = self.draw_frame.area();
                if kf.prev == area || kf.focus == area {
                    let show_ring =
                        self.enabled && kf.focus == area && navigation::is_keyboard_modality(cx);
                    self.draw_frame.focus = if show_ring { 1.0 } else { 0.0 };
                    self.draw_frame.redraw(cx);
                }
            }
            Event::KeyDown(ke) if self.enabled => {
                if ke.key_code == KeyCode::Escape && self.frozen_drag_tf.take().is_some() {
                    return;
                }
                if !self.draw_frame.area().is_empty()
                    && cx.has_key_focus(self.draw_frame.area())
                    && !navigation::is_text_editor_focused(cx)
                {
                    if let Some(vp) = self.snapshot.viewport_world_rect {
                        let c = vp.center();
                        let step_x = (vp.w * 0.25).max(20.0);
                        let step_y = (vp.h * 0.25).max(20.0);
                        let next = match ke.key_code {
                            KeyCode::ArrowLeft => Some(WorldPoint::new(c.x - step_x, c.y)),
                            KeyCode::ArrowRight => Some(WorldPoint::new(c.x + step_x, c.y)),
                            KeyCode::ArrowUp => Some(WorldPoint::new(c.x, c.y - step_y)),
                            KeyCode::ArrowDown => Some(WorldPoint::new(c.x, c.y + step_y)),
                            _ => None,
                        };
                        if let Some(target) = next {
                            self.intent_count += 1;
                            cx.widget_action(self.uid, KitMiniMapAction::NavigateCenter(target));
                        }
                    }
                }
            }
            Event::FingerCancel(_) | Event::WindowLostFocus(_) => {
                self.frozen_drag_tf = None;
            }
            _ => {}
        }

        if !self.enabled {
            return;
        }

        let hit_area = self.map_area();
        match event.hits(cx, hit_area) {
            Hit::FingerDown(fe) if fe.mouse_button().is_none_or(|b| b.is_primary()) => {
                cx.claim_finger_drag(fe.digit_id);
                let tf = self.live_transform(cx);
                self.frozen_drag_tf = Some(tf);
                self.emit_navigate_at(cx, &tf, fe.abs);
                return;
            }
            Hit::FingerMove(fe) => {
                if let Some(tf) = self.frozen_drag_tf {
                    self.emit_navigate_at(cx, &tf, fe.abs);
                }
                return;
            }
            Hit::FingerUp(_) => {
                self.frozen_drag_tf = None;
                return;
            }
            _ => {}
        }

        if self.frozen_drag_tf.is_some() && cx.fingers.is_area_captured(hit_area) {
            match event {
                Event::MouseMove(mm) => {
                    if let Some(tf) = self.frozen_drag_tf {
                        self.emit_navigate_at(cx, &tf, mm.abs);
                    }
                }
                Event::MouseUp(mu) if mu.button.is_primary() => {
                    self.frozen_drag_tf = None;
                }
                _ => {}
            }
        }
    }

    fn draw_walk(&mut self, cx: &mut Cx2d, _scope: &mut Scope, walk: Walk) -> DrawStep {
        if !self.visible {
            return DrawStep::done();
        }

        let show_focus = self.enabled
            && cx.has_key_focus(self.draw_frame.area())
            && navigation::is_keyboard_modality(cx);
        self.draw_frame.focus = if show_focus { 1.0 } else { 0.0 };
        self.draw_frame.disabled = if self.enabled { 0.0 } else { 1.0 };

        self.draw_frame.begin(cx, walk, self.layout);
        cx.begin_turtle(
            Walk::fill(),
            Layout {
                clip_x: true,
                clip_y: true,
                ..Layout::default()
            },
        );

        let turtle_rect = cx.turtle().rect();
        self.last_turtle_rect = turtle_rect;
        let map_screen = ScreenRect::new(
            turtle_rect.pos.x,
            turtle_rect.pos.y,
            turtle_rect.size.x.max(0.0),
            turtle_rect.size.y.max(0.0),
        );

        if map_screen.has_positive_area() {
            let tf = MiniMapTransform::compute(
                map_screen,
                self.snapshot.scene_bounds,
                self.snapshot.viewport_world_rect,
                self.inner_padding,
            );

            if tf.is_empty_scene {
                let laid = self.draw_empty_text.layout(
                    cx,
                    0.0,
                    0.0,
                    None,
                    false,
                    Align::default(),
                    "Empty graph",
                );
                let tw = laid.size_in_lpxs.width as f64;
                let th = laid.size_in_lpxs.height as f64;
                cx.begin_turtle(
                    Walk::fit().with_abs_pos(dvec2(
                        map_screen.x + ((map_screen.w - tw) * 0.5).max(4.0),
                        map_screen.y + ((map_screen.h - th) * 0.5).max(4.0),
                    )),
                    Layout::default(),
                );
                self.draw_empty_text
                    .draw_walk_laidout(cx, Walk::fit(), &laid);
                cx.end_turtle();
            } else {
                for gr in &self.snapshot.groups {
                    let sr = tf.world_rect_to_minimap(*gr);
                    self.draw_box.fill_color = Vec4f {
                        x: self.group_fill.x,
                        y: self.group_fill.y,
                        z: self.group_fill.z,
                        w: 0.35,
                    };
                    self.draw_box.stroke_color = self.group_fill;
                    self.draw_box.radius = 3.0;
                    self.draw_box.border_width = 0.75;
                    self.draw_box.has_accent = 0.0;
                    self.draw_box.draw_abs(
                        cx,
                        Rect {
                            pos: dvec2(sr.x, sr.y),
                            size: dvec2(sr.w, sr.h),
                        },
                    );
                }

                let bg_stride = if self.snapshot.nodes.len() > 1024 {
                    self.snapshot.nodes.len().div_ceil(1024)
                } else {
                    1
                };
                let bg_col = Vec4f {
                    x: self.node_fill.x,
                    y: self.node_fill.y,
                    z: self.node_fill.z,
                    w: 0.55,
                };
                for (i, item) in self.snapshot.nodes.iter().enumerate() {
                    if !item.selected && !i.is_multiple_of(bg_stride) {
                        continue;
                    }
                    let sr = tf.world_rect_to_minimap(item.rect);
                    let col = if item.selected {
                        self.selected_fill
                    } else {
                        bg_col
                    };
                    self.draw_box.fill_color = col;
                    self.draw_box.stroke_color = col;
                    self.draw_box.radius = 2.0;
                    self.draw_box.border_width = 0.0;
                    self.draw_box.has_accent = 0.0;
                    self.draw_box.draw_abs(
                        cx,
                        Rect {
                            pos: dvec2(sr.x, sr.y),
                            size: dvec2(sr.w, sr.h),
                        },
                    );
                }

                if let Some(vp_world) = self.snapshot.viewport_world_rect {
                    let vr = tf.world_rect_to_minimap(vp_world);
                    self.draw_box.fill_color = self.lens_fill;
                    self.draw_box.stroke_color = self.lens_stroke;
                    self.draw_box.radius = 3.0;
                    self.draw_box.border_width = 1.4;
                    self.draw_box.has_accent = 0.0;
                    self.draw_box.draw_abs(
                        cx,
                        Rect {
                            pos: dvec2(vr.x, vr.y),
                            size: dvec2(vr.w.max(6.0), vr.h.max(6.0)),
                        },
                    );
                }
            }
        }

        cx.end_turtle_with_area(&mut self.map_area);
        self.draw_frame.end(cx);
        if self.enabled {
            cx.add_nav_stop(
                self.draw_frame.area(),
                makepad_widgets::makepad_draw::nav::NavRole::DropDown,
                Inset::default(),
            );
        }
        DrawStep::done()
    }
}

impl KitMiniMapRef {
    pub fn enabled(&self) -> bool {
        self.borrow().is_some_and(|m| m.enabled())
    }

    pub fn set_disabled(&self, cx: &mut Cx, disabled: bool) {
        if let Some(mut m) = self.borrow_mut() {
            m.set_disabled(cx, disabled);
        }
    }

    pub fn telemetry(&self) -> (usize, usize) {
        self.borrow().map(|m| m.telemetry()).unwrap_or((0, 0))
    }

    pub fn live_screen_rect(&self, cx: &Cx) -> ScreenRect {
        self.borrow()
            .map(|m| m.live_screen_rect(cx))
            .unwrap_or_default()
    }

    pub fn live_transform(&self, cx: &Cx) -> MiniMapTransform {
        self.borrow()
            .map(|m| m.live_transform(cx))
            .unwrap_or_else(|| MiniMapTransform::compute(ScreenRect::default(), None, None, 8.0))
    }

    pub fn set_snapshot(&self, cx: &mut Cx, snapshot: MiniMapSnapshot) {
        if let Some(mut m) = self.borrow_mut() {
            m.set_snapshot(cx, snapshot);
        }
    }

    /// Projects ONLY the updated `viewport_world_rect` when only the main camera panned/zoomed
    /// (`O(1)`, zero `10,000`-node `Vec` allocations during 60/120Hz camera drags!).
    pub fn sync_viewport_only_from_node_graph(&self, cx: &mut Cx, graph: &KitNodeGraphRef) {
        let vp_world = graph.borrow().and_then(|g| {
            let main_view = g.live_screen_rect(cx);
            main_viewport_world_rect(main_view, g.camera_state())
        });
        if let Some(mut m) = self.borrow_mut() {
            m.sync_count += 1;
            if m.snapshot.viewport_world_rect != vp_world {
                m.snapshot.viewport_world_rect = vp_world;
                m.draw_frame.redraw(cx);
            }
        }
    }

    /// Projects the live `KitNodeGraph` scene + camera into this `KitMiniMap` (`0` actions emitted).
    pub fn sync_from_node_graph(&self, cx: &mut Cx, graph: &KitNodeGraphRef) {
        let snap = if let Some(g) = graph.borrow() {
            let main_view = g.live_screen_rect(cx);
            let vp_world = main_viewport_world_rect(main_view, g.camera_state());
            let sel = g.state().selected_nodes();
            let groups = g
                .state()
                .document()
                .groups
                .iter()
                .map(|grp| grp.rect)
                .collect();
            let nodes = g
                .state()
                .document()
                .nodes
                .iter()
                .map(|n| MiniMapNodeItem {
                    rect: g.state().effective_node_rect(n),
                    selected: sel.contains(&n.id),
                })
                .collect();
            MiniMapSnapshot {
                groups,
                nodes,
                scene_bounds: g.state().scene_bounds(),
                viewport_world_rect: vp_world,
            }
        } else {
            MiniMapSnapshot::default()
        };
        self.set_snapshot(cx, snap);
    }

    /// Projects a `KitCanvasViewport` scene + camera into this `KitMiniMap` (`0` actions emitted).
    pub fn sync_from_viewport(&self, cx: &mut Cx, viewport: &KitCanvasViewportRef) {
        let scene = viewport.scene();
        let main_view = viewport.live_screen_rect(cx);
        let vp_world = main_viewport_world_rect(main_view, viewport.camera_state());
        let snap = MiniMapSnapshot {
            groups: scene.groups.iter().map(|g| g.rect).collect(),
            nodes: scene
                .nodes
                .iter()
                .map(|n| MiniMapNodeItem {
                    rect: n.rect,
                    selected: n.selected,
                })
                .collect(),
            scene_bounds: scene.scene_bounds(),
            viewport_world_rect: vp_world,
        };
        self.set_snapshot(cx, snap);
    }

    pub fn navigate_requested(&self, actions: &Actions) -> Option<WorldPoint> {
        for act in actions.filter_widget_actions(self.widget_uid()) {
            if let KitMiniMapAction::NavigateCenter(pt) = act.cast() {
                return Some(pt);
            }
        }
        None
    }

    pub fn empty_reset_requested(&self, actions: &Actions) -> bool {
        actions
            .filter_widget_actions(self.widget_uid())
            .any(|act| matches!(act.cast(), KitMiniMapAction::NavigateEmptyReset))
    }

    /// Coordinates one-way navigation between `KitMiniMap` and `KitNodeGraph` with zero feedback loop:
    /// - When the user clicks/drags the minimap, moves `graph`'s camera echo-freely (`0` reverse actions)
    ///   and refreshes the minimap overlay once.
    /// - When `graph` pans, zooms, moves nodes, or changes selection, refreshes the minimap overlay
    ///   without emitting any `KitMiniMapAction`.
    pub fn sync_node_graph_actions(
        &self,
        cx: &mut Cx,
        actions: &Actions,
        graph: &KitNodeGraphRef,
    ) -> bool {
        if let Some(world_center) = self.navigate_requested(actions) {
            graph.center_on_world(cx, world_center);
            self.sync_viewport_only_from_node_graph(cx, graph);
            return true;
        }
        if self.empty_reset_requested(actions) {
            let _ = graph.execute_viewport_command(cx, makepad_kit_model::ViewportCommand::Reset);
            self.sync_viewport_only_from_node_graph(cx, graph);
            return true;
        }
        if graph.selection_changed(actions).is_some()
            || graph.move_commit_requested(actions).is_some()
            || graph.transaction_aborted(actions).is_some()
        {
            self.sync_from_node_graph(cx, graph);
        } else if graph.viewport_changed(actions).is_some() {
            self.sync_viewport_only_from_node_graph(cx, graph);
        }
        false
    }
}
