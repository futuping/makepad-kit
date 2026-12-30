//! Composable viewport command bar (`K-044 KitGraphControls`, `features = ["graph"]`,
//! initial stability: Experimental) combining `KitIconButton` with `KitCanvasViewport` commands.
//!
//! Exposes Zoom Out, readable live zoom percentage, Zoom In, Fit All, Fit Selection, and Reset View.
//! Mouse/pointer clicks and keyboard shortcuts (`+`/`=`, `-`, `1`/`F`, `2`/`S`, `0`) enter the
//! exact same `dispatch_command` handler, automatically disable buttons at min/max zoom or when
//! selection is empty, and ignore single-key shortcuts whenever a text editor holds focus.
use crate::{
    components::canvas_viewport::{KitCanvasViewportRef, ViewportChange},
    makepad_widgets::*,
    navigation,
};
pub use makepad_kit_model::{
    GraphControlCommand, GraphControlReject, GraphControlsMetrics, GraphControlsState,
    DEFAULT_MAX_VIEWPORT_ZOOM, DEFAULT_MIN_VIEWPORT_ZOOM,
};

const METRICS: GraphControlsMetrics = GraphControlsMetrics::DEFAULT;

#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub enum KitGraphControlsAction {
    #[default]
    None,
    Command(GraphControlCommand),
    Rejected(GraphControlCommand, GraphControlReject),
}

script_mod! {
    use mod.prelude.widgets_internal.*
    use mod.widgets.*
    let p = mod.kit.palette

    mod.kit.DrawKitGraphControlsBarBase = #(DrawKitGraphControlsBar::script_component(vm))
    set_type_default() do #(DrawKitGraphControlsBar::script_shader(vm)){
        ..mod.draw.DrawQuad
    }

    mod.kit.KitGraphControlsBase = #(KitGraphControls::register_widget(vm))
    mod.kit.KitGraphControls = set_type_default() do mod.kit.KitGraphControlsBase{
        width: Fit
        height: #(METRICS.bar_height_px as f64)
        flow: Right
        align: Align{x: 0.5 y: 0.5}
        padding: Inset{
            left: #(METRICS.bar_padding_px as f64)
            right: #(METRICS.bar_padding_px as f64)
            top: #(METRICS.bar_padding_px as f64)
            bottom: #(METRICS.bar_padding_px as f64)
        }
        spacing: 2.0
        clip_x: false
        clip_y: false
        visible: true
        enabled: true
        listen_shortcuts: true
        zoom: 1.0
        min_zoom: #(DEFAULT_MIN_VIEWPORT_ZOOM)
        max_zoom: #(DEFAULT_MAX_VIEWPORT_ZOOM)
        has_scene: true
        has_selection: false
        a11y_name: "Graph viewport controls"

        draw_bar +: {
            radius: #(METRICS.bar_radius_px as f32)
            bg_color: uniform(p.popover)
            stroke_color: uniform(p.popover_stroke)

            pixel: fn() {
                let q = self.pos * self.rect_size
                let dpi = max(self.draw_pass.dpi_factor, 1.0)
                let half = self.rect_size * 0.5
                let r = min(self.radius, min(half.x, half.y))
                let d = abs(q - half) - half + vec2(r)
                let dist = length(max(d, vec2(0.0))) + min(max(d.x, d.y), 0.0) - r
                let out_cov = clamp(0.5 - dist * dpi, 0.0, 1.0)
                let in_cov = clamp(0.5 - (dist + 1.0) * dpi, 0.0, 1.0)
                let alpha_scale = 1.0 - 0.45 * self.disabled
                return (Pal.premul(self.bg_color) * in_cov
                    + Pal.premul(self.stroke_color) * (out_cov - in_cov)) * alpha_scale
            }
        }

        zoom_out_btn: mod.kit.KitIconButtonGhost{
            width: #(METRICS.button_side_px as f64)
            height: #(METRICS.button_side_px as f64)
            draw_bg.border_radius: 8.0
            a11y_name: "Zoom out"
            draw_icon +: {
                svg: mod.kit.icons.minus
            }
        }

        zoom_readout: View{
            width: #(METRICS.readout_width_px as f64)
            height: #(METRICS.button_side_px as f64)
            align: Center
            clip_x: false
            clip_y: false
            zoom_label := mod.kit.KitLabelCaption{
                text: "100%"
                draw_text +: {
                    color: p.foreground
                    text_style: mod.kit.medium{
                        font_size: 9.0
                    }
                }
            }
        }

        zoom_in_btn: mod.kit.KitIconButtonGhost{
            width: #(METRICS.button_side_px as f64)
            height: #(METRICS.button_side_px as f64)
            draw_bg.border_radius: 8.0
            a11y_name: "Zoom in"
            draw_icon +: {
                svg: mod.kit.icons.plus
            }
        }

        divider: mod.kit.KitDividerVertical{
            height: 18.0
            margin: Inset{left: 2.0 right: 2.0}
        }

        fit_all_btn: mod.kit.KitIconButtonGhost{
            width: #(METRICS.button_side_px as f64)
            height: #(METRICS.button_side_px as f64)
            draw_bg.border_radius: 8.0
            a11y_name: "Fit all"
            draw_icon +: {
                svg: mod.kit.icons.maximize
            }
        }

        fit_sel_btn: mod.kit.KitIconButtonGhost{
            width: #(METRICS.button_side_px as f64)
            height: #(METRICS.button_side_px as f64)
            draw_bg.border_radius: 8.0
            a11y_name: "Fit selection"
            draw_icon +: {
                svg: mod.kit.icons.scan
            }
        }

        reset_btn: mod.kit.KitIconButtonGhost{
            width: #(METRICS.button_side_px as f64)
            height: #(METRICS.button_side_px as f64)
            draw_bg.border_radius: 8.0
            a11y_name: "Reset zoom"
            draw_icon +: {
                svg: mod.kit.icons.rotate_ccw
            }
        }
    }
}

