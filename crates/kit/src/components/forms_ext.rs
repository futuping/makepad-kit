//! Extended `shadcn/ui Base` disclosure, toggle, group, OTP, native-select, and questionnaire
//! controls (`features = ["forms"]`):
//! - `KitCollapsible` (`KitCollapsible`, `KitCollapsibleAction`)
//! - `KitAccordion` (`KitAccordion`, `KitAccordionAction`)
//! - `KitToggle` (`KitToggle`, `KitToggleOutline`, `KitToggleSm`, `KitToggleLg`, `KitToggleAction`)
//! - `KitToggleGroup` (`KitToggleGroup`, `KitToggleGroupOutline`, `KitToggleGroupAction`)
//! - `KitInputGroup` (`KitInputGroup`, `KitInputGroupAction`)
//! - `KitInputOtp` (`KitInputOtp`, `KitInputOtpAction`)
//! - `KitNativeSelect` (`KitNativeSelect`, `KitNativeSelectAction`)
//! - `KitQuestionnaire` (`KitQuestionnaire`, `KitQuestionnaireAction`)

use crate::{
    components::{
        code_block::DrawKitEuclideanBox,
        host::{place_anchored_overlay, resolved_area_rect},
        text_input::{DrawKitInputChrome, KitTextInputWidgetExt},
    },
    makepad_widgets::{
        makepad_draw::{DrawQuad, DrawSvg},
        makepad_platform::a11y as platform_a11y,
        overlay_place::{PlaceAlign, Placement, Side},
        *,
    },
    navigation,
};
pub use makepad_kit_model::{
    AccordionItemSpec, AccordionMode, AccordionState, OtpPattern, OtpState, QuestionnaireAnswer,
    QuestionnaireKind, QuestionnaireState, QuestionnaireStepSpec, ToggleGroupItemSpec,
    ToggleGroupMode, ToggleGroupState,
};

#[derive(Script, ScriptHook, Debug)]
#[repr(C)]
pub struct DrawKitOtpSlot {
    #[deref]
    pub draw_super: DrawQuad,
    #[live]
    pub fill_color: Vec4,
    #[live]
    pub stroke_color: Vec4,
    #[live]
    pub active_stroke: Vec4,
    #[live]
    pub halo_color: Vec4,
    #[live(8.0)]
    pub radius_left: f32,
    #[live(8.0)]
    pub radius_right: f32,
    #[live(0.0)]
    pub active: f32,
}

