//! Small static semantic table (`K-036 KitTable`, `features = ["data"]`)
//! aligned with `shadcn/ui` Base `Table` (`base-nova` `40px` medium header, `38px` rows with
//! `1px` bottom hairline & subtle hover, optional `bg-muted/50` footer, bottom caption).
//!
//! Preserves all column headers when `rows` is empty so column semantics remain intelligible,
//! isolates every data column inside its own clipped span with `"…"` visual truncation while
//! exposing the full un-truncated cell text to assistive technologies, and hosts keyboard-focusable
//! row action buttons in a strictly non-overlapping trailing column.
use crate::makepad_widgets::*;
pub use makepad_kit_model::{
    ResolvedTableColumnSpan, TableAlign, TableColumnSpec, TableMetrics, TableRowAction,
    TableRowSpec, TableState,
};

const MD: TableMetrics = TableMetrics::DEFAULT;

#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub enum KitTableAction {
    #[default]
    None,
    RowAction {
        row_id: String,
        action_id: String,
    },
}

script_mod! {
    use mod.prelude.widgets_internal.*
    use mod.widgets.*
    let p = mod.kit.palette

    mod.kit.DrawKitTableCardBase = #(DrawKitTableCard::script_component(vm))
    set_type_default() do #(DrawKitTableCard::script_shader(vm)){
        ..mod.draw.DrawQuad
    }

    mod.kit.DrawKitTableBandBase = #(DrawKitTableBand::script_component(vm))
    set_type_default() do #(DrawKitTableBand::script_shader(vm)){
        ..mod.draw.DrawQuad
    }

    mod.kit.KitTableCellWidgetBase = #(KitTableCellWidget::register_widget(vm))
    mod.kit.KitTableCellWidget = set_type_default() do mod.kit.KitTableCellWidgetBase{
        width: 100.0
        height: #(MD.row_height_px as f64)
        draw_selection +: {
            draw_call_group: @selection
            color: p.selection
        }
        draw_header +: {
            color: p.foreground
            text_style: mod.kit.medium{
                font_size: #(MD.font_px * 0.75)
                line_spacing: 1.0
            }
        }
        draw_cell +: {
            color: p.foreground
            text_style: mod.kit.regular{
                font_size: #(MD.font_px * 0.75)
                line_spacing: 1.0
            }
        }
        draw_footer +: {
            color: p.foreground
            text_style: mod.kit.medium{
                font_size: #(MD.font_px * 0.75)
                line_spacing: 1.0
            }
        }
        draw_bg +: {
            pixel: fn() {
                return vec4(0.0, 0.0, 0.0, 0.0)
            }
        }
    }

    mod.kit.KitTableRowActionBtn = mod.kit.KitButtonOutline{
        width: Fit
        height: 26.0
        padding: Inset{ left: 9.0 right: 9.0 top: 0.0 bottom: 0.0 }
        draw_bg +: { border_radius: 7.0 }
        draw_text +: {
            text_style: mod.kit.medium{
                font_size: #(12.0 * 0.75)
            }
        }
    }

    mod.kit.KitTableBase = #(KitTable::register_widget(vm))
    mod.kit.KitTable = set_type_default() do mod.kit.KitTableBase{
        width: Fill
        height: Fit
        visible: true
        enabled: true
        caption: ""
        empty_message: "No rows to display."
        a11y_name: "Table"

        cell_template: mod.kit.KitTableCellWidget{}
        action_btn_template: mod.kit.KitTableRowActionBtn{}

        draw_selection +: {
            draw_call_group: @selection
            color: p.selection
        }
        draw_empty +: {
            color: p.muted
            text_style: mod.kit.regular{
                font_size: #(MD.font_px * 0.75)
                line_spacing: 1.2
            }
        }
        draw_caption +: {
            color: p.muted
            text_style: mod.kit.regular{
                font_size: #(MD.caption_font_px * 0.75)
                line_spacing: 1.25
            }
        }

        draw_band +: {
            hover_fill: uniform(p.ghost_hover)
            footer_fill: uniform(p.secondary)
            sep_color: uniform(p.separator)
            pixel: fn() {
                let q = self.pos * self.rect_size
                let dpi = max(self.draw_pass.dpi_factor, 1.0)
                let one_px = max(1.0, floor(dpi + 0.5)) / dpi

                let bg_alpha = max(self.hover, self.is_footer * 0.55)
                let bg_col = mix(self.hover_fill, self.footer_fill, self.is_footer)
                let bg = Pal.premul(bg_col) * bg_alpha

                let top_mask = step(0.0, q.y) * step(q.y, one_px) * self.top_border
                let bot_mask = step(self.rect_size.y - one_px, q.y) * step(q.y, self.rect_size.y) * self.bottom_border
                let line = Pal.premul(self.sep_color) * max(top_mask, bot_mask)

                return bg * (1.0 - max(top_mask, bot_mask)) + line
            }
        }

        draw_card +: {
            border_radius: #(MD.radius_px as f64)
            fill_color: uniform(p.card)
            stroke_color: uniform(p.card_stroke)
            pixel: fn() {
                let q = self.pos * self.rect_size
                let dpi = max(self.draw_pass.dpi_factor, 1.0)
                let origin = self.rect_pos + self.draw_list.view_shift
                let lo = floor(origin * dpi + vec2(0.5)) / dpi - origin
                let hi = floor((origin + self.rect_size) * dpi + vec2(0.5)) / dpi - origin
                let r = min(self.border_radius, min(hi.x - lo.x, hi.y - lo.y) * 0.5)
                let d = abs(q - (lo + hi) * 0.5) - (hi - lo) * 0.5 + vec2(r)
                let dist = length(max(d, vec2(0.0))) + min(max(d.x, d.y), 0.0) - r

                let outside = clamp(0.5 - dist * dpi, 0.0, 1.0)
                let inside = clamp(0.5 - (dist + 1.0) * dpi, 0.0, 1.0)
                return Pal.premul(self.fill_color) * inside
                    + Pal.premul(self.stroke_color) * (outside - inside)
            }
        }
    }
}

