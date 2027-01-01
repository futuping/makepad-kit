//! `shadcn/ui Base` file/media attachment card & chip (`KitAttachment`, `KitAttachmentChip`,
//! `features = ["dropzone"]`), backed by `makepad_kit_model::{AttachmentPhase, format_byte_size}`:
//! - Displays file extension badge (`PDF`, `PNG`, `RS`, `ZIP`), filename, formatted byte size,
//!   inline upload progress bar (`0..=100%`), failed retry action, and remove `×` button.

use crate::{
    components::{code_block::DrawKitEuclideanBox, host::resolved_area_rect},
    makepad_widgets::{makepad_draw::DrawSvg, makepad_platform::a11y as platform_a11y, *},
    navigation,
};
pub use makepad_kit_model::{format_byte_size, AttachmentPhase};

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum KitAttachmentAction {
    #[default]
    None,
    Opened(String),
    RetryRequested(String),
    Removed(String),
}

script_mod! {
    use mod.prelude.widgets_internal.*
    use mod.widgets.*
    let p = mod.kit.palette

    mod.kit.KitAttachmentBase = #(KitAttachment::register_widget(vm))
    mod.kit.KitAttachment = set_type_default() do mod.kit.KitAttachmentBase{
        width: 296.0
        height: 54.0
        clip_x: false
        clip_y: false
        compact: false
        file_id: "spec-pdf"
        filename: "makepad-shadcn-spec.pdf"
        ext_badge: "PDF"
        byte_size: 2458624
        phase_code: 0
        progress_pct: 100
        bg_card: p.card
        bg_hover: p.ghost_hover
        stroke_card: p.card_stroke
        badge_bg: p.secondary
        progress_track: p.secondary
        progress_fill: p.primary
        danger_color: p.destructive_ink
        fg_color: p.foreground
        muted_color: p.muted
        ring_color: p.halo

        draw_card +: {
            color: p.card
            border_color: p.card_stroke
            border_size: 1.0
            border_radius: 12.0
            top_stage_mode: 0.0
        }
        draw_badge +: {
            color: p.secondary
            border_color: p.outline_stroke
            border_size: 1.0
            border_radius: 8.0
            top_stage_mode: 0.0
        }
        draw_btn +: {
            color: #0000
            border_color: #0000
            border_size: 0.0
            border_radius: 6.0
            top_stage_mode: 0.0
        }
        draw_bar +: {
            color: p.primary
            border_color: #0000
            border_size: 0.0
            border_radius: 2.0
            top_stage_mode: 0.0
        }
        draw_close +: {
            svg: mod.kit.icons.close
            color: p.muted
        }
        draw_selection +: {
            draw_call_group: @selection
            color: p.selection
        }
        draw_ext_text +: {
            color: p.foreground
            text_style: mod.kit.mono{ font_size: 8.75, line_spacing: 1.0 }
        }
        draw_name_text +: {
            color: p.foreground
            text_style: mod.kit.medium{ font_size: 10.25, line_spacing: 1.15 }
        }
        draw_meta_text +: {
            color: p.muted
            text_style: mod.kit.regular{ font_size: 9.0, line_spacing: 1.1 }
        }
    }

    mod.kit.KitAttachmentChip = mod.kit.KitAttachment{
        width: 224.0
        height: 36.0
        compact: true
    }
}

#[derive(Script, WidgetRef, WidgetSet, WidgetRegister)]
pub struct KitAttachment {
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
    compact: bool,
    #[live]
    file_id: String,
    #[live]
    filename: String,
    #[live]
    ext_badge: String,
    #[live(0)]
    byte_size: u64,
    #[live(0)]
    phase_code: u32,
    #[live(100)]
    progress_pct: u32,

    #[live]
    bg_card: Vec4,
    #[live]
    bg_hover: Vec4,
    #[live]
    stroke_card: Vec4,
    #[live]
    badge_bg: Vec4,
    #[live]
    progress_track: Vec4,
    #[live]
    progress_fill: Vec4,
    #[live]
    danger_color: Vec4,
    #[live]
    fg_color: Vec4,
    #[live]
    muted_color: Vec4,
    #[live]
    ring_color: Vec4,