#[derive(Script, ScriptHook, Debug)]
#[repr(C)]
pub struct DrawKitNativeSelectPopup {
    #[deref]
    pub draw_super: DrawQuad,
    #[live]
    pub bg_color: Vec4,
    #[live]
    pub border_color: Vec4,
    #[live]
    pub shadow_color: Vec4,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum KitCollapsibleAction {
    #[default]
    None,
    Toggled(bool),
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum KitAccordionAction {
    #[default]
    None,
    Changed(Vec<String>),
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum KitToggleAction {
    #[default]
    None,
    Toggled(bool),
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum KitToggleGroupAction {
    #[default]
    None,
    Changed(Vec<String>),
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum KitInputGroupAction {
    #[default]
    None,
    Changed(String),
    Submitted(String),
    AddonClicked(String),
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum KitInputOtpAction {
    #[default]
    None,
    Changed(String),
    Completed(String),
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum KitNativeSelectAction {
    #[default]
    None,
    Changed(String),
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum KitQuestionnaireAction {
    #[default]
    None,
    StepChanged(usize),
    Completed(String),
    Reset,
}

script_mod! {
    use mod.prelude.widgets_internal.*
    use mod.widgets.*
    let p = mod.kit.palette

    // ========================================================================
    // 1. Collapsible (`KitCollapsible`)
    // ========================================================================
    mod.kit.KitCollapsibleBase = #(KitCollapsible::register_widget(vm))
    mod.kit.KitCollapsible = set_type_default() do mod.kit.KitCollapsibleBase{
        width: Fill
        height: Fit
        clip_x: false
        clip_y: false
        flow: Down
        spacing: 8.0
        open: false
        enabled: true
        controlled: false
        title: "Collapsible Section"
        summary: ""
        draw_bg +: {
            color: p.card
            border_color: p.border
            border_size: 1.0
            border_radius: 12.0
            top_stage_mode: 0.0
        }
        col_header := View{
            width: Fill
            height: 40.0
            clip_x: false
            clip_y: false
            flow: Right
            align: Align{ y: 0.5 }
            padding: Inset{ left: 14.0, right: 10.0, top: 0.0, bottom: 0.0 }
            spacing: 8.0
            col_title := Label{
                width: Fill
                padding: 0
                draw_selection +: { color: p.selection }
                draw_text +: {
                    color: p.foreground
                    text_style: mod.kit.medium{ font_size: 10.5 }
                }
            }
            col_toggle_btn := mod.kit.KitIconButtonGhost{
                width: 28.0
                height: 28.0
                a11y_name: "Toggle section"
                icon_walk: Walk{ width: 15.0, height: 15.0 }
                draw_icon.svg: mod.kit.icons.chevron_down
            }
        }
        col_body := View{
            visible: false
            width: Fill
            height: Fit
            clip_x: false
            clip_y: false
            flow: Down
            padding: Inset{ top: 0.0, bottom: 14.0, left: 14.0, right: 14.0 }
            spacing: 8.0
            col_summary := Label{
                width: Fill
                padding: 0
                draw_selection +: { color: p.selection }
                draw_text +: {
                    color: p.muted
                    text_style: mod.kit.regular{ font_size: 10.0, line_spacing: 1.4 }
                }
            }
        }
    }

    // ========================================================================
    // 2. Accordion (`KitAccordion`)
    // ========================================================================
    mod.kit.KitAccordionBase = #(KitAccordion::register_widget(vm))
    mod.kit.KitAccordion = set_type_default() do mod.kit.KitAccordionBase{
        width: Fill
        height: Fit
        clip_x: false
        clip_y: false
        multiple: false
        collapsible: true
        hover_bg: p.ghost_hover
        border_color: p.border
        ring_color: p.halo
        draw_row +: {
            color: #0000
            border_color: #0000
            border_size: 0.0
            border_radius: 8.0
            top_stage_mode: 0.0
        }
        draw_sep +: {
            color: p.border
        }
        draw_chevron_down +: {
            svg: mod.kit.icons.chevron_down
            color: p.muted
        }
        draw_chevron_right +: {
            svg: mod.kit.icons.chevron_right
            color: p.muted
        }
        draw_selection +: {
            draw_call_group: @selection
            color: p.selection
        }
        draw_title +: {
            color: p.foreground
            text_style: mod.kit.medium{ font_size: 10.5, line_spacing: 1.25 }
        }
        draw_body +: {
            color: p.muted
            text_style: mod.kit.regular{ font_size: 10.0, line_spacing: 1.45 }
        }
    }

    // ========================================================================
    // 3. Toggle (`KitToggle`, `KitToggleOutline`, `KitToggleSm`, `KitToggleLg`)
    // ========================================================================
    mod.kit.KitToggleBase = #(KitToggle::register_widget(vm))
    mod.kit.KitToggle = set_type_default() do mod.kit.KitToggleBase{
        width: Fit
        height: 36.0
        clip_x: false
        clip_y: false
        align: Center
        padding: Inset{ left: 12.0, right: 12.0, top: 0.0, bottom: 0.0 }
        pressed: false
        enabled: true
        controlled: false
        outline_variant: false
        text: "Bold"
        bg_off: #0000
        bg_hover: p.ghost_hover
        bg_on: p.secondary
        stroke_outline: p.outline_stroke
        fg_off: p.foreground
        fg_on: p.foreground
        fg_disabled: p.muted
        ring_color: p.halo
        draw_bg +: {
            color: #0000
            border_color: #0000
            border_size: 1.0
            border_radius: 8.0
            top_stage_mode: 0.0
        }
        draw_halo +: {
            color: #0000
            border_color: p.halo
            border_size: 3.0
            border_radius: 11.0
            top_stage_mode: 0.0
        }
        draw_text +: {
            color: p.foreground
            text_style: mod.kit.medium{ font_size: 10.25, line_spacing: 1.0 }
        }
    }

    mod.kit.KitToggleOutline = mod.kit.KitToggle{
        outline_variant: true
    }

    mod.kit.KitToggleSm = mod.kit.KitToggle{
        height: 32.0
        padding: Inset{ left: 10.0, right: 10.0, top: 0.0, bottom: 0.0 }
        draw_text +: { text_style: mod.kit.medium{ font_size: 9.5, line_spacing: 1.0 } }
    }

    mod.kit.KitToggleLg = mod.kit.KitToggle{
        height: 40.0
        padding: Inset{ left: 14.0, right: 14.0, top: 0.0, bottom: 0.0 }
    }

    // ========================================================================
    // 4. ToggleGroup (`KitToggleGroup`, `KitToggleGroupOutline`)
    // ========================================================================
    mod.kit.KitToggleGroupBase = #(KitToggleGroup::register_widget(vm))
    mod.kit.KitToggleGroup = set_type_default() do mod.kit.KitToggleGroupBase{
        width: Fit
        height: 36.0
        clip_x: false
        clip_y: false
        multiple: false
        allow_empty_single: false
        outline_variant: false
        item_height: 34.0
        item_pad_x: 12.0
        bg_group: #0000
        bg_hover: p.ghost_hover
        bg_on: p.secondary
        stroke_color: p.outline_stroke
        fg_color: p.foreground
        fg_muted: p.muted
        ring_color: p.halo
        draw_frame +: {
            color: #0000
            border_color: #0000
            border_size: 1.0
            border_radius: 9.0
            top_stage_mode: 0.0
        }
        draw_seg +: {
            color: #0000
            border_color: #0000
            border_size: 0.0
            border_radius: 7.0
            top_stage_mode: 0.0
        }
        draw_text +: {
            color: p.foreground
            text_style: mod.kit.medium{ font_size: 10.0, line_spacing: 1.0 }
        }
    }

    mod.kit.KitToggleGroupOutline = mod.kit.KitToggleGroup{
        outline_variant: true
    }

    // ========================================================================
    // 5. InputGroup (`KitInputGroup`)
    // ========================================================================
    mod.kit.KitInputGroupBase = #(KitInputGroup::register_widget(vm))
    mod.kit.KitInputGroup = set_type_default() do mod.kit.KitInputGroupBase{
        width: Fill
        height: 36.0
        clip_x: false
        clip_y: false
        flow: Right
        align: Align{ y: 0.5 }
        padding: Inset{ left: 10.0, right: 4.0, top: 0.0, bottom: 0.0 }
        spacing: 6.0
        prefix: ""
        suffix: ""
        button_text: ""
        placeholder: ""
        value: ""
        enabled: true
        invalid: false
        draw_chrome +: {
            border_radius: 8.0
            fill_color: uniform(p.input_bg)
            fill_disabled: uniform(p.input_disabled_bg)
            stroke_color: uniform(p.input_stroke)
            stroke_focus: uniform(p.ring)
            halo_color: uniform(p.halo)
            invalid_stroke: uniform(p.invalid_stroke)
            invalid_focus: uniform(p.destructive_ink)
            invalid_halo: uniform(p.destructive_ring)
        }
        ig_prefix := Label{
            visible: false
            width: Fit
            padding: 0
            draw_selection +: { color: p.selection }
            draw_text +: {
                color: p.muted
                text_style: mod.kit.regular{ font_size: 10.25 }
            }
        }
        ig_input := mod.kit.KitTextInput{
            width: Fill
            height: 34.0
            inner +: {
                padding: Inset{ left: 4.0, right: 4.0, top: 0.0, bottom: 0.0 }
            }
            draw_chrome +: {
                fill_color: uniform(#0000)
                fill_disabled: uniform(#0000)
                stroke_color: uniform(#0000)
                stroke_focus: uniform(#0000)
                halo_color: uniform(#0000)
                invalid_stroke: uniform(#0000)
                invalid_focus: uniform(#0000)
                invalid_halo: uniform(#0000)
            }
        }
        ig_suffix := Label{
            visible: false
            width: Fit
            padding: Inset{ left: 2.0, right: 6.0, top: 0.0, bottom: 0.0 }
            draw_selection +: { color: p.selection }
            draw_text +: {
                color: p.muted
                text_style: mod.kit.medium{ font_size: 9.75 }
            }
        }
        ig_btn := mod.kit.KitButtonSecondary{
            visible: false
            height: 28.0
            padding: Inset{ left: 10.0, right: 10.0, top: 0.0, bottom: 0.0 }
            draw_bg.border_radius: 6.0
            text: "Send"
        }
    }

    // ========================================================================
    // 6. InputOTP (`KitInputOtp`)
    // ========================================================================
    mod.kit.DrawKitOtpSlotBase = #(DrawKitOtpSlot::script_component(vm))
    set_type_default() do #(DrawKitOtpSlot::script_shader(vm)){
        ..mod.draw.DrawQuad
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
            let half = max((hi - lo) * 0.5, vec2(1.0, 1.0))
            let center = (lo + hi) * 0.5
            let rel = q - center
            let max_r = min(half.x, half.y)
            let r = clamp(
                if rel.x < 0.0 { self.radius_left } else { self.radius_right },
                0.0,
                max_r
            )
            let d = abs(rel) - half + vec2(r, r)
            let dist = length(max(d, vec2(0.0))) + min(max(d.x, d.y), 0.0) - r

            let outside = clamp(0.5 - dist * dpi, 0.0, 1.0)
            let inside = clamp(0.5 - (dist + 1.0) * dpi, 0.0, 1.0)
            let halo = (clamp(0.5 - (dist - 3.0) * dpi, 0.0, 1.0) - outside) * self.active
            let border_c = mix(self.stroke_color, self.active_stroke, self.active)

            return Pal.premul(self.fill_color) * inside
                + Pal.premul(border_c) * max(0.0, outside - inside)
                + Pal.premul(self.halo_color) * max(0.0, halo)
        }
    }

    mod.kit.KitInputOtpBase = #(KitInputOtp::register_widget(vm))
    mod.kit.KitInputOtp = set_type_default() do mod.kit.KitInputOtpBase{
        width: Fit
        height: 36.0
        clip_x: false
        clip_y: false
        slot_count: 6
        alphanumeric: false
        enabled: true
        value: ""
        slot_bg: p.input_bg
        slot_disabled_bg: p.input_disabled_bg
        slot_border: p.input_stroke
        slot_active_border: p.ring
        slot_halo: p.halo
        fg_color: p.foreground
        muted_color: p.muted
        draw_slot +: {
            fill_color: p.input_bg
            stroke_color: p.input_stroke
            active_stroke: p.ring
            halo_color: p.halo
            radius_left: 8.0
            radius_right: 8.0
            active: 0.0
        }
        draw_sep +: {
            color: p.foreground
        }
        draw_caret +: {
            color: p.foreground
        }
        draw_text +: {
            color: p.foreground
            text_style: mod.kit.medium{ font_size: 10.5, line_spacing: 1.0 }
        }
    }

    // ========================================================================
    // 7. NativeSelect (`KitNativeSelect`, `KitNativeSelectSm`)
    // ========================================================================
    mod.kit.DrawKitNativeSelectPopupBase = #(DrawKitNativeSelectPopup::script_component(vm))
    set_type_default() do #(DrawKitNativeSelectPopup::script_shader(vm)){
        ..mod.draw.DrawQuad
        vertex: fn() {
            self.vertex_pos = self.clip_and_transform_vertex(
                self.rect_pos - vec2(12.0, 10.0),
                self.rect_size + vec2(24.0, 24.0)
            )
        }
        pixel: fn() {
            let q = self.pos * (self.rect_size + vec2(24.0, 24.0)) - vec2(12.0, 10.0)
            let dpi = max(self.draw_pass.dpi_factor, 1.0)
            let origin = self.rect_pos + self.draw_list.view_shift
            let lo = floor(origin * dpi + vec2(0.5)) / dpi - origin
            let hi = floor((origin + self.rect_size) * dpi + vec2(0.5)) / dpi - origin
            let half = max((hi - lo) * 0.5, vec2(1.0, 1.0))
            let center = (lo + hi) * 0.5
            let r = min(10.0, min(half.x, half.y))

            let sh_d = abs(q - (center + vec2(0.0, 3.0))) - half + vec2(r, r)
            let sh_dist = length(max(sh_d, vec2(0.0))) + min(max(sh_d.x, sh_d.y), 0.0) - r
            let sh_alpha = (1.0 - smoothstep(-1.0, 10.0, sh_dist)) * self.shadow_color.a

            let d = abs(q - center) - half + vec2(r, r)
            let dist = length(max(d, vec2(0.0))) + min(max(d.x, d.y), 0.0) - r
            let outside = clamp(0.5 - dist * dpi, 0.0, 1.0)
            let inside = clamp(0.5 - (dist + 1.0) * dpi, 0.0, 1.0)

            let shadow = vec4(self.shadow_color.rgb * sh_alpha, sh_alpha) * (1.0 - outside)
            let card = Pal.premul(self.bg_color) * inside
                + Pal.premul(self.border_color) * max(0.0, outside - inside)
            return shadow + card
        }
    }

    mod.kit.KitNativeSelectBase = #(KitNativeSelect::register_widget(vm))
    mod.kit.KitNativeSelect = set_type_default() do mod.kit.KitNativeSelectBase{
        width: 240.0
        height: 36.0
        clip_x: false
        clip_y: false
        enabled: true
        invalid: false
        fg_color: p.foreground
        muted_color: p.muted
        row_hover_bg: p.ghost_hover
        draw_chrome +: {
            border_radius: 8.0
            fill_color: uniform(p.input_bg)
            fill_disabled: uniform(p.input_disabled_bg)
            stroke_color: uniform(p.input_stroke)
            stroke_focus: uniform(p.ring)
            halo_color: uniform(p.halo)
            invalid_stroke: uniform(p.invalid_stroke)
            invalid_focus: uniform(p.destructive_ink)
            invalid_halo: uniform(p.destructive_ring)
        }
        draw_backdrop +: {
            pixel: fn() { return vec4(0.0, 0.0, 0.0, 0.0) }
        }
        draw_popup +: {
            bg_color: p.card
            border_color: p.border
            shadow_color: vec4(0.0, 0.0, 0.0, 0.11)
        }
        draw_row +: {
            color: #0000
            border_color: #0000
            border_size: 0.0
            border_radius: 6.0
            top_stage_mode: 0.0
        }
        draw_chevron +: {
            svg: mod.kit.icons.chevron_down
            color: p.muted
        }
        draw_check +: {
            svg: mod.kit.icons.check
            color: p.foreground
        }
        draw_text +: {
            color: p.foreground
            text_style: mod.kit.regular{ font_size: 10.5, line_spacing: 1.0 }
        }
        draw_group_text +: {
            color: p.muted
            text_style: mod.kit.medium{ font_size: 9.0, line_spacing: 1.0 }
        }
    }

    mod.kit.KitNativeSelectSm = mod.kit.KitNativeSelect{
        height: 32.0
        draw_chrome +: {
            border_radius: 7.0
        }
        draw_text +: {
            text_style: mod.kit.regular{ font_size: 9.75, line_spacing: 1.0 }
        }
    }

    // ========================================================================
    // 8. Questionnaire (`KitQuestionnaire`)
    // ========================================================================
    mod.kit.KitQuestionnaireBase = #(KitQuestionnaire::register_widget(vm))
    mod.kit.KitQuestionnaire = set_type_default() do mod.kit.KitQuestionnaireBase{
        width: Fill
        height: Fit
        clip_x: false
        clip_y: false
        flow: Down
        padding: 20.0
        spacing: 14.0
        draw_bg +: {
            color: p.card
            border_color: p.card_stroke
            border_size: 1.0
            border_radius: 14.0
            top_stage_mode: 0.0
        }

        q_top := View{
            width: Fill
            height: Fit
            clip_x: false
            clip_y: false
            flow: Right
            align: Align{ y: 0.5 }
            q_step_badge := Label{
                width: Fit
                padding: 0
                text: "Step 1 of 3"
                draw_selection +: { color: p.selection }
                draw_text +: {
                    color: p.muted
                    text_style: mod.kit.medium{ font_size: 9.5 }
                }
            }
            View{ width: Fill, height: 1.0 }
            q_kind_badge := Label{
                width: Fit
                padding: 0
                text: "Single choice"
                draw_selection +: { color: p.selection }
                draw_text +: {
                    color: p.muted
                    text_style: mod.kit.regular{ font_size: 9.25 }
                }
            }
        }

        q_prompt := Label{
            width: Fill
            padding: 0
            text: ""
            draw_selection +: { color: p.selection }
            draw_text +: {
                color: p.foreground
                text_style: mod.kit.semibold{ font_size: 12.5, line_spacing: 1.3 }
            }
        }

        q_desc := Label{
            width: Fill
            padding: 0
            text: ""
            draw_selection +: { color: p.selection }
            draw_text +: {
                color: p.muted
                text_style: mod.kit.regular{ font_size: 10.0, line_spacing: 1.35 }
            }
        }

        q_options := View{
            width: Fill
            height: Fit
            clip_x: false
            clip_y: false
            flow: Down
            spacing: 8.0
            q_opt_0 := mod.kit.KitButtonOutline{ width: Fill, align: Align{ x: 0.0, y: 0.5 }, text: "" }
            q_opt_1 := mod.kit.KitButtonOutline{ width: Fill, align: Align{ x: 0.0, y: 0.5 }, text: "" }
            q_opt_2 := mod.kit.KitButtonOutline{ width: Fill, align: Align{ x: 0.0, y: 0.5 }, text: "" }
            q_opt_3 := mod.kit.KitButtonOutline{ width: Fill, align: Align{ x: 0.0, y: 0.5 }, text: "" }
        }

        q_freeform_wrap := View{
            visible: false
            width: Fill
            height: Fit
            clip_x: false
            clip_y: false
            q_freeform := mod.kit.KitTextInput{
                width: Fill
                empty_text: "Type your answer..."
            }
        }

        q_error := Label{
            visible: false
            width: Fill
            padding: 0
            text: ""
            draw_selection +: { color: p.selection }
            draw_text +: {
                color: p.destructive_ink
                text_style: mod.kit.medium{ font_size: 9.5 }
            }
        }

        q_footer := View{
            width: Fill
            height: Fit
            clip_x: false
            clip_y: false
            flow: Right
            align: Align{ y: 0.5 }
            spacing: 8.0
            q_back_btn := mod.kit.KitButtonOutline{ height: 32.0, text: "Back" }
            View{ width: Fill, height: 1.0 }
            q_skip_btn := mod.kit.KitButtonGhost{ height: 32.0, text: "Skip" }
            q_next_btn := mod.kit.KitButton{ height: 32.0, text: "Continue" }
        }
    }
}

// ----------------------------------------------------------------------------
// 1. KitCollapsible
// ----------------------------------------------------------------------------

#[derive(Script, Widget)]
pub struct KitCollapsible {
    #[source]
    source: ScriptObjectRef,
    #[deref]
    view: View,
    #[live(false)]
    open: bool,
    #[live(true)]
    enabled: bool,
    #[live(false)]
    controlled: bool,
    #[live]
    title: String,
    #[live]
    summary: String,
    #[live]
    draw_bg: DrawKitEuclideanBox,

    #[rust]
    seeded: bool,
    #[rust]
    runtime_visible: bool,
    #[rust]
    runtime_open: bool,
    #[rust]
    runtime_enabled: bool,
    #[rust]
    runtime_controlled: bool,
    #[rust]
    runtime_title: String,
    #[rust]
    runtime_summary: String,
}

impl ScriptHook for KitCollapsible {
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
            self.runtime_visible = self.view.visible;
            self.runtime_open = self.open;
            self.runtime_enabled = self.enabled;
            self.runtime_controlled = self.controlled;
            self.runtime_title = self.title.clone();
            self.runtime_summary = self.summary.clone();
        } else if is_reload {
            self.view.visible = self.runtime_visible;
            self.open = self.runtime_open;
            self.enabled = self.runtime_enabled;
            self.controlled = self.runtime_controlled;
            self.title = self.runtime_title.clone();
            self.summary = self.runtime_summary.clone();
        } else {
            self.runtime_visible = self.view.visible;
            self.runtime_open = self.open;
            self.runtime_enabled = self.enabled;
            self.runtime_controlled = self.controlled;
            self.runtime_title = self.title.clone();
            self.runtime_summary = self.summary.clone();
        }
        self.sync_slots(vm.cx_mut());
    }
}

impl KitCollapsible {
    fn sync_slots(&mut self, cx: &mut Cx) {
        self.view
            .label(cx, ids!(col_title))
            .set_text(cx, &self.title);
        self.view
            .view(cx, ids!(col_body))
            .set_visible(cx, self.open);
        let has_summary = !self.summary.trim().is_empty();
        let sum = self.view.label(cx, ids!(col_summary));
        sum.set_visible(cx, has_summary);
        if has_summary {
            sum.set_text(cx, &self.summary);
        }
        self.view
            .button(cx, ids!(col_toggle_btn))
            .set_enabled(cx, self.enabled);
    }

    /// Zero-echo programmatic open setter.
    pub fn set_open(&mut self, cx: &mut Cx, open: bool) {
        self.runtime_open = open;
        self.open = open;
        self.sync_slots(cx);
        self.view.redraw(cx);
    }

    pub fn is_open(&self) -> bool {
        self.open
    }
}

impl Widget for KitCollapsible {
    fn is_interactive(&self) -> bool {
        false
    }

    fn handle_event(&mut self, cx: &mut Cx, event: &Event, scope: &mut Scope) {
        if !self.view.visible {
            return;
        }
        let sub = cx.capture_actions(|cx| {
            self.view.handle_event(cx, event, scope);
        });
        if self.enabled && self.view.button(cx, ids!(col_toggle_btn)).clicked(&sub) {
            let next = !self.open;
            if !self.controlled {
                self.set_open(cx, next);
            }
            let uid = self.widget_uid();
            cx.widget_action(uid, KitCollapsibleAction::Toggled(next));
        }
    }

    fn draw_walk(&mut self, cx: &mut Cx2d, scope: &mut Scope, walk: Walk) -> DrawStep {
        if !self.view.visible {
            return DrawStep::done();
        }
        self.draw_bg.begin(cx, walk, Layout::default());
        let _ = self.view.draw_walk(cx, scope, Walk::fill_fit());
        self.draw_bg.end(cx);
        DrawStep::done()
    }
}

impl KitCollapsibleRef {
    pub fn set_open(&self, cx: &mut Cx, open: bool) {
        if let Some(mut inner) = self.borrow_mut() {
            inner.set_open(cx, open);
        }
    }

    pub fn is_open(&self) -> bool {
        self.borrow().is_some_and(|inner| inner.is_open())
    }

    pub fn toggled(&self, actions: &Actions) -> Option<bool> {
        if let Some(item) = actions.find_widget_action(self.widget_uid()) {
            if let KitCollapsibleAction::Toggled(v) = item.cast() {
                return Some(v);
            }
        }
        None
    }
}

// ----------------------------------------------------------------------------
// 2. KitAccordion
// ----------------------------------------------------------------------------

#[derive(Script, WidgetRef, WidgetSet, WidgetRegister)]
pub struct KitAccordion {
    #[uid]
    uid: WidgetUid,
    #[source]
    source: ScriptObjectRef,
    #[walk]
    walk: Walk,
    #[layout]
    layout: Layout,
    #[live(true)]
    visible: bool,
    #[live(false)]
    multiple: bool,
    #[live(true)]
    collapsible: bool,
    #[live]
    hover_bg: Vec4,
    #[live]
    border_color: Vec4,
    #[live]
    ring_color: Vec4,
    #[live]
    draw_row: DrawKitEuclideanBox,
    #[live]
    draw_sep: DrawColor,
    #[live]
    draw_selection: DrawColor,
    #[live]
    draw_chevron_down: DrawSvg,
    #[live]
    draw_chevron_right: DrawSvg,
    #[live]
    draw_title: DrawText,
    #[live]
    draw_body: DrawText,

    #[rust]
    area: Area,
    #[rust]
    seeded: bool,
    #[rust]
    runtime_visible: bool,
    #[rust]
    state: AccordionState,
    #[rust]
    drawn_at: DVec2,
    #[rust]
    row_rects: Vec<Rect>,
    #[rust]
    row_areas: Vec<Area>,
    #[rust]
    hovered_idx: Option<usize>,
    #[rust]
    focus_visible: bool,
    #[rust]
    text_spans: crate::selection::LaidoutSpanGroup,
}

impl WidgetNode for KitAccordion {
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
    }

    fn selection_text_len(&self) -> usize {
        self.text_spans.text_len(self.visible)
    }

    fn selection_point_to_char_index(&self, cx: &Cx, abs: DVec2) -> Option<usize> {
        self.text_spans
            .point_to_char_index(cx, self.visible, Some(self.area), abs)
    }

    fn selection_set(&mut self, anchor: usize, cursor: usize) {
        self.text_spans.set_selection(anchor, cursor);
    }

    fn selection_clear(&mut self) {
        self.text_spans.clear_selection();
    }

    fn selection_select_all(&mut self) {
        self.text_spans.select_all();
    }

    fn selection_get_text_for_range(&self, start: usize, end: usize) -> String {
        self.text_spans.get_text_for_range(start, end)
    }

    fn selection_get_full_text(&self) -> String {
        self.text_spans.get_full_text(self.visible)
    }
}

impl ScriptHook for KitAccordion {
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
        let mode = if self.multiple {
            AccordionMode::Multiple
        } else {
            AccordionMode::Single
        };
        if !self.seeded && !apply.is_reload() {
            self.seeded = true;
            self.runtime_visible = self.visible;
            self.state = AccordionState::new(
                mode,
                self.collapsible,
                vec![
                    AccordionItemSpec {
                        id: "item-1".into(),
                        title: "Is Makepad Kit GPU-rendered?".into(),
                        body: "Yes. Every control renders directly through Makepad shaders on Metal, Vulkan, DX11, and WebGL2 with zero DOM layout.".into(),
                        enabled: true,
                    },
                    AccordionItemSpec {
                        id: "item-2".into(),
                        title: "Does it match shadcn/ui Base metrics?".into(),
                        body: "Yes. Typography, border radii, 1px strokes, 3px focus-visible halos, and semantic Light/Dark tokens match ui.shadcn.com.".into(),
                        enabled: true,
                    },
                    AccordionItemSpec {
                        id: "item-3".into(),
                        title: "Can individual items be disabled?".into(),
                        body: "Disabled sections remain readable in the stack while skipping pointer toggles and keyboard arrow roving.".into(),
                        enabled: true,
                    },
                ],
            );
            self.state.set_open_ids(["item-1"]);
        } else if apply.is_reload() {
            self.visible = self.runtime_visible;
        } else {
            self.runtime_visible = self.visible;
            self.state.mode = mode;
            self.state.collapsible = self.collapsible;
        }
    }
}

impl KitAccordion {
    pub fn set_items(&mut self, cx: &mut Cx, items: Vec<AccordionItemSpec>) {
        self.state.set_items(items);
        self.area.redraw(cx);
    }

    pub fn set_mode(&mut self, cx: &mut Cx, mode: AccordionMode, collapsible: bool) {
        self.multiple = mode == AccordionMode::Multiple;
        self.collapsible = collapsible;
        self.state.mode = mode;
        self.state.collapsible = collapsible;
        self.area.redraw(cx);
    }

    /// Zero-echo programmatic open IDs setter.
    pub fn set_open_ids<I, S>(&mut self, cx: &mut Cx, ids: I)
    where
        I: IntoIterator<Item = S>,
        S: AsRef<str>,
    {
        self.state.set_open_ids(ids);
        self.area.redraw(cx);
    }

    pub fn open_ids(&self) -> Vec<String> {
        self.state.open_ids()
    }
}

impl Widget for KitAccordion {
    fn semantics(&self, _cx: &Cx, node: &mut a11y_tree::Node) {
        node.role = a11y_tree::Role::Group;
        node.states.set(a11y_tree::States::HIDDEN, !self.visible);
        node.states.set(a11y_tree::States::FOCUSABLE, self.visible);
        platform_a11y::set_string(&mut node.name, "Accordion");
    }

    fn semantics_parts(&self, cx: &Cx, out: &mut Vec<(u64, Option<u64>, a11y_tree::Node)>) {
        if !self.visible {
            return;
        }
        for (i, item) in self.state.items().iter().enumerate() {
            let Some(&area) = self.row_areas.get(i) else {
                continue;
            };
            if !area.is_valid(cx) {
                continue;
            }
            let is_open = self.state.is_open(&item.id);
            let mut st = a11y_tree::States::FOCUSABLE;
            st.set(a11y_tree::States::EXPANDED, is_open);
            st.set(a11y_tree::States::COLLAPSED, !is_open);
            st.set(a11y_tree::States::DISABLED, !item.enabled);
            let mut n = a11y_tree::Node {
                role: a11y_tree::Role::Button,
                states: st,
                actions: if item.enabled {
                    a11y_tree::Actions::PRESS | a11y_tree::Actions::EXPAND
                } else {
                    a11y_tree::Actions::empty()
                },
                ..Default::default()
            };
            platform_a11y::set_string(&mut n.name, &item.title);
            out.push(((i as u64) + 1, None, n));
        }
    }

    fn semantics_part_area(&self, key: u64) -> Area {
        self.row_areas
            .get(key.saturating_sub(1) as usize)
            .copied()
            .unwrap_or(Area::Empty)
    }

    fn handle_action(
        &mut self,
        cx: &mut Cx,
        request: &a11y_tree::ActionRequest,
        _scope: &mut Scope,
    ) -> a11y_tree::ActionResult {
        let Some(part) = cx.a11y.action_part_key(request.node) else {
            return a11y_tree::ActionResult::Unhandled;
        };
        let idx = (part.saturating_sub(1)) as usize;
        let Some(id) = self.state.items().get(idx).map(|it| it.id.clone()) else {
            return a11y_tree::ActionResult::Unhandled;
        };
        if self.state.toggle_user(&id) {
            cx.widget_action(self.uid, KitAccordionAction::Changed(self.state.open_ids()));
            self.area.redraw(cx);
            a11y_tree::ActionResult::Handled
        } else {
            a11y_tree::ActionResult::Disabled
        }
    }

    fn handle_event(&mut self, cx: &mut Cx, event: &Event, _scope: &mut Scope) {
        if !self.visible {
            return;
        }
        if let Event::KeyFocus(kf) = event {
            if kf.focus == self.area || kf.prev == self.area {
                self.focus_visible = kf.focus == self.area && navigation::is_keyboard_modality(cx);
                self.area.redraw(cx);
            }
        }
        let rows = self.row_rects.clone();
        let shift =
            resolved_area_rect(cx, self.area).map_or(DVec2::default(), |r| r.pos - self.drawn_at);
        match event.hits_with_test(cx, self.area, move |abs, rect, _| {
            if !rect.contains(abs) {
                return false;
            }
            let pt = abs - shift;
            rows.iter().any(|r| r.contains(pt))
        }) {
            Hit::FingerHoverIn(fh) | Hit::FingerHoverOver(fh) => {
                let shift = resolved_area_rect(cx, self.area)
                    .map_or(DVec2::default(), |r| r.pos - self.drawn_at);
                let pt = fh.abs - shift;
                let next = self.row_rects.iter().position(|r| r.contains(pt));
                if next.is_some_and(|i| self.state.items().get(i).is_some_and(|it| it.enabled)) {
                    cx.set_cursor(MouseCursor::Hand);
                }
                if self.hovered_idx != next {
                    self.hovered_idx = next;
                    self.area.redraw(cx);
                }
            }
            Hit::FingerHoverOut(_) => {
                if self.hovered_idx.take().is_some() {
                    self.area.redraw(cx);
                }
            }
            Hit::FingerDown(fe) if fe.is_primary_hit() => {
                self.focus_visible = false;
                cx.set_key_focus(self.area);
            }
            Hit::FingerUp(fe) if fe.is_primary_hit() && fe.is_over => {
                let shift = resolved_area_rect(cx, self.area)
                    .map_or(DVec2::default(), |r| r.pos - self.drawn_at);
                let pt = fe.abs - shift;
                if let Some(idx) = self.row_rects.iter().position(|r| r.contains(pt)) {
                    if let Some(id) = self.state.items().get(idx).map(|it| it.id.clone()) {
                        if self.state.toggle_user(&id) {
                            cx.widget_action(
                                self.uid,
                                KitAccordionAction::Changed(self.state.open_ids()),
                            );
                            self.area.redraw(cx);
                        }
                    }
                }
            }
            Hit::KeyDown(ke) => match ke.key_code {
                KeyCode::ArrowDown => {
                    self.focus_visible = true;
                    self.state.move_focus(1);
                    self.area.redraw(cx);
                }
                KeyCode::ArrowUp => {
                    self.focus_visible = true;
                    self.state.move_focus(-1);
                    self.area.redraw(cx);
                }
                KeyCode::Home => {
                    self.focus_visible = true;
                    self.state.focus_edge(true);
                    self.area.redraw(cx);
                }
                KeyCode::End => {
                    self.focus_visible = true;
                    self.state.focus_edge(false);
                    self.area.redraw(cx);
                }
                KeyCode::ReturnKey | KeyCode::Space if !ke.is_repeat => {
                    if let Some(idx) = self.state.focused_index() {
                        if let Some(id) = self.state.items().get(idx).map(|it| it.id.clone()) {
                            if self.state.toggle_user(&id) {
                                cx.widget_action(
                                    self.uid,
                                    KitAccordionAction::Changed(self.state.open_ids()),
                                );
                                self.area.redraw(cx);
                            }
                        }
                    }
                }
                _ => {}
            },
            _ => {}
        }
    }

    fn draw_walk(&mut self, cx: &mut Cx2d, _scope: &mut Scope, walk: Walk) -> DrawStep {
        if !self.visible {
            return DrawStep::done();
        }
        self.text_spans.begin_draw(cx, &mut self.draw_selection);
        self.row_rects.clear();
        self.row_areas.clear();
        let focused =
            self.focus_visible && !self.area.is_empty() && cx.cx.cx.has_key_focus(self.area);
        let foc_idx = self.state.focused_index();
        cx.begin_turtle(
            walk,
            Layout {
                flow: Flow::Down,
                clip_x: false,
                clip_y: false,
                ..self.layout
            },
        );
        let avail_w = cx.turtle().inner_width().max(160.0);
        let items = self.state.items().to_vec();
        for (i, item) in items.iter().enumerate() {
            let is_open = self.state.is_open(&item.id);
            let is_hov = self.hovered_idx == Some(i) && item.enabled;
            let is_foc = focused && foc_idx == Some(i);
            self.draw_row.color = if is_hov {
                self.hover_bg
            } else {
                vec4(0.0, 0.0, 0.0, 0.0)
            };
            self.draw_row.border_color = if is_foc {
                self.ring_color
            } else {
                vec4(0.0, 0.0, 0.0, 0.0)
            };
            self.draw_row.border_size = if is_foc { 2.0 } else { 0.0 };
            self.draw_row.begin(
                cx,
                Walk::fixed(avail_w, 42.0),
                Layout {
                    flow: Flow::right(),
                    align: Align::default(),
                    padding: Inset {
                        left: 6.0,
                        right: 6.0,
                        top: 0.0,
                        bottom: 0.0,
                    },
                    clip_x: false,
                    clip_y: false,
                    ..Layout::default()
                },
            );
            let base_c = self.draw_title.color;
            self.draw_title.color = if item.enabled {
                base_c
            } else {
                Vec4f {
                    w: base_c.w * 0.45,
                    ..base_c
                }
            };
            let laid_t = self.draw_title.layout(
                cx,
                0.0,
                0.0,
                Some((avail_w - 40.0).max(40.0) as f32),
                false,
                Align::default(),
                &item.title,
            );
            let th = (laid_t.size_in_lpxs.height * self.draw_title.font_scale) as f64;
            let ty = ((42.0 - th) * 0.5).max(0.0);
            let origin = cx.turtle().pos();
            self.draw_title.draw_walk_laidout(
                cx,
                Walk {
                    abs_pos: Some(dvec2(origin.x + 6.0, origin.y + ty)),
                    ..Walk::fit()
                },
                &laid_t,
            );
            self.draw_title.color = base_c;

            let chev_rect = Rect {
                pos: dvec2(origin.x + avail_w - 22.0, origin.y + 13.5),
                size: dvec2(15.0, 15.0),
            };
            if is_open {
                self.draw_chevron_down.draw_abs(cx, chev_rect);
            } else {
                self.draw_chevron_right.draw_abs(cx, chev_rect);
            }
            self.draw_row.end(cx);
            self.row_areas.push(self.draw_row.area());
            self.row_rects.push(self.draw_row.area().rect(cx));

            if is_open && !item.body.is_empty() {
                let laid_b = self.draw_body.layout(
                    cx,
                    0.0,
                    0.0,
                    Some((avail_w - 16.0).max(40.0) as f32),
                    true,
                    Align::default(),
                    &item.body,
                );
                let bh = (laid_b.size_in_lpxs.height * self.draw_body.font_scale) as f64;
                cx.begin_turtle(Walk::fixed(avail_w, bh + 12.0), Layout::default());
                let bp = cx.turtle().pos();
                let brect = self.draw_body.draw_walk_laidout(
                    cx,
                    Walk {
                        abs_pos: Some(dvec2(bp.x + 6.0, bp.y + 2.0)),
                        ..Walk::fit()
                    },
                    &laid_b,
                );
                self.text_spans.push_laidout(
                    cx,
                    &mut self.draw_selection,
                    brect,
                    laid_b,
                    &item.body,
                    None,
                    self.draw_body.font_scale,
                    self.draw_body.ink_centered,
                    "\n",
                );
                cx.end_turtle();
            }

            if i + 1 < items.len() {
                self.draw_sep.draw_walk(cx, Walk::fixed(avail_w, 1.0));
            }
        }
        cx.end_turtle_with_area(&mut self.area);
        self.drawn_at = self.area.rect(cx).pos;
        cx.add_nav_stop(self.area, NavRole::TextInput, Inset::default());
        DrawStep::done()
    }
}

impl KitAccordionRef {
    pub fn set_items(&self, cx: &mut Cx, items: Vec<AccordionItemSpec>) {
        if let Some(mut inner) = self.borrow_mut() {
            inner.set_items(cx, items);
        }
    }

    pub fn set_mode(&self, cx: &mut Cx, mode: AccordionMode, collapsible: bool) {
        if let Some(mut inner) = self.borrow_mut() {
            inner.set_mode(cx, mode, collapsible);
        }
    }

    pub fn set_open_ids<I, S>(&self, cx: &mut Cx, ids: I)
    where
        I: IntoIterator<Item = S>,
        S: AsRef<str>,
    {
        if let Some(mut inner) = self.borrow_mut() {
            inner.set_open_ids(cx, ids);
        }
    }

    pub fn changed(&self, actions: &Actions) -> Option<Vec<String>> {
        if let Some(item) = actions.find_widget_action(self.widget_uid()) {
            if let KitAccordionAction::Changed(ids) = item.cast() {
                return Some(ids);
            }
        }
        None
    }
}

// ----------------------------------------------------------------------------
// 3. KitToggle
// ----------------------------------------------------------------------------

#[derive(Script, Widget)]
pub struct KitToggle {
    #[uid]
    uid: WidgetUid,
    #[source]
    source: ScriptObjectRef,
    #[walk]
    walk: Walk,
    #[layout]
    layout: Layout,
    #[live(true)]
    #[visible]
    visible: bool,
    #[live(false)]
    pressed: bool,
    #[live(true)]
    enabled: bool,
    #[live(false)]
    controlled: bool,
    #[live(false)]
    outline_variant: bool,
    #[live]
    text: ArcStringMut,
    #[live]
    bg_off: Vec4,
    #[live]
    bg_hover: Vec4,
    #[live]
    bg_on: Vec4,
    #[live]
    stroke_outline: Vec4,
    #[live]
    fg_off: Vec4,
    #[live]
    fg_on: Vec4,
    #[live]
    fg_disabled: Vec4,
    #[live]
    ring_color: Vec4,
    #[live]
    #[redraw]
    draw_bg: DrawKitEuclideanBox,
    #[live]
    draw_halo: DrawKitEuclideanBox,
    #[live]
    draw_text: DrawText,

    #[rust]
    seeded: bool,
    #[rust]
    runtime_visible: bool,
    #[rust]
    runtime_pressed: bool,
    #[rust]
    runtime_enabled: bool,
    #[rust]
    runtime_controlled: bool,
    #[rust]
    hovered: bool,
    #[rust]
    focus_visible: bool,
}

impl ScriptHook for KitToggle {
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
            self.runtime_pressed = self.pressed;
            self.runtime_enabled = self.enabled;
            self.runtime_controlled = self.controlled;
        } else if apply.is_reload() {
            self.visible = self.runtime_visible;
            self.pressed = self.runtime_pressed;
            self.enabled = self.runtime_enabled;
            self.controlled = self.runtime_controlled;
        } else {
            self.runtime_visible = self.visible;
            self.runtime_pressed = self.pressed;
            self.runtime_enabled = self.enabled;
            self.runtime_controlled = self.controlled;
        }
    }
}

impl KitToggle {
    /// Zero-echo programmatic state setter.
    pub fn set_pressed(&mut self, cx: &mut Cx, pressed: bool) {
        self.runtime_pressed = pressed;
        if self.pressed != pressed {
            self.pressed = pressed;
            self.draw_bg.redraw(cx);
        }
    }

    pub fn is_pressed(&self) -> bool {
        self.pressed
    }

    fn activate(&mut self, cx: &mut Cx) {
        if !self.enabled || !self.visible {
            return;
        }
        let next = !self.pressed;
        if !self.controlled {
            self.set_pressed(cx, next);
        }
        cx.widget_action(self.uid, KitToggleAction::Toggled(next));
    }
}

impl Widget for KitToggle {
    fn semantics(&self, _cx: &Cx, node: &mut a11y_tree::Node) {
        node.role = a11y_tree::Role::ToggleButton;
        node.toggle = if self.pressed {
            a11y_tree::Toggle::On
        } else {
            a11y_tree::Toggle::Off
        };
        node.states.set(a11y_tree::States::PRESSED, self.pressed);
        node.states
            .set(a11y_tree::States::FOCUSABLE, self.enabled && self.visible);
        node.states.set(a11y_tree::States::DISABLED, !self.enabled);
        node.states.set(a11y_tree::States::HIDDEN, !self.visible);
        if self.enabled {
            node.actions =
                a11y_tree::Actions::TOGGLE | a11y_tree::Actions::PRESS | a11y_tree::Actions::FOCUS;
        }
        platform_a11y::set_string(&mut node.name, self.text.as_ref());
    }

    fn handle_action(
        &mut self,
        cx: &mut Cx,
        request: &a11y_tree::ActionRequest,
        _scope: &mut Scope,
    ) -> a11y_tree::ActionResult {
        if !self.enabled {
            return a11y_tree::ActionResult::Disabled;
        }
        if matches!(
            request.action,
            a11y_tree::Actions::TOGGLE | a11y_tree::Actions::PRESS
        ) {
            self.activate(cx);
            return a11y_tree::ActionResult::Handled;
        }
        a11y_tree::ActionResult::Unhandled
    }

    fn handle_event(&mut self, cx: &mut Cx, event: &Event, _scope: &mut Scope) {
        if !self.visible {
            return;
        }
        if let Event::KeyFocus(kf) = event {
            let area = self.draw_bg.area();
            if kf.focus == area || kf.prev == area {
                self.focus_visible = kf.focus == area && navigation::is_keyboard_modality(cx);
                self.draw_bg.redraw(cx);
            }
        }
        if !self.enabled {
            return;
        }
        match event.hits(cx, self.draw_bg.area()) {
            Hit::FingerHoverIn(_) => {
                cx.set_cursor(MouseCursor::Hand);
                self.hovered = true;
                self.draw_bg.redraw(cx);
            }
            Hit::FingerHoverOut(_) => {
                self.hovered = false;
                self.draw_bg.redraw(cx);
            }
            Hit::FingerDown(fe) if fe.is_primary_hit() => {
                self.focus_visible = false;
                self.draw_bg.redraw(cx);
            }
            Hit::FingerUp(fe) if fe.is_primary_hit() && fe.is_over => {
                self.activate(cx);
            }
            Hit::KeyDown(ke)
                if matches!(ke.key_code, KeyCode::Space | KeyCode::ReturnKey) && !ke.is_repeat =>
            {
                self.activate(cx);
            }
            _ => {}
        }
    }

    fn draw_walk(&mut self, cx: &mut Cx2d, _scope: &mut Scope, walk: Walk) -> DrawStep {
        if !self.visible {
            return DrawStep::done();
        }
        let focused = self.focus_visible
            && self.enabled
            && !self.draw_bg.area().is_empty()
            && cx.cx.cx.has_key_focus(self.draw_bg.area());
        self.draw_bg.color = if self.pressed {
            self.bg_on
        } else if self.hovered && self.enabled {
            self.bg_hover
        } else {
            self.bg_off
        };
        self.draw_bg.border_color = if self.outline_variant {
            self.stroke_outline
        } else {
            vec4(0.0, 0.0, 0.0, 0.0)
        };
        self.draw_bg.border_size = if self.outline_variant { 1.0 } else { 0.0 };
        self.draw_text.color = if !self.enabled {
            self.fg_disabled
        } else if self.pressed {
            self.fg_on
        } else {
            self.fg_off
        };
        self.draw_bg.begin(cx, walk, self.layout);
        if !self.text.as_ref().is_empty() {
            self.draw_text.draw_walk(
                cx,
                Walk::fit(),
                Align { x: 0.5, y: 0.5 },
                self.text.as_ref(),
            );
        }
        self.draw_bg.end(cx);
        if focused {
            let r = self.draw_bg.area().rect(cx);
            self.draw_halo.draw_abs(
                cx,
                Rect {
                    pos: dvec2(r.pos.x - 3.0, r.pos.y - 3.0),
                    size: dvec2(r.size.x + 6.0, r.size.y + 6.0),
                },
            );
        }
        if self.enabled {
            cx.add_nav_stop(self.draw_bg.area(), NavRole::TextInput, Inset::default());
        }
        DrawStep::done()
    }
}

impl KitToggleRef {
    pub fn set_pressed(&self, cx: &mut Cx, pressed: bool) {
        if let Some(mut inner) = self.borrow_mut() {
            inner.set_pressed(cx, pressed);
        }
    }

    pub fn is_pressed(&self) -> bool {
        self.borrow().is_some_and(|inner| inner.is_pressed())
    }

    pub fn toggled(&self, actions: &Actions) -> Option<bool> {
        if let Some(item) = actions.find_widget_action(self.widget_uid()) {
            if let KitToggleAction::Toggled(v) = item.cast() {
                return Some(v);
            }
        }
        None
    }
}

// ----------------------------------------------------------------------------
// 4. KitToggleGroup
// ----------------------------------------------------------------------------

#[derive(Script, Widget)]
pub struct KitToggleGroup {
    #[uid]
    uid: WidgetUid,
    #[source]
    source: ScriptObjectRef,
    #[walk]
    walk: Walk,
    #[layout]
    layout: Layout,
    #[live(true)]
    #[visible]
    visible: bool,
    #[live(false)]
    multiple: bool,
    #[live(false)]
    allow_empty_single: bool,
    #[live(false)]
    outline_variant: bool,
    #[live(34.0)]
    item_height: f64,
    #[live(12.0)]
    item_pad_x: f64,
    #[live]
    bg_group: Vec4,
    #[live]
    bg_hover: Vec4,
    #[live]
    bg_on: Vec4,
    #[live]
    stroke_color: Vec4,
    #[live]
    fg_color: Vec4,
    #[live]
    fg_muted: Vec4,
    #[live]
    ring_color: Vec4,
    #[live]
    #[redraw]
    draw_frame: DrawKitEuclideanBox,
    #[live]
    draw_seg: DrawKitEuclideanBox,
    #[live]
    draw_text: DrawText,

    #[rust]
    seeded: bool,
    #[rust]
    runtime_visible: bool,
    #[rust]
    state: ToggleGroupState,
    #[rust]
    drawn_at: DVec2,
    #[rust]
    seg_rects: Vec<Rect>,
    #[rust]
    seg_areas: Vec<Area>,
    #[rust]
    hovered_idx: Option<usize>,
    #[rust]
    focus_visible: bool,
}

impl ScriptHook for KitToggleGroup {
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
        let mode = if self.multiple {
            ToggleGroupMode::Multiple
        } else {
            ToggleGroupMode::Single
        };
        if !self.seeded && !apply.is_reload() {
            self.seeded = true;
            self.runtime_visible = self.visible;
            self.state = ToggleGroupState::new(
                mode,
                self.allow_empty_single,
                vec![
                    ToggleGroupItemSpec {
                        id: "left".into(),
                        label: "Left".into(),
                        enabled: true,
                    },
                    ToggleGroupItemSpec {
                        id: "center".into(),
                        label: "Center".into(),
                        enabled: true,
                    },
                    ToggleGroupItemSpec {
                        id: "right".into(),
                        label: "Right".into(),
                        enabled: true,
                    },
                ],
            );
            self.state.set_selected_ids(["left"]);
        } else if apply.is_reload() {
            self.visible = self.runtime_visible;
        } else {
            self.runtime_visible = self.visible;
            self.state.mode = mode;
            self.state.allow_empty_single = self.allow_empty_single;
        }
    }
}

impl KitToggleGroup {
    pub fn set_items(&mut self, cx: &mut Cx, items: Vec<ToggleGroupItemSpec>) {
        self.state.set_items(items);
        self.draw_frame.redraw(cx);
    }

    pub fn set_selected_ids<I, S>(&mut self, cx: &mut Cx, ids: I)
    where
        I: IntoIterator<Item = S>,
        S: AsRef<str>,
    {
        self.state.set_selected_ids(ids);
        self.draw_frame.redraw(cx);
    }

    pub fn selected_ids(&self) -> Vec<String> {
        self.state.selected_ids()
    }
}

impl Widget for KitToggleGroup {
    fn semantics(&self, _cx: &Cx, node: &mut a11y_tree::Node) {
        node.role = a11y_tree::Role::Group;
        node.states.set(a11y_tree::States::HIDDEN, !self.visible);
        node.states.set(a11y_tree::States::HORIZONTAL, true);
        node.states
            .set(a11y_tree::States::MULTISELECTABLE, self.multiple);
    }

    fn semantics_parts(&self, cx: &Cx, out: &mut Vec<(u64, Option<u64>, a11y_tree::Node)>) {
        if !self.visible {
            return;
        }
        for (i, item) in self.state.items().iter().enumerate() {
            let Some(&area) = self.seg_areas.get(i) else {
                continue;
            };
            if !area.is_valid(cx) {
                continue;
            }
            let pressed = self.state.is_selected(&item.id);
            let mut st = a11y_tree::States::FOCUSABLE;
            st.set(a11y_tree::States::PRESSED, pressed);
            st.set(a11y_tree::States::DISABLED, !item.enabled);
            let mut n = a11y_tree::Node {
                role: a11y_tree::Role::ToggleButton,
                toggle: if pressed {
                    a11y_tree::Toggle::On
                } else {
                    a11y_tree::Toggle::Off
                },
                states: st,
                actions: if item.enabled {
                    a11y_tree::Actions::TOGGLE | a11y_tree::Actions::PRESS
                } else {
                    a11y_tree::Actions::empty()
                },
                ..Default::default()
            };
            platform_a11y::set_string(&mut n.name, &item.label);
            out.push(((i as u64) + 1, None, n));
        }
    }

    fn semantics_part_area(&self, key: u64) -> Area {
        self.seg_areas
            .get(key.saturating_sub(1) as usize)
            .copied()
            .unwrap_or(Area::Empty)
    }

    fn handle_action(
        &mut self,
        cx: &mut Cx,
        request: &a11y_tree::ActionRequest,
        _scope: &mut Scope,
    ) -> a11y_tree::ActionResult {
        let Some(part) = cx.a11y.action_part_key(request.node) else {
            return a11y_tree::ActionResult::Unhandled;
        };
        let idx = (part.saturating_sub(1)) as usize;
        let Some(id) = self.state.items().get(idx).map(|it| it.id.clone()) else {
            return a11y_tree::ActionResult::Unhandled;
        };
        if self.state.toggle_user(&id) {
            cx.widget_action(
                self.uid,
                KitToggleGroupAction::Changed(self.state.selected_ids()),
            );
            self.draw_frame.redraw(cx);
            a11y_tree::ActionResult::Handled
        } else {
            a11y_tree::ActionResult::Disabled
        }
    }

    fn handle_event(&mut self, cx: &mut Cx, event: &Event, _scope: &mut Scope) {
        if !self.visible {
            return;
        }
        if let Event::KeyFocus(kf) = event {
            let area = self.draw_frame.area();
            if kf.focus == area || kf.prev == area {
                self.focus_visible = kf.focus == area && navigation::is_keyboard_modality(cx);
                self.draw_frame.redraw(cx);
            }
        }
        match event.hits(cx, self.draw_frame.area()) {
            Hit::FingerHoverIn(fh) | Hit::FingerHoverOver(fh) => {
                let shift = resolved_area_rect(cx, self.draw_frame.area())
                    .map_or(DVec2::default(), |r| r.pos - self.drawn_at);
                let pt = fh.abs - shift;
                let next = self.seg_rects.iter().position(|r| r.contains(pt));
                if next.is_some_and(|i| self.state.items().get(i).is_some_and(|it| it.enabled)) {
                    cx.set_cursor(MouseCursor::Hand);
                }
                if self.hovered_idx != next {
                    self.hovered_idx = next;
                    self.draw_frame.redraw(cx);
                }
            }
            Hit::FingerHoverOut(_) => {
                if self.hovered_idx.take().is_some() {
                    self.draw_frame.redraw(cx);
                }
            }
            Hit::FingerDown(fe) if fe.is_primary_hit() => {
                self.focus_visible = false;
                cx.set_key_focus(self.draw_frame.area());
            }
            Hit::FingerUp(fe) if fe.is_primary_hit() && fe.is_over => {
                let shift = resolved_area_rect(cx, self.draw_frame.area())
                    .map_or(DVec2::default(), |r| r.pos - self.drawn_at);
                let pt = fe.abs - shift;
                if let Some(idx) = self.seg_rects.iter().position(|r| r.contains(pt)) {
                    if let Some(id) = self.state.items().get(idx).map(|it| it.id.clone()) {
                        if self.state.toggle_user(&id) {
                            cx.widget_action(
                                self.uid,
                                KitToggleGroupAction::Changed(self.state.selected_ids()),
                            );
                            self.draw_frame.redraw(cx);
                        }
                    }
                }
            }
            Hit::KeyDown(ke) => match ke.key_code {
                KeyCode::ArrowRight | KeyCode::ArrowDown => {
                    self.focus_visible = true;
                    self.state.step_roving(1);
                    self.draw_frame.redraw(cx);
                }
                KeyCode::ArrowLeft | KeyCode::ArrowUp => {
                    self.focus_visible = true;
                    self.state.step_roving(-1);
                    self.draw_frame.redraw(cx);
                }
                KeyCode::Space | KeyCode::ReturnKey if !ke.is_repeat => {
                    if let Some(idx) = self.state.roving_stop() {
                        if let Some(id) = self.state.items().get(idx).map(|it| it.id.clone()) {
                            if self.state.toggle_user(&id) {
                                cx.widget_action(
                                    self.uid,
                                    KitToggleGroupAction::Changed(self.state.selected_ids()),
                                );
                                self.draw_frame.redraw(cx);
                            }
                        }
                    }
                }
                _ => {}
            },
            _ => {}
        }
    }

    fn draw_walk(&mut self, cx: &mut Cx2d, _scope: &mut Scope, walk: Walk) -> DrawStep {
        if !self.visible {
            return DrawStep::done();
        }
        self.seg_rects.clear();
        self.seg_areas.clear();
        let focused = self.focus_visible
            && !self.draw_frame.area().is_empty()
            && cx.cx.cx.has_key_focus(self.draw_frame.area());
        let rov = self.state.roving_stop();
        self.draw_frame.color = self.bg_group;
        self.draw_frame.border_color = if self.outline_variant {
            self.stroke_color
        } else {
            vec4(0.0, 0.0, 0.0, 0.0)
        };
        self.draw_frame.border_size = if self.outline_variant { 1.0 } else { 0.0 };
        self.draw_frame.begin(
            cx,
            walk,
            Layout {
                flow: Flow::right(),
                align: Align { x: 0.0, y: 0.5 },
                padding: Inset {
                    left: 2.0,
                    right: 2.0,
                    top: 1.0,
                    bottom: 1.0,
                },
                spacing: 2.0,
                clip_x: false,
                clip_y: false,
                ..Layout::default()
            },
        );
        let items = self.state.items().to_vec();
        for (i, item) in items.iter().enumerate() {
            let sel = self.state.is_selected(&item.id);
            let hov = self.hovered_idx == Some(i) && item.enabled;
            let is_rov_foc = focused && rov == Some(i);
            let laid =
                self.draw_text
                    .layout(cx, 0.0, 0.0, None, false, Align::default(), &item.label);
            let tw = (laid.size_in_lpxs.width * self.draw_text.font_scale) as f64;
            let th = (laid.size_in_lpxs.height * self.draw_text.font_scale) as f64;
            let sw = (tw + self.item_pad_x * 2.0).max(34.0);
            let sh = self.item_height;

            self.draw_seg.color = if sel {
                self.bg_on
            } else if hov {
                self.bg_hover
            } else {
                vec4(0.0, 0.0, 0.0, 0.0)
            };
            self.draw_seg.border_color = if is_rov_foc {
                self.ring_color
            } else {
                vec4(0.0, 0.0, 0.0, 0.0)
            };
            self.draw_seg.border_size = if is_rov_foc { 2.0 } else { 0.0 };
            self.draw_seg
                .begin(cx, Walk::fixed(sw, sh), Layout::default());
            let p = cx.turtle().pos();
            self.draw_text.color = if item.enabled {
                self.fg_color
            } else {
                self.fg_muted
            };
            self.draw_text.draw_walk_laidout(
                cx,
                Walk {
                    abs_pos: Some(dvec2(p.x + (sw - tw) * 0.5, p.y + (sh - th) * 0.5)),
                    ..Walk::fit()
                },
                &laid,
            );
            self.draw_seg.end(cx);
            self.seg_areas.push(self.draw_seg.area());
            self.seg_rects.push(self.draw_seg.area().rect(cx));
        }
        self.draw_frame.end(cx);
        self.drawn_at = self.draw_frame.area().rect(cx).pos;
        if rov.is_some() {
            cx.add_nav_stop(self.draw_frame.area(), NavRole::TextInput, Inset::default());
        }
        DrawStep::done()
    }
}

impl KitToggleGroupRef {
    pub fn set_items(&self, cx: &mut Cx, items: Vec<ToggleGroupItemSpec>) {
        if let Some(mut inner) = self.borrow_mut() {
            inner.set_items(cx, items);
        }
    }

    pub fn set_selected_ids<I, S>(&self, cx: &mut Cx, ids: I)
    where
        I: IntoIterator<Item = S>,
        S: AsRef<str>,
    {
        if let Some(mut inner) = self.borrow_mut() {
            inner.set_selected_ids(cx, ids);
        }
    }

    pub fn changed(&self, actions: &Actions) -> Option<Vec<String>> {
        if let Some(item) = actions.find_widget_action(self.widget_uid()) {
            if let KitToggleGroupAction::Changed(ids) = item.cast() {
                return Some(ids);
            }
        }
        None
    }
}

// ----------------------------------------------------------------------------
// 5. KitInputGroup
// ----------------------------------------------------------------------------

#[derive(Script, Widget)]
pub struct KitInputGroup {
    #[source]
    source: ScriptObjectRef,
    #[deref]
    view: View,
    #[live]
    prefix: String,
    #[live]
    suffix: String,
    #[live]
    button_text: String,
    #[live]
    placeholder: String,
    #[live]
    value: String,
    #[live(true)]
    enabled: bool,
    #[live(false)]
    invalid: bool,
    #[live]
    draw_chrome: DrawKitInputChrome,

    #[rust]
    seeded: bool,
    #[rust]
    runtime_visible: bool,
    #[rust]
    runtime_enabled: bool,
    #[rust]
    runtime_invalid: bool,
}

impl ScriptHook for KitInputGroup {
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
            self.runtime_visible = self.view.visible;
            self.runtime_enabled = self.enabled;
            self.runtime_invalid = self.invalid;
            self.sync_slots(vm.cx_mut(), true);
        } else if is_reload {
            self.view.visible = self.runtime_visible;
            self.enabled = self.runtime_enabled;
            self.invalid = self.runtime_invalid;
            self.sync_slots(vm.cx_mut(), false);
        } else {
            self.runtime_visible = self.view.visible;
            self.runtime_enabled = self.enabled;
            self.runtime_invalid = self.invalid;
            self.sync_slots(vm.cx_mut(), false);
        }
    }
}

impl KitInputGroup {
    fn sync_slots(&mut self, cx: &mut Cx, seed_text: bool) {
        let has_pre = !self.prefix.trim().is_empty();
        let pre = self.view.label(cx, ids!(ig_prefix));
        pre.set_visible(cx, has_pre);
        if has_pre {
            pre.set_text(cx, &self.prefix);
        }
        let has_suf = !self.suffix.trim().is_empty();
        let suf = self.view.label(cx, ids!(ig_suffix));
        suf.set_visible(cx, has_suf);
        if has_suf {
            suf.set_text(cx, &self.suffix);
        }
        let has_btn = !self.button_text.trim().is_empty();
        let btn = self.view.button(cx, ids!(ig_btn));
        btn.set_visible(cx, has_btn);
        btn.set_enabled(cx, self.enabled);
        if has_btn {
            btn.set_text(cx, &self.button_text);
        }
        let inp = self.view.kit_text_input(cx, ids!(ig_input));
        inp.set_enabled(cx, self.enabled);
        if seed_text {
            inp.set_empty_text(cx, &self.placeholder);
            if !self.value.is_empty() {
                inp.set_text(cx, &self.value);
            }
        }
    }

    pub fn set_text(&mut self, cx: &mut Cx, text: &str) {
        self.view
            .kit_text_input(cx, ids!(ig_input))
            .set_text(cx, text);
    }

    pub fn text(&self, cx: &Cx) -> String {
        self.view.kit_text_input(cx, ids!(ig_input)).text()
    }
}

impl Widget for KitInputGroup {
    fn is_interactive(&self) -> bool {
        false
    }

    fn handle_event(&mut self, cx: &mut Cx, event: &Event, scope: &mut Scope) {
        if !self.view.visible {
            return;
        }
        if matches!(event, Event::KeyFocus(_)) {
            self.draw_chrome.redraw(cx);
        }
        let sub = cx.capture_actions(|cx| {
            self.view.handle_event(cx, event, scope);
        });
        let inp = self.view.kit_text_input(cx, ids!(ig_input));
        let uid = self.widget_uid();
        if let Some(val) = inp.changed(&sub) {
            cx.widget_action(uid, KitInputGroupAction::Changed(val));
        }
        if let Some((val, _)) = inp.returned(&sub) {
            cx.widget_action(uid, KitInputGroupAction::Submitted(val));
        }
        if self.view.button(cx, ids!(ig_btn)).clicked(&sub) {
            cx.widget_action(uid, KitInputGroupAction::AddonClicked(inp.text()));
        }
    }

    fn draw_walk(&mut self, cx: &mut Cx2d, scope: &mut Scope, walk: Walk) -> DrawStep {
        if !self.view.visible {
            return DrawStep::done();
        }
        let inner_focused = self
            .view
            .kit_text_input(cx.cx.cx, ids!(ig_input))
            .focused(cx.cx.cx);
        self.draw_chrome.focus = if inner_focused && self.enabled {
            1.0
        } else {
            0.0
        };
        self.draw_chrome.disabled = if self.enabled { 0.0 } else { 1.0 };
        self.draw_chrome.invalid = if self.invalid { 1.0 } else { 0.0 };
        self.draw_chrome.begin(cx, walk, self.view.layout);
        let _ = self.view.draw_walk(cx, scope, Walk::fill());
        self.draw_chrome.end(cx);
        DrawStep::done()
    }
}

impl KitInputGroupRef {
    pub fn set_text(&self, cx: &mut Cx, text: &str) {
        if let Some(mut inner) = self.borrow_mut() {
            inner.set_text(cx, text);
        }
    }

    pub fn changed(&self, actions: &Actions) -> Option<String> {
        if let Some(item) = actions.find_widget_action(self.widget_uid()) {
            if let KitInputGroupAction::Changed(s) = item.cast() {
                return Some(s);
            }
        }
        None
    }

    pub fn addon_clicked(&self, actions: &Actions) -> Option<String> {
        if let Some(item) = actions.find_widget_action(self.widget_uid()) {
            if let KitInputGroupAction::AddonClicked(s) = item.cast() {
                return Some(s);
            }
        }
        None
    }
}

// ----------------------------------------------------------------------------
// 6. KitInputOtp
// ----------------------------------------------------------------------------

#[derive(Script, Widget)]
pub struct KitInputOtp {
    #[uid]
    uid: WidgetUid,
    #[source]
    source: ScriptObjectRef,
    #[walk]
    walk: Walk,
    #[layout]
    layout: Layout,
    #[live(true)]
    #[visible]
    visible: bool,
    #[live(6)]
    slot_count: usize,
    #[live(false)]
    alphanumeric: bool,
    #[live(true)]
    enabled: bool,
    #[live]
    value: String,
    #[live]
    slot_bg: Vec4,
    #[live]
    slot_disabled_bg: Vec4,
    #[live]
    slot_border: Vec4,
    #[live]
    slot_active_border: Vec4,
    #[live]
    slot_halo: Vec4,
    #[live]
    fg_color: Vec4,
    #[live]
    muted_color: Vec4,
    #[live]
    draw_slot: DrawKitOtpSlot,
    #[live]
    draw_sep: DrawColor,
    #[live]
    draw_caret: DrawColor,
    #[live]
    draw_text: DrawText,

    #[rust]
    #[redraw]
    area: Area,
    #[rust]
    seeded: bool,
    #[rust]
    user_interacted: bool,
    #[rust]
    runtime_visible: bool,
    #[rust]
    runtime_enabled: bool,
    #[rust]
    state: OtpState,
    #[rust]
    drawn_at: DVec2,
    #[rust]
    slot_rects: Vec<Rect>,
}

impl ScriptHook for KitInputOtp {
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
        let pat = if self.alphanumeric {
            OtpPattern::AlphanumericUpper
        } else {
            OtpPattern::DigitsOnly
        };
        let target_len = self.slot_count.clamp(2, 12);
        if apply.is_reload() {
            self.visible = self.runtime_visible;
            self.enabled = self.runtime_enabled;
        } else {
            self.seeded = true;
            self.runtime_visible = self.visible;
            self.runtime_enabled = self.enabled;
            if self.state.len != target_len || self.state.pattern != pat || !self.user_interacted {
                self.state = OtpState::new(target_len, pat);
                if !self.value.is_empty() {
                    self.state.set_value(&self.value);
                }
            }
        }
    }
}

impl KitInputOtp {
    /// Zero-echo programmatic value setter.
    pub fn set_value(&mut self, cx: &mut Cx, value: &str) {
        self.user_interacted = true;
        self.state.set_value(value);
        self.area.redraw(cx);
    }

    pub fn value(&self) -> String {
        self.state.value()
    }

    fn slot_geometry(index: usize, total: usize) -> (f64, f32, f32) {
        const SLOT_W: f64 = 36.0;
        const STEP_X: f64 = 35.0; // `-1px` shared inner border (`-ml-px`)
        const SEP_W: f64 = 24.0;
        if total >= 4 {
            let mid = total / 2;
            let (g_start, g_end, base_x) = if index < mid {
                (0, mid, 0.0)
            } else {
                (mid, total, ((mid - 1) as f64) * STEP_X + SLOT_W + SEP_W)
            };
            let in_grp = index - g_start;
            let grp_len = g_end - g_start;
            let rl = if in_grp == 0 { 8.0 } else { 0.0 };
            let rr = if in_grp + 1 == grp_len { 8.0 } else { 0.0 };
            (base_x + (in_grp as f64) * STEP_X, rl, rr)
        } else {
            let rl = if index == 0 { 8.0 } else { 0.0 };
            let rr = if index + 1 == total { 8.0 } else { 0.0 };
            ((index as f64) * STEP_X, rl, rr)
        }
    }

    fn total_width(total: usize) -> f64 {
        const SLOT_W: f64 = 36.0;
        const STEP_X: f64 = 35.0;
        const SEP_W: f64 = 24.0;
        if total >= 4 {
            let mid = total / 2;
            let rem = total - mid;
            ((mid - 1) as f64) * STEP_X + SLOT_W + SEP_W + ((rem - 1) as f64) * STEP_X + SLOT_W
        } else {
            ((total.saturating_sub(1)) as f64) * STEP_X + SLOT_W
        }
    }
}

impl Widget for KitInputOtp {
    fn semantics(&self, _cx: &Cx, node: &mut a11y_tree::Node) {
        node.role = a11y_tree::Role::TextField;
        node.states
            .set(a11y_tree::States::FOCUSABLE, self.enabled && self.visible);
        node.states
            .set(a11y_tree::States::EDITABLE, self.enabled && self.visible);
        node.states.set(a11y_tree::States::DISABLED, !self.enabled);
        node.states.set(a11y_tree::States::HIDDEN, !self.visible);
        if self.enabled {
            node.actions = a11y_tree::Actions::FOCUS
                | a11y_tree::Actions::SET_VALUE
                | a11y_tree::Actions::REPLACE_TEXT
                | a11y_tree::Actions::SET_TEXT_SELECTION;
        }
        platform_a11y::set_string(&mut node.name, "One-time verification code");
        let val = self.state.value();
        platform_a11y::set_string(&mut node.value, &val);
        let caret = self.state.active_slot.min(val.len()) as u32;
        let mut txt = a11y_tree::TextInfo {
            selection: (caret, caret),
            ..Default::default()
        };
        platform_a11y::set_string(&mut txt.content, &val);
        node.text = Some(txt);
    }

    fn handle_action(
        &mut self,
        cx: &mut Cx,
        request: &a11y_tree::ActionRequest,
        _scope: &mut Scope,
    ) -> a11y_tree::ActionResult {
        if !self.enabled {
            return a11y_tree::ActionResult::Disabled;
        }
        match request.action {
            a11y_tree::Actions::FOCUS => {
                cx.set_key_focus(self.area);
                self.area.redraw(cx);
                return a11y_tree::ActionResult::Handled;
            }
            a11y_tree::Actions::SET_TEXT_SELECTION => {
                if let a11y_tree::ActionArg::Range(start, _) = &request.arg {
                    self.user_interacted = true;
                    self.state.set_active_slot(*start as usize);
                    self.area.redraw(cx);
                    return a11y_tree::ActionResult::Handled;
                }
            }
            a11y_tree::Actions::REPLACE_TEXT => {
                if let a11y_tree::ActionArg::Replace(start, end, text) = &request.arg {
                    self.user_interacted = true;
                    let (changed, completed) =
                        self.state
                            .replace_range(*start as usize, *end as usize, text);
                    if changed {
                        let v = self.state.value();
                        cx.widget_action(self.uid, KitInputOtpAction::Changed(v.clone()));
                        if completed {
                            cx.widget_action(self.uid, KitInputOtpAction::Completed(v));
                        }
                    }
                    self.area.redraw(cx);
                    return a11y_tree::ActionResult::Handled;
                }
            }
            a11y_tree::Actions::SET_VALUE => {
                if let a11y_tree::ActionArg::Text(s) = &request.arg {
                    self.user_interacted = true;
                    let prev = self.state.value();
                    self.state.set_value(s);
                    let v = self.state.value();
                    if v != prev {
                        cx.widget_action(self.uid, KitInputOtpAction::Changed(v.clone()));
                        if self.state.is_complete() {
                            cx.widget_action(self.uid, KitInputOtpAction::Completed(v));
                        }
                    }
                    self.area.redraw(cx);
                    return a11y_tree::ActionResult::Handled;
                }
            }
            _ => {}
        }
        a11y_tree::ActionResult::Unhandled
    }

    fn handle_event(&mut self, cx: &mut Cx, event: &Event, _scope: &mut Scope) {
        if !self.visible {
            return;
        }
        if let Event::KeyFocus(kf) = event {
            if kf.focus == self.area || kf.prev == self.area {
                self.area.redraw(cx);
            }
        }
        if !self.enabled {
            return;
        }
        if let Event::TextCopy(tc) = event {
            if !self.area.is_empty() && cx.has_key_focus(self.area) {
                let v = self.state.value();
                if !v.is_empty() {
                    *tc.response.borrow_mut() = Some(v);
                }
            }
        }
        match event.hits(cx, self.area) {
            Hit::FingerHoverIn(_) => cx.set_cursor(MouseCursor::Text),
            Hit::FingerDown(fe) if fe.is_primary_hit() => {
                self.user_interacted = true;
                cx.set_key_focus(self.area);
                let shift = resolved_area_rect(cx, self.area)
                    .map_or(DVec2::default(), |r| r.pos - self.drawn_at);
                let pt = fe.abs - shift;
                if let Some(idx) = self.slot_rects.iter().position(|r| r.contains(pt)) {
                    self.state.set_active_slot(idx);
                } else {
                    self.state.set_active_slot(self.state.len);
                }
                self.area.redraw(cx);
            }
            Hit::TextInput(te) => {
                self.user_interacted = true;
                let (changed, completed) = self.state.insert_text(&te.input, te.replace_last);
                if changed {
                    let v = self.state.value();
                    cx.widget_action(self.uid, KitInputOtpAction::Changed(v.clone()));
                    if completed {
                        cx.widget_action(self.uid, KitInputOtpAction::Completed(v));
                    }
                    self.area.redraw(cx);
                }
            }
            Hit::KeyDown(ke) => match ke.key_code {
                KeyCode::Backspace => {
                    self.user_interacted = true;
                    if self.state.backspace(false) {
                        cx.widget_action(self.uid, KitInputOtpAction::Changed(self.state.value()));
                        self.area.redraw(cx);
                    }
                }
                KeyCode::ArrowLeft => {
                    self.user_interacted = true;
                    self.state.move_left();
                    self.area.redraw(cx);
                }
                KeyCode::ArrowRight => {
                    self.user_interacted = true;
                    self.state.move_right();
                    self.area.redraw(cx);
                }
                _ => {}
            },
            _ => {}
        }
    }

    fn draw_walk(&mut self, cx: &mut Cx2d, _scope: &mut Scope, mut walk: Walk) -> DrawStep {
        if !self.visible {
            return DrawStep::done();
        }
        self.slot_rects.clear();
        let total = self.state.len.max(2);
        let slot_w = 36.0;
        let slot_h = 36.0;
        let tot_w = Self::total_width(total);
        walk.width = Size::Fixed(tot_w);
        walk.height = Size::Fixed(slot_h);

        let focused = self.enabled && !self.area.is_empty() && cx.cx.cx.has_key_focus(self.area);
        let active_idx = self.state.active_slot.min(total - 1);

        cx.begin_turtle(
            walk,
            Layout {
                clip_x: false,
                clip_y: false,
                ..Layout::default()
            },
        );
        let origin = cx.turtle().pos();
        let fill_c = if self.enabled {
            self.slot_bg
        } else {
            self.slot_disabled_bg
        };

        // Pass 1: Draw all inactive connected slots so `-1px` shared inner borders render cleanly.
        for i in 0..total {
            let (rx, rl, rr) = Self::slot_geometry(i, total);
            let rect = Rect {
                pos: dvec2(origin.x + rx, origin.y),
                size: dvec2(slot_w, slot_h),
            };
            self.slot_rects.push(rect);
            if !(focused && i == active_idx) {
                self.draw_slot.fill_color = fill_c;
                self.draw_slot.stroke_color = self.slot_border;
                self.draw_slot.active_stroke = self.slot_active_border;
                self.draw_slot.halo_color = self.slot_halo;
                self.draw_slot.radius_left = rl;
                self.draw_slot.radius_right = rr;
                self.draw_slot.active = 0.0;
                self.draw_slot.draw_abs(cx, rect);
            }
        }

        // Pass 2 (`z-10`): Draw the active focused slot on top so its `1px` ring border & `3px` halo
        // cleanly overlay adjacent shared edges.
        if focused {
            let (rx, rl, rr) = Self::slot_geometry(active_idx, total);
            let rect = Rect {
                pos: dvec2(origin.x + rx, origin.y),
                size: dvec2(slot_w, slot_h),
            };
            self.draw_slot.fill_color = fill_c;
            self.draw_slot.stroke_color = self.slot_border;
            self.draw_slot.active_stroke = self.slot_active_border;
            self.draw_slot.halo_color = self.slot_halo;
            self.draw_slot.radius_left = rl;
            self.draw_slot.radius_right = rr;
            self.draw_slot.active = 1.0;
            self.draw_slot.draw_abs(cx, rect);
        }

        // Pass 3: Group separator dash (`–`) + centered digits / active caret.
        if total >= 4 {
            let mid = total / 2;
            let sep_x0 = ((mid - 1) as f64) * 35.0 + slot_w;
            self.draw_sep.color = if self.enabled {
                self.fg_color
            } else {
                self.muted_color
            };
            self.draw_sep.draw_abs(
                cx,
                Rect {
                    pos: dvec2(origin.x + sep_x0 + 8.0, origin.y + (slot_h - 1.5) * 0.5),
                    size: dvec2(8.0, 1.5),
                },
            );
        }

        for i in 0..total {
            let rect = self.slot_rects[i];
            if let Some(ch) = self.state.slots().get(i).copied().flatten() {
                let mut buf = [0u8; 4];
                let s = ch.encode_utf8(&mut buf);
                self.draw_text.color = if self.enabled {
                    self.fg_color
                } else {
                    self.muted_color
                };
                let laid = self
                    .draw_text
                    .layout(cx, 0.0, 0.0, None, false, Align::default(), s);
                let tw = (laid.size_in_lpxs.width * self.draw_text.font_scale) as f64;
                let th = (laid.size_in_lpxs.height * self.draw_text.font_scale) as f64;
                self.draw_text.draw_walk_laidout(
                    cx,
                    Walk {
                        abs_pos: Some(dvec2(
                            rect.pos.x + (slot_w - tw) * 0.5,
                            rect.pos.y + (slot_h - th) * 0.5,
                        )),
                        ..Walk::fit()
                    },
                    &laid,
                );
            } else if focused && i == active_idx {
                self.draw_caret.color = self.fg_color;
                self.draw_caret.draw_abs(
                    cx,
                    Rect {
                        pos: dvec2(
                            rect.pos.x + (slot_w - 1.25) * 0.5,
                            rect.pos.y + (slot_h - 16.0) * 0.5,
                        ),
                        size: dvec2(1.25, 16.0),
                    },
                );
            }
        }

        cx.end_turtle_with_area(&mut self.area);
        self.drawn_at = self.area.rect(cx).pos;
        if self.enabled {
            navigation::register_text_editor_area(cx.cx.cx, self.area);
            cx.add_nav_stop(self.area, NavRole::TextInput, Inset::default());
        }
        DrawStep::done()
    }
}

impl KitInputOtpRef {
    pub fn set_value(&self, cx: &mut Cx, value: &str) {
        if let Some(mut inner) = self.borrow_mut() {
            inner.set_value(cx, value);
        }
    }

    pub fn value(&self) -> String {
        self.borrow()
            .map_or_else(String::new, |inner| inner.value())
    }

    pub fn changed(&self, actions: &Actions) -> Option<String> {
        actions
            .filter_widget_actions_cast::<KitInputOtpAction>(self.widget_uid())
            .find_map(|a| match a {
                KitInputOtpAction::Changed(v) => Some(v),
                _ => None,
            })
    }

    pub fn completed(&self, actions: &Actions) -> Option<String> {
        actions
            .filter_widget_actions_cast::<KitInputOtpAction>(self.widget_uid())
            .find_map(|a| match a {
                KitInputOtpAction::Completed(v) => Some(v),
                _ => None,
            })
    }
}

// ----------------------------------------------------------------------------
// 7. KitNativeSelect
// ----------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NativeSelectOption {
    pub id: String,
    pub label: String,
    pub group: String,
    pub enabled: bool,
}

#[derive(Script, Widget)]
pub struct KitNativeSelect {
    #[uid]
    uid: WidgetUid,
    #[source]
    source: ScriptObjectRef,
    #[walk]
    walk: Walk,
    #[layout]
    layout: Layout,
    #[live(true)]
    #[visible]
    visible: bool,
    #[live(true)]
    enabled: bool,
    #[live(false)]
    invalid: bool,
    #[live]
    fg_color: Vec4,
    #[live]
    muted_color: Vec4,
    #[live]
    row_hover_bg: Vec4,
    #[live]
    #[redraw]
    draw_chrome: DrawKitInputChrome,
    #[live]
    draw_backdrop: DrawQuad,
    #[live]
    draw_popup: DrawKitNativeSelectPopup,
    #[live]
    draw_row: DrawKitEuclideanBox,
    #[live]
    draw_chevron: DrawSvg,
    #[live]
    draw_check: DrawSvg,
    #[live]
    draw_text: DrawText,
    #[live]
    draw_group_text: DrawText,

    #[rust]
    popup_list: Option<DrawList2d>,
    #[rust]
    seeded: bool,
    #[rust]
    runtime_visible: bool,
    #[rust]
    runtime_enabled: bool,
    #[rust]
    runtime_invalid: bool,
    #[rust]
    options: Vec<NativeSelectOption>,
    #[rust]
    selected_id: String,
    #[rust]
    focus_visible: bool,
    #[rust]
    is_open: bool,
    #[rust]
    locked: bool,
    #[rust]
    highlighted_idx: Option<usize>,
    #[rust]
    anchor_rect: Rect,
    #[rust]
    popup_rect: Rect,
    #[rust]
    option_rects: Vec<(usize, Rect)>,
    #[rust]
    track_next_frame: NextFrame,
}

impl ScriptHook for KitNativeSelect {
    fn on_after_new(&mut self, vm: &mut ScriptVm) {
        self.popup_list = Some(DrawList2d::script_new(vm));
    }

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
            self.runtime_enabled = self.enabled;
            self.runtime_invalid = self.invalid;
            self.options = vec![
                NativeSelectOption {
                    id: "todo".into(),
                    label: "Backlog · Todo".into(),
                    group: "Status".into(),
                    enabled: true,
                },
                NativeSelectOption {
                    id: "in-progress".into(),
                    label: "Active · In Progress".into(),
                    group: "Status".into(),
                    enabled: true,
                },
                NativeSelectOption {
                    id: "done".into(),
                    label: "Shipped · Done".into(),
                    group: "Status".into(),
                    enabled: true,
                },
                NativeSelectOption {
                    id: "archived".into(),
                    label: "Legacy · Archived (Locked)".into(),
                    group: "Archive".into(),
                    enabled: false,
                },
            ];
            self.selected_id = "in-progress".into();
        } else if apply.is_reload() {
            self.visible = self.runtime_visible;
            self.enabled = self.runtime_enabled;
            self.invalid = self.runtime_invalid;
        } else {
            self.runtime_visible = self.visible;
            self.runtime_enabled = self.enabled;
            self.runtime_invalid = self.invalid;
        }
    }
}

