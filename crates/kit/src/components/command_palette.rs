//! Modal command palette (`K-031 KitCommandPalette`, `features = ["workbench"]`)
//! aligned with `shadcn/ui` Base (`base-nova` `CommandDialog` `480px`, `12px` radius,
//! `32px` search bar, `288px` scrollable grouped command list, `12px` right-aligned shortcuts).
//!
//! Shares the unified `CommandRegistry` / `CommandInvoke(command_id, target_id, window_id)`
//! protocol with Toolbar, ContextMenu, and keyboard shortcuts, isolates per-window shortcut
//! targets, yields to active IME composition and focused text editors, refuses to execute
//! commands that become disabled after being highlighted, and restores opener focus on exit.
use crate::{
    components::{
        host::{
            find_widget_by_area, lift_sweep_lock_for_area, restore_sweep_lock_for_area,
            CapturedOpener, KitHost,
        },
        text_input::{KitTextInput, KitTextInputWidgetExt},
    },
    makepad_widgets::{overlay_place::claim_escape, *},
    navigation,
};
pub use makepad_kit_model::{
    CommandInvoke, CommandPaletteMetrics, CommandPaletteState, CommandRegistry, CommandReject,
    CommandScope, CommandSpec, PaletteEscapeDecision, PaletteRow, PlatformStyle, ShortcutChord,
    ShortcutKey,
};
use std::{cell::Cell, rc::Rc};

const MD: CommandPaletteMetrics = CommandPaletteMetrics::DEFAULT;

/// Maps Makepad `KeyCode` to pure `ShortcutKey` (`None` for pure modifier keys).
pub fn key_code_to_shortcut_key(code: KeyCode) -> Option<ShortcutKey> {
    match code {
        KeyCode::KeyA => Some(ShortcutKey::Char('A')),
        KeyCode::KeyB => Some(ShortcutKey::Char('B')),
        KeyCode::KeyC => Some(ShortcutKey::Char('C')),
        KeyCode::KeyD => Some(ShortcutKey::Char('D')),
        KeyCode::KeyE => Some(ShortcutKey::Char('E')),
        KeyCode::KeyF => Some(ShortcutKey::Char('F')),
        KeyCode::KeyG => Some(ShortcutKey::Char('G')),
        KeyCode::KeyH => Some(ShortcutKey::Char('H')),
        KeyCode::KeyI => Some(ShortcutKey::Char('I')),
        KeyCode::KeyJ => Some(ShortcutKey::Char('J')),
        KeyCode::KeyK => Some(ShortcutKey::Char('K')),
        KeyCode::KeyL => Some(ShortcutKey::Char('L')),
        KeyCode::KeyM => Some(ShortcutKey::Char('M')),
        KeyCode::KeyN => Some(ShortcutKey::Char('N')),
        KeyCode::KeyO => Some(ShortcutKey::Char('O')),
        KeyCode::KeyP => Some(ShortcutKey::Char('P')),
        KeyCode::KeyQ => Some(ShortcutKey::Char('Q')),
        KeyCode::KeyR => Some(ShortcutKey::Char('R')),
        KeyCode::KeyS => Some(ShortcutKey::Char('S')),
        KeyCode::KeyT => Some(ShortcutKey::Char('T')),
        KeyCode::KeyU => Some(ShortcutKey::Char('U')),
        KeyCode::KeyV => Some(ShortcutKey::Char('V')),
        KeyCode::KeyW => Some(ShortcutKey::Char('W')),
        KeyCode::KeyX => Some(ShortcutKey::Char('X')),
        KeyCode::KeyY => Some(ShortcutKey::Char('Y')),
        KeyCode::KeyZ => Some(ShortcutKey::Char('Z')),
        KeyCode::Key0 => Some(ShortcutKey::Char('0')),
        KeyCode::Key1 => Some(ShortcutKey::Char('1')),
        KeyCode::Key2 => Some(ShortcutKey::Char('2')),
        KeyCode::Key3 => Some(ShortcutKey::Char('3')),
        KeyCode::Key4 => Some(ShortcutKey::Char('4')),
        KeyCode::Key5 => Some(ShortcutKey::Char('5')),
        KeyCode::Key6 => Some(ShortcutKey::Char('6')),
        KeyCode::Key7 => Some(ShortcutKey::Char('7')),
        KeyCode::Key8 => Some(ShortcutKey::Char('8')),
        KeyCode::Key9 => Some(ShortcutKey::Char('9')),
        KeyCode::F1 => Some(ShortcutKey::F(1)),
        KeyCode::F2 => Some(ShortcutKey::F(2)),
        KeyCode::F3 => Some(ShortcutKey::F(3)),
        KeyCode::F4 => Some(ShortcutKey::F(4)),
        KeyCode::F5 => Some(ShortcutKey::F(5)),
        KeyCode::F6 => Some(ShortcutKey::F(6)),
        KeyCode::F7 => Some(ShortcutKey::F(7)),
        KeyCode::F8 => Some(ShortcutKey::F(8)),
        KeyCode::F9 => Some(ShortcutKey::F(9)),
        KeyCode::F10 => Some(ShortcutKey::F(10)),
        KeyCode::F11 => Some(ShortcutKey::F(11)),
        KeyCode::F12 => Some(ShortcutKey::F(12)),
        KeyCode::ReturnKey | KeyCode::NumpadEnter => Some(ShortcutKey::Enter),
        KeyCode::Space => Some(ShortcutKey::Space),
        KeyCode::Backspace => Some(ShortcutKey::Backspace),
        KeyCode::Delete => Some(ShortcutKey::Delete),
        KeyCode::Escape => Some(ShortcutKey::Escape),
        KeyCode::Tab => Some(ShortcutKey::Tab),
        KeyCode::ArrowUp => Some(ShortcutKey::ArrowUp),
        KeyCode::ArrowDown => Some(ShortcutKey::ArrowDown),
        KeyCode::ArrowLeft => Some(ShortcutKey::ArrowLeft),
        KeyCode::ArrowRight => Some(ShortcutKey::ArrowRight),
        KeyCode::Home => Some(ShortcutKey::Home),
        KeyCode::End => Some(ShortcutKey::End),
        KeyCode::PageUp => Some(ShortcutKey::PageUp),
        KeyCode::PageDown => Some(ShortcutKey::PageDown),
        KeyCode::Slash => Some(ShortcutKey::Char('/')),
        KeyCode::Period => Some(ShortcutKey::Char('.')),
        KeyCode::Comma => Some(ShortcutKey::Char(',')),
        KeyCode::Semicolon => Some(ShortcutKey::Char(';')),
        KeyCode::Quote => Some(ShortcutKey::Char('\'')),
        KeyCode::LBracket => Some(ShortcutKey::Char('[')),
        KeyCode::RBracket => Some(ShortcutKey::Char(']')),
        KeyCode::Minus => Some(ShortcutKey::Char('-')),
        KeyCode::Equals => Some(ShortcutKey::Char('=')),
        KeyCode::Backslash => Some(ShortcutKey::Char('\\')),
        KeyCode::Backtick => Some(ShortcutKey::Char('`')),
        _ => None,
    }
}

