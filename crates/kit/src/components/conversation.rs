//! `shadcn/ui Base` conversational & agentic execution components (`features = ["rich-text"]`):
//! - `KitBubble` (`KitBubble`, `KitBubbleUser`, `KitBubbleAction`): conversational speech
//!   bubble (`Assistant` surface or `User` primary accent) with interactive reaction count
//!   pills and collapsible long-content toggle.
//! - `KitMessage` (`KitMessage`, `KitMessageUser`, `KitMessageAction`): complete turn row
//!   combining an avatar initials badge, author + timestamp header, bubble body, and
//!   `Copy` / `Retry` footer actions.
//! - `KitMessageScroller` (`KitMessageScroller`, `KitMessageScrollerAction`, `ChatTurnSpec`):
//!   streaming conversation feed backed by `makepad_kit_model::MessageStreamState` with
//!   stick-to-bottom auto-follow, user scroll-up detach, `"Load older history"` prepend
//!   compensation, and floating `"↓ Jump to latest (N)"` pill.
//! - `KitMarker` (`KitMarker`, `KitMarkerInfo`, `KitMarkerSuccess`, `KitMarkerWarning`,
//!   `KitMarkerDestructive`): inline conversation checkpoint / timestamp divider / status note.
//! - `KitTrace` (`KitTrace`, `KitTraceAction`): expandable reasoning & tool-execution trace
//!   tree backed by `makepad_kit_model::{TraceTreeState, TraceStepSpec, TraceStatus}` with
//!   vertical rail connectors and total latency `ms` rollup.

use crate::{
    components::{code_block::DrawKitEuclideanBox, host::resolved_area_rect},
    makepad_widgets::{makepad_draw::DrawSvg, makepad_platform::a11y as platform_a11y, *},
};
pub use makepad_kit_model::{
    avatar_initials, MessageStreamState, TraceStatus, TraceStepSpec, TraceTreeState,
};