    #[live]
    draw_card: DrawKitEuclideanBox,
    #[live]
    draw_selection: DrawColor,
    #[live]
    draw_badge: DrawKitEuclideanBox,
    #[live]
    draw_btn: DrawKitEuclideanBox,
    #[live]
    draw_bar: DrawKitEuclideanBox,
    #[live]
    draw_close: DrawSvg,
    #[live]
    draw_ext_text: DrawText,
    #[live]
    draw_name_text: DrawText,
    #[live]
    draw_meta_text: DrawText,

    #[rust]
    seeded: bool,
    #[rust]
    runtime_visible: bool,
    #[rust]
    phase: AttachmentPhase,
    #[rust]
    drawn_at: DVec2,
    #[rust]
    remove_rect: Rect,
    #[rust]
    retry_rect: Option<Rect>,
    #[rust]
    hovered_remove: bool,
    #[rust]
    focus_visible: bool,
    #[rust]
    text_spans: crate::selection::LaidoutSpanGroup,
}

impl WidgetNode for KitAttachment {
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
            if !visible {
                self.text_spans.clear();
            }
            self.draw_card.redraw(cx);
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

impl ScriptHook for KitAttachment {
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
            self.phase = match self.phase_code {
                1 => AttachmentPhase::Uploading(self.progress_pct.min(100) as u8),
                2 => AttachmentPhase::Failed,
                _ => AttachmentPhase::Ready,
            };
        } else if apply.is_reload() {
            self.visible = self.runtime_visible;
        } else {
            self.runtime_visible = self.visible;
        }
    }
}

impl KitAttachment {
    pub fn set_phase(&mut self, cx: &mut Cx, phase: AttachmentPhase) {
        self.phase = phase;
        self.draw_card.redraw(cx);
    }

    pub fn phase(&self) -> AttachmentPhase {
        self.phase
    }

    fn local_point(&self, cx: &Cx, abs: DVec2) -> DVec2 {
        let shift = resolved_area_rect(cx, self.draw_card.area())
            .map_or(DVec2::default(), |r| r.pos - self.drawn_at);
        abs - shift
    }
}

impl Widget for KitAttachment {
    fn semantics(&self, _cx: &Cx, node: &mut a11y_tree::Node) {
        node.role = a11y_tree::Role::Group;
        node.states.set(a11y_tree::States::FOCUSABLE, self.visible);
        node.states.set(a11y_tree::States::HIDDEN, !self.visible);
        let size_s = format_byte_size(self.byte_size);
        let st = match self.phase {
            AttachmentPhase::Ready => size_s,
            AttachmentPhase::Uploading(p) => format!("{size_s}, uploading {p}%"),
            AttachmentPhase::Failed => format!("{size_s}, upload failed"),
        };
        platform_a11y::set_string(&mut node.name, &format!("{} ({st})", self.filename));
    }

