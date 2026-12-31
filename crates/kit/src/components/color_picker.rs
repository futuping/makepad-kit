//! Un-premultiplied color & alpha picker (`K-053 KitColorPicker`) aligned with `shadcn/ui Base`.
//!
//! Separates color space (`sRGB` / `Display P3`), committed color, live drag preview, `alpha`
//! (`0..=1000` permille so `alpha = 0` preserves original `(r, g, b)` 100% intact!), and typed
//! HEX / `rgb(...)` / `rgba(...)` draft. Continuous pointer drags (`cx.claim_finger_drag`) on the
//! SV square, Hue bar, or Alpha bar emit `PreviewChanged` only and commit strictly once on
//! release; `Escape`, finger cancel, partial HEX (`#256`, `#2563`), or out-of-range channels
//! never pollute the committed color. Coordinates floating popup via `AnchoredPopupController`.

use crate::{
    components::{
        host::{
            draw_centered_single_line, AnchoredPopupController, DrawKitPopupSurface, KitHost,
            PopupDrawSpec, PopupLifecycleOutcome,
        },
        text_input::KitTextInputWidgetExt,
    },
    makepad_widgets::{
        overlay_place::{claim_escape, PlaceAlign, Placement, Side},
        *,
    },
};
pub use makepad_kit_model::{
    ColorPickerState, ColorSpaceTag, ColorValidationError, ColorValue, PickerMetrics,
};

const PK: PickerMetrics = PickerMetrics::DEFAULT;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ActiveColorDrag {
    SvSquare,
    HueBar,
    AlphaBar,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ColorFooterHover {
    ZeroAlpha,
    Cancel,
    Apply,
}

#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub enum KitColorPickerAction {
    #[default]
    None,
    PreviewChanged(ColorValue),
    Committed(ColorValue),
    Rejected(ColorValidationError),
    Cancelled(ColorValue),
}