impl KitNativeSelect {
    pub fn set_options(&mut self, cx: &mut Cx, options: Vec<NativeSelectOption>) {
        self.options = options;
        if !self.options.iter().any(|o| o.id == self.selected_id) {
            self.selected_id = self
                .options
                .iter()
                .find(|o| o.enabled)
                .map_or_else(String::new, |o| o.id.clone());
        }
        self.draw_chrome.redraw(cx);
        if let Some(dl) = &self.popup_list {
            dl.redraw(cx);
        }
    }

    /// Zero-echo programmatic selection setter (rejects disabled IDs).
    pub fn set_selected_id(&mut self, cx: &mut Cx, id: &str) -> bool {
        if self.options.iter().any(|o| o.id == id && o.enabled) {
            self.selected_id = id.to_owned();
            self.draw_chrome.redraw(cx);
            if let Some(dl) = &self.popup_list {
                dl.redraw(cx);
            }
            true
        } else {
            false
        }
    }

    pub fn selected_id(&self) -> &str {
        &self.selected_id
    }

    pub fn is_open(&self) -> bool {
        self.is_open
    }

    fn ordered_groups(&self) -> Vec<(String, Vec<usize>)> {
        let mut groups: Vec<(String, Vec<usize>)> = Vec::new();
        for (idx, opt) in self.options.iter().enumerate() {
            if let Some(slot) = groups.iter_mut().find(|(g, _)| *g == opt.group) {
                slot.1.push(idx);
            } else {
                groups.push((opt.group.clone(), vec![idx]));
            }
        }
        groups
    }