    fn handle_event(&mut self, cx: &mut Cx, event: &Event, _scope: &mut Scope) {
        if !self.visible {
            return;
        }
        if let Event::KeyFocus(kf) = event {
            let area = self.draw_card.area();
            if kf.focus == area || kf.prev == area {
                self.focus_visible = kf.focus == area && navigation::is_keyboard_modality(cx);
                self.draw_card.redraw(cx);
            }
        }
        if !self.draw_card.area().is_empty() && cx.has_key_focus(self.draw_card.area()) {
            if let Event::TextCopy(tc) = event {
                if tc.response.borrow().is_none() {
                    let txt = self.text_spans.get_full_text(self.visible);
                    if !txt.is_empty() {
                        *tc.response.borrow_mut() = Some(txt);
                    }
                }
            }
        }
        match event.hits(cx, self.draw_card.area()) {
            Hit::FingerHoverIn(fh) | Hit::FingerHoverOver(fh) => {
                cx.set_cursor(MouseCursor::Hand);
                let pt = self.local_point(cx, fh.abs);
                let hr = self.remove_rect.contains(pt);
                if hr != self.hovered_remove {
                    self.hovered_remove = hr;
                    self.draw_card.redraw(cx);
                }
            }
            Hit::FingerHoverOut(_) => {
                if self.hovered_remove {
                    self.hovered_remove = false;
                    self.draw_card.redraw(cx);
                }
            }
            Hit::FingerDown(fe) if fe.is_primary_hit() => {
                self.focus_visible = false;
                cx.set_key_focus(self.draw_card.area());
            }
            Hit::FingerUp(fe) if fe.is_primary_hit() && fe.is_over => {
                let pt = self.local_point(cx, fe.abs);
                if self.remove_rect.contains(pt) {
                    cx.widget_action(self.uid, KitAttachmentAction::Removed(self.file_id.clone()));
                } else if self.retry_rect.is_some_and(|r| r.contains(pt)) {
                    cx.widget_action(
                        self.uid,
                        KitAttachmentAction::RetryRequested(self.file_id.clone()),
                    );
                } else {
                    cx.widget_action(self.uid, KitAttachmentAction::Opened(self.file_id.clone()));
                }
            }
            Hit::KeyDown(ke) if !ke.is_repeat => match ke.key_code {
                KeyCode::KeyC
                    if (ke.modifiers.logo || ke.modifiers.control)
                        && !ke.modifiers.alt
                        && !ke.modifiers.shift =>
                {
                    let txt = self.text_spans.get_full_text(self.visible);
                    if !txt.is_empty() {
                        cx.copy_to_clipboard(&txt);
                    }
                }
                KeyCode::Delete | KeyCode::Backspace => {
                    cx.widget_action(self.uid, KitAttachmentAction::Removed(self.file_id.clone()));
                }
                KeyCode::ReturnKey | KeyCode::Space => {
                    if self.phase == AttachmentPhase::Failed {
                        cx.widget_action(
                            self.uid,
                            KitAttachmentAction::RetryRequested(self.file_id.clone()),
                        );
                    } else {
                        cx.widget_action(
                            self.uid,
                            KitAttachmentAction::Opened(self.file_id.clone()),
                        );
                    }
                }
                _ => {}
            },
            _ => {}
        }
    }

