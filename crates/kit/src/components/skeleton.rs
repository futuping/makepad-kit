//! Geometry-preserving skeleton placeholder (`K-055 KitSkeleton`, `features = ["feedback"]`)
//! aligned with `shadcn/ui Base` (`animate-pulse` rounded `p.secondary` surface).
//!
//! Reserves exact target layout dimensions (`0px` layout shift across `ShowingSkeleton -> Loaded /
//! EmptyResult / ErrorState`), marks individual bars non-interactive (`is_interactive() -> false`,
//! `0` `NavStop`s, `States::HIDDEN` so screen readers never spam-read placeholder bars while
//! `KitSkeletonRegion` owns `States::BUSY` + anti-flash delay), and immediately halts `NextFrame`
//! redraws when hidden, completed (`active == false`), or `reduced_motion == true`.

use crate::makepad_widgets::*;
pub use makepad_kit_model::{
    AsyncContentPhase, SkeletonBarState, SkeletonMetrics, SkeletonRegionController, SkeletonShape,
};

const SK: SkeletonMetrics = SkeletonMetrics::DEFAULT;

script_mod! {
    use mod.prelude.widgets_internal.*
    use mod.widgets.*
    let p = mod.kit.palette

    mod.kit.DrawKitSkeletonBarBase = #(DrawKitSkeletonBar::script_component(vm))
    set_type_default() do #(DrawKitSkeletonBar::script_shader(vm)){
        ..mod.draw.DrawQuad
    }

    mod.kit.KitSkeletonBase = #(KitSkeleton::register_widget(vm))
    mod.kit.KitSkeleton = set_type_default() do mod.kit.KitSkeletonBase{
        width: Fill
        height: #(SK.default_height_px)
        clip_x: false
        clip_y: false
        visible: true
        active: true
        reduced_motion: false
        circle: false
        border_radius: #(SK.default_radius_px)

        draw_bar +: {
            fill_color: uniform(p.secondary)
            pulse_alpha: 0.85
            radius: 8.0
            is_circle: 0.0
            pixel: fn() {
                let q = self.pos * self.rect_size
                let sdf = Sdf2d.viewport(q)
                let r = if self.is_circle > 0.5 {
                    min(self.rect_size.x, self.rect_size.y) * 0.5
                } else {
                    min(self.radius, min(self.rect_size.x, self.rect_size.y) * 0.5)
                }
                sdf.box(0.0, 0.0, self.rect_size.x, self.rect_size.y, r)
                let col = vec4(self.fill_color.rgb, self.fill_color.a * clamp(self.pulse_alpha, 0.2, 1.0))
                sdf.fill(col)
                return sdf.result
            }
        }
    }

    mod.kit.KitSkeletonCircle = mod.kit.KitSkeleton{
        width: 40.0
        height: 40.0
        circle: true
    }

    mod.kit.KitSkeletonText = mod.kit.KitSkeleton{
        width: Fill
        height: 15.0
        border_radius: 6.0
    }

    mod.kit.KitSkeletonRegionBase = #(KitSkeletonRegion::register_widget(vm))
    mod.kit.KitSkeletonRegion = set_type_default() do mod.kit.KitSkeletonRegionBase{
        width: Fill
        height: Fit
        flow: Overlay
        clip_x: false
        clip_y: false
        a11y_name: "Loading content region"
        anti_flash_delay_ms: 120
        reserved_height: 0.0
        reduced_motion: false

        skeleton_slot := View{
            visible: false
            width: Fill
            height: Fit
            flow: Down
            spacing: 10.0
            clip_x: false
            clip_y: false
        }

        content_slot := View{
            visible: true
            width: Fill
            height: Fit
            flow: Down
            spacing: 10.0
            clip_x: false
            clip_y: false
        }
    }
}

