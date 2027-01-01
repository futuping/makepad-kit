//! Safe, host-gated Markdown & code viewer (`K-048 KitMarkdownView`, `features = ["rich-text"]`).
//!
//! Renders CommonMark-subset headings, CJK/Latin wrapped paragraphs, lists, blockquotes,
//! numbered code blocks with line-number-free clipboard copy, and keyboard-accessible link
//! & resource intents:
//! - Never executes embedded `<script>` / `<iframe>` or arbitrary local `file://` / `..` paths.
//! - Bad links (`javascript:...`) and blocked resources degrade locally without blocking sibling
//!   paragraphs, code blocks, or valid links.
//! - Switching documents increments `doc_epoch` and clears previous slots immediately so stale
//!   content never flashes back.
use crate::makepad_widgets::*;
pub use makepad_kit_model::{
    classify_markdown_url, plain_text_of_spans, sample_c3_markdown_primary,
    sample_c3_markdown_secondary, MarkdownBlock, MarkdownCodeBlock, MarkdownDocument,
    MarkdownLinkSpec, MarkdownResourceSpec, MarkdownSpan, MarkdownUrlSafety,
};

#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub enum KitMarkdownViewAction {
    #[default]
    None,
    LinkActivated {
        link_id: String,
        url: String,
        safety: MarkdownUrlSafety,
    },
    LinkBlocked {
        link_id: String,
        raw_url: String,
        safety: MarkdownUrlSafety,
    },
    ResourceRequested {
        resource_id: String,
        src: String,
        alt: String,
    },
    CodeCopied {
        block_id: String,
        language: String,
        code: String,
    },
}

script_mod! {
    use mod.prelude.widgets_internal.*
    use mod.widgets.*
    let p = mod.kit.palette

    mod.kit.DrawKitMarkdownCardBase = #(DrawKitMarkdownCard::script_component(vm))
    set_type_default() do #(DrawKitMarkdownCard::script_shader(vm)){
        ..mod.draw.DrawQuad
    }

    mod.kit.KitMarkdownViewBase = #(KitMarkdownView::register_widget(vm))
    mod.kit.KitMarkdownView = set_type_default() do mod.kit.KitMarkdownViewBase{
        width: Fill
        height: Fit
        flow: Down
        padding: 16.0
        spacing: 12.0
        clip_x: false
        clip_y: false
        visible: true
        markdown: ""
        a11y_name: "Markdown document"

        link_template: mod.kit.KitButtonLink{
            height: 24.0
            padding: Inset{ left: 4.0 right: 4.0 top: 0.0 bottom: 0.0 }
            text: "Link"
        }
        blocked_link_template: mod.kit.KitButtonOutline{
            height: 22.0
            draw_bg.border_radius: 6.0
            text: "Blocked link"
        }
        copy_btn_template: mod.kit.KitButtonGhost{
            height: 22.0
            draw_bg.border_radius: 6.0
            text: "Copy"
        }
        resource_btn_template: mod.kit.KitButtonOutline{
            height: 24.0
            draw_bg.border_radius: 6.0
            text: "Request resource"
        }

        draw_card +: {
            fill_color: p.card
            stroke_color: p.border
            accent_color: p.border
            radius: 10.0
            border_width: 1.0
            has_left_bar: 0.0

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
                var body = Pal.premul(self.fill_color) * in_cov
                if self.has_left_bar > 0.5 {
                    let bar_cov = clamp((3.0 - q.x) * dpi, 0.0, 1.0) * in_cov
                    body = body * (1.0 - bar_cov) + Pal.premul(self.accent_color) * bar_cov
                }
                return body + Pal.premul(self.stroke_color) * (out_cov - in_cov)
            }
        }

        draw_block +: {
            fill_color: p.secondary
            stroke_color: p.border
            accent_color: p.border
            radius: 8.0
            border_width: 1.0
            has_left_bar: 0.0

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
                var body = Pal.premul(self.fill_color) * in_cov
                if self.has_left_bar > 0.5 {
                    let bar_cov = clamp((3.0 - q.x) * dpi, 0.0, 1.0) * in_cov
                    body = body * (1.0 - bar_cov) + Pal.premul(self.accent_color) * bar_cov
                }
                return body + Pal.premul(self.stroke_color) * (out_cov - in_cov)
            }
        }

        draw_selection +: {
            draw_call_group: @selection
            color: p.selection
        }
        draw_h1 +: {
            ink_centered: false
            color_dither: 0.0
            color: p.foreground
            text_style: mod.kit.semibold{ font_size: 13.5 line_spacing: 1.25 }
        }
        draw_h2 +: {
            ink_centered: false
            color_dither: 0.0
            color: p.foreground
            text_style: mod.kit.semibold{ font_size: 11.5 line_spacing: 1.25 }
        }
        draw_body +: {
            ink_centered: false
            color_dither: 0.0
            color: p.foreground
            text_style: mod.kit.regular{ font_size: 10.25 line_spacing: 1.45 }
        }
        draw_muted +: {
            ink_centered: false
            color_dither: 0.0
            color: p.muted
            text_style: mod.kit.regular{ font_size: 9.5 line_spacing: 1.35 }
        }
        draw_code +: {
            ink_centered: false
            color_dither: 0.0
            color: p.foreground
            text_style: mod.kit.regular{ font_size: 9.25 line_spacing: 1.45 }
        }
        draw_gutter +: {
            ink_centered: false
            color_dither: 0.0
            color: p.muted
            text_style: mod.kit.regular{ font_size: 9.0 line_spacing: 1.45 }
        }

        surface_bg: p.card
        code_bg: p.secondary
        border_col: p.border
        quote_bar: p.muted
        warn_bg: p.destructive
        warn_stroke: p.invalid_stroke
        warn_ink: p.destructive_ink
        fg_ink: p.foreground
        muted_ink: p.muted
    }
}

