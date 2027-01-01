//! Interactive `shadcn/ui`-style navigation pill, underline tab, theme icon button
//! and numbered code block widgets for the Makepad Kit Web documentation portal.
use makepad_kit::prelude::*;

script_mod! {
    use mod.prelude.widgets_internal.*
    use mod.widgets.*
    use mod.kit.*

    mod.web = {}

    mod.web.DrawNavPillBase = #(DrawNavPill::script_component(vm))
    set_type_default() do #(DrawNavPill::script_shader(vm)){
        ..mod.draw.DrawQuad
    }

    mod.web.NavButtonBase = #(WebNavButton::register_widget(vm))
    mod.web.SidebarItem = set_type_default() do mod.web.NavButtonBase{
        width: Fill
        height: 30
        clip_x: false
        clip_y: false
        padding: Inset{left: 10 right: 10 top: 0 bottom: 0}
        align: Align{x: 0.0 y: 0.5}
        active: false
        underline_mode: false
        muted_when_inactive: false
        draw_bg +: {
            border_radius: 8.0
            active: 0.0
            hover: 0.0
            focus: 0.0
            underline_mode: 0.0
            split_circle: 0.0
            bg_hover: uniform(mod.web_palette.pill_hover)
            bg_active: uniform(mod.web_palette.pill_bg)
            ink_active: uniform(mod.web_palette.foreground)
            halo_color: uniform(mod.kit.palette.halo)

            vertex: fn() {
                self.vertex_pos = self.clip_and_transform_vertex(
                    self.rect_pos - vec2(3.0, 3.0),
                    self.rect_size + vec2(6.0, 6.0)
                )
            }

            pixel: fn() {
                let q = self.pos * (self.rect_size + vec2(6.0, 6.0)) - vec2(3.0, 3.0)
                let dpi = max(self.draw_pass.dpi_factor, 0.001)
                if self.underline_mode > 0.5 {
                    let in_x = step(0.0, q.x) * step(q.x, self.rect_size.x)
                    let in_bar = step(self.rect_size.y - 2.0, q.y) * step(q.y, self.rect_size.y)
                    let alpha = in_x * in_bar * self.active
                    return Pal.premul(self.ink_active) * alpha
                }

                let origin = self.rect_pos + self.draw_list.view_shift
                let lo = floor(origin * dpi + vec2(0.5)) / dpi - origin
                let hi = floor((origin + self.rect_size) * dpi + vec2(0.5)) / dpi - origin
                let r = min(self.border_radius, min(hi.x - lo.x, hi.y - lo.y) * 0.5)
                let d = abs(q - (lo + hi) * 0.5) - (hi - lo) * 0.5 + vec2(r)
                let dist = length(max(d, vec2(0.0))) + min(max(d.x, d.y), 0.0) - r
                let aa = dpi
                let outside = clamp(0.5 - dist * aa, 0.0, 1.0)
                let halo = (clamp(0.5 - (dist - 3.0) * aa, 0.0, 1.0) - outside) * self.focus

                let fill = mix(
                    vec4(0.0, 0.0, 0.0, 0.0),
                    self.bg_hover,
                    self.hover * (1.0 - self.active)
                )
                let final_fill = mix(fill, self.bg_active, self.active)
                let pill_col = Pal.premul(final_fill) * outside + Pal.premul(self.halo_color) * halo
                if self.split_circle > 0.5 {
                    let c = self.rect_size * 0.5
                    let cd = length(q - c)
                    let ring = clamp(0.5 - abs(cd - 6.3) * aa * 0.85, 0.0, 1.0)
                    let semi = clamp((5.7 - cd) * aa, 0.0, 1.0) * clamp((q.x - c.x) * aa + 0.5, 0.0, 1.0)
                    let glyph = clamp(ring + semi, 0.0, 1.0)
                    return pill_col * (1.0 - glyph) + Pal.premul(self.ink_active) * glyph
                }
                return pill_col
            }
        }
        draw_text +: {
            color: mod.web_palette.foreground
            text_style: mod.kit.medium{
                font_size: 9.6
                line_spacing: 1.0
            }
        }
    }

    // Full-row clickable left-sidebar navigation pill (`width: Fill`, `12.8px` medium).
    mod.web.SidebarNavItem = mod.web.SidebarItem{
        width: Fill
    }

    mod.web.TopNavItem = mod.web.SidebarItem{
        width: Fit
        height: 32
        padding: Inset{left: 10 right: 10 top: 0 bottom: 0}
        align: Align{x: 0.5 y: 0.5}
        muted_when_inactive: true
        high_contrast_nav: true
        draw_bg +: {
            bg_active: uniform(#0000)
        }
        draw_text +: {
            text_style: mod.kit.medium{
                font_size: 10.5
                line_spacing: 1.0
            }
        }
    }

    mod.web.UnderlineTab = mod.web.SidebarItem{
        width: Fit
        height: 34
        padding: Inset{left: 1 right: 1 top: 0 bottom: 6}
        align: Align{x: 0.5 y: 0.5}
        underline_mode: true
        muted_when_inactive: true
        draw_text +: {
            text_style: mod.kit.medium{
                font_size: 10.5
                line_spacing: 1.0
            }
        }
    }

    mod.web.TocItem = mod.web.SidebarItem{
        width: Fill
        height: 25
        padding: Inset{left: 0 right: 4 top: 0 bottom: 0}
        align: Align{x: 0.0 y: 0.5}
        muted_when_inactive: true
        draw_bg +: {
            bg_active: uniform(#0000)
            bg_hover: uniform(#0000)
        }
        draw_text +: {
            text_style: mod.kit.regular{
                font_size: 9.6
                line_spacing: 1.0
            }
        }
    }

    // Iconic shadcn/ui split-circle theme contrast toggle button (`32x32`, `radius: 8`).
    mod.web.ThemeToggleBtn = mod.web.SidebarItem{
        width: 32
        height: 32
        padding: 0
        align: Center
        split_circle_icon: true
        a11y_name: "Toggle theme"
        text: ""
    }

    // Diagonal `//` brand mark matching shadcn/ui header proportions.
    mod.web.BrandMark = View{
        width: 18
        height: 18
        show_bg: true
        draw_bg +: {
            ink: uniform(mod.web_palette.foreground)
            pixel: fn() {
                let s = Sdf2d.viewport(self.pos * self.rect_size)
                s.move_to(2.0, 15.0)
                s.line_to(10.0, 3.0)
                s.move_to(8.5, 15.0)
                s.line_to(16.5, 3.0)
                s.stroke(self.ink, 2.2)
                return s.result
            }
        }
    }
}

#[cfg(feature = "forms")]
mod portal_search_dsl {
    use makepad_kit::prelude::*;
    script_mod! {
        use mod.prelude.widgets_internal.*
        use mod.widgets.*
        use mod.kit.*

        mod.web.PortalSearchBox = mod.kit.KitSearchInput{
            width: Fill
            height: 30.0
            draw_chrome +: { border_radius: 8.0 }
        }
    }
}

#[cfg(not(feature = "forms"))]
mod portal_search_dsl {
    use makepad_kit::prelude::*;
    script_mod! {
        use mod.prelude.widgets_internal.*
        use mod.widgets.*
        use mod.kit.*

        mod.web.PortalSearchBox = mod.kit.KitTextInputSm{
            width: Fill
            height: 30.0
            draw_chrome +: { border_radius: 8.0 }
        }
    }
}

pub fn register_widgets(vm: &mut ScriptVm) {
    self::script_mod(vm);
    portal_search_dsl::script_mod(vm);
}

#[derive(Clone, Debug, Default)]
pub enum WebNavAction {
    #[default]
    None,
    Clicked,
}

#[derive(Script, ScriptHook)]
#[repr(C)]
pub struct DrawNavPill {
    #[deref]
    draw_super: DrawQuad,
    #[live(8.0)]
    border_radius: f32,
    #[live]
    active: f32,
    #[live]
    hover: f32,
    #[live]
    focus: f32,
    #[live]
    underline_mode: f32,
    #[live]
    split_circle: f32,
}

#[derive(Script, Widget)]
pub struct WebNavButton {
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
    draw_bg: DrawNavPill,
    #[live]
    draw_text: DrawText,
    #[live]
    pub text: ArcStringMut,
    #[live]
    pub a11y_name: ArcStringMut,
    #[live(false)]
    pub active: bool,
    #[live(false)]
    pub underline_mode: bool,
    #[live(false)]
    pub muted_when_inactive: bool,
    #[live(false)]
    pub high_contrast_nav: bool,
    #[live(false)]
    pub split_circle_icon: bool,
    #[live(true)]
    #[visible]
    pub visible: bool,

    #[rust]
    seeded: bool,
    #[rust]
    runtime_active: bool,
    #[rust]
    runtime_visible: bool,
    #[rust]
    hovered: bool,
    #[rust]
    pointer_activating: bool,
    #[rust]
    key_focus_visible: bool,
}

impl ScriptHook for WebNavButton {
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
            self.runtime_active = self.active;
            self.runtime_visible = self.visible;
        } else if apply.is_reload() {
            self.active = self.runtime_active;
            self.visible = self.runtime_visible;
        } else {
            self.runtime_active = self.active;
            self.runtime_visible = self.visible;
        }
    }
}