#[derive(Script, ScriptHook)]
#[repr(C)]
pub struct DrawKitSkeletonBar {
    #[deref]
    draw_super: DrawQuad,
    #[live(0.85)]
    pulse_alpha: f32,
    #[live(8.0)]
    radius: f32,
    #[live(0.0)]
    is_circle: f32,
}

#[derive(Script, Widget)]
pub struct KitSkeleton {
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
    draw_bar: DrawKitSkeletonBar,

    #[live(true)]
    #[visible]
    pub visible: bool,
    #[live(true)]
    pub active: bool,
    #[live(false)]
    pub reduced_motion: bool,
    #[live(false)]
    pub circle: bool,
    #[live(8.0)]
    pub border_radius: f64,

    #[rust]
    state: SkeletonBarState,
    #[rust]
    seeded: bool,
    #[rust]
    runtime_visible: bool,
    #[rust]
    runtime_active: bool,
    #[rust]
    runtime_reduced_motion: bool,
    #[rust]
    runtime_circle: bool,
    #[rust]
    runtime_border_radius: f64,
    #[rust]
    anim_start_time: Option<f64>,
    #[rust]
    current_alpha: f32,
    #[rust]
    next_frame: NextFrame,
}

impl ScriptHook for KitSkeleton {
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
        if !self.seeded && !apply.is_reload() {
            self.seeded = true;
            self.runtime_visible = self.visible;
            self.runtime_active = self.active;
            self.runtime_reduced_motion = self.reduced_motion;
            self.runtime_circle = self.circle;
            self.runtime_border_radius = self.border_radius;
            self.current_alpha = 0.82;
        } else if apply.is_reload() {
            self.visible = self.runtime_visible;
            self.active = self.runtime_active;
            self.reduced_motion = self.runtime_reduced_motion;
            self.circle = self.runtime_circle;
            self.border_radius = self.runtime_border_radius;
        } else {
            self.runtime_visible = self.visible;
            self.runtime_active = self.active;
            self.runtime_reduced_motion = self.reduced_motion;
            self.runtime_circle = self.circle;
            self.runtime_border_radius = self.border_radius;
        }
        self.sync_model();
    }
}

impl KitSkeleton {
    fn sync_model(&mut self) {
        self.state.visible = self.visible;
        self.state.active = self.active;
        self.state.reduced_motion = self.reduced_motion;
        self.state.radius_px = self.border_radius.max(0.0);
        self.state.shape = if self.circle {
            SkeletonShape::Circle
        } else {
            SkeletonShape::RoundedRect
        };
        if !self.state.should_animate() {
            self.next_frame = NextFrame::default();
            self.anim_start_time = None;
            self.current_alpha = 0.72;
        }
    }

    pub fn should_animate(&self) -> bool {
        self.state.should_animate()
    }

    pub fn set_active(&mut self, cx: &mut Cx, active: bool) {
        self.active = active;
        self.runtime_active = active;
        self.sync_model();
        if self.state.should_animate() {
            self.next_frame = cx.new_next_frame();
        }
        self.draw_bar.redraw(cx);
    }

    pub fn set_reduced_motion(&mut self, cx: &mut Cx, reduced_motion: bool) {
        self.reduced_motion = reduced_motion;
        self.runtime_reduced_motion = reduced_motion;
        self.sync_model();
        if self.state.should_animate() {
            self.next_frame = cx.new_next_frame();
        }
        self.draw_bar.redraw(cx);
    }

    pub fn set_visible_state(&mut self, cx: &mut Cx, visible: bool) {
        self.visible = visible;
        self.runtime_visible = visible;
        self.sync_model();
        if self.state.should_animate() {
            self.next_frame = cx.new_next_frame();
        }
        self.draw_bar.redraw(cx);
    }
}

impl Widget for KitSkeleton {
    fn is_interactive(&self) -> bool {
        false
    }

    fn semantics(&self, _cx: &Cx, node: &mut a11y_tree::Node) {
        // Individual skeleton bars are strictly decorative (`States::HIDDEN`);
        // the parent `KitSkeletonRegion` owns `States::BUSY` once per loading section.
        node.role = a11y_tree::Role::Group;
        node.states.set(a11y_tree::States::HIDDEN, true);
    }