    fn estimate_popup_height(&self) -> f64 {
        let groups = self.ordered_groups();
        let mut h = 8.0;
        for (g, idxs) in &groups {
            if !g.trim().is_empty() {
                h += 22.0;
            }
            h += (idxs.len() as f64) * 28.0;
        }
        h.max(36.0)
    }

    pub fn open_popup(&mut self, cx: &mut Cx, from_keyboard: bool) {
        if !self.enabled || !self.visible || self.options.is_empty() {
            return;
        }
        if self.is_open {
            return;
        }
        self.is_open = true;
        self.focus_visible = from_keyboard;
        self.highlighted_idx = self
            .options
            .iter()
            .position(|o| o.id == self.selected_id && o.enabled)
            .or_else(|| self.options.iter().position(|o| o.enabled));
        self.anchor_rect = resolved_area_rect(cx, self.draw_chrome.area())
            .unwrap_or_else(|| self.draw_chrome.area().rect(cx));
        self.track_next_frame = cx.new_next_frame();
        self.draw_chrome.redraw(cx);
        if let Some(dl) = &self.popup_list {
            dl.redraw(cx);
        }
    }

    pub fn close_popup(&mut self, cx: &mut Cx) {
        if !self.is_open {
            if std::mem::take(&mut self.locked) {
                cx.sweep_unlock(self.draw_backdrop.area());
            }
            return;
        }
        self.is_open = false;
        self.highlighted_idx = None;
        self.option_rects.clear();
        if std::mem::take(&mut self.locked) {
            cx.sweep_unlock(self.draw_backdrop.area());
        }
        self.draw_chrome.redraw(cx);
        if let Some(dl) = &self.popup_list {
            dl.redraw(cx);
        }
    }

