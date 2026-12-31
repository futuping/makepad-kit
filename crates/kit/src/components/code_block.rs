//! Selectable, 1-click-copyable `shadcn/ui Base` Code Block (`KitCodeBlock` & `KitCodeContainer`)
//! and true Euclidean circular-corner surface shader (`DrawKitEuclideanBox`).
//!
//! Guarantees:
//! 1. True Euclidean circular corner arcs (`length(max(d, 0)) - r`) snapped to device pixels so
//!    nested top (`PreviewStage`) and outer 4-corner (`ShowcaseFigure` / `CodeBox` / `KitCard`)
//!    surfaces share 100% identical corner curvature and single-pass translucent border alpha.
//! 2. Real mouse-drag selection, double-click word selection, triple-click line selection,
//!    `Cmd/Ctrl+A`, and `Cmd/Ctrl+C` / native browser `copy` event clipboard export — strictly
//!    excluding non-selectable gutter line numbers (`CodeNums`).
//! 3. Top-right `28×28` (`8px` radius) `[Copy]` icon button (`mod.kit.icons.copy` -> `check` for
//!    `1.6s`) exposed as an accessible semantic `Role::Button` part (`"Copy code"`).

use crate::makepad_widgets::{
    makepad_draw::{DrawQuad, DrawSvg},
    makepad_platform::a11y as platform_a11y,
    *,
};

#[derive(Script, ScriptHook, Debug)]
#[repr(C)]
pub struct DrawKitEuclideanBox {
    #[deref]
    pub draw_super: DrawQuad,
    #[live]
    pub color: Vec4,
    #[live]
    pub border_color: Vec4,
    #[live(1.0)]
    pub border_size: f32,
    #[live(14.0)]
    pub border_radius: f32,
    /// `0.0`: full 4-corner rounded box + outer 1px border.
    /// `1.0`: nested top stage inside an outer `DrawKitEuclideanBox` — fills only the inner
    /// top-rounded area (`inset = border_size`) and draws a single crisp `1px` bottom divider so
    /// translucent dark-mode borders are never double-composited on top corners.
    #[live(0.0)]
    pub top_stage_mode: f32,
}

#[derive(Clone, Debug, Default)]
pub enum KitCodeBlockAction {
    #[default]
    None,
    Copied(String),
}

pub fn format_code_with_line_numbers(raw: &str) -> (String, String) {
    let trimmed = raw.trim_matches('\n');
    if trimmed.is_empty() {
        return (" 1".to_owned(), String::new());
    }
    let lines: Vec<&str> = trimmed.lines().collect();
    let width = lines.len().to_string().len().max(2);
    let mut nums = String::new();
    for i in 1..=lines.len() {
        if i > 1 {
            nums.push('\n');
        }
        use std::fmt::Write as _;
        let _ = write!(nums, "{i:>width$}");
    }
    (nums, lines.join("\n"))
}

fn word_bounds_at_byte(text: &str, idx: usize) -> (usize, usize) {
    if text.is_empty() {
        return (0, 0);
    }
    let bytes = text.as_bytes();
    let mut pos = idx.min(bytes.len());
    if pos == bytes.len() && pos > 0 {
        pos -= 1;
    }
    while pos > 0 && !text.is_char_boundary(pos) {
        pos -= 1;
    }
    let ch = text[pos..].chars().next().unwrap_or(' ');
    let kind = |c: char| -> u8 {
        if c.is_alphanumeric() || c == '_' {
            1
        } else if c == '\n' {
            2
        } else if c.is_whitespace() {
            3
        } else {
            4
        }
    };
    let target = kind(ch);
    let mut start = pos;
    while start > 0 {
        let prev = text[..start]
            .char_indices()
            .next_back()
            .map(|(i, c)| (i, kind(c)));
        match prev {
            Some((i, k)) if k == target => start = i,
            _ => break,
        }
    }
    let mut end = pos + ch.len_utf8();
    while end < text.len() {
        let next = text[end..].chars().next().map(|c| (c.len_utf8(), kind(c)));
        match next {
            Some((len, k)) if k == target => end += len,
            _ => break,
        }
    }
    (start, end)
}

