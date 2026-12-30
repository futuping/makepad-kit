//! Compatibility for Makepad 15cf31c. Button::draw_walk and TextInput::draw_walk
//! register stops even when disabled. Hide unavailable Kit stops from the *existing*
//! navigation pass, so Window still owns traversal, scroll targets and traps.
use crate::{
    components::{
        check_box::KitCheckBox, field::KitField, select::KitSelect, switch::KitSwitch,
        text_input::KitTextInput,
    },
    makepad_widgets::{
        makepad_draw::nav::{CxNavTreeRc, NavItem},
        widget::WidgetWeakRef,
        *,
    },
};
use std::collections::{HashMap, HashSet};

struct TabFilter {
    masked: Vec<(DrawListId, usize, Area)>,
    parked_sweep_locks: Vec<Area>,
    focused_window_pass: Option<DrawPassId>,
    text_editor_areas: HashSet<Area>,
    checked_focus: Option<(Area, bool)>,
    focused: WidgetWeakRef,
    button_templates: HashSet<(usize, ScriptObject)>,
    keyboard_modality: bool,
}

impl Default for TabFilter {
    fn default() -> Self {
        Self {
            masked: Vec::new(),
            parked_sweep_locks: Vec::new(),
            focused_window_pass: None,
            text_editor_areas: HashSet::new(),
            checked_focus: None,
            focused: WidgetWeakRef::default(),
            button_templates: HashSet::new(),
            keyboard_modality: true,
        }
    }
}

/// Returns `true` when `pass_id` belongs to the currently focused OS window (or when
/// window focus has not been partitioned across multiple passes, e.g. single-window / headless).
pub(crate) fn window_receives_keys(cx: &Cx, pass_id: Option<DrawPassId>) -> bool {
    let Some(this_pass) = pass_id else {
        return true;
    };
    let Some(focused_pass) = cx
        .get_global_ref::<TabFilter>()
        .and_then(|tf| tf.focused_window_pass)
    else {
        return true;
    };
    this_pass == focused_pass
}

pub(crate) fn is_keyboard_modality(cx: &Cx) -> bool {
    cx.get_global_ref::<TabFilter>()
        .is_none_or(|tf| tf.keyboard_modality)
}

pub(crate) fn register_text_editor_area(cx: &mut Cx, area: Area) {
    if area.is_empty() {
        return;
    }
    install(cx);
    cx.get_global::<TabFilter>().text_editor_areas.insert(area);
}

