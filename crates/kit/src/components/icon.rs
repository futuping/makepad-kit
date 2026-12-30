//! Vector icon slot with bundled ISC-licensed Lucide assets, a non-collapsing
//! placeholder for missing SVGs, and decorative-by-default accessibility.
use crate::makepad_widgets::{makepad_draw::DrawSvg, *};
pub use makepad_kit_model::IconSize;

const XS: f64 = IconSize::ExtraSmall.px() as f64;
const SM: f64 = IconSize::Small.px() as f64;
const MD: f64 = IconSize::Default.px() as f64;
const LG: f64 = IconSize::Large.px() as f64;

script_mod! {
    use mod.prelude.widgets_internal.*
    use mod.res.*
    let p = mod.kit.palette

    mod.kit.icons = {
        plus: crate_resource("self:resources/icons/plus.svg")
        minus: crate_resource("self:resources/icons/minus.svg")
        check: crate_resource("self:resources/icons/check.svg")
        chevron_down: crate_resource("self:resources/icons/chevron-down.svg")
        chevron_left: crate_resource("self:resources/icons/chevron-left.svg")
        chevron_right: crate_resource("self:resources/icons/chevron-right.svg")
        ellipsis: crate_resource("self:resources/icons/ellipsis.svg")
        arrow_up_down: crate_resource("self:resources/icons/arrow-up-down.svg")
        file: crate_resource("self:resources/icons/file.svg")
        folder: crate_resource("self:resources/icons/folder.svg")
        folder_open: crate_resource("self:resources/icons/folder-open.svg")
        panel_left: crate_resource("self:resources/icons/panel-left.svg")
        search: crate_resource("self:resources/icons/search.svg")
        settings: crate_resource("self:resources/icons/settings.svg")
        trash: crate_resource("self:resources/icons/trash.svg")
        close: crate_resource("self:resources/icons/x.svg")
        copy: crate_resource("self:resources/icons/copy.svg")
        info: crate_resource("self:resources/icons/info.svg")
        circle_check: crate_resource("self:resources/icons/circle-check.svg")
        triangle_alert: crate_resource("self:resources/icons/triangle-alert.svg")
        circle_alert: crate_resource("self:resources/icons/circle-alert.svg")
        eye: crate_resource("self:resources/icons/eye.svg")
        eye_off: crate_resource("self:resources/icons/eye-off.svg")
        maximize: crate_resource("self:resources/icons/maximize.svg")
        scan: crate_resource("self:resources/icons/scan.svg")
        rotate_ccw: crate_resource("self:resources/icons/rotate-ccw.svg")
        calendar: crate_resource("self:resources/icons/calendar.svg")
        clock: crate_resource("self:resources/icons/clock.svg")
        upload: crate_resource("self:resources/icons/upload.svg")
    }

    mod.kit.DrawIconSlotBase = #(DrawIconSlot::script_component(vm))
    set_type_default() do #(DrawIconSlot::script_shader(vm)){
        ..mod.draw.DrawQuad
    }

    mod.kit.KitIconBase = #(KitIcon::register_widget(vm))
    mod.kit.KitIcon = set_type_default() do mod.kit.KitIconBase{
        width: Fit
        height: Fit
        align: Center
        clip_x: false
        clip_y: false
        size: #(MD)
        icon_walk: Walk{
            width: #(MD)
            height: #(MD)
        }
        draw_icon +: {
            color: p.foreground
        }
        draw_bg +: {
            color: #0000
            placeholder_stroke: uniform(p.muted)
            pixel: fn() {
                if self.missing < 0.5 {
                    return Pal.premul(self.color)
                }
                let w = self.rect_size.x
                let h = self.rect_size.y
                let s = Sdf2d.viewport(self.pos * self.rect_size)
                let ink = vec4(self.placeholder_stroke.rgb, self.placeholder_stroke.a * 0.7)
                s.box(0.75, 0.75, max(1.0, w - 1.5), max(1.0, h - 1.5), 2.5)
                s.stroke(ink, 1.0)
                let inset = min(3.5, min(w, h) * 0.28)
                s.move_to(inset, max(inset, h - inset))
                s.line_to(max(inset, w - inset), inset)
                s.stroke(ink, 1.0)
                return Pal.premul(self.color) * (1.0 - s.result.a) + s.result
            }
        }
    }

    mod.kit.KitIconMuted = mod.kit.KitIcon{
        draw_icon +: {
            color: p.muted
        }
    }

    mod.kit.KitIconXs = mod.kit.KitIcon{
        size: #(XS)
        icon_walk: Walk{width: #(XS) height: #(XS)}
    }

    mod.kit.KitIconSm = mod.kit.KitIcon{
        size: #(SM)
        icon_walk: Walk{width: #(SM) height: #(SM)}
    }

    mod.kit.KitIconLg = mod.kit.KitIcon{
        size: #(LG)
        icon_walk: Walk{width: #(LG) height: #(LG)}
    }
}

#[derive(Script, ScriptHook)]
#[repr(C)]
pub struct DrawIconSlot {
    #[deref]
    draw_super: DrawQuad,
    #[live]
    missing: f32,
}

#[derive(Script, ScriptHook, Widget)]
pub struct KitIcon {
    #[uid]
    uid: WidgetUid,
    #[source]
    source: ScriptObjectRef,
    #[redraw]
    #[live]
    draw_bg: DrawIconSlot,
    #[live]
    pub draw_icon: DrawSvg,
    #[live]
    icon_walk: Walk,
    #[live(16.0)]
    pub size: f64,
    /// Accessible name for informative icons. Leave empty for decorative icons,
    /// which are hidden from the semantic tree and never take focus.
    #[live]
    pub a11y_name: ArcStringMut,
    #[live(true)]
    #[visible]
    visible: bool,
    #[walk]
    walk: Walk,
    #[layout]
    layout: Layout,
}

impl KitIcon {
    pub fn side(&self) -> f64 {
        if self.size > 0.0 {
            self.size
        } else if let Size::Fixed(w) = self.icon_walk.width {
            w
        } else {
            MD
        }
    }

    pub fn a11y_name(&self) -> &str {
        self.a11y_name.as_ref()
    }

    pub fn set_a11y_name(&mut self, cx: &mut Cx, name: &str) {
        if self.a11y_name.as_ref() != name {
            self.a11y_name.set(name);
            self.draw_bg.redraw(cx);
        }
    }

    fn has_script_label(&self, cx: &Cx) -> bool {
        let Some(vm) = cx.script_vm.as_ref() else {
            return false;
        };
        let heap = vm.heap_ref();
        let source = self.source.as_object();
        if source == ScriptObject::ZERO
            || (self.source.heap_key() != 0 && self.source.heap_key() != heap.heap_key())
        {
            return false;
        }
        let Some(props) = heap
            .value(source, live_id!(a11y).into(), NoTrap)
            .as_object()
        else {
            return false;
        };
        let label = heap.value(props, live_id!(label).into(), NoTrap);
        heap.string_with(label, |_, text| !text.is_empty())
            .unwrap_or(false)
    }
}

impl Widget for KitIcon {
    fn semantics(&self, cx: &Cx, node: &mut a11y_tree::Node) {
        node.role = a11y_tree::Role::Image;
        let name = self.a11y_name.as_ref();
        if !name.is_empty() {
            node.name.clear();
            node.name.push_str(name);
        } else if !self.has_script_label(cx) {
            node.states.insert(a11y_tree::States::HIDDEN);
        }
    }

    fn is_interactive(&self) -> bool {
        false
    }

    fn handle_event(&mut self, _cx: &mut Cx, _event: &Event, _scope: &mut Scope) {}

    fn measure_width(
        &mut self,
        _cx: &mut Cx2d,
        over: Option<&makepad_widgets::width_override::WidthOverride>,
    ) -> Option<f64> {
        if over.is_some_and(|o| o.opaque) {
            return None;
        }
        let visible = over.and_then(|o| o.visible).unwrap_or(self.visible);
        if !visible {
            return Some(0.0);
        }
        let margin = over.and_then(|o| o.margin).unwrap_or(self.walk.margin);
        let width = over.and_then(|o| o.width).unwrap_or(self.walk.width);
        match width {
            Size::Fixed(w) => Some(w + margin.width()),
            Size::Fill { min, .. } => Some(min.unwrap_or(0.0) + margin.width()),
            w if w.is_fit() => {
                let pad = over.and_then(|o| o.padding).unwrap_or(self.layout.padding);
                Some(pad.width() + self.side() + margin.width())
            }
            _ => None,
        }
    }

    fn draw_walk(&mut self, cx: &mut Cx2d, _scope: &mut Scope, walk: Walk) -> DrawStep {
        if !self.visible {
            return DrawStep::done();
        }
        let side = self.side();
        let fixed = Walk {
            width: Size::Fixed(side),
            height: Size::Fixed(side),
            ..self.icon_walk
        };
        let has_svg = (self.draw_icon.svg.is_some() || self.draw_icon.svg_doc.is_some())
            && self.draw_icon.measure(cx.cx, fixed).is_some()
            && self
                .draw_icon
                .svg_doc
                .as_ref()
                .is_some_and(|doc| !doc.root.is_empty());
        self.draw_bg.missing = if has_svg { 0.0 } else { 1.0 };
        self.draw_bg.begin(cx, walk, self.layout);
        if has_svg {
            self.draw_icon.draw_walk(cx, fixed);
        } else {
            cx.walk_turtle(fixed);
        }
        self.draw_bg.end(cx);
        DrawStep::done()
    }
}

impl KitIconRef {
    pub fn a11y_name(&self) -> String {
        self.borrow()
            .map(|i| i.a11y_name().to_owned())
            .unwrap_or_default()
    }

    pub fn set_a11y_name(&self, cx: &mut Cx, name: &str) {
        if let Some(mut i) = self.borrow_mut() {
            i.set_a11y_name(cx, name);
        }
    }
}