script_mod! {
    use mod.prelude.widgets_internal.*
    use mod.widgets.*
    let p = mod.kit.palette

    mod.kit.DrawKitColorSwatchBase = #(DrawKitColorSwatch::script_component(vm))
    set_type_default() do #(DrawKitColorSwatch::script_shader(vm)){
        ..mod.draw.DrawQuad
    }

    mod.kit.DrawKitColorSvSquareBase = #(DrawKitColorSvSquare::script_component(vm))
    set_type_default() do #(DrawKitColorSvSquare::script_shader(vm)){
        ..mod.draw.DrawQuad
    }

    mod.kit.DrawKitColorHueBarBase = #(DrawKitColorHueBar::script_component(vm))
    set_type_default() do #(DrawKitColorHueBar::script_shader(vm)){
        ..mod.draw.DrawQuad
    }

    mod.kit.DrawKitColorAlphaBarBase = #(DrawKitColorAlphaBar::script_component(vm))
    set_type_default() do #(DrawKitColorAlphaBar::script_shader(vm)){
        ..mod.draw.DrawQuad
    }

    mod.kit.DrawKitColorPillBtnBase = #(DrawKitColorPillBtn::script_component(vm))
    set_type_default() do #(DrawKitColorPillBtn::script_shader(vm)){
        ..mod.draw.DrawQuad
    }

    mod.kit.KitColorPickerBase = #(KitColorPicker::register_widget(vm))
    mod.kit.KitColorPicker = set_type_default() do mod.kit.KitColorPickerBase{
        width: Fill
        height: Fit
        flow: Down
        spacing: 6.0
        clip_x: false
        clip_y: false
        enabled: true
        required: false
        label: ""
        description: ""
        value_hex: "#2563EB"

        draw_backdrop +: {
            pixel: fn() {
                return vec4(0.0, 0.0, 0.0, 0.0)
            }
        }

        draw_swatch +: {
            stroke_color: uniform(p.input_stroke)
            pixel: fn() {
                let q = self.pos * self.rect_size
                let sdf = Sdf2d.viewport(q)
                let cell = floor(q.x / 6.0) + floor(q.y / 6.0)
                let checker = mix(vec3(0.92, 0.92, 0.93), vec3(0.76, 0.76, 0.78), mod(cell, 2.0))
                let blended = mix(checker, self.rgb_color.rgb, clamp(self.alpha_val, 0.0, 1.0))
                sdf.box(0.5, 0.5, self.rect_size.x - 1.0, self.rect_size.y - 1.0, 8.0)
                sdf.fill(vec4(blended, 1.0))
                sdf.stroke(self.stroke_color, 1.0)
                return sdf.result
            }
        }

        draw_popup +: {
            bg_color: uniform(p.popover)
            stroke_color: uniform(p.popover_stroke)
        }

        draw_sv +: {
            open_t: 1.0
            stroke_color: uniform(p.popover_stroke)
            pixel: fn() {
                let uv = clamp(self.pos, vec2(0.0), vec2(1.0))
                let s = uv.x
                let v = 1.0 - uv.y
                let col = mix(vec3(1.0), self.pure_hue.rgb, s) * v
                let q = self.pos * self.rect_size
                let sdf = Sdf2d.viewport(q)
                sdf.box(0.5, 0.5, self.rect_size.x - 1.0, self.rect_size.y - 1.0, 7.0)
                sdf.fill(vec4(col, self.open_t))
                sdf.stroke(vec4(self.stroke_color.rgb, self.stroke_color.a * self.open_t), 1.0)

                let cx_pt = clamp(self.sat_val, 0.0, 1.0) * self.rect_size.x
                let cy_pt = (1.0 - clamp(self.val_val, 0.0, 1.0)) * self.rect_size.y
                sdf.circle(cx_pt, cy_pt, 5.5)
                sdf.stroke(vec4(0.0, 0.0, 0.0, 0.55 * self.open_t), 2.5)
                sdf.circle(cx_pt, cy_pt, 5.5)
                sdf.stroke(vec4(1.0, 1.0, 1.0, 0.98 * self.open_t), 1.5)
                return sdf.result
            }
        }

        draw_hue +: {
            open_t: 1.0
            pixel: fn() {
                let t = clamp(self.pos.x, 0.0, 1.0) * 6.0
                let r = clamp(abs(t - 3.0) - 1.0, 0.0, 1.0)
                let g = clamp(2.0 - abs(t - 2.0), 0.0, 1.0)
                let b = clamp(2.0 - abs(t - 4.0), 0.0, 1.0)
                let q = self.pos * self.rect_size
                let sdf = Sdf2d.viewport(q)
                sdf.box(0.5, 0.5, self.rect_size.x - 1.0, self.rect_size.y - 1.0, 6.5)
                sdf.fill(vec4(r, g, b, self.open_t))

                let tx = clamp(self.hue_norm, 0.0, 1.0) * (self.rect_size.x - 10.0) + 5.0
                sdf.circle(tx, self.rect_size.y * 0.5, 5.5)
                sdf.fill(vec4(1.0, 1.0, 1.0, self.open_t))
                sdf.stroke(vec4(0.1, 0.1, 0.12, 0.75 * self.open_t), 1.5)
                return sdf.result
            }
        }

        draw_alpha +: {
            open_t: 1.0
            stroke_color: uniform(p.popover_stroke)
            pixel: fn() {
                let q = self.pos * self.rect_size
                let cell = floor(q.x / 5.0) + floor(q.y / 5.0)
                let checker = mix(vec3(0.92, 0.92, 0.93), vec3(0.75, 0.75, 0.78), mod(cell, 2.0))
                let a = clamp(self.pos.x, 0.0, 1.0)
                let col = mix(checker, self.rgb_color.rgb, a)
                let sdf = Sdf2d.viewport(q)
                sdf.box(0.5, 0.5, self.rect_size.x - 1.0, self.rect_size.y - 1.0, 6.5)
                sdf.fill(vec4(col, self.open_t))
                sdf.stroke(vec4(self.stroke_color.rgb, self.stroke_color.a * self.open_t), 1.0)

                let tx = clamp(self.alpha_val, 0.0, 1.0) * (self.rect_size.x - 10.0) + 5.0
                sdf.circle(tx, self.rect_size.y * 0.5, 5.5)
                sdf.fill(vec4(1.0, 1.0, 1.0, self.open_t))
                sdf.stroke(vec4(0.1, 0.1, 0.12, 0.75 * self.open_t), 1.5)
                return sdf.result
            }
        }

        draw_pill_btn +: {
            open_t: 1.0
            primary_bg: uniform(p.primary)
            primary_hover_bg: uniform(p.primary_hover)
            outline_bg: uniform(p.outline)
            outline_hover_bg: uniform(p.outline_hover)
            stroke_color: uniform(p.outline_stroke)
            pixel: fn() {
                let sdf = Sdf2d.viewport(self.pos * self.rect_size)
                sdf.box(0.5, 0.5, self.rect_size.x - 1.0, self.rect_size.y - 1.0, 7.0)
                if self.is_primary > 0.5 {
                    let bg = mix(self.primary_bg, self.primary_hover_bg, self.hovered)
                    sdf.fill(vec4(bg.rgb, bg.a * self.open_t))
                } else {
                    let bg = mix(self.outline_bg, self.outline_hover_bg, self.hovered)
                    sdf.fill(vec4(bg.rgb, bg.a * self.open_t))
                    sdf.stroke(vec4(self.stroke_color.rgb, self.stroke_color.a * self.open_t), 1.0)
                }
                return sdf.result
            }
        }

        draw_popup_text +: {
            ink_centered: false
            color_dither: 0.0
            color: p.foreground
            text_style: mod.kit.medium{
                font_size: 9.25
                line_spacing: 1.0
            }
        }

        draw_primary_btn_text +: {
            ink_centered: false
            color_dither: 0.0
            color: p.primary_ink
            text_style: mod.kit.medium{
                font_size: 9.25
                line_spacing: 1.0
            }
        }

        label_row := View{
            visible: false
            width: Fill
            height: Fit
            flow: Right
            spacing: 3.0
            clip_x: false
            clip_y: false
            title_lbl := mod.kit.KitLabel{ text: "" }
            req_lbl := mod.kit.KitLabel{
                visible: false
                text: "*"
                draw_text +: { color: p.destructive }
            }
        }

        control_row := View{
            width: Fill
            height: Fit
            flow: Right
            align: Align{ y: 0.5 }
            spacing: 8.0
            clip_x: false
            clip_y: false

            swatch_slot := View{
                width: 32.0
                height: 32.0
                clip_x: false
                clip_y: false
            }
            input := mod.kit.KitTextInput{
                width: Fill
                a11y_name: "Color HEX or RGBA input"
                empty_text: "#RRGGBB or rgba(r, g, b, a)"
            }
            open_btn := mod.kit.KitButtonOutline{
                height: 32.0
                draw_bg.border_radius: 10.0
                text: "Swatch"
            }
        }

        caption_lbl := mod.kit.KitLabelCaption{
            visible: true
            width: Fill
            text: ""
        }
    }
}