fn line_bounds_at_byte(text: &str, idx: usize) -> (usize, usize) {
    let mut clamped = idx.min(text.len());
    while clamped > 0 && !text.is_char_boundary(clamped) {
        clamped -= 1;
    }
    let start = text[..clamped].rfind('\n').map_or(0, |p| p + 1);
    let end = text[clamped..]
        .find('\n')
        .map_or(text.len(), |p| clamped + p);
    (start, end)
}

script_mod! {
    use mod.prelude.widgets_internal.*
    use mod.widgets.*
    let p = mod.kit.palette

    mod.kit.DrawKitEuclideanBoxBase = #(DrawKitEuclideanBox::script_component(vm))
    mod.kit.DrawKitEuclideanBox = set_type_default() do #(DrawKitEuclideanBox::script_shader(vm)){
        ..mod.draw.DrawQuad
        pixel: fn() {
            let q = self.pos * self.rect_size
            let dpi = max(self.draw_pass.dpi_factor, 0.001)
            let origin = self.rect_pos + self.draw_list.view_shift
            let lo = floor(origin * dpi + vec2(0.5)) / dpi - origin
            let hi = floor((origin + self.rect_size) * dpi + vec2(0.5)) / dpi - origin
            let bs = max(0.0, round(self.border_size * dpi) / dpi)

            if self.top_stage_mode >= 0.5 {
                let ilo = lo + vec2(bs, bs)
                let ihi = vec2(hi.x - bs, hi.y)
                let ic = (ilo + ihi) * 0.5
                let ib = max((ihi - ilo) * 0.5, vec2(0.5))
                let ip = q - ic
                let ir = if ip.y < 0.0 {
                    min(max(0.0, self.border_radius - bs), min(ib.x, ib.y))
                } else {
                    0.0
                }
                let id = abs(ip) - ib + vec2(ir, ir)
                let idist = length(max(id, vec2(0.0))) + min(max(id.x, id.y), 0.0) - ir
                let fill_cov = clamp(0.5 - idist * dpi, 0.0, 1.0)
                let div_top = ihi.y - bs
                let div_y = clamp(min(q.y - div_top, ihi.y - q.y) * dpi + 0.5, 0.0, 1.0)
                let div_x = clamp(min(q.x - ilo.x, ihi.x - q.x) * dpi + 0.5, 0.0, 1.0)
                let div_cov = if bs > 0.0 { div_x * div_y } else { 0.0 }
                let body_cov = max(0.0, fill_cov - div_cov)
                return Pal.premul(self.color) * body_cov
                    + Pal.premul(self.border_color) * (fill_cov * div_cov)
            }

            let c = (lo + hi) * 0.5
            let b = max((hi - lo) * 0.5, vec2(0.5))
            let p_rel = q - c
            let r = min(max(0.0, self.border_radius), min(b.x, b.y))
            let d = abs(p_rel) - b + vec2(r, r)
            let dist = length(max(d, vec2(0.0))) + min(max(d.x, d.y), 0.0) - r
            let outside = clamp(0.5 - dist * dpi, 0.0, 1.0)
            let inside = clamp(0.5 - (dist + bs) * dpi, 0.0, 1.0)
            return Pal.premul(self.color) * inside
                + Pal.premul(self.border_color) * max(0.0, outside - inside)
        }
    }

    mod.kit.KitEuclideanViewBase = #(KitEuclideanView::register_widget(vm))
    mod.kit.KitEuclideanView = set_type_default() do mod.kit.KitEuclideanViewBase{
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

    mod.kit.KitCodeContainerBase = #(KitCodeContainer::register_widget(vm))
    mod.kit.KitCodeContainer = set_type_default() do mod.kit.KitCodeContainerBase{
        width: Fill
        height: Fit
        clip_x: false
        clip_y: false
        flow: Right
        align: Align{ x: 0.0, y: 0.0 }
        padding: Inset{ top: 16.0, bottom: 16.0, left: 18.0, right: 46.0 }
        spacing: 14.0
        show_copy_button: true
        copy_top_inset: 10.0
        copy_right_inset: 10.0
        copy_icon_color: p.muted
        copy_icon_hover_color: p.foreground
        copy_check_color: p.foreground
        draw_bg +: {
            color: #0000
            border_color: #0000
            border_size: 0.0
            border_radius: 14.0
            top_stage_mode: 0.0
        }
        draw_copy_bg +: {
            color: #0000
            border_color: #0000
            border_size: 0.0
            border_radius: 8.0
            top_stage_mode: 0.0
        }
        draw_copy_icon +: {
            svg: mod.kit.icons.copy
            color: p.muted
        }
        draw_check_icon +: {
            svg: mod.kit.icons.check
            color: p.foreground
        }
    }

    mod.kit.KitCodeNums = Label{
        width: Fit
        padding: 0
        selectable: false
        draw_text +: {
            color: p.code_lineno
            text_style: mod.kit.mono{
                font_size: 10.25
                line_spacing: 1.55
            }
        }
    }

    mod.kit.KitCodeText = Label{
        width: Fill
        padding: 0
        selectable: true
        draw_selection +: {
            color: p.selection
        }
        draw_text +: {
            color: p.code_fg
            text_style: mod.kit.mono{
                font_size: 10.25
                line_spacing: 1.55
            }
        }
    }

    mod.kit.KitCodeBlockBase = #(KitCodeBlock::register_widget(vm))
    mod.kit.KitCodeBlock = set_type_default() do mod.kit.KitCodeBlockBase{
        width: Fill
        height: Fit
        clip_x: false
        clip_y: false
        flow: Down
        show_bg: true
        show_line_numbers: true
        title: ""
        language: ""
        code: ""
        draw_bg +: {
            color: p.code_bg
            border_color: p.border
            border_size: 1.0
            border_radius: 16.0
            top_stage_mode: 0.0
        }

        cb_header := View{
            visible: false
            width: Fill
            height: 38.0
            clip_x: false
            clip_y: false
            flow: Right
            align: Align{ y: 0.5 }
            padding: Inset{ left: 16.0, right: 46.0, top: 0.0, bottom: 0.0 }
            spacing: 8.0
            cb_title := Label{
                width: Fit
                padding: 0
                text: ""
                draw_text +: {
                    color: p.foreground
                    text_style: mod.kit.medium{ font_size: 9.5 }
                }
            }
            View{ width: Fill, height: 1.0 }
            cb_lang := Label{
                width: Fit
                padding: 0
                text: ""
                draw_text +: {
                    color: p.muted
                    text_style: mod.kit.mono{ font_size: 9.0 }
                }
            }
        }
        cb_divider := SolidView{
            visible: false
            width: Fill
            height: 1.0
            margin: Inset{ left: 1.0, right: 1.0 }
            draw_bg.color: p.border
        }
        cb_container := mod.kit.KitCodeContainer{
            cb_nums := mod.kit.KitCodeNums{ text: " 1" }
            cb_body := mod.kit.KitCodeText{ text: "" }
        }
    }

    mod.kit.KitCodeBlockTerminal = mod.kit.KitCodeBlock{
        show_line_numbers: false
        language: "sh"
    }
}