    fn handle_event(&mut self, cx: &mut Cx, event: &Event, _scope: &mut Scope) {
        if !self.state.should_animate() {
            self.next_frame = NextFrame::default();
            return;
        }
        if let Some(nf) = self.next_frame.is_event(event) {
            let t0 = *self.anim_start_time.get_or_insert(nf.time);
            let elapsed = (nf.time - t0).max(0.0);
            self.current_alpha = self.state.pulse_alpha_at(elapsed);
            self.draw_bar.redraw(cx);
            self.next_frame = cx.new_next_frame();
        }
    }

    fn draw_walk(&mut self, cx: &mut Cx2d, _scope: &mut Scope, walk: Walk) -> DrawStep {
        if !self.visible {
            self.next_frame = NextFrame::default();
            return DrawStep::done();
        }
        self.draw_bar.radius = self.border_radius.max(0.0) as f32;
        self.draw_bar.is_circle = if self.circle { 1.0 } else { 0.0 };
        self.draw_bar.pulse_alpha = if self.state.should_animate() {
            if self.current_alpha <= 0.01 {
                0.82
            } else {
                self.current_alpha
            }
        } else {
            0.72
        };
        self.draw_bar.draw_walk(cx, walk);
        if self.state.should_animate() {
            self.next_frame = cx.new_next_frame();
        } else {
            self.next_frame = NextFrame::default();
        }
        DrawStep::done()
    }
}

impl KitSkeletonRef {
    pub fn should_animate(&self) -> bool {
        self.borrow().is_some_and(|w| w.should_animate())
    }

    pub fn set_active(&self, cx: &mut Cx, active: bool) {
        if let Some(mut w) = self.borrow_mut() {
            w.set_active(cx, active);
        }
    }

    pub fn set_reduced_motion(&self, cx: &mut Cx, reduced_motion: bool) {
        if let Some(mut w) = self.borrow_mut() {
            w.set_reduced_motion(cx, reduced_motion);
        }
    }

    pub fn set_visible_state(&self, cx: &mut Cx, visible: bool) {
        if let Some(mut w) = self.borrow_mut() {
            w.set_visible_state(cx, visible);
        }
    }
}

/// Parent loading container (`KitSkeletonRegion`) owning `States::BUSY` semantics, anti-flash
/// short-request delay, and exact target height reservation (`0px` layout shift).
#[derive(Script, WidgetRef, WidgetSet, WidgetRegister)]
pub struct KitSkeletonRegion {
    #[source]
    source: ScriptObjectRef,
    #[deref]
    view: View,

    #[live]
    pub a11y_name: String,
    #[live(120)]
    pub anti_flash_delay_ms: u32,
    #[live(0.0)]
    pub reserved_height: f64,
    #[live(false)]
    pub reduced_motion: bool,

    #[rust]
    controller: SkeletonRegionController,
    #[rust]
    seeded: bool,
    #[rust]
    runtime_reserved_height: f64,
    #[rust]
    runtime_reduced_motion: bool,
}

impl ScriptHook for KitSkeletonRegion {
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
        let cx = vm.cx_mut();
        if !self.seeded && !apply.is_reload() {
            self.seeded = true;
            self.runtime_reserved_height = self.reserved_height;
            self.runtime_reduced_motion = self.reduced_motion;
            let h = if self.reserved_height > 0.0 {
                self.reserved_height
            } else {
                116.0
            };
            self.controller =
                SkeletonRegionController::new((360.0, h), self.anti_flash_delay_ms as u64);
        } else if apply.is_reload() {
            self.reserved_height = self.runtime_reserved_height;
            self.reduced_motion = self.runtime_reduced_motion;
        } else {
            self.runtime_reserved_height = self.reserved_height;
            self.runtime_reduced_motion = self.reduced_motion;
        }
        self.sync_slots(cx);
    }
}

