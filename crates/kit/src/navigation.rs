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
    focused: WidgetWeakRef,
    button_templates: HashSet<(usize, ScriptObject)>,
    keyboard_modality: bool,
}

impl Default for TabFilter {
    fn default() -> Self {
        Self {
            masked: Vec::new(),
            focused: WidgetWeakRef::default(),
            button_templates: HashSet::new(),
            keyboard_modality: true,
        }
    }
}

pub(crate) fn is_keyboard_modality(cx: &Cx) -> bool {
    cx.get_global_ref::<TabFilter>()
        .is_none_or(|tf| tf.keyboard_modality)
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
            }
            #[cfg(not(feature = "feedback"))]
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
            }
            #[cfg(not(feature = "workbench"))]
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
        Event::Draw(_) => release_disabled_focus(cx),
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