#[derive(Script, ScriptHook)]
#[repr(C)]
pub struct DrawKitTableCard {
    #[deref]
    draw_super: DrawQuad,
    #[live(10.0)]
    pub border_radius: f32,
}

#[derive(Script, ScriptHook)]
#[repr(C)]
pub struct DrawKitTableBand {
    #[deref]
    draw_super: DrawQuad,
    #[live]
    pub hover: f32,
    #[live]
    pub is_footer: f32,
    #[live]
    pub top_border: f32,
    #[live]
    pub bottom_border: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
enum TableCellRole {
    #[default]
    Data,
    Header,
    Footer,
}

pub(crate) fn truncate_single_line_with_ellipsis(
    cx: &mut Cx,
    draw_text: &mut DrawText,
    full_text: &str,
    max_width_px: f64,
) -> String {
    if full_text.is_empty() || max_width_px <= 4.0 {
        return String::new();
    }
    let scale = draw_text.font_scale.max(0.0001) as f64;
    let full_laid = draw_text.layout(cx, 0.0, 0.0, None, false, Align::default(), full_text);
    if (full_laid.size_in_lpxs.width as f64) * scale <= max_width_px + 0.5 {
        return full_text.to_owned();
    }
    let ell = "…";
    let ell_laid = draw_text.layout(cx, 0.0, 0.0, None, false, Align::default(), ell);
    let ell_w = (ell_laid.size_in_lpxs.width as f64) * scale;
    if max_width_px <= ell_w + 2.0 {
        return ell.to_owned();
    }
    let chars: Vec<char> = full_text.chars().collect();
    let mut lo = 0usize;
    let mut hi = chars.len();
    while lo < hi {
        let mid = (lo + hi).div_ceil(2);
        let mut candidate: String = chars[..mid].iter().collect();
        candidate.push('…');
        let claid = draw_text.layout(cx, 0.0, 0.0, None, false, Align::default(), &candidate);
        if (claid.size_in_lpxs.width as f64) * scale <= max_width_px + 0.5 {
            lo = mid;
        } else {
            hi = mid - 1;
        }
    }
    let mut out: String = chars[..lo].iter().collect();
    out.push('…');
    out
}

#[derive(Script, ScriptHook, WidgetRef, WidgetSet, WidgetRegister)]
pub struct KitTableCellWidget {
    #[uid]
    uid: WidgetUid,
    #[source]
    source: ScriptObjectRef,
    #[walk]
    walk: Walk,
    #[live]
    draw_bg: DrawQuad,
    #[live]
    draw_selection: DrawColor,
    #[live]
    draw_header: DrawText,
    #[live]
    draw_cell: DrawText,
    #[live]
    draw_footer: DrawText,

    #[rust]
    cell_role: TableCellRole,
    #[rust]
    header_label: String,
    #[rust]
    full_text: String,
    #[rust]
    align: TableAlign,
    #[rust]
    width_px: f64,
    #[rust]
    height_px: f64,
    #[rust]
    text_spans: crate::selection::LaidoutSpanGroup,
}

impl KitTableCellWidget {
    fn configure(
        &mut self,
        cell_role: TableCellRole,
        header_label: String,
        full_text: String,
        align: TableAlign,
        width_px: f64,
        height_px: f64,
    ) {
        self.cell_role = cell_role;
        self.header_label = header_label;
        self.full_text = full_text;
        self.align = align;
        self.width_px = width_px;
        self.height_px = height_px;
    }
}

impl WidgetNode for KitTableCellWidget {
    fn widget_uid(&self) -> WidgetUid {
        self.uid
    }