#[derive(Script, ScriptHook)]
#[repr(C)]
pub struct DrawKitGraphControlsBar {
    #[deref]
    draw_super: DrawQuad,
    #[live(10.0)]
    pub radius: f32,
    #[live]
    pub disabled: f32,
}

#[derive(Script, WidgetRef, WidgetSet, WidgetRegister)]
pub struct KitGraphControls {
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
    draw_bar: DrawKitGraphControlsBar,

    #[live(true)]
    pub visible: bool,
    #[live(true)]
    pub enabled: bool,
    #[live(true)]
    pub listen_shortcuts: bool,
    #[live(1.0)]
    pub zoom: f64,
    #[live(0.10)]
    pub min_zoom: f64,
    #[live(4.00)]
    pub max_zoom: f64,
    #[live(true)]
    pub has_scene: bool,
    #[live(false)]
    pub has_selection: bool,
    #[live]
    pub a11y_name: String,

    #[live]
    pub zoom_out_btn: WidgetRef,
    #[live]
    pub zoom_readout: WidgetRef,
    #[live]
    pub zoom_in_btn: WidgetRef,
    #[live]
    pub divider: WidgetRef,
    #[live]
    pub fit_all_btn: WidgetRef,
    #[live]
    pub fit_sel_btn: WidgetRef,
    #[live]
    pub reset_btn: WidgetRef,

    #[rust]
    shared_dispatch_count: usize,
    #[rust]
    mouse_dispatch_count: usize,
    #[rust]
    keyboard_dispatch_count: usize,
    #[rust]
    rejected_count: usize,
    #[rust]
    paired_viewport_area: Area,

    #[rust]
    seeded: bool,
    #[rust]
    runtime_visible: bool,
    #[rust]
    runtime_enabled: bool,
    #[rust]
    runtime_listen_shortcuts: bool,
    #[rust]
    runtime_state: GraphControlsState,
}

impl WidgetNode for KitGraphControls {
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
        self.draw_bar.redraw(cx);
        self.zoom_out_btn.redraw(cx);
        self.zoom_readout.redraw(cx);
        self.zoom_in_btn.redraw(cx);
        self.divider.redraw(cx);
        self.fit_all_btn.redraw(cx);
        self.fit_sel_btn.redraw(cx);
        self.reset_btn.redraw(cx);
    }

    fn children(&self, visit: &mut dyn FnMut(LiveId, WidgetRef)) {
        visit(live_id!(zoom_out_btn), self.zoom_out_btn.clone());
        visit(live_id!(zoom_readout), self.zoom_readout.clone());
        visit(live_id!(zoom_in_btn), self.zoom_in_btn.clone());
        visit(live_id!(divider), self.divider.clone());
        visit(live_id!(fit_all_btn), self.fit_all_btn.clone());
        visit(live_id!(fit_sel_btn), self.fit_sel_btn.clone());
        visit(live_id!(reset_btn), self.reset_btn.clone());
    }
}