#[derive(Script, ScriptHook)]
#[repr(C)]
pub struct DrawKitColorSwatch {
    #[deref]
    draw_super: DrawQuad,
    #[live]
    rgb_color: Vec4f,
    #[live(1.0)]
    alpha_val: f32,
}

#[derive(Script, ScriptHook)]
#[repr(C)]
pub struct DrawKitColorSvSquare {
    #[deref]
    draw_super: DrawQuad,
    #[live(1.0)]
    open_t: f32,
    #[live]
    pure_hue: Vec4f,
    #[live]
    sat_val: f32,
    #[live]
    val_val: f32,
}

#[derive(Script, ScriptHook)]
#[repr(C)]
pub struct DrawKitColorHueBar {
    #[deref]
    draw_super: DrawQuad,
    #[live(1.0)]
    open_t: f32,
    #[live]
    hue_norm: f32,
}

#[derive(Script, ScriptHook)]
#[repr(C)]
pub struct DrawKitColorAlphaBar {
    #[deref]
    draw_super: DrawQuad,
    #[live(1.0)]
    open_t: f32,
    #[live]
    rgb_color: Vec4f,
    #[live(1.0)]
    alpha_val: f32,
}

#[derive(Script, ScriptHook)]
#[repr(C)]
pub struct DrawKitColorPillBtn {
    #[deref]
    draw_super: DrawQuad,
    #[live(1.0)]
    open_t: f32,
    #[live]
    is_primary: f32,
    #[live]
    hovered: f32,
}

#[derive(Script, WidgetRef, WidgetSet, WidgetRegister)]
pub struct KitColorPicker {
    #[source]
    source: ScriptObjectRef,
    #[deref]
    view: View,

    #[live]
    draw_backdrop: DrawQuad,
    #[live]
    draw_swatch: DrawKitColorSwatch,
    #[live]
    draw_popup: DrawKitPopupSurface,
    #[live]
    draw_sv: DrawKitColorSvSquare,
    #[live]
    draw_hue: DrawKitColorHueBar,
    #[live]
    draw_alpha: DrawKitColorAlphaBar,
    #[live]
    draw_pill_btn: DrawKitColorPillBtn,
    #[live]
    draw_popup_text: DrawText,
    #[live]
    draw_primary_btn_text: DrawText,

    #[live(true)]
    pub enabled: bool,
    #[live(false)]
    pub required: bool,
    #[live]
    pub label: String,
    #[live]
    pub description: String,
    #[live]
    pub value_hex: String,

    #[rust]
    state: ColorPickerState,
    #[rust]
    popup: AnchoredPopupController,
    #[rust]
    seeded: bool,
    #[rust]
    runtime_enabled: bool,
    #[rust]
    runtime_required: bool,
    #[rust]
    active_drag: Option<ActiveColorDrag>,
    #[rust]
    hovered_btn: Option<ColorFooterHover>,
    #[rust]
    sv_rect: Rect,
    #[rust]
    hue_rect: Rect,
    #[rust]
    alpha_rect: Rect,
    #[rust]
    zero_alpha_btn_rect: Rect,
    #[rust]
    cancel_btn_rect: Rect,
    #[rust]
    apply_btn_rect: Rect,
}

impl ScriptHook for KitColorPicker {
    fn on_after_new(&mut self, vm: &mut ScriptVm) {
        self.popup.init_new(vm);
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
        let cx = vm.cx_mut();
        if !self.seeded && !apply.is_reload() {
            self.seeded = true;
            self.runtime_enabled = self.enabled;
            self.runtime_required = self.required;
            if !self.value_hex.trim().is_empty() {
                if let Ok(c) = ColorValue::parse_strict(&self.value_hex, ColorSpaceTag::Srgb) {
                    self.state.set_committed_silent(c);
                }
            }
            self.sync_input_from_state(cx);
        } else if apply.is_reload() {
            self.enabled = self.runtime_enabled;
            self.required = self.runtime_required;
        } else {
            self.runtime_enabled = self.enabled;
            self.runtime_required = self.required;
        }
        self.sync_chrome(cx);
        self.popup.redraw(cx);
    }
}

impl WidgetNode for KitColorPicker {
    fn widget_uid(&self) -> WidgetUid {
        self.view.widget_uid()
    }

    fn walk(&mut self, cx: &mut Cx) -> Walk {
        self.view.walk(cx)
    }

    fn area(&self) -> Area {
        self.view.area()
    }

    fn visible(&self) -> bool {
        self.view.visible()
    }

    fn set_visible(&mut self, cx: &mut Cx, visible: bool) {
        if !visible {
            if self.state.is_popup_open() {
                self.close_popup_inner(cx, false, false);
            }
            self.popup
                .clear_swallow_and_lock(cx, self.draw_backdrop.area());
        }
        self.view.set_visible(cx, visible);
    }

    fn redraw(&mut self, cx: &mut Cx) {
        self.popup.redraw(cx);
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
}

impl KitColorPicker {
    pub fn enabled(&self) -> bool {
        self.enabled
    }

    pub fn state(&self) -> &ColorPickerState {
        &self.state
    }

    pub fn committed(&self) -> ColorValue {
        self.state.committed()
    }

    pub fn preview(&self) -> ColorValue {
        self.state.preview()
    }

    pub fn is_popup_open(&self) -> bool {
        self.state.is_popup_open()
    }