#[derive(Script, Widget)]
pub struct KitCodeContainer {
    #[source]
    source: ScriptObjectRef,
    #[deref]
    view: View,
    #[live(false)]
    show_bg: bool,
    #[live]
    draw_bg: DrawKitEuclideanBox,
    #[live(true)]
    show_copy_button: bool,
    #[live(10.0)]
    copy_top_inset: f64,
    #[live(10.0)]
    copy_right_inset: f64,
    #[live]
    draw_copy_bg: DrawKitEuclideanBox,
    #[live]
    draw_copy_icon: DrawSvg,
    #[live]
    draw_check_icon: DrawSvg,
    #[live]
    copy_icon_color: Vec4,
    #[live]
    copy_icon_hover_color: Vec4,
    #[live]
    copy_check_color: Vec4,

    #[rust]
    seeded: bool,
    #[rust]
    runtime_visible: bool,
    #[rust]
    copy_hovered: bool,
    #[rust]
    copy_pressed: bool,
    #[rust]
    copied: bool,
    #[rust]
    copied_timer: Timer,
    #[rust]
    drag_anchor: Option<usize>,
    #[rust]
    sel_range: Option<(usize, usize)>,
}

impl ScriptHook for KitCodeContainer {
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

impl KitCodeContainer {
    const COPY_PART_KEY: u64 = 0xC0DE_C097;