    fn walk(&mut self, _cx: &mut Cx) -> Walk {
        Walk::fixed(self.width_px, self.height_px)
    }

    fn area(&self) -> Area {
        self.draw_bg.area()
    }

    fn redraw(&mut self, cx: &mut Cx) {
        self.draw_bg.redraw(cx);
    }

    fn selection_text_len(&self) -> usize {
        self.text_spans.text_len(true)
    }

    fn selection_point_to_char_index(&self, cx: &Cx, abs: DVec2) -> Option<usize> {
        self.text_spans
            .point_to_char_index(cx, true, Some(self.draw_bg.area()), abs)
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
        self.text_spans.get_full_text(true)
    }
}

impl Widget for KitTableCellWidget {
    fn semantics(&self, _cx: &Cx, node: &mut a11y_tree::Node) {
        node.role = match self.cell_role {
            TableCellRole::Header => a11y_tree::Role::ColumnHeader,
            TableCellRole::Data | TableCellRole::Footer => a11y_tree::Role::Cell,
        };
        let a11y_name = if self.cell_role == TableCellRole::Header || self.header_label.is_empty() {
            self.full_text.clone()
        } else {
            format!("{}: {}", self.header_label, self.full_text)
        };
        // Full un-truncated text is ALWAYS exposed to assistive technologies!
        makepad_platform::a11y::set_string(&mut node.name, &a11y_name);
        makepad_platform::a11y::set_string(&mut node.value, &self.full_text);
    }

    fn is_interactive(&self) -> bool {
        false
    }

    fn handle_event(&mut self, _cx: &mut Cx, _event: &Event, _scope: &mut Scope) {}

    fn draw_walk(&mut self, cx: &mut Cx2d, _scope: &mut Scope, _walk: Walk) -> DrawStep {
        let pad_x = MD.cell_pad_x_px as f64;
        let inner_w = (self.width_px - pad_x * 2.0).max(4.0);

        let dt = match self.cell_role {
            TableCellRole::Header => &mut self.draw_header,
            TableCellRole::Data => &mut self.draw_cell,
            TableCellRole::Footer => &mut self.draw_footer,
        };
        let display = truncate_single_line_with_ellipsis(cx.cx.cx, dt, &self.full_text, inner_w);
        let laid = dt.layout(cx.cx.cx, 0.0, 0.0, None, false, Align::default(), &display);
        let tw = (laid.size_in_lpxs.width * dt.font_scale) as f64;
        let th = (laid.size_in_lpxs.height * dt.font_scale) as f64;

        let left_pad = match self.align {
            TableAlign::Left => pad_x,
            TableAlign::Center => pad_x + ((inner_w - tw) * 0.5).max(0.0),
            TableAlign::Right => pad_x + (inner_w - tw).max(0.0),
        };
        let top_pad = ((self.height_px - th) * 0.5).max(0.0);

        self.text_spans.begin_draw(cx, &mut self.draw_selection);
        self.draw_bg.begin(
            cx,
            Walk::fixed(self.width_px, self.height_px),
            Layout {
                padding: Inset {
                    left: left_pad,
                    right: pad_x,
                    top: top_pad,
                    bottom: 0.0,
                },
                clip_x: true,
                clip_y: true,
                ..Default::default()
            },
        );
        let rect = dt.draw_walk_laidout(cx, Walk::fit(), &laid);
        self.text_spans.push_laidout(
            cx,
            &mut self.draw_selection,
            rect,
            laid,
            &display,
            Some(self.full_text.clone()),
            dt.font_scale,
            dt.ink_centered,
            "",
        );
        self.draw_bg.end(cx);
        DrawStep::done()
    }
}

#[derive(Script, WidgetRef, WidgetSet, WidgetRegister)]
pub struct KitTable {
    #[uid]
    uid: WidgetUid,
    #[source]
    source: ScriptObjectRef,
    #[walk]
    walk: Walk,
    #[live]
    draw_card: DrawKitTableCard,
    #[live]
    draw_band: DrawKitTableBand,
    #[live]
    draw_selection: DrawColor,
    #[live]
    draw_empty: DrawText,
    #[live]
    draw_caption: DrawText,

    #[live(true)]
    pub visible: bool,
    #[live(true)]
    pub enabled: bool,
    #[live]
    pub caption: ArcStringMut,
    #[live]
    pub empty_message: ArcStringMut,
    #[live]
    pub a11y_name: ArcStringMut,

    #[live]
    cell_template: ScriptObjectRef,
    #[live]
    action_btn_template: ScriptObjectRef,