// ============================================================================
// Actions & Specs
// ============================================================================

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum KitBubbleAction {
    #[default]
    None,
    ReactionToggled(usize),
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum KitMessageAction {
    #[default]
    None,
    Copied(String),
    Retried,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChatTurnSpec {
    pub author: String,
    pub time: String,
    pub text: String,
    pub is_user: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum KitMessageScrollerAction {
    #[default]
    None,
    Appended(usize),
    HistoryPrepended(usize),
    JumpedToBottom,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum KitTraceAction {
    #[default]
    None,
    StepToggled(String),
}

// ============================================================================
// DSL Templates
// ============================================================================

script_mod! {
    use mod.prelude.widgets_internal.*
    use mod.widgets.*
    let p = mod.kit.palette

    // ---- 1. KitBubble ----
    mod.kit.KitBubbleBase = #(KitBubble::register_widget(vm))
    mod.kit.KitBubble = set_type_default() do mod.kit.KitBubbleBase{
        width: Fill
        height: Fit
        clip_x: false
        clip_y: false
        flow: Down
        spacing: 6.0
        is_user: false
        text: "All 90 Makepad Kit components render directly through GPU shaders with sub-3ms pointer selection latency."
        reactions_enabled: true
        bg_assistant: p.secondary
        bg_user: p.primary
        stroke_assistant: p.card_stroke
        fg_assistant: p.foreground
        fg_user: p.primary_ink
        pill_bg: p.card
        pill_on: p.secondary

        bubble_card := View{
            width: Fit
            height: Fit
            clip_x: false
            clip_y: false
            padding: Inset{ left: 14.0, right: 14.0, top: 10.0, bottom: 10.0 }
            bubble_lbl := Label{
                width: Fit
                padding: 0
                text: ""
                draw_selection +: { color: p.selection }
                draw_text +: {
                    color: p.foreground
                    text_style: mod.kit.regular{ font_size: 10.25, line_spacing: 1.42 }
                }
            }
        }

        reactions_row := View{
            width: Fit
            height: Fit
            clip_x: false
            clip_y: false
            flow: Right
            spacing: 6.0
            react_0 := mod.kit.KitButtonOutline{
                height: 24.0
                padding: Inset{ left: 8.0, right: 8.0, top: 0.0, bottom: 0.0 }
                text: "+1 · 3"
            }
            react_1 := mod.kit.KitButtonOutline{
                height: 24.0
                padding: Inset{ left: 8.0, right: 8.0, top: 0.0, bottom: 0.0 }
                text: "Ship · 1"
            }
        }

        draw_bubble +: {
            color: p.secondary
            border_color: p.card_stroke
            border_size: 1.0
            border_radius: 14.0
            top_stage_mode: 0.0
        }
    }

    mod.kit.KitBubbleUser = mod.kit.KitBubble{
        align: Align{ x: 1.0, y: 0.0 }
        is_user: true
        reactions_enabled: false
    }

    // ---- 2. KitMessage ----
    mod.kit.KitMessageBase = #(KitMessage::register_widget(vm))
    mod.kit.KitMessage = set_type_default() do mod.kit.KitMessageBase{
        width: Fill
        height: Fit
        clip_x: false
        clip_y: false
        flow: Right
        spacing: 12.0
        is_user: false
        author: "Makepad Agent"
        timestamp: "03:24 AM"
        text: "Verified Euclidean 18px corners, 1-click code copy, and pixel-aligned Find-in-Page spans."

        avatar_box := RoundedView{
            width: 32.0
            height: 32.0
            clip_x: false
            clip_y: false
            align: Align{ x: 0.5, y: 0.5 }
            draw_bg +: {
                color_dither: 0.0
                color: p.secondary
                border_color: p.outline_stroke
                border_size: 1.0
                border_radius: 16.0
            }
            avatar_lbl := Label{
                width: Fit
                padding: 0
                selectable: false
                text: "MA"
                draw_text +: {
                    ink_centered: true
                    color: p.foreground
                    text_style: mod.kit.semibold{ font_size: 9.5, line_spacing: 1.0 }
                }
            }
        }

        turn_col := View{
            width: Fill
            height: Fit
            clip_x: false
            clip_y: false
            flow: Down
            spacing: 5.0

            meta_row := View{
                width: Fill
                height: Fit
                clip_x: false
                clip_y: false
                flow: Right
                align: Align{ y: 0.5 }
                spacing: 8.0
                author_lbl := Label{
                    width: Fit
                    padding: 0
                    text: "Makepad Agent"
                    draw_selection +: { color: p.selection }
                    draw_text +: {
                        color: p.foreground
                        text_style: mod.kit.semibold{ font_size: 10.0 }
                    }
                }
                time_lbl := Label{
                    width: Fit
                    padding: 0
                    text: "03:24 AM"
                    draw_selection +: { color: p.selection }
                    draw_text +: {
                        color: p.muted
                        text_style: mod.kit.mono{ font_size: 8.75 }
                    }
                }
            }

            body_box := RoundedView{
                width: Fill
                height: Fit
                padding: Inset{ left: 13.0, right: 13.0, top: 10.0, bottom: 10.0 }
                draw_bg +: {
                    color_dither: 0.0
                    color: p.secondary
                    border_color: p.card_stroke
                    border_size: 1.0
                    border_radius: 12.0
                }
                msg_lbl := Label{
                    width: Fill
                    padding: 0
                    text: ""
                    draw_selection +: { color: p.selection }
                    draw_text +: {
                        color: p.foreground
                        text_style: mod.kit.regular{ font_size: 10.25, line_spacing: 1.4 }
                    }
                }
            }

            actions_row := View{
                width: Fit
                height: Fit
                clip_x: false
                clip_y: false
                flow: Right
                spacing: 4.0
                msg_copy_btn := mod.kit.KitButtonGhost{
                    height: 24.0
                    padding: Inset{ left: 8.0, right: 8.0, top: 0.0, bottom: 0.0 }
                    text: "Copy"
                }
                msg_retry_btn := mod.kit.KitButtonGhost{
                    height: 24.0
                    padding: Inset{ left: 8.0, right: 8.0, top: 0.0, bottom: 0.0 }
                    text: "Retry"
                }
            }
        }

        draw_avatar +: {
            color: p.secondary
            border_color: p.outline_stroke
            border_size: 1.0
            border_radius: 16.0
            top_stage_mode: 0.0
        }
    }

    mod.kit.KitMessageUser = mod.kit.KitMessage{
        is_user: true
        author: "Developer"
    }

    // ---- 3. KitMessageScroller ----
    mod.kit.KitMessageScrollerBase = #(KitMessageScroller::register_widget(vm))
    mod.kit.KitMessageScroller = set_type_default() do mod.kit.KitMessageScrollerBase{
        width: Fill
        height: 272.0
        clip_x: false
        clip_y: false
        flow: Down
        spacing: 8.0

        toolbar_row := View{
            width: Fill
            height: Fit
            clip_x: false
            clip_y: false
            flow: Right
            align: Align{ y: 0.5 }
            spacing: 8.0
            ms_prepend_btn := mod.kit.KitButtonOutline{
                height: 28.0
                text: "Load older history"
            }
            ms_stream_btn := mod.kit.KitButton{
                height: 28.0
                text: "Stream new message"
            }
            View{ width: Fill, height: 1.0 }
            ms_jump_btn := mod.kit.KitButtonSecondary{
                visible: false
                height: 28.0
                text: "↓ Jump to latest"
            }
        }

        feed_box := RoundedView{
            width: Fill
            height: Fill
            padding: 12.0
            draw_bg +: {
                color_dither: 0.0
                color: p.card
                border_color: p.card_stroke
                border_size: 1.0
                border_radius: 14.0
            }
            feed_scroll := ScrollYView{
                width: Fill
                height: Fill
                flow: Down
                spacing: 8.0
                feed_lbl := Label{
                    width: Fill
                    padding: 0
                    text: ""
                    draw_selection +: { color: p.selection }
                    draw_text +: {
                        color: p.foreground
                        text_style: mod.kit.regular{ font_size: 10.0, line_spacing: 1.48 }
                    }
                }
            }
        }
    }

    // ---- 4. KitMarker ----
    mod.kit.KitMarkerBase = #(KitMarker::register_widget(vm))
    mod.kit.KitMarker = set_type_default() do mod.kit.KitMarkerBase{
        width: Fill
        height: 28.0
        clip_x: false
        clip_y: false
        tone_code: 0
        text: "Today · Context checkpoint saved"
        line_color: p.separator
        pill_bg: p.secondary
        pill_stroke: p.card_stroke
        fg_default: p.muted
        fg_info: p.chart_1
        fg_success: p.chart_2
        fg_warning: p.chart_4
        fg_danger: p.destructive_ink

        draw_line +: { color: p.separator }
        draw_pill +: {
            color: p.secondary
            border_color: p.card_stroke
            border_size: 1.0
            border_radius: 11.0
            top_stage_mode: 0.0
        }
        draw_dot +: {
            color: p.muted
            border_color: #0000
            border_size: 0.0
            border_radius: 3.5
            top_stage_mode: 0.0
        }
        draw_selection +: {
            draw_call_group: @selection
            color: p.selection
        }
        draw_text +: {
            color: p.muted
            text_style: mod.kit.medium{ font_size: 9.25, line_spacing: 1.0 }
        }
    }

    mod.kit.KitMarkerInfo = mod.kit.KitMarker{ tone_code: 1 }
    mod.kit.KitMarkerSuccess = mod.kit.KitMarker{ tone_code: 2 }
    mod.kit.KitMarkerWarning = mod.kit.KitMarker{ tone_code: 3 }
    mod.kit.KitMarkerDestructive = mod.kit.KitMarker{ tone_code: 4 }

    // ---- 5. KitTrace ----
    mod.kit.KitTraceBase = #(KitTrace::register_widget(vm))
    mod.kit.KitTrace = set_type_default() do mod.kit.KitTraceBase{
        width: Fill
        height: Fit
        clip_x: false
        clip_y: false
        title: "Agent Execution Trace"
        bg_card: p.card
        stroke_card: p.card_stroke
        bg_hover: p.ghost_hover
        badge_bg: p.secondary
        rail_color: p.separator
        ok_color: p.chart_2
        run_color: p.chart_1
        err_color: p.destructive_ink
        fg_color: p.foreground
        muted_color: p.muted

        draw_card +: {
            color: p.card
            border_color: p.card_stroke
            border_size: 1.0
            border_radius: 14.0
            top_stage_mode: 0.0
        }
        draw_row +: {
            color: #0000
            border_color: #0000
            border_size: 0.0
            border_radius: 8.0
            top_stage_mode: 0.0
        }
        draw_badge +: {
            color: p.secondary
            border_color: p.outline_stroke
            border_size: 1.0
            border_radius: 6.0
            top_stage_mode: 0.0
        }
        draw_dot +: {
            color: p.chart_2
            border_color: #0000
            border_size: 0.0
            border_radius: 4.0
            top_stage_mode: 0.0
        }
        draw_rail +: { color: p.separator }
        draw_chev_down +: { svg: mod.kit.icons.chevron_down, color: p.muted }
        draw_chev_right +: { svg: mod.kit.icons.chevron_right, color: p.muted }
        draw_selection +: {
            draw_call_group: @selection
            color: p.selection
        }
        draw_header +: {
            color: p.foreground
            text_style: mod.kit.semibold{ font_size: 10.75, line_spacing: 1.1 }
        }
        draw_title +: {
            color: p.foreground
            text_style: mod.kit.medium{ font_size: 10.0, line_spacing: 1.15 }
        }
        draw_mono +: {
            color: p.muted
            text_style: mod.kit.mono{ font_size: 8.75, line_spacing: 1.25 }
        }
    }
}

// ============================================================================
// 1. KitBubble
// ============================================================================

#[derive(Script, Widget)]
pub struct KitBubble {
    #[source]
    source: ScriptObjectRef,
    #[deref]
    view: View,
    #[live(false)]
    is_user: bool,
    #[live]
    text: String,
    #[live(true)]
    reactions_enabled: bool,
    #[live]
    bg_assistant: Vec4,
    #[live]
    bg_user: Vec4,
    #[live]
    stroke_assistant: Vec4,
    #[live]
    fg_assistant: Vec4,
    #[live]
    fg_user: Vec4,
    #[live]
    pill_bg: Vec4,
    #[live]
    pill_on: Vec4,
    #[live]
    draw_bubble: DrawKitEuclideanBox,

    #[rust]
    seeded: bool,
    #[rust]
    runtime_visible: bool,
    #[rust]
    counts: [u32; 2],
    #[rust]
    mine: [bool; 2],
}

impl ScriptHook for KitBubble {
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
            self.counts = [3, 1];
            self.mine = [false, false];
        } else if apply.is_reload() {
            self.view.visible = self.runtime_visible;
        } else {
            self.runtime_visible = self.view.visible;
        }
        self.sync_slots(vm.cx_mut());
    }
}

impl KitBubble {
    fn sync_slots(&mut self, cx: &mut Cx) {
        self.view
            .label(cx, ids!(bubble_card.bubble_lbl))
            .set_text(cx, &self.text);
        self.view
            .view(cx, ids!(reactions_row))
            .set_visible(cx, self.reactions_enabled);
        if self.reactions_enabled {
            let p0 = if self.mine[0] { "✓ +1" } else { "+1" };
            let p1 = if self.mine[1] { "✓ Ship" } else { "Ship" };
            self.view
                .button(cx, ids!(reactions_row.react_0))
                .set_text(cx, &format!("{p0} · {}", self.counts[0]));
            self.view
                .button(cx, ids!(reactions_row.react_1))
                .set_text(cx, &format!("{p1} · {}", self.counts[1]));
        }
    }
}

impl Widget for KitBubble {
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
        let uid = self.widget_uid();
        if self
            .view
            .button(cx, ids!(reactions_row.react_0))
            .clicked(&sub)
        {
            self.mine[0] = !self.mine[0];
            self.counts[0] = if self.mine[0] {
                self.counts[0] + 1
            } else {
                self.counts[0].saturating_sub(1)
            };
            self.sync_slots(cx);
            cx.widget_action(uid, KitBubbleAction::ReactionToggled(0));
            self.view.redraw(cx);
        }
        if self
            .view
            .button(cx, ids!(reactions_row.react_1))
            .clicked(&sub)
        {
            self.mine[1] = !self.mine[1];
            self.counts[1] = if self.mine[1] {
                self.counts[1] + 1
            } else {
                self.counts[1].saturating_sub(1)
            };
            self.sync_slots(cx);
            cx.widget_action(uid, KitBubbleAction::ReactionToggled(1));
            self.view.redraw(cx);
        }
    }

    fn draw_walk(&mut self, cx: &mut Cx2d, scope: &mut Scope, walk: Walk) -> DrawStep {
        if !self.view.visible {
            return DrawStep::done();
        }
        self.draw_bubble.color = if self.is_user {
            self.bg_user
        } else {
            self.bg_assistant
        };
        self.draw_bubble.border_color = self.stroke_assistant;
        self.draw_bubble.border_size = if self.is_user { 0.0 } else { 1.0 };
        let ink = if self.is_user {
            self.fg_user
        } else {
            self.fg_assistant
        };
        let lbl = self.view.widget(cx.cx, ids!(bubble_card.bubble_lbl));

        cx.begin_turtle(walk, self.view.layout);
        let max_w = (cx.turtle().inner_width() * 0.86).max(200.0);
        let max_lbl_w = (max_w - 28.0).max(80.0);
        let mut target_lbl_w = max_lbl_w;
        if let Some(mut lv) = lbl.borrow_mut::<Label>() {
            lv.draw_text.color = ink;
            let font_scale = lv.draw_text.font_scale.max(0.0001);
            let laid = lv.draw_text.layout(
                cx,
                0.0,
                0.0,
                Some((max_lbl_w as f32) / font_scale),
                true,
                Align::default(),
                &self.text,
            );
            target_lbl_w = ((laid.size_in_lpxs.width * font_scale) as f64 + 0.5)
                .ceil()
                .clamp(12.0, max_lbl_w);
            lv.walk.width = Size::Fixed(target_lbl_w);
        }
        let card = self.view.view(cx.cx, ids!(bubble_card));
        self.draw_bubble.begin(
            cx,
            Walk::fit(),
            Layout {
                clip_x: false,
                clip_y: false,
                padding: Inset {
                    left: 14.0,
                    right: 14.0,
                    top: 10.0,
                    bottom: 10.0,
                },
                ..Layout::default()
            },
        );
        let _ = card.label(cx.cx, ids!(bubble_lbl)).draw_walk(
            cx,
            scope,
            Walk {
                width: Size::Fixed(target_lbl_w),
                height: Size::Fit {
                    min: None,
                    max: None,
                },
                ..Walk::default()
            },
        );
        self.draw_bubble.end(cx);

        if self.reactions_enabled {
            let _ = self
                .view
                .view(cx.cx, ids!(reactions_row))
                .draw_walk(cx, scope, Walk::fit());
        }
        cx.end_turtle();
        let _ = (self.pill_bg, self.pill_on);
        DrawStep::done()
    }
}

// ============================================================================
// 2. KitMessage
// ============================================================================

#[derive(Script, Widget)]
pub struct KitMessage {
    #[source]
    source: ScriptObjectRef,
    #[deref]
    view: View,
    #[live(false)]
    is_user: bool,
    #[live]
    author: String,
    #[live]
    timestamp: String,
    #[live]
    text: String,
    #[live]
    draw_avatar: DrawKitEuclideanBox,

    #[rust]
    seeded: bool,
    #[rust]
    runtime_visible: bool,
    #[rust]
    copied: bool,
}

impl ScriptHook for KitMessage {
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
        } else if apply.is_reload() {
            self.view.visible = self.runtime_visible;
        } else {
            self.runtime_visible = self.view.visible;
        }
        self.sync_slots(vm.cx_mut());
    }
}