impl WidgetNode for KitSkeletonRegion {
    fn widget_uid(&self) -> WidgetUid {
        self.view.widget_uid()
    }

    fn walk(&mut self, cx: &mut Cx) -> Walk {
        let mut w = self.view.walk(cx);
        if self.reserved_height > 0.0 {
            w.height = Size::Fixed(self.reserved_height);
        }
        w
    }

    fn area(&self) -> Area {
        self.view.area()
    }

    fn visible(&self) -> bool {
        self.view.visible()
    }

    fn set_visible(&mut self, cx: &mut Cx, visible: bool) {
        self.view.set_visible(cx, visible);
        self.sync_slots(cx);
    }

    fn redraw(&mut self, cx: &mut Cx) {
        self.view.redraw(cx);
    }

    fn children(&self, visit: &mut dyn FnMut(LiveId, WidgetRef)) {
        self.view.children(visit);
    }

    fn search_scope(&self) -> bool {
        self.view.search_scope()
    }

    fn find_widgets_from_point(&self, cx: &Cx, point: DVec2, found: &mut dyn FnMut(&WidgetRef)) {
        self.view.find_widgets_from_point(cx, point, found);
    }

    fn selection_text_len(&self) -> usize {
        self.view.selection_text_len()
    }

    fn selection_point_to_char_index(&self, cx: &Cx, abs: DVec2) -> Option<usize> {
        self.view.selection_point_to_char_index(cx, abs)
    }

    fn selection_set(&mut self, anchor: usize, cursor: usize) {
        self.view.selection_set(anchor, cursor);
    }

    fn selection_clear(&mut self) {
        self.view.selection_clear();
    }

    fn selection_select_all(&mut self) {
        self.view.selection_select_all();
    }

    fn selection_get_text_for_range(&self, start: usize, end: usize) -> String {
        self.view.selection_get_text_for_range(start, end)
    }

    fn selection_get_full_text(&self) -> String {
        self.view.selection_get_full_text()
    }
}

impl KitSkeletonRegion {
    pub fn phase(&self) -> AsyncContentPhase {
        self.controller.phase()
    }

    pub fn skeleton_flash_count(&self) -> usize {
        self.controller.skeleton_flash_count()
    }

    pub fn request_epoch(&self) -> u64 {
        self.controller.request_epoch()
    }

    pub fn begin_request(&mut self, cx: &mut Cx) -> u64 {
        let ep = self.controller.begin_request();
        self.sync_slots(cx);
        self.redraw(cx);
        ep
    }

    pub fn advance_time_ms(&mut self, cx: &mut Cx, delta_ms: u64) -> AsyncContentPhase {
        let ph = self.controller.advance_time_ms(delta_ms);
        self.sync_slots(cx);
        self.redraw(cx);
        ph
    }

    pub fn resolve_loaded(&mut self, cx: &mut Cx, epoch: u64) -> bool {
        let ok = self.controller.resolve_loaded(epoch);
        if ok {
            self.sync_slots(cx);
            self.redraw(cx);
        }
        ok
    }

    pub fn resolve_empty(&mut self, cx: &mut Cx, epoch: u64) -> bool {
        let ok = self.controller.resolve_empty(epoch);
        if ok {
            self.sync_slots(cx);
            self.redraw(cx);
        }
        ok
    }

    pub fn resolve_error(&mut self, cx: &mut Cx, epoch: u64) -> bool {
        let ok = self.controller.resolve_error(epoch);
        if ok {
            self.sync_slots(cx);
            self.redraw(cx);
        }
        ok
    }

    pub fn set_reserved_height(&mut self, cx: &mut Cx, height_px: f64) {
        self.reserved_height = height_px.max(0.0);
        self.runtime_reserved_height = self.reserved_height;
        self.redraw(cx);
    }