    pub fn set_visible(&mut self, cx: &mut Cx, visible: bool) {
        self.runtime_visible = visible;
        self.view.set_visible(cx, visible);
    }

    pub fn code_text(&self) -> String {
        let full = self.view.selection_get_full_text();
        if !full.is_empty() {
            return full;
        }
        let mut fallback = String::new();
        self.view.children(&mut |_, child| {
            let t = child.text();
            if !t.is_empty() {
                fallback = t;
            }
        });
        fallback
    }

    fn copy_all(&mut self, cx: &mut Cx) {
        let code = self.code_text();
        if code.is_empty() {
            return;
        }
        cx.copy_to_clipboard(&code);
        self.copied = true;
        if !self.copied_timer.is_empty() {
            cx.stop_timer(self.copied_timer);
        }
        self.copied_timer = cx.start_timeout(1.6);
        let uid = self.widget_uid();
        cx.widget_action(uid, KitCodeBlockAction::Copied(code));
        self.view.redraw(cx);
    }

    fn clamped_char_index(&self, cx: &Cx, abs: DVec2) -> Option<usize> {
        if let Some(idx) = self.view.selection_point_to_char_index(cx, abs) {
            return Some(idx);
        }
        let mut clamped_pt = None;
        self.view.children(&mut |_, child| {
            if child.selection_text_len() > 0 {
                let area = child.area();
                if area.is_valid(cx) {
                    let r = area.rect(cx);
                    if r.size.x > 1.0 && r.size.y > 1.0 {
                        let px = abs.x.clamp(r.pos.x + 0.5, r.pos.x + r.size.x - 0.5);
                        let py = abs.y.clamp(r.pos.y + 0.5, r.pos.y + r.size.y - 0.5);
                        clamped_pt = Some(dvec2(px, py));
                    }
                }
            }
        });
        clamped_pt.and_then(|pt| self.view.selection_point_to_char_index(cx, pt))
    }

    fn selected_text(&self) -> Option<String> {
        let (a, b) = self.sel_range?;
        let (lo, hi) = (a.min(b), a.max(b));
        if lo >= hi {
            return None;
        }
        let s = self.view.selection_get_text_for_range(lo, hi);
        (!s.is_empty()).then_some(s)
    }

    fn clear_selection(&mut self, cx: &mut Cx) {
        if self.sel_range.take().is_some() {
            self.view.selection_clear();
            self.view.redraw(cx);
        }
        self.drag_anchor = None;
    }
}

impl Widget for KitCodeContainer {
    fn is_interactive(&self) -> bool {
        false
    }

    fn semantics(&self, _cx: &Cx, node: &mut a11y_tree::Node) {
        node.role = a11y_tree::Role::Group;
        node.states
            .set(a11y_tree::States::HIDDEN, !self.view.visible);
    }