#[derive(Script, ScriptHook)]
#[repr(C)]
pub struct DrawKitMarkdownCard {
    #[deref]
    draw_super: DrawQuad,
    #[live]
    pub fill_color: Vec4f,
    #[live]
    pub stroke_color: Vec4f,
    #[live]
    pub accent_color: Vec4f,
    #[live(10.0)]
    pub radius: f32,
    #[live(1.0)]
    pub border_width: f32,
    #[live]
    pub has_left_bar: f32,
}

#[derive(Script, WidgetRef, WidgetSet, WidgetRegister)]
pub struct KitMarkdownView {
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
    draw_card: DrawKitMarkdownCard,
    #[live]
    draw_block: DrawKitMarkdownCard,
    #[live]
    draw_selection: DrawColor,
    #[live]
    draw_h1: DrawText,
    #[live]
    draw_h2: DrawText,
    #[live]
    draw_body: DrawText,
    #[live]
    draw_muted: DrawText,
    #[live]
    draw_code: DrawText,
    #[live]
    draw_gutter: DrawText,

    #[live]
    surface_bg: Vec4f,
    #[live]
    code_bg: Vec4f,
    #[live]
    border_col: Vec4f,
    #[live]
    quote_bar: Vec4f,
    #[live]
    warn_bg: Vec4f,
    #[live]
    warn_stroke: Vec4f,
    #[live]
    warn_ink: Vec4f,
    #[live]
    fg_ink: Vec4f,
    #[live]
    muted_ink: Vec4f,

    #[live]
    link_template: ScriptObjectRef,
    #[live]
    blocked_link_template: ScriptObjectRef,
    #[live]
    copy_btn_template: ScriptObjectRef,
    #[live]
    resource_btn_template: ScriptObjectRef,

    #[live(true)]
    pub visible: bool,
    #[live]
    pub markdown: ArcStringMut,
    #[live]
    pub a11y_name: ArcStringMut,

