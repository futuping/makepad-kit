//! Cross-widget text selection primitives, behind-glyph `DrawText` selection washes,
//! multi-child `WidgetNode` selection aggregators, and multi-region document selection hosting.

use crate::makepad_widgets::{
    makepad_draw::text::{
        geom::Point as TextPoint,
        layouter::{LaidoutText, SelectionRect},
        selection::{Cursor, Selection},
    },
    *,
};
use std::{cell::Cell, rc::Rc};

thread_local! {
    static SELECTABLE_HOST_DEPTH: Cell<usize> = const { Cell::new(0) };
    static OVERLAY_SELECTION_QUERY_DEPTH: Cell<usize> = const { Cell::new(0) };
}

/// Guard marking that an enclosing [`DocumentSelectionController`] owns cross-widget
/// text selection so nested code containers yield text drag-selection to the document host
/// while keeping their own `[Copy]` button interactive.
pub struct SelectableHostScope;

impl SelectableHostScope {
    pub fn enter() -> Self {
        SELECTABLE_HOST_DEPTH.with(|d| d.set(d.get() + 1));
        Self
    }
}

impl Drop for SelectableHostScope {
    fn drop(&mut self) {
        SELECTABLE_HOST_DEPTH.with(|d| d.set(d.get().saturating_sub(1)));
    }
}

#[inline]
pub fn in_selectable_host() -> bool {
    SELECTABLE_HOST_DEPTH.with(|d| d.get() > 0)
}

/// Guard marking that [`DocumentSelectionController`] is directly querying a floating overlay
/// region (drawn in its own `DrawList2d` rather than inline parent flow).
pub struct OverlaySelectionQueryScope;

impl OverlaySelectionQueryScope {
    pub fn enter() -> Self {
        OVERLAY_SELECTION_QUERY_DEPTH.with(|d| d.set(d.get() + 1));
        Self
    }
}

impl Drop for OverlaySelectionQueryScope {
    fn drop(&mut self) {
        OVERLAY_SELECTION_QUERY_DEPTH.with(|d| d.set(d.get().saturating_sub(1)));
    }
}

#[inline]
pub fn in_overlay_selection_query() -> bool {
    OVERLAY_SELECTION_QUERY_DEPTH.with(|d| d.get() > 0)
}

/// Returns the active GPU `view_shift` applied to `area`'s clipped `DrawList`, if any.
#[inline]
pub fn draw_list_view_shift(cx: &Cx, area: Area) -> DVec2 {
    let Some(dl_id) = area.draw_list_id() else {
        return DVec2::default();
    };
    let Some(dl) = cx.draw_lists.checked_index(dl_id) else {
        return DVec2::default();
    };
    if dl.draw_list_has_clip {
        let u = &dl.draw_list_uniforms;
        dvec2(u.view_shift.x as f64, u.view_shift.y as f64)
    } else {
        DVec2::default()
    }
}

/// Maps a pass/screen coordinate `screen_abs` into `area`'s `DrawList`-local coordinate space.
#[inline]
pub fn screen_to_draw_list_local(cx: &Cx, area: Area, screen_abs: DVec2) -> DVec2 {
    screen_abs - draw_list_view_shift(cx, area)
}

#[inline]
fn is_cjk_single_word_char(c: char) -> bool {
    let u = c as u32;
    (0x3040..=0x30FF).contains(&u)
        || (0x3400..=0x4DBF).contains(&u)
        || (0x4E00..=0x9FFF).contains(&u)
        || (0xAC00..=0xD7AF).contains(&u)
        || (0xF900..=0xFAFF).contains(&u)
        || (0x20000..=0x2FA1F).contains(&u)
}

#[inline]
fn is_grapheme_extender(c: char) -> bool {
    let u = c as u32;
    c == '\u{200D}'
        || (0x0300..=0x036F).contains(&u)
        || (0xFE00..=0xFE0F).contains(&u)
        || (0x1F3FB..=0x1F3FF).contains(&u)
        || (0xE0100..=0xE01EF).contains(&u)
}

#[inline]
fn extend_grapheme_end(text: &str, mut end: usize) -> usize {
    while end < text.len() {
        let Some(next) = text[end..].chars().next() else {
            break;
        };
        if next == '\u{200D}' {
            end += next.len_utf8();
            if let Some(joined) = text[end..].chars().next() {
                end += joined.len_utf8();
            }
        } else if is_grapheme_extender(next) {
            end += next.len_utf8();
        } else {
            break;
        }
    }
    end
}

#[inline]
fn rewind_grapheme_start(text: &str, mut pos: usize) -> usize {
    pos = pos.min(text.len());
    while pos > 0 && !text.is_char_boundary(pos) {
        pos -= 1;
    }
    loop {
        if pos == 0 {
            break;
        }
        let Some(ch) = text[pos..].chars().next() else {
            break;
        };
        if is_grapheme_extender(ch) {
            if let Some((prev_i, _)) = text[..pos].char_indices().next_back() {
                pos = prev_i;
                continue;
            }
        }
        if let Some((prev_i, prev_c)) = text[..pos].char_indices().next_back() {
            if prev_c == '\u{200D}' {
                pos = prev_i;
                if let Some((base_i, _)) = text[..pos].char_indices().next_back() {
                    pos = base_i;
                    continue;
                }
            }
        }
        break;
    }
    pos
}

/// Computes Unicode- and ZWJ-safe word bounds `[start, end)` around byte index `idx`.
///
/// - Latin/identifier runs (`alphanumeric` + `_`) select as whole tokens.
/// - Individual CJK ideographs/kana select per character so Chinese/Japanese double-click
///   and word-drag match native UAX #29 editors without swallowing whole paragraphs.
/// - Multi-codepoint ZWJ Emoji sequences remain intact as atomic clusters.
pub fn word_bounds_at_byte(text: &str, idx: usize) -> (usize, usize) {
    if text.is_empty() {
        return (0, 0);
    }
    let mut pos = idx.min(text.len());
    if pos == text.len() && pos > 0 {
        pos -= 1;
    }
    pos = rewind_grapheme_start(text, pos);
    let Some(ch) = text[pos..].chars().next() else {
        return (0, 0);
    };
    if ch == '\n' {
        return (pos, pos + 1);
    }
    if is_cjk_single_word_char(ch) {
        let end = extend_grapheme_end(text, pos + ch.len_utf8());
        return (pos, end);
    }
    let is_word = |c: char| (c.is_alphanumeric() || c == '_') && !is_cjk_single_word_char(c);
    let is_hspace = |c: char| c != '\n' && c.is_whitespace();
    if is_word(ch) {
        let mut start = pos;
        while start > 0 {
            let Some((pi, pc)) = text[..start].char_indices().next_back() else {
                break;
            };
            if is_word(pc) || is_grapheme_extender(pc) {
                start = pi;
            } else {
                break;
            }
        }
        start = rewind_grapheme_start(text, start);
        let mut end = extend_grapheme_end(text, pos + ch.len_utf8());
        while end < text.len() {
            let Some(nc) = text[end..].chars().next() else {
                break;
            };
            if is_word(nc) {
                end = extend_grapheme_end(text, end + nc.len_utf8());
            } else {
                break;
            }
        }
        return (start, end);
    }
    if is_hspace(ch) {
        let mut start = pos;
        while start > 0 {
            let Some((pi, pc)) = text[..start].char_indices().next_back() else {
                break;
            };
            if is_hspace(pc) {
                start = pi;
            } else {
                break;
            }
        }
        let mut end = pos + ch.len_utf8();
        while end < text.len() {
            let Some(nc) = text[end..].chars().next() else {
                break;
            };
            if is_hspace(nc) {
                end += nc.len_utf8();
            } else {
                break;
            }
        }
        return (start, end);
    }
    let end = extend_grapheme_end(text, pos + ch.len_utf8());
    (pos, end)
}

/// Computes line bounds `[start, end)` around byte index `idx` (excluding trailing `\n`).
pub fn line_bounds_at_byte(text: &str, idx: usize) -> (usize, usize) {
    if text.is_empty() {
        return (0, 0);
    }
    let mut clamped = idx.min(text.len());
    if clamped == text.len() && clamped > 0 && text.as_bytes()[clamped - 1] == b'\n' {
        clamped -= 1;
    }
    while clamped > 0 && !text.is_char_boundary(clamped) {
        clamped -= 1;
    }
    let start = text[..clamped].rfind('\n').map_or(0, |p| p + 1);
    let end = text[clamped..]
        .find('\n')
        .map_or(text.len(), |p| clamped + p);
    (start, end)
}

// ============================================================================
// 1. LaidoutSpanGroup — Selection & Behind-Glyph Wash for Custom `DrawText` Widgets
// ============================================================================

struct RecordedTextSpan {
    area: Area,
    drawn_pos: DVec2,
    rect: Rect,
    laid: Rc<LaidoutText>,
    display_text: String,
    full_copy_text: Option<String>,
    font_scale: f32,
    ink_centered: bool,
    sep_before: &'static str,
    offset: usize,
    len: usize,
}