    pub fn popup_rect(&self) -> Option<Rect> {
        let r = self.popup.popup_rect();
        (self.state.is_popup_open() && r.size.x > 0.0 && r.size.y > 0.0).then_some(r)
    }

    pub fn anchor_rect(&self) -> Option<Rect> {
        let r = self.popup.anchor_rect();
        (self.state.is_popup_open() && r.size.x > 0.0 && r.size.y > 0.0).then_some(r)
    }

    pub fn input(&self, cx: &mut Cx) -> crate::components::text_input::KitTextInputRef {
        self.view.kit_text_input(cx, ids!(control_row.input))
    }

    pub fn set_enabled(&mut self, cx: &mut Cx, enabled: bool) {
        self.enabled = enabled;
        self.runtime_enabled = enabled;
        if !enabled && self.state.is_popup_open() {
            self.close_popup_inner(cx, false, false);
        }
        self.sync_chrome(cx);
        self.redraw(cx);
    }

    pub fn set_color(&mut self, cx: &mut Cx, color: ColorValue) {
        self.active_drag = None;
        self.state.set_committed_silent(color);
        self.sync_input_from_state(cx);
        self.sync_chrome(cx);
        self.redraw(cx);
    }

    pub fn set_color_space(&mut self, cx: &mut Cx, space: ColorSpaceTag) {
        self.state.set_color_space(space);
        self.sync_chrome(cx);
        self.redraw(cx);
    }

    fn anchor_area(&self, cx: &mut Cx) -> Area {
        let a = self.view.widget(cx, ids!(control_row)).area();
        if a.is_empty() {
            self.view.area()
        } else {
            a
        }
    }

    pub fn open_popup(&mut self, cx: &mut Cx) {
        if !self.enabled || self.state.is_popup_open() {
            return;
        }
        let anchor_area = self.anchor_area(cx);
        let fallback_area = self.view.area();
        self.active_drag = None;
        self.hovered_btn = None;
        self.state.open_popup();
        self.popup.open(cx, anchor_area, fallback_area);
        self.view.redraw(cx);
    }

    pub fn close_popup(&mut self, cx: &mut Cx, restore_focus: bool) {
        self.close_popup_inner(cx, restore_focus, false);
    }

    fn close_popup_inner(&mut self, cx: &mut Cx, restore_focus: bool, swallow_until_up: bool) {
        if !self.state.is_popup_open() {
            return;
        }
        self.active_drag = None;
        self.hovered_btn = None;
        self.state.close_popup();
        self.popup.close(
            cx,
            self.draw_backdrop.area(),
            restore_focus,
            swallow_until_up,
        );
        self.view.redraw(cx);
    }

    pub fn cancel_preview(&mut self, cx: &mut Cx) {
        self.active_drag = None;
        let restored = self.state.cancel_preview();
        self.sync_input_from_state(cx);
        self.sync_chrome(cx);
        cx.widget_action(self.widget_uid(), KitColorPickerAction::Cancelled(restored));
        self.redraw(cx);
    }

    fn sync_input_from_state(&self, cx: &mut Cx) {
        let _ = self
            .view
            .kit_text_input(cx, ids!(control_row.input))
            .sync_external_text(cx, self.state.draft_text());
    }

    fn sync_chrome(&self, cx: &mut Cx) {
        let has_label = !self.label.is_empty();
        self.view
            .widget(cx, ids!(label_row))
            .set_visible(cx, has_label);
        if has_label {
            self.view
                .label(cx, ids!(label_row.title_lbl))
                .set_text(cx, &self.label);
            self.view
                .widget(cx, ids!(label_row.req_lbl))
                .set_visible(cx, self.required);
        }

        let inp = self.view.kit_text_input(cx, ids!(control_row.input));
        inp.set_enabled(cx, self.enabled);
        inp.set_invalid(cx, self.state.last_error().is_some());

        self.view
            .button(cx, ids!(control_row.open_btn))
            .set_enabled(cx, self.enabled);

        let p = self.state.preview();
        let c = self.state.committed();
        let status = if let Some(err) = self.state.last_error() {
            err.to_string()
        } else if !self.description.is_empty() {
            self.description.clone()
        } else {
            format!(
                "{} · Committed {} · Preview RGB({}, {}, {}) α={:.1}%",
                c.space.label(),
                c.format_auto_hex(),
                p.r,
                p.g,
                p.b,
                (p.alpha_permille as f64) / 10.0
            )
        };
        self.view.label(cx, ids!(caption_lbl)).set_text(cx, &status);
    }

    fn apply_pointer_drag(&mut self, cx: &mut Cx, kind: ActiveColorDrag, pt: Vec2d) {
        let next = match kind {
            ActiveColorDrag::SvSquare => {
                let s =
                    ((pt.x - self.sv_rect.pos.x) / self.sv_rect.size.x.max(1.0)).clamp(0.0, 1.0);
                let v = (1.0 - (pt.y - self.sv_rect.pos.y) / self.sv_rect.size.y.max(1.0))
                    .clamp(0.0, 1.0);
                self.state.update_preview_sv(s, v)
            }
            ActiveColorDrag::HueBar => {
                let t =
                    ((pt.x - self.hue_rect.pos.x) / self.hue_rect.size.x.max(1.0)).clamp(0.0, 1.0);
                self.state.update_preview_hue(t * 360.0)
            }
            ActiveColorDrag::AlphaBar => {
                let t = ((pt.x - self.alpha_rect.pos.x) / self.alpha_rect.size.x.max(1.0))
                    .clamp(0.0, 1.0);
                self.state
                    .update_preview_alpha_permille((t * 1000.0).round() as u16)
            }
        };
        self.sync_input_from_state(cx);
        self.sync_chrome(cx);
        cx.widget_action(
            self.widget_uid(),
            KitColorPickerAction::PreviewChanged(next),
        );
        self.redraw(cx);
    }