    #[rust]
    doc: MarkdownDocument,
    #[rust]
    next_epoch: u64,
    #[rust]
    link_buttons: Vec<(MarkdownLinkSpec, WidgetRef)>,
    #[rust]
    copy_buttons: Vec<(MarkdownCodeBlock, WidgetRef)>,
    #[rust]
    resource_buttons: Vec<(MarkdownResourceSpec, WidgetRef)>,
    #[rust]
    last_copied_code: Option<String>,
    #[rust]
    seeded: bool,
    #[rust]
    runtime_visible: bool,
    #[rust]
    text_spans: crate::selection::LaidoutSpanGroup,
}

impl WidgetNode for KitMarkdownView {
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
        for (_, btn) in &self.link_buttons {
            btn.redraw(cx);
        }
        for (_, btn) in &self.copy_buttons {
            btn.redraw(cx);
        }
        for (_, btn) in &self.resource_buttons {
            btn.redraw(cx);
        }
    }

    fn children(&self, visit: &mut dyn FnMut(LiveId, WidgetRef)) {
        for (i, (_, btn)) in self.link_buttons.iter().enumerate() {
            visit(live_id_num!(md_lnk, i as u64), btn.clone());
        }
        for (i, (_, btn)) in self.copy_buttons.iter().enumerate() {
            visit(live_id_num!(md_cpy, i as u64), btn.clone());
        }
        for (i, (_, btn)) in self.resource_buttons.iter().enumerate() {
            visit(live_id_num!(md_res, i as u64), btn.clone());
        }
    }

    fn cancel_children_impl(&self, visit: &mut dyn FnMut(LiveId, WidgetRef)) -> bool {
        if !self.visible {
            return false;
        }
        self.children(visit);
        true
    }

    fn find_widgets_from_point(&self, cx: &Cx, point: DVec2, found: &mut dyn FnMut(&WidgetRef)) {
        for (_, btn) in &self.link_buttons {
            btn.find_widgets_from_point(cx, point, found);
        }
        for (_, btn) in &self.copy_buttons {
            btn.find_widgets_from_point(cx, point, found);
        }
        for (_, btn) in &self.resource_buttons {
            btn.find_widgets_from_point(cx, point, found);
        }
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

impl ScriptHook for KitMarkdownView {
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
        if !self.seeded {
            self.seeded = true;
            self.runtime_visible = self.visible;
            let initial = self.markdown.as_ref().to_owned();
            self.rebuild_document_with_vm(vm, &initial);
        } else if apply.is_reload() {
            self.visible = self.runtime_visible;
            let current = self.markdown.as_ref().to_owned();
            self.rebuild_document_with_vm(vm, &current);
        } else {
            self.runtime_visible = self.visible;
        }
    }
}

impl KitMarkdownView {
    fn rebuild_document_with_vm(&mut self, vm: &mut ScriptVm, source: &str) {
        self.next_epoch += 1;
        let parsed = MarkdownDocument::parse(source, self.next_epoch);
        self.link_buttons.clear();
        self.copy_buttons.clear();
        self.resource_buttons.clear();
        self.last_copied_code = None;

        for lnk in &parsed.links {
            let tpl = if lnk.safety.is_allowed() {
                self.link_template.as_object()
            } else {
                self.blocked_link_template.as_object()
            };
            let btn = WidgetRef::script_from_value(vm, tpl.into());
            let label = if lnk.safety.is_allowed() {
                format!("{} ↗", lnk.label)
            } else {
                format!("⚠ {} (Blocked)", lnk.label)
            };
            btn.set_text(vm.cx_mut(), &label);
            self.link_buttons.push((lnk.clone(), btn));
        }

        for cb in &parsed.code_blocks {
            let btn = WidgetRef::script_from_value(vm, self.copy_btn_template.as_object().into());
            let label = if cb.language.is_empty() {
                "Copy code".to_owned()
            } else {
                format!("Copy {}", cb.language)
            };
            btn.set_text(vm.cx_mut(), &label);
            self.copy_buttons.push((cb.clone(), btn));
        }

        for res in &parsed.resources {
            if res.safety.is_allowed() {
                let btn =
                    WidgetRef::script_from_value(vm, self.resource_btn_template.as_object().into());
                let label = if res.alt.is_empty() {
                    format!("Load {}", res.raw_src)
                } else {
                    format!("Load {}", res.alt)
                };
                btn.set_text(vm.cx_mut(), &label);
                self.resource_buttons.push((res.clone(), btn));
            }
        }

        self.doc = parsed;
    }

