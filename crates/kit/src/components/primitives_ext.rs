//! Resident `shadcn/ui Base` foundation, layout, and display primitives:
//! - `KitCard` (`KitCard`, `KitCardSm`, `KitCardHeader`, `KitCardTitle`, `KitCardDescription`,
//!   `KitCardContent`, `KitCardFooter`)
//! - `KitKbd` & `KitKbdGroup`
//! - `KitTypography` (`KitTypoH1`..`KitTypoH4`, `KitTypoP`, `KitTypoLead`, `KitTypoLarge`,
//!   `KitTypoSmall`, `KitTypoMuted`, `KitTypoBlockquote`, `KitTypoInlineCode`, `KitTypography`)
//! - `KitAspectRatio`
//! - `KitItem` (`KitItem`, `KitItemOutline`, `KitItemMuted`, `KitItemSm`)
//! - `KitButtonGroup` (`KitButtonGroup`, `KitButtonGroupVertical`)
//! - `KitScrollArea` (`KitScrollArea`, `KitScrollAreaHorizontal`, `KitScrollAreaBoth`)
//! - `KitDirection` (`LTR` / `RTL` mirrored horizontal layout container)

use crate::{
    components::code_block::DrawKitEuclideanBox,
    makepad_widgets::{makepad_platform::a11y as platform_a11y, *},
    navigation,
};

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum KitItemAction {
    #[default]
    None,
    Clicked,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum KitButtonGroupAction {
    #[default]
    None,
    Clicked(String),
}

script_mod! {
    use mod.prelude.widgets_internal.*
    use mod.widgets.*
    let p = mod.kit.palette

    // ========================================================================
    // 1. Card (`KitCard` & sub-slots)
    // ========================================================================
    mod.kit.KitCard = mod.kit.KitEuclideanView{
        width: Fill
        height: Fit
        clip_x: false
        clip_y: false
        flow: Down
        draw_bg +: {
            color: p.card
            border_color: p.card_stroke
            border_size: 1.0
            border_radius: 14.0
            top_stage_mode: 0.0
        }
    }

    mod.kit.KitCardSm = mod.kit.KitCard{
        draw_bg +: { border_radius: 12.0 }
    }

    mod.kit.KitCardHeader = View{
        width: Fill
        height: Fit
        clip_x: false
        clip_y: false
        flow: Down
        padding: Inset{ top: 20.0, bottom: 10.0, left: 20.0, right: 20.0 }
        spacing: 4.0
    }

    mod.kit.KitCardTitle = Label{
        width: Fill
        padding: 0
        draw_selection +: { color: p.selection }
        draw_text +: {
            color: p.foreground
            text_style: mod.kit.semibold{
                font_size: 12.0
                line_spacing: 1.25
            }
        }
    }

    mod.kit.KitCardDescription = Label{
        width: Fill
        padding: 0
        draw_selection +: { color: p.selection }
        draw_text +: {
            color: p.muted
            text_style: mod.kit.regular{
                font_size: 10.25
                line_spacing: 1.35
            }
        }
    }

    mod.kit.KitCardContent = View{
        width: Fill
        height: Fit
        clip_x: false
        clip_y: false
        flow: Down
        padding: Inset{ top: 4.0, bottom: 20.0, left: 20.0, right: 20.0 }
        spacing: 12.0
    }

    mod.kit.KitCardFooter = View{
        width: Fill
        height: Fit
        clip_x: false
        clip_y: false
        flow: Right
        align: Align{ y: 0.5 }
        padding: Inset{ top: 14.0, bottom: 14.0, left: 20.0, right: 20.0 }
        spacing: 8.0
    }

    // ========================================================================
    // 2. Kbd (`KitKbd` & `KitKbdGroup`)
    // ========================================================================
    mod.kit.KitKbdBase = #(KitKbd::register_widget(vm))
    mod.kit.KitKbd = set_type_default() do mod.kit.KitKbdBase{
        width: Fit
        height: 20.0
        clip_x: false
        clip_y: false
        align: Center
        padding: Inset{ left: 6.0, right: 6.0, top: 0.0, bottom: 0.0 }
        text: "⌘K"
        draw_bg +: {
            color: p.secondary
            border_color: p.border
            border_size: 1.0
            border_radius: 5.0
            top_stage_mode: 0.0
        }
        draw_selection +: {
            draw_call_group: @selection
            color: p.selection
        }
        draw_text +: {
            color: p.muted
            text_style: mod.kit.medium{
                font_size: 8.6
                line_spacing: 1.0
            }
        }
    }

    mod.kit.KitKbdGroup = View{
        width: Fit
        height: Fit
        clip_x: false
        clip_y: false
        flow: Right
        align: Align{ y: 0.5 }
        spacing: 4.0
    }

    // ========================================================================
    // 3. Typography (`KitTypo*` & `KitTypography`)
    // ========================================================================
    mod.kit.KitTypoH1 = Label{
        width: Fill
        padding: 0
        draw_selection +: { color: p.selection }
        draw_text +: {
            color: p.foreground
            text_style: mod.kit.semibold{ font_size: 24.0, line_spacing: 1.15 }
        }
    }

    mod.kit.KitTypoH2 = Label{
        width: Fill
        padding: Inset{ top: 0.0, bottom: 6.0, left: 0.0, right: 0.0 }
        draw_selection +: { color: p.selection }
        draw_text +: {
            color: p.foreground
            text_style: mod.kit.semibold{ font_size: 18.0, line_spacing: 1.2 }
        }
    }

    mod.kit.KitTypoH3 = Label{
        width: Fill
        padding: 0
        draw_selection +: { color: p.selection }
        draw_text +: {
            color: p.foreground
            text_style: mod.kit.semibold{ font_size: 14.5, line_spacing: 1.25 }
        }
    }

    mod.kit.KitTypoH4 = Label{
        width: Fill
        padding: 0
        draw_selection +: { color: p.selection }
        draw_text +: {
            color: p.foreground
            text_style: mod.kit.semibold{ font_size: 12.0, line_spacing: 1.3 }
        }
    }

    mod.kit.KitTypoP = Label{
        width: Fill
        padding: 0
        draw_selection +: { color: p.selection }
        draw_text +: {
            color: p.foreground
            text_style: mod.kit.regular{ font_size: 10.5, line_spacing: 1.55 }
        }
    }

    mod.kit.KitTypoLead = Label{
        width: Fill
        padding: 0
        draw_selection +: { color: p.selection }
        draw_text +: {
            color: p.muted
            text_style: mod.kit.regular{ font_size: 13.0, line_spacing: 1.45 }
        }
    }

    mod.kit.KitTypoLarge = Label{
        width: Fill
        padding: 0
        draw_selection +: { color: p.selection }
        draw_text +: {
            color: p.foreground
            text_style: mod.kit.semibold{ font_size: 12.5, line_spacing: 1.35 }
        }
    }

    mod.kit.KitTypoSmall = Label{
        width: Fit
        padding: 0
        draw_selection +: { color: p.selection }
        draw_text +: {
            color: p.foreground
            text_style: mod.kit.medium{ font_size: 9.5, line_spacing: 1.0 }
        }
    }

    mod.kit.KitTypoMuted = Label{
        width: Fill
        padding: 0
        draw_selection +: { color: p.selection }
        draw_text +: {
            color: p.muted
            text_style: mod.kit.regular{ font_size: 9.75, line_spacing: 1.35 }
        }
    }

    mod.kit.KitTypoBlockquoteBase = #(KitTypoBlockquote::register_widget(vm))
    mod.kit.KitTypoBlockquote = set_type_default() do mod.kit.KitTypoBlockquoteBase{
        width: Fill
        height: Fit
        clip_x: false
        clip_y: false
        flow: Right
        spacing: 14.0
        text: ""
        SolidView{
            width: 2.0
            height: Fill
            draw_bg.color: p.border
        }
        quote_text := Label{
            width: Fill
            padding: Inset{ top: 2.0, bottom: 2.0, left: 0.0, right: 0.0 }
            text: ""
            draw_selection +: { color: p.selection }
            draw_text +: {
                color: p.muted
                text_style: mod.kit.regular{ font_size: 10.5, line_spacing: 1.5 }
            }
        }
    }

    mod.kit.KitTypoInlineCode = mod.kit.KitKbd{
        height: 22.0
        padding: Inset{ left: 6.0, right: 6.0, top: 0.0, bottom: 0.0 }
        draw_bg +: {
            color: p.secondary
            border_color: #0000
            border_size: 0.0
            border_radius: 5.0
            top_stage_mode: 0.0
        }
    }

    mod.kit.KitTypography = View{
        width: Fill
        height: Fit
        clip_x: false
        clip_y: false
        flow: Down
        spacing: 14.0
    }

    // ========================================================================
    // 4. AspectRatio (`KitAspectRatio`)
    // ========================================================================
    mod.kit.KitAspectRatioBase = #(KitAspectRatio::register_widget(vm))
    mod.kit.KitAspectRatio = set_type_default() do mod.kit.KitAspectRatioBase{
        width: Fill
        height: Fit
        clip_x: false
        clip_y: false
        flow: Down
        align: Center
        ratio: 1.7777778
        draw_bg +: {
            color: p.secondary
            border_color: p.border
            border_size: 1.0
            border_radius: 12.0
            top_stage_mode: 0.0
        }
    }

    // ========================================================================
    // 5. Item (`KitItem`, `KitItemOutline`, `KitItemMuted`, `KitItemSm`)
    // ========================================================================
    mod.kit.KitItemBase = #(KitItem::register_widget(vm))
    mod.kit.KitItem = set_type_default() do mod.kit.KitItemBase{
        width: Fill
        height: Fit
        clip_x: false
        clip_y: false
        flow: Right
        align: Align{ y: 0.5 }
        padding: Inset{ top: 12.0, bottom: 12.0, left: 14.0, right: 14.0 }
        spacing: 12.0
        interactive: false
        enabled: true
        title: ""
        description: ""
        meta: ""
        action_text: ""
        bg_idle: #0000
        bg_hover: p.ghost_hover
        stroke_idle: #0000
        ring_color: p.halo
        draw_bg +: {
            color: #0000
            border_color: #0000
            border_size: 1.0
            border_radius: 10.0
            top_stage_mode: 0.0
        }

        item_body := View{
            width: Fill
            height: Fit
            clip_x: false
            clip_y: false
            flow: Down
            spacing: 3.0
            item_title := Label{
                width: Fill
                padding: 0
                draw_selection +: { color: p.selection }
                draw_text +: {
                    color: p.foreground
                    text_style: mod.kit.medium{ font_size: 10.5, line_spacing: 1.25 }
                }
            }
            item_desc := Label{
                width: Fill
                padding: 0
                draw_selection +: { color: p.selection }
                draw_text +: {
                    color: p.muted
                    text_style: mod.kit.regular{ font_size: 9.75, line_spacing: 1.3 }
                }
            }
        }
        item_meta := Label{
            width: Fit
            padding: 0
            draw_selection +: { color: p.selection }
            draw_text +: {
                color: p.muted
                text_style: mod.kit.medium{ font_size: 9.5, line_spacing: 1.0 }
            }
        }
        item_action_btn := mod.kit.KitButtonOutline{
            visible: false
            height: 28.0
            padding: Inset{ left: 10.0, right: 10.0, top: 0.0, bottom: 0.0 }
            text: ""
        }
    }

    mod.kit.KitItemOutline = mod.kit.KitItem{
        stroke_idle: p.border
    }

    mod.kit.KitItemMuted = mod.kit.KitItem{
        bg_idle: p.secondary
        bg_hover: p.secondary_hover
    }

    mod.kit.KitItemSm = mod.kit.KitItemOutline{
        padding: Inset{ top: 8.0, bottom: 8.0, left: 12.0, right: 12.0 }
        spacing: 10.0
    }

    // ========================================================================
    // 6. ButtonGroup (`KitButtonGroup` & `KitButtonGroupVertical`)
    // ========================================================================
    mod.kit.KitButtonGroupBase = #(KitButtonGroup::register_widget(vm))
    mod.kit.KitButtonGroup = set_type_default() do mod.kit.KitButtonGroupBase{
        width: Fit
        height: Fit
        clip_x: false
        clip_y: false
        flow: Right
        align: Align{ y: 0.5 }
        spacing: 0.0
        padding: 1.0
        vertical: false
        draw_bg +: {
            color: p.outline
            border_color: p.outline_stroke
            border_size: 1.0
            border_radius: 9.0
            top_stage_mode: 0.0
        }
    }

    mod.kit.KitButtonGroupVertical = mod.kit.KitButtonGroup{
        flow: Down
        align: Align{ x: 0.0 }
        vertical: true
    }

    // ========================================================================
    // 7. ScrollArea (`KitScrollArea`, `KitScrollAreaHorizontal`, `KitScrollAreaBoth`)
    // ========================================================================
    mod.kit.KitScrollBar = mod.widgets.ScrollBar{
        bar_size: 9.0
        bar_side_margin: 2.0
        min_handle_size: 28.0
        fling_decel: 0.998
        auto_hide: true
        hide_delay: 0.9
        drag_scrolling: true
        draw_bg +: {
            size: uniform(5.0)
            border_size: uniform(0.0)
            border_radius: uniform(2.5)
            color: p.ring
            color_hover: p.foreground
            color_drag: p.foreground
        }
    }

    mod.kit.KitScrollArea = mod.kit.KitEuclideanView{
        width: Fill
        height: 200.0
        clip_x: true
        clip_y: true
        flow: Down
        padding: 14.0
        spacing: 8.0
        scroll_bars: mod.widgets.ScrollBars{
            show_scroll_x: false
            show_scroll_y: true
            scroll_bar_y: mod.kit.KitScrollBar{}
        }
        draw_bg +: {
            color: p.card
            border_color: p.border
            border_size: 1.0
            border_radius: 12.0
            top_stage_mode: 0.0
        }
    }

    mod.kit.KitScrollAreaHorizontal = mod.kit.KitScrollArea{
        height: Fit
        flow: Right
        scroll_bars: mod.widgets.ScrollBars{
            show_scroll_x: true
            show_scroll_y: false
            scroll_bar_x: mod.kit.KitScrollBar{}
        }
    }

    mod.kit.KitScrollAreaBoth = mod.kit.KitScrollArea{
        scroll_bars: mod.widgets.ScrollBars{
            show_scroll_x: true
            show_scroll_y: true
            scroll_bar_x: mod.kit.KitScrollBar{}
            scroll_bar_y: mod.kit.KitScrollBar{}
        }
    }

    // ========================================================================
    // 8. Direction (`KitDirection` LTR / RTL container)
    // ========================================================================
    mod.kit.KitDirectionBase = #(KitDirection::register_widget(vm))
    mod.kit.KitDirection = set_type_default() do mod.kit.KitDirectionBase{
        width: Fill
        height: Fit
        clip_x: false
        clip_y: false
        flow: Right
        align: Align{ y: 0.5 }
        spacing: 10.0
        rtl: false
    }
}

// ----------------------------------------------------------------------------
// KitKbd
// ----------------------------------------------------------------------------

#[derive(Script, WidgetRef, WidgetSet, WidgetRegister)]
pub struct KitKbd {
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
    #[live]
    text: ArcStringMut,
    #[live]
    draw_bg: DrawKitEuclideanBox,
    #[live]
    draw_selection: DrawColor,
    #[live]
    draw_text: DrawText,
    #[rust]
    seeded: bool,
    #[rust]
    runtime_visible: bool,
    #[rust]
    text_spans: crate::selection::LaidoutSpanGroup,
}

impl WidgetNode for KitKbd {
    fn widget_uid(&self) -> WidgetUid {
        self.uid
    }

    fn walk(&mut self, _cx: &mut Cx) -> Walk {
        self.walk
    }

    fn area(&self) -> Area {
        self.draw_bg.area()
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
        self.draw_bg.redraw(cx);
    }

    fn selection_text_len(&self) -> usize {
        self.text_spans.text_len(self.visible)
    }

    fn selection_point_to_char_index(&self, cx: &Cx, abs: DVec2) -> Option<usize> {
        self.text_spans
            .point_to_char_index(cx, self.visible, None, abs)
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

impl ScriptHook for KitKbd {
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
        } else if apply.is_reload() {
            self.visible = self.runtime_visible;
        } else {
            self.runtime_visible = self.visible;
        }
    }
}

impl Widget for KitKbd {
    fn is_interactive(&self) -> bool {
        false
    }

    fn semantics(&self, _cx: &Cx, node: &mut a11y_tree::Node) {
        node.role = a11y_tree::Role::StaticText;
        node.states.set(a11y_tree::States::HIDDEN, !self.visible);
        platform_a11y::set_string(&mut node.name, self.text.as_ref());
    }

    fn handle_event(&mut self, _cx: &mut Cx, _event: &Event, _scope: &mut Scope) {}

    fn draw_walk(&mut self, cx: &mut Cx2d, _scope: &mut Scope, walk: Walk) -> DrawStep {
        if !self.visible {
            return DrawStep::done();
        }
        self.text_spans.begin_draw(cx, &mut self.draw_selection);
        self.draw_bg.begin(cx, walk, self.layout);
        if !self.text.as_ref().is_empty() {
            let (rect, laid) = self.draw_text.draw_walk_keep(
                cx,
                Walk::fit(),
                Align { x: 0.5, y: 0.5 },
                self.text.as_ref(),
            );
            self.text_spans.push_laidout(
                cx,
                &mut self.draw_selection,
                rect,
                laid,
                self.text.as_ref(),
                None,
                self.draw_text.font_scale,
                self.draw_text.ink_centered,
                "",
            );
        }
        self.draw_bg.end(cx);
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

// ----------------------------------------------------------------------------
// KitAspectRatio
// ----------------------------------------------------------------------------

#[derive(Script, Widget)]
pub struct KitAspectRatio {
    #[source]
    source: ScriptObjectRef,
    #[deref]
    view: View,
    #[live(1.7777778)]
    ratio: f64,
    #[live]
    draw_bg: DrawKitEuclideanBox,
    #[rust]
    seeded: bool,
    #[rust]
    runtime_visible: bool,
    #[rust]
    runtime_ratio: f64,
}

impl ScriptHook for KitAspectRatio {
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
            self.runtime_visible = self.view.visible;
            self.runtime_ratio = self.ratio;
        } else if apply.is_reload() {
            self.view.visible = self.runtime_visible;
            self.ratio = self.runtime_ratio;
        } else {
            self.runtime_visible = self.view.visible;
            self.runtime_ratio = self.ratio;
        }
    }
}

impl KitAspectRatio {
    pub fn set_ratio(&mut self, cx: &mut Cx, ratio: f64) {
        let clamped = ratio.clamp(0.1, 16.0);
        self.runtime_ratio = clamped;
        self.ratio = clamped;
        self.view.redraw(cx);
    }

    pub fn ratio(&self) -> f64 {
        self.ratio
    }
}

impl Widget for KitAspectRatio {
    fn is_interactive(&self) -> bool {
        false
    }

    fn handle_event(&mut self, cx: &mut Cx, event: &Event, scope: &mut Scope) {
        if self.view.visible {
            self.view.handle_event(cx, event, scope);
        }
    }

    fn draw_walk(&mut self, cx: &mut Cx2d, scope: &mut Scope, mut walk: Walk) -> DrawStep {
        if !self.view.visible {
            return DrawStep::done();
        }
        let avail_w = match walk.width {
            Size::Fixed(w) => w,
            _ => {
                let tw = cx.turtle().inner_width();
                if tw.is_finite() && tw > 1.0 {
                    tw
                } else {
                    320.0
                }
            }
        };
        let target_h = (avail_w / self.ratio.max(0.1)).clamp(24.0, 2000.0);
        walk.width = Size::Fixed(avail_w);
        walk.height = Size::Fixed(target_h);
        self.draw_bg.begin(cx, walk, self.view.layout);
        let _ = self
            .view
            .draw_walk(cx, scope, Walk::fixed(avail_w, target_h));
        self.draw_bg.end(cx);
        DrawStep::done()
    }
}

impl KitAspectRatioRef {
    pub fn set_ratio(&self, cx: &mut Cx, ratio: f64) {
        if let Some(mut inner) = self.borrow_mut() {
            inner.set_ratio(cx, ratio);
        }
    }
}

// ----------------------------------------------------------------------------
// KitItem
// ----------------------------------------------------------------------------

#[derive(Script, Widget)]
pub struct KitItem {
    #[source]
    source: ScriptObjectRef,
    #[deref]
    view: View,
    #[live(false)]
    interactive: bool,
    #[live(true)]
    enabled: bool,
    #[live]
    title: String,
    #[live]
    description: String,
    #[live]
    meta: String,
    #[live]
    action_text: String,
    #[live]
    bg_idle: Vec4,
    #[live]
    bg_hover: Vec4,
    #[live]
    stroke_idle: Vec4,
    #[live]
    ring_color: Vec4,
    #[live]
    draw_bg: DrawKitEuclideanBox,

    #[rust]
    seeded: bool,
    #[rust]
    runtime_visible: bool,
    #[rust]
    runtime_interactive: bool,
    #[rust]
    runtime_enabled: bool,
    #[rust]
    runtime_title: String,
    #[rust]
    runtime_description: String,
    #[rust]
    runtime_meta: String,
    #[rust]
    runtime_action_text: String,
    #[rust]
    hovered: bool,
    #[rust]
    focus_visible: bool,
}

impl ScriptHook for KitItem {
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
            self.runtime_interactive = self.interactive;
            self.runtime_enabled = self.enabled;
            self.runtime_title = self.title.clone();
            self.runtime_description = self.description.clone();
            self.runtime_meta = self.meta.clone();
            self.runtime_action_text = self.action_text.clone();
        } else if is_reload {
            self.view.visible = self.runtime_visible;
            self.interactive = self.runtime_interactive;
            self.enabled = self.runtime_enabled;
            self.title = self.runtime_title.clone();
            self.description = self.runtime_description.clone();
            self.meta = self.runtime_meta.clone();
            self.action_text = self.runtime_action_text.clone();
        } else {
            self.runtime_visible = self.view.visible;
            self.runtime_interactive = self.interactive;
            self.runtime_enabled = self.enabled;
            self.title = self.runtime_title.clone();
            self.description = self.runtime_description.clone();
            self.meta = self.runtime_meta.clone();
            self.action_text = self.runtime_action_text.clone();
        }
        self.sync_slots(vm.cx_mut());
    }
}