    pub fn submit_typed_draft(&mut self, cx: &mut Cx) {
        let txt = self.view.kit_text_input(cx, ids!(control_row.input)).text();
        self.state.set_draft_text(txt);
        match self.state.commit_draft_text() {
            Ok(valid) => {
                self.sync_input_from_state(cx);
                self.sync_chrome(cx);
                cx.widget_action(self.widget_uid(), KitColorPickerAction::Committed(valid));
                self.redraw(cx);
            }
            Err(err) => {
                self.sync_chrome(cx);
                cx.widget_action(self.widget_uid(), KitColorPickerAction::Rejected(err));
                self.redraw(cx);
            }
        }
    }
}

impl Widget for KitColorPicker {
    fn semantics(&self, _cx: &Cx, node: &mut a11y_tree::Node) {
        node.role = a11y_tree::Role::Group;
        let name = if !self.label.is_empty() {
            self.label.as_str()
        } else {
            "Color picker"
        };
        makepad_platform::a11y::set_string(&mut node.name, name);
        let val = self.state.committed().format_auto_hex();
        makepad_platform::a11y::set_string(&mut node.value, &val);
        node.states.insert(a11y_tree::States::HAS_POPUP);
        node.states.set(a11y_tree::States::DISABLED, !self.enabled);
        node.states
            .set(a11y_tree::States::EXPANDED, self.state.is_popup_open());
        node.states.set(
            a11y_tree::States::INVALID,
            self.state.last_error().is_some(),
        );
    }