#[cfg(any(feature = "workbench", feature = "graph", feature = "adaptive"))]
fn classify_widget_is_text_editor(w: &WidgetRef) -> bool {
    if w.try_widget_uid().is_none() {
        return false;
    }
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

/// Checks whether keyboard focus currently sits inside a text-editing control (`TextInput`,
/// `KitTextInput`, or `KitTextArea`) without borrowing any currently executing ancestor container.
#[cfg(any(feature = "workbench", feature = "graph", feature = "adaptive"))]
pub(crate) fn is_text_editor_focused(cx: &Cx) -> bool {
    let focus = cx.key_focus();
    if focus.is_empty() {
        return false;
    }
    if let Some(tf) = cx.get_global_ref::<TabFilter>() {
        if tf.text_editor_areas.contains(&focus) {
            return true;
        }
        if let Some((checked_area, is_editor)) = tf.checked_focus {
            if checked_area == focus {
                return is_editor;
            }
        }
    }
    crate::components::host::find_widget_by_area(cx, focus)
        .upgrade()
        .is_some_and(|w| classify_widget_is_text_editor(&w))
}

pub(crate) fn set_keyboard_modality(cx: &mut Cx, keyboard: bool) {
    install(cx);
    cx.get_global::<TabFilter>().keyboard_modality = keyboard;
}

/// Script registration repeats on theme changes. Install once per Cx.
pub(crate) fn install(cx: &mut Cx) {
    if !cx.has_global::<TabFilter>() {
        cx.set_global(TabFilter::default());
        cx.event_hooks.push(on_event);
    }
}

/// Records the current `mod.kit.KitButton` prototype object so dynamically instantiated
/// `KitButton` / `KitIconButton` instances retain Kit recognition across theme reloads.
pub(crate) fn record_button_template(vm: &mut ScriptVm) {
    let key = vm.heap().heap_key();
    let kit = vm.heap().module(live_id!(kit));
    let template = (kit != ScriptObject::ZERO)
        .then(|| {
            vm.heap()
                .value(kit, live_id!(KitButton).into(), NoTrap)
                .as_object()
        })
        .flatten();
    if let Some(obj) = template.filter(|&o| o != ScriptObject::ZERO) {
        let cx = vm.cx_mut();
        install(cx);
        cx.get_global::<TabFilter>()
            .button_templates
            .insert((key, obj));
    }
}

// Both native and Kit controls have the concrete type Button. Use the script
// prototype chain rather than a label, path, or application-specific ID.
pub(crate) fn is_kit(cx: &Cx, item: &WidgetRef) -> bool {
    if item.borrow::<KitTextInput>().is_some()
        || {
            #[cfg(feature = "forms")]
            {
                item.borrow::<crate::components::text_area::KitTextArea>()
                    .is_some()
                    || item
                        .borrow::<crate::components::password_input::KitPasswordInput>()
                        .is_some()
                    || item
                        .borrow::<crate::components::search_input::KitSearchInput>()
                        .is_some()
                    || item
                        .borrow::<crate::components::number_input::KitNumberInput>()
                        .is_some()
                    || item
                        .borrow::<crate::components::radio_group::KitRadioGroup>()
                        .is_some()
                    || item
                        .borrow::<crate::components::radio_group::KitRadioItem>()
                        .is_some()
                    || item
                        .borrow::<crate::components::combo_box::KitComboBox>()
                        .is_some()
                    || item.borrow::<crate::components::form::KitForm>().is_some()
                    || item
                        .borrow::<crate::components::slider::KitSlider>()
                        .is_some()
            }
            #[cfg(not(feature = "forms"))]
            {
                false
            }
        }
        || {
            #[cfg(feature = "overlays")]
            {
                item.borrow::<crate::components::popover::KitPopover>()
                    .is_some()
                    || item
                        .borrow::<crate::components::context_menu::KitContextMenu>()
                        .is_some()
            }
            #[cfg(not(feature = "overlays"))]
            {
                false
            }
        }
        || {
            #[cfg(feature = "feedback")]
            {
                item.borrow::<crate::components::alert::KitAlert>()
                    .is_some()
                    || item
                        .borrow::<crate::components::badge::KitBadge>()
                        .is_some()
                    || item
                        .borrow::<crate::components::empty_state::KitEmptyState>()
                        .is_some()
                    || item
                        .borrow::<crate::components::progress::KitProgress>()
                        .is_some()
                    || item
                        .borrow::<crate::components::toast::KitToast>()
                        .is_some()
                    || item
                        .borrow::<crate::components::skeleton::KitSkeleton>()
                        .is_some()
                    || item
                        .borrow::<crate::components::skeleton::KitSkeletonRegion>()
                        .is_some()
            }
            #[cfg(not(feature = "feedback"))]
            {
                false
            }
        }
        || {
            #[cfg(feature = "dropzone")]
            {
                item.borrow::<crate::components::file_drop::KitFileDrop>()
                    .is_some()
            }
            #[cfg(not(feature = "dropzone"))]
            {
                false
            }
        }
        || {
            #[cfg(feature = "workbench")]
            {
                item.borrow::<crate::components::command_palette::KitCommandPalette>()
                    .is_some()
                    || item
                        .borrow::<crate::components::shortcut_recorder::KitShortcutRecorder>()
                        .is_some()
                    || item
                        .borrow::<crate::components::toolbar::KitToolbar>()
                        .is_some()
                    || item.borrow::<crate::components::tabs::KitTabs>().is_some()
                    || item
                        .borrow::<crate::components::tabs::KitTabItem>()
                        .is_some()
                    || item
                        .borrow::<crate::components::sidebar::KitSidebar>()
                        .is_some()
                    || item
                        .borrow::<crate::components::sidebar::KitSidebarRowWidget>()
                        .is_some()
                    || item
                        .borrow::<crate::components::split_pane::KitSplitPane>()
                        .is_some()
                    || item
                        .borrow::<crate::components::breadcrumb::KitBreadcrumb>()
                        .is_some()
                    || item
                        .borrow::<crate::components::inline_rename::KitInlineRename>()
                        .is_some()
            }
            #[cfg(not(feature = "workbench"))]
            {
                false
            }
        }
        || {
            #[cfg(feature = "inspector")]
            {
                item.borrow::<crate::components::property_grid::KitPropertyGrid>()
                    .is_some()
                    || item
                        .borrow::<crate::components::inspector_panel::KitInspectorPanel>()
                        .is_some()
            }
            #[cfg(not(feature = "inspector"))]
            {
                false
            }
        }
        || {
            #[cfg(feature = "rich-text")]
            {
                item.borrow::<crate::components::markdown_view::KitMarkdownView>()
                    .is_some()
            }
            #[cfg(not(feature = "rich-text"))]
            {
                false
            }
        }
        || {
            #[cfg(feature = "data")]
            {
                item.borrow::<crate::components::virtual_list::KitVirtualList>()
                    .is_some()
                    || item
                        .borrow::<crate::components::virtual_list::KitVirtualRowWidget>()
                        .is_some()
                    || item
                        .borrow::<crate::components::tree_view::KitTreeView>()
                        .is_some()
                    || item
                        .borrow::<crate::components::tree_view::KitTreeRowWidget>()
                        .is_some()
                    || item
                        .borrow::<crate::components::table::KitTable>()
                        .is_some()
                    || item
                        .borrow::<crate::components::table::KitTableCellWidget>()
                        .is_some()
                    || item
                        .borrow::<crate::components::data_grid::KitDataGrid>()
                        .is_some()
                    || item
                        .borrow::<crate::components::data_grid::KitDataGridRowWidget>()
                        .is_some()
                    || item
                        .borrow::<crate::components::pagination::KitPagination>()
                        .is_some()
            }
            #[cfg(not(feature = "data"))]
            {
                false
            }
        }
        || {
            #[cfg(feature = "dock")]
            {
                item.borrow::<crate::components::dock_layout::KitDockLayout>()
                    .is_some()
            }
            #[cfg(not(feature = "dock"))]
            {
                false
            }
        }
        || {
            #[cfg(feature = "graph")]
            {
                item.borrow::<crate::components::canvas_viewport::KitCanvasViewport>()
                    .is_some()
                    || item
                        .borrow::<crate::components::graph_controls::KitGraphControls>()
                        .is_some()
                    || item
                        .borrow::<crate::components::node_graph::KitNodeGraph>()
                        .is_some()
                    || item
                        .borrow::<crate::components::mini_map::KitMiniMap>()
                        .is_some()
            }
            #[cfg(not(feature = "graph"))]
            {
                false
            }
        }
        || {
            #[cfg(feature = "pickers")]
            {
                item.borrow::<crate::components::date_picker::KitDatePicker>()
                    .is_some()
                    || item
                        .borrow::<crate::components::time_picker::KitTimePicker>()
                        .is_some()
                    || item
                        .borrow::<crate::components::color_picker::KitColorPicker>()
                        .is_some()
                    || item
                        .borrow::<crate::components::tag_input::KitTagInput>()
                        .is_some()
            }
            #[cfg(not(feature = "pickers"))]
            {
                false
            }
        }
        || item.borrow::<KitField>().is_some()
        || item.borrow::<KitCheckBox>().is_some()
        || item.borrow::<KitSwitch>().is_some()
        || item.borrow::<KitSelect>().is_some()
    {
        return true;
    }
    let Some(vm) = cx.script_vm.as_ref() else {
        return false;
    };
    let heap = vm.heap_ref();
    let heap_key = heap.heap_key();
    if item.script_source_heap_key() != heap_key {
        return false;
    }
    let live_template = {
        let kit = heap.module(live_id!(kit));
        (kit != ScriptObject::ZERO)
            .then(|| {
                heap.value(kit, live_id!(KitButton).into(), NoTrap)
                    .as_object()
            })
            .flatten()
    };
    let recorded = cx.get_global_ref::<TabFilter>();
    let mut source = item.script_source();
    while source != ScriptObject::ZERO {
        if Some(source) == live_template
            || recorded.is_some_and(|tf| tf.button_templates.contains(&(heap_key, source)))
        {
            return true;
        }
        let Some(parent) = heap.proto(source).as_object() else {
            break;
        };
        source = parent;
    }
    false
}

#[cfg(test)]
pub(crate) fn is_unavailable_kit(cx: &Cx, item: &WidgetRef) -> bool {
    unavailable_kit_area(cx, item).is_some()
}

pub(crate) fn unavailable_area_for(cx: &Cx, item: &WidgetRef) -> Option<Area> {
    unavailable_kit_area(cx, item)
}

fn unavailable_kit_area(cx: &Cx, item: &WidgetRef) -> Option<Area> {
    if let Some(input) = item.borrow::<KitTextInput>() {
        return (!input.enabled()).then(|| input.area());
    }
    #[cfg(feature = "forms")]
    if let Some(area) = item.borrow::<crate::components::text_area::KitTextArea>() {
        return (!area.enabled()).then(|| area.area());
    }
    #[cfg(feature = "forms")]
    if let Some(pw) = item.borrow::<crate::components::password_input::KitPasswordInput>() {
        return (!pw.enabled()).then(|| pw.input().area());
    }
    #[cfg(feature = "forms")]
    if let Some(srch) = item.borrow::<crate::components::search_input::KitSearchInput>() {
        return (!srch.enabled()).then(|| srch.input().area());
    }
    #[cfg(feature = "forms")]
    if let Some(num) = item.borrow::<crate::components::number_input::KitNumberInput>() {
        return (!num.enabled()).then(|| num.input().area());
    }
    #[cfg(feature = "forms")]
    if let Some(cb) = item.borrow::<crate::components::combo_box::KitComboBox>() {
        return (!cb.enabled()).then(|| cb.input().area());
    }
    #[cfg(feature = "forms")]
    if let Some(sl) = item.borrow::<crate::components::slider::KitSlider>() {
        return (!sl.enabled()).then(|| sl.area());
    }
    #[cfg(feature = "overlays")]
    if let Some(cm) = item.borrow::<crate::components::context_menu::KitContextMenu>() {
        return (!cm.enabled()).then(|| cm.area());
    }
    #[cfg(feature = "feedback")]
    if let Some(badge) = item.borrow::<crate::components::badge::KitBadge>() {
        return (!badge.interactive || !badge.enabled).then(|| badge.area());
    }
    #[cfg(feature = "workbench")]
    if let Some(rec) = item.borrow::<crate::components::shortcut_recorder::KitShortcutRecorder>() {
        return (!rec.enabled()).then(|| rec.area());
    }
    #[cfg(feature = "workbench")]
    if let Some(sp) = item.borrow::<crate::components::split_pane::KitSplitPane>() {
        return (!sp.enabled()).then(|| sp.area());
    }
    #[cfg(feature = "data")]
    if let Some(vl) = item.borrow::<crate::components::virtual_list::KitVirtualList>() {
        return (!vl.enabled).then(|| vl.area());
    }
    #[cfg(feature = "data")]
    if let Some(tv) = item.borrow::<crate::components::tree_view::KitTreeView>() {
        return (!tv.enabled).then(|| tv.area());
    }
    #[cfg(feature = "data")]
    if let Some(dg) = item.borrow::<crate::components::data_grid::KitDataGrid>() {
        return (!dg.enabled).then(|| dg.area());
    }
    #[cfg(feature = "graph")]
    if let Some(cv) = item.borrow::<crate::components::canvas_viewport::KitCanvasViewport>() {
        return (!cv.enabled()).then(|| cv.area());
    }
    #[cfg(feature = "graph")]
    if let Some(ng) = item.borrow::<crate::components::node_graph::KitNodeGraph>() {
        return (!ng.enabled()).then(|| ng.area());
    }
    #[cfg(feature = "graph")]
    if let Some(mm) = item.borrow::<crate::components::mini_map::KitMiniMap>() {
        return (!mm.enabled()).then(|| mm.area());
    }
    #[cfg(feature = "pickers")]
    if let Some(dp) = item.borrow::<crate::components::date_picker::KitDatePicker>() {
        return (!dp.enabled()).then(|| dp.area());
    }
    #[cfg(feature = "pickers")]
    if let Some(tp) = item.borrow::<crate::components::time_picker::KitTimePicker>() {
        return (!tp.enabled()).then(|| tp.area());
    }
    #[cfg(feature = "pickers")]
    if let Some(cp) = item.borrow::<crate::components::color_picker::KitColorPicker>() {
        return (!cp.enabled()).then(|| cp.area());
    }
    #[cfg(feature = "pickers")]
    if let Some(ti) = item.borrow::<crate::components::tag_input::KitTagInput>() {
        return (!ti.enabled()).then(|| ti.area());
    }
    if let Some(field) = item.borrow::<KitField>() {
        return (!field.enabled()).then(|| field.input().area());
    }
    if let Some(cb) = item.borrow::<KitCheckBox>() {
        return (!cb.enabled()).then(|| cb.area());
    }
    if let Some(sw) = item.borrow::<KitSwitch>() {
        return (!sw.enabled()).then(|| sw.area());
    }
    if let Some(sel) = item.borrow::<KitSelect>() {
        return (!sel.enabled()).then(|| sel.area());
    }
    if let Some(button) = item.borrow::<Button>() {
        if (!button.enabled() || button.loading()) && is_kit(cx, item) {
            return Some(button.area());
        }
    }
    None
}

fn visit_widgets(cx: &Cx, mut visit: impl FnMut(&WidgetRef) -> bool) {
    let tree = cx.widget_tree();
    let mut work = vec![tree.widget(tree.root_uid())];
    let mut seen = HashSet::new();
    while let Some(widget) = work.pop() {
        let Some(uid) = widget.try_widget_uid() else {
            continue;
        };
        if !seen.insert(uid) {
            continue;
        }
        if !visit(&widget) {
            break;
        }
        widget.children(&mut |_, child| work.push(child));
    }
}

fn on_event(cx: &mut Cx, event: &Event) {
    // Restore any foreign-window `sweep_lock`s parked during a previous window's pointer event,
    // then scope `cx.sweep_lock` strictly to the target window's `DrawPassId` so an open menu or
    // modal in Window B never blocks pointer/scroll interaction in Window A (and vice versa).
    if !cx.get_global::<TabFilter>().parked_sweep_locks.is_empty() {
        let parked = std::mem::take(&mut cx.get_global::<TabFilter>().parked_sweep_locks);
        let mut active = Vec::new();
        while let Some(top) = cx.sweep_lock_area() {
            cx.sweep_unlock(top);
            active.push(top);
        }
        active.reverse();
        for area in parked {
            if area.is_valid(cx) && !active.contains(&area) {
                cx.sweep_lock(area);
            }
        }
        for area in active {
            cx.sweep_lock(area);
        }
    }
    let focus_win = match event {
        Event::WindowGotFocus(wid) => Some(*wid),
        Event::MouseDown(e) => Some(e.window_id),
        Event::TouchUpdate(e) => Some(e.window_id),
        _ => None,
    };
    if let Some(fp) = focus_win
        .filter(|&wid| cx.windows.is_valid(wid))
        .and_then(|wid| cx.windows[wid].main_pass_id)
    {
        cx.get_global::<TabFilter>().focused_window_pass = Some(fp);
    }

    let event_win = match event {
        Event::MouseDown(e) => Some(e.window_id),
        Event::MouseMove(e) => Some(e.window_id),
        Event::MouseUp(e) => Some(e.window_id),
        Event::MouseLeave(e) => Some(e.window_id),
        Event::TouchUpdate(e) => Some(e.window_id),
        Event::Scroll(e) => Some(e.window_id),
        _ => None,
    };
    if let Some(target_pass) = event_win
        .filter(|&wid| cx.windows.is_valid(wid))
        .and_then(|wid| cx.windows[wid].main_pass_id)
    {
        if cx.sweep_lock_area().is_some() {
            let mut all = Vec::new();
            while let Some(top) = cx.sweep_lock_area() {
                cx.sweep_unlock(top);
                all.push(top);
            }
            all.reverse();
            let mut foreign = Vec::new();
            for area in all {
                let lock_pass = crate::components::host::pass_id_for_area(cx, area);
                if lock_pass.is_some() && lock_pass != Some(target_pass) {
                    foreign.push(area);
                } else {
                    cx.sweep_lock(area);
                }
            }
            cx.get_global::<TabFilter>().parked_sweep_locks = foreign;
        }
    }

    // Event hooks run before dispatch. Restore on the next event, including
    // before another Tab or a redraw. Never keep a widget alive or write an
    // old area back into a re-recorded list.
    if !cx.get_global::<TabFilter>().masked.is_empty() {
        let slots = std::mem::take(&mut cx.get_global::<TabFilter>().masked);
        if let Some(nav) = cx.get_global_ref::<CxNavTreeRc>() {
            let mut tree = nav.0.borrow_mut();
            for (list, index, area) in slots {
                if !area.is_valid(cx) {
                    continue;
                }
                if let Some(NavItem::Stop(stop)) = tree[list].nav_list.get_mut(index) {
                    if stop.area.is_empty() {
                        stop.area = area;
                    }
                }
            }
        }
    }
    match event {
        Event::MouseDown(_) | Event::TouchUpdate(_) => {
            cx.get_global::<TabFilter>().keyboard_modality = false;
        }
        Event::KeyDown(key) => {
            #[cfg(any(feature = "workbench", feature = "graph", feature = "adaptive"))]
            {
                let focus = cx.key_focus();
                if focus.is_empty() {
                    cx.get_global::<TabFilter>().checked_focus = None;
                } else if cx.get_global::<TabFilter>().checked_focus.map(|(a, _)| a) != Some(focus)
                {
                    let is_ed = cx
                        .get_global_ref::<TabFilter>()
                        .is_some_and(|tf| tf.text_editor_areas.contains(&focus))
                        || crate::components::host::find_widget_by_area(cx, focus)
                            .upgrade()
                            .is_some_and(|w| classify_widget_is_text_editor(&w));
                    cx.get_global::<TabFilter>().checked_focus = Some((focus, is_ed));
                }
            }
            if !key.modifiers.control && !key.modifiers.logo {
                cx.get_global::<TabFilter>().keyboard_modality = true;
            }
            if key.key_code == KeyCode::Tab
                && !key.modifiers.control
                && !key.modifiers.logo
                && !key.modifiers.alt
            {
                mask_unavailable(cx);
            }
        }
        Event::Draw(_) => {
            let prev_areas = std::mem::take(&mut cx.get_global::<TabFilter>().text_editor_areas);
            let valid_areas: HashSet<Area> =
                prev_areas.into_iter().filter(|a| a.is_valid(cx)).collect();
            cx.get_global::<TabFilter>().text_editor_areas = valid_areas;
            cx.get_global::<TabFilter>().checked_focus = None;
            release_disabled_focus(cx);
        }
        _ => {}
    }
}

// Makepad dispatches KeyFocus internally without firing event_hooks.
// Check the committed focus before drawing, caching a weak reference: if
// its area changes after a redraw it can still be recognized cheaply.
fn release_disabled_focus(cx: &mut Cx) {
    let focus = cx.key_focus();
    if focus.is_empty() || focus != cx.next_key_focus() {
        return;
    }
    let cached = cx.get_global::<TabFilter>().focused.upgrade();
    let item = if let Some(item) = cached.filter(|item| item.area() == focus) {
        item
    } else {
        let mut focused = None;
        // Cache other controls too. A focused input should not cause
        // a walk of the entire hierarchy on every animation frame.
        visit_widgets(cx, |item| {
            if item.area() != focus {
                return true;
            }
            focused = Some(item.clone());
            false
        });
        let Some(item) = focused else { return };
        cx.get_global::<TabFilter>().focused = item.downgrade();
        item
    };
    if unavailable_kit_area(cx, &item).is_some() {
        cx.set_key_focus(Area::Empty);
    }
}

fn mask_unavailable(cx: &mut Cx) {
    let Some(nav) = cx.get_global_ref::<CxNavTreeRc>().cloned() else {
        return;
    };
    let mut disabled = HashMap::<DrawListId, HashSet<Area>>::new();
    visit_widgets(cx, |item| {
        if let Some(area) = unavailable_kit_area(cx, item) {
            if let Some(list) = area.draw_list_id().filter(|_| area.is_valid(cx)) {
                disabled.entry(list).or_default().insert(area);
            }
        }
        #[cfg(feature = "forms")]
        if let Some(cb) = item.borrow::<crate::components::combo_box::KitComboBox>() {
            for aux in [cb.toggle_button_area(), cb.clear_button_area()] {
                if let Some(list) = aux.draw_list_id().filter(|_| aux.is_valid(cx)) {
                    disabled.entry(list).or_default().insert(aux);
                }
            }
        }
        true
    });
    let mut tree = nav.0.borrow_mut();
    let mut masked = Vec::new();
    for (list, areas) in disabled {
        for (index, item) in tree[list].nav_list.iter_mut().enumerate() {
            if let NavItem::Stop(stop) = item {
                // Keep the current position as the traversal origin if a Tab
                // arrives before a pending disable has been painted.
                if areas.contains(&stop.area) && !cx.has_key_focus(stop.area) {
                    masked.push((list, index, stop.area));
                    stop.area = Area::Empty;
                }
            }
        }
    }
    cx.get_global::<TabFilter>().masked = masked;
}