impl RecordedTextSpan {
    #[inline]
    fn alignment_shift(&self, cx: &Cx) -> DVec2 {
        if self.area.is_valid(cx) {
            self.area.rect(cx).pos - self.drawn_pos
        } else {
            DVec2::default()
        }
    }

    #[inline]
    fn current_local_rect(&self, cx: &Cx) -> Rect {
        self.rect.translate(self.alignment_shift(cx))
    }
}

/// Tracks laid-out `DrawText` spans inside a custom widget so the widget participates in
/// `WidgetNode::selection_*` hit-testing, clipboard extraction, and behind-glyph highlights.
#[derive(Default)]
pub struct LaidoutSpanGroup {
    spans: Vec<RecordedTextSpan>,
    total_len: usize,
    selection: Option<(usize, usize)>,
}

impl LaidoutSpanGroup {
    pub fn clear(&mut self) {
        self.spans.clear();
        self.total_len = 0;
        self.selection = None;
    }

    #[inline]
    pub fn has_selection(&self) -> bool {
        self.selection.is_some_and(|(a, b)| a < b)
    }

    /// Call once at the start of `draw_walk` before drawing any selectable `DrawText` spans.
    /// Opens a `@selection` draw call on `draw_selection` when selected so highlight quads
    /// composite cleanly behind glyph ink.
    pub fn begin_draw(&mut self, cx: &mut Cx2d, draw_selection: &mut DrawColor) {
        self.spans.clear();
        self.total_len = 0;
        if self.has_selection() {
            draw_selection.new_draw_call(cx);
        }
    }

    /// Records a drawn `LaidoutText` span inside the active turtle and draws its selection
    /// wash (if overlapped by `self.selection`) into `draw_selection`.
    #[allow(clippy::too_many_arguments)]
    pub fn push_laidout(
        &mut self,
        cx: &mut Cx2d,
        draw_selection: &mut DrawColor,
        rect: Rect,
        laid: Rc<LaidoutText>,
        display_text: &str,
        full_copy_text: Option<String>,
        font_scale: f32,
        ink_centered: bool,
        sep_before: &'static str,
    ) {
        if display_text.trim().is_empty() {
            return;
        }
        let sep = if self.spans.is_empty() {
            ""
        } else {
            sep_before
        };
        let offset = self.total_len + sep.len();
        let len = display_text.len();
        self.total_len = offset + len;

        if let Some((sel_a, sel_b)) = self.selection {
            let (lo, hi) = (sel_a.min(sel_b), sel_a.max(sel_b));
            if hi > offset && lo < offset + len {
                let local_a = lo.saturating_sub(offset).min(len);
                let local_b = (hi - offset).min(len);
                if local_a < local_b {
                    draw_laidout_selection_rects(
                        cx,
                        draw_selection,
                        rect,
                        &laid,
                        font_scale,
                        ink_centered,
                        local_a,
                        local_b,
                    );
                }
            }
        }

        let mut area = Area::Empty;
        cx.add_rect_area(&mut area, rect);
        let drawn_pos = area.rect(cx).pos;
        self.spans.push(RecordedTextSpan {
            area,
            drawn_pos,
            rect,
            laid,
            display_text: display_text.to_owned(),
            full_copy_text,
            font_scale,
            ink_centered,
            sep_before: sep,
            offset,
            len,
        });
    }

    pub fn text_len(&self, visible: bool) -> usize {
        if visible {
            self.total_len
        } else {
            0
        }
    }

    /// Returns `true` only when `local_abs` (`DrawList`-local coordinates) falls directly inside
    /// one of the recorded text span boxes (used for hover I-beam cursor).
    pub fn hits_span_directly(&self, cx: &Cx, visible: bool, local_abs: DVec2) -> bool {
        if !visible || self.total_len == 0 {
            return false;
        }
        self.spans
            .iter()
            .any(|sp| sp.current_local_rect(cx).contains(local_abs))
    }

    /// Maps `local_abs` (`DrawList`-local coordinates) to a byte index across all spans.
    ///
    /// - If `container_area` is `Some(area)` and `self.spans.len() > 1`, points falling in
    ///   internal gaps inside `area.rect(cx)` snap monotonically to the nearest span boundary
    ///   (matching `View::selection_point_to_char_index` so dragging across multi-paragraph
    ///   custom widgets never jumps back to byte `0`).
    /// - For single-span widgets (or `container_area == None`), returns `Some` only on direct
    ///   span containment so hover and parent `View` nearest-part logic remain exact.
    pub fn point_to_char_index(
        &self,
        cx: &Cx,
        visible: bool,
        container_area: Option<Area>,
        local_abs: DVec2,
    ) -> Option<usize> {
        if !visible || self.total_len == 0 {
            return None;
        }
        for sp in &self.spans {
            let cur_rect = sp.current_local_rect(cx);
            if cur_rect.contains(local_abs) {
                let scale = sp.font_scale.max(0.0001) as f64;
                let shift_y = if sp.ink_centered {
                    sp.laid.ink_center_offset_in_lpxs() as f64
                } else {
                    0.0
                };
                let rel = (local_abs - cur_rect.pos) / scale - dvec2(0.0, shift_y);
                let cur = sp
                    .laid
                    .point_in_lpxs_to_cursor(TextPoint::new(rel.x as f32, rel.y as f32));
                return Some(sp.offset + cur.index.min(sp.len));
            }
        }
        if self.spans.len() <= 1 {
            return None;
        }
        let area = container_area?;
        if !area.is_valid(cx) || !area.rect(cx).contains(local_abs) {
            return None;
        }
        let mut best: Option<(f64, usize)> = None;
        for sp in &self.spans {
            let r = sp.current_local_rect(cx);
            let dy = if local_abs.y < r.pos.y {
                r.pos.y - local_abs.y
            } else if local_abs.y > r.pos.y + r.size.y {
                local_abs.y - r.pos.y - r.size.y
            } else {
                0.0
            };
            let dx = if local_abs.x < r.pos.x {
                r.pos.x - local_abs.x
            } else if local_abs.x > r.pos.x + r.size.x {
                local_abs.x - r.pos.x - r.size.x
            } else {
                0.0
            };
            let at = if local_abs.y > r.pos.y + r.size.y
                || (dy == 0.0 && local_abs.x >= r.pos.x + r.size.x)
            {
                sp.offset + sp.len
            } else {
                sp.offset
            };
            let d = dy * 1000.0 + dx;
            if best.is_none_or(|(bd, _)| d < bd) {
                best = Some((d, at));
            }
        }
        best.map(|(_, at)| at)
    }

    pub fn set_selection(&mut self, anchor: usize, cursor: usize) {
        let len = self.total_len;
        let (a, b) = (anchor.min(cursor).min(len), anchor.max(cursor).min(len));
        self.selection = (a < b).then_some((a, b));
    }

    pub fn clear_selection(&mut self) {
        self.selection = None;
    }

    pub fn select_all(&mut self) {
        if self.total_len > 0 {
            self.selection = Some((0, self.total_len));
        } else {
            self.selection = None;
        }
    }

    pub fn get_text_for_range(&self, start: usize, end: usize) -> String {
        if self.total_len == 0 {
            return String::new();
        }
        let (a, b) = (
            start.min(end).min(self.total_len),
            start.max(end).min(self.total_len),
        );
        if a >= b {
            return String::new();
        }
        let mut out = String::new();
        for sp in &self.spans {
            let sep_start = sp.offset - sp.sep_before.len();
            if !sp.sep_before.is_empty() && a <= sep_start && b > sep_start {
                out.push_str(sp.sep_before);
            }
            let (s, e) = (sp.offset, sp.offset + sp.len);
            if b > s && a < e {
                let la = a.max(s) - s;
                let lb = b.min(e) - s;
                if la == 0 && lb >= sp.len {
                    if let Some(full) = &sp.full_copy_text {
                        out.push_str(full);
                        continue;
                    }
                }
                if let Some(slice) = sp.display_text.get(la..lb) {
                    out.push_str(slice);
                }
            }
        }
        out
    }