impl KitItem {
    fn sync_slots(&mut self, cx: &mut Cx) {
        self.view
            .label(cx, ids!(item_title))
            .set_text(cx, &self.title);
        let has_desc = !self.description.trim().is_empty();
        let desc = self.view.label(cx, ids!(item_desc));
        desc.set_visible(cx, has_desc);
        if has_desc {
            desc.set_text(cx, &self.description);
        }
        let has_meta = !self.meta.trim().is_empty();
        let meta = self.view.label(cx, ids!(item_meta));
        meta.set_visible(cx, has_meta);
        if has_meta {
            meta.set_text(cx, &self.meta);
        }
        let has_act = !self.action_text.trim().is_empty();
        let act_btn = self.view.button(cx, ids!(item_action_btn));
        act_btn.set_visible(cx, has_act);
        act_btn.set_enabled(cx, self.enabled);
        if has_act {
            act_btn.set_text(cx, &self.action_text);
        }
    }
}

impl Widget for KitItem {
    fn is_interactive(&self) -> bool {
        self.interactive && self.enabled && self.view.visible
    }

    fn semantics(&self, _cx: &Cx, node: &mut a11y_tree::Node) {
        if self.interactive {
            node.role = a11y_tree::Role::Button;
            node.states.set(
                a11y_tree::States::FOCUSABLE,
                self.enabled && self.view.visible,
            );
            node.states.set(a11y_tree::States::DISABLED, !self.enabled);
            if self.enabled {
                node.actions = a11y_tree::Actions::PRESS | a11y_tree::Actions::FOCUS;
            }
        } else {
            node.role = a11y_tree::Role::Group;
        }
        node.states
            .set(a11y_tree::States::HIDDEN, !self.view.visible);
        platform_a11y::set_string(&mut node.name, &self.title);
    }