impl WebNavButton {
    pub fn set_active(&mut self, cx: &mut Cx, active: bool) {
        self.runtime_active = active;
        if self.active != active {
            self.active = active;
            self.draw_bg.redraw(cx);
        }
    }

    pub fn set_visible(&mut self, cx: &mut Cx, visible: bool) {
        self.runtime_visible = visible;
        if !visible {
            self.hovered = false;
            self.pointer_activating = false;
        }
        if self.visible != visible {
            self.visible = visible;
            self.draw_bg.redraw(cx);
        }
    }

    fn ink_color(&self, cx: &mut Cx) -> Vec4 {
        let light = base_theme(cx) == BaseTheme::Light;
        if self.active || !self.muted_when_inactive || self.hovered {
            if light {
                vec4(0.039, 0.039, 0.039, 1.0)
            } else {
                vec4(0.980, 0.980, 0.980, 1.0)
            }
        } else if self.high_contrast_nav {
            if light {
                vec4(0.039, 0.039, 0.039, 0.72)
            } else {
                vec4(0.980, 0.980, 0.980, 0.76)
            }
        } else if light {
            vec4(0.451, 0.451, 0.451, 1.0)
        } else {
            vec4(0.631, 0.631, 0.631, 1.0)
        }
    }
}

impl Widget for WebNavButton {
    fn semantics(&self, _cx: &Cx, node: &mut a11y_tree::Node) {
        node.role = a11y_tree::Role::Button;
        let label = if !self.a11y_name.as_ref().is_empty() {
            self.a11y_name.as_ref()
        } else {
            self.text.as_ref()
        };
        node.name.clear();
        node.name.push_str(label);
        node.states.set(a11y_tree::States::SELECTED, self.active);
        node.states.set(a11y_tree::States::FOCUSABLE, true);
        node.actions = a11y_tree::Actions::PRESS | a11y_tree::Actions::FOCUS;
    }