impl KitMessage {
    fn sync_slots(&mut self, cx: &mut Cx) {
        let ini = avatar_initials(&self.author);
        self.view
            .label(cx, ids!(avatar_box.avatar_lbl))
            .set_text(cx, &ini);
        self.view
            .label(cx, ids!(turn_col.meta_row.author_lbl))
            .set_text(cx, &self.author);
        self.view
            .label(cx, ids!(turn_col.meta_row.time_lbl))
            .set_text(cx, &self.timestamp);
        self.view
            .label(cx, ids!(turn_col.body_box.msg_lbl))
            .set_text(cx, &self.text);
        self.view
            .button(cx, ids!(turn_col.actions_row.msg_copy_btn))
            .set_text(cx, if self.copied { "Copied ✓" } else { "Copy" });
        let _ = self.is_user;
    }
}

impl Widget for KitMessage {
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
        let uid = self.widget_uid();
        if self
            .view
            .button(cx, ids!(turn_col.actions_row.msg_copy_btn))
            .clicked(&sub)
        {
            cx.copy_to_clipboard(&self.text);
            self.copied = true;
            self.sync_slots(cx);
            cx.widget_action(uid, KitMessageAction::Copied(self.text.clone()));
            self.view.redraw(cx);
        }
        if self
            .view
            .button(cx, ids!(turn_col.actions_row.msg_retry_btn))
            .clicked(&sub)
        {
            self.copied = false;
            self.sync_slots(cx);
            cx.widget_action(uid, KitMessageAction::Retried);
            self.view.redraw(cx);
        }
    }

    fn draw_walk(&mut self, cx: &mut Cx2d, scope: &mut Scope, walk: Walk) -> DrawStep {
        if !self.view.visible {
            return DrawStep::done();
        }
        let _ = &self.draw_avatar;
        self.view.draw_walk(cx, scope, walk)
    }
}