    fn handle_action(
        &mut self,
        cx: &mut Cx,
        request: &a11y_tree::ActionRequest,
        _scope: &mut Scope,
    ) -> a11y_tree::ActionResult {
        if !self.interactive || !self.view.visible {
            return a11y_tree::ActionResult::Unhandled;
        }
        if !self.enabled {
            return a11y_tree::ActionResult::Disabled;
        }
        if request.action == a11y_tree::Actions::PRESS {
            let uid = self.widget_uid();
            cx.widget_action(uid, KitItemAction::Clicked);
            return a11y_tree::ActionResult::Handled;
        }
        a11y_tree::ActionResult::Unhandled
    }

    fn handle_event(&mut self, cx: &mut Cx, event: &Event, scope: &mut Scope) {
        if !self.view.visible {
            return;
        }
        if self.interactive && self.enabled {
            if let Event::KeyFocus(kf) = event {
                let area = self.draw_bg.area();
                if kf.focus == area || kf.prev == area {
                    self.focus_visible = kf.focus == area && navigation::is_keyboard_modality(cx);
                    self.draw_bg.redraw(cx);
                }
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
                    let uid = self.widget_uid();
                    cx.widget_action(uid, KitItemAction::Clicked);
                }
                Hit::KeyDown(ke)
                    if matches!(ke.key_code, KeyCode::ReturnKey | KeyCode::Space)
                        && !ke.is_repeat =>
                {
                    let uid = self.widget_uid();
                    cx.widget_action(uid, KitItemAction::Clicked);
                }
                _ => {}
            }
        }
        let sub = cx.capture_actions(|cx| {
            self.view.handle_event(cx, event, scope);
        });
        if self.enabled && self.view.button(cx, ids!(item_action_btn)).clicked(&sub) {
            let uid = self.widget_uid();
            cx.widget_action(uid, KitItemAction::Clicked);
        }
    }

    fn draw_walk(&mut self, cx: &mut Cx2d, scope: &mut Scope, walk: Walk) -> DrawStep {
        if !self.view.visible {
            return DrawStep::done();
        }
        self.draw_bg.color = if self.interactive && self.hovered && self.enabled {
            self.bg_hover
        } else {
            self.bg_idle
        };
        let focused = self.focus_visible
            && !self.draw_bg.area().is_empty()
            && cx.cx.cx.has_key_focus(self.draw_bg.area());
        self.draw_bg.border_color = if focused {
            self.ring_color
        } else {
            self.stroke_idle
        };
        self.draw_bg.border_size = if focused { 2.0 } else { 1.0 };
        self.draw_bg.begin(cx, walk, Layout::default());
        let _ = self.view.draw_walk(cx, scope, Walk::fill_fit());
        self.draw_bg.end(cx);
        if self.interactive && self.enabled {
            cx.add_nav_stop(self.draw_bg.area(), NavRole::TextInput, Inset::default());
        }
        DrawStep::done()
    }
}