    /// Replaces the displayed Markdown atomically under a fresh `doc_epoch`, clearing all previous
    /// interactive slots so stale links/code blocks never flash back.
    pub fn set_markdown(&mut self, cx: &mut Cx, source: &str) {
        self.markdown.set(source);
        cx.with_vm(|vm| {
            self.rebuild_document_with_vm(vm, source);
        });
        cx.widget_tree_mark_dirty(self.uid);
        self.redraw(cx);
    }

    pub fn document(&self) -> &MarkdownDocument {
        &self.doc
    }

    pub fn last_copied_code(&self) -> Option<&str> {
        self.last_copied_code.as_deref()
    }

    fn format_spans_text(spans: &[MarkdownSpan]) -> String {
        let mut out = String::new();
        for sp in spans {
            match sp {
                MarkdownSpan::Plain(s) => out.push_str(s),
                MarkdownSpan::Bold(s) | MarkdownSpan::Italic(s) => out.push_str(s),
                MarkdownSpan::InlineCode(s) => {
                    out.push('`');
                    out.push_str(s);
                    out.push('`');
                }
                MarkdownSpan::Link(l) => {
                    out.push_str(&l.label);
                }
            }
        }
        out
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_wrapped_text(
        draw_text: &mut DrawText,
        draw_selection: &mut DrawColor,
        text_spans: Option<&mut crate::selection::LaidoutSpanGroup>,
        cx: &mut Cx2d,
        max_w: f64,
        color: Vec4f,
        text: &str,
    ) {
        if text.is_empty() {
            return;
        }
        draw_text.color = color;
        let laid = draw_text.layout(
            cx,
            0.0,
            0.0,
            Some(max_w.max(32.0) as f32),
            true,
            Align::default(),
            text,
        );
        let rect = draw_text.draw_walk_laidout(cx, Walk::fit(), &laid);
        if let Some(spans) = text_spans {
            spans.push_laidout(
                cx,
                draw_selection,
                rect,
                laid,
                text,
                None,
                draw_text.font_scale,
                draw_text.ink_centered,
                "\n",
            );
        }
    }
}

impl Widget for KitMarkdownView {
    fn is_interactive(&self) -> bool {
        false
    }

    fn semantics(&self, _cx: &Cx, node: &mut a11y_tree::Node) {
        node.role = a11y_tree::Role::Group;
        node.name.clear();
        if self.a11y_name.as_ref().is_empty() {
            node.name.push_str("Markdown document");
        } else {
            node.name.push_str(self.a11y_name.as_ref());
        }
        node.value = format!(
            "Epoch {} · {} blocks · {} links · {} code blocks",
            self.doc.epoch,
            self.doc.blocks.len(),
            self.doc.links.len(),
            self.doc.code_blocks.len()
        );
    }