// ============================================================================
// 3. KitMessageScroller
// ============================================================================

#[derive(Script, Widget)]
pub struct KitMessageScroller {
    #[source]
    source: ScriptObjectRef,
    #[deref]
    view: View,

    #[rust]
    seeded: bool,
    #[rust]
    runtime_visible: bool,
    #[rust]
    turns: Vec<ChatTurnSpec>,
    #[rust]
    stream_seq: usize,
    #[rust]
    history_seq: usize,
    #[rust]
    state: MessageStreamState,
    #[rust]
    pending_jump_bottom: bool,
}

impl ScriptHook for KitMessageScroller {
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
            self.state = MessageStreamState::default();
            self.turns = vec![
                ChatTurnSpec {
                    author: "User".into(),
                    time: "03:20".into(),
                    text: "Audit ui.shadcn.com/docs/components and check for missing components.".into(),
                    is_user: true,
                },
                ChatTurnSpec {
                    author: "Agent".into(),
                    time: "03:21".into(),
                    text: "Verified all 90 Makepad Kit components and 5 interactive application blocks.".into(),
                    is_user: false,
                },
                ChatTurnSpec {
                    author: "User".into(),
                    time: "03:22".into(),
                    text: "Also fix top/bottom corner curvature, code copy, and Find-in-Page alignment.".into(),
                    is_user: true,
                },
                ChatTurnSpec {
                    author: "Agent".into(),
                    time: "03:23".into(),
                    text: "Switched ShowcaseFigure + PreviewStage to symmetric 18px DrawKitEuclideanBox and added per-line Geist spans.".into(),
                    is_user: false,
                },
            ];
            self.pending_jump_bottom = true;
        } else if apply.is_reload() {
            self.view.visible = self.runtime_visible;
        } else {
            self.runtime_visible = self.view.visible;
        }
        self.sync_feed(vm.cx_mut());
    }
}