    #[rust]
    seeded: bool,
    #[rust]
    runtime_visible: bool,
    #[rust]
    runtime_enabled: bool,
    #[rust]
    state: TableState,
    #[rust]
    cell_pool: Vec<WidgetRef>,
    #[rust]
    mounted_cells: Vec<WidgetRef>,
    #[rust]
    action_btn_pool: Vec<WidgetRef>,
    /// Active row action buttons: `(row_id, action_id, button_ref)`
    #[rust]
    mounted_action_btns: Vec<(String, String, WidgetRef)>,
    #[rust]
    mounted_cell_seps: Vec<&'static str>,
    #[rust]
    outer_area: Area,
    #[rust]
    extra_spans: crate::selection::LaidoutSpanGroup,
}

impl KitTable {
    pub fn state(&self) -> &TableState {
        &self.state
    }

    pub fn set_columns(&mut self, cx: &mut Cx, columns: Vec<TableColumnSpec>) {
        self.state.set_columns(columns);
        self.sync_action_buttons(cx);
        cx.widget_tree_mark_dirty(self.uid);
        self.redraw(cx);
    }

    pub fn set_rows(&mut self, cx: &mut Cx, rows: Vec<TableRowSpec>) {
        self.state.set_rows(rows);
        self.sync_action_buttons(cx);
        cx.widget_tree_mark_dirty(self.uid);
        self.redraw(cx);
    }

    pub fn set_footer_cells(&mut self, cx: &mut Cx, cells: Vec<String>) {
        self.state.set_footer_cells(cells);
        cx.widget_tree_mark_dirty(self.uid);
        self.redraw(cx);
    }

    pub fn set_caption(&mut self, cx: &mut Cx, caption: &str) {
        self.caption.set(caption);
        self.state.set_caption(caption);
        self.redraw(cx);
    }

    pub fn set_empty_message(&mut self, cx: &mut Cx, message: &str) {
        self.empty_message.set(message);
        self.state.set_empty_message(message);
        self.redraw(cx);
    }

    pub fn set_action_column(&mut self, cx: &mut Cx, header: &str, width_px: f64) {
        self.state.set_action_column(header, width_px);
        self.redraw(cx);
    }

    pub fn set_enabled(&mut self, cx: &mut Cx, enabled: bool) {
        self.runtime_enabled = enabled;
        if self.enabled != enabled {
            self.enabled = enabled;
            self.sync_action_buttons(cx);
            self.redraw(cx);
        }
    }

    fn sync_action_buttons(&mut self, cx: &mut Cx) {
        self.mounted_action_btns.clear();
        if self.action_btn_template.is_zero() {
            return;
        }
        let tpl = self.action_btn_template.as_object();
        let mut cursor = 0usize;
        for row in self.state.rows() {
            if let Some(act) = &row.action {
                while self.action_btn_pool.len() <= cursor {
                    let btn = cx.with_vm(|vm| WidgetRef::script_from_value(vm, tpl.into()));
                    self.action_btn_pool.push(btn);
                }
                let btn = self.action_btn_pool[cursor].clone();
                cursor += 1;
                btn.set_text(cx, &act.label);
                btn.as_button()
                    .set_disabled(cx, !self.enabled || !act.enabled);
                self.mounted_action_btns
                    .push((row.id.clone(), act.action_id.clone(), btn));
            }
        }
    }

    fn acquire_cell(&mut self, cx: &mut Cx, cursor: &mut usize) -> Option<WidgetRef> {
        if self.cell_template.is_zero() {
            return None;
        }
        let tpl = self.cell_template.as_object();
        while self.cell_pool.len() <= *cursor {
            let cell = cx.with_vm(|vm| WidgetRef::script_from_value(vm, tpl.into()));
            self.cell_pool.push(cell);
        }
        let cell = self.cell_pool[*cursor].clone();
        *cursor += 1;
        Some(cell)
    }

    fn cell_parts(&self) -> Vec<crate::selection::ChildSelectionPart> {
        crate::selection::collect_child_selection_parts(self.mounted_cells.iter().enumerate().map(
            |(i, c)| {
                let sep = self.mounted_cell_seps.get(i).copied().unwrap_or("\n");
                (c.clone(), sep)
            },
        ))
    }
}

impl ScriptHook for KitTable {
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
            self.runtime_visible = self.visible;
            self.runtime_enabled = self.enabled;
            self.state = TableState::new();
            if !self.caption.as_ref().is_empty() {
                self.state.set_caption(self.caption.as_ref());
            }
            if !self.empty_message.as_ref().is_empty() {
                self.state.set_empty_message(self.empty_message.as_ref());
            }
        } else if is_reload && self.seeded {
            self.visible = self.runtime_visible;
            self.enabled = self.runtime_enabled;
            self.cell_pool.clear();
            self.mounted_cells.clear();
            self.action_btn_pool.clear();
        } else {
            self.runtime_visible = self.visible;
            self.runtime_enabled = self.enabled;
        }
        vm.with_cx_mut(|cx| self.sync_action_buttons(cx));
    }
}