    fn handle_event(&mut self, cx: &mut Cx, event: &Event, scope: &mut Scope) {
        if !self.visible {
            return;
        }

        let child_acts = cx.capture_actions(|cx| {
            for (_, btn) in &self.link_buttons {
                btn.handle_event(cx, event, scope);
            }
            for (_, btn) in &self.copy_buttons {
                btn.handle_event(cx, event, scope);
            }
            for (_, btn) in &self.resource_buttons {
                btn.handle_event(cx, event, scope);
            }
        });

        for (spec, btn) in &self.link_buttons {
            if btn.as_button().clicked(&child_acts) {
                if spec.safety.is_allowed() {
                    cx.widget_action(
                        self.uid,
                        KitMarkdownViewAction::LinkActivated {
                            link_id: spec.link_id.clone(),
                            url: spec.raw_url.clone(),
                            safety: spec.safety.clone(),
                        },
                    );
                } else {
                    cx.widget_action(
                        self.uid,
                        KitMarkdownViewAction::LinkBlocked {
                            link_id: spec.link_id.clone(),
                            raw_url: spec.raw_url.clone(),
                            safety: spec.safety.clone(),
                        },
                    );
                }
            }
        }

        for idx in 0..self.copy_buttons.len() {
            if self.copy_buttons[idx].1.as_button().clicked(&child_acts) {
                let cb = self.copy_buttons[idx].0.clone();
                // Copy ONLY `cb.raw_code` (strictly zero line numbers!).
                cx.copy_to_clipboard(&cb.raw_code);
                self.last_copied_code = Some(cb.raw_code.clone());
                self.copy_buttons[idx].1.set_text(cx, "Copied");
                self.redraw(cx);
                cx.widget_action(
                    self.uid,
                    KitMarkdownViewAction::CodeCopied {
                        block_id: cb.block_id,
                        language: cb.language,
                        code: cb.raw_code,
                    },
                );
            }
        }

        for (res, btn) in &self.resource_buttons {
            if btn.as_button().clicked(&child_acts) {
                cx.widget_action(
                    self.uid,
                    KitMarkdownViewAction::ResourceRequested {
                        resource_id: res.resource_id.clone(),
                        src: res.raw_src.clone(),
                        alt: res.alt.clone(),
                    },
                );
            }
        }
    }

