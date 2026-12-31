//! Extended `shadcn/ui Base` desktop & header menus (`features = ["workbench"]`):
//! - `KitMenubar` (`KitMenubar`, `KitMenubarAction`, `MenubarMenuSpec`, `MenubarItemSpec`):
//!   persistent horizontal desktop menu bar (`File`, `Edit`, `View`, `Profiles`) with
//!   cross-menu pointer hover switching while open, `ArrowLeft`/`ArrowRight` menu switching,
//!   `ArrowUp`/`ArrowDown` item roving, shortcuts, checkmarks, radio items, and `Escape` close.
//! - `KitNavigationMenu` (`KitNavigationMenu`, `KitNavigationMenuAction`, `NavMenuSection`,
//!   `NavMenuLinkCard`): top-level header navigation menu with 2-column rich link preview
//!   popovers (`Getting Started`, `Components`, `Documentation`) and keyboard roving.

use crate::{
    components::{
        code_block::DrawKitEuclideanBox,
        host::{place_anchored_overlay, resolved_area_rect, DrawKitPopupSurface},
    },
    makepad_widgets::{
        makepad_draw::DrawSvg,
        makepad_platform::a11y as platform_a11y,
        overlay_place::{claim_escape, PlaceAlign, Placement, Side},
        *,
    },
    navigation,
};

// ============================================================================
// Models & Actions
// ============================================================================

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MenubarItemSpec {
    pub id: String,
    pub label: String,
    pub shortcut: String,
    pub checked: Option<bool>,
    pub separator_before: bool,
    pub enabled: bool,
}