impl WidgetNode for KitTable {
    fn widget_uid(&self) -> WidgetUid {
        self.uid
    }

    fn walk(&mut self, _cx: &mut Cx) -> Walk {
        self.walk
    }

    fn area(&self) -> Area {
        if !self.outer_area.is_empty() {
            self.outer_area
        } else {
            self.draw_card.area()
        }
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
        for c in &self.mounted_cells {
            c.redraw(cx);
        }
        for (_, _, btn) in &self.mounted_action_btns {
            btn.redraw(cx);
        }
    }

    fn children(&self, visit: &mut dyn FnMut(LiveId, WidgetRef)) {
        if !self.visible {
            return;
        }
        for (i, cell) in self.mounted_cells.iter().enumerate() {
            visit(LiveId::from_num(live_id!(tcell).0, i as u64), cell.clone());
        }
        for (i, (_, _, btn)) in self.mounted_action_btns.iter().enumerate() {
            visit(LiveId::from_num(live_id!(tact).0, i as u64), btn.clone());
        }
    }

    fn find_widgets_from_point(&self, cx: &Cx, point: DVec2, found: &mut dyn FnMut(&WidgetRef)) {
        if !self.visible {
            return;
        }
        for (_, _, btn) in &self.mounted_action_btns {
            btn.find_widgets_from_point(cx, point, found);
        }
    }

    fn selection_text_len(&self) -> usize {
        if !self.visible {
            return 0;
        }
        let cells_len = crate::selection::parts_text_len(&self.cell_parts());
        let extra_len = self.extra_spans.text_len(true);
        match (cells_len, extra_len) {
            (0, e) => e,
            (c, 0) => c,
            (c, e) => c + 1 + e,
        }
    }

    fn selection_point_to_char_index(&self, cx: &Cx, abs: DVec2) -> Option<usize> {
        if !self.visible {
            return None;
        }
        let parts = self.cell_parts();
        let cells_len = crate::selection::parts_text_len(&parts);
        for p in &parts {
            if let Some(v) = p.child.selection_point_to_char_index(cx, abs) {
                return Some(p.offset + v);
            }
        }
        let extra_base = if cells_len > 0 { cells_len + 1 } else { 0 };
        if let Some(ev) = self.extra_spans.point_to_char_index(cx, true, None, abs) {
            return Some(extra_base + ev);
        }
        if cells_len > 0 {
            return crate::selection::parts_point_to_char_index(cx, self.area(), &parts, abs);
        }
        self.extra_spans
            .point_to_char_index(cx, true, Some(self.area()), abs)
    }

    fn selection_set(&mut self, anchor: usize, cursor: usize) {
        let parts = self.cell_parts();
        let cells_len = crate::selection::parts_text_len(&parts);
        let (a, b) = (anchor.min(cursor), anchor.max(cursor));
        crate::selection::parts_selection_set(&parts, a, b.min(cells_len));
        let extra_base = if cells_len > 0 { cells_len + 1 } else { 0 };
        let extra_len = self.extra_spans.text_len(true);
        if extra_len > 0 && b > extra_base {
            self.extra_spans
                .set_selection(a.saturating_sub(extra_base), b - extra_base);
        } else {
            self.extra_spans.clear_selection();
        }
    }

    fn selection_clear(&mut self) {
        crate::selection::parts_selection_clear(self.mounted_cells.iter().cloned());
        self.extra_spans.clear_selection();
    }

    fn selection_select_all(&mut self) {
        crate::selection::parts_selection_select_all(&self.cell_parts());
        self.extra_spans.select_all();
    }

    fn selection_get_text_for_range(&self, start: usize, end: usize) -> String {
        if !self.visible {
            return String::new();
        }
        let parts = self.cell_parts();
        let cells_len = crate::selection::parts_text_len(&parts);
        let extra_len = self.extra_spans.text_len(true);
        let total = self.selection_text_len();
        let (a, b) = (start.min(end).min(total), start.max(end).min(total));
        if a >= b {
            return String::new();
        }
        let mut out = String::new();
        if cells_len > 0 && a < cells_len {
            out.push_str(&crate::selection::parts_get_text_for_range(
                &parts,
                a,
                b.min(cells_len),
            ));
        }
        let extra_base = if cells_len > 0 { cells_len + 1 } else { 0 };
        if cells_len > 0 && extra_len > 0 && a <= cells_len && b > cells_len {
            out.push('\n');
        }
        if extra_len > 0 && b > extra_base {
            out.push_str(
                &self
                    .extra_spans
                    .get_text_for_range(a.saturating_sub(extra_base), b - extra_base),
            );
        }
        out
    }