    fn commit_option(&mut self, cx: &mut Cx, idx: usize) {
        let Some(opt) = self.options.get(idx) else {
            return;
        };
        if !opt.enabled {
            return;
        }
        let next_id = opt.id.clone();
        let changed = next_id != self.selected_id;
        self.selected_id = next_id.clone();
        self.close_popup(cx);
        if changed {
            cx.widget_action(self.uid, KitNativeSelectAction::Changed(next_id));
        }
    }

    fn move_highlight(&mut self, cx: &mut Cx, delta: isize) {
        let enabled: Vec<usize> = self
            .options
            .iter()
            .enumerate()
            .filter_map(|(i, o)| o.enabled.then_some(i))
            .collect();
        if enabled.is_empty() {
            return;
        }
        let cur = self
            .highlighted_idx
            .and_then(|idx| enabled.iter().position(|&e| e == idx))
            .unwrap_or(0);
        let next = enabled[(cur as isize + delta).rem_euclid(enabled.len() as isize) as usize];
        self.highlighted_idx = Some(next);
        if let Some(dl) = &self.popup_list {
            dl.redraw(cx);
        }
    }

    fn cycle(&mut self, cx: &mut Cx, delta: isize) {
        let enabled: Vec<usize> = self
            .options
            .iter()
            .enumerate()
            .filter_map(|(i, o)| o.enabled.then_some(i))
            .collect();
        if enabled.is_empty() {
            return;
        }
        let cur = self
            .options
            .iter()
            .position(|o| o.id == self.selected_id)
            .and_then(|idx| enabled.iter().position(|&e| e == idx))
            .unwrap_or(0);
        let next_idx = enabled[(cur as isize + delta).rem_euclid(enabled.len() as isize) as usize];
        let next_id = self.options[next_idx].id.clone();
        if next_id != self.selected_id {
            self.selected_id = next_id.clone();
            cx.widget_action(self.uid, KitNativeSelectAction::Changed(next_id));
            self.draw_chrome.redraw(cx);
        }
    }
}