    fn handle_event(&mut self, cx: &mut Cx, event: &Event, scope: &mut Scope) {
        let anchor_area = self.anchor_area(cx);
        let backdrop_area = self.draw_backdrop.area();
        match self.popup.poll_lifecycle(
            cx,
            event,
            self.state.is_popup_open(),
            self.visible(),
            anchor_area,
            backdrop_area,
        ) {
            PopupLifecycleOutcome::AnchorLost => {
                if self.active_drag.take().is_some() {
                    let _ = self.state.cancel_preview();
                    self.sync_input_from_state(cx);
                    self.sync_chrome(cx);
                }
                self.close_popup_inner(cx, false, false);
                return;
            }
            PopupLifecycleOutcome::SwallowingRelease | PopupLifecycleOutcome::PassOuterScroll => {
                return;
            }
            PopupLifecycleOutcome::Continue => {}
        }

        if !self.enabled {
            return;
        }

        if matches!(event, Event::WindowLostFocus(_) | Event::FingerCancel(_))
            && self.active_drag.take().is_some()
        {
            self.cancel_preview(cx);
            return;
        }

        let inp = self.view.kit_text_input(cx, ids!(control_row.input));
        let composing = inp.is_composing();

        if self.state.is_popup_open() {
            if let Event::Scroll(se) = event {
                if self.popup.popup_rect().contains(se.abs) {
                    se.handled_x.set(true);
                    se.handled_y.set(true);
                    return;
                }
            }

            if let Event::KeyDown(ke) = event {
                if !composing {
                    match ke.key_code {
                        KeyCode::Escape if !ke.is_repeat => {
                            let _ = KitHost::claim_dialog_escape(cx, self.popup.last_pass_id());
                            let _ = claim_escape(cx);
                            self.active_drag = None;
                            let restored = self.state.cancel_preview();
                            self.sync_input_from_state(cx);
                            self.sync_chrome(cx);
                            self.close_popup_inner(cx, true, false);
                            cx.widget_action(
                                self.widget_uid(),
                                KitColorPickerAction::Cancelled(restored),
                            );
                            return;
                        }
                        KeyCode::ArrowLeft | KeyCode::ArrowRight => {
                            let dir = if ke.key_code == KeyCode::ArrowLeft {
                                -1.0
                            } else {
                                1.0
                            };
                            if ke.modifiers.alt {
                                let cur_a = self.state.preview().alpha_permille as i32;
                                let next_a = (cur_a + (dir as i32) * 50).clamp(0, 1000) as u16;
                                let p = self.state.update_preview_alpha_permille(next_a);
                                self.sync_input_from_state(cx);
                                self.sync_chrome(cx);
                                cx.widget_action(
                                    self.widget_uid(),
                                    KitColorPickerAction::PreviewChanged(p),
                                );
                            } else {
                                let (h, _, _) = self.state.hsv();
                                let p = self
                                    .state
                                    .update_preview_hue((h + dir * 6.0).rem_euclid(360.0));
                                self.sync_input_from_state(cx);
                                self.sync_chrome(cx);
                                cx.widget_action(
                                    self.widget_uid(),
                                    KitColorPickerAction::PreviewChanged(p),
                                );
                            }
                            self.redraw(cx);
                            return;
                        }
                        KeyCode::ReturnKey | KeyCode::NumpadEnter if !ke.is_repeat => {
                            if let Some(committed) = self.state.commit_preview() {
                                self.sync_input_from_state(cx);
                                self.sync_chrome(cx);
                                cx.widget_action(
                                    self.widget_uid(),
                                    KitColorPickerAction::Committed(committed),
                                );
                            }
                            self.close_popup_inner(cx, true, false);
                            return;
                        }
                        _ => {}
                    }
                }
            }

            match self.popup.hits(cx, event, backdrop_area) {
                Hit::FingerHoverIn(fe) | Hit::FingerHoverOver(fe) => {
                    let next_btn = if self.zero_alpha_btn_rect.contains(fe.abs) {
                        Some(ColorFooterHover::ZeroAlpha)
                    } else if self.cancel_btn_rect.contains(fe.abs) {
                        Some(ColorFooterHover::Cancel)
                    } else if self.apply_btn_rect.contains(fe.abs) {
                        Some(ColorFooterHover::Apply)
                    } else {
                        None
                    };
                    if self.sv_rect.contains(fe.abs) {
                        cx.set_cursor(MouseCursor::Crosshair);
                    } else if self.hue_rect.contains(fe.abs)
                        || self.alpha_rect.contains(fe.abs)
                        || next_btn.is_some()
                    {
                        cx.set_cursor(MouseCursor::Hand);
                    } else {
                        cx.set_cursor(MouseCursor::Default);
                    }
                    if self.hovered_btn != next_btn {
                        self.hovered_btn = next_btn;
                        self.popup.redraw(cx);
                    }
                }
                Hit::FingerHoverOut(_) => {
                    if self.hovered_btn.take().is_some() {
                        self.popup.redraw(cx);
                    }
                }
                Hit::FingerDown(fe) if fe.is_primary_hit() => {
                    if !self.popup.popup_rect().contains(fe.abs) {
                        let restored = self.state.cancel_preview();
                        self.sync_input_from_state(cx);
                        self.sync_chrome(cx);
                        cx.widget_action(
                            self.widget_uid(),
                            KitColorPickerAction::Cancelled(restored),
                        );
                        self.close_popup_inner(cx, false, true);
                        return;
                    }
                    if self.sv_rect.contains(fe.abs) {
                        cx.claim_finger_drag(fe.digit_id);
                        self.state.begin_drag();
                        self.active_drag = Some(ActiveColorDrag::SvSquare);
                        self.apply_pointer_drag(cx, ActiveColorDrag::SvSquare, fe.abs);
                        return;
                    }
                    if self.hue_rect.contains(fe.abs) {
                        cx.claim_finger_drag(fe.digit_id);
                        self.state.begin_drag();
                        self.active_drag = Some(ActiveColorDrag::HueBar);
                        self.apply_pointer_drag(cx, ActiveColorDrag::HueBar, fe.abs);
                        return;
                    }
                    if self.alpha_rect.contains(fe.abs) {
                        cx.claim_finger_drag(fe.digit_id);
                        self.state.begin_drag();
                        self.active_drag = Some(ActiveColorDrag::AlphaBar);
                        self.apply_pointer_drag(cx, ActiveColorDrag::AlphaBar, fe.abs);
                        return;
                    }
                    if self.zero_alpha_btn_rect.contains(fe.abs) {
                        let next_a = if self.state.preview().alpha_permille == 0 {
                            1000
                        } else {
                            0
                        };
                        let p = self.state.update_preview_alpha_permille(next_a);
                        self.sync_input_from_state(cx);
                        self.sync_chrome(cx);
                        cx.widget_action(
                            self.widget_uid(),
                            KitColorPickerAction::PreviewChanged(p),
                        );
                        self.redraw(cx);
                        return;
                    }
                    if self.cancel_btn_rect.contains(fe.abs) {
                        let restored = self.state.cancel_preview();
                        self.sync_input_from_state(cx);
                        self.sync_chrome(cx);
                        cx.widget_action(
                            self.widget_uid(),
                            KitColorPickerAction::Cancelled(restored),
                        );
                        self.close_popup_inner(cx, false, true);
                        return;
                    }
                    if self.apply_btn_rect.contains(fe.abs) {
                        if let Some(committed) = self.state.commit_preview() {
                            self.sync_input_from_state(cx);
                            self.sync_chrome(cx);
                            cx.widget_action(
                                self.widget_uid(),
                                KitColorPickerAction::Committed(committed),
                            );
                        }
                        self.close_popup_inner(cx, false, true);
                        return;
                    }
                }
                Hit::FingerMove(fe) => {
                    if let Some(kind) = self.active_drag {
                        self.apply_pointer_drag(cx, kind, fe.abs);
                        return;
                    }
                }
                Hit::FingerUp(fe) => {
                    if self.active_drag.take().is_some() {
                        if fe.cancelled {
                            self.cancel_preview(cx);
                        } else if let Some(committed) = self.state.commit_preview() {
                            self.sync_input_from_state(cx);
                            self.sync_chrome(cx);
                            cx.widget_action(
                                self.widget_uid(),
                                KitColorPickerAction::Committed(committed),
                            );
                            self.redraw(cx);
                        }
                        return;
                    }
                }
                _ => {}
            }

            if matches!(
                event,
                Event::MouseDown(_)
                    | Event::MouseMove(_)
                    | Event::MouseUp(_)
                    | Event::Scroll(_)
                    | Event::TouchUpdate(_)
            ) {
                return;
            }
        } else {
            if cx.sweep_lock_area().is_none() {
                if let Hit::FingerUp(fe) = event.hits(cx, self.draw_swatch.area()) {
                    if fe.is_primary_hit() && !fe.cancelled && fe.is_over {
                        self.open_popup(cx);
                        return;
                    }
                }
            }
            if let Event::KeyDown(ke) = event {
                if ke.key_code == KeyCode::Escape
                    && !ke.is_repeat
                    && !composing
                    && inp.focused(cx)
                    && (self.state.last_error().is_some()
                        || inp.text() != self.state.committed().format_auto_hex())
                {
                    let _ = claim_escape(cx);
                    self.cancel_preview(cx);
                    return;
                }
            }
        }

        let inner_actions = cx.capture_actions(|cx| {
            self.view.handle_event(cx, event, scope);
        });

        let open_clicked = self
            .view
            .button(cx, ids!(control_row.open_btn))
            .clicked(&inner_actions);
        let draft_changed = self
            .view
            .kit_text_input(cx, ids!(control_row.input))
            .changed(&inner_actions);
        let returned = self
            .view
            .kit_text_input(cx, ids!(control_row.input))
            .returned(&inner_actions)
            .is_some();

        cx.extend_actions(inner_actions);

        if let Some(txt) = draft_changed {
            self.state.set_draft_text(txt);
        }
        if open_clicked {
            if self.state.is_popup_open() {
                self.close_popup_inner(cx, true, false);
            } else {
                self.open_popup(cx);
            }
            return;
        }
        if returned && !composing {
            self.submit_typed_draft(cx);
        }
    }