    fn selection_get_full_text(&self) -> String {
        let len = self.selection_text_len();
        self.selection_get_text_for_range(0, len)
    }
}

impl Widget for KitTable {
    fn semantics(&self, _cx: &Cx, node: &mut a11y_tree::Node) {
        node.role = a11y_tree::Role::Table;
        node.states.set(a11y_tree::States::DISABLED, !self.enabled);
        let title = {
            let n = self.a11y_name.as_ref().trim();
            if !n.is_empty() {
                n
            } else if !self.state.caption().is_empty() {
                self.state.caption()
            } else {
                "Table"
            }
        };
        let summary = format!(
            "{title} ({} columns, {} rows)",
            self.state.columns().len(),
            self.state.rows().len()
        );
        makepad_platform::a11y::set_string(&mut node.name, &summary);
    }

    fn is_interactive(&self) -> bool {
        false
    }

    fn handle_event(&mut self, cx: &mut Cx, event: &Event, scope: &mut Scope) {
        if !self.visible || !self.enabled {
            return;
        }
        let snapshot = self.mounted_action_btns.clone();
        for (row_id, action_id, btn) in snapshot {
            let acts = cx.capture_actions(|cx| {
                btn.handle_event(cx, event, scope);
            });
            if btn.as_button().clicked(&acts) {
                cx.widget_action(self.uid, KitTableAction::RowAction { row_id, action_id });
                return;
            }
        }
    }