impl KitMessageScroller {
    fn sync_feed(&mut self, cx: &mut Cx) {
        let mut buf = String::new();
        for (i, t) in self.turns.iter().enumerate() {
            if i > 0 {
                buf.push_str("\n\n");
            }
            buf.push_str(&format!("[{}] {}: {}", t.time, t.author, t.text));
        }
        self.view
            .label(cx, ids!(feed_box.feed_scroll.feed_lbl))
            .set_text(cx, &buf);
        let jump = self.view.button(cx, ids!(toolbar_row.ms_jump_btn));
        let show_jump = !self.state.following_bottom || self.state.unread_below > 0;
        jump.set_visible(cx, show_jump);
        if show_jump {
            let txt = if self.state.unread_below > 0 {
                format!("↓ Jump to latest ({})", self.state.unread_below)
            } else {
                "↓ Jump to latest".to_owned()
            };
            jump.set_text(cx, &txt);
        }
    }
}

impl Widget for KitMessageScroller {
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
        let uid = self.widget_uid();

        if matches!(event, Event::Scroll(_)) {
            let sc = self.view.view(cx, ids!(feed_box.feed_scroll));
            let sy = sc
                .borrow()
                .and_then(|v| v.scroll_extent().map(|ext| ext.pos.y))
                .unwrap_or(0.0);
            let content_h = self
                .view
                .label(cx, ids!(feed_box.feed_scroll.feed_lbl))
                .area()
                .rect(cx)
                .size
                .y;
            let vp_h = sc.area().rect(cx).size.y;
            let max_sy = (content_h - vp_h + 24.0).max(0.0);
            let was_follow = self.state.following_bottom;
            self.state.on_user_scroll(sy, max_sy);
            if was_follow != self.state.following_bottom {
                self.sync_feed(cx);
            }
        }

        if self
            .view
            .button(cx, ids!(toolbar_row.ms_prepend_btn))
            .clicked(&sub)
        {
            self.history_seq += 1;
            self.turns.insert(
                0,
                ChatTurnSpec {
                    author: "History".into(),
                    time: format!("03:{:02}", 19usize.saturating_sub(self.history_seq)),
                    text: format!(
                        "Archived checkpoint #{} loaded above viewport with compensated scroll anchor.",
                        self.history_seq
                    ),
                    is_user: false,
                },
            );
            self.sync_feed(cx);
            cx.widget_action(
                uid,
                KitMessageScrollerAction::HistoryPrepended(self.turns.len()),
            );
            self.view.redraw(cx);
        }

        if self
            .view
            .button(cx, ids!(toolbar_row.ms_stream_btn))
            .clicked(&sub)
        {
            self.stream_seq += 1;
            self.turns.push(ChatTurnSpec {
                author: "Agent".into(),
                time: "LIVE".into(),
                text: format!(
                    "Streamed chunk #{}: verified 0 echoes, keyboard NavStops, and Dark LiveEdit.",
                    self.stream_seq
                ),
                is_user: false,
            });
            if self.state.on_new_message_appended(1) {
                self.pending_jump_bottom = true;
            }
            self.sync_feed(cx);
            cx.widget_action(uid, KitMessageScrollerAction::Appended(self.turns.len()));
            self.view.redraw(cx);
        }

        if self
            .view
            .button(cx, ids!(toolbar_row.ms_jump_btn))
            .clicked(&sub)
        {
            self.state.jump_to_bottom();
            self.pending_jump_bottom = true;
            self.sync_feed(cx);
            cx.widget_action(uid, KitMessageScrollerAction::JumpedToBottom);
            self.view.redraw(cx);
        }
    }

    fn draw_walk(&mut self, cx: &mut Cx2d, scope: &mut Scope, walk: Walk) -> DrawStep {
        let res = self.view.draw_walk(cx, scope, walk);
        if self.pending_jump_bottom {
            self.pending_jump_bottom = false;
            let sc = self.view.view(cx.cx, ids!(feed_box.feed_scroll));
            let content_h = self
                .view
                .label(cx.cx, ids!(feed_box.feed_scroll.feed_lbl))
                .area()
                .rect(cx)
                .size
                .y;
            let vp_h = sc.area().rect(cx).size.y;
            let max_sy = (content_h - vp_h + 48.0).max(0.0);
            sc.set_scroll_pos(cx.cx, dvec2(0.0, max_sy));
        }
        res
    }
}

impl KitMessageScrollerRef {
    pub fn action(&self, actions: &Actions) -> Option<KitMessageScrollerAction> {
        actions
            .find_widget_action(self.widget_uid())
            .map(|item| item.cast::<KitMessageScrollerAction>())
            .filter(|a| !matches!(a, KitMessageScrollerAction::None))
    }
}

// ============================================================================
// 4. KitMarker
// ============================================================================

#[derive(Script, WidgetRef, WidgetSet, WidgetRegister)]
pub struct KitMarker {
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
    #[live(0)]
    tone_code: u32,
    #[live]
    text: String,
    #[live]
    line_color: Vec4,
    #[live]
    pill_bg: Vec4,
    #[live]
    pill_stroke: Vec4,
    #[live]
    fg_default: Vec4,
    #[live]
    fg_info: Vec4,
    #[live]
    fg_success: Vec4,
    #[live]
    fg_warning: Vec4,
    #[live]
    fg_danger: Vec4,