impl ScriptHook for KitGraphControls {
    fn on_after_apply(
        &mut self,
        vm: &mut ScriptVm,
        apply: &Apply,
        _scope: &mut Scope,
        _value: ScriptValue,
    ) {
        if !self.seeded {
            self.seeded = true;
            self.runtime_visible = self.visible;
            self.runtime_enabled = self.enabled;
            self.runtime_listen_shortcuts = self.listen_shortcuts;
            self.runtime_state = GraphControlsState {
                zoom: self.zoom,
                min_zoom: self.min_zoom,
                max_zoom: self.max_zoom,
                has_scene: self.has_scene,
                has_selection: self.has_selection,
                enabled: self.enabled,
            }
            .sanitized();
        } else if apply.is_reload() {
            self.visible = self.runtime_visible;
            self.enabled = self.runtime_enabled;
            self.listen_shortcuts = self.runtime_listen_shortcuts;
            let st = self.runtime_state.sanitized();
            self.zoom = st.zoom;
            self.min_zoom = st.min_zoom;
            self.max_zoom = st.max_zoom;
            self.has_scene = st.has_scene;
            self.has_selection = st.has_selection;
        } else {
            self.runtime_visible = self.visible;
            self.runtime_enabled = self.enabled;
            self.runtime_listen_shortcuts = self.listen_shortcuts;
            self.runtime_state = GraphControlsState {
                zoom: self.zoom,
                min_zoom: self.min_zoom,
                max_zoom: self.max_zoom,
                has_scene: self.has_scene,
                has_selection: self.has_selection,
                enabled: self.enabled,
            }
            .sanitized();
        }
        self.sync_children(vm.cx_mut());
        vm.cx_mut().widget_tree_mark_dirty(self.uid);
    }
}

impl KitGraphControls {
    pub fn state(&self) -> GraphControlsState {
        GraphControlsState {
            zoom: self.zoom,
            min_zoom: self.min_zoom,
            max_zoom: self.max_zoom,
            has_scene: self.has_scene,
            has_selection: self.has_selection,
            enabled: self.enabled,
        }
        .sanitized()
    }

    pub fn set_state(&mut self, cx: &mut Cx, state: GraphControlsState) {
        let st = state.sanitized();
        self.zoom = st.zoom;
        self.min_zoom = st.min_zoom;
        self.max_zoom = st.max_zoom;
        self.has_scene = st.has_scene;
        self.has_selection = st.has_selection;
        self.enabled = st.enabled;
        self.runtime_enabled = st.enabled;
        self.runtime_state = st;
        self.sync_children(cx);
        self.redraw(cx);
    }

    pub fn set_disabled(&mut self, cx: &mut Cx, disabled: bool) {
        let mut st = self.state();
        st.enabled = !disabled;
        self.set_state(cx, st);
    }

    pub fn dispatch_counts(&self) -> (usize, usize, usize, usize) {
        (
            self.shared_dispatch_count,
            self.mouse_dispatch_count,
            self.keyboard_dispatch_count,
            self.rejected_count,
        )
    }

    fn sync_children(&mut self, cx: &mut Cx) {
        let st = self.state();
        let label = st.format_zoom_label();
        self.zoom_readout
            .label(cx, ids!(zoom_label))
            .set_text(cx, &label);
        self.zoom_out_btn.set_disabled(cx, !st.can_zoom_out());
        self.zoom_in_btn.set_disabled(cx, !st.can_zoom_in());
        self.fit_all_btn.set_disabled(cx, !st.can_fit_all());
        self.fit_sel_btn.set_disabled(cx, !st.can_fit_selection());
        self.reset_btn.set_disabled(cx, !st.can_reset());
    }

    /// Single shared command dispatch entry point invoked by BOTH child `KitIconButton`
    /// activations (mouse click / focused `Space` / `Enter`) AND keyboard shortcuts.
    pub fn dispatch_command(
        &mut self,
        cx: &mut Cx,
        cmd: GraphControlCommand,
        from_keyboard_shortcut: bool,
    ) -> Result<GraphControlCommand, GraphControlReject> {
        let text_focused = navigation::is_text_editor_focused(cx);
        match self
            .state()
            .validate_command(cmd, text_focused, from_keyboard_shortcut)
        {
            Ok(valid) => {
                self.shared_dispatch_count += 1;
                if from_keyboard_shortcut {
                    self.keyboard_dispatch_count += 1;
                } else {
                    self.mouse_dispatch_count += 1;
                }
                cx.widget_action(self.uid, KitGraphControlsAction::Command(valid));
                Ok(valid)
            }
            Err(reason) => {
                self.rejected_count += 1;
                cx.widget_action(self.uid, KitGraphControlsAction::Rejected(cmd, reason));
                Err(reason)
            }
        }
    }