    fn draw_walk(&mut self, cx: &mut Cx2d, scope: &mut Scope, walk: Walk) -> DrawStep {
        if !self.visible {
            return DrawStep::done();
        }
        let prev_cells_len = self.mounted_cells.len();
        self.mounted_cells.clear();
        self.mounted_cell_seps.clear();
        self.extra_spans.begin_draw(cx, &mut self.draw_selection);
        let mut cell_cursor = 0usize;

        cx.begin_turtle(
            walk,
            Layout {
                flow: Flow::Down,
                spacing: 8.0,
                clip_x: false,
                clip_y: false,
                ..Default::default()
            },
        );

        // Outer rounded card
        self.draw_card.begin(
            cx,
            Walk::fill_fit(),
            Layout {
                flow: Flow::Down,
                padding: Inset {
                    left: 1.0,
                    right: 1.0,
                    top: 1.0,
                    bottom: 1.0,
                },
                clip_x: false,
                clip_y: false,
                ..Default::default()
            },
        );

        let inner_w = cx.turtle().inner_width().max(120.0);
        let (data_spans, act_span) = self.state.resolve_column_spans(inner_w);
        let header_h = MD.header_height_px as f64;
        let row_h = MD.row_height_px as f64;
        let footer_h = MD.footer_height_px as f64;

        // 1. Header row (ALWAYS rendered even when `rows` is empty!)
        if !self.state.columns().is_empty() {
            self.draw_band.hover = 0.0;
            self.draw_band.is_footer = 0.0;
            self.draw_band.top_border = 0.0;
            self.draw_band.bottom_border = 1.0;
            self.draw_band.begin(
                cx,
                Walk::fixed(inner_w, header_h),
                Layout {
                    flow: Flow::right(),
                    clip_x: true,
                    clip_y: true,
                    ..Default::default()
                },
            );
            let cols = self.state.columns().to_vec();
            for (i, col) in cols.iter().enumerate() {
                let w = data_spans.get(i).map_or(80.0, |s| s.width_px);
                if let Some(cell) = self.acquire_cell(cx.cx.cx, &mut cell_cursor) {
                    if let Some(mut c) = cell.borrow_mut::<KitTableCellWidget>() {
                        c.configure(
                            TableCellRole::Header,
                            col.header.clone(),
                            col.header.clone(),
                            col.align,
                            w,
                            header_h,
                        );
                    }
                    let _ = cell.draw_walk(cx, scope, Walk::fixed(w, header_h));
                    self.mounted_cell_seps
                        .push(if i == 0 { "\n" } else { "\t" });
                    self.mounted_cells.push(cell);
                }
            }
            if let Some(aspan) = act_span {
                if let Some(cell) = self.acquire_cell(cx.cx.cx, &mut cell_cursor) {
                    if let Some(mut c) = cell.borrow_mut::<KitTableCellWidget>() {
                        c.configure(
                            TableCellRole::Header,
                            "Actions".to_owned(),
                            "Actions".to_owned(),
                            TableAlign::Right,
                            aspan.width_px,
                            header_h,
                        );
                    }
                    let _ = cell.draw_walk(cx, scope, Walk::fixed(aspan.width_px, header_h));
                    self.mounted_cell_seps.push("\t");
                    self.mounted_cells.push(cell);
                }
            }
            self.draw_band.end(cx);
        }

        // 2. Body rows or intelligible empty message band
        if self.state.rows().is_empty() {
            let empty_h = 52.0;
            let msg = if !self.empty_message.as_ref().trim().is_empty() {
                self.empty_message.as_ref().trim().to_owned()
            } else {
                self.state.empty_message().to_owned()
            };
            let elaid =
                self.draw_empty
                    .layout(cx.cx.cx, 0.0, 0.0, None, false, Align::default(), &msg);
            let tw = (elaid.size_in_lpxs.width * self.draw_empty.font_scale) as f64;
            let th = (elaid.size_in_lpxs.height * self.draw_empty.font_scale) as f64;
            cx.begin_turtle(
                Walk::fixed(inner_w, empty_h),
                Layout {
                    padding: Inset {
                        left: ((inner_w - tw) * 0.5).max(12.0),
                        top: ((empty_h - th) * 0.5).max(0.0),
                        ..Default::default()
                    },
                    clip_x: true,
                    clip_y: true,
                    ..Default::default()
                },
            );
            let erect = self.draw_empty.draw_walk_laidout(cx, Walk::fit(), &elaid);
            self.extra_spans.push_laidout(
                cx,
                &mut self.draw_selection,
                erect,
                elaid,
                &msg,
                None,
                self.draw_empty.font_scale,
                self.draw_empty.ink_centered,
                "\n",
            );
            cx.end_turtle();
        } else {
            let cols = self.state.columns().to_vec();
            let rows = self.state.rows().to_vec();
            let has_footer = !self.state.footer_cells().is_empty();
            let mut act_btn_idx = 0usize;

            for (r_idx, row) in rows.iter().enumerate() {
                let is_last = r_idx + 1 == rows.len();
                self.draw_band.hover = 0.0;
                self.draw_band.is_footer = 0.0;
                self.draw_band.top_border = 0.0;
                self.draw_band.bottom_border = if !is_last || has_footer { 1.0 } else { 0.0 };
                self.draw_band.begin(
                    cx,
                    Walk::fixed(inner_w, row_h),
                    Layout {
                        flow: Flow::right(),
                        align: Align { x: 0.0, y: 0.5 },
                        clip_x: false,
                        clip_y: false,
                        ..Default::default()
                    },
                );

                for (c_idx, col) in cols.iter().enumerate() {
                    let w = data_spans.get(c_idx).map_or(80.0, |s| s.width_px);
                    let val = row.cells.get(c_idx).cloned().unwrap_or_default();
                    if let Some(cell) = self.acquire_cell(cx.cx.cx, &mut cell_cursor) {
                        if let Some(mut c) = cell.borrow_mut::<KitTableCellWidget>() {
                            c.configure(
                                TableCellRole::Data,
                                col.header.clone(),
                                val,
                                col.align,
                                w,
                                row_h,
                            );
                        }
                        let _ = cell.draw_walk(cx, scope, Walk::fixed(w, row_h));
                        self.mounted_cell_seps
                            .push(if c_idx == 0 { "\n" } else { "\t" });
                        self.mounted_cells.push(cell);
                    }
                }

                // Isolated trailing action column: `clip_x: false, clip_y: false` so `:focus-visible` halo is never clipped!
                if let Some(aspan) = act_span {
                    cx.begin_turtle(
                        Walk::fixed(aspan.width_px, row_h),
                        Layout {
                            flow: Flow::right(),
                            align: Align { x: 1.0, y: 0.5 },
                            padding: Inset {
                                right: MD.cell_pad_x_px as f64,
                                ..Default::default()
                            },
                            clip_x: false,
                            clip_y: false,
                            ..Default::default()
                        },
                    );
                    if row.action.is_some() {
                        if let Some((_, _, btn)) = self.mounted_action_btns.get(act_btn_idx) {
                            act_btn_idx += 1;
                            let bw = btn.walk(cx.cx.cx);
                            let _ = btn.draw_walk(cx, scope, bw);
                        }
                    }
                    cx.end_turtle();
                }

                self.draw_band.end(cx);
            }
        }

        // 3. Optional footer row (`bg-muted/50` + `1px` top border)
        if !self.state.footer_cells().is_empty() && !self.state.columns().is_empty() {
            self.draw_band.hover = 0.0;
            self.draw_band.is_footer = 1.0;
            self.draw_band.top_border = 1.0;
            self.draw_band.bottom_border = 0.0;
            self.draw_band.begin(
                cx,
                Walk::fixed(inner_w, footer_h),
                Layout {
                    flow: Flow::right(),
                    clip_x: true,
                    clip_y: true,
                    ..Default::default()
                },
            );
            let cols = self.state.columns().to_vec();
            let fcells = self.state.footer_cells().to_vec();
            for (c_idx, col) in cols.iter().enumerate() {
                let w = data_spans.get(c_idx).map_or(80.0, |s| s.width_px);
                let val = fcells.get(c_idx).cloned().unwrap_or_default();
                if let Some(cell) = self.acquire_cell(cx.cx.cx, &mut cell_cursor) {
                    if let Some(mut c) = cell.borrow_mut::<KitTableCellWidget>() {
                        c.configure(
                            TableCellRole::Footer,
                            col.header.clone(),
                            val,
                            col.align,
                            w,
                            footer_h,
                        );
                    }
                    let _ = cell.draw_walk(cx, scope, Walk::fixed(w, footer_h));
                    self.mounted_cell_seps
                        .push(if c_idx == 0 { "\n" } else { "\t" });
                    self.mounted_cells.push(cell);
                }
            }
            if let Some(aspan) = act_span {
                cx.walk_turtle(Walk::fixed(aspan.width_px, footer_h));
            }
            self.draw_band.end(cx);
        }

        self.draw_card.end(cx);

        // 4. Optional bottom caption
        let cap = if !self.caption.as_ref().trim().is_empty() {
            self.caption.as_ref().trim().to_owned()
        } else {
            self.state.caption().trim().to_owned()
        };
        if !cap.is_empty() {
            let max_w = cx.turtle().inner_width().max(120.0);
            let claid = self.draw_caption.layout(
                cx.cx.cx,
                0.0,
                0.0,
                Some((max_w as f32) / self.draw_caption.font_scale.max(0.0001)),
                true,
                Align { x: 0.5, y: 0.0 },
                &cap,
            );
            let ch = ((claid.size_in_lpxs.height * self.draw_caption.font_scale) as f64).max(16.0);
            let crect = self
                .draw_caption
                .draw_walk_laidout(cx, Walk::fixed(max_w, ch), &claid);
            self.extra_spans.push_laidout(
                cx,
                &mut self.draw_selection,
                crect,
                claid,
                &cap,
                None,
                self.draw_caption.font_scale,
                self.draw_caption.ink_centered,
                "\n",
            );
        }

        if self.mounted_cells.len() != prev_cells_len {
            cx.cx.widget_tree_mark_dirty(self.uid);
        }

        cx.end_turtle_with_area(&mut self.outer_area);
        DrawStep::done()
    }
}