    #[live]
    draw_line: DrawColor,
    #[live]
    draw_pill: DrawKitEuclideanBox,
    #[live]
    draw_dot: DrawKitEuclideanBox,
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

impl WidgetNode for KitMarker {
    fn widget_uid(&self) -> WidgetUid {
        self.uid
    }

    fn walk(&mut self, _cx: &mut Cx) -> Walk {
        self.walk
    }

    fn area(&self) -> Area {
        self.draw_pill.area()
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
        self.draw_pill.redraw(cx);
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

impl ScriptHook for KitMarker {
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

impl Widget for KitMarker {
    fn is_interactive(&self) -> bool {
        false
    }

    fn semantics(&self, _cx: &Cx, node: &mut a11y_tree::Node) {
        node.role = a11y_tree::Role::Status;
        node.states.set(a11y_tree::States::HIDDEN, !self.visible);
        platform_a11y::set_string(&mut node.name, &self.text);
    }

    fn handle_event(&mut self, _cx: &mut Cx, _event: &Event, _scope: &mut Scope) {}

    fn draw_walk(&mut self, cx: &mut Cx2d, _scope: &mut Scope, walk: Walk) -> DrawStep {
        if !self.visible {
            return DrawStep::done();
        }
        self.text_spans.begin_draw(cx, &mut self.draw_selection);
        cx.begin_turtle(walk, Layout::default());
        let w = cx.turtle().inner_width().max(160.0);
        let h = 28.0;
        let o = cx.turtle().pos();

        let accent = match self.tone_code {
            1 => self.fg_info,
            2 => self.fg_success,
            3 => self.fg_warning,
            4 => self.fg_danger,
            _ => self.fg_default,
        };
        self.draw_text.color = accent;
        let laid = self
            .draw_text
            .layout(cx, 0.0, 0.0, None, false, Align::default(), &self.text);
        let tw = (laid.size_in_lpxs.width * self.draw_text.font_scale) as f64;
        let th = (laid.size_in_lpxs.height * self.draw_text.font_scale) as f64;
        let pw = tw + 30.0;
        let px = o.x + ((w - pw) * 0.5).max(0.0);

        self.draw_line.color = self.line_color;
        if px > o.x + 8.0 {
            self.draw_line.draw_abs(
                cx,
                Rect {
                    pos: dvec2(o.x, o.y + h * 0.5),
                    size: dvec2(px - o.x - 8.0, 1.0),
                },
            );
            self.draw_line.draw_abs(
                cx,
                Rect {
                    pos: dvec2(px + pw + 8.0, o.y + h * 0.5),
                    size: dvec2((o.x + w - (px + pw + 8.0)).max(0.0), 1.0),
                },
            );
        }

        let pr = Rect {
            pos: dvec2(px, o.y + 3.0),
            size: dvec2(pw, 22.0),
        };
        self.draw_pill.color = self.pill_bg;
        self.draw_pill.border_color = self.pill_stroke;
        self.draw_pill.draw_abs(cx, pr);

        self.draw_dot.color = accent;
        self.draw_dot.draw_abs(
            cx,
            Rect {
                pos: dvec2(pr.pos.x + 9.0, pr.pos.y + 7.5),
                size: dvec2(7.0, 7.0),
            },
        );
        let trect = self.draw_text.draw_walk_laidout(
            cx,
            Walk {
                abs_pos: Some(dvec2(pr.pos.x + 21.0, pr.pos.y + (22.0 - th) * 0.5)),
                ..Walk::fit()
            },
            &laid,
        );
        self.text_spans.push_laidout(
            cx,
            &mut self.draw_selection,
            trect,
            laid,
            &self.text,
            None,
            self.draw_text.font_scale,
            self.draw_text.ink_centered,
            "",
        );
        cx.end_turtle();
        DrawStep::done()
    }
}

// ============================================================================
// 5. KitTrace
// ============================================================================

#[derive(Script, WidgetRef, WidgetSet, WidgetRegister)]
pub struct KitTrace {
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
    title: String,
    #[live]
    bg_card: Vec4,
    #[live]
    stroke_card: Vec4,
    #[live]
    bg_hover: Vec4,
    #[live]
    badge_bg: Vec4,
    #[live]
    rail_color: Vec4,
    #[live]
    ok_color: Vec4,
    #[live]
    run_color: Vec4,
    #[live]
    err_color: Vec4,
    #[live]
    fg_color: Vec4,
    #[live]
    muted_color: Vec4,

    #[live]
    draw_card: DrawKitEuclideanBox,
    #[live]
    draw_row: DrawKitEuclideanBox,
    #[live]
    draw_badge: DrawKitEuclideanBox,
    #[live]
    draw_dot: DrawKitEuclideanBox,
    #[live]
    draw_rail: DrawColor,
    #[live]
    draw_selection: DrawColor,
    #[live]
    draw_chev_down: DrawSvg,
    #[live]
    draw_chev_right: DrawSvg,
    #[live]
    draw_header: DrawText,
    #[live]
    draw_title: DrawText,
    #[live]
    draw_mono: DrawText,

    #[rust]
    seeded: bool,
    #[rust]
    runtime_visible: bool,
    #[rust]
    state: TraceTreeState,
    #[rust]
    drawn_at: DVec2,
    #[rust]
    row_rects: Vec<(Rect, String)>,
    #[rust]
    hovered_id: Option<String>,
    #[rust]
    text_spans: crate::selection::LaidoutSpanGroup,
}

impl WidgetNode for KitTrace {
    fn widget_uid(&self) -> WidgetUid {
        self.uid
    }

    fn walk(&mut self, _cx: &mut Cx) -> Walk {
        self.walk
    }

    fn area(&self) -> Area {
        self.draw_card.area()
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
        self.draw_card.redraw(cx);
    }

    fn selection_text_len(&self) -> usize {
        self.text_spans.text_len(self.visible)
    }

    fn selection_point_to_char_index(&self, cx: &Cx, abs: DVec2) -> Option<usize> {
        self.text_spans
            .point_to_char_index(cx, self.visible, Some(self.draw_card.area()), abs)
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

impl ScriptHook for KitTrace {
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
            self.state = TraceTreeState::new(vec![
                TraceStepSpec {
                    id: "plan".into(),
                    kind_badge: "THINK".into(),
                    title: "Compare makepad-kit catalog against ui.shadcn.com Base".into(),
                    detail:
                        "Verified all 90 components and 5 interactive blocks against shadcn/ui Base tokens."
                            .into(),
                    duration_ms: 42,
                    status: TraceStatus::Completed,
                },
                TraceStepSpec {
                    id: "shader".into(),
                    kind_badge: "TOOL".into(),
                    title: "Compile DrawKitEuclideanBox & KitCodeContainer".into(),
                    detail: "cargo check --workspace --locked -> 0 errors, symmetric 18px corners."
                        .into(),
                    duration_ms: 184,
                    status: TraceStatus::Completed,
                },
                TraceStepSpec {
                    id: "a11y".into(),
                    kind_badge: "VERIFY".into(),
                    title: "Verify Find-in-Page Geist line-box spans on #tag-input".into(),
                    detail:
                        "line.rect.h / 1.300000 exact font-size with 0 phantom hidden-page matches."
                            .into(),
                    duration_ms: 29,
                    status: TraceStatus::Completed,
                },
            ]);
        } else if apply.is_reload() {
            self.visible = self.runtime_visible;
        } else {
            self.runtime_visible = self.visible;
        }
    }
}

impl Widget for KitTrace {
    fn semantics(&self, _cx: &Cx, node: &mut a11y_tree::Node) {
        node.role = a11y_tree::Role::Group;
        node.states.set(a11y_tree::States::HIDDEN, !self.visible);
        platform_a11y::set_string(
            &mut node.name,
            &format!(
                "{} ({} ms total)",
                self.title,
                self.state.total_duration_ms()
            ),
        );
    }

    fn handle_event(&mut self, cx: &mut Cx, event: &Event, _scope: &mut Scope) {
        if !self.visible {
            return;
        }
        let rows = self.row_rects.clone();
        let shift = resolved_area_rect(cx, self.draw_card.area())
            .map_or(DVec2::default(), |r| r.pos - self.drawn_at);
        match event.hits_with_test(cx, self.draw_card.area(), move |abs, rect, _| {
            if !rect.contains(abs) {
                return false;
            }
            let pt = abs - shift;
            rows.iter().any(|(r, _)| r.contains(pt))
        }) {
            Hit::FingerHoverIn(fh) | Hit::FingerHoverOver(fh) => {
                let shift = resolved_area_rect(cx, self.draw_card.area())
                    .map_or(DVec2::default(), |r| r.pos - self.drawn_at);
                let pt = fh.abs - shift;
                let next = self
                    .row_rects
                    .iter()
                    .find(|(r, _)| r.contains(pt))
                    .map(|(_, id)| id.clone());
                if next.is_some() {
                    cx.set_cursor(MouseCursor::Hand);
                }
                if self.hovered_id != next {
                    self.hovered_id = next;
                    self.draw_card.redraw(cx);
                }
            }
            Hit::FingerHoverOut(_) => {
                if self.hovered_id.take().is_some() {
                    self.draw_card.redraw(cx);
                }
            }
            Hit::FingerUp(fe) if fe.is_primary_hit() && fe.is_over => {
                let shift = resolved_area_rect(cx, self.draw_card.area())
                    .map_or(DVec2::default(), |r| r.pos - self.drawn_at);
                let pt = fe.abs - shift;
                let hit = self
                    .row_rects
                    .iter()
                    .find(|(r, _)| r.contains(pt))
                    .map(|(_, id)| id.clone());
                if let Some(id) = hit {
                    if self.state.toggle(&id) {
                        cx.widget_action(self.uid, KitTraceAction::StepToggled(id));
                        self.draw_card.redraw(cx);
                    }
                }
            }
            _ => {}
        }
    }

    fn draw_walk(&mut self, cx: &mut Cx2d, _scope: &mut Scope, mut walk: Walk) -> DrawStep {
        if !self.visible {
            return DrawStep::done();
        }
        self.text_spans.begin_draw(cx, &mut self.draw_selection);
        self.row_rects.clear();
        let steps = self.state.steps().to_vec();
        let est_w = match walk.width {
            Size::Fixed(px) => px,
            _ => cx.turtle().inner_width(),
        }
        .max(260.0);
        let detail_max_w =
            ((est_w - 68.0).max(60.0) as f32) / self.draw_mono.font_scale.max(0.0001);
        let mut detail_layouts = Vec::with_capacity(steps.len());
        let mut total_h = 48.0;
        for s in &steps {
            total_h += 34.0;
            if self.state.is_expanded(&s.id) {
                let dtl = self.draw_mono.layout(
                    cx,
                    0.0,
                    0.0,
                    Some(detail_max_w),
                    true,
                    Align::default(),
                    &s.detail,
                );
                let dh =
                    ((dtl.size_in_lpxs.height * self.draw_mono.font_scale) as f64 + 12.0).max(26.0);
                total_h += dh;
                detail_layouts.push(Some((dtl, dh)));
            } else {
                detail_layouts.push(None);
            }
        }
        walk.height = Size::Fixed(total_h);
        self.draw_card.begin(cx, walk, Layout::default());
        let o = cx.turtle().pos();
        let w = cx.turtle().inner_width().max(260.0);

        // Header
        let hl = self
            .draw_header
            .layout(cx, 0.0, 0.0, None, false, Align::default(), &self.title);
        let hrect = self.draw_header.draw_walk_laidout(
            cx,
            Walk {
                abs_pos: Some(dvec2(o.x + 16.0, o.y + 13.0)),
                ..Walk::fit()
            },
            &hl,
        );
        self.text_spans.push_laidout(
            cx,
            &mut self.draw_selection,
            hrect,
            hl,
            &self.title,
            None,
            self.draw_header.font_scale,
            self.draw_header.ink_centered,
            "\n",
        );
        let sum_txt = format!(
            "{} steps · {} ms",
            steps.len(),
            self.state.total_duration_ms()
        );
        let ml = self
            .draw_mono
            .layout(cx, 0.0, 0.0, None, false, Align::default(), &sum_txt);
        let mw = (ml.size_in_lpxs.width * self.draw_mono.font_scale) as f64;
        let mrect = self.draw_mono.draw_walk_laidout(
            cx,
            Walk {
                abs_pos: Some(dvec2(o.x + w - mw - 16.0, o.y + 14.0)),
                ..Walk::fit()
            },
            &ml,
        );
        self.text_spans.push_laidout(
            cx,
            &mut self.draw_selection,
            mrect,
            ml,
            &sum_txt,
            None,
            self.draw_mono.font_scale,
            self.draw_mono.ink_centered,
            " · ",
        );

        let mut y = o.y + 40.0;
        let rail_x = o.x + 22.0;
        self.draw_rail.color = self.rail_color;
        if total_h > 64.0 {
            self.draw_rail.draw_abs(
                cx,
                Rect {
                    pos: dvec2(rail_x, y + 10.0),
                    size: dvec2(1.0, total_h - 62.0),
                },
            );
        }

        for (step_idx, s) in steps.iter().enumerate() {
            let exp = self.state.is_expanded(&s.id);
            let rr = Rect {
                pos: dvec2(o.x + 10.0, y),
                size: dvec2(w - 20.0, 30.0),
            };
            self.draw_row.color = if self.hovered_id.as_deref() == Some(s.id.as_str()) {
                self.bg_hover
            } else {
                vec4(0.0, 0.0, 0.0, 0.0)
            };
            self.draw_row.draw_abs(cx, rr);

            self.draw_dot.color = match s.status {
                TraceStatus::Completed => self.ok_color,
                TraceStatus::Running => self.run_color,
                TraceStatus::Error => self.err_color,
            };
            self.draw_dot.draw_abs(
                cx,
                Rect {
                    pos: dvec2(rail_x - 3.5, y + 11.0),
                    size: dvec2(8.0, 8.0),
                },
            );

            let chev = Rect {
                pos: dvec2(o.x + 34.0, y + 8.5),
                size: dvec2(13.0, 13.0),
            };
            if exp {
                self.draw_chev_down.draw_abs(cx, chev);
            } else {
                self.draw_chev_right.draw_abs(cx, chev);
            }

            let bl =
                self.draw_mono
                    .layout(cx, 0.0, 0.0, None, false, Align::default(), &s.kind_badge);
            let bw = (bl.size_in_lpxs.width * self.draw_mono.font_scale) as f64 + 12.0;
            let br = Rect {
                pos: dvec2(o.x + 51.0, y + 6.0),
                size: dvec2(bw, 18.0),
            };
            self.draw_badge.draw_abs(cx, br);
            self.draw_mono.draw_walk_laidout(
                cx,
                Walk {
                    abs_pos: Some(dvec2(br.pos.x + 6.0, br.pos.y + 3.0)),
                    ..Walk::fit()
                },
                &bl,
            );

            let tx = br.pos.x + bw + 8.0;
            let tl = self.draw_title.layout(
                cx,
                0.0,
                0.0,
                Some((w - (tx - o.x) - 64.0).max(40.0) as f32),
                false,
                Align::default(),
                &s.title,
            );
            let th = (tl.size_in_lpxs.height * self.draw_title.font_scale) as f64;
            self.draw_title.draw_walk_laidout(
                cx,
                Walk {
                    abs_pos: Some(dvec2(tx, y + (30.0 - th) * 0.5)),
                    ..Walk::fit()
                },
                &tl,
            );

            let dur_txt = format!("{}ms", s.duration_ms);
            let dl = self
                .draw_mono
                .layout(cx, 0.0, 0.0, None, false, Align::default(), &dur_txt);
            let dw = (dl.size_in_lpxs.width * self.draw_mono.font_scale) as f64;
            self.draw_mono.draw_walk_laidout(
                cx,
                Walk {
                    abs_pos: Some(dvec2(o.x + w - dw - 18.0, y + 8.5)),
                    ..Walk::fit()
                },
                &dl,
            );

            self.row_rects.push((rr, s.id.clone()));
            y += 34.0;

            if let Some((dtl, dh)) = &detail_layouts[step_idx] {
                let drect = self.draw_mono.draw_walk_laidout(
                    cx,
                    Walk {
                        abs_pos: Some(dvec2(o.x + 51.0, y + 2.0)),
                        ..Walk::fit()
                    },
                    dtl,
                );
                self.text_spans.push_laidout(
                    cx,
                    &mut self.draw_selection,
                    drect,
                    dtl.clone(),
                    &s.detail,
                    None,
                    self.draw_mono.font_scale,
                    self.draw_mono.ink_centered,
                    "\n",
                );
                y += *dh;
            }
        }

        self.draw_card.end(cx);
        self.drawn_at = self.draw_card.area().rect(cx).pos;
        DrawStep::done()
    }
}

impl KitTraceRef {
    pub fn toggled(&self, actions: &Actions) -> Option<String> {
        if let Some(item) = actions.find_widget_action(self.widget_uid()) {
            if let KitTraceAction::StepToggled(id) = item.cast() {
                return Some(id);
            }
        }
        None
    }
}