    fn handle_action(
        &mut self,
        cx: &mut Cx,
        action: &a11y_tree::ActionRequest,
        _scope: &mut Scope,
    ) -> a11y_tree::ActionResult {
        use a11y_tree::{ActionResult, Actions as A};
        match action.action {
            A::PRESS => {
                cx.widget_action(self.uid, WebNavAction::Clicked);
                ActionResult::Handled
            }
            A::FOCUS => {
                self.pointer_activating = false;
                self.key_focus_visible = true;
                cx.set_key_focus(self.draw_bg.area());
                self.draw_bg.redraw(cx);
                ActionResult::Handled
            }
            _ => ActionResult::Unhandled,
        }
    }

    fn handle_event(&mut self, cx: &mut Cx, event: &Event, _scope: &mut Scope) {
        if !self.visible {
            return;
        }
        if self.hovered {
            if let Event::Scroll(se) = event {
                if se.scroll.y.abs() > 0.5 || se.scroll.x.abs() > 0.5 {
                    self.hovered = false;
                    self.draw_bg.redraw(cx);
                }
            }
        }
        match event.hits(cx, self.draw_bg.area()) {
            Hit::FingerHoverIn(_) | Hit::FingerHoverOver(_) => {
                cx.set_cursor(MouseCursor::Hand);
                if !self.hovered {
                    self.hovered = true;
                    self.draw_bg.redraw(cx);
                }
            }
            Hit::FingerHoverOut(_) => {
                if self.hovered {
                    self.hovered = false;
                    self.draw_bg.redraw(cx);
                }
            }
            Hit::FingerDown(fe) if fe.is_primary_hit() => {
                self.pointer_activating = true;
                self.key_focus_visible = false;
                cx.set_key_focus(Area::Empty);
                self.draw_bg.redraw(cx);
            }
            Hit::FingerUp(fe) if fe.is_primary_hit() && fe.is_over => {
                self.pointer_activating = false;
                cx.widget_action(self.uid, WebNavAction::Clicked);
            }
            Hit::KeyFocus(_) => {
                if !std::mem::take(&mut self.pointer_activating) {
                    self.key_focus_visible = true;
                }
                self.draw_bg.redraw(cx);
            }
            Hit::KeyFocusLost(_) => {
                self.pointer_activating = false;
                self.key_focus_visible = false;
                self.draw_bg.redraw(cx);
            }
            Hit::KeyDown(ke)
                if matches!(
                    ke.key_code,
                    KeyCode::ReturnKey | KeyCode::NumpadEnter | KeyCode::Space
                ) && !ke.is_repeat =>
            {
                cx.widget_action(self.uid, WebNavAction::Clicked);
            }
            _ => {}
        }
    }