    fn shortcut_for_key(ke: &KeyEvent) -> Option<GraphControlCommand> {
        if ke.is_repeat || ke.modifiers.alt {
            return None;
        }
        let has_cmd_ctrl = ke.modifiers.logo || ke.modifiers.control;
        match ke.key_code {
            KeyCode::Equals | KeyCode::NumpadAdd => Some(GraphControlCommand::ZoomIn),
            KeyCode::Minus | KeyCode::NumpadSubtract => Some(GraphControlCommand::ZoomOut),
            KeyCode::Key0 | KeyCode::Numpad0 => Some(GraphControlCommand::Reset),
            KeyCode::Key1 | KeyCode::KeyF if !has_cmd_ctrl => Some(GraphControlCommand::FitAll),
            KeyCode::Key2 | KeyCode::KeyS if !has_cmd_ctrl => {
                Some(GraphControlCommand::FitSelection)
            }
            _ => None,
        }
    }
}

impl Widget for KitGraphControls {
    fn is_interactive(&self) -> bool {
        false
    }

    fn semantics(&self, _cx: &Cx, node: &mut a11y_tree::Node) {
        node.role = a11y_tree::Role::Toolbar;
        node.name.clear();
        if self.a11y_name.is_empty() {
            node.name.push_str("Graph viewport controls");
        } else {
            node.name.push_str(&self.a11y_name);
        }
        node.value = self.state().format_zoom_label();
        if !self.enabled {
            node.states.insert(a11y_tree::States::DISABLED);
        }
    }

    fn handle_event(&mut self, cx: &mut Cx, event: &Event, scope: &mut Scope) {
        if !self.visible {
            return;
        }

        if self.listen_shortcuts && cx.sweep_lock_area().is_none() {
            if let Event::KeyDown(ke) = event {
                let pass_id = crate::components::host::pass_id_for_area(cx, self.area);
                if navigation::window_receives_keys(cx, pass_id) {
                    // If the paired `KitCanvasViewport` itself holds key focus, let it handle its own
                    // direct keys so a single keypress never double-fires; otherwise handle global/toolbar shortcuts!
                    let viewport_focused = !self.paired_viewport_area.is_empty()
                        && cx.has_key_focus(self.paired_viewport_area);
                    if !viewport_focused {
                        if let Some(cmd) = Self::shortcut_for_key(ke) {
                            let _ = self.dispatch_command(cx, cmd, true);
                            return;
                        }
                    }
                }
            }
        }

        let child_actions = cx.capture_actions(|cx| {
            self.zoom_out_btn.handle_event(cx, event, scope);
            self.zoom_readout.handle_event(cx, event, scope);
            self.zoom_in_btn.handle_event(cx, event, scope);
            self.divider.handle_event(cx, event, scope);
            self.fit_all_btn.handle_event(cx, event, scope);
            self.fit_sel_btn.handle_event(cx, event, scope);
            self.reset_btn.handle_event(cx, event, scope);
        });

        if self.zoom_out_btn.as_button().clicked(&child_actions) {
            let _ = self.dispatch_command(cx, GraphControlCommand::ZoomOut, false);
        }
        if self.zoom_in_btn.as_button().clicked(&child_actions) {
            let _ = self.dispatch_command(cx, GraphControlCommand::ZoomIn, false);
        }
        if self.fit_all_btn.as_button().clicked(&child_actions) {
            let _ = self.dispatch_command(cx, GraphControlCommand::FitAll, false);
        }
        if self.fit_sel_btn.as_button().clicked(&child_actions) {
            let _ = self.dispatch_command(cx, GraphControlCommand::FitSelection, false);
        }
        if self.reset_btn.as_button().clicked(&child_actions) {
            let _ = self.dispatch_command(cx, GraphControlCommand::Reset, false);
        }
    }

    fn draw_walk(&mut self, cx: &mut Cx2d, scope: &mut Scope, walk: Walk) -> DrawStep {
        if !self.visible {
            return DrawStep::done();
        }
        self.draw_bar.disabled = if self.enabled { 0.0 } else { 1.0 };
        self.draw_bar.begin(cx, walk, self.layout);
        for child in [
            &self.zoom_out_btn,
            &self.zoom_readout,
            &self.zoom_in_btn,
            &self.divider,
            &self.fit_all_btn,
            &self.fit_sel_btn,
            &self.reset_btn,
        ] {
            let cw = child.walk(cx);
            let _ = child.draw_walk(cx, scope, cw);
        }
        self.draw_bar.end(cx);
        self.area = self.draw_bar.area();
        DrawStep::done()
    }
}