impl Widget for KitNativeSelect {
    fn semantics(&self, _cx: &Cx, node: &mut a11y_tree::Node) {
        node.role = a11y_tree::Role::ComboBox;
        node.states
            .set(a11y_tree::States::FOCUSABLE, self.enabled && self.visible);
        node.states.set(a11y_tree::States::DISABLED, !self.enabled);
        node.states.set(a11y_tree::States::INVALID, self.invalid);
        node.states.set(a11y_tree::States::HIDDEN, !self.visible);
        node.states.insert(a11y_tree::States::HAS_POPUP);
        node.states.set(a11y_tree::States::EXPANDED, self.is_open);
        node.states.set(a11y_tree::States::COLLAPSED, !self.is_open);
        if self.enabled {
            node.actions =
                a11y_tree::Actions::PRESS | a11y_tree::Actions::EXPAND | a11y_tree::Actions::FOCUS;
        }
        let lbl = self
            .options
            .iter()
            .find(|o| o.id == self.selected_id)
            .map_or("", |o| o.label.as_str());
        platform_a11y::set_string(&mut node.name, "Native select");
        platform_a11y::set_string(&mut node.value, lbl);
    }

    fn handle_action(
        &mut self,
        cx: &mut Cx,
        request: &a11y_tree::ActionRequest,
        _scope: &mut Scope,
    ) -> a11y_tree::ActionResult {
        if !self.enabled {
            return a11y_tree::ActionResult::Disabled;
        }
        match request.action {
            a11y_tree::Actions::FOCUS => {
                cx.set_key_focus(self.draw_chrome.area());
                self.draw_chrome.redraw(cx);
                return a11y_tree::ActionResult::Handled;
            }
            a11y_tree::Actions::PRESS | a11y_tree::Actions::EXPAND => {
                if self.is_open {
                    self.close_popup(cx);
                } else {
                    self.open_popup(cx, true);
                }
                return a11y_tree::ActionResult::Handled;
            }
            _ => {}
        }
        a11y_tree::ActionResult::Unhandled
    }