    pub fn get_full_text(&self, visible: bool) -> String {
        if !visible || self.total_len == 0 {
            String::new()
        } else {
            self.get_text_for_range(0, self.total_len)
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub fn draw_laidout_selection_rects(
    cx: &mut Cx2d,
    draw_selection: &mut DrawColor,
    rect: Rect,
    laid: &LaidoutText,
    font_scale: f32,
    ink_centered: bool,
    a: usize,
    b: usize,
) {
    let scale = font_scale.max(0.0001) as f64;
    let shift_y = if ink_centered {
        laid.ink_center_offset_in_lpxs() as f64 * scale
    } else {
        0.0
    };
    let selection = Selection {
        anchor: Cursor {
            index: a,
            prefer_next_row: false,
        },
        cursor: Cursor {
            index: b,
            prefer_next_row: false,
        },
    };
    for SelectionRect { rect_in_lpxs, .. } in laid.selection_rects(selection) {
        if rect_in_lpxs.size.width > 0.0 && rect_in_lpxs.size.height > 0.0 {
            draw_selection.draw_abs(
                cx,
                Rect {
                    pos: dvec2(
                        rect.pos.x + rect_in_lpxs.origin.x as f64 * scale,
                        rect.pos.y + shift_y + rect_in_lpxs.origin.y as f64 * scale,
                    ),
                    size: dvec2(
                        rect_in_lpxs.size.width as f64 * scale,
                        rect_in_lpxs.size.height as f64 * scale,
                    ),
                },
            );
        }
    }
}

// ============================================================================
// 2. ChildSelectionParts — Multi-Child `WidgetNode` Selection Aggregator
// ============================================================================

pub struct ChildSelectionPart {
    pub child: WidgetRef,
    pub sep_before: &'static str,
    pub offset: usize,
    pub len: usize,
}

/// Aggregates `WidgetNode::selection_*` across an ordered list of `(WidgetRef, sep_before)`
/// children (for custom `WidgetNode` containers such as `KitField`, `KitSplitPane`,
/// `KitDockLayout`, and `KitTable`).
pub fn collect_child_selection_parts<I>(items: I) -> Vec<ChildSelectionPart>
where
    I: IntoIterator<Item = (WidgetRef, &'static str)>,
{
    let mut parts = Vec::new();
    let mut at = 0usize;
    for (child, sep_before) in items {
        if child.is_empty() || !child.visible() {
            continue;
        }
        let len = child.selection_text_len();
        if len == 0 {
            continue;
        }
        let sep = if parts.is_empty() { "" } else { sep_before };
        at += sep.len();
        parts.push(ChildSelectionPart {
            child,
            sep_before: sep,
            offset: at,
            len,
        });
        at += len;
    }
    parts
}

pub fn parts_text_len(parts: &[ChildSelectionPart]) -> usize {
    parts.last().map_or(0, |p| p.offset + p.len)
}

pub fn parts_point_to_char_index(
    cx: &Cx,
    container_area: Area,
    parts: &[ChildSelectionPart],
    local_abs: DVec2,
) -> Option<usize> {
    if parts.is_empty() {
        return None;
    }
    for p in parts {
        if let Some(v) = p.child.selection_point_to_char_index(cx, local_abs) {
            return Some(p.offset + v);
        }
    }
    if !container_area.is_valid(cx) || !container_area.rect(cx).contains(local_abs) {
        return None;
    }
    let mut best: Option<(f64, usize)> = None;
    for p in parts {
        let r = p.child.area().rect(cx);
        if r.size.x <= 0.0 || r.size.y <= 0.0 {
            continue;
        }
        let dy = if local_abs.y < r.pos.y {
            r.pos.y - local_abs.y
        } else if local_abs.y > r.pos.y + r.size.y {
            local_abs.y - r.pos.y - r.size.y
        } else {
            0.0
        };
        let dx = if local_abs.x < r.pos.x {
            r.pos.x - local_abs.x
        } else if local_abs.x > r.pos.x + r.size.x {
            local_abs.x - r.pos.x - r.size.x
        } else {
            0.0
        };
        let at = if local_abs.y > r.pos.y + r.size.y
            || (dy == 0.0 && local_abs.x >= r.pos.x + r.size.x)
        {
            p.offset + p.len
        } else {
            p.offset
        };
        let d = dy * 1000.0 + dx;
        if best.is_none_or(|(bd, _)| d < bd) {
            best = Some((d, at));
        }
    }
    best.map(|(_, at)| at)
}

pub fn parts_selection_set(parts: &[ChildSelectionPart], anchor: usize, cursor: usize) {
    let (a, b) = (anchor.min(cursor), anchor.max(cursor));
    for p in parts {
        let (s, e) = (p.offset, p.offset + p.len);
        if b <= s || a >= e {
            p.child.selection_clear();
        } else {
            p.child.selection_set(a.max(s) - s, b.min(e) - s);
        }
    }
}

pub fn parts_selection_clear<I>(children: I)
where
    I: IntoIterator<Item = WidgetRef>,
{
    for child in children {
        if !child.is_empty() {
            child.selection_clear();
        }
    }
}

pub fn parts_selection_select_all(parts: &[ChildSelectionPart]) {
    for p in parts {
        p.child.selection_select_all();
    }
}

pub fn parts_get_text_for_range(parts: &[ChildSelectionPart], start: usize, end: usize) -> String {
    let total = parts_text_len(parts);
    if total == 0 {
        return String::new();
    }
    let (a, b) = (start.min(end).min(total), start.max(end).min(total));
    if a >= b {
        return String::new();
    }
    let mut out = String::new();
    for p in parts {
        let sep_start = p.offset - p.sep_before.len();
        if !p.sep_before.is_empty() && a <= sep_start && b > sep_start {
            out.push_str(p.sep_before);
        }
        let (s, e) = (p.offset, p.offset + p.len);
        if b > s && a < e {
            out.push_str(
                &p.child
                    .selection_get_text_for_range(a.max(s) - s, b.min(e) - s),
            );
        }
    }
    out
}

pub fn parts_get_full_text(parts: &[ChildSelectionPart]) -> String {
    let total = parts_text_len(parts);
    parts_get_text_for_range(parts, 0, total)
}

// ============================================================================
// 3. Direct Text Hit-Testing & Multi-Region DocumentSelectionController
// ============================================================================

/// When `local_abs` lands inside a `width: Fill` (or padded) `Label`'s outer `area().rect(cx)`
/// (such as the right-hand word-wrap margin past the end of a wrapped line, or `ink_centered`
/// vertical slack), upstream `Label::selection_point_to_char_index` returns `None` because its
/// internal `laid.rect` only covers the tight unwrapped ink width, causing upstream
/// `View::selection_point_to_char_index` to snap backwards to byte `0` (`p.offset`) of that label.
///
/// Snapping `local_abs` to the nearest point inside that `Label`'s live `laid.rect` resolves the
/// exact end-of-line character index on that wrapped row without modifying upstream `makepad-widgets`.
fn snap_point_into_containing_label_ink(cx: &Cx, root: &WidgetRef, local_abs: DVec2) -> DVec2 {
    fn find_and_snap(
        cx: &Cx,
        w: &WidgetRef,
        local_abs: DVec2,
        seen: &mut std::collections::HashSet<WidgetUid>,
    ) -> Option<DVec2> {
        if w.is_empty() || !w.visible() {
            return None;
        }
        if let Some(uid) = w.try_widget_uid() {
            if uid != WidgetUid(0) && !seen.insert(uid) {
                return None;
            }
        }
        if w.selection_text_len() == 0 {
            return None;
        }
        if let Some(lbl) = w.borrow::<Label>() {
            let area = lbl.area();
            if !area.is_valid(cx) {
                return None;
            }
            let r = area.rect(cx);
            if !r.contains(local_abs) {
                return None;
            }
            if lbl.selection_point_to_char_index(cx, local_abs).is_some() {
                return Some(local_abs);
            }
            // Locate an interior anchor inside `laid.rect` (trying vertical clamp at `r.pos.x + 2.0`
            // first for left-aligned wrapped paragraphs, then center/probes):
            let probe_xs = [
                (r.pos.x + 2.0).min(r.pos.x + r.size.x * 0.5),
                r.pos.x + r.size.x * 0.5,
                (r.pos.x + r.size.x - 2.0).max(r.pos.x + r.size.x * 0.5),
            ];
            let probe_ys = [
                local_abs
                    .y
                    .clamp(r.pos.y + 1.0, (r.pos.y + r.size.y - 1.0).max(r.pos.y + 1.0)),
                r.pos.y + r.size.y * 0.5,
                (r.pos.y + 2.0).min(r.pos.y + r.size.y * 0.5),
                (r.pos.y + r.size.y - 4.0).max(r.pos.y + 1.0),
            ];
            let mut inside = None;
            'probe: for py in probe_ys {
                for px in probe_xs {
                    let pt = dvec2(px, py);
                    if lbl.selection_point_to_char_index(cx, pt).is_some() {
                        inside = Some(pt);
                        break 'probe;
                    }
                }
            }
            let mut lo = inside?;
            // First snap Y as close to `local_abs.y` as `laid.rect` allows:
            let mut hi_y = local_abs.y;
            for _ in 0..8 {
                let mid_y = (lo.y + hi_y) * 0.5;
                let test = dvec2(lo.x, mid_y);
                if lbl.selection_point_to_char_index(cx, test).is_some() {
                    lo.y = mid_y;
                } else {
                    hi_y = mid_y;
                }
            }
            // Then snap X as close to `local_abs.x` as `laid.rect` allows on that exact row:
            let mut hi_x = local_abs.x;
            for _ in 0..8 {
                let mid_x = (lo.x + hi_x) * 0.5;
                let test = dvec2(mid_x, lo.y);
                if lbl.selection_point_to_char_index(cx, test).is_some() {
                    lo.x = mid_x;
                } else {
                    hi_x = mid_x;
                }
            }
            return Some(lo);
        }

        let mut children = Vec::new();
        w.children(&mut |_, child| {
            if !child.is_empty() && child.visible() {
                children.push(child);
            }
        });
        for child in &children {
            if child.selection_text_len() > 0 {
                if let Some(snapped) = find_and_snap(cx, child, local_abs, seen) {
                    return Some(snapped);
                }
            }
        }
        None
    }

    let mut seen = std::collections::HashSet::new();
    find_and_snap(cx, root, local_abs, &mut seen).unwrap_or(local_abs)
}

/// Returns `true` when `screen_abs` lands directly over rendered selectable text inside `root`
/// (excluding empty container padding/margins and clipped-out scroll subtrees).
pub fn widget_hits_selectable_text_directly(cx: &Cx, root: &WidgetRef, screen_abs: DVec2) -> bool {
    fn walk(
        cx: &Cx,
        w: &WidgetRef,
        screen_abs: DVec2,
        seen: &mut std::collections::HashSet<WidgetUid>,
    ) -> bool {
        if w.is_empty() || !w.visible() {
            return false;
        }
        if let Some(uid) = w.try_widget_uid() {
            if uid != WidgetUid(0) && !seen.insert(uid) {
                return false;
            }
        }
        if w.selection_text_len() == 0 {
            return false;
        }
        if let Some(view) = w.borrow::<View>() {
            if view.clips_content() {
                let area = view.area();
                if area.is_valid(cx) && !area.clipped_rect(cx).contains(screen_abs) {
                    return false;
                }
            }
        }
        if let Some(lbl) = w.borrow::<Label>() {
            let area = lbl.area();
            if area.is_valid(cx) && !area.clipped_rect_union(cx).contains(screen_abs) {
                return false;
            }
            let local = screen_to_draw_list_local(cx, area, screen_abs);
            return lbl.selection_point_to_char_index(cx, local).is_some();
        }

        let mut children = Vec::new();
        w.children(&mut |_, child| {
            if !child.is_empty() && child.visible() {
                children.push(child);
            }
        });

        let mut has_selectable_child = false;
        for child in &children {
            if child.selection_text_len() > 0 {
                has_selectable_child = true;
                if walk(cx, child, screen_abs, seen) {
                    return true;
                }
            }
        }

        if !has_selectable_child && w.borrow::<View>().is_none() {
            let area = w.area();
            if area.is_valid(cx) {
                let cr = area.clipped_rect_union(cx);
                if cr.size.x > 0.5 && cr.size.y > 0.5 && !cr.contains(screen_abs) {
                    return false;
                }
            }
            let local = screen_to_draw_list_local(cx, area, screen_abs);
            return w.selection_point_to_char_index(cx, local).is_some();
        }
        false
    }

    let mut seen = std::collections::HashSet::new();
    walk(cx, root, screen_abs, &mut seen)
}

/// Describes one selectable region in the active UI scope (e.g. a modal card, center document
/// column inside `center_scroll`, right TOC rail, left sidebar, or top header).
#[derive(Clone)]
pub struct SelectableRegionSpec {
    /// Content root widget whose `WidgetNode::selection_*` tree is selected.
    pub content: WidgetRef,
    /// Optional enclosing `ScrollYView` / `View` whose `clipped_rect` bounds pointer hits and
    /// drag clamping (set when `content` is an unclipped child inside a scroll viewport).
    pub clip_container: Option<WidgetRef>,
    /// Optional scrollable `View` driven by vertical edge auto-scrolling during drag-selection.
    pub scroll_container: Option<WidgetRef>,
    /// Optional modal/popover backdrop `Area` whose `me.handled` capture is allowed without
    /// treating the press as an interactive button click.
    pub allowed_backdrop_area: Option<Area>,
    /// Optional explicit `Area` in the target `DrawList2d` (for floating popups like `KitHoverCard`
    /// whose `WidgetNode::area()` points to their inline trigger).
    pub area_override: Option<Area>,
    /// Whether `content` renders in a floating `DrawList2d` rather than inline parent flow.
    pub is_floating_overlay: bool,
    /// Whether `Cmd/Ctrl+A` targets this region by default when no selection exists yet.
    pub primary_for_select_all: bool,
}

impl SelectableRegionSpec {
    pub fn inline(
        content: WidgetRef,
        scroll_and_clip: Option<WidgetRef>,
        primary_for_select_all: bool,
    ) -> Self {
        Self {
            content,
            clip_container: scroll_and_clip.clone(),
            scroll_container: scroll_and_clip,
            allowed_backdrop_area: None,
            area_override: None,
            is_floating_overlay: false,
            primary_for_select_all,
        }
    }

    pub fn with_allowed_backdrop(mut self, backdrop: Option<Area>) -> Self {
        self.allowed_backdrop_area = backdrop;
        self
    }

    pub fn overlay(
        content: WidgetRef,
        scroll_container: Option<WidgetRef>,
        allowed_backdrop_area: Option<Area>,
        area_override: Option<Area>,
        primary_for_select_all: bool,
    ) -> Self {
        Self {
            content,
            clip_container: None,
            scroll_container,
            allowed_backdrop_area,
            area_override,
            is_floating_overlay: true,
            primary_for_select_all,
        }
    }
}

/// Discovers open modal dialogs, sheets, popovers, hover cards, and toast cards under `root`.
///
/// Returns `(overlay_regions, modal_lock_active)`:
/// - When `modal_lock_active` is `true` (`cx.sweep_lock_area().is_some()`), background document
///   columns are locked behind a modal/popover backdrop and must not be appended to `regions`.
/// - When `modal_lock_active` is `false`, any open non-modal floating regions (`KitHoverCard`,
///   `KitToast`) should be placed ahead of inline document columns so drags over floating cards
///   hit-test in overlay screen coordinates first.
pub fn collect_active_overlay_selection_regions(
    cx: &mut Cx,
    root: &WidgetRef,
) -> (Vec<SelectableRegionSpec>, bool) {
    fn walk(
        cx: &mut Cx,
        w: &WidgetRef,
        lock_area: Option<Area>,
        modals: &mut Vec<SelectableRegionSpec>,
        floats: &mut Vec<SelectableRegionSpec>,
        seen: &mut std::collections::HashSet<WidgetUid>,
    ) {
        if w.is_empty() || !w.visible() {
            return;
        }
        if let Some(uid) = w.try_widget_uid() {
            if uid != WidgetUid(0) && !seen.insert(uid) {
                return;
            }
        }
        if let Some(dlg) = w.borrow::<crate::components::dialog::KitDialog>() {
            if let Some(spec) = dlg.active_selection_region(cx) {
                modals.push(spec);
            }
            return;
        }
        #[cfg(feature = "overlays")]
        if let Some(adlg) = w.borrow::<crate::components::overlays_ext::KitAlertDialog>() {
            if let Some(spec) = adlg.active_selection_region(cx) {
                modals.push(spec);
            }
            return;
        }
        #[cfg(feature = "adaptive")]
        if let Some(sheet) = w.borrow::<crate::components::adaptive_ext::KitSheet>() {
            if let Some(spec) = sheet.active_selection_region(cx) {
                modals.push(spec);
            }
            return;
        }
        #[cfg(feature = "adaptive")]
        if let Some(drw) = w.borrow::<crate::components::drawer::KitDrawer>() {
            if let Some(spec) = drw.active_selection_region(cx) {
                modals.push(spec);
                return;
            }
        }
        #[cfg(feature = "overlays")]
        if let Some(pop) = w.borrow::<crate::components::popover::KitPopover>() {
            if let Some(spec) = pop.active_selection_region(cx) {
                modals.push(spec);
            }
        }
        if lock_area.is_none() {
            #[cfg(not(any(feature = "overlays", feature = "feedback")))]
            floats.reserve(0);
            #[cfg(feature = "overlays")]
            if let Some(hc) = w.borrow::<crate::components::overlays_ext::KitHoverCard>() {
                if let Some(spec) = hc.active_selection_region(w) {
                    floats.push(spec);
                }
            }
            #[cfg(feature = "feedback")]
            if let Some(toast) = w.borrow::<crate::components::toast::KitToast>() {
                floats.extend(toast.active_selection_regions());
                return;
            }
        }

        let mut children = Vec::new();
        w.children(&mut |_, child| {
            if !child.is_empty() && child.visible() {
                children.push(child);
            }
        });
        for child in &children {
            walk(cx, child, lock_area, modals, floats, seen);
        }
    }

    let lock_area = cx.sweep_lock_area();
    let mut modals = Vec::new();
    let mut floats = Vec::new();
    let mut seen = std::collections::HashSet::new();
    walk(cx, root, lock_area, &mut modals, &mut floats, &mut seen);

    if let Some(la) = lock_area {
        let mut exact: Vec<SelectableRegionSpec> = modals
            .iter()
            .filter(|s| s.allowed_backdrop_area == Some(la))
            .cloned()
            .collect();
        if !exact.is_empty() {
            exact.reverse();
            return (exact, true);
        }
        modals.reverse();
        return (modals, true);
    }
    floats.reverse();
    (floats, false)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum DragGranularity {
    Char,
    Word { origin: (usize, usize) },
    Line { origin: (usize, usize) },
}

/// Window- or portal-level multi-region text selection controller supporting:
/// - Single-click + drag character selection across paragraphs, headings, cards, alerts, tables,
///   markdown blocks, and code blocks (excluding line numbers)
/// - `Shift+Click` range extension
/// - Double-click word selection + symmetric bidirectional word drag
/// - Triple-click line selection + symmetric bidirectional line drag
/// - Smooth `NextFrame` edge auto-scrolling on scrollable containers
/// - `Cmd/Ctrl+A` select-all, `Cmd/Ctrl+C` & `Event::TextCopy` clipboard export, and `Escape` clear
#[derive(Default)]
pub struct DocumentSelectionController {
    active_content: Option<WidgetRef>,
    active_clip_container: Option<WidgetRef>,
    active_scroller: Option<WidgetRef>,
    active_area_override: Option<Area>,
    active_is_floating_overlay: bool,
    sel_range: Option<(usize, usize)>,
    drag_anchor: Option<usize>,
    drag_granularity: Option<DragGranularity>,
    last_drag_screen_abs: DVec2,
    auto_scroll_next_frame: NextFrame,
    last_tap_time: Option<f64>,
    last_tap_abs: DVec2,
    tap_streak: u32,
}

impl DocumentSelectionController {
    pub fn has_selection(&self) -> bool {
        self.sel_range.is_some_and(|(a, b)| a != b)
    }

    pub fn is_dragging(&self) -> bool {
        self.drag_anchor.is_some()
    }

    /// Returns `true` only for events that actually consult `regions` (`PRIMARY` `MouseDown`,
    /// non-dragging hover `MouseMove`, and `Cmd/Ctrl+A` `KeyDown`), keeping `Scroll`, `Draw`,
    /// `NextFrame`, and active drag `MouseMove` completely allocation-free.
    #[inline]
    pub fn event_needs_regions(&self, event: &Event) -> bool {
        match event {
            Event::MouseDown(me) => me.button == MouseButton::PRIMARY,
            Event::MouseMove(_) => self.drag_anchor.is_none(),
            Event::KeyDown(ke) => {
                (ke.modifiers.logo || ke.modifiers.control)
                    && !ke.modifiers.alt
                    && !ke.modifiers.shift
                    && ke.key_code == KeyCode::KeyA
            }
            _ => false,
        }
    }

    pub fn selected_text(&self) -> Option<String> {
        let (a, b) = self.sel_range?;
        let (lo, hi) = (a.min(b), a.max(b));
        if lo >= hi {
            return None;
        }
        let content = self.active_content.as_ref()?;
        let _ov = self
            .active_is_floating_overlay
            .then(OverlaySelectionQueryScope::enter);
        if content.is_empty() || !content.visible() || content.selection_text_len() == 0 {
            return None;
        }
        let s = content.selection_get_text_for_range(lo, hi);
        (!s.is_empty()).then_some(s)
    }

    pub fn clear(&mut self, cx: &mut Cx) {
        if let Some(prev) = self.active_content.take() {
            let _ov = self
                .active_is_floating_overlay
                .then(OverlaySelectionQueryScope::enter);
            if !prev.is_empty() {
                prev.selection_clear();
                prev.redraw(cx);
            }
        }
        self.active_clip_container = None;
        self.active_scroller = None;
        self.active_area_override = None;
        self.active_is_floating_overlay = false;
        self.sel_range = None;
        self.drag_anchor = None;
        self.drag_granularity = None;
        self.auto_scroll_next_frame = NextFrame::default();
    }

    pub fn select_all_in(&mut self, cx: &mut Cx, spec: &SelectableRegionSpec) -> bool {
        let _ov = spec
            .is_floating_overlay
            .then(OverlaySelectionQueryScope::enter);
        if spec.content.is_empty() || !spec.content.visible() {
            return false;
        }
        let len = spec.content.selection_text_len();
        if len == 0 {
            return false;
        }
        if let Some(prev) = self.active_content.as_ref() {
            if prev.try_widget_uid() != spec.content.try_widget_uid() {
                let _prev_ov = self
                    .active_is_floating_overlay
                    .then(OverlaySelectionQueryScope::enter);
                prev.selection_clear();
                prev.redraw(cx);
            }
        }
        spec.content.selection_select_all();
        spec.content.redraw(cx);
        if !cx.key_focus().is_empty() {
            cx.set_key_focus(Area::Empty);
        }
        self.active_content = Some(spec.content.clone());
        self.active_clip_container = spec.clip_container.clone();
        self.active_scroller = spec.scroll_container.clone();
        self.active_area_override = spec.area_override;
        self.active_is_floating_overlay = spec.is_floating_overlay;
        self.sel_range = Some((0, len));
        self.drag_anchor = None;
        self.drag_granularity = None;
        self.auto_scroll_next_frame = NextFrame::default();
        true
    }

    fn region_text_len(spec: &SelectableRegionSpec) -> usize {
        let _ov = spec
            .is_floating_overlay
            .then(OverlaySelectionQueryScope::enter);
        if spec.content.is_empty() || !spec.content.visible() {
            return 0;
        }
        spec.content.selection_text_len()
    }

    fn region_contains_press(cx: &Cx, spec: &SelectableRegionSpec, screen_abs: DVec2) -> bool {
        let _ov = spec
            .is_floating_overlay
            .then(OverlaySelectionQueryScope::enter);
        if spec.content.is_empty() || !spec.content.visible() {
            return false;
        }
        if spec.content.selection_text_len() == 0 {
            return false;
        }
        if let Some(clipper) = &spec.clip_container {
            let ca = clipper.area();
            if ca.is_valid(cx) {
                return ca.clipped_rect_union(cx).contains(screen_abs);
            }
        }
        let ca = spec.area_override.unwrap_or_else(|| spec.content.area());
        if ca.is_valid(cx) {
            let cr = ca.clipped_rect_union(cx);
            if cr.size.x > 0.5 && cr.size.y > 0.5 {
                return cr.contains(screen_abs);
            }
        }
        let local = screen_to_draw_list_local(cx, ca, screen_abs);
        spec.content
            .selection_point_to_char_index(cx, local)
            .is_some()
    }

    fn clamped_index_in_content(
        cx: &Cx,
        content: &WidgetRef,
        clip_container: Option<&WidgetRef>,
        area_override: Option<Area>,
        is_floating_overlay: bool,
        mut screen_abs: DVec2,
        clamp_to_bounds: bool,
    ) -> Option<usize> {
        let _ov = is_floating_overlay.then(OverlaySelectionQueryScope::enter);
        if clamp_to_bounds {
            if let Some(cc) = clip_container {
                let sa = cc.area();
                if sa.is_valid(cx) {
                    let sr = sa.clipped_rect(cx);
                    if sr.size.x > 2.0 && sr.size.y > 2.0 {
                        screen_abs.x = screen_abs
                            .x
                            .clamp(sr.pos.x + 1.0, sr.pos.x + sr.size.x - 1.0);
                        screen_abs.y = screen_abs
                            .y
                            .clamp(sr.pos.y + 1.0, sr.pos.y + sr.size.y - 1.0);
                    }
                }
            }
        }
        let ca = area_override.unwrap_or_else(|| content.area());
        let mut local = snap_point_into_containing_label_ink(
            cx,
            content,
            screen_to_draw_list_local(cx, ca, screen_abs),
        );
        if let Some(idx) = content.selection_point_to_char_index(cx, local) {
            return Some(idx);
        }
        if !clamp_to_bounds || !ca.is_valid(cx) {
            return None;
        }
        let r = ca.rect(cx);
        if r.size.x > 1.0 && r.size.y > 1.0 {
            local.x = local.x.clamp(r.pos.x + 0.5, r.pos.x + r.size.x - 0.5);
            local.y = local.y.clamp(r.pos.y + 0.5, r.pos.y + r.size.y - 0.5);
            let snapped = snap_point_into_containing_label_ink(cx, content, local);
            if let Some(idx) = content.selection_point_to_char_index(cx, snapped) {
                return Some(idx);
            }
            if local.y <= r.pos.y + 1.0 {
                return Some(0);
            }
            if local.y >= r.pos.y + r.size.y - 1.0 {
                return Some(content.selection_text_len());
            }
        }
        None
    }

    fn apply_drag_target(&mut self, cx: &mut Cx, raw_idx: usize) {
        let Some(content) = self.active_content.as_ref() else {
            return;
        };
        let Some(base_anchor) = self.drag_anchor else {
            return;
        };
        let _ov = self
            .active_is_floating_overlay
            .then(OverlaySelectionQueryScope::enter);
        let granularity = self.drag_granularity.unwrap_or(DragGranularity::Char);
        let (next_a, next_b) = match granularity {
            DragGranularity::Char => (base_anchor, raw_idx),
            DragGranularity::Word { origin: (o0, o1) } => {
                let text = content.selection_get_full_text();
                let (w0, w1) = word_bounds_at_byte(&text, raw_idx);
                if w0 < o0 {
                    (o1.min(text.len()), w0)
                } else {
                    (o0.min(text.len()), w1.max(o1).min(text.len()))
                }
            }
            DragGranularity::Line { origin: (o0, o1) } => {
                let text = content.selection_get_full_text();
                let (l0, l1) = line_bounds_at_byte(&text, raw_idx);
                if l0 < o0 {
                    (o1.min(text.len()), l0)
                } else {
                    (o0.min(text.len()), l1.max(o1).min(text.len()))
                }
            }
        };
        let next_range = (next_a != next_b).then_some((next_a, next_b));
        if self.sel_range != next_range {
            self.sel_range = next_range;
            if next_a == next_b {
                content.selection_clear();
            } else {
                content.selection_set(next_a, next_b);
            }
            content.redraw(cx);
        }
    }

    fn update_auto_scroll(&mut self, cx: &mut Cx) {
        let Some(scroller_ref) = self.active_scroller.clone() else {
            return;
        };
        let sa = scroller_ref.area();
        if !sa.is_valid(cx) {
            return;
        }
        let sr = sa.clipped_rect(cx);
        if sr.size.y < 48.0 {
            return;
        }
        let edge_zone = 36.0;
        let y = self.last_drag_screen_abs.y;
        let delta_y = if y < sr.pos.y + edge_zone {
            let dist = (sr.pos.y + edge_zone - y).clamp(0.0, 140.0);
            -(1.5 + dist * 0.16)
        } else if y > sr.pos.y + sr.size.y - edge_zone {
            let dist = (y - (sr.pos.y + sr.size.y - edge_zone)).clamp(0.0, 140.0);
            1.5 + dist * 0.16
        } else {
            0.0
        };
        if delta_y.abs() < 0.1 {
            return;
        }
        let view_ref = scroller_ref.as_view();
        if let Some(ext) = view_ref.scroll_extent() {
            let max_y = ext.max().y;
            if max_y > 0.5 {
                let next_y = (ext.pos.y + delta_y).clamp(0.0, max_y);
                if (next_y - ext.pos.y).abs() > 0.05 {
                    view_ref.set_scroll_pos(cx, dvec2(ext.pos.x, next_y));
                    view_ref.redraw(cx);
                    if let Some(content) = self.active_content.clone() {
                        let clipper = self.active_clip_container.clone();
                        if let Some(idx) = Self::clamped_index_in_content(
                            cx,
                            &content,
                            clipper.as_ref(),
                            self.active_area_override,
                            self.active_is_floating_overlay,
                            self.last_drag_screen_abs,
                            true,
                        ) {
                            self.apply_drag_target(cx, idx);
                        }
                    }
                    self.auto_scroll_next_frame = cx.new_next_frame();
                }
            }
        }
    }

    #[inline]
    fn view_owns_container_area(cx: &Cx, view: &View, target: Area) -> bool {
        if target.is_empty() {
            return false;
        }
        if view.area() == target || view.draw_bg.area() == target {
            return true;
        }
        // When a `View` uses `new_batch: true` (`ViewOptimize::DrawList`) and a sibling
        // `DrawList` (such as `KitHost`) redraws alone on a later frame, upstream
        // `View::draw_walk` (`is_not_redrawing()`) overwrites `view.area` on the parent
        // `DrawList` without updating `view.scroll_bars.area`, which retains either
        // `view.draw_bg.area()` (matched above) or the outer turtle's terminal `RectArea`
        // (`dl.rect_areas.len() - 1`).
        let Some(dl_id) = view.draw_list_id() else {
            return false;
        };
        let Some(dl) = cx.draw_lists.checked_index(dl_id) else {
            return false;
        };
        matches!(
            target,
            Area::Rect(ra)
                if ra.draw_list_id == dl_id
                    && ra.redraw_id == dl.redraw_id
                    && ra.rect_id + 1 == dl.rect_areas.len()
        )
    }

    #[inline]
    fn widget_view_owns_container_area(cx: &Cx, w: &WidgetRef, target: Area) -> bool {
        w.borrow::<View>()
            .is_some_and(|v| Self::view_owns_container_area(cx, &v, target))
            || (!target.is_empty() && w.area() == target && w.borrow::<View>().is_some())
    }

    fn is_plain_view_content_area(cx: &Cx, root: &WidgetRef, target: Area) -> bool {
        fn walk(
            cx: &Cx,
            w: &WidgetRef,
            target: Area,
            seen: &mut std::collections::HashSet<WidgetUid>,
        ) -> bool {
            if w.is_empty() || !w.visible() {
                return false;
            }
            if let Some(uid) = w.try_widget_uid() {
                if uid != WidgetUid(0) && !seen.insert(uid) {
                    return false;
                }
            }
            if let Some(v) = w.borrow::<View>() {
                if DocumentSelectionController::view_owns_container_area(cx, &v, target) {
                    return true;
                }
            }
            let mut children = Vec::new();
            w.children(&mut |_, child| {
                if !child.is_empty() && child.visible() {
                    children.push(child);
                }
            });
            children.iter().any(|c| walk(cx, c, target, seen))
        }
        if target.is_empty() {
            return false;
        }
        let mut seen = std::collections::HashSet::new();
        walk(cx, root, target, &mut seen)
    }

    #[inline]
    fn handled_allowed_for_spec(cx: &Cx, handled: Area, spec: &SelectableRegionSpec) -> bool {
        handled.is_empty()
            || spec.allowed_backdrop_area == Some(handled)
            || spec
                .scroll_container
                .as_ref()
                .is_some_and(|sc| Self::widget_view_owns_container_area(cx, sc, handled))
            || spec
                .clip_container
                .as_ref()
                .is_some_and(|cc| Self::widget_view_owns_container_area(cx, cc, handled))
            || Self::is_plain_view_content_area(cx, &spec.content, handled)
    }

    /// Processes post-widget-tree events for cross-page and modal text selection.
    ///
    /// Must be invoked **after** `ui.handle_event` (with `SelectableHostScope` entered around
    /// `ui.handle_event` and `cx.set_mouse_drag_scrolling(false)` enabled on startup).
    pub fn handle_post_event(
        &mut self,
        cx: &mut Cx,
        event: &Event,
        regions: &[SelectableRegionSpec],
        text_editor_focused: bool,
        shortcut_captured: bool,
        menu_open: bool,
    ) {
        if let Some(cur) = self.active_content.as_ref() {
            let still_live = {
                let _ov = self
                    .active_is_floating_overlay
                    .then(OverlaySelectionQueryScope::enter);
                !cur.is_empty() && cur.visible()
            };
            if !still_live {
                self.clear(cx);
            }
        }

        if self.auto_scroll_next_frame.is_event(event).is_some() && self.drag_anchor.is_some() {
            self.update_auto_scroll(cx);
            return;
        }

        match event {
            Event::WindowLostFocus(_) => {
                self.drag_anchor = None;
                self.drag_granularity = None;
                self.auto_scroll_next_frame = NextFrame::default();
            }
            Event::TextCopy(tc) => {
                if !text_editor_focused && tc.response.borrow().is_none() {
                    if let Some(sel) = self.selected_text() {
                        *tc.response.borrow_mut() = Some(sel);
                    }
                }
            }
            Event::KeyDown(ke) => {
                if text_editor_focused || shortcut_captured {
                    return;
                }
                let cmd = ke.modifiers.logo || ke.modifiers.control;
                if cmd && !ke.modifiers.alt && !ke.modifiers.shift {
                    match ke.key_code {
                        KeyCode::KeyC => {
                            if let Some(sel) = self.selected_text() {
                                cx.copy_to_clipboard(&sel);
                            }
                        }
                        KeyCode::KeyA => {
                            let target = self
                                .active_content
                                .as_ref()
                                .and_then(|cur| {
                                    regions.iter().find(|r| {
                                        r.content.try_widget_uid() == cur.try_widget_uid()
                                            && Self::region_text_len(r) > 0
                                    })
                                })
                                .or_else(|| {
                                    regions.iter().find(|r| {
                                        r.primary_for_select_all && Self::region_text_len(r) > 0
                                    })
                                })
                                .or_else(|| regions.iter().find(|r| Self::region_text_len(r) > 0));
                            if let Some(spec) = target {
                                let _ = self.select_all_in(cx, spec);
                            }
                        }
                        _ => {}
                    }
                } else if ke.key_code == KeyCode::Escape
                    && !menu_open
                    && cx.sweep_lock_area().is_none()
                    && self.has_selection()
                {
                    self.clear(cx);
                }
            }
            Event::MouseDown(me) => {
                if me.button != MouseButton::PRIMARY {
                    // Never clear active selection on secondary/right-click so browser
                    // `contextmenu -> Copy` can read and copy the highlighted text!
                    return;
                }
                if menu_open {
                    self.clear(cx);
                    return;
                }
                let handled = me.handled.get();
                let Some(hit_spec) = regions.iter().find(|spec| {
                    Self::handled_allowed_for_spec(cx, handled, spec)
                        && Self::region_contains_press(cx, spec, me.abs)
                }) else {
                    // An interactive control (Button, Input, Select, Slider, `[Copy]`, etc.)
                    // or outside backdrop claimed this press: clear static selection and stand down.
                    self.clear(cx);
                    return;
                };

                let same_region = self
                    .active_content
                    .as_ref()
                    .is_some_and(|prev| prev.try_widget_uid() == hit_spec.content.try_widget_uid());
                let prev_anchor = if same_region {
                    self.sel_range.map(|(a, _)| a)
                } else {
                    None
                };
                if !same_region {
                    self.clear(cx);
                }

                let direct_hit = {
                    let _ov = hit_spec
                        .is_floating_overlay
                        .then(OverlaySelectionQueryScope::enter);
                    if let Some(ao) = hit_spec.area_override {
                        let local = screen_to_draw_list_local(cx, ao, me.abs);
                        hit_spec
                            .content
                            .selection_point_to_char_index(cx, local)
                            .is_some()
                    } else {
                        widget_hits_selectable_text_directly(cx, &hit_spec.content, me.abs)
                    }
                };
                let Some(idx) = Self::clamped_index_in_content(
                    cx,
                    &hit_spec.content,
                    hit_spec.clip_container.as_ref(),
                    hit_spec.area_override,
                    hit_spec.is_floating_overlay,
                    me.abs,
                    true,
                ) else {
                    self.clear(cx);
                    return;
                };

                cx.claim_finger_drag(live_id!(mouse).into());
                // Keep `cx.key_focus()` at `Area::Empty` when selecting static prose so
                // `NavControl` (`Tab` / `Shift+Tab`) never gets stuck on a non-`NavStop` View!
                if !cx.key_focus().is_empty() {
                    cx.set_key_focus(Area::Empty);
                }

                self.active_content = Some(hit_spec.content.clone());
                self.active_clip_container = hit_spec.clip_container.clone();
                self.active_scroller = hit_spec.scroll_container.clone();
                self.active_area_override = hit_spec.area_override;
                self.active_is_floating_overlay = hit_spec.is_floating_overlay;
                self.last_drag_screen_abs = me.abs;

                let _ov = hit_spec
                    .is_floating_overlay
                    .then(OverlaySelectionQueryScope::enter);
                let taps = if self.last_tap_time.is_some_and(|prev_t| {
                    me.time >= prev_t
                        && (me.time - prev_t) <= 0.45
                        && (me.abs - self.last_tap_abs).length() <= 6.0
                }) {
                    let next = (self.tap_streak % 3) + 1;
                    self.tap_streak = next;
                    next
                } else {
                    self.tap_streak = 1;
                    1
                };
                self.last_tap_time = Some(me.time);
                self.last_tap_abs = me.abs;
                if me.modifiers.shift {
                    if let Some(anc) = prev_anchor {
                        self.drag_anchor = Some(anc);
                        self.drag_granularity = Some(DragGranularity::Char);
                        self.sel_range = (anc != idx).then_some((anc, idx));
                        if anc == idx {
                            hit_spec.content.selection_clear();
                        } else {
                            hit_spec.content.selection_set(anc, idx);
                        }
                        hit_spec.content.redraw(cx);
                        return;
                    }
                }

                if taps >= 3 && direct_hit {
                    let full = hit_spec.content.selection_get_full_text();
                    let (l0, l1) = line_bounds_at_byte(&full, idx);
                    self.drag_anchor = Some(l0);
                    self.drag_granularity = Some(DragGranularity::Line { origin: (l0, l1) });
                    self.sel_range = (l0 < l1).then_some((l0, l1));
                    if l0 < l1 {
                        hit_spec.content.selection_set(l0, l1);
                    } else {
                        hit_spec.content.selection_clear();
                    }
                    hit_spec.content.redraw(cx);
                } else if taps == 2 && direct_hit {
                    let full = hit_spec.content.selection_get_full_text();
                    let (w0, w1) = word_bounds_at_byte(&full, idx);
                    self.drag_anchor = Some(w0);
                    self.drag_granularity = Some(DragGranularity::Word { origin: (w0, w1) });
                    self.sel_range = (w0 < w1).then_some((w0, w1));
                    if w0 < w1 {
                        hit_spec.content.selection_set(w0, w1);
                    } else {
                        hit_spec.content.selection_clear();
                    }
                    hit_spec.content.redraw(cx);
                } else {
                    let had_sel = self.sel_range.take().is_some();
                    self.drag_anchor = Some(idx);
                    self.drag_granularity = Some(DragGranularity::Char);
                    hit_spec.content.selection_clear();
                    if had_sel {
                        hit_spec.content.redraw(cx);
                    }
                }
            }
            Event::MouseMove(mm) => {
                if self.drag_anchor.is_some() {
                    cx.set_cursor(MouseCursor::Text);
                    self.last_drag_screen_abs = mm.abs;
                    if let Some(content) = self.active_content.clone() {
                        let clipper = self.active_clip_container.clone();
                        if let Some(idx) = Self::clamped_index_in_content(
                            cx,
                            &content,
                            clipper.as_ref(),
                            self.active_area_override,
                            self.active_is_floating_overlay,
                            mm.abs,
                            true,
                        ) {
                            self.apply_drag_target(cx, idx);
                        }
                    }
                    self.update_auto_scroll(cx);
                } else if !menu_open {
                    let handled = mm.handled.get();
                    let over_text = regions.iter().any(|spec| {
                        Self::handled_allowed_for_spec(cx, handled, spec)
                            && Self::region_contains_press(cx, spec, mm.abs)
                            && {
                                let _ov = spec
                                    .is_floating_overlay
                                    .then(OverlaySelectionQueryScope::enter);
                                if let Some(ao) = spec.area_override {
                                    let local = screen_to_draw_list_local(cx, ao, mm.abs);
                                    spec.content
                                        .selection_point_to_char_index(cx, local)
                                        .is_some()
                                } else {
                                    widget_hits_selectable_text_directly(cx, &spec.content, mm.abs)
                                }
                            }
                    });
                    if over_text {
                        cx.set_cursor(MouseCursor::Text);
                    } else if cx.mouse_cursor() == MouseCursor::Text {
                        cx.set_cursor(MouseCursor::Default);
                    }
                }
            }
            Event::MouseUp(mu) if mu.button == MouseButton::PRIMARY => {
                self.drag_anchor = None;
                self.drag_granularity = None;
                self.auto_scroll_next_frame = NextFrame::default();
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unicode_word_and_line_bounds_respect_latin_cjk_and_zwj_emoji() {
        let sample = "fn make_kit() -> 汉字👨‍👩‍👧‍👦!\nSecond line\n";
        // Latin identifier token (`make_kit`):
        let idx_ident = sample.find("kit").unwrap();
        let (w0, w1) = word_bounds_at_byte(sample, idx_ident);
        assert_eq!(&sample[w0..w1], "make_kit");

        // CJK selects per individual Hanzi character (UAX #29):
        let idx_han = sample.find('字').unwrap();
        let (c0, c1) = word_bounds_at_byte(sample, idx_han);
        assert_eq!(&sample[c0..c1], "字");

        // Multi-codepoint ZWJ family Emoji remains a single atomic grapheme cluster:
        let idx_zwj = sample.find("👨‍👩‍👧‍👦").unwrap() + 7;
        let (e0, e1) = word_bounds_at_byte(sample, idx_zwj);
        assert_eq!(&sample[e0..e1], "👨‍👩‍👧‍👦");

        // Line bounds exclude trailing `\n` and handle final newline cleanly:
        let (l0, l1) = line_bounds_at_byte(sample, idx_han);
        assert_eq!(&sample[l0..l1], "fn make_kit() -> 汉字👨‍👩‍👧‍👦!");
        let (s0, s1) = line_bounds_at_byte(sample, sample.len());
        assert_eq!(&sample[s0..s1], "Second line");
    }

    #[cfg(all(feature = "feedback", feature = "data", feature = "rich-text"))]
    #[test]
    fn document_controller_selects_across_prose_alert_table_markdown_and_code_without_line_numbers()
    {
        use crate::prelude::*;
        use makepad_widgets::event::{
            KeyEvent, MouseDownEvent, MouseMoveEvent, MouseUpEvent, TextClipboardEvent,
        };
        use std::cell::{Cell, RefCell};

        makepad_widgets::test_cx::on_test_cx(|| {
            let mut cx = makepad_widgets::test_cx::checkout_test_cx(|vm| {
                makepad_widgets::script_mod(vm);
                crate::script_mod(vm);
            });
            let root = cx.with_vm(|vm| {
                let val = script_eval!(vm, {
                    use mod.prelude.widgets.*
                    use mod.kit.*
                    View{
                        width: 640
                        height: 860
                        flow: Down
                        scroller := ScrollYView{
                            new_batch: true
                            width: Fill
                            height: Fill
                            flow: Down
                            doc := View{
                                width: Fill
                                height: Fit
                                clip_x: false
                                clip_y: false
                                flow: Down
                                spacing: 10
                                heading := KitLabelTitle{ text: "Universal Copy Title" }
                                alert := KitAlertInfo{
                                    title: "Alert Header"
                                    description: "Alert body details."
                                }
                                tbl := KitTable{
                                    width: Fill
                                    caption: "Invoice summary"
                                }
                                md := KitMarkdownView{ width: Fill }
                                code := KitCodeBlock{
                                    title: "snippet.rs"
                                    language: "rs"
                                    show_line_numbers: true
                                    code: "let alpha = 42;\nlet beta = 99;"
                                }
                                act_btn := KitButton{ text: "Run Action" }
                            }
                        }
                    }
                });
                WidgetRef::script_from_value(vm, val)
            });
            cx.widget_tree().set_root_widget(root.clone());

            // Seed `KitTable` (including an overflowing long value to verify un-truncated full-cell copy)
            // and `KitMarkdownView` (including a numbered fenced code block whose gutter must not copy):
            let tbl = root.kit_table(&cx, ids!(tbl));
            let act_btn = root.button(&cx, ids!(act_btn));
            tbl.set_columns(
                &mut cx,
                vec![
                    TableColumnSpec::new("id", "ID"),
                    TableColumnSpec::new("note", "Note").with_min_width(48.0),
                ],
            );
            tbl.set_rows(
                &mut cx,
                vec![TableRowSpec::new(
                    "r1",
                    vec![
                        "INV-01".to_owned(),
                        "Full untruncated enterprise settlement payload for quarterly billing audit"
                            .to_owned(),
                    ],
                )],
            );
            let md = root.kit_markdown_view(&cx, ids!(md));
            md.set_markdown(
                &mut cx,
                "## Markdown Heading\n\n```rust\nfn md_line() {}\nfn md_next() {}\n```\n",
            );

            let pass = DrawPass::new(&mut cx);
            cx.passes[pass.draw_pass_id()].dpi_factor = Some(2.0);
            let mut list = DrawList2d::new(&mut cx);
            let draw_frame = |cx: &mut Cx, list: &mut DrawList2d, root: &WidgetRef| {
                let event = DrawEvent::default();
                let mut draw = CxDraw::new(cx, &event);
                let mut cx2d = Cx2d::new(&mut draw);
                cx2d.begin_pass(&pass, Some(2.0));
                list.begin_always(&mut cx2d);
                cx2d.begin_root_turtle(dvec2(640.0, 860.0), Layout::flow_down());
                let walk = root.walk(cx2d.cx.cx);
                let _ = root.draw_walk(&mut cx2d, &mut Scope::empty(), walk);
                cx2d.end_pass_sized_turtle();
                list.end(&mut cx2d);
                cx2d.end_pass(&pass);
            };
            draw_frame(&mut cx, &mut list, &root);

            let mut ctrl = DocumentSelectionController::default();
            let regions = vec![SelectableRegionSpec::inline(
                root.widget(&cx, ids!(doc)),
                Some(root.widget(&cx, ids!(scroller))),
                true,
            )];

            // 1. `Cmd+A` selects all non-interactive prose/alert/table/markdown/code text:
            let cmd_a = Event::KeyDown(KeyEvent {
                key_code: KeyCode::KeyA,
                is_repeat: false,
                modifiers: KeyModifiers {
                    logo: true,
                    ..Default::default()
                },
                time: 1.0,
            });
            {
                let _scope = SelectableHostScope::enter();
                root.handle_event(&mut cx, &cmd_a, &mut Scope::empty());
                ctrl.handle_post_event(&mut cx, &cmd_a, &regions, false, false, false);
            }
            assert!(
                cx.key_focus().is_empty(),
                "selecting static text must keep key_focus empty so Tab navigation never deadlocks"
            );

            let copy_resp = Rc::new(RefCell::new(None));
            let copy_ev = Event::TextCopy(TextClipboardEvent {
                response: copy_resp.clone(),
                rich: Rc::new(RefCell::new(None)),
            });
            ctrl.handle_post_event(&mut cx, &copy_ev, &[], false, false, false);
            let copied = copy_resp.borrow().clone().expect("expected copied text");

            assert!(copied.contains("Universal Copy Title"), "copied={copied:?}");
            assert!(copied.contains("Alert Header\nAlert body details."));
            assert!(
                copied.contains(
                    "ID\tNote\nINV-01\tFull untruncated enterprise settlement payload for quarterly billing audit"
                ),
                "table must format as TSV with full un-truncated cell text: {copied:?}"
            );
            assert!(copied.contains("Markdown Heading"));
            assert!(copied.contains("fn md_line() {}\nfn md_next() {}"));
            assert!(copied.contains("let alpha = 42;\nlet beta = 99;"));
            assert!(
                !copied.contains("\n1\n") && !copied.contains("1\tlet") && !copied.contains("Run Action"),
                "line numbers and interactive button text must never leak into copied text: {copied:?}"
            );

            // 2. Right-click (`SECONDARY`) must NOT clear active selection:
            let rclick = Event::MouseDown(MouseDownEvent {
                abs: dvec2(40.0, 20.0),
                button: MouseButton::SECONDARY,
                window_id: CxWindowPool::id_zero(),
                modifiers: KeyModifiers::default(),
                time: 1.1,
                handled: Cell::new(Area::Empty),
            });
            {
                let _scope = SelectableHostScope::enter();
                root.handle_event(&mut cx, &rclick, &mut Scope::empty());
                ctrl.handle_post_event(&mut cx, &rclick, &regions, false, false, false);
            }
            assert!(
                ctrl.has_selection(),
                "secondary right-click must preserve active selection"
            );

            // 3. Drag-selecting across `heading` into `alert` copies exact range, and clicking
            //    interactive `act_btn` fires `Clicked` while clearing static selection:
            let h_rect = root.widget(&cx, ids!(heading)).area().clipped_rect(&cx);
            let a_rect = root.widget(&cx, ids!(alert)).area().clipped_rect(&cx);
            let down = Event::MouseDown(MouseDownEvent {
                abs: dvec2(h_rect.pos.x + 2.0, h_rect.pos.y + h_rect.size.y * 0.5),
                button: MouseButton::PRIMARY,
                window_id: CxWindowPool::id_zero(),
                modifiers: KeyModifiers::default(),
                time: 2.0,
                handled: Cell::new(Area::Empty),
            });
            let mv = Event::MouseMove(MouseMoveEvent {
                abs: dvec2(a_rect.pos.x + 140.0, a_rect.pos.y + a_rect.size.y - 6.0),
                window_id: CxWindowPool::id_zero(),
                modifiers: KeyModifiers::default(),
                time: 2.05,
                handled: Cell::new(Area::Empty),
                lock_delta: dvec2(0.0, 0.0),
            });
            let up = Event::MouseUp(MouseUpEvent {
                abs: dvec2(a_rect.pos.x + 140.0, a_rect.pos.y + a_rect.size.y - 6.0),
                button: MouseButton::PRIMARY,
                window_id: CxWindowPool::id_zero(),
                modifiers: KeyModifiers::default(),
                time: 2.1,
            });
            for ev in [&down, &mv, &up] {
                let _scope = SelectableHostScope::enter();
                root.handle_event(&mut cx, ev, &mut Scope::empty());
                ctrl.handle_post_event(&mut cx, ev, &regions, false, false, false);
            }
            let drag_sel = ctrl
                .selected_text()
                .expect("expected cross-widget drag selection");
            assert!(
                drag_sel.contains("Universal Copy Title") && drag_sel.contains("Alert Header"),
                "drag selection across heading -> alert failed: {drag_sel:?}"
            );

            let btn_rect = root.widget(&cx, ids!(act_btn)).area().clipped_rect(&cx);
            let btn_pt = dvec2(
                btn_rect.pos.x + 20.0,
                btn_rect.pos.y + btn_rect.size.y * 0.5,
            );
            let btn_down = Event::MouseDown(MouseDownEvent {
                abs: btn_pt,
                button: MouseButton::PRIMARY,
                window_id: CxWindowPool::id_zero(),
                modifiers: KeyModifiers::default(),
                time: 3.0,
                handled: Cell::new(Area::Empty),
            });
            let btn_up = Event::MouseUp(MouseUpEvent {
                abs: btn_pt,
                button: MouseButton::PRIMARY,
                window_id: CxWindowPool::id_zero(),
                modifiers: KeyModifiers::default(),
                time: 3.05,
            });
            let down_actions = cx.capture_actions(|cx| {
                let _scope = SelectableHostScope::enter();
                root.handle_event(cx, &btn_down, &mut Scope::empty());
                ctrl.handle_post_event(cx, &btn_down, &regions, false, false, false);
            });
            let up_actions = cx.capture_actions(|cx| {
                let _scope = SelectableHostScope::enter();
                root.handle_event(cx, &btn_up, &mut Scope::empty());
                ctrl.handle_post_event(cx, &btn_up, &regions, false, false, false);
            });
            assert!(
                act_btn.pressed(&down_actions) && act_btn.clicked(&up_actions),
                "interactive KitButton click must fire normally"
            );
            assert!(
                !ctrl.has_selection(),
                "clicking an interactive button must clear static page selection"
            );
        });
    }
}