    fn semantics_parts(&self, cx: &Cx, out: &mut Vec<(u64, Option<u64>, a11y_tree::Node)>) {
        if !self.view.visible || !self.show_copy_button || !self.draw_copy_bg.area().is_valid(cx) {
            return;
        }
        let mut node = a11y_tree::Node {
            role: a11y_tree::Role::Button,
            actions: a11y_tree::Actions::PRESS | a11y_tree::Actions::FOCUS,
            states: a11y_tree::States::FOCUSABLE,
            ..Default::default()
        };
        platform_a11y::set_string(
            &mut node.name,
            if self.copied {
                "Copied code"
            } else {
                "Copy code"
            },
        );
        out.push((Self::COPY_PART_KEY, None, node));
    }

    fn semantics_part_area(&self, key: u64) -> Area {
        if key == Self::COPY_PART_KEY {
            self.draw_copy_bg.area()
        } else {
            Area::Empty
        }
    }

    fn handle_action(
        &mut self,
        cx: &mut Cx,
        request: &a11y_tree::ActionRequest,
        _scope: &mut Scope,
    ) -> a11y_tree::ActionResult {
        if cx.a11y.action_part_key(request.node) == Some(Self::COPY_PART_KEY)
            && request.action == a11y_tree::Actions::PRESS
        {
            self.copy_all(cx);
            return a11y_tree::ActionResult::Handled;
        }
        a11y_tree::ActionResult::Unhandled
    }

    fn handle_event(&mut self, cx: &mut Cx, event: &Event, scope: &mut Scope) {
        if self.copied_timer.is_event(event).is_some() {
            self.copied = false;
            self.copied_timer = Timer::default();
            self.view.redraw(cx);
        }
        if !self.view.visible {
            return;
        }

        if let Event::KeyFocus(kf) = event {
            if kf.prev == self.view.area() && kf.focus != self.view.area() {
                self.clear_selection(cx);
            }
        }

        if let Event::TextCopy(tc) = event {
            if cx.has_key_focus(self.view.area()) {
                if let Some(sel) = self.selected_text() {
                    *tc.response.borrow_mut() = Some(sel);
                    return;
                }
            }
        }

        let mut hit_copy = false;
        if self.show_copy_button && self.draw_copy_bg.area().is_valid(cx) {
            match event.hits(cx, self.draw_copy_bg.area()) {
                Hit::FingerHoverIn(_) => {
                    cx.set_cursor(MouseCursor::Hand);
                    if !self.copy_hovered {
                        self.copy_hovered = true;
                        self.view.redraw(cx);
                    }
                    hit_copy = true;
                }
                Hit::FingerHoverOut(_) => {
                    if self.copy_hovered {
                        self.copy_hovered = false;
                        self.view.redraw(cx);
                    }
                }
                Hit::FingerDown(fe) if fe.is_primary_hit() => {
                    self.copy_pressed = true;
                    hit_copy = true;
                    self.view.redraw(cx);
                }
                Hit::FingerUp(fe) if fe.is_primary_hit() => {
                    let was_pressed = self.copy_pressed;
                    self.copy_pressed = false;
                    hit_copy = true;
                    if was_pressed && fe.is_over {
                        self.copy_all(cx);
                    } else {
                        self.view.redraw(cx);
                    }
                }
                _ => {}
            }
        }

        if !hit_copy && cx.sweep_lock_area().is_none() && self.view.area().is_valid(cx) {
            let copy_rect = if self.show_copy_button && self.draw_copy_bg.area().is_valid(cx) {
                self.draw_copy_bg.area().clipped_rect(cx)
            } else {
                Rect::default()
            };
            match event.hits(cx, self.view.area()) {
                Hit::FingerHoverIn(fh) | Hit::FingerHoverOver(fh) => {
                    if !copy_rect.contains(fh.abs) {
                        cx.set_cursor(MouseCursor::Text);
                    }
                }
                Hit::FingerDown(fe) if fe.is_primary_hit() && !copy_rect.contains(fe.abs) => {
                    cx.set_key_focus(self.view.area());
                    let text = self.code_text();
                    if let Some(idx) = self.clamped_char_index(cx, fe.abs) {
                        if fe.tap_count >= 3 {
                            let (l0, l1) = line_bounds_at_byte(&text, idx);
                            self.drag_anchor = None;
                            self.sel_range = (l0 < l1).then_some((l0, l1));
                            self.view.selection_set(l0, l1);
                            self.view.redraw(cx);
                        } else if fe.tap_count == 2 {
                            let (w0, w1) = word_bounds_at_byte(&text, idx);
                            self.drag_anchor = None;
                            self.sel_range = (w0 < w1).then_some((w0, w1));
                            self.view.selection_set(w0, w1);
                            self.view.redraw(cx);
                        } else if fe.modifiers.shift {
                            let anchor = self.sel_range.map_or(idx, |(a, _)| a);
                            self.drag_anchor = Some(anchor);
                            self.sel_range = (anchor != idx).then_some((anchor, idx));
                            self.view.selection_set(anchor, idx);
                            self.view.redraw(cx);
                        } else {
                            self.drag_anchor = Some(idx);
                            self.sel_range = None;
                            self.view.selection_clear();
                            self.view.redraw(cx);
                        }
                    } else {
                        self.clear_selection(cx);
                    }
                }
                Hit::FingerMove(fe) => {
                    if let Some(anchor) = self.drag_anchor {
                        if let Some(idx) = self.clamped_char_index(cx, fe.abs) {
                            let next = (anchor != idx).then_some((anchor, idx));
                            if self.sel_range != next {
                                self.sel_range = next;
                                self.view.selection_set(anchor, idx);
                                self.view.redraw(cx);
                            }
                        }
                    }
                }
                Hit::FingerUp(_) => {
                    self.drag_anchor = None;
                }
                Hit::KeyDown(ke) => {
                    let cmd = ke.modifiers.logo || ke.modifiers.control;
                    if cmd && !ke.modifiers.alt {
                        match ke.key_code {
                            KeyCode::KeyA => {
                                let len = self.view.selection_text_len();
                                if len > 0 {
                                    self.sel_range = Some((0, len));
                                    self.view.selection_select_all();
                                    self.view.redraw(cx);
                                }
                            }
                            KeyCode::KeyC => {
                                if let Some(sel) = self.selected_text() {
                                    cx.copy_to_clipboard(&sel);
                                }
                            }
                            _ => {}
                        }
                    } else if ke.key_code == KeyCode::Escape {
                        self.clear_selection(cx);
                    }
                }
                _ => {}
            }
        }

        self.view.handle_event(cx, event, scope);
    }