impl KitItemRef {
    pub fn clicked(&self, actions: &Actions) -> bool {
        if let Some(item) = actions.find_widget_action(self.widget_uid()) {
            return matches!(item.cast(), KitItemAction::Clicked);
        }
        false
    }
}

// ----------------------------------------------------------------------------
// KitButtonGroup
// ----------------------------------------------------------------------------

#[derive(Script, Widget)]
pub struct KitButtonGroup {
    #[source]
    source: ScriptObjectRef,
    #[deref]
    view: View,
    #[live(false)]
    vertical: bool,
    #[live]
    draw_bg: DrawKitEuclideanBox,
    #[rust]
    seeded: bool,
    #[rust]
    runtime_visible: bool,
}

impl ScriptHook for KitButtonGroup {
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
            self.runtime_visible = self.view.visible;
        } else if apply.is_reload() {
            self.view.visible = self.runtime_visible;
        } else {
            self.runtime_visible = self.view.visible;
        }
    }
}

impl Widget for KitButtonGroup {
    fn is_interactive(&self) -> bool {
        false
    }

    fn semantics(&self, _cx: &Cx, node: &mut a11y_tree::Node) {
        node.role = a11y_tree::Role::Group;
        node.states
            .set(a11y_tree::States::HIDDEN, !self.view.visible);
        node.states.set(
            if self.vertical {
                a11y_tree::States::VERTICAL
            } else {
                a11y_tree::States::HORIZONTAL
            },
            true,
        );
    }