    fn draw_walk(&mut self, cx: &mut Cx2d, _scope: &mut Scope, walk: Walk) -> DrawStep {
        self.runtime_visible = self.visible;
        if !self.visible {
            return DrawStep::done();
        }
        self.seeded = true;
        let focused = self.key_focus_visible
            && !self.draw_bg.area().is_empty()
            && cx.cx.cx.has_key_focus(self.draw_bg.area());
        self.draw_bg.active = if self.active { 1.0 } else { 0.0 };
        self.draw_bg.hover = if self.hovered { 1.0 } else { 0.0 };
        self.draw_bg.focus = if focused { 1.0 } else { 0.0 };
        self.draw_bg.underline_mode = if self.underline_mode { 1.0 } else { 0.0 };
        self.draw_bg.split_circle = if self.split_circle_icon { 1.0 } else { 0.0 };
        self.draw_text.color = self.ink_color(cx.cx.cx);

        let unclipped_layout = Layout {
            clip_x: false,
            clip_y: false,
            ..self.layout
        };
        self.draw_bg.begin(cx, walk, unclipped_layout);
        if !self.text.as_ref().is_empty() {
            self.draw_text.draw_walk(
                cx,
                Walk::fit(),
                Align { x: 0.0, y: 0.5 },
                self.text.as_ref(),
            );
        }
        self.draw_bg.end(cx);
        cx.add_nav_stop(self.draw_bg.area(), NavRole::TextInput, Inset::default());
        DrawStep::done()
    }

    fn text(&self) -> String {
        self.text.as_ref().to_owned()
    }

    fn set_text(&mut self, cx: &mut Cx, v: &str) {
        self.text.as_mut_empty().push_str(v);
        self.draw_bg.redraw(cx);
    }
}

impl WebNavButtonRef {
    pub fn clicked(&self, actions: &Actions) -> bool {
        let Some(uid) = self.borrow().map(|inner| inner.uid) else {
            return false;
        };
        actions
            .filter_widget_actions_cast::<WebNavAction>(uid)
            .any(|action| matches!(action, WebNavAction::Clicked))
    }

    pub fn set_active(&self, cx: &mut Cx, active: bool) {
        if let Some(mut inner) = self.borrow_mut() {
            inner.set_active(cx, active);
        }
    }

    pub fn set_visible(&self, cx: &mut Cx, visible: bool) {
        if let Some(mut inner) = self.borrow_mut() {
            inner.set_visible(cx, visible);
        }
    }
}