    fn draw_walk(&mut self, cx: &mut Cx2d, scope: &mut Scope, walk: Walk) -> DrawStep {
        if !self.visible {
            return DrawStep::done();
        }
        self.text_spans.begin_draw(cx, &mut self.draw_selection);

        self.draw_card.fill_color = self.surface_bg;
        self.draw_card.stroke_color = self.border_col;
        self.draw_card.accent_color = self.border_col;
        self.draw_card.radius = 12.0;
        self.draw_card.border_width = 1.0;
        self.draw_card.has_left_bar = 0.0;
        self.draw_card.begin(cx, walk, self.layout);

        let avail_w = cx.turtle().inner_width();
        let max_w = if avail_w.is_finite() && avail_w > 40.0 {
            avail_w
        } else {
            520.0
        };

        let blocks = self.doc.blocks.clone();
        let mut link_cursor = 0usize;
        let mut copy_cursor = 0usize;
        let mut res_cursor = 0usize;

        for block in &blocks {
            match block {
                MarkdownBlock::Heading { level, text, spans } => {
                    if *level == 1 {
                        Self::draw_wrapped_text(
                            &mut self.draw_h1,
                            &mut self.draw_selection,
                            Some(&mut self.text_spans),
                            cx,
                            max_w,
                            self.fg_ink,
                            text,
                        );
                    } else {
                        Self::draw_wrapped_text(
                            &mut self.draw_h2,
                            &mut self.draw_selection,
                            Some(&mut self.text_spans),
                            cx,
                            max_w,
                            self.fg_ink,
                            text,
                        );
                    }
                    self.draw_inline_link_row(cx, scope, spans, &mut link_cursor);
                }
                MarkdownBlock::Paragraph { spans } => {
                    let body = Self::format_spans_text(spans);
                    Self::draw_wrapped_text(
                        &mut self.draw_body,
                        &mut self.draw_selection,
                        Some(&mut self.text_spans),
                        cx,
                        max_w,
                        self.fg_ink,
                        &body,
                    );
                    self.draw_inline_link_row(cx, scope, spans, &mut link_cursor);
                }
                MarkdownBlock::ListItem {
                    ordered_index,
                    spans,
                } => {
                    let prefix = match ordered_index {
                        Some(n) => format!("{n}. "),
                        None => "• ".to_owned(),
                    };
                    let body = format!("{prefix}{}", Self::format_spans_text(spans));
                    Self::draw_wrapped_text(
                        &mut self.draw_body,
                        &mut self.draw_selection,
                        Some(&mut self.text_spans),
                        cx,
                        (max_w - 8.0).max(32.0),
                        self.fg_ink,
                        &body,
                    );
                    self.draw_inline_link_row(cx, scope, spans, &mut link_cursor);
                }
                MarkdownBlock::Quote { spans } => {
                    self.draw_block.fill_color = self.code_bg;
                    self.draw_block.stroke_color = self.border_col;
                    self.draw_block.accent_color = self.quote_bar;
                    self.draw_block.radius = 6.0;
                    self.draw_block.border_width = 0.0;
                    self.draw_block.has_left_bar = 1.0;
                    self.draw_block.begin(
                        cx,
                        Walk::fill_fit(),
                        Layout {
                            flow: Flow::Down,
                            padding: Inset {
                                left: 12.0,
                                right: 10.0,
                                top: 8.0,
                                bottom: 8.0,
                            },
                            spacing: 6.0,
                            clip_x: false,
                            clip_y: false,
                            ..Layout::default()
                        },
                    );
                    let body = Self::format_spans_text(spans);
                    Self::draw_wrapped_text(
                        &mut self.draw_muted,
                        &mut self.draw_selection,
                        Some(&mut self.text_spans),
                        cx,
                        (max_w - 24.0).max(32.0),
                        self.muted_ink,
                        &body,
                    );
                    self.draw_inline_link_row(cx, scope, spans, &mut link_cursor);
                    self.draw_block.end(cx);
                }
                MarkdownBlock::Code(cb) => {
                    self.draw_block.fill_color = self.code_bg;
                    self.draw_block.stroke_color = self.border_col;
                    self.draw_block.radius = 8.0;
                    self.draw_block.border_width = 1.0;
                    self.draw_block.has_left_bar = 0.0;
                    self.draw_block.begin(
                        cx,
                        Walk::fill_fit(),
                        Layout {
                            flow: Flow::Down,
                            padding: Inset {
                                left: 10.0,
                                right: 10.0,
                                top: 10.0,
                                bottom: 10.0,
                            },
                            spacing: 8.0,
                            clip_x: false,
                            clip_y: false,
                            ..Layout::default()
                        },
                    );
                    // Code block header (`lang` on left via `defer_walk_turtle`, `Copy` button on right):
                    cx.begin_turtle(
                        Walk::fill_fit(),
                        Layout {
                            flow: Flow::right(),
                            align: Align { x: 0.0, y: 0.5 },
                            spacing: 8.0,
                            clip_x: false,
                            clip_y: false,
                            ..Layout::default()
                        },
                    );
                    let lang_slot = cx.defer_walk_turtle(Walk::fill_fit());
                    if let Some((_, btn)) = self.copy_buttons.get(copy_cursor) {
                        copy_cursor += 1;
                        let bw = btn.walk(cx);
                        let _ = btn.draw_walk(cx, scope, bw);
                    }
                    let lang_title = if cb.language.is_empty() {
                        "text"
                    } else {
                        cb.language.as_str()
                    };
                    if let Some(mut d) = lang_slot {
                        let d_walk = d.resolve(cx);
                        cx.begin_turtle(
                            d_walk,
                            Layout {
                                align: Align { x: 0.0, y: 0.5 },
                                clip_x: true,
                                clip_y: false,
                                ..Layout::default()
                            },
                        );
                        let dw = cx.turtle().inner_width().max(24.0);
                        Self::draw_wrapped_text(
                            &mut self.draw_muted,
                            &mut self.draw_selection,
                            None,
                            cx,
                            dw,
                            self.muted_ink,
                            lang_title,
                        );
                        cx.end_turtle();
                    }
                    cx.end_turtle();

                    // Separate visual line-number gutter + clipped code column:
                    cx.begin_turtle(
                        Walk::fill_fit(),
                        Layout {
                            flow: Flow::right(),
                            spacing: 10.0,
                            clip_x: true,
                            clip_y: false,
                            ..Layout::default()
                        },
                    );
                    let gutter = cb.numbered_gutter();
                    Self::draw_wrapped_text(
                        &mut self.draw_gutter,
                        &mut self.draw_selection,
                        None,
                        cx,
                        32.0,
                        self.muted_ink,
                        &gutter,
                    );
                    Self::draw_wrapped_text(
                        &mut self.draw_code,
                        &mut self.draw_selection,
                        Some(&mut self.text_spans),
                        cx,
                        (max_w - 64.0).max(48.0),
                        self.fg_ink,
                        &cb.raw_code,
                    );
                    cx.end_turtle();
                    self.draw_block.end(cx);
                }
                MarkdownBlock::Resource(res) => {
                    let allowed = res.safety.is_allowed();
                    self.draw_block.fill_color = if allowed { self.code_bg } else { self.warn_bg };
                    self.draw_block.stroke_color = if allowed {
                        self.border_col
                    } else {
                        self.warn_stroke
                    };
                    self.draw_block.radius = 8.0;
                    self.draw_block.border_width = 1.0;
                    self.draw_block.has_left_bar = 0.0;
                    self.draw_block.begin(
                        cx,
                        Walk::fill_fit(),
                        Layout {
                            flow: Flow::right(),
                            align: Align { x: 0.0, y: 0.5 },
                            padding: Inset {
                                left: 10.0,
                                right: 10.0,
                                top: 8.0,
                                bottom: 8.0,
                            },
                            spacing: 8.0,
                            clip_x: false,
                            clip_y: false,
                            ..Layout::default()
                        },
                    );
                    if allowed {
                        let sum_slot = cx.defer_walk_turtle(Walk::fill_fit());
                        if let Some((_, btn)) = self.resource_buttons.get(res_cursor) {
                            res_cursor += 1;
                            let bw = btn.walk(cx);
                            let _ = btn.draw_walk(cx, scope, bw);
                        }
                        if let Some(mut d) = sum_slot {
                            let d_walk = d.resolve(cx);
                            let summary = format!("Resource · {} ({})", res.alt, res.raw_src);
                            cx.begin_turtle(
                                d_walk,
                                Layout {
                                    align: Align { x: 0.0, y: 0.5 },
                                    clip_x: true,
                                    clip_y: false,
                                    ..Layout::default()
                                },
                            );
                            let dw = cx.turtle().inner_width().max(32.0);
                            Self::draw_wrapped_text(
                                &mut self.draw_muted,
                                &mut self.draw_selection,
                                Some(&mut self.text_spans),
                                cx,
                                dw,
                                self.fg_ink,
                                &summary,
                            );
                            cx.end_turtle();
                        }
                    } else {
                        let note = res.safety.degradation_note().unwrap_or("Blocked resource");
                        let msg = format!("⚠ {note}: {} ({})", res.alt, res.raw_src);
                        Self::draw_wrapped_text(
                            &mut self.draw_muted,
                            &mut self.draw_selection,
                            Some(&mut self.text_spans),
                            cx,
                            (max_w - 24.0).max(48.0),
                            self.warn_ink,
                            &msg,
                        );
                    }
                    self.draw_block.end(cx);
                }
                MarkdownBlock::SanitizedEmbedWarning { tag_summary } => {
                    self.draw_block.fill_color = self.warn_bg;
                    self.draw_block.stroke_color = self.warn_stroke;
                    self.draw_block.radius = 8.0;
                    self.draw_block.border_width = 1.0;
                    self.draw_block.has_left_bar = 0.0;
                    self.draw_block.begin(
                        cx,
                        Walk::fill_fit(),
                        Layout {
                            padding: Inset {
                                left: 10.0,
                                right: 10.0,
                                top: 6.0,
                                bottom: 6.0,
                            },
                            clip_x: false,
                            clip_y: false,
                            ..Layout::default()
                        },
                    );
                    Self::draw_wrapped_text(
                        &mut self.draw_muted,
                        &mut self.draw_selection,
                        Some(&mut self.text_spans),
                        cx,
                        (max_w - 24.0).max(48.0),
                        self.warn_ink,
                        &format!("⚠ {tag_summary}"),
                    );
                    self.draw_block.end(cx);
                }
                MarkdownBlock::ThematicBreak => {
                    self.draw_block.fill_color = self.border_col;
                    self.draw_block.stroke_color = self.border_col;
                    self.draw_block.radius = 0.0;
                    self.draw_block.border_width = 0.0;
                    self.draw_block.has_left_bar = 0.0;
                    self.draw_block
                        .draw_walk(cx, Walk::new(Size::fill(), Size::Fixed(1.0)));
                }
            }
        }

        self.draw_card.end(cx);
        self.area = self.draw_card.area();
        DrawStep::done()
    }
}

impl KitMarkdownView {
    fn draw_inline_link_row(
        &mut self,
        cx: &mut Cx2d,
        scope: &mut Scope,
        spans: &[MarkdownSpan],
        link_cursor: &mut usize,
    ) {
        let link_count = spans
            .iter()
            .filter(|sp| matches!(sp, MarkdownSpan::Link(_)))
            .count();
        if link_count == 0 {
            return;
        }
        cx.begin_turtle(
            Walk::fill_fit(),
            Layout {
                flow: Flow::right_wrap(),
                spacing: 6.0,
                clip_x: false,
                clip_y: false,
                ..Layout::default()
            },
        );
        for _ in 0..link_count {
            if let Some((_, btn)) = self.link_buttons.get(*link_cursor) {
                *link_cursor += 1;
                let bw = btn.walk(cx);
                let _ = btn.draw_walk(cx, scope, bw);
            }
        }
        cx.end_turtle();
    }
}

impl KitMarkdownViewRef {
    pub fn set_markdown(&self, cx: &mut Cx, source: &str) {
        if let Some(mut v) = self.borrow_mut() {
            v.set_markdown(cx, source);
        }
    }