    fn handle_event(&mut self, cx: &mut Cx, event: &Event, scope: &mut Scope) {
        if self.view.visible {
            self.view.handle_event(cx, event, scope);
        }
    }

    fn draw_walk(&mut self, cx: &mut Cx2d, scope: &mut Scope, walk: Walk) -> DrawStep {
        if !self.view.visible {
            return DrawStep::done();
        }
        self.draw_bg.begin(cx, walk, Layout::default());
        let _ = self.view.draw_walk(cx, scope, Walk::fit());
        self.draw_bg.end(cx);
        DrawStep::done()
    }
}

// ----------------------------------------------------------------------------
// KitDirection (LTR / RTL horizontal flow mirroring container)
// ----------------------------------------------------------------------------

#[derive(Script, Widget)]
pub struct KitDirection {
    #[source]
    source: ScriptObjectRef,
    #[deref]
    view: View,
    #[live(false)]
    rtl: bool,
    #[rust]
    seeded: bool,
    #[rust]
    runtime_visible: bool,
    #[rust]
    runtime_rtl: bool,
}

impl ScriptHook for KitDirection {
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
            self.runtime_visible = self.view.visible;
            self.runtime_rtl = self.rtl;
        } else if apply.is_reload() {
            self.view.visible = self.runtime_visible;
            self.rtl = self.runtime_rtl;
        } else {
            self.runtime_visible = self.view.visible;
            self.runtime_rtl = self.rtl;
        }
    }
}