    pub fn set_reduced_motion(&mut self, cx: &mut Cx, reduced_motion: bool) {
        self.reduced_motion = reduced_motion;
        self.runtime_reduced_motion = reduced_motion;
        self.sync_slots(cx);
        self.redraw(cx);
    }

    fn sync_slots(&self, cx: &mut Cx) {
        let show_skel = self.controller.should_show_skeleton_bars();
        let skel_slot = self.view.widget(cx, ids!(skeleton_slot));
        let content_slot = self.view.widget(cx, ids!(content_slot));
        skel_slot.set_visible(cx, show_skel);
        content_slot.set_visible(cx, !show_skel);

        let rm = self.reduced_motion;
        fn propagate_skeletons(w: &WidgetRef, cx: &mut Cx, active: bool, rm: bool) {
            if let Some(mut sk) = w.borrow_mut::<KitSkeleton>() {
                sk.set_active(cx, active);
                sk.set_reduced_motion(cx, rm);
            }
            w.children(&mut |_, child| propagate_skeletons(&child, cx, active, rm));
        }
        propagate_skeletons(&skel_slot, cx, show_skel && self.view.visible(), rm);
    }
}

impl Widget for KitSkeletonRegion {
    fn is_interactive(&self) -> bool {
        false
    }

    fn semantics(&self, _cx: &Cx, node: &mut a11y_tree::Node) {
        node.role = a11y_tree::Role::Group;
        if !self.a11y_name.is_empty() {
            makepad_platform::a11y::set_string(&mut node.name, &self.a11y_name);
        }
        node.states
            .set(a11y_tree::States::BUSY, self.controller.parent_a11y_busy());
    }

    fn handle_event(&mut self, cx: &mut Cx, event: &Event, scope: &mut Scope) {
        self.view.handle_event(cx, event, scope);
    }

    fn draw_walk(&mut self, cx: &mut Cx2d, scope: &mut Scope, mut walk: Walk) -> DrawStep {
        if self.reserved_height > 0.0 {
            walk.height = Size::Fixed(self.reserved_height);
        }
        self.view.draw_walk(cx, scope, walk)
    }
}

impl KitSkeletonRegionRef {
    pub fn phase(&self) -> AsyncContentPhase {
        self.borrow().map_or(AsyncContentPhase::Idle, |w| w.phase())
    }

    pub fn skeleton_flash_count(&self) -> usize {
        self.borrow().map_or(0, |w| w.skeleton_flash_count())
    }

    pub fn begin_request(&self, cx: &mut Cx) -> u64 {
        self.borrow_mut().map_or(0, |mut w| w.begin_request(cx))
    }

    pub fn advance_time_ms(&self, cx: &mut Cx, delta_ms: u64) -> AsyncContentPhase {
        self.borrow_mut().map_or(AsyncContentPhase::Idle, |mut w| {
            w.advance_time_ms(cx, delta_ms)
        })
    }

    pub fn resolve_loaded(&self, cx: &mut Cx, epoch: u64) -> bool {
        self.borrow_mut()
            .is_some_and(|mut w| w.resolve_loaded(cx, epoch))
    }

    pub fn resolve_empty(&self, cx: &mut Cx, epoch: u64) -> bool {
        self.borrow_mut()
            .is_some_and(|mut w| w.resolve_empty(cx, epoch))
    }

    pub fn resolve_error(&self, cx: &mut Cx, epoch: u64) -> bool {
        self.borrow_mut()
            .is_some_and(|mut w| w.resolve_error(cx, epoch))
    }

    pub fn set_reserved_height(&self, cx: &mut Cx, height_px: f64) {
        if let Some(mut w) = self.borrow_mut() {
            w.set_reserved_height(cx, height_px);
        }
    }

    pub fn set_reduced_motion(&self, cx: &mut Cx, reduced_motion: bool) {
        if let Some(mut w) = self.borrow_mut() {
            w.set_reduced_motion(cx, reduced_motion);
        }
    }
}