    fn handle_event(&mut self, cx: &mut Cx, event: &Event, _scope: &mut Scope) {
        if !self.visible || !self.enabled {
            if self.is_open || self.locked {
                self.close_popup(cx);
            }
            return;
        }
        if let Event::KeyFocus(kf) = event {
            let area = self.draw_chrome.area();
            if kf.focus == area || kf.prev == area {
                self.focus_visible = kf.focus == area && navigation::is_keyboard_modality(cx);
                self.draw_chrome.redraw(cx);
            }
        }
        if self.track_next_frame.is_event(event).is_some() && self.is_open {
            if let Some(real_anchor) = resolved_area_rect(cx, self.draw_chrome.area()) {
                if (real_anchor.pos - self.anchor_rect.pos).length() > 0.5
                    || (real_anchor.size - self.anchor_rect.size).length() > 0.5
                {
                    self.anchor_rect = real_anchor;
                    if let Some(dl) = &self.popup_list {
                        dl.redraw(cx);
                    }
                }
            }
        }

        if self.is_open {
            let bd = self.draw_backdrop.area();
            if !self.locked && !bd.is_empty() {
                cx.sweep_lock(bd);
                self.locked = true;
            }
            if matches!(event, Event::WindowLostFocus(_)) {
                self.close_popup(cx);
                return;
            }
            if let Event::KeyDown(ke) = event {
                match ke.key_code {
                    KeyCode::Escape | KeyCode::Tab => {
                        self.close_popup(cx);
                        return;
                    }
                    KeyCode::ArrowDown => {
                        self.move_highlight(cx, 1);
                        return;
                    }
                    KeyCode::ArrowUp => {
                        self.move_highlight(cx, -1);
                        return;
                    }
                    KeyCode::ReturnKey | KeyCode::Space if !ke.is_repeat => {
                        if let Some(idx) = self.highlighted_idx {
                            self.commit_option(cx, idx);
                        } else {
                            self.close_popup(cx);
                        }
                        return;
                    }
                    _ => {}
                }
            }
            match event.hits_with_sweep_area(cx, bd, bd) {
                Hit::FingerHoverIn(fh) | Hit::FingerHoverOver(fh) => {
                    let next = self.option_rects.iter().find_map(|&(opt_idx, rr)| {
                        (rr.contains(fh.abs)
                            && self.options.get(opt_idx).is_some_and(|o| o.enabled))
                        .then_some(opt_idx)
                    });
                    if next.is_some() {
                        cx.set_cursor(MouseCursor::Hand);
                    }
                    if self.highlighted_idx != next {
                        self.highlighted_idx = next;
                        if let Some(dl) = &self.popup_list {
                            dl.redraw(cx);
                        }
                    }
                }
                Hit::FingerDown(fe) if fe.is_primary_hit() => {
                    if !self.popup_rect.contains(fe.abs) {
                        self.close_popup(cx);
                    }
                }
                Hit::FingerUp(fe) if fe.is_primary_hit() && !fe.cancelled => {
                    if let Some(&(opt_idx, _)) = self.option_rects.iter().find(|&&(i, rr)| {
                        rr.contains(fe.abs) && self.options.get(i).is_some_and(|o| o.enabled)
                    }) {
                        self.commit_option(cx, opt_idx);
                    }
                }
                _ => {}
            }
            return;
        }

        match event.hits(cx, self.draw_chrome.area()) {
            Hit::FingerHoverIn(_) => cx.set_cursor(MouseCursor::Hand),
            Hit::FingerDown(fe) if fe.is_primary_hit() => {
                self.focus_visible = false;
                cx.set_key_focus(self.draw_chrome.area());
            }
            Hit::FingerUp(fe) if fe.is_primary_hit() && fe.is_over => {
                self.open_popup(cx, false);
            }
            Hit::KeyDown(ke) => match ke.key_code {
                KeyCode::Space | KeyCode::ReturnKey if !ke.is_repeat => {
                    self.open_popup(cx, true);
                }
                KeyCode::ArrowDown if !ke.is_repeat => {
                    self.cycle(cx, 1);
                }
                KeyCode::ArrowUp if !ke.is_repeat => {
                    self.cycle(cx, -1);
                }
                _ => {}
            },
            _ => {}
        }
    }