impl KitDirection {
    pub fn set_rtl(&mut self, cx: &mut Cx, rtl: bool) {
        self.runtime_rtl = rtl;
        if self.rtl != rtl {
            self.rtl = rtl;
            self.view.redraw(cx);
        }
    }

    pub fn is_rtl(&self) -> bool {
        self.rtl
    }
}

impl Widget for KitDirection {
    fn is_interactive(&self) -> bool {
        false
    }

    fn handle_event(&mut self, cx: &mut Cx, event: &Event, scope: &mut Scope) {
        if self.view.visible {
            self.view.handle_event(cx, event, scope);
        }
    }

    fn draw_walk(&mut self, cx: &mut Cx2d, scope: &mut Scope, walk: Walk) -> DrawStep {
        if !self.view.visible {
            return DrawStep::done();
        }
        if !self.rtl {
            return self.view.draw_walk(cx, scope, walk);
        }
        let mut kids = Vec::new();
        self.view.children(&mut |_, child| kids.push(child));
        kids.reverse();
        let rtl_layout = Layout {
            align: Align {
                x: 1.0 - self.view.layout.align.x,
                y: self.view.layout.align.y,
            },
            ..self.view.layout
        };
        cx.begin_turtle(walk, rtl_layout);
        for kid in kids {
            let w = kid.walk(cx.cx.cx);
            let _ = kid.draw_walk(cx, scope, w);
        }
        cx.end_turtle();
        DrawStep::done()
    }
}