/// Checks whether keyboard focus currently sits inside a text-editing control (`TextInput`,
/// `KitTextInput`, or `KitTextArea`).
pub fn is_text_editor_focused(cx: &Cx) -> bool {
    let focus = cx.key_focus();
    if focus.is_empty() {
        return false;
    }
    let Some(w) = find_widget_by_area(cx, focus).upgrade() else {
        return false;
    };
    w.borrow::<TextInput>().is_some() || w.borrow::<KitTextInput>().is_some() || {
        #[cfg(feature = "forms")]
        {
            w.borrow::<crate::components::text_area::KitTextArea>()
                .is_some()
        }
        #[cfg(not(feature = "forms"))]
        {
            false
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub enum KitCommandPaletteAction {
    #[default]
    None,
    Opened {
        window_id: String,
        target_id: String,
    },
    QueryChanged(String),
    Invoked(CommandInvoke),
    Rejected(CommandReject),
    Dismissed,
}

#[derive(Clone, Debug, Default)]
struct KitCommandRowClicked(String);

script_mod! {
    use mod.prelude.widgets_internal.*
    use mod.widgets.*
    let p = mod.kit.palette

    mod.kit.DrawKitCommandCardBase = #(DrawKitCommandCard::script_component(vm))
    set_type_default() do #(DrawKitCommandCard::script_shader(vm)){
        ..mod.draw.DrawQuad
    }

    mod.kit.DrawKitCommandRowBase = #(DrawKitCommandRow::script_component(vm))
    set_type_default() do #(DrawKitCommandRow::script_shader(vm)){
        ..mod.draw.DrawQuad
    }

    mod.kit.KitCommandRowBase = #(KitCommandRow::register_widget(vm))
    mod.kit.KitCommandRow = set_type_default() do mod.kit.KitCommandRowBase{
        width: Fill
        height: #(MD.item_height_px as f64)
        padding: Inset{
            left: #(MD.item_pad_x_px as f64)
            right: #(MD.item_pad_x_px as f64)
            top: 0.0
            bottom: 0.0
        }
        flow: Right
        align: Align{ x: 0.0 y: 0.5 }
        spacing: #(MD.item_gap_px as f64)
        clip_x: false
        clip_y: false

        title_color: p.foreground
        muted_color: p.muted

        draw_group +: {
            color: p.muted
            text_style: mod.kit.medium{
                font_size: #(MD.group_heading_font_px * 0.75)
                line_spacing: 1.0
            }
        }

        draw_title +: {
            color: p.foreground
            text_style: mod.kit.regular{
                font_size: #(MD.item_font_px * 0.75)
                line_spacing: 1.0
            }
        }

        draw_shortcut +: {
            color: p.muted
            text_style: mod.kit.medium{
                font_size: #(MD.shortcut_font_px * 0.75)
                line_spacing: 1.0
            }
        }

        draw_bg +: {
            border_radius: #(MD.item_radius_px as f64)
            hi_color: uniform(p.ghost_hover)

            pixel: fn() {
                if self.highlighted < 0.01 {
                    return vec4(0.0, 0.0, 0.0, 0.0)
                }
                let q = self.pos * self.rect_size
                let dpi = max(self.draw_pass.dpi_factor, 0.001)
                let r = min(self.border_radius, min(self.rect_size.x, self.rect_size.y) * 0.5)
                let d = abs(q - self.rect_size * 0.5) - self.rect_size * 0.5 + vec2(r)
                let dist = length(max(d, vec2(0.0))) + min(max(d.x, d.y), 0.0) - r
                let mask = clamp(0.5 - dist * dpi, 0.0, 1.0)
                return Pal.premul(self.hi_color) * mask * self.highlighted
            }
        }
    }

    mod.kit.KitCommandPaletteBase = #(KitCommandPalette::register_widget(vm))
    mod.kit.KitCommandPalette = set_type_default() do mod.kit.KitCommandPaletteBase{
        width: 0
        height: 0
        clip_x: false
        clip_y: false
        open: false
        dismissable: true
        palette_width: #(MD.width_px as f64)
        placeholder: "Type a command or search…"
        empty_text: "No results found."
        a11y_name: "Command Palette"
        row_template: mod.kit.KitCommandRow{}

        draw_scrim +: {
            scrim_color: uniform(p.scrim)
            pixel: fn() {
                return Pal.premul(self.scrim_color)
            }
        }

        draw_card +: {
            border_radius: #(MD.radius_px as f64)
            fill_color: uniform(p.popover)
            stroke_color: uniform(p.popover_stroke)

            vertex: fn() {
                self.vertex_pos = self.clip_and_transform_vertex(
                    self.rect_pos - vec2(18.0, 12.0),
                    self.rect_size + vec2(36.0, 36.0)
                )
            }

            pixel: fn() {
                let q = self.pos * (self.rect_size + vec2(36.0, 36.0)) - vec2(18.0, 12.0)
                let dpi = max(self.draw_pass.dpi_factor, 0.001)
                let origin = self.rect_pos + self.draw_list.view_shift
                let lo = floor(origin * dpi + vec2(0.5)) / dpi - origin
                let hi = floor((origin + self.rect_size) * dpi + vec2(0.5)) / dpi - origin
                let r = min(self.border_radius, min(hi.x - lo.x, hi.y - lo.y) * 0.5)
                let d = abs(q - (lo + hi) * 0.5) - (hi - lo) * 0.5 + vec2(r)
                let dist = length(max(d, vec2(0.0))) + min(max(d.x, d.y), 0.0) - r

                let ds = abs(q - vec2(0.0, 6.0) - (lo + hi) * 0.5) - (hi - lo) * 0.5 + vec2(r)
                let sdist = length(max(ds, vec2(0.0))) + min(max(ds.x, ds.y), 0.0) - r
                let shadow_a = pow(clamp(1.0 - max(sdist, 0.0) / 16.0, 0.0, 1.0), 2.0) * 0.18

                let outside = clamp(0.5 - dist * dpi, 0.0, 1.0)
                let inside = clamp(0.5 - (dist + 1.0) * dpi, 0.0, 1.0)
                let card = Pal.premul(self.fill_color) * inside
                    + Pal.premul(self.stroke_color) * (outside - inside)
                let shadow = vec4(0.0, 0.0, 0.0, shadow_a) * (1.0 - outside)
                return card + shadow
            }
        }

        search_bar_wrap := View{
            width: Fill
            height: Fit
            padding: Inset{ left: 2.0 right: 2.0 top: 2.0 bottom: 6.0 }
            clip_x: false
            clip_y: false

            search_bar := RoundedView{
                width: Fill
                height: #(MD.input_height_px as f64)
                padding: Inset{ left: 9.0 right: 8.0 top: 0.0 bottom: 0.0 }
                flow: Right
                align: Align{ x: 0.0 y: 0.5 }
                spacing: 6.0
                clip_x: false
                clip_y: false
                draw_bg +: {
                    color_dither: 0.0
                    color: p.ghost_hover
                    border_color: p.border
                    border_size: 1.0
                    border_radius: 8.0
                }

                mod.kit.KitIcon{
                    draw_icon +: {
                        svg: mod.kit.icons.search
                        color: p.muted
                    }
                }
                search_input := mod.kit.KitTextInput{
                    width: Fill
                    height: Fill
                    a11y_name: "Search commands"
                    empty_text: "Type a command or search…"
                    inner +: {
                        padding: Inset{ left: 2.0 right: 4.0 top: 0.0 bottom: 0.0 }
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
            }
        }

        divider := mod.kit.KitDivider{}

        empty_view := View{
            width: Fill
            height: 68.0
            align: Center
            empty_label := mod.kit.KitLabelMuted{
                text: "No results found."
            }
        }
    }
}

#[derive(Script, ScriptHook)]
#[repr(C)]
pub struct DrawKitCommandCard {
    #[deref]
    draw_super: DrawQuad,
    #[live(12.0)]
    pub border_radius: f32,
}

#[derive(Script, ScriptHook)]
#[repr(C)]
pub struct DrawKitCommandRow {
    #[deref]
    draw_super: DrawQuad,
    #[live(8.0)]
    pub border_radius: f32,
    #[live(0.0)]
    pub highlighted: f32,
}

#[derive(Script, ScriptHook, Widget)]
pub struct KitCommandRow {
    #[uid]
    uid: WidgetUid,
    #[source]
    source: ScriptObjectRef,
    #[walk]
    walk: Walk,
    #[layout]
    layout: Layout,
    #[redraw]
    #[area]
    #[live]
    draw_bg: DrawKitCommandRow,
    #[live]
    draw_group: DrawText,
    #[live]
    draw_title: DrawText,
    #[live]
    draw_shortcut: DrawText,
    #[live]
    title_color: Vec4f,
    #[live]
    muted_color: Vec4f,

    #[rust]
    visible_flag: bool,
    #[rust]
    row: Option<PaletteRow>,
}

impl KitCommandRow {
    fn configure(&mut self, row: PaletteRow) {
        self.visible_flag = true;
        self.row = Some(row);
    }
}

impl Widget for KitCommandRow {
    fn semantics(&self, _cx: &Cx, node: &mut a11y_tree::Node) {
        if !self.visible_flag {
            node.states.set(a11y_tree::States::HIDDEN, true);
            return;
        }
        match &self.row {
            None => {
                node.states.set(a11y_tree::States::HIDDEN, true);
            }
            Some(PaletteRow::GroupHeader(grp)) => {
                node.role = a11y_tree::Role::Group;
                makepad_platform::a11y::set_string(&mut node.name, grp);
            }
            Some(PaletteRow::Command {
                title,
                shortcut_text,
                enabled,
                disabled_reason,
                highlighted,
                ..
            }) => {
                node.role = a11y_tree::Role::Option;
                node.states.set(a11y_tree::States::DISABLED, !*enabled);
                node.states.set(a11y_tree::States::SELECTED, *highlighted);
                if *enabled {
                    node.actions.insert(a11y_tree::Actions::PRESS);
                }
                let mut label = title.clone();
                if !shortcut_text.is_empty() {
                    label.push_str(&format!(" ({shortcut_text})"));
                }
                if !*enabled {
                    if let Some(reason) = disabled_reason {
                        if !reason.trim().is_empty() {
                            label.push_str(&format!(" — {reason}"));
                        }
                    }
                }
                makepad_platform::a11y::set_string(&mut node.name, &label);
            }
        }
    }

    fn handle_action(
        &mut self,
        cx: &mut Cx,
        action: &a11y_tree::ActionRequest,
        _scope: &mut Scope,
    ) -> a11y_tree::ActionResult {
        if let Some(PaletteRow::Command { id, enabled, .. }) = &self.row {
            if action.action == a11y_tree::Actions::PRESS {
                if !*enabled {
                    return a11y_tree::ActionResult::Disabled;
                }
                cx.widget_action(self.uid, KitCommandRowClicked(id.clone()));
                return a11y_tree::ActionResult::Handled;
            }
        }
        a11y_tree::ActionResult::Unhandled
    }

    fn is_interactive(&self) -> bool {
        false
    }

    fn handle_event(&mut self, cx: &mut Cx, event: &Event, _scope: &mut Scope) {
        if !self.visible_flag {
            return;
        }
        let Some(PaletteRow::Command { id, enabled, .. }) = &self.row else {
            return;
        };
        let area = self.draw_bg.area();
        match event.hits(cx, area) {
            Hit::FingerHoverIn(_) if *enabled => {
                cx.set_cursor(MouseCursor::Hand);
            }
            Hit::FingerUp(fe) if fe.is_primary_hit() && fe.is_over && !fe.cancelled => {
                cx.widget_action(self.uid, KitCommandRowClicked(id.clone()));
            }
            _ => {}
        }
    }

    fn draw_walk(&mut self, cx: &mut Cx2d, _scope: &mut Scope, walk: Walk) -> DrawStep {
        if !self.visible_flag {
            return DrawStep::done();
        }
        let Some(row) = self.row.clone() else {
            return DrawStep::done();
        };
        match row {
            PaletteRow::GroupHeader(grp) => {
                self.draw_bg.highlighted = 0.0;
                self.draw_bg.begin(
                    cx,
                    Walk {
                        width: walk.width,
                        height: Size::Fixed(26.0),
                        ..Default::default()
                    },
                    Layout {
                        padding: Inset {
                            left: 8.0,
                            right: 8.0,
                            top: 6.0,
                            bottom: 2.0,
                        },
                        align: Align { x: 0.0, y: 0.5 },
                        clip_x: false,
                        clip_y: false,
                        ..Default::default()
                    },
                );
                self.draw_group
                    .draw_walk(cx, Walk::fit(), Align::default(), &grp);
                self.draw_bg.end(cx);
            }
            PaletteRow::Command {
                title,
                shortcut_text,
                enabled,
                disabled_reason,
                highlighted,
                ..
            } => {
                self.draw_bg.highlighted = if highlighted { 1.0 } else { 0.0 };
                let alpha = if enabled { 1.0 } else { 0.5 };
                self.draw_title.color = Vec4f {
                    w: self.title_color.w * alpha,
                    ..self.title_color
                };
                self.draw_shortcut.color = if highlighted && enabled {
                    self.title_color
                } else {
                    Vec4f {
                        w: self.muted_color.w * alpha,
                        ..self.muted_color
                    }
                };

                self.draw_bg.begin(cx, walk, self.layout);
                let deferred = cx.defer_walk_turtle(Walk::fill_fit());
                if !shortcut_text.is_empty() {
                    self.draw_shortcut
                        .draw_walk(cx, Walk::fit(), Align::default(), &shortcut_text);
                }
                let title_box = deferred.map_or(Walk::fit(), |mut dw| dw.resolve(cx));
                cx.begin_turtle(
                    Walk {
                        height: Size::fit(),
                        ..title_box
                    },
                    Layout {
                        flow: Flow::right(),
                        align: Align { x: 0.0, y: 0.5 },
                        spacing: 6.0,
                        clip_x: true,
                        clip_y: false,
                        ..Default::default()
                    },
                );
                let display = match (&disabled_reason, enabled) {
                    (Some(reason), false) if !reason.trim().is_empty() => {
                        format!("{title} — {reason}")
                    }
                    _ => title,
                };
                self.draw_title
                    .draw_walk(cx, Walk::fit(), Align::default(), &display);
                cx.end_turtle();
                self.draw_bg.end(cx);
            }
        }
        DrawStep::done()
    }
}

#[derive(Script, WidgetRef, WidgetSet, WidgetRegister)]
pub struct KitCommandPalette {
    #[source]
    source: ScriptObjectRef,
    #[deref]
    view: View,

    #[live]
    draw_scrim: DrawQuad,
    #[live]
    draw_card: DrawKitCommandCard,
    #[live(false)]
    pub open: bool,
    #[live(true)]
    pub dismissable: bool,
    #[live(480.0)]
    pub palette_width: f64,
    #[live]
    pub placeholder: String,
    #[live]
    pub empty_text: String,
    #[live]
    pub a11y_name: ArcStringMut,
    #[live]
    row_template: ScriptObjectRef,

    #[rust]
    draw_list: Option<DrawList2d>,
    #[rust]
    palette_area: Area,
    #[rust]
    seeded: bool,
    #[rust]
    runtime_dismissable: bool,
    #[rust]
    runtime_palette_width: f64,
    #[rust]
    platform_override: Option<PlatformStyle>,
    #[rust]
    registry: CommandRegistry,
    #[rust]
    state: CommandPaletteState,
    #[rust]
    row_widgets: Vec<WidgetRef>,
    #[rust]
    active_row_count: usize,
    #[rust]
    locked: bool,
    #[rust]
    wants_initial_focus: bool,
    #[rust]
    opener: CapturedOpener,
    #[rust]
    cancel_scope: Option<CancelScope>,
    #[rust]
    press_started_on_card: bool,
    #[rust]
    last_pass_id: Option<DrawPassId>,
    #[rust]
    alive_token: Option<Rc<Cell<bool>>>,
}

impl Drop for KitCommandPalette {
    fn drop(&mut self) {
        if let Some(tok) = &self.alive_token {
            tok.set(false);
        }
        self.locked = false;
        self.cancel_scope = None;
    }
}

impl ScriptHook for KitCommandPalette {
    fn on_after_new(&mut self, vm: &mut ScriptVm) {
        if self.draw_list.is_none() {
            self.draw_list = Some(DrawList2d::script_new(vm));
        }
        if self.alive_token.is_none() {
            self.alive_token = Some(Rc::new(Cell::new(false)));
        }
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
        if self.draw_list.is_none() {
            self.draw_list = Some(DrawList2d::script_new(vm));
        }
        self.view.walk = Walk::empty();
        let is_reload = apply.is_reload();
        if !self.seeded && !is_reload {
            self.seeded = true;
            self.runtime_dismissable = self.dismissable;
            self.runtime_palette_width = self.palette_width;
        } else if is_reload {
            self.open = self.state.is_open();
            self.dismissable = self.runtime_dismissable;
            self.palette_width = self.runtime_palette_width;
            self.row_widgets.clear();
        } else {
            self.open = self.state.is_open();
            self.runtime_dismissable = self.dismissable;
            self.runtime_palette_width = self.palette_width;
        }
        vm.with_cx_mut(|cx| {
            if let Some(mut inp) = self
                .view
                .widget(cx, ids!(search_input))
                .borrow_mut::<KitTextInput>()
            {
                inp.set_role_override(Some(a11y_tree::Role::ComboBox));
                if !self.placeholder.is_empty() {
                    inp.empty_text = self.placeholder.clone();
                    inp.inner.set_empty_text(cx, self.placeholder.clone());
                }
            }
            if !self.empty_text.is_empty() {
                self.view
                    .label(cx, ids!(empty_label))
                    .set_text(cx, &self.empty_text);
            }
            self.sync_rows(cx);
            if let Some(dl) = &self.draw_list {
                dl.redraw(cx);
            }
        });
    }
}

impl WidgetNode for KitCommandPalette {
    fn widget_uid(&self) -> WidgetUid {
        self.view.widget_uid()
    }

    fn walk(&mut self, _cx: &mut Cx) -> Walk {
        Walk::empty()
    }

    fn area(&self) -> Area {
        if self.state.is_open() {
            self.palette_area
        } else {
            Area::Empty
        }
    }

    fn visible(&self) -> bool {
        self.view.visible()
    }

    fn set_visible(&mut self, cx: &mut Cx, visible: bool) {
        if !visible && self.state.is_open() {
            self.close(cx);
        }
        self.view.set_visible(cx, visible);
    }

    fn redraw(&mut self, cx: &mut Cx) {
        if let Some(dl) = &self.draw_list {
            dl.redraw(cx);
        }
        self.view.redraw(cx);
    }

    fn children(&self, visit: &mut dyn FnMut(LiveId, WidgetRef)) {
        self.view.children(visit);
        for (i, row) in self
            .row_widgets
            .iter()
            .take(self.active_row_count)
            .enumerate()
        {
            visit(LiveId::from_num(live_id!(cmd_row).0, i as u64), row.clone());
        }
    }

    fn find_widgets_from_point(&self, cx: &Cx, point: DVec2, found: &mut dyn FnMut(&WidgetRef)) {
        if !self.state.is_open() {
            return;
        }
        self.view.find_widgets_from_point(cx, point, found);
        for row in self.row_widgets.iter().take(self.active_row_count) {
            row.find_widgets_from_point(cx, point, found);
        }
    }
}

impl KitCommandPalette {
    pub fn platform_style(&self) -> PlatformStyle {
        self.platform_override
            .unwrap_or_else(PlatformStyle::current)
    }

    pub fn set_platform_style(&mut self, cx: &mut Cx, style: PlatformStyle) {
        self.platform_override = Some(style);
        self.sync_rows(cx);
        self.redraw(cx);
    }

    pub fn registry(&self) -> &CommandRegistry {
        &self.registry
    }

    pub fn set_commands(&mut self, cx: &mut Cx, commands: Vec<CommandSpec>) {
        self.registry.set_commands(commands);
        self.state.reconcile_highlight(&self.registry, true);
        self.sync_rows(cx);
        self.redraw(cx);
    }

    pub fn set_registry(&mut self, cx: &mut Cx, registry: CommandRegistry) {
        self.registry = registry;
        self.state.reconcile_highlight(&self.registry, true);
        self.sync_rows(cx);
        self.redraw(cx);
    }

    pub fn set_command_enabled(
        &mut self,
        cx: &mut Cx,
        command_id: &str,
        enabled: bool,
        reason: Option<String>,
    ) -> bool {
        let ok = self.registry.set_enabled(command_id, enabled, reason);
        if ok {
            // Preserve current highlight even if it just turned disabled so user sees reason,
            // while `execute_highlighted` strictly blocks execution!
            self.state.reconcile_highlight(&self.registry, true);
            self.sync_rows(cx);
            self.redraw(cx);
        }
        ok
    }

    pub fn set_command_shortcut(
        &mut self,
        cx: &mut Cx,
        command_id: &str,
        shortcut: Option<ShortcutChord>,
    ) -> bool {
        let ok = self.registry.set_shortcut(command_id, shortcut);
        if ok {
            self.sync_rows(cx);
            self.redraw(cx);
        }
        ok
    }

    pub fn bind_window_shortcut(
        &mut self,
        window_id: impl Into<String>,
        chord: ShortcutChord,
        command_id: impl Into<String>,
        target_id: impl Into<String>,
    ) {
        self.registry
            .bind_window_shortcut(window_id, chord, command_id, target_id);
    }

    pub fn is_open(&self) -> bool {
        self.state.is_open()
    }

    pub fn query(&self) -> &str {
        self.state.query()
    }

    pub fn highlighted_id(&self) -> Option<&str> {
        self.state.highlighted_id()
    }

    fn sync_rows(&mut self, cx: &mut Cx) {
        let rows = self.state.rows(&self.registry, self.platform_style());
        self.active_row_count = rows.len();
        if self.row_widgets.len() < rows.len() && !self.row_template.is_zero() {
            let tpl = self.row_template.clone();
            while self.row_widgets.len() < rows.len() {
                let rw = cx.with_vm(|vm| WidgetRef::script_from_value(vm, tpl.as_object().into()));
                self.row_widgets.push(rw);
            }
        }
        for (i, rw) in self.row_widgets.iter().enumerate() {
            if let Some(mut cell) = rw.borrow_mut::<KitCommandRow>() {
                if let Some(r) = rows.get(i) {
                    cell.configure(r.clone());
                } else {
                    cell.visible_flag = false;
                }
            }
        }
        let is_empty = rows.is_empty();
        self.view
            .widget(cx, ids!(empty_view))
            .set_visible(cx, is_empty);
        cx.widget_tree_mark_dirty(self.widget_uid());
    }

    pub(crate) fn open_with_captured(
        &mut self,
        cx: &mut Cx,
        window_id: String,
        target_id: String,
        captured: Option<CapturedOpener>,
    ) {
        if self.state.is_open() {
            self.state.set_context(window_id, target_id);
            return;
        }
        if KitHost::has_open_menu_in_pass(cx, self.last_pass_id) {
            KitHost::close_any_menu_in_pass(cx, self.last_pass_id, false, false);
        }
        self.opener = captured.unwrap_or_else(|| CapturedOpener::capture(cx));
        self.state
            .open(&self.registry, window_id.clone(), target_id.clone());
        self.open = true;
        self.view
            .kit_text_input(cx, ids!(search_input))
            .set_text_reset(cx, "");
        self.sync_rows(cx);

        self.wants_initial_focus = true;
        self.press_started_on_card = false;
        self.cancel_scope = Some(cx.begin_cancel_scope());
        let alive = self
            .alive_token
            .get_or_insert_with(|| Rc::new(Cell::new(true)))
            .clone();
        alive.set(true);
        KitHost::register_open_dialog(
            cx,
            self.last_pass_id,
            self.widget_uid(),
            Rc::downgrade(&alive),
        );
        cx.widget_action(
            self.widget_uid(),
            KitCommandPaletteAction::Opened {
                window_id,
                target_id,
            },
        );
        self.redraw(cx);
        self.draw_scrim.redraw(cx);
        cx.redraw_all();
    }

    pub fn close(&mut self, cx: &mut Cx) {
        self.close_with_action(cx, Some(KitCommandPaletteAction::Dismissed));
    }

    fn close_with_action(&mut self, cx: &mut Cx, action: Option<KitCommandPaletteAction>) {
        if !self.open && !self.state.is_open() {
            return;
        }
        self.state.close();
        self.open = false;
        if let Some(tok) = &self.alive_token {
            tok.set(false);
        }
        self.wants_initial_focus = false;
        self.press_started_on_card = false;
        let card_area = self.draw_card.area();
        self.palette_area = Area::Empty;
        if let Some(scope) = self.cancel_scope.take() {
            cx.end_cancel_scope(scope);
        }
        KitHost::unregister_open_dialog(cx, self.last_pass_id, self.widget_uid());
        if !card_area.is_empty() {
            cx.unblock_scrolling_within_area(card_area);
        }
        if let Some(dl) = &self.draw_list {
            CxDraw::set_nav_trap(cx, dl.id(), false);
            dl.redraw(cx);
        }
        if std::mem::take(&mut self.locked) {
            cx.sweep_unlock(self.draw_scrim.area());
        }
        self.draw_scrim.redraw(cx);

        let mut opener = std::mem::take(&mut self.opener);
        opener.restore(cx);

        if let Some(act) = action {
            cx.widget_action(self.widget_uid(), act);
        }
        cx.redraw_all();
    }

    fn take_lock(&mut self, cx: &mut Cx) {
        let area = self.draw_scrim.area();
        if self.state.is_open() && !self.locked && area.is_valid(cx) {
            cx.sweep_lock(area);
            self.locked = true;
        }
    }

    fn lift_lock(&mut self, cx: &mut Cx) -> Option<Vec<Area>> {
        lift_sweep_lock_for_area(cx, self.draw_scrim.area(), &mut self.locked)
    }

    fn restore_lock(&mut self, cx: &mut Cx, lifted: Option<Vec<Area>>) {
        restore_sweep_lock_for_area(cx, self.draw_scrim.area(), self.state.is_open(), lifted);
    }

    /// Evaluates a window-level key-down event against this palette's `CommandRegistry`,
    /// respecting active recorder capture, IME composition, focused text editors, and
    /// per-window shortcut scope overrides.
    pub fn resolve_key_shortcut(
        &self,
        cx: &Cx,
        event: &Event,
        window_id: &str,
        target_id: &str,
        recorder_active: bool,
    ) -> Option<Result<CommandInvoke, CommandReject>> {
        if self.state.is_open() {
            return None;
        }
        let Event::KeyDown(ke) = event else {
            return None;
        };
        if ke.is_repeat {
            return None;
        }
        let key = key_code_to_shortcut_key(ke.key_code)?;
        let chord = ShortcutChord::from_platform_modifiers(
            self.platform_style(),
            ke.modifiers.logo,
            ke.modifiers.control,
            ke.modifiers.alt,
            ke.modifiers.shift,
            key,
        );
        if !chord.has_command_modifier() && !key.is_function_key() {
            return None;
        }
        let text_focused = is_text_editor_focused(cx);
        let ime_composing = {
            let focus = cx.key_focus();
            if focus.is_empty() {
                false
            } else if let Some(w) = find_widget_by_area(cx, focus).upgrade() {
                w.borrow::<KitTextInput>()
                    .is_some_and(|inp| inp.is_composing())
                    || {
                        #[cfg(feature = "forms")]
                        {
                            w.borrow::<crate::components::text_area::KitTextArea>()
                                .is_some_and(|ta| ta.is_composing())
                        }
                        #[cfg(not(feature = "forms"))]
                        {
                            false
                        }
                    }
            } else {
                false
            }
        };
        Some(self.registry.resolve_shortcut(
            chord,
            window_id,
            target_id,
            text_focused,
            ime_composing,
            recorder_active,
        ))
    }

    pub fn invoked(&self, actions: &Actions) -> Option<CommandInvoke> {
        for act in actions.filter_widget_actions_cast::<KitCommandPaletteAction>(self.widget_uid())
        {
            if let KitCommandPaletteAction::Invoked(inv) = act {
                return Some(inv);
            }
        }
        None
    }

    pub fn rejected(&self, actions: &Actions) -> Option<CommandReject> {
        for act in actions.filter_widget_actions_cast::<KitCommandPaletteAction>(self.widget_uid())
        {
            if let KitCommandPaletteAction::Rejected(rej) = act {
                return Some(rej);
            }
        }
        None
    }

    pub fn dismissed(&self, actions: &Actions) -> bool {
        actions
            .filter_widget_actions_cast::<KitCommandPaletteAction>(self.widget_uid())
            .any(|a| matches!(a, KitCommandPaletteAction::Dismissed))
    }
}

impl Widget for KitCommandPalette {
    fn semantics(&self, _cx: &Cx, node: &mut a11y_tree::Node) {
        node.role = a11y_tree::Role::Dialog;
        node.states
            .set(a11y_tree::States::HIDDEN, !self.state.is_open());
        if self.state.is_open() {
            node.states.insert(a11y_tree::States::MODAL);
        }
        let name = self.a11y_name.as_ref();
        makepad_platform::a11y::set_string(
            &mut node.name,
            if name.is_empty() {
                "Command Palette"
            } else {
                name
            },
        );
    }

    fn is_interactive(&self) -> bool {
        false
    }

    fn handle_event(&mut self, cx: &mut Cx, event: &Event, scope: &mut Scope) {
        if matches!(event, Event::WindowClosed(_) | Event::Shutdown) {
            if self.state.is_open() {
                self.close_with_action(cx, None);
            }
            return;
        }
        if !self.state.is_open() {
            return;
        }

        let search_inp = self.view.kit_text_input(cx, ids!(search_input));
        let composing = search_inp.is_composing();

        // 1. Intercept navigation, Enter execution, and Escape BEFORE inner input consumes them!
        if let Event::KeyDown(ke) = event {
            match ke.key_code {
                KeyCode::Escape
                    if !ke.is_repeat
                        && !KitHost::menu_blocks_dialog_escape(cx, self.last_pass_id)
                        && KitHost::is_topmost_dialog(cx, self.last_pass_id, self.widget_uid()) =>
                {
                    if composing {
                        let lifted = self.lift_lock(cx);
                        self.view.handle_event(cx, event, scope);
                        self.restore_lock(cx, lifted);
                    } else if KitHost::claim_dialog_escape(cx, self.last_pass_id) {
                        let _ = claim_escape(cx);
                        if self.dismissable {
                            let _ = self.state.on_escape(false);
                            self.close(cx);
                        }
                    }
                    return;
                }
                KeyCode::ArrowDown if !composing => {
                    navigation::set_keyboard_modality(cx, true);
                    let _ = self.state.step_highlight(&self.registry, 1, false);
                    self.sync_rows(cx);
                    self.redraw(cx);
                    return;
                }
                KeyCode::ArrowUp if !composing => {
                    navigation::set_keyboard_modality(cx, true);
                    let _ = self.state.step_highlight(&self.registry, -1, false);
                    self.sync_rows(cx);
                    self.redraw(cx);
                    return;
                }
                KeyCode::Home if !composing && ke.modifiers.control => {
                    let _ = self.state.jump_boundary(&self.registry, false, false);
                    self.sync_rows(cx);
                    self.redraw(cx);
                    return;
                }
                KeyCode::End if !composing && ke.modifiers.control => {
                    let _ = self.state.jump_boundary(&self.registry, true, false);
                    self.sync_rows(cx);
                    self.redraw(cx);
                    return;
                }
                KeyCode::ReturnKey | KeyCode::NumpadEnter if !ke.is_repeat && !composing => {
                    match self.state.execute_highlighted(&self.registry, false) {
                        Ok(inv) => {
                            self.close_with_action(cx, Some(KitCommandPaletteAction::Invoked(inv)));
                        }
                        Err(rej) => {
                            cx.widget_action(
                                self.widget_uid(),
                                KitCommandPaletteAction::Rejected(rej),
                            );
                        }
                    }
                    return;
                }
                _ => {}
            }
        }

        // 2. Lift modal sweep_lock while forwarding events to search input and row items.
        let lifted = self.lift_lock(cx);

        let inner_acts = cx.capture_actions(|cx| {
            self.view.handle_event(cx, event, scope);
            for row in self.row_widgets.iter().take(self.active_row_count) {
                row.handle_event(cx, event, scope);
            }
        });

        // Check query edits (only filter once IME composition is finalized or updated)
        if let Some(new_q) = search_inp.changed(&inner_acts) {
            self.state.set_query(&self.registry, &new_q);
            self.sync_rows(cx);
            cx.widget_action(
                self.widget_uid(),
                KitCommandPaletteAction::QueryChanged(new_q),
            );
            self.redraw(cx);
        }

        // Check pointer / a11y click on any command row
        let mut clicked_cmd: Option<String> = None;
        for row in self.row_widgets.iter().take(self.active_row_count) {
            if let Some(act) = inner_acts
                .filter_widget_actions_cast::<KitCommandRowClicked>(row.widget_uid())
                .next()
            {
                clicked_cmd = Some(act.0);
                break;
            }
        }
        cx.extend_actions(inner_acts);

        if let Some(cmd_id) = clicked_cmd {
            match self.state.execute_by_id(&self.registry, &cmd_id, composing) {
                Ok(inv) => {
                    self.restore_lock(cx, lifted);
                    self.close_with_action(cx, Some(KitCommandPaletteAction::Invoked(inv)));
                }
                Err(rej) => {
                    cx.widget_action(self.widget_uid(), KitCommandPaletteAction::Rejected(rej));
                    self.restore_lock(cx, lifted);
                }
            }
            return;
        }

        // 3. Backdrop scrim light-dismiss (never penetrates through to background controls).
        let scrim_area = self.draw_scrim.area();
        let card_rect = self.draw_card.area().rect(cx);
        if !scrim_area.is_empty() {
            match event.hits(cx, scrim_area) {
                Hit::FingerDown(fe) if fe.is_primary_hit() => {
                    self.press_started_on_card = card_rect.contains(fe.abs);
                }
                Hit::FingerUp(fe)
                    if fe.is_primary_hit()
                        && !fe.cancelled
                        && self.dismissable
                        && !KitHost::has_open_menu_in_pass(cx, self.last_pass_id) =>
                {
                    let on_card = self.press_started_on_card || card_rect.contains(fe.abs);
                    self.press_started_on_card = false;
                    if !on_card {
                        self.restore_lock(cx, lifted);
                        self.close(cx);
                        return;
                    }
                }
                _ => {}
            }
        }
        self.restore_lock(cx, lifted);
    }

    fn draw_walk(&mut self, cx: &mut Cx2d, scope: &mut Scope, _walk: Walk) -> DrawStep {
        let Some(mut draw_list) = self.draw_list.take() else {
            return DrawStep::done();
        };
        let draw_list_id = draw_list.id();

        let pass_id = cx.inside_pass().then(|| cx.current_pass_id());
        if self.last_pass_id != pass_id {
            if self.state.is_open() {
                KitHost::migrate_open_dialog_pass(
                    cx.cx,
                    self.last_pass_id,
                    pass_id,
                    self.widget_uid(),
                );
            }
            self.last_pass_id = pass_id;
        }
        let trap_here =
            self.state.is_open() && KitHost::is_topmost_dialog(cx.cx, pass_id, self.widget_uid());
        CxDraw::set_nav_trap(cx.cx, draw_list_id, trap_here);

        if cx.has_overlay() {
            draw_list.begin_popup_overlay(cx);
        } else {
            draw_list.begin_always(cx);
        }

        let pass_size = {
            let s = cx.current_pass_size();
            if s.x > 0.0 && s.y > 0.0 {
                s
            } else {
                dvec2(960.0, 680.0)
            }
        };

        cx.begin_root_turtle(pass_size, Layout::flow_down());

        if self.state.is_open() {
            self.draw_scrim.draw_abs(
                cx,
                Rect {
                    pos: dvec2(0.0, 0.0),
                    size: pass_size,
                },
            );

            let target_w = self.palette_width.min((pass_size.x - 32.0).max(220.0));
            let top_pad = (pass_size.y * 0.16).clamp(24.0, 140.0);

            cx.begin_turtle(
                Walk::fill(),
                Layout {
                    flow: Flow::Down,
                    align: Align { x: 0.5, y: 0.0 },
                    padding: Inset {
                        top: top_pad,
                        bottom: 24.0,
                        left: 16.0,
                        right: 16.0,
                    },
                    clip_x: false,
                    clip_y: false,
                    ..Default::default()
                },
            );

            let pad = MD.outer_pad_px as f64;
            self.draw_card.begin(
                cx,
                Walk {
                    width: Size::Fixed(target_w),
                    height: Size::fit(),
                    ..Default::default()
                },
                Layout {
                    flow: Flow::Down,
                    padding: Inset {
                        left: pad,
                        right: pad,
                        top: pad,
                        bottom: pad,
                    },
                    spacing: 0.0,
                    clip_x: false,
                    clip_y: false,
                    ..Default::default()
                },
            );

            let sb = self.view.widget(cx.cx, ids!(search_bar_wrap));
            let _ = sb.draw_walk(cx, scope, Walk::fill_fit());
            let div = self.view.widget(cx.cx, ids!(divider));
            let _ = div.draw_walk(cx, scope, Walk::fill_fit());

            if self.active_row_count == 0 {
                let ev = self.view.widget(cx.cx, ids!(empty_view));
                let _ = ev.draw_walk(
                    cx,
                    scope,
                    Walk {
                        width: Size::fill(),
                        height: Size::Fixed(68.0),
                        ..Default::default()
                    },
                );
            } else {
                // Keep highlighted item centered inside the `max_h = 288px` visible window!
                let rows = self.state.rows(&self.registry, self.platform_style());
                let max_visible_rows =
                    ((MD.list_max_height_px as usize) / (MD.item_height_px as usize).max(1)).max(4);
                let hi_idx = rows
                    .iter()
                    .position(|r| {
                        matches!(
                            r,
                            PaletteRow::Command {
                                highlighted: true,
                                ..
                            }
                        )
                    })
                    .unwrap_or(0);
                let win_start = if rows.len() <= max_visible_rows {
                    0
                } else {
                    hi_idx
                        .saturating_sub(max_visible_rows / 2)
                        .min(rows.len() - max_visible_rows)
                };
                let win_end = (win_start + max_visible_rows).min(self.active_row_count);

                cx.begin_turtle(
                    Walk::fill_fit(),
                    Layout {
                        flow: Flow::Down,
                        padding: Inset {
                            left: 2.0,
                            right: 2.0,
                            top: 4.0,
                            bottom: 2.0,
                        },
                        spacing: 2.0,
                        clip_x: false,
                        clip_y: true,
                        ..Default::default()
                    },
                );
                for (idx, row_w) in self
                    .row_widgets
                    .iter()
                    .take(self.active_row_count)
                    .enumerate()
                {
                    if idx >= win_start && idx < win_end {
                        let rw = row_w.walk(cx.cx);
                        let _ = row_w.draw_walk(cx, scope, rw);
                    }
                }
                cx.end_turtle();
            }

            self.draw_card.end(cx);
            cx.end_turtle();
        } else {
            self.palette_area = Area::Empty;
        }

        cx.end_pass_sized_turtle();
        draw_list.end(cx);
        self.draw_list = Some(draw_list);

        if self.state.is_open() {
            let card_area = self.draw_card.area();
            self.palette_area = card_area;
            if !card_area.is_empty() {
                cx.block_scrolling_except_within(card_area);
            }
            self.take_lock(cx.cx);
            if self.wants_initial_focus {
                self.wants_initial_focus = false;
                self.view
                    .kit_text_input(cx.cx, ids!(search_input))
                    .focus(cx.cx);
            }
        }

        DrawStep::done()
    }
}

impl KitCommandPaletteRef {
    pub fn is_open(&self) -> bool {
        self.borrow().is_some_and(|p| p.is_open())
    }

    pub fn open(&self, cx: &mut Cx, window_id: impl Into<String>, target_id: impl Into<String>) {
        let wid = window_id.into();
        let tid = target_id.into();
        if self.is_open() {
            if let Some(mut p) = self.borrow_mut() {
                p.open_with_captured(cx, wid, tid, None);
            }
            return;
        }
        let captured = CapturedOpener::capture(cx);
        if let Some(mut p) = self.borrow_mut() {
            p.open_with_captured(cx, wid, tid, Some(captured));
        }
    }

    pub fn close(&self, cx: &mut Cx) {
        if let Some(mut p) = self.borrow_mut() {
            p.close(cx);
        }
    }

    pub fn set_platform_style(&self, cx: &mut Cx, style: PlatformStyle) {
        if let Some(mut p) = self.borrow_mut() {
            p.set_platform_style(cx, style);
        }
    }

    pub fn set_commands(&self, cx: &mut Cx, commands: Vec<CommandSpec>) {
        if let Some(mut p) = self.borrow_mut() {
            p.set_commands(cx, commands);
        }
    }

    pub fn set_registry(&self, cx: &mut Cx, registry: CommandRegistry) {
        if let Some(mut p) = self.borrow_mut() {
            p.set_registry(cx, registry);
        }
    }

    pub fn registry(&self) -> CommandRegistry {
        self.borrow()
            .map_or_else(CommandRegistry::new, |p| p.registry().clone())
    }

    pub fn set_command_enabled(
        &self,
        cx: &mut Cx,
        command_id: &str,
        enabled: bool,
        reason: Option<String>,
    ) -> bool {
        self.borrow_mut()
            .is_some_and(|mut p| p.set_command_enabled(cx, command_id, enabled, reason))
    }

    pub fn set_command_shortcut(
        &self,
        cx: &mut Cx,
        command_id: &str,
        shortcut: Option<ShortcutChord>,
    ) -> bool {
        self.borrow_mut()
            .is_some_and(|mut p| p.set_command_shortcut(cx, command_id, shortcut))
    }

    pub fn bind_window_shortcut(
        &self,
        window_id: impl Into<String>,
        chord: ShortcutChord,
        command_id: impl Into<String>,
        target_id: impl Into<String>,
    ) {
        if let Some(mut p) = self.borrow_mut() {
            p.bind_window_shortcut(window_id, chord, command_id, target_id);
        }
    }

    pub fn highlighted_id(&self) -> Option<String> {
        self.borrow()
            .and_then(|p| p.highlighted_id().map(str::to_owned))
    }

    pub fn query(&self) -> String {
        self.borrow()
            .map_or_else(String::new, |p| p.query().to_owned())
    }

    pub fn resolve_key_shortcut(
        &self,
        cx: &Cx,
        event: &Event,
        window_id: &str,
        target_id: &str,
        recorder_active: bool,
    ) -> Option<Result<CommandInvoke, CommandReject>> {
        self.borrow()
            .and_then(|p| p.resolve_key_shortcut(cx, event, window_id, target_id, recorder_active))
    }

    pub fn invoked(&self, actions: &Actions) -> Option<CommandInvoke> {
        self.borrow().and_then(|p| p.invoked(actions))
    }

    pub fn rejected(&self, actions: &Actions) -> Option<CommandReject> {
        self.borrow().and_then(|p| p.rejected(actions))
    }

    pub fn dismissed(&self, actions: &Actions) -> bool {
        self.borrow().is_some_and(|p| p.dismissed(actions))
    }
}