    fn draw_walk(&mut self, cx: &mut Cx2d, scope: &mut Scope, walk: Walk) -> DrawStep {
        self.popup.update_pass_id(cx, self.view.area());
        let _ = self.view.draw_walk(cx, scope, walk);

        // Draw live inline 32×32 checkerboard + alpha color swatch inside `swatch_slot`:
        let slot_area = self
            .view
            .widget(cx.cx, ids!(control_row.swatch_slot))
            .area();
        let slot_rect = slot_area.rect(cx.cx);
        if slot_rect.size.x > 0.0 && slot_rect.size.y > 0.0 {
            let p = self.state.preview();
            self.draw_swatch.rgb_color = vec4(
                (p.r as f32) / 255.0,
                (p.g as f32) / 255.0,
                (p.b as f32) / 255.0,
                1.0,
            );
            self.draw_swatch.alpha_val = p.alpha_f32();
            self.draw_swatch.draw_abs(cx, slot_rect);
        }

        let popup_w = PK.color_popup_width_px;
        let popup_h = 236.0;
        let anchor_area = self.anchor_area(cx.cx);
        let Some((draw_list, visual_rect, open_t)) = self.popup.begin_draw_popup(
            cx,
            self.state.is_popup_open(),
            PopupDrawSpec {
                anchor_area,
                popup_size: dvec2(popup_w, popup_h),
                placement: Placement::new(Side::Bottom, PlaceAlign::Start),
            },
            &mut self.draw_backdrop,
            &mut self.draw_popup,
        ) else {
            return DrawStep::done();
        };

        let p0 = visual_rect.pos;
        let pad = 12.0;
        let inner_w = popup_w - pad * 2.0;

        let (hue_deg, sat, val) = self.state.hsv();
        let pure = ColorValue::from_hsv_alpha(ColorSpaceTag::Srgb, hue_deg, 1.0, 1.0, 1000);
        let prev = self.state.preview();

        self.sv_rect = Rect {
            pos: dvec2(p0.x + pad, p0.y + pad),
            size: dvec2(inner_w, 118.0),
        };
        self.draw_sv.open_t = open_t;
        self.draw_sv.pure_hue = vec4(
            (pure.r as f32) / 255.0,
            (pure.g as f32) / 255.0,
            (pure.b as f32) / 255.0,
            1.0,
        );
        self.draw_sv.sat_val = sat as f32;
        self.draw_sv.val_val = val as f32;
        self.draw_sv.draw_abs(cx, self.sv_rect);

        self.hue_rect = Rect {
            pos: dvec2(p0.x + pad, p0.y + pad + 128.0),
            size: dvec2(inner_w, 14.0),
        };
        self.draw_hue.open_t = open_t;
        self.draw_hue.hue_norm = (hue_deg / 360.0).clamp(0.0, 1.0) as f32;
        self.draw_hue.draw_abs(cx, self.hue_rect);

        self.alpha_rect = Rect {
            pos: dvec2(p0.x + pad, p0.y + pad + 150.0),
            size: dvec2(inner_w, 14.0),
        };
        self.draw_alpha.open_t = open_t;
        self.draw_alpha.rgb_color = vec4(
            (prev.r as f32) / 255.0,
            (prev.g as f32) / 255.0,
            (prev.b as f32) / 255.0,
            1.0,
        );
        self.draw_alpha.alpha_val = prev.alpha_f32();
        self.draw_alpha.draw_abs(cx, self.alpha_rect);

        // Footer buttons inside popup (`α -> 0%/100%`, `Cancel`, `Apply`):
        let btn_y = p0.y + pad + 178.0;
        self.zero_alpha_btn_rect = Rect {
            pos: dvec2(p0.x + pad, btn_y),
            size: dvec2(78.0, 28.0),
        };
        self.cancel_btn_rect = Rect {
            pos: dvec2(p0.x + popup_w - pad - 134.0, btn_y),
            size: dvec2(64.0, 28.0),
        };
        self.apply_btn_rect = Rect {
            pos: dvec2(p0.x + popup_w - pad - 64.0, btn_y),
            size: dvec2(64.0, 28.0),
        };

        self.draw_pill_btn.open_t = open_t;
        self.draw_pill_btn.is_primary = 0.0;
        self.draw_pill_btn.hovered = if self.hovered_btn == Some(ColorFooterHover::ZeroAlpha) {
            1.0
        } else {
            0.0
        };
        self.draw_pill_btn.draw_abs(cx, self.zero_alpha_btn_rect);

        self.draw_pill_btn.hovered = if self.hovered_btn == Some(ColorFooterHover::Cancel) {
            1.0
        } else {
            0.0
        };
        self.draw_pill_btn.draw_abs(cx, self.cancel_btn_rect);

        self.draw_pill_btn.is_primary = 1.0;
        self.draw_pill_btn.hovered = if self.hovered_btn == Some(ColorFooterHover::Apply) {
            1.0
        } else {
            0.0
        };
        self.draw_pill_btn.draw_abs(cx, self.apply_btn_rect);

        let a_toggle_lbl = if prev.alpha_permille == 0 {
            "α -> 100%"
        } else {
            "α -> 0%"
        };
        let base_pop_col = self.draw_popup_text.color;
        let base_pri_col = self.draw_primary_btn_text.color;
        self.draw_popup_text.color = Vec4f {
            w: base_pop_col.w * open_t,
            ..base_pop_col
        };
        self.draw_primary_btn_text.color = Vec4f {
            w: base_pri_col.w * open_t,
            ..base_pri_col
        };
        draw_centered_single_line(
            cx,
            &mut self.draw_popup_text,
            self.zero_alpha_btn_rect,
            a_toggle_lbl,
            0.5,
            4.0,
        );
        draw_centered_single_line(
            cx,
            &mut self.draw_popup_text,
            self.cancel_btn_rect,
            "Cancel",
            0.5,
            4.0,
        );
        draw_centered_single_line(
            cx,
            &mut self.draw_primary_btn_text,
            self.apply_btn_rect,
            "Apply",
            0.5,
            4.0,
        );
        self.draw_popup_text.color = base_pop_col;
        self.draw_primary_btn_text.color = base_pri_col;

        let backdrop_area = self.draw_backdrop.area();
        self.popup.end_draw_popup(cx, draw_list, backdrop_area);
        DrawStep::done()
    }
}

impl KitColorPickerRef {
    pub fn committed(&self) -> ColorValue {
        self.borrow().map_or_default(|w| w.committed())
    }