impl KitDirectionRef {
    pub fn set_rtl(&self, cx: &mut Cx, rtl: bool) {
        if let Some(mut inner) = self.borrow_mut() {
            inner.set_rtl(cx, rtl);
        }
    }

    pub fn is_rtl(&self) -> bool {
        self.borrow().is_some_and(|inner| inner.is_rtl())
    }
}

#[derive(Script, Widget)]
pub struct KitTypoBlockquote {
    #[source]
    source: ScriptObjectRef,
    #[deref]
    view: View,
    #[live]
    text: String,
    #[rust]
    seeded: bool,
    #[rust]
    runtime_visible: bool,
    #[rust]
    runtime_text: String,
}

impl ScriptHook for KitTypoBlockquote {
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
        if !self.seeded && !apply.is_reload() {
            self.seeded = true;
            self.runtime_visible = self.view.visible;
            self.runtime_text = self.text.clone();
        } else if apply.is_reload() {
            self.view.visible = self.runtime_visible;
            self.text = self.runtime_text.clone();
        } else {
            self.runtime_visible = self.view.visible;
            self.runtime_text = self.text.clone();
        }
        self.view
            .label(vm.cx_mut(), ids!(quote_text))
            .set_text(vm.cx_mut(), &self.text);
    }
}

impl Widget for KitTypoBlockquote {
    fn is_interactive(&self) -> bool {
        false
    }

    fn handle_event(&mut self, cx: &mut Cx, event: &Event, scope: &mut Scope) {
        if self.view.visible {
            self.view.handle_event(cx, event, scope);
        }
    }

    fn draw_walk(&mut self, cx: &mut Cx2d, scope: &mut Scope, walk: Walk) -> DrawStep {
        if !self.view.visible {
            return DrawStep::done();
        }
        self.view.draw_walk(cx, scope, walk)
    }
}