impl KitGraphControlsRef {
    pub fn state(&self) -> GraphControlsState {
        self.borrow().map(|c| c.state()).unwrap_or_default()
    }

    pub fn set_state(&self, cx: &mut Cx, state: GraphControlsState) {
        if let Some(mut c) = self.borrow_mut() {
            c.set_state(cx, state);
        }
    }

    pub fn set_disabled(&self, cx: &mut Cx, disabled: bool) {
        if let Some(mut c) = self.borrow_mut() {
            c.set_disabled(cx, disabled);
        }
    }

    pub fn sync_from_viewport(&self, cx: &mut Cx, viewport: &KitCanvasViewportRef) {
        let vp_area = viewport.area();
        let st = viewport.controls_state();
        if let Some(mut c) = self.borrow_mut() {
            c.paired_viewport_area = vp_area;
            c.set_state(cx, st);
        }
    }

    pub fn sync_from_node_graph(
        &self,
        cx: &mut Cx,
        graph: &crate::components::node_graph::KitNodeGraphRef,
    ) {
        let ng_area = graph.borrow().map(|g| g.area()).unwrap_or(Area::Empty);
        let st = graph.controls_state();
        if let Some(mut c) = self.borrow_mut() {
            c.paired_viewport_area = ng_area;
            c.set_state(cx, st);
        }
    }

    /// Synchronizes `KitGraphControls` with a `KitNodeGraph` across zoom/fit/reset buttons,
    /// keyboard shortcuts, wheel/drag viewport gestures, and node selection changes.
    pub fn sync_node_graph_actions(
        &self,
        cx: &mut Cx,
        actions: &Actions,
        graph: &crate::components::node_graph::KitNodeGraphRef,
    ) -> Option<ViewportChange> {
        if let Some(cmd) = self.command_triggered(actions) {
            let change = graph.apply_viewport_command_and_emit(cx, cmd.to_viewport_command());
            self.sync_from_node_graph(cx, graph);
            return change;
        }
        if graph.selection_changed(actions).is_some()
            || graph.move_commit_requested(actions).is_some()
        {
            self.sync_from_node_graph(cx, graph);
        }
        if let Some(change) = graph.viewport_changed(actions) {
            self.sync_from_node_graph(cx, graph);
            return Some(change);
        }
        None
    }

    pub fn dispatch_counts(&self) -> (usize, usize, usize, usize) {
        self.borrow()
            .map(|c| c.dispatch_counts())
            .unwrap_or((0, 0, 0, 0))
    }

    pub fn dispatch_command(
        &self,
        cx: &mut Cx,
        cmd: GraphControlCommand,
        from_keyboard_shortcut: bool,
    ) -> Option<Result<GraphControlCommand, GraphControlReject>> {
        self.borrow_mut()
            .map(|mut c| c.dispatch_command(cx, cmd, from_keyboard_shortcut))
    }

    pub fn command_triggered(&self, actions: &Actions) -> Option<GraphControlCommand> {
        let item = actions.find_widget_action(self.widget_uid())?;
        if let KitGraphControlsAction::Command(cmd) = item.cast() {
            Some(cmd)
        } else {
            None
        }
    }

    pub fn command_rejected(
        &self,
        actions: &Actions,
    ) -> Option<(GraphControlCommand, GraphControlReject)> {
        let item = actions.find_widget_action(self.widget_uid())?;
        if let KitGraphControlsAction::Rejected(cmd, reason) = item.cast() {
            Some((cmd, reason))
        } else {
            None
        }
    }

    /// Synchronizes `KitGraphControls` with `viewport` across both user viewport gestures
    /// (`wheel`, `drag`, `node click`) and `KitGraphControls` button/keyboard commands.
    pub fn sync_actions(
        &self,
        cx: &mut Cx,
        actions: &Actions,
        viewport: &KitCanvasViewportRef,
    ) -> Option<ViewportChange> {
        if let Some(cmd) = self.command_triggered(actions) {
            let change = viewport.apply_command_and_emit(cx, cmd.to_viewport_command());
            self.sync_from_viewport(cx, viewport);
            return change;
        }
        if viewport.node_clicked(actions).is_some() {
            self.sync_from_viewport(cx, viewport);
        }
        if let Some(change) = viewport.viewport_changed(actions) {
            self.sync_from_viewport(cx, viewport);
            return Some(change);
        }
        None
    }
}