    pub fn doc_epoch(&self) -> u64 {
        self.borrow().map(|v| v.document().epoch).unwrap_or(0)
    }

    pub fn last_copied_code(&self) -> Option<String> {
        self.borrow()
            .and_then(|v| v.last_copied_code().map(str::to_owned))
    }

    pub fn copy_button_area(&self, index: usize) -> Option<Area> {
        self.borrow()
            .and_then(|v| v.copy_buttons.get(index).map(|(_, b)| b.area()))
    }

    pub fn link_button_area(&self, index: usize) -> Option<Area> {
        self.borrow()
            .and_then(|v| v.link_buttons.get(index).map(|(_, b)| b.area()))
    }

    pub fn link_activated(&self, actions: &Actions) -> Option<(String, String, MarkdownUrlSafety)> {
        for act in actions.filter_widget_actions(self.widget_uid()) {
            if let KitMarkdownViewAction::LinkActivated {
                link_id,
                url,
                safety,
            } = act.cast()
            {
                return Some((link_id, url, safety));
            }
        }
        None
    }

    pub fn link_blocked(&self, actions: &Actions) -> Option<(String, String, MarkdownUrlSafety)> {
        for act in actions.filter_widget_actions(self.widget_uid()) {
            if let KitMarkdownViewAction::LinkBlocked {
                link_id,
                raw_url,
                safety,
            } = act.cast()
            {
                return Some((link_id, raw_url, safety));
            }
        }
        None
    }

    pub fn resource_requested(&self, actions: &Actions) -> Option<(String, String, String)> {
        for act in actions.filter_widget_actions(self.widget_uid()) {
            if let KitMarkdownViewAction::ResourceRequested {
                resource_id,
                src,
                alt,
            } = act.cast()
            {
                return Some((resource_id, src, alt));
            }
        }
        None
    }

    pub fn code_copied(&self, actions: &Actions) -> Option<(String, String, String)> {
        for act in actions.filter_widget_actions(self.widget_uid()) {
            if let KitMarkdownViewAction::CodeCopied {
                block_id,
                language,
                code,
            } = act.cast()
            {
                return Some((block_id, language, code));
            }
        }
        None
    }
}