    fn draw_walk(&mut self, cx: &mut Cx2d, scope: &mut Scope, walk: Walk) -> DrawStep {
        if !self.view.visible {
            return DrawStep::done();
        }
        if self.show_bg {
            self.draw_bg.begin(cx, walk, Layout::default());
            let inner_walk = Walk {
                width: match walk.width {
                    Size::Fit { .. } => Size::fit(),
                    _ => Size::fill(),
                },
                height: match walk.height {
                    Size::Fit { .. } => Size::fit(),
                    _ => Size::fill(),
                },
                ..Walk::default()
            };
            let _ = self.view.draw_walk(cx, scope, inner_walk);
            if self.view.area().is_valid(cx) {
                let r = self.view.area().rect(cx);
                self.draw_copy_overlay(cx, r);
            }
            self.draw_bg.end(cx);
            return DrawStep::done();
        }
        let step = self.view.draw_walk(cx, scope, walk);
        if self.view.area().is_valid(cx) {
            let r = self.view.area().rect(cx);
            self.draw_copy_overlay(cx, r);
        }
        step
    }
}

impl KitCodeContainer {
    fn draw_copy_overlay(&mut self, cx: &mut Cx2d, r: Rect) {
        if !self.show_copy_button || r.size.x < 40.0 || r.size.y < 24.0 {
            return;
        }
        let light = base_theme(cx.cx.cx) == BaseTheme::Light;
        self.draw_copy_bg.color = if self.copy_pressed {
            if light {
                vec4(0.0, 0.0, 0.0, 0.09)
            } else {
                vec4(1.0, 1.0, 1.0, 0.14)
            }
        } else if self.copy_hovered {
            if light {
                vec4(0.0, 0.0, 0.0, 0.055)
            } else {
                vec4(1.0, 1.0, 1.0, 0.09)
            }
        } else {
            vec4(0.0, 0.0, 0.0, 0.0)
        };
        let btn_rect = Rect {
            pos: dvec2(
                r.pos.x + r.size.x - 28.0 - self.copy_right_inset,
                r.pos.y + self.copy_top_inset,
            ),
            size: dvec2(28.0, 28.0),
        };
        self.draw_copy_bg.draw_abs(cx, btn_rect);
        let icon_rect = Rect {
            pos: dvec2(btn_rect.pos.x + 6.5, btn_rect.pos.y + 6.5),
            size: dvec2(15.0, 15.0),
        };
        if self.copied {
            self.draw_check_icon.color = self.copy_check_color;
            self.draw_check_icon.draw_abs(cx, icon_rect);
        } else {
            self.draw_copy_icon.color = if self.copy_hovered {
                self.copy_icon_hover_color
            } else {
                self.copy_icon_color
            };
            self.draw_copy_icon.draw_abs(cx, icon_rect);
        }
    }
}

#[derive(Script, Widget)]
pub struct KitCodeBlock {
    #[source]
    source: ScriptObjectRef,
    #[deref]
    view: View,
    #[live(true)]
    show_bg: bool,
    #[live]
    draw_bg: DrawKitEuclideanBox,
    #[live(true)]
    show_line_numbers: bool,
    #[live]
    title: String,
    #[live]
    language: String,
    #[live]
    code: String,