    pub fn preview(&self) -> ColorValue {
        self.borrow().map_or_default(|w| w.preview())
    }

    pub fn is_popup_open(&self) -> bool {
        self.borrow().is_some_and(|w| w.is_popup_open())
    }

    pub fn popup_rect(&self) -> Option<Rect> {
        self.borrow().and_then(|w| w.popup_rect())
    }

    pub fn anchor_rect(&self) -> Option<Rect> {
        self.borrow().and_then(|w| w.anchor_rect())
    }

    pub fn set_enabled(&self, cx: &mut Cx, enabled: bool) {
        if let Some(mut w) = self.borrow_mut() {
            w.set_enabled(cx, enabled);
        }
    }

    pub fn set_color(&self, cx: &mut Cx, color: ColorValue) {
        if let Some(mut w) = self.borrow_mut() {
            w.set_color(cx, color);
        }
    }

    pub fn set_color_space(&self, cx: &mut Cx, space: ColorSpaceTag) {
        if let Some(mut w) = self.borrow_mut() {
            w.set_color_space(cx, space);
        }
    }

    pub fn set_preview_alpha_permille(
        &self,
        cx: &mut Cx,
        alpha_permille: u16,
    ) -> Option<ColorValue> {
        self.borrow_mut().map(|mut w| {
            let p = w.state.update_preview_alpha_permille(alpha_permille);
            w.sync_input_from_state(cx);
            w.sync_chrome(cx);
            cx.widget_action(w.widget_uid(), KitColorPickerAction::PreviewChanged(p));
            w.redraw(cx);
            p
        })
    }

    pub fn open_popup(&self, cx: &mut Cx) {
        if let Some(mut w) = self.borrow_mut() {
            w.open_popup(cx);
        }
    }

    pub fn close_popup(&self, cx: &mut Cx) {
        if let Some(mut w) = self.borrow_mut() {
            w.close_popup(cx, true);
        }
    }

    pub fn cancel_preview(&self, cx: &mut Cx) {
        if let Some(mut w) = self.borrow_mut() {
            w.cancel_preview(cx);
        }
    }

    pub fn submit_typed_draft(&self, cx: &mut Cx) {
        if let Some(mut w) = self.borrow_mut() {
            w.submit_typed_draft(cx);
        }
    }

    pub fn preview_changed(&self, actions: &Actions) -> Option<ColorValue> {
        for act in actions.filter_widget_actions(self.widget_uid()) {
            if let KitColorPickerAction::PreviewChanged(c) = act.cast() {
                return Some(c);
            }
        }
        None
    }

    pub fn color_committed(&self, actions: &Actions) -> Option<ColorValue> {
        for act in actions.filter_widget_actions(self.widget_uid()) {
            if let KitColorPickerAction::Committed(c) = act.cast() {
                return Some(c);
            }
        }
        None
    }

    pub fn rejected(&self, actions: &Actions) -> Option<ColorValidationError> {
        for act in actions.filter_widget_actions(self.widget_uid()) {
            if let KitColorPickerAction::Rejected(e) = act.cast() {
                return Some(e);
            }
        }
        None
    }

    pub fn cancelled(&self, actions: &Actions) -> Option<ColorValue> {
        for act in actions.filter_widget_actions(self.widget_uid()) {
            if let KitColorPickerAction::Cancelled(c) = act.cast() {
                return Some(c);
            }
        }
        None
    }
}