impl MenubarItemSpec {
    pub fn action(
        id: impl Into<String>,
        label: impl Into<String>,
        shortcut: impl Into<String>,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            shortcut: shortcut.into(),
            checked: None,
            separator_before: false,
            enabled: true,
        }
    }

    pub fn checkable(id: impl Into<String>, label: impl Into<String>, checked: bool) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            shortcut: String::new(),
            checked: Some(checked),
            separator_before: false,
            enabled: true,
        }
    }

    pub fn with_sep(mut self) -> Self {
        self.separator_before = true;
        self
    }

    pub fn disabled(mut self) -> Self {
        self.enabled = false;
        self
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MenubarMenuSpec {
    pub id: String,
    pub title: String,
    pub items: Vec<MenubarItemSpec>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum KitMenubarAction {
    #[default]
    None,
    Invoked {
        menu_id: String,
        item_id: String,
    },
    Toggled {
        menu_id: String,
        item_id: String,
        checked: bool,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NavMenuLinkCard {
    pub id: String,
    pub title: String,
    pub description: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NavMenuSection {
    pub id: String,
    pub label: String,
    pub cards: Vec<NavMenuLinkCard>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum KitNavigationMenuAction {
    #[default]
    None,
    Navigated {
        section_id: String,
        link_id: String,
    },
}

// ============================================================================
// DSL Templates
// ============================================================================

script_mod! {
    use mod.prelude.widgets_internal.*
    use mod.widgets.*
    let p = mod.kit.palette

    // ---- 1. KitMenubar ----
    mod.kit.KitMenubarBase = #(KitMenubar::register_widget(vm))
    mod.kit.KitMenubar = set_type_default() do mod.kit.KitMenubarBase{
        width: Fit
        height: 36.0
        clip_x: false
        clip_y: false
        bg_bar: p.card
        stroke_bar: p.outline_stroke
        bg_active: p.secondary
        bg_hover: p.ghost_hover
        sep_color: p.separator
        fg_color: p.foreground
        muted_color: p.muted
        ring_color: p.halo

        draw_bar +: {
            color: p.card
            border_color: p.outline_stroke
            border_size: 1.0
            border_radius: 9.0
            top_stage_mode: 0.0
        }
        draw_tab +: {
            color: #0000
            border_color: #0000
            border_size: 0.0
            border_radius: 6.0
            top_stage_mode: 0.0
        }
        draw_backdrop +: {
            pixel: fn() { return vec4(0.0, 0.0, 0.0, 0.0) }
        }
        draw_popup: mod.kit.DrawKitPopupCard{
            radius: 10.0
        }
        draw_row +: {
            color: #0000
            border_color: #0000
            border_size: 0.0
            border_radius: 6.0
            top_stage_mode: 0.0
        }
        draw_sep +: {
            color: p.separator
        }
        draw_check +: {
            svg: mod.kit.icons.check
            color: p.foreground
        }
        draw_tab_text +: {
            color: p.foreground
            text_style: mod.kit.medium{ font_size: 10.5, line_spacing: 1.0 }
        }
        draw_item_text +: {
            color: p.foreground
            text_style: mod.kit.regular{ font_size: 10.25, line_spacing: 1.0 }
        }
        draw_shortcut_text +: {
            color: p.muted
            text_style: mod.kit.mono{ font_size: 9.0, line_spacing: 1.0 }
        }
    }

    // ---- 2. KitNavigationMenu ----
    mod.kit.KitNavigationMenuBase = #(KitNavigationMenu::register_widget(vm))
    mod.kit.KitNavigationMenu = set_type_default() do mod.kit.KitNavigationMenuBase{
        width: Fit
        height: 36.0
        clip_x: false
        clip_y: false
        bg_hover: p.ghost_hover
        bg_active: p.secondary
        stroke_color: p.card_stroke
        fg_color: p.foreground
        muted_color: p.muted
        ring_color: p.halo

        draw_bar +: {
            color: #0000
            border_color: #0000
            border_size: 0.0
            border_radius: 8.0
            top_stage_mode: 0.0
        }
        draw_tab +: {
            color: #0000
            border_color: #0000
            border_size: 0.0
            border_radius: 8.0
            top_stage_mode: 0.0
        }
        draw_backdrop +: {
            pixel: fn() { return vec4(0.0, 0.0, 0.0, 0.0) }
        }
        draw_popup: mod.kit.DrawKitPopupCard{
            radius: 14.0
        }
        draw_card +: {
            color: #0000
            border_color: #0000
            border_size: 0.0
            border_radius: 10.0
            top_stage_mode: 0.0
        }
        draw_chevron +: {
            svg: mod.kit.icons.chevron_down
            color: p.muted
        }
        draw_tab_text +: {
            color: p.foreground
            text_style: mod.kit.medium{ font_size: 10.5, line_spacing: 1.0 }
        }
        draw_card_title +: {
            color: p.foreground
            text_style: mod.kit.semibold{ font_size: 10.25, line_spacing: 1.15 }
        }
        draw_card_desc +: {
            color: p.muted
            text_style: mod.kit.regular{ font_size: 9.5, line_spacing: 1.3 }
        }
    }
}

// ============================================================================
// 1. KitMenubar
// ============================================================================

#[derive(Script, Widget)]
pub struct KitMenubar {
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
    #[live]
    bg_bar: Vec4,
    #[live]
    stroke_bar: Vec4,
    #[live]
    bg_active: Vec4,
    #[live]
    bg_hover: Vec4,
    #[live]
    sep_color: Vec4,
    #[live]
    fg_color: Vec4,
    #[live]
    muted_color: Vec4,
    #[live]
    ring_color: Vec4,

    #[live]
    #[redraw]
    draw_bar: DrawKitEuclideanBox,
    #[live]
    draw_tab: DrawKitEuclideanBox,
    #[live]
    draw_backdrop: DrawQuad,
    #[live]
    draw_popup: DrawKitPopupSurface,
    #[live]
    draw_row: DrawKitEuclideanBox,
    #[live]
    draw_sep: DrawColor,
    #[live]
    draw_check: DrawSvg,
    #[live]
    draw_tab_text: DrawText,
    #[live]
    draw_item_text: DrawText,
    #[live]
    draw_shortcut_text: DrawText,

    #[rust]
    popup_list: Option<DrawList2d>,
    #[rust]
    seeded: bool,
    #[rust]
    runtime_visible: bool,
    #[rust]
    menus: Vec<MenubarMenuSpec>,
    #[rust]
    drawn_at: DVec2,
    #[rust]
    tab_rects: Vec<Rect>,
    #[rust]
    tab_areas: Vec<Area>,
    #[rust]
    open_anchor_rect: Rect,
    #[rust]
    track_next_frame: NextFrame,
    #[rust]
    hovered_tab: Option<usize>,
    #[rust]
    open_tab: Option<usize>,
    #[rust]
    focused_tab: usize,
    #[rust]
    highlighted_item: Option<usize>,
    #[rust]
    item_rects: Vec<Rect>,
    #[rust]
    popup_rect: Rect,
    #[rust]
    locked: bool,
    #[rust]
    focus_visible: bool,
}

impl ScriptHook for KitMenubar {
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
            self.menus = vec![
                MenubarMenuSpec {
                    id: "file".into(),
                    title: "File".into(),
                    items: vec![
                        MenubarItemSpec::action("new-tab", "New Tab", "⌘T"),
                        MenubarItemSpec::action("new-window", "New Window", "⌘N"),
                        MenubarItemSpec::action("incognito", "New Private Window", "").disabled(),
                        MenubarItemSpec::action("print", "Print…", "⌘P").with_sep(),
                    ],
                },
                MenubarMenuSpec {
                    id: "edit".into(),
                    title: "Edit".into(),
                    items: vec![
                        MenubarItemSpec::action("undo", "Undo", "⌘Z"),
                        MenubarItemSpec::action("redo", "Redo", "⇧⌘Z"),
                        MenubarItemSpec::action("cut", "Cut", "⌘X").with_sep(),
                        MenubarItemSpec::action("copy", "Copy", "⌘C"),
                        MenubarItemSpec::action("paste", "Paste", "⌘V"),
                    ],
                },
                MenubarMenuSpec {
                    id: "view".into(),
                    title: "View".into(),
                    items: vec![
                        MenubarItemSpec::checkable("bookmarks", "Always Show Bookmarks Bar", false),
                        MenubarItemSpec::checkable("full-urls", "Always Show Full URLs", true),
                        MenubarItemSpec::action("reload", "Reload", "⌘R").with_sep(),
                        MenubarItemSpec::action("fullscreen", "Toggle Fullscreen", "⌃⌘F"),
                    ],
                },
                MenubarMenuSpec {
                    id: "profiles".into(),
                    title: "Profiles".into(),
                    items: vec![
                        MenubarItemSpec::checkable("andy", "Andy", false),
                        MenubarItemSpec::checkable("benoit", "Benoit", true),
                        MenubarItemSpec::action("edit-profiles", "Edit…", "").with_sep(),
                    ],
                },
            ];
        } else if apply.is_reload() {
            self.visible = self.runtime_visible;
        } else {
            self.runtime_visible = self.visible;
        }
    }
}

impl Drop for KitMenubar {
    fn drop(&mut self) {
        self.locked = false;
    }
}

impl KitMenubar {
    pub fn close(&mut self, cx: &mut Cx) {
        if self.open_tab.take().is_some() {
            self.highlighted_item = None;
            if std::mem::take(&mut self.locked) {
                cx.sweep_unlock(self.draw_backdrop.area());
            }
            self.draw_bar.redraw(cx);
            if let Some(dl) = &self.popup_list {
                dl.redraw(cx);
            }
        }
    }

    fn inline_shift(&self, cx: &Cx) -> DVec2 {
        resolved_area_rect(cx, self.draw_bar.area())
            .map_or(DVec2::default(), |r| r.pos - self.drawn_at)
    }

    fn resolve_tab_anchor(&self, cx: &Cx, tab: usize) -> Rect {
        if let Some(area) = self.tab_areas.get(tab).copied() {
            if let Some(r) = resolved_area_rect(cx, area) {
                return r;
            }
        }
        let shift = self.inline_shift(cx);
        self.tab_rects
            .get(tab)
            .copied()
            .map(|r| Rect {
                pos: r.pos + shift,
                size: r.size,
            })
            .or_else(|| resolved_area_rect(cx, self.draw_bar.area()))
            .unwrap_or_default()
    }

    fn open_at(&mut self, cx: &mut Cx, tab: usize, highlight_first: bool) {
        self.open_tab = Some(tab);
        self.focused_tab = tab;
        self.highlighted_item = if highlight_first {
            self.first_enabled_in(tab)
        } else {
            None
        };
        self.open_anchor_rect = self.resolve_tab_anchor(cx, tab);
        self.track_next_frame = cx.new_next_frame();
        self.draw_bar.redraw(cx);
        if let Some(dl) = &self.popup_list {
            dl.redraw(cx);
        }
    }

    fn first_enabled_in(&self, tab: usize) -> Option<usize> {
        self.menus
            .get(tab)
            .and_then(|m| m.items.iter().position(|it| it.enabled))
    }

    fn activate_item(&mut self, cx: &mut Cx, tab: usize, idx: usize) {
        let Some(menu) = self.menus.get_mut(tab) else {
            return;
        };
        let menu_id = menu.id.clone();
        let Some(item) = menu.items.get_mut(idx) else {
            return;
        };
        if !item.enabled {
            return;
        }
        let item_id = item.id.clone();
        if let Some(cur) = item.checked {
            let next = !cur;
            item.checked = Some(next);
            self.close(cx);
            cx.widget_action(
                self.uid,
                KitMenubarAction::Toggled {
                    menu_id,
                    item_id,
                    checked: next,
                },
            );
        } else {
            self.close(cx);
            cx.widget_action(self.uid, KitMenubarAction::Invoked { menu_id, item_id });
        }
    }
}

impl Widget for KitMenubar {
    fn semantics(&self, _cx: &Cx, node: &mut a11y_tree::Node) {
        node.role = a11y_tree::Role::MenuBar;
        node.states.set(a11y_tree::States::HORIZONTAL, true);
        node.states.set(a11y_tree::States::HIDDEN, !self.visible);
        platform_a11y::set_string(&mut node.name, "Application menubar");
    }

    fn semantics_parts(&self, cx: &Cx, out: &mut Vec<(u64, Option<u64>, a11y_tree::Node)>) {
        if !self.visible {
            return;
        }
        for (i, m) in self.menus.iter().enumerate() {
            let Some(&area) = self.tab_areas.get(i) else {
                continue;
            };
            if !area.is_valid(cx) {
                continue;
            }
            let open = self.open_tab == Some(i);
            let mut st = a11y_tree::States::FOCUSABLE | a11y_tree::States::HAS_POPUP;
            st.set(a11y_tree::States::EXPANDED, open);
            let mut n = a11y_tree::Node {
                role: a11y_tree::Role::MenuItem,
                states: st,
                actions: a11y_tree::Actions::PRESS | a11y_tree::Actions::EXPAND,
                ..Default::default()
            };
            platform_a11y::set_string(&mut n.name, &m.title);
            out.push(((i as u64) + 1, None, n));
        }
    }

    fn semantics_part_area(&self, key: u64) -> Area {
        self.tab_areas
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
        if idx >= self.menus.len() {
            return a11y_tree::ActionResult::Unhandled;
        }
        if self.open_tab == Some(idx) {
            self.close(cx);
        } else {
            self.open_at(cx, idx, true);
        }
        a11y_tree::ActionResult::Handled
    }

    fn handle_event(&mut self, cx: &mut Cx, event: &Event, _scope: &mut Scope) {
        if !self.visible {
            if self.open_tab.is_some() {
                self.close(cx);
            }
            return;
        }
        if let Some(tab) = self.open_tab {
            if self.track_next_frame.is_event(event).is_some() {
                let next_anchor = self.resolve_tab_anchor(cx, tab);
                if (next_anchor.pos - self.open_anchor_rect.pos).length() > 0.5
                    || (next_anchor.size - self.open_anchor_rect.size).length() > 0.5
                {
                    self.open_anchor_rect = next_anchor;
                    if let Some(dl) = &self.popup_list {
                        dl.redraw(cx);
                    }
                }
                self.track_next_frame = cx.new_next_frame();
            }
        }
        if let Event::KeyFocus(kf) = event {
            let area = self.draw_bar.area();
            if kf.focus == area || kf.prev == area {
                self.focus_visible = kf.focus == area && navigation::is_keyboard_modality(cx);
                self.draw_bar.redraw(cx);
            }
        }

        if let Some(tab) = self.open_tab {
            if let Event::KeyDown(ke) = event {
                if !ke.is_repeat && !self.menus.is_empty() {
                    match ke.key_code {
                        KeyCode::Escape => {
                            let _ = claim_escape(cx);
                            self.close(cx);
                            return;
                        }
                        KeyCode::ArrowRight => {
                            let next = (tab + 1) % self.menus.len();
                            self.open_at(cx, next, true);
                            return;
                        }
                        KeyCode::ArrowLeft => {
                            let next = (tab + self.menus.len() - 1) % self.menus.len();
                            self.open_at(cx, next, true);
                            return;
                        }
                        KeyCode::ArrowDown => {
                            let items = &self.menus[tab].items;
                            let en: Vec<usize> = items
                                .iter()
                                .enumerate()
                                .filter_map(|(i, it)| it.enabled.then_some(i))
                                .collect();
                            if !en.is_empty() {
                                let p = self
                                    .highlighted_item
                                    .and_then(|h| en.iter().position(|&e| e == h))
                                    .map_or(0, |p| (p + 1) % en.len());
                                self.highlighted_item = Some(en[p]);
                                if let Some(dl) = &self.popup_list {
                                    dl.redraw(cx);
                                }
                            }
                            return;
                        }
                        KeyCode::ArrowUp => {
                            let items = &self.menus[tab].items;
                            let en: Vec<usize> = items
                                .iter()
                                .enumerate()
                                .filter_map(|(i, it)| it.enabled.then_some(i))
                                .collect();
                            if !en.is_empty() {
                                let p = self
                                    .highlighted_item
                                    .and_then(|h| en.iter().position(|&e| e == h))
                                    .map_or(en.len() - 1, |p| (p + en.len() - 1) % en.len());
                                self.highlighted_item = Some(en[p]);
                                if let Some(dl) = &self.popup_list {
                                    dl.redraw(cx);
                                }
                            }
                            return;
                        }
                        KeyCode::ReturnKey | KeyCode::Space => {
                            if let Some(idx) = self.highlighted_item {
                                self.activate_item(cx, tab, idx);
                            }
                            return;
                        }
                        _ => {}
                    }
                }
            }
            let bd = self.draw_backdrop.area();
            match event.hits_with_sweep_area(cx, bd, bd) {
                Hit::FingerHoverIn(fh) | Hit::FingerHoverOver(fh) => {
                    let bar_pt = fh.abs - self.inline_shift(cx);
                    if let Some(hov_tab) = self.tab_rects.iter().position(|r| r.contains(bar_pt)) {
                        cx.set_cursor(MouseCursor::Hand);
                        if hov_tab != tab {
                            self.open_at(cx, hov_tab, false);
                            return;
                        }
                    }
                    let next = self.item_rects.iter().enumerate().find_map(|(i, r)| {
                        (r.contains(fh.abs)
                            && self
                                .menus
                                .get(tab)
                                .and_then(|m| m.items.get(i))
                                .is_some_and(|it| it.enabled))
                        .then_some(i)
                    });
                    if next.is_some() {
                        cx.set_cursor(MouseCursor::Hand);
                    }
                    if self.highlighted_item != next {
                        self.highlighted_item = next;
                        if let Some(dl) = &self.popup_list {
                            dl.redraw(cx);
                        }
                    }
                }
                Hit::FingerDown(fe) if fe.is_primary_hit() => {
                    let bar_pt = fe.abs - self.inline_shift(cx);
                    if let Some(hit_tab) = self.tab_rects.iter().position(|r| r.contains(bar_pt)) {
                        if hit_tab == tab {
                            self.close(cx);
                        } else {
                            self.open_at(cx, hit_tab, false);
                        }
                    } else if !self.popup_rect.contains(fe.abs) {
                        self.close(cx);
                    }
                }
                Hit::FingerUp(fe) if fe.is_primary_hit() && !fe.cancelled => {
                    if let Some(idx) = self.item_rects.iter().position(|r| r.contains(fe.abs)) {
                        self.activate_item(cx, tab, idx);
                    }
                }
                _ => {}
            }
            return;
        }

        match event.hits(cx, self.draw_bar.area()) {
            Hit::FingerHoverIn(fh) | Hit::FingerHoverOver(fh) => {
                let pt = fh.abs - self.inline_shift(cx);
                let next = self.tab_rects.iter().position(|r| r.contains(pt));
                if next.is_some() {
                    cx.set_cursor(MouseCursor::Hand);
                }
                if self.hovered_tab != next {
                    self.hovered_tab = next;
                    self.draw_bar.redraw(cx);
                }
            }
            Hit::FingerHoverOut(_) => {
                if self.hovered_tab.take().is_some() {
                    self.draw_bar.redraw(cx);
                }
            }
            Hit::FingerDown(fe) if fe.is_primary_hit() => {
                self.focus_visible = false;
                cx.set_key_focus(self.draw_bar.area());
                let pt = fe.abs - self.inline_shift(cx);
                if let Some(idx) = self.tab_rects.iter().position(|r| r.contains(pt)) {
                    self.open_at(cx, idx, false);
                }
            }
            Hit::KeyDown(ke) if !ke.is_repeat && !self.menus.is_empty() => match ke.key_code {
                KeyCode::ArrowRight => {
                    self.focus_visible = true;
                    self.focused_tab = (self.focused_tab + 1) % self.menus.len();
                    self.draw_bar.redraw(cx);
                }
                KeyCode::ArrowLeft => {
                    self.focus_visible = true;
                    self.focused_tab = (self.focused_tab + self.menus.len() - 1) % self.menus.len();
                    self.draw_bar.redraw(cx);
                }
                KeyCode::ReturnKey | KeyCode::Space | KeyCode::ArrowDown => {
                    let t = self.focused_tab.min(self.menus.len() - 1);
                    self.open_at(cx, t, true);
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
        self.tab_rects.clear();
        self.tab_areas.clear();
        let focused = self.focus_visible
            && self.open_tab.is_none()
            && !self.draw_bar.area().is_empty()
            && cx.cx.cx.has_key_focus(self.draw_bar.area());
        self.draw_bar.begin(
            cx,
            walk,
            Layout {
                flow: Flow::right(),
                align: Align { x: 0.0, y: 0.5 },
                padding: Inset {
                    left: 4.0,
                    right: 4.0,
                    top: 3.0,
                    bottom: 3.0,
                },
                spacing: 2.0,
                clip_x: false,
                clip_y: false,
                ..Layout::default()
            },
        );
        for (i, m) in self.menus.iter().enumerate() {
            let is_open = self.open_tab == Some(i);
            let is_hov = self.hovered_tab == Some(i);
            let is_foc = focused && self.focused_tab == i;
            let laid =
                self.draw_tab_text
                    .layout(cx, 0.0, 0.0, None, false, Align::default(), &m.title);
            let tw = (laid.size_in_lpxs.width * self.draw_tab_text.font_scale) as f64;
            let th = (laid.size_in_lpxs.height * self.draw_tab_text.font_scale) as f64;
            let bw = tw + 22.0;
            self.draw_tab.color = if is_open {
                self.bg_active
            } else if is_hov {
                self.bg_hover
            } else {
                vec4(0.0, 0.0, 0.0, 0.0)
            };
            self.draw_tab.border_color = if is_foc {
                self.ring_color
            } else {
                vec4(0.0, 0.0, 0.0, 0.0)
            };
            self.draw_tab.border_size = if is_foc { 2.0 } else { 0.0 };
            self.draw_tab
                .begin(cx, Walk::fixed(bw, 28.0), Layout::default());
            let p = cx.turtle().pos();
            self.draw_tab_text.draw_walk_laidout(
                cx,
                Walk {
                    abs_pos: Some(dvec2(p.x + 11.0, p.y + (28.0 - th) * 0.5)),
                    ..Walk::fit()
                },
                &laid,
            );
            self.draw_tab.end(cx);
            self.tab_areas.push(self.draw_tab.area());
            self.tab_rects.push(self.draw_tab.area().rect(cx));
        }
        self.draw_bar.end(cx);
        self.drawn_at = self.draw_bar.area().rect(cx).pos;
        cx.add_nav_stop(self.draw_bar.area(), NavRole::TextInput, Inset::default());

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

            if let Some(tab) = self.open_tab {
                if let Some(menu) = self.menus.get(tab) {
                    self.draw_backdrop.draw_abs(
                        cx,
                        Rect {
                            pos: dvec2(0.0, 0.0),
                            size: pass_size,
                        },
                    );
                    let anchor = if self.open_anchor_rect.size.x > 1.0 {
                        self.open_anchor_rect
                    } else {
                        self.tab_rects
                            .get(tab)
                            .copied()
                            .unwrap_or_else(|| self.draw_bar.area().rect(cx))
                    };

                    let pop_w = 236.0;
                    let mut pop_h = 8.0;
                    for it in &menu.items {
                        if it.separator_before {
                            pop_h += 9.0;
                        }
                        pop_h += 28.0;
                    }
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

                    self.item_rects.clear();
                    let mut y = self.popup_rect.pos.y + 4.0;
                    let rx = self.popup_rect.pos.x + 4.0;
                    let rw = pop_w - 8.0;
                    for (i, it) in menu.items.iter().enumerate() {
                        if it.separator_before {
                            self.draw_sep.draw_abs(
                                cx,
                                Rect {
                                    pos: dvec2(self.popup_rect.pos.x, y + 4.0),
                                    size: dvec2(pop_w, 1.0),
                                },
                            );
                            y += 9.0;
                        }
                        let rr = Rect {
                            pos: dvec2(rx, y),
                            size: dvec2(rw, 28.0),
                        };
                        let hl = self.highlighted_item == Some(i) && it.enabled;
                        self.draw_row.color = if hl {
                            self.bg_hover
                        } else {
                            vec4(0.0, 0.0, 0.0, 0.0)
                        };
                        self.draw_row.draw_abs(cx, rr);

                        let lx = if it.checked.is_some() {
                            if it.checked == Some(true) {
                                self.draw_check.draw_abs(
                                    cx,
                                    Rect {
                                        pos: dvec2(rx + 7.0, y + 7.0),
                                        size: dvec2(14.0, 14.0),
                                    },
                                );
                            }
                            rx + 26.0
                        } else {
                            rx + 10.0
                        };
                        self.draw_item_text.color = if it.enabled {
                            self.fg_color
                        } else {
                            self.muted_color
                        };
                        let laid = self.draw_item_text.layout(
                            cx,
                            0.0,
                            0.0,
                            None,
                            false,
                            Align::default(),
                            &it.label,
                        );
                        let th = (laid.size_in_lpxs.height * self.draw_item_text.font_scale) as f64;
                        self.draw_item_text.draw_walk_laidout(
                            cx,
                            Walk {
                                abs_pos: Some(dvec2(lx, y + (28.0 - th) * 0.5)),
                                ..Walk::fit()
                            },
                            &laid,
                        );
                        if !it.shortcut.is_empty() {
                            let sl = self.draw_shortcut_text.layout(
                                cx,
                                0.0,
                                0.0,
                                None,
                                false,
                                Align::default(),
                                &it.shortcut,
                            );
                            let sw =
                                (sl.size_in_lpxs.width * self.draw_shortcut_text.font_scale) as f64;
                            let sh = (sl.size_in_lpxs.height * self.draw_shortcut_text.font_scale)
                                as f64;
                            self.draw_shortcut_text.draw_walk_laidout(
                                cx,
                                Walk {
                                    abs_pos: Some(dvec2(rx + rw - sw - 8.0, y + (28.0 - sh) * 0.5)),
                                    ..Walk::fit()
                                },
                                &sl,
                            );
                        }
                        self.item_rects.push(rr);
                        y += 28.0;
                    }
                }
            }

            cx.end_pass_sized_turtle();
            popup_list.end(cx);
            self.popup_list = Some(popup_list);

            if self.open_tab.is_some() {
                let bd = self.draw_backdrop.area();
                if !self.locked && bd.is_valid(cx.cx) {
                    cx.cx.sweep_lock(bd);
                    self.locked = true;
                }
            }
        }
        DrawStep::done()
    }
}

impl KitMenubarRef {
    pub fn close(&self, cx: &mut Cx) {
        if let Some(mut inner) = self.borrow_mut() {
            inner.close(cx);
        }
    }

    pub fn action(&self, actions: &Actions) -> Option<KitMenubarAction> {
        actions
            .find_widget_action(self.widget_uid())
            .map(|item| item.cast::<KitMenubarAction>())
            .filter(|a| !matches!(a, KitMenubarAction::None))
    }
}

// ============================================================================
// 2. KitNavigationMenu
// ============================================================================

#[derive(Script, Widget)]
pub struct KitNavigationMenu {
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
    #[live]
    bg_hover: Vec4,
    #[live]
    bg_active: Vec4,
    #[live]
    stroke_color: Vec4,
    #[live]
    fg_color: Vec4,
    #[live]
    muted_color: Vec4,
    #[live]
    ring_color: Vec4,

    #[live]
    #[redraw]
    draw_bar: DrawKitEuclideanBox,
    #[live]
    draw_tab: DrawKitEuclideanBox,
    #[live]
    draw_backdrop: DrawQuad,
    #[live]
    draw_popup: DrawKitPopupSurface,
    #[live]
    draw_card: DrawKitEuclideanBox,
    #[live]
    draw_chevron: DrawSvg,
    #[live]
    draw_tab_text: DrawText,
    #[live]
    draw_card_title: DrawText,
    #[live]
    draw_card_desc: DrawText,

    #[rust]
    popup_list: Option<DrawList2d>,
    #[rust]
    seeded: bool,
    #[rust]
    runtime_visible: bool,
    #[rust]
    sections: Vec<NavMenuSection>,
    #[rust]
    drawn_at: DVec2,
    #[rust]
    tab_rects: Vec<Rect>,
    #[rust]
    tab_areas: Vec<Area>,
    #[rust]
    open_anchor_rect: Rect,
    #[rust]
    track_next_frame: NextFrame,
    #[rust]
    hovered_tab: Option<usize>,
    #[rust]
    open_section: Option<usize>,
    #[rust]
    focused_tab: usize,
    #[rust]
    hovered_card: Option<usize>,
    #[rust]
    card_rects: Vec<Rect>,
    #[rust]
    popup_rect: Rect,
    #[rust]
    locked: bool,
    #[rust]
    focus_visible: bool,
}

impl ScriptHook for KitNavigationMenu {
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
            self.sections = vec![
                NavMenuSection {
                    id: "getting-started".into(),
                    label: "Getting Started".into(),
                    cards: vec![
                        NavMenuLinkCard {
                            id: "introduction".into(),
                            title: "Introduction".into(),
                            description:
                                "GPU-rendered Rust + WebGL2 components matching shadcn/ui Base."
                                    .into(),
                        },
                        NavMenuLinkCard {
                            id: "installation".into(),
                            title: "Installation".into(),
                            description:
                                "Mount KitHost once and register makepad_kit::script_mod(vm)."
                                    .into(),
                        },
                        NavMenuLinkCard {
                            id: "typography".into(),
                            title: "Typography".into(),
                            description:
                                "Geist Sans, KitText CJK, and LiberationMono scale presets.".into(),
                        },
                        NavMenuLinkCard {
                            id: "theming".into(),
                            title: "Theming & LiveEdit".into(),
                            description:
                                "Semantic Light/Dark tokens with runtime state preservation.".into(),
                        },
                    ],
                },
                NavMenuSection {
                    id: "components".into(),
                    label: "Components".into(),
                    cards: vec![
                        NavMenuLinkCard {
                            id: "alert-dialog".into(),
                            title: "Alert Dialog".into(),
                            description:
                                "Interruptive modal confirmation blocking accidental click-away."
                                    .into(),
                        },
                        NavMenuLinkCard {
                            id: "hover-card".into(),
                            title: "Hover Card".into(),
                            description:
                                "Non-modal rich preview card with hover-intent grace timers.".into(),
                        },
                        NavMenuLinkCard {
                            id: "progress".into(),
                            title: "Progress & Spinner".into(),
                            description:
                                "Determinate bars and reduced-motion-aware arc indicators.".into(),
                        },
                        NavMenuLinkCard {
                            id: "tabs".into(),
                            title: "Tabs & Scroll Area".into(),
                            description:
                                "Layered panels and custom pill-scrollbar viewport containers."
                                    .into(),
                        },
                    ],
                },
                NavMenuSection {
                    id: "docs".into(),
                    label: "Documentation".into(),
                    cards: vec![],
                },
            ];
        } else if apply.is_reload() {
            self.visible = self.runtime_visible;
        } else {
            self.runtime_visible = self.visible;
        }
    }
}

impl Drop for KitNavigationMenu {
    fn drop(&mut self) {
        self.locked = false;
    }
}

impl KitNavigationMenu {
    pub fn close(&mut self, cx: &mut Cx) {
        if self.open_section.take().is_some() {
            self.hovered_card = None;
            if std::mem::take(&mut self.locked) {
                cx.sweep_unlock(self.draw_backdrop.area());
            }
            self.draw_bar.redraw(cx);
            if let Some(dl) = &self.popup_list {
                dl.redraw(cx);
            }
        }
    }

    fn inline_shift(&self, cx: &Cx) -> DVec2 {
        resolved_area_rect(cx, self.draw_bar.area())
            .map_or(DVec2::default(), |r| r.pos - self.drawn_at)
    }

    fn resolve_bar_anchor(&self, cx: &Cx) -> Rect {
        resolved_area_rect(cx, self.draw_bar.area())
            .unwrap_or_else(|| self.draw_bar.area().rect(cx))
    }

    fn open_section_at(&mut self, cx: &mut Cx, idx: usize, highlight_first: bool) {
        self.open_section = Some(idx);
        self.focused_tab = idx;
        self.hovered_card = if highlight_first { Some(0) } else { None };
        self.open_anchor_rect = self.resolve_bar_anchor(cx);
        self.track_next_frame = cx.new_next_frame();
        self.draw_bar.redraw(cx);
        if let Some(dl) = &self.popup_list {
            dl.redraw(cx);
        }
    }

    fn select_tab(&mut self, cx: &mut Cx, idx: usize) {
        let Some(sec) = self.sections.get(idx) else {
            return;
        };
        if sec.cards.is_empty() {
            let sid = sec.id.clone();
            self.close(cx);
            cx.widget_action(
                self.uid,
                KitNavigationMenuAction::Navigated {
                    section_id: sid.clone(),
                    link_id: sid,
                },
            );
        } else if self.open_section == Some(idx) {
            self.close(cx);
        } else {
            self.open_section_at(cx, idx, true);
        }
    }
}

impl Widget for KitNavigationMenu {
    fn semantics(&self, _cx: &Cx, node: &mut a11y_tree::Node) {
        node.role = a11y_tree::Role::Navigation;
        node.states.set(a11y_tree::States::HORIZONTAL, true);
        node.states.set(a11y_tree::States::HIDDEN, !self.visible);
        platform_a11y::set_string(&mut node.name, "Main navigation");
    }

    fn semantics_parts(&self, cx: &Cx, out: &mut Vec<(u64, Option<u64>, a11y_tree::Node)>) {
        if !self.visible {
            return;
        }
        for (i, sec) in self.sections.iter().enumerate() {
            let Some(&area) = self.tab_areas.get(i) else {
                continue;
            };
            if !area.is_valid(cx) {
                continue;
            }
            let has_pop = !sec.cards.is_empty();
            let mut st = a11y_tree::States::FOCUSABLE;
            if has_pop {
                st.insert(a11y_tree::States::HAS_POPUP);
                st.set(a11y_tree::States::EXPANDED, self.open_section == Some(i));
            }
            let mut n = a11y_tree::Node {
                role: if has_pop {
                    a11y_tree::Role::Button
                } else {
                    a11y_tree::Role::Link
                },
                states: st,
                actions: if has_pop {
                    a11y_tree::Actions::PRESS | a11y_tree::Actions::EXPAND
                } else {
                    a11y_tree::Actions::PRESS
                },
                ..Default::default()
            };
            platform_a11y::set_string(&mut n.name, &sec.label);
            out.push(((i as u64) + 1, None, n));
        }
    }

    fn semantics_part_area(&self, key: u64) -> Area {
        self.tab_areas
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
        if idx >= self.sections.len() {
            return a11y_tree::ActionResult::Unhandled;
        }
        self.select_tab(cx, idx);
        a11y_tree::ActionResult::Handled
    }

    fn handle_event(&mut self, cx: &mut Cx, event: &Event, _scope: &mut Scope) {
        if !self.visible {
            if self.open_section.is_some() {
                self.close(cx);
            }
            return;
        }
        if self.open_section.is_some() && self.track_next_frame.is_event(event).is_some() {
            let next_anchor = self.resolve_bar_anchor(cx);
            if (next_anchor.pos - self.open_anchor_rect.pos).length() > 0.5
                || (next_anchor.size - self.open_anchor_rect.size).length() > 0.5
            {
                self.open_anchor_rect = next_anchor;
                if let Some(dl) = &self.popup_list {
                    dl.redraw(cx);
                }
            }
            self.track_next_frame = cx.new_next_frame();
        }
        if let Event::KeyFocus(kf) = event {
            let area = self.draw_bar.area();
            if kf.focus == area || kf.prev == area {
                self.focus_visible = kf.focus == area && navigation::is_keyboard_modality(cx);
                self.draw_bar.redraw(cx);
            }
        }
        if let Some(sec_idx) = self.open_section {
            if let Event::KeyDown(ke) = event {
                if !ke.is_repeat {
                    match ke.key_code {
                        KeyCode::Escape => {
                            let _ = claim_escape(cx);
                            self.close(cx);
                            return;
                        }
                        KeyCode::ArrowDown | KeyCode::ArrowRight => {
                            let count = self.sections.get(sec_idx).map_or(0, |s| s.cards.len());
                            if count > 0 {
                                self.hovered_card =
                                    Some(self.hovered_card.map_or(0, |c| (c + 1) % count));
                                if let Some(dl) = &self.popup_list {
                                    dl.redraw(cx);
                                }
                            }
                            return;
                        }
                        KeyCode::ArrowUp | KeyCode::ArrowLeft => {
                            let count = self.sections.get(sec_idx).map_or(0, |s| s.cards.len());
                            if count > 0 {
                                self.hovered_card = Some(
                                    self.hovered_card
                                        .map_or(count - 1, |c| (c + count - 1) % count),
                                );
                                if let Some(dl) = &self.popup_list {
                                    dl.redraw(cx);
                                }
                            }
                            return;
                        }
                        KeyCode::ReturnKey | KeyCode::Space => {
                            if let Some(ci) = self.hovered_card {
                                if let Some(sec) = self.sections.get(sec_idx) {
                                    if let Some(card) = sec.cards.get(ci) {
                                        let sid = sec.id.clone();
                                        let lid = card.id.clone();
                                        self.close(cx);
                                        cx.widget_action(
                                            self.uid,
                                            KitNavigationMenuAction::Navigated {
                                                section_id: sid,
                                                link_id: lid,
                                            },
                                        );
                                    }
                                }
                            }
                            return;
                        }
                        _ => {}
                    }
                }
            }
            let bd = self.draw_backdrop.area();
            match event.hits_with_sweep_area(cx, bd, bd) {
                Hit::FingerHoverIn(fh) | Hit::FingerHoverOver(fh) => {
                    let bar_pt = fh.abs - self.inline_shift(cx);
                    if let Some(ht) = self.tab_rects.iter().position(|r| r.contains(bar_pt)) {
                        cx.set_cursor(MouseCursor::Hand);
                        if ht != sec_idx && !self.sections[ht].cards.is_empty() {
                            self.open_section_at(cx, ht, false);
                            return;
                        }
                    }
                    let next = self.card_rects.iter().position(|r| r.contains(fh.abs));
                    if next.is_some() {
                        cx.set_cursor(MouseCursor::Hand);
                    }
                    if self.hovered_card != next {
                        self.hovered_card = next;
                        if let Some(dl) = &self.popup_list {
                            dl.redraw(cx);
                        }
                    }
                }
                Hit::FingerDown(fe) if fe.is_primary_hit() => {
                    let bar_pt = fe.abs - self.inline_shift(cx);
                    if let Some(ht) = self.tab_rects.iter().position(|r| r.contains(bar_pt)) {
                        self.select_tab(cx, ht);
                    } else if !self.popup_rect.contains(fe.abs) {
                        self.close(cx);
                    }
                }
                Hit::FingerUp(fe) if fe.is_primary_hit() && !fe.cancelled => {
                    if let Some(ci) = self.card_rects.iter().position(|r| r.contains(fe.abs)) {
                        if let Some(sec) = self.sections.get(sec_idx) {
                            if let Some(card) = sec.cards.get(ci) {
                                let sid = sec.id.clone();
                                let lid = card.id.clone();
                                self.close(cx);
                                cx.widget_action(
                                    self.uid,
                                    KitNavigationMenuAction::Navigated {
                                        section_id: sid,
                                        link_id: lid,
                                    },
                                );
                            }
                        }
                    }
                }
                _ => {}
            }
            return;
        }

        match event.hits(cx, self.draw_bar.area()) {
            Hit::FingerHoverIn(fh) | Hit::FingerHoverOver(fh) => {
                let pt = fh.abs - self.inline_shift(cx);
                let next = self.tab_rects.iter().position(|r| r.contains(pt));
                if next.is_some() {
                    cx.set_cursor(MouseCursor::Hand);
                }
                if self.hovered_tab != next {
                    self.hovered_tab = next;
                    self.draw_bar.redraw(cx);
                }
            }
            Hit::FingerHoverOut(_) => {
                if self.hovered_tab.take().is_some() {
                    self.draw_bar.redraw(cx);
                }
            }
            Hit::FingerDown(fe) if fe.is_primary_hit() => {
                self.focus_visible = false;
                cx.set_key_focus(self.draw_bar.area());
            }
            Hit::FingerUp(fe) if fe.is_primary_hit() && fe.is_over => {
                let pt = fe.abs - self.inline_shift(cx);
                if let Some(idx) = self.tab_rects.iter().position(|r| r.contains(pt)) {
                    self.select_tab(cx, idx);
                }
            }
            Hit::KeyDown(ke) if !ke.is_repeat && !self.sections.is_empty() => match ke.key_code {
                KeyCode::ArrowRight => {
                    self.focus_visible = true;
                    self.focused_tab = (self.focused_tab + 1) % self.sections.len();
                    self.draw_bar.redraw(cx);
                }
                KeyCode::ArrowLeft => {
                    self.focus_visible = true;
                    self.focused_tab =
                        (self.focused_tab + self.sections.len() - 1) % self.sections.len();
                    self.draw_bar.redraw(cx);
                }
                KeyCode::ReturnKey | KeyCode::Space | KeyCode::ArrowDown => {
                    let t = self.focused_tab.min(self.sections.len() - 1);
                    self.select_tab(cx, t);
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
        self.tab_rects.clear();
        self.tab_areas.clear();
        let focused = self.focus_visible
            && self.open_section.is_none()
            && !self.draw_bar.area().is_empty()
            && cx.cx.cx.has_key_focus(self.draw_bar.area());
        self.draw_bar.begin(
            cx,
            walk,
            Layout {
                flow: Flow::right(),
                align: Align { x: 0.0, y: 0.5 },
                spacing: 4.0,
                clip_x: false,
                clip_y: false,
                ..Layout::default()
            },
        );
        for (i, sec) in self.sections.iter().enumerate() {
            let has_pop = !sec.cards.is_empty();
            let is_open = self.open_section == Some(i);
            let is_hov = self.hovered_tab == Some(i);
            let is_foc = focused && self.focused_tab == i;
            let laid =
                self.draw_tab_text
                    .layout(cx, 0.0, 0.0, None, false, Align::default(), &sec.label);
            let tw = (laid.size_in_lpxs.width * self.draw_tab_text.font_scale) as f64;
            let th = (laid.size_in_lpxs.height * self.draw_tab_text.font_scale) as f64;
            let bw = tw + if has_pop { 38.0 } else { 24.0 };
            self.draw_tab.color = if is_open {
                self.bg_active
            } else if is_hov {
                self.bg_hover
            } else {
                vec4(0.0, 0.0, 0.0, 0.0)
            };
            self.draw_tab.border_color = if is_foc {
                self.ring_color
            } else {
                vec4(0.0, 0.0, 0.0, 0.0)
            };
            self.draw_tab.border_size = if is_foc { 2.0 } else { 0.0 };
            self.draw_tab
                .begin(cx, Walk::fixed(bw, 34.0), Layout::default());
            let p = cx.turtle().pos();
            self.draw_tab_text.draw_walk_laidout(
                cx,
                Walk {
                    abs_pos: Some(dvec2(p.x + 12.0, p.y + (34.0 - th) * 0.5)),
                    ..Walk::fit()
                },
                &laid,
            );
            if has_pop {
                self.draw_chevron.draw_abs(
                    cx,
                    Rect {
                        pos: dvec2(p.x + 16.0 + tw, p.y + 10.5),
                        size: dvec2(13.0, 13.0),
                    },
                );
            }
            self.draw_tab.end(cx);
            self.tab_areas.push(self.draw_tab.area());
            self.tab_rects.push(self.draw_tab.area().rect(cx));
        }
        self.draw_bar.end(cx);
        self.drawn_at = self.draw_bar.area().rect(cx).pos;
        cx.add_nav_stop(self.draw_bar.area(), NavRole::TextInput, Inset::default());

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

            if let Some(sec_idx) = self.open_section {
                if let Some(sec) = self.sections.get(sec_idx) {
                    self.draw_backdrop.draw_abs(
                        cx,
                        Rect {
                            pos: dvec2(0.0, 0.0),
                            size: pass_size,
                        },
                    );
                    let anchor = if self.open_anchor_rect.size.x > 1.0 {
                        self.open_anchor_rect
                    } else {
                        self.draw_bar.area().rect(cx)
                    };
                    let cols = 2usize;
                    let rows = sec.cards.len().div_ceil(cols);
                    let pop_w = 468.0_f64.min((pass_size.x - 16.0).max(260.0));
                    let card_h = 74.0;
                    let pop_h = 20.0 + rows as f64 * card_h + (rows.saturating_sub(1)) as f64 * 8.0;
                    let placed = place_anchored_overlay(
                        anchor,
                        dvec2(pop_w, pop_h),
                        pass_size,
                        8.0,
                        6.0,
                        Placement::new(Side::Bottom, PlaceAlign::Start),
                        false,
                    );
                    self.popup_rect = placed.rect;
                    self.draw_popup.draw_abs(cx, self.popup_rect);

                    self.card_rects.clear();
                    let col_w = ((pop_w - 28.0) * 0.5).max(100.0);
                    for (ci, card) in sec.cards.iter().enumerate() {
                        let r = ci / 2;
                        let c = ci % 2;
                        let cr = Rect {
                            pos: dvec2(
                                self.popup_rect.pos.x + 10.0 + c as f64 * (col_w + 8.0),
                                self.popup_rect.pos.y + 10.0 + r as f64 * (card_h + 8.0),
                            ),
                            size: dvec2(col_w, card_h),
                        };
                        let hl = self.hovered_card == Some(ci);
                        self.draw_card.color = if hl {
                            self.bg_hover
                        } else {
                            vec4(0.0, 0.0, 0.0, 0.0)
                        };
                        self.draw_card.draw_abs(cx, cr);

                        let tl = self.draw_card_title.layout(
                            cx,
                            0.0,
                            0.0,
                            Some((col_w - 20.0) as f32),
                            false,
                            Align::default(),
                            &card.title,
                        );
                        self.draw_card_title.draw_walk_laidout(
                            cx,
                            Walk {
                                abs_pos: Some(dvec2(cr.pos.x + 10.0, cr.pos.y + 9.0)),
                                ..Walk::fit()
                            },
                            &tl,
                        );
                        let dl = self.draw_card_desc.layout(
                            cx,
                            0.0,
                            0.0,
                            Some((col_w - 20.0) as f32),
                            true,
                            Align::default(),
                            &card.description,
                        );
                        self.draw_card_desc.draw_walk_laidout(
                            cx,
                            Walk {
                                abs_pos: Some(dvec2(cr.pos.x + 10.0, cr.pos.y + 28.0)),
                                ..Walk::fit()
                            },
                            &dl,
                        );
                        self.card_rects.push(cr);
                    }
                }
            }

            cx.end_pass_sized_turtle();
            popup_list.end(cx);
            self.popup_list = Some(popup_list);

            if self.open_section.is_some() {
                let bd = self.draw_backdrop.area();
                if !self.locked && bd.is_valid(cx.cx) {
                    cx.cx.sweep_lock(bd);
                    self.locked = true;
                }
            }
        }
        DrawStep::done()
    }
}

impl KitNavigationMenuRef {
    pub fn close(&self, cx: &mut Cx) {
        if let Some(mut inner) = self.borrow_mut() {
            inner.close(cx);
        }
    }

    pub fn navigated(&self, actions: &Actions) -> Option<(String, String)> {
        if let Some(item) = actions.find_widget_action(self.widget_uid()) {
            if let KitNavigationMenuAction::Navigated {
                section_id,
                link_id,
            } = item.cast()
            {
                return Some((section_id, link_id));
            }
        }
        None
    }
}