    #[rust]
    seeded: bool,
    #[rust]
    runtime_visible: bool,
    #[rust]
    runtime_show_line_numbers: bool,
    #[rust]
    runtime_title: String,
    #[rust]
    runtime_language: String,
    #[rust]
    runtime_code: String,
}

impl ScriptHook for KitCodeBlock {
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
            self.runtime_show_line_numbers = self.show_line_numbers;
            self.runtime_title = self.title.clone();
            self.runtime_language = self.language.clone();
            self.runtime_code = self.code.clone();
        } else if is_reload {
            self.view.visible = self.runtime_visible;
            self.show_line_numbers = self.runtime_show_line_numbers;
            self.title = self.runtime_title.clone();
            self.language = self.runtime_language.clone();
            self.code = self.runtime_code.clone();
        } else {
            self.runtime_visible = self.view.visible;
            self.runtime_show_line_numbers = self.show_line_numbers;
            self.runtime_title = self.title.clone();
            self.runtime_language = self.language.clone();
            self.runtime_code = self.code.clone();
        }
        self.sync_slots(vm.cx_mut());
    }
}

impl KitCodeBlock {
    fn sync_slots(&mut self, cx: &mut Cx) {
        let has_header = !self.title.trim().is_empty() || !self.language.trim().is_empty();
        self.view
            .view(cx, ids!(cb_header))
            .set_visible(cx, has_header);
        self.view
            .view(cx, ids!(cb_divider))
            .set_visible(cx, has_header);
        if has_header {
            self.view
                .label(cx, ids!(cb_title))
                .set_text(cx, &self.title);
            self.view
                .label(cx, ids!(cb_lang))
                .set_text(cx, &self.language);
        }
        let (nums, body) = format_code_with_line_numbers(&self.code);
        let nums_lbl = self.view.label(cx, ids!(cb_nums));
        nums_lbl.set_visible(cx, self.show_line_numbers);
        nums_lbl.set_text(cx, &nums);
        self.view.label(cx, ids!(cb_body)).set_text(cx, &body);
    }

    pub fn set_code(&mut self, cx: &mut Cx, code: impl Into<String>) {
        let next = code.into();
        self.runtime_code = next.clone();
        self.code = next;
        self.sync_slots(cx);
        self.view.redraw(cx);
    }