    fn draw_walk(&mut self, cx: &mut Cx2d, _scope: &mut Scope, walk: Walk) -> DrawStep {
        if !self.visible {
            return DrawStep::done();
        }
        let focused = self.focus_visible
            && self.enabled
            && !self.is_open
            && !self.draw_chrome.area().is_empty()
            && cx.cx.cx.has_key_focus(self.draw_chrome.area());
        self.draw_chrome.focus = if focused { 1.0 } else { 0.0 };
        self.draw_chrome.disabled = if self.enabled { 0.0 } else { 1.0 };
        self.draw_chrome.invalid = if self.invalid { 1.0 } else { 0.0 };
        self.draw_chrome.begin(
            cx,
            walk,
            Layout {
                flow: Flow::right(),
                align: Align::default(),
                padding: Inset {
                    left: 12.0,
                    right: 10.0,
                    top: 0.0,
                    bottom: 0.0,
                },
                clip_x: false,
                clip_y: false,
                ..Layout::default()
            },
        );
        let r_w = cx.turtle().inner_width().max(60.0);
        let r_h = cx.turtle().inner_height().max(24.0);
        let p = cx.turtle().pos();
        let lbl = self
            .options
            .iter()
            .find(|o| o.id == self.selected_id)
            .map_or("Select option", |o| o.label.as_str());
        self.draw_text.color = if self.enabled {
            self.fg_color
        } else {
            self.muted_color
        };
        let laid = self.draw_text.layout(
            cx,
            0.0,
            0.0,
            Some((r_w - 24.0).max(24.0) as f32),
            false,
            Align::default(),
            lbl,
        );
        let th = (laid.size_in_lpxs.height * self.draw_text.font_scale) as f64;
        self.draw_text.draw_walk_laidout(
            cx,
            Walk {
                abs_pos: Some(dvec2(p.x, p.y + (r_h - th) * 0.5)),
                ..Walk::fit()
            },
            &laid,
        );
        self.draw_chevron.draw_abs(
            cx,
            Rect {
                pos: dvec2(p.x + r_w - 15.0, p.y + (r_h - 15.0) * 0.5),
                size: dvec2(15.0, 15.0),
            },
        );
        self.draw_chrome.end(cx);
        if self.enabled {
            cx.add_nav_stop(self.draw_chrome.area(), NavRole::DropDown, Inset::default());
        }

        if let Some(mut popup_list) = self.popup_list.take() {
            let pass_size = {
                let s = cx.current_pass_size();
                if s.x > 0.0 && s.y > 0.0 {
                    s
                } else {
                    dvec2(800.0, 600.0)
                }
            };
            if cx.has_overlay() {
                popup_list.begin_popup_overlay(cx);
            } else {
                popup_list.begin_always(cx);
            }
            cx.begin_root_turtle(pass_size, Layout::default());

            if self.is_open {
                self.draw_backdrop.draw_abs(
                    cx,
                    Rect {
                        pos: dvec2(0.0, 0.0),
                        size: pass_size,
                    },
                );
                let anchor = self.anchor_rect;
                let pop_w = anchor.size.x.max(210.0);
                let pop_h = self.estimate_popup_height();
                let placed = place_anchored_overlay(
                    anchor,
                    dvec2(pop_w, pop_h),
                    pass_size,
                    8.0,
                    4.0,
                    Placement::new(Side::Bottom, PlaceAlign::Start),
                    false,
                );
                self.popup_rect = placed.rect;
                self.draw_popup.draw_abs(cx, self.popup_rect);

                self.option_rects.clear();
                let groups = self.ordered_groups();
                let mut y = self.popup_rect.pos.y + 4.0;
                let rx = self.popup_rect.pos.x + 4.0;
                let rw = pop_w - 8.0;

                for (group_name, idxs) in groups {
                    if !group_name.trim().is_empty() {
                        let gl = self.draw_group_text.layout(
                            cx,
                            0.0,
                            0.0,
                            None,
                            false,
                            Align::default(),
                            &group_name,
                        );
                        let gth = (gl.size_in_lpxs.height * self.draw_group_text.font_scale) as f64;
                        self.draw_group_text.draw_walk_laidout(
                            cx,
                            Walk {
                                abs_pos: Some(dvec2(rx + 8.0, y + (22.0 - gth) * 0.5)),
                                ..Walk::fit()
                            },
                            &gl,
                        );
                        y += 22.0;
                    }
                    for opt_idx in idxs {
                        let opt = &self.options[opt_idx];
                        let rr = Rect {
                            pos: dvec2(rx, y),
                            size: dvec2(rw, 28.0),
                        };
                        let is_hl = self.highlighted_idx == Some(opt_idx) && opt.enabled;
                        self.draw_row.color = if is_hl {
                            self.row_hover_bg
                        } else {
                            vec4(0.0, 0.0, 0.0, 0.0)
                        };
                        self.draw_row.draw_abs(cx, rr);

                        self.draw_text.color = if opt.enabled {
                            self.fg_color
                        } else {
                            Vec4f {
                                w: self.muted_color.w * 0.55,
                                ..self.muted_color
                            }
                        };
                        let ol = self.draw_text.layout(
                            cx,
                            0.0,
                            0.0,
                            Some((rw - 36.0).max(32.0) as f32),
                            false,
                            Align::default(),
                            &opt.label,
                        );
                        let oth = (ol.size_in_lpxs.height * self.draw_text.font_scale) as f64;
                        self.draw_text.draw_walk_laidout(
                            cx,
                            Walk {
                                abs_pos: Some(dvec2(rx + 8.0, y + (28.0 - oth) * 0.5)),
                                ..Walk::fit()
                            },
                            &ol,
                        );

                        if opt.id == self.selected_id {
                            self.draw_check.draw_abs(
                                cx,
                                Rect {
                                    pos: dvec2(rx + rw - 21.0, y + 7.0),
                                    size: dvec2(14.0, 14.0),
                                },
                            );
                        }
                        self.option_rects.push((opt_idx, rr));
                        y += 28.0;
                    }
                }
                if !self.locked && !self.draw_backdrop.area().is_empty() {
                    cx.cx.cx.sweep_lock(self.draw_backdrop.area());
                    self.locked = true;
                }
            } else if std::mem::take(&mut self.locked) {
                cx.cx.cx.sweep_unlock(self.draw_backdrop.area());
            }

            cx.end_pass_sized_turtle();
            popup_list.end(cx);
            self.popup_list = Some(popup_list);
        }
        DrawStep::done()
    }
}

impl KitNativeSelectRef {
    pub fn set_selected_id(&self, cx: &mut Cx, id: &str) -> bool {
        self.borrow_mut()
            .is_some_and(|mut inner| inner.set_selected_id(cx, id))
    }

    pub fn close_popup(&self, cx: &mut Cx) {
        if let Some(mut inner) = self.borrow_mut() {
            inner.close_popup(cx);
        }
    }

    pub fn changed(&self, actions: &Actions) -> Option<String> {
        if let Some(item) = actions.find_widget_action(self.widget_uid()) {
            if let KitNativeSelectAction::Changed(id) = item.cast() {
                return Some(id);
            }
        }
        None
    }
}

// ----------------------------------------------------------------------------
// 8. KitQuestionnaire
// ----------------------------------------------------------------------------

#[derive(Script, Widget)]
pub struct KitQuestionnaire {
    #[source]
    source: ScriptObjectRef,
    #[deref]
    view: View,
    #[live]
    draw_bg: DrawKitEuclideanBox,

    #[rust]
    seeded: bool,
    #[rust]
    runtime_visible: bool,
    #[rust]
    state: Option<QuestionnaireState>,
    #[rust]
    error_msg: String,
}

impl ScriptHook for KitQuestionnaire {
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
            self.runtime_visible = self.view.visible;
            self.state = Some(QuestionnaireState::new(vec![
                QuestionnaireStepSpec {
                    id: "target".into(),
                    prompt: "Which target platform are you shipping first?".into(),
                    description:
                        "Choose one primary runtime to preconfigure your Makepad workspace.".into(),
                    kind: QuestionnaireKind::SingleChoice(vec![
                        "Native Desktop (Metal / Vulkan / DX11)".into(),
                        "WebAssembly + WebGL2 (GitHub Pages)".into(),
                        "Dual Native + WebGL2 Monorepo".into(),
                    ]),
                    skippable: false,
                },
                QuestionnaireStepSpec {
                    id: "families".into(),
                    prompt: "Which optional component families do you need?".into(),
                    description: "Select one or more Cargo features to enable.".into(),
                    kind: QuestionnaireKind::MultiChoice(vec![
                        "forms & pickers (Validation, OTP, Calendar)".into(),
                        "overlays & feedback (Popover, Toast, Spinner)".into(),
                        "workbench & data (Tabs, 10k DataGrid, Chart)".into(),
                    ]),
                    skippable: true,
                },
                QuestionnaireStepSpec {
                    id: "notes".into(),
                    prompt: "Any custom theme or accessibility requirements?".into(),
                    description: "Freeform CJK / Latin notes (supports IME preedit safely).".into(),
                    kind: QuestionnaireKind::Freeform {
                        placeholder: "e.g. Enforce reduced_motion and strict 99.5% Base parity..."
                            .into(),
                    },
                    skippable: true,
                },
            ]));
        } else if is_reload {
            self.view.visible = self.runtime_visible;
        } else {
            self.runtime_visible = self.view.visible;
        }
        self.sync_ui(vm.cx_mut());
    }
}

impl KitQuestionnaire {
    fn opt_id(idx: usize) -> &'static [LiveId] {
        match idx {
            0 => ids!(q_opt_0),
            1 => ids!(q_opt_1),
            2 => ids!(q_opt_2),
            _ => ids!(q_opt_3),
        }
    }

    fn sync_ui(&mut self, cx: &mut Cx) {
        let Some(st) = &self.state else {
            return;
        };
        if st.is_completed() {
            self.view
                .label(cx, ids!(q_step_badge))
                .set_text(cx, "Completed");
            self.view
                .label(cx, ids!(q_kind_badge))
                .set_text(cx, "Summary");
            self.view
                .label(cx, ids!(q_prompt))
                .set_text(cx, "Questionnaire submitted");
            self.view
                .label(cx, ids!(q_desc))
                .set_text(cx, &st.summary());
            self.view.view(cx, ids!(q_options)).set_visible(cx, false);
            self.view
                .view(cx, ids!(q_freeform_wrap))
                .set_visible(cx, false);
            self.view.label(cx, ids!(q_error)).set_visible(cx, false);
            self.view.button(cx, ids!(q_back_btn)).set_text(cx, "Edit");
            self.view
                .button(cx, ids!(q_skip_btn))
                .set_visible(cx, false);
            self.view
                .button(cx, ids!(q_next_btn))
                .set_text(cx, "Start Over");
            return;
        }
        let total = st.steps().len().max(1);
        let idx = st.current_index();
        self.view
            .label(cx, ids!(q_step_badge))
            .set_text(cx, &format!("Step {} of {total}", idx + 1));
        let Some(step) = st.current_step() else {
            return;
        };
        let ans = st.current_answer().cloned().unwrap_or_default();
        self.view
            .label(cx, ids!(q_prompt))
            .set_text(cx, &step.prompt);
        self.view
            .label(cx, ids!(q_desc))
            .set_text(cx, &step.description);

        match &step.kind {
            QuestionnaireKind::SingleChoice(opts) | QuestionnaireKind::MultiChoice(opts) => {
                let multi = matches!(step.kind, QuestionnaireKind::MultiChoice(_));
                self.view.label(cx, ids!(q_kind_badge)).set_text(
                    cx,
                    if multi {
                        "Multiple choice"
                    } else {
                        "Single choice"
                    },
                );
                self.view.view(cx, ids!(q_options)).set_visible(cx, true);
                self.view
                    .view(cx, ids!(q_freeform_wrap))
                    .set_visible(cx, false);
                for slot in 0..4 {
                    let btn = self.view.button(cx, Self::opt_id(slot));
                    if let Some(label) = opts.get(slot) {
                        btn.set_visible(cx, true);
                        let mark = if ans.selected.contains(&slot) {
                            if multi {
                                "[ ✓ ]  "
                            } else {
                                "( • )  "
                            }
                        } else if multi {
                            "[   ]  "
                        } else {
                            "(   )  "
                        };
                        btn.set_text(cx, &format!("{mark}{label}"));
                    } else {
                        btn.set_visible(cx, false);
                    }
                }
            }
            QuestionnaireKind::Freeform { placeholder } => {
                self.view
                    .label(cx, ids!(q_kind_badge))
                    .set_text(cx, "Freeform");
                self.view.view(cx, ids!(q_options)).set_visible(cx, false);
                self.view
                    .view(cx, ids!(q_freeform_wrap))
                    .set_visible(cx, true);
                let inp = self.view.kit_text_input(cx, ids!(q_freeform));
                inp.set_empty_text(cx, placeholder);
                inp.set_text(cx, &ans.freeform);
            }
        }

        let err_lbl = self.view.label(cx, ids!(q_error));
        let has_err = !self.error_msg.is_empty();
        err_lbl.set_visible(cx, has_err);
        if has_err {
            err_lbl.set_text(cx, &self.error_msg);
        }

        let back = self.view.button(cx, ids!(q_back_btn));
        back.set_text(cx, "Back");
        back.set_enabled(cx, idx > 0);
        self.view
            .button(cx, ids!(q_skip_btn))
            .set_visible(cx, step.skippable);
        self.view.button(cx, ids!(q_next_btn)).set_text(
            cx,
            if idx + 1 >= total {
                "Submit"
            } else {
                "Continue"
            },
        );
    }
}

impl Widget for KitQuestionnaire {
    fn is_interactive(&self) -> bool {
        false
    }

    fn handle_event(&mut self, cx: &mut Cx, event: &Event, scope: &mut Scope) {
        if !self.view.visible {
            return;
        }
        let sub = cx.capture_actions(|cx| {
            self.view.handle_event(cx, event, scope);
        });
        let Some(mut st) = self.state.take() else {
            return;
        };
        let mut dirty = false;
        let uid = self.widget_uid();

        let inp = self.view.kit_text_input(cx, ids!(q_freeform));
        if let Some(txt) = inp.changed(&sub) {
            st.set_freeform(txt);
            self.error_msg.clear();
        }

        for slot in 0..4 {
            if self.view.button(cx, Self::opt_id(slot)).clicked(&sub) && st.select_option(slot) {
                self.error_msg.clear();
                dirty = true;
            }
        }
        if self.view.button(cx, ids!(q_back_btn)).clicked(&sub) && st.back() {
            self.error_msg.clear();
            cx.widget_action(uid, KitQuestionnaireAction::StepChanged(st.current_index()));
            dirty = true;
        }
        if self.view.button(cx, ids!(q_skip_btn)).clicked(&sub) && st.skip() {
            self.error_msg.clear();
            if st.is_completed() {
                cx.widget_action(uid, KitQuestionnaireAction::Completed(st.summary()));
            } else {
                cx.widget_action(uid, KitQuestionnaireAction::StepChanged(st.current_index()));
            }
            dirty = true;
        }
        if self.view.button(cx, ids!(q_next_btn)).clicked(&sub) {
            if st.is_completed() {
                st.reset();
                self.error_msg.clear();
                cx.widget_action(uid, KitQuestionnaireAction::Reset);
                dirty = true;
            } else {
                match st.advance() {
                    Ok(true) => {
                        self.error_msg.clear();
                        cx.widget_action(uid, KitQuestionnaireAction::Completed(st.summary()));
                        dirty = true;
                    }
                    Ok(false) => {
                        self.error_msg.clear();
                        cx.widget_action(
                            uid,
                            KitQuestionnaireAction::StepChanged(st.current_index()),
                        );
                        dirty = true;
                    }
                    Err(msg) => {
                        self.error_msg = msg.to_owned();
                        dirty = true;
                    }
                }
            }
        }
        self.state = Some(st);
        if dirty {
            self.sync_ui(cx);
            self.view.redraw(cx);
        }
    }

    fn draw_walk(&mut self, cx: &mut Cx2d, scope: &mut Scope, walk: Walk) -> DrawStep {
        if !self.view.visible {
            return DrawStep::done();
        }
        self.draw_bg.begin(cx, walk, Layout::default());
        let _ = self.view.draw_walk(cx, scope, Walk::fill_fit());
        self.draw_bg.end(cx);
        DrawStep::done()
    }
}

impl KitQuestionnaireRef {
    pub fn completed(&self, actions: &Actions) -> Option<String> {
        if let Some(item) = actions.find_widget_action(self.widget_uid()) {
            if let KitQuestionnaireAction::Completed(s) = item.cast() {
                return Some(s);
            }
        }
        None
    }
}