impl KitTableRef {
    pub fn row_action(&self, actions: &Actions) -> Option<(String, String)> {
        let uid = self.borrow()?.widget_uid();
        for act in actions.filter_widget_actions_cast::<KitTableAction>(uid) {
            if let KitTableAction::RowAction { row_id, action_id } = act {
                return Some((row_id, action_id));
            }
        }
        None
    }

    pub fn column_count(&self) -> usize {
        self.borrow()
            .map_or(0, |inner| inner.state().columns().len())
    }

    pub fn row_count(&self) -> usize {
        self.borrow().map_or(0, |inner| inner.state().rows().len())
    }

    pub fn set_columns(&self, cx: &mut Cx, columns: Vec<TableColumnSpec>) {
        if let Some(mut inner) = self.borrow_mut() {
            inner.set_columns(cx, columns);
        }
    }

    pub fn set_rows(&self, cx: &mut Cx, rows: Vec<TableRowSpec>) {
        if let Some(mut inner) = self.borrow_mut() {
            inner.set_rows(cx, rows);
        }
    }

    pub fn set_footer_cells(&self, cx: &mut Cx, cells: Vec<String>) {
        if let Some(mut inner) = self.borrow_mut() {
            inner.set_footer_cells(cx, cells);
        }
    }

    pub fn set_caption(&self, cx: &mut Cx, caption: &str) {
        if let Some(mut inner) = self.borrow_mut() {
            inner.set_caption(cx, caption);
        }
    }

    pub fn set_empty_message(&self, cx: &mut Cx, message: &str) {
        if let Some(mut inner) = self.borrow_mut() {
            inner.set_empty_message(cx, message);
        }
    }

    pub fn set_action_column(&self, cx: &mut Cx, header: &str, width_px: f64) {
        if let Some(mut inner) = self.borrow_mut() {
            inner.set_action_column(cx, header, width_px);
        }
    }

    pub fn set_enabled(&self, cx: &mut Cx, enabled: bool) {
        if let Some(mut inner) = self.borrow_mut() {
            inner.set_enabled(cx, enabled);
        }
    }
}