    pub fn set_header(
        &mut self,
        cx: &mut Cx,
        title: impl Into<String>,
        language: impl Into<String>,
    ) {
        self.title = title.into();
        self.language = language.into();
        self.runtime_title = self.title.clone();
        self.runtime_language = self.language.clone();
        self.sync_slots(cx);
        self.view.redraw(cx);
    }

    pub fn set_show_line_numbers(&mut self, cx: &mut Cx, show: bool) {
        self.runtime_show_line_numbers = show;
        self.show_line_numbers = show;
        self.sync_slots(cx);
        self.view.redraw(cx);
    }

    pub fn code(&self) -> &str {
        &self.code
    }
}

impl Widget for KitCodeBlock {
    fn is_interactive(&self) -> bool {
        false
    }

    fn handle_event(&mut self, cx: &mut Cx, event: &Event, scope: &mut Scope) {
        if !self.view.visible {
            return;
        }
        let sub_actions = cx.capture_actions(|cx| {
            self.view.handle_event(cx, event, scope);
        });
        let inner_uid = self.view.widget(cx, ids!(cb_container)).widget_uid();
        if let Some(item) = sub_actions.find_widget_action(inner_uid) {
            if let KitCodeBlockAction::Copied(s) = item.cast() {
                let uid = self.widget_uid();
                cx.widget_action(uid, KitCodeBlockAction::Copied(s));
            }
        }
    }

    fn draw_walk(&mut self, cx: &mut Cx2d, scope: &mut Scope, walk: Walk) -> DrawStep {
        if !self.view.visible {
            return DrawStep::done();
        }
        if self.show_bg {
            self.draw_bg.begin(cx, walk, Layout::default());
            let inner_walk = Walk {
                width: match walk.width {
                    Size::Fit { .. } => Size::fit(),
                    _ => Size::fill(),
                },
                height: match walk.height {
                    Size::Fit { .. } => Size::fit(),
                    _ => Size::fill(),
                },
                ..Walk::default()
            };
            let _ = self.view.draw_walk(cx, scope, inner_walk);
            self.draw_bg.end(cx);
            DrawStep::done()
        } else {
            self.view.draw_walk(cx, scope, walk)
        }
    }
}

impl KitCodeBlockRef {
    pub fn code(&self) -> String {
        self.borrow()
            .map_or_else(String::new, |inner| inner.code().to_owned())
    }

    pub fn set_code(&self, cx: &mut Cx, code: impl Into<String>) {
        if let Some(mut inner) = self.borrow_mut() {
            inner.set_code(cx, code);
        }
    }

    pub fn set_header(&self, cx: &mut Cx, title: impl Into<String>, language: impl Into<String>) {
        if let Some(mut inner) = self.borrow_mut() {
            inner.set_header(cx, title, language);
        }
    }

    pub fn set_show_line_numbers(&self, cx: &mut Cx, show: bool) {
        if let Some(mut inner) = self.borrow_mut() {
            inner.set_show_line_numbers(cx, show);
        }
    }

    pub fn copied(&self, actions: &Actions) -> Option<String> {
        actions
            .filter_widget_actions_cast::<KitCodeBlockAction>(self.widget_uid())
            .find_map(|a| match a {
                KitCodeBlockAction::Copied(code) => Some(code),
                KitCodeBlockAction::None => None,
            })
    }
}

#[derive(Script, Widget)]
pub struct KitEuclideanView {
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
}

impl ScriptHook for KitEuclideanView {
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

impl Widget for KitEuclideanView {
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
        self.draw_bg.begin(cx, walk, Layout::default());
        let inner_walk = Walk {
            width: match walk.width {
                Size::Fit { .. } => Size::fit(),
                _ => Size::fill(),
            },
            height: match walk.height {
                Size::Fit { .. } => Size::fit(),
                _ => Size::fill(),
            },
            ..Walk::default()
        };
        let _ = self.view.draw_walk(cx, scope, inner_walk);
        self.draw_bg.end(cx);
        DrawStep::done()
    }
}