    fn draw_walk(&mut self, cx: &mut Cx2d, _scope: &mut Scope, walk: Walk) -> DrawStep {
        if !self.visible {
            self.text_spans.clear();
            return DrawStep::done();
        }
        self.retry_rect = None;
        self.text_spans.begin_draw(cx, &mut self.draw_selection);
        let focused = self.focus_visible
            && !self.draw_card.area().is_empty()
            && cx.cx.cx.has_key_focus(self.draw_card.area());
        self.draw_card.border_color = if focused {
            self.ring_color
        } else if self.phase == AttachmentPhase::Failed {
            self.danger_color
        } else {
            self.stroke_card
        };
        self.draw_card.border_size = if focused { 2.0 } else { 1.0 };
        self.draw_card.begin(cx, walk, Layout::default());
        let o = cx.turtle().pos();
        let w = cx.turtle().inner_width().max(180.0);
        let h = if self.compact { 36.0 } else { 54.0 };

        // Extension badge
        let bs = if self.compact { 24.0 } else { 36.0 };
        let br = Rect {
            pos: dvec2(o.x + 8.0, o.y + (h - bs) * 0.5),
            size: dvec2(bs + 4.0, bs),
        };
        self.draw_badge.draw_abs(cx, br);
        let el =
            self.draw_ext_text
                .layout(cx, 0.0, 0.0, None, false, Align::default(), &self.ext_badge);
        let ew = (el.size_in_lpxs.width * self.draw_ext_text.font_scale) as f64;
        let eh = (el.size_in_lpxs.height * self.draw_ext_text.font_scale) as f64;
        let er = self.draw_ext_text.draw_walk_laidout(
            cx,
            Walk {
                abs_pos: Some(dvec2(
                    br.pos.x + (br.size.x - ew) * 0.5,
                    br.pos.y + (br.size.y - eh) * 0.5,
                )),
                ..Walk::fit()
            },
            &el,
        );
        self.text_spans.push_laidout(
            cx,
            &mut self.draw_selection,
            er,
            el,
            &self.ext_badge,
            None,
            self.draw_ext_text.font_scale,
            false,
            " ",
        );

        let tx = br.pos.x + br.size.x + 10.0;
        let max_tw = (w - (tx - o.x) - 38.0).max(40.0);
        let nl = self.draw_name_text.layout(
            cx,
            0.0,
            0.0,
            Some(max_tw as f32),
            false,
            Align::default(),
            &self.filename,
        );
        let nh = (nl.size_in_lpxs.height * self.draw_name_text.font_scale) as f64;
        let ny = if self.compact {
            o.y + (h - nh) * 0.5
        } else {
            o.y + 9.0
        };
        let nr = self.draw_name_text.draw_walk_laidout(
            cx,
            Walk {
                abs_pos: Some(dvec2(tx, ny)),
                ..Walk::fit()
            },
            &nl,
        );
        self.text_spans.push_laidout(
            cx,
            &mut self.draw_selection,
            nr,
            nl,
            &self.filename,
            None,
            self.draw_name_text.font_scale,
            false,
            "\t",
        );

        if !self.compact {
            let size_s = format_byte_size(self.byte_size);
            let meta = match self.phase {
                AttachmentPhase::Ready => format!("{size_s} · Ready"),
                AttachmentPhase::Uploading(p) => format!("{size_s} · Uploading {p}%"),
                AttachmentPhase::Failed => format!("{size_s} · Failed — Click Retry"),
            };
            self.draw_meta_text.color = if self.phase == AttachmentPhase::Failed {
                self.danger_color
            } else {
                self.muted_color
            };
            let ml = self.draw_meta_text.layout(
                cx,
                0.0,
                0.0,
                Some(max_tw as f32),
                false,
                Align::default(),
                &meta,
            );
            let mr = self.draw_meta_text.draw_walk_laidout(
                cx,
                Walk {
                    abs_pos: Some(dvec2(tx, o.y + 27.0)),
                    ..Walk::fit()
                },
                &ml,
            );
            self.text_spans.push_laidout(
                cx,
                &mut self.draw_selection,
                mr,
                ml,
                &meta,
                None,
                self.draw_meta_text.font_scale,
                false,
                " · ",
            );
            if self.phase == AttachmentPhase::Failed {
                self.retry_rect = Some(Rect {
                    pos: dvec2(tx, o.y + 24.0),
                    size: dvec2(max_tw, 20.0),
                });
            }
            if let AttachmentPhase::Uploading(pct) = self.phase {
                let track = Rect {
                    pos: dvec2(tx, o.y + 44.0),
                    size: dvec2(max_tw, 3.5),
                };
                self.draw_bar.color = self.progress_track;
                self.draw_bar.draw_abs(cx, track);
                let fill_w = max_tw * (pct.min(100) as f64 / 100.0);
                self.draw_bar.color = self.progress_fill;
                self.draw_bar.draw_abs(
                    cx,
                    Rect {
                        pos: track.pos,
                        size: dvec2(fill_w.max(3.0), 3.5),
                    },
                );
            }
        }

        // Remove `×` button
        self.remove_rect = Rect {
            pos: dvec2(o.x + w - 30.0, o.y + (h - 22.0) * 0.5),
            size: dvec2(22.0, 22.0),
        };
        self.draw_btn.color = if self.hovered_remove {
            self.bg_hover
        } else {
            vec4(0.0, 0.0, 0.0, 0.0)
        };
        self.draw_btn.draw_abs(cx, self.remove_rect);
        self.draw_close.draw_abs(
            cx,
            Rect {
                pos: dvec2(self.remove_rect.pos.x + 4.5, self.remove_rect.pos.y + 4.5),
                size: dvec2(13.0, 13.0),
            },
        );

        self.draw_card.end(cx);
        self.drawn_at = self.draw_card.area().rect(cx).pos;
        cx.add_nav_stop(self.draw_card.area(), NavRole::TextInput, Inset::default());
        DrawStep::done()
    }
}

impl KitAttachmentRef {
    pub fn set_phase(&self, cx: &mut Cx, phase: AttachmentPhase) {
        if let Some(mut inner) = self.borrow_mut() {
            inner.set_phase(cx, phase);
        }
    }

    pub fn action(&self, actions: &Actions) -> Option<KitAttachmentAction> {
        actions
            .find_widget_action(self.widget_uid())
            .map(|item| item.cast::<KitAttachmentAction>())
            .filter(|a| !matches!(a, KitAttachmentAction::None))
    }
}
