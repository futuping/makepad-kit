//! Top-left live sidebar component filter, `/` & `⌘K` global documentation search modal,
//! `ArrowUp`/`ArrowDown` keyboard result navigation, and 5-tier relevance ranking.

use super::{
    catalog::{PageId, TopSection, PAGES},
    widgets::WebNavButtonWidgetRefExt,
    PortalState,
};
use makepad_kit::prelude::*;

pub(crate) const CMD_SEARCH_SLOTS: usize = 12;

impl PortalState {
    pub(crate) fn hide_unbuilt_feature_widgets(cx: &mut Cx, ui: &WidgetRef) {
        let _ = (&mut *cx, ui);
        #[cfg(not(feature = "forms"))]
        for (nav_id, page_id) in [
            (ids!(nav_accordion), ids!(page_accordion)),
            (ids!(nav_collapsible), ids!(page_collapsible)),
            (ids!(nav_combobox), ids!(page_combobox)),
            (ids!(nav_form), ids!(page_form)),
            (ids!(nav_input_group), ids!(page_input_group)),
            (ids!(nav_input_otp), ids!(page_input_otp)),
            (ids!(nav_native_select), ids!(page_native_select)),
            (ids!(nav_number_input), ids!(page_number_input)),
            (ids!(nav_password_input), ids!(page_password_input)),
            (ids!(nav_questionnaire), ids!(page_questionnaire)),
            (ids!(nav_radio_group), ids!(page_radio_group)),
            (ids!(nav_search_input), ids!(page_search_input)),
            (ids!(nav_slider), ids!(page_slider)),
            (ids!(nav_textarea), ids!(page_textarea)),
            (ids!(nav_toggle), ids!(page_toggle)),
            (ids!(nav_toggle_group), ids!(page_toggle_group)),
        ] {
            ui.web_nav_button(cx, nav_id).set_visible(cx, false);
            ui.view(cx, page_id).set_visible(cx, false);
        }
        #[cfg(not(all(feature = "forms", feature = "overlays", feature = "feedback")))]
        {
            ui.web_nav_button(cx, ids!(nav_create_project))
                .set_visible(cx, false);
            ui.view(cx, ids!(page_create_project))
                .set_visible(cx, false);
        }
        #[cfg(not(all(
            feature = "forms",
            feature = "overlays",
            feature = "feedback",
            feature = "workbench",
            feature = "data",
            feature = "dock"
        )))]
        {
            ui.web_nav_button(cx, ids!(nav_data_workbench))
                .set_visible(cx, false);
            ui.view(cx, ids!(page_data_workbench))
                .set_visible(cx, false);
        }
        #[cfg(not(all(
            feature = "forms",
            feature = "feedback",
            feature = "workbench",
            feature = "graph",
            feature = "inspector",
            feature = "rich-text"
        )))]
        {
            ui.web_nav_button(cx, ids!(nav_graph_studio))
                .set_visible(cx, false);
            ui.view(cx, ids!(page_graph_studio)).set_visible(cx, false);
        }
        #[cfg(not(all(
            feature = "forms",
            feature = "feedback",
            feature = "adaptive",
            feature = "pickers",
            feature = "dropzone"
        )))]
        {
            ui.web_nav_button(cx, ids!(nav_adaptive_workspace))
                .set_visible(cx, false);
            ui.view(cx, ids!(page_adaptive_workspace))
                .set_visible(cx, false);
        }
        #[cfg(not(feature = "overlays"))]
        for (nav_id, page_id) in [
            (ids!(nav_alert_dialog), ids!(page_alert_dialog)),
            (ids!(nav_context_menu), ids!(page_context_menu)),
            (ids!(nav_dropdown_menu), ids!(page_dropdown_menu)),
            (ids!(nav_hover_card), ids!(page_hover_card)),
            (ids!(nav_popover), ids!(page_popover)),
        ] {
            ui.web_nav_button(cx, nav_id).set_visible(cx, false);
            ui.view(cx, page_id).set_visible(cx, false);
        }
        #[cfg(not(feature = "feedback"))]
        for (nav_id, page_id) in [
            (ids!(nav_alert), ids!(page_alert)),
            (ids!(nav_avatar), ids!(page_avatar)),
            (ids!(nav_badge), ids!(page_badge)),
            (ids!(nav_empty_state), ids!(page_empty_state)),
            (ids!(nav_progress), ids!(page_progress)),
            (ids!(nav_skeleton), ids!(page_skeleton)),
            (ids!(nav_spinner), ids!(page_spinner)),
            (ids!(nav_toast), ids!(page_toast)),
        ] {
            ui.web_nav_button(cx, nav_id).set_visible(cx, false);
            ui.view(cx, page_id).set_visible(cx, false);
        }
        #[cfg(not(feature = "dropzone"))]
        for (nav_id, page_id) in [
            (ids!(nav_attachment), ids!(page_attachment)),
            (ids!(nav_file_drop), ids!(page_file_drop)),
        ] {
            ui.web_nav_button(cx, nav_id).set_visible(cx, false);
            ui.view(cx, page_id).set_visible(cx, false);
        }
        #[cfg(not(feature = "workbench"))]
        for (nav_id, page_id) in [
            (ids!(nav_breadcrumb), ids!(page_breadcrumb)),
            (ids!(nav_command_palette), ids!(page_command_palette)),
            (ids!(nav_inline_rename), ids!(page_inline_rename)),
            (ids!(nav_menubar), ids!(page_menubar)),
            (ids!(nav_navigation_menu), ids!(page_navigation_menu)),
            (ids!(nav_shortcut_recorder), ids!(page_shortcut_recorder)),
            (ids!(nav_sidebar), ids!(page_sidebar)),
            (ids!(nav_split_pane), ids!(page_split_pane)),
            (ids!(nav_tabs), ids!(page_tabs)),
            (ids!(nav_toolbar), ids!(page_toolbar)),
        ] {
            ui.web_nav_button(cx, nav_id).set_visible(cx, false);
            ui.view(cx, page_id).set_visible(cx, false);
        }
        #[cfg(not(feature = "data"))]
        for (nav_id, page_id) in [
            (ids!(nav_chart), ids!(page_chart)),
            (ids!(nav_data_grid), ids!(page_data_grid)),
            (ids!(nav_pagination), ids!(page_pagination)),
            (ids!(nav_table), ids!(page_table)),
            (ids!(nav_tree_view), ids!(page_tree_view)),
            (ids!(nav_virtual_list), ids!(page_virtual_list)),
        ] {
            ui.web_nav_button(cx, nav_id).set_visible(cx, false);
            ui.view(cx, page_id).set_visible(cx, false);
        }
        #[cfg(not(feature = "dock"))]
        {
            ui.web_nav_button(cx, ids!(nav_dock_layout))
                .set_visible(cx, false);
            ui.view(cx, ids!(page_dock_layout)).set_visible(cx, false);
        }
        #[cfg(not(feature = "adaptive"))]
        for (nav_id, page_id) in [
            (ids!(nav_carousel), ids!(page_carousel)),
            (ids!(nav_drawer), ids!(page_drawer)),
            (ids!(nav_navigation_stack), ids!(page_navigation_stack)),
            (ids!(nav_sheet), ids!(page_sheet)),
        ] {
            ui.web_nav_button(cx, nav_id).set_visible(cx, false);
            ui.view(cx, page_id).set_visible(cx, false);
        }
        #[cfg(not(feature = "pickers"))]
        for (nav_id, page_id) in [
            (ids!(nav_calendar), ids!(page_calendar)),
            (ids!(nav_color_picker), ids!(page_color_picker)),
            (ids!(nav_date_picker), ids!(page_date_picker)),
            (ids!(nav_tag_input), ids!(page_tag_input)),
            (ids!(nav_time_picker), ids!(page_time_picker)),
        ] {
            ui.web_nav_button(cx, nav_id).set_visible(cx, false);
            ui.view(cx, page_id).set_visible(cx, false);
        }
        #[cfg(not(feature = "graph"))]
        for (nav_id, page_id) in [
            (ids!(nav_canvas_viewport), ids!(page_canvas_viewport)),
            (ids!(nav_graph_controls), ids!(page_graph_controls)),
            (ids!(nav_mini_map), ids!(page_mini_map)),
            (ids!(nav_node_graph), ids!(page_node_graph)),
        ] {
            ui.web_nav_button(cx, nav_id).set_visible(cx, false);
            ui.view(cx, page_id).set_visible(cx, false);
        }
        #[cfg(not(feature = "inspector"))]
        for (nav_id, page_id) in [
            (ids!(nav_inspector_panel), ids!(page_inspector_panel)),
            (ids!(nav_property_grid), ids!(page_property_grid)),
        ] {
            ui.web_nav_button(cx, nav_id).set_visible(cx, false);
            ui.view(cx, page_id).set_visible(cx, false);
        }
        #[cfg(not(feature = "rich-text"))]
        for (nav_id, page_id) in [
            (ids!(nav_bubble), ids!(page_bubble)),
            (ids!(nav_markdown_view), ids!(page_markdown_view)),
            (ids!(nav_marker), ids!(page_marker)),
            (ids!(nav_message), ids!(page_message)),
            (ids!(nav_message_scroller), ids!(page_message_scroller)),
            (ids!(nav_trace), ids!(page_trace)),
        ] {
            ui.web_nav_button(cx, nav_id).set_visible(cx, false);
            ui.view(cx, page_id).set_visible(cx, false);
        }
    }

    pub(crate) fn cmd_result_slot_id(idx: usize) -> &'static [LiveId] {
        match idx {
            0 => ids!(cmd_res_0),
            1 => ids!(cmd_res_1),
            2 => ids!(cmd_res_2),
            3 => ids!(cmd_res_3),
            4 => ids!(cmd_res_4),
            5 => ids!(cmd_res_5),
            6 => ids!(cmd_res_6),
            7 => ids!(cmd_res_7),
            8 => ids!(cmd_res_8),
            9 => ids!(cmd_res_9),
            10 => ids!(cmd_res_10),
            _ => ids!(cmd_res_11),
        }
    }

    pub(crate) fn reset_portal_search_box(cx: &mut Cx, ui: &WidgetRef, id: &[LiveId]) {
        #[cfg(feature = "forms")]
        ui.kit_search_input(cx, id).set_text_reset(cx, "");
        #[cfg(not(feature = "forms"))]
        ui.kit_text_input(cx, id).set_text_reset(cx, "");
    }

    pub(crate) fn focus_portal_search_box(cx: &mut Cx, ui: &WidgetRef, id: &[LiveId]) {
        #[cfg(feature = "forms")]
        ui.kit_search_input(cx, id).focus(cx);
        #[cfg(not(feature = "forms"))]
        ui.kit_text_input(cx, id).focus(cx);
    }

    pub(crate) fn poll_portal_search_box(
        cx: &mut Cx,
        scope: &WidgetRef,
        id: &[LiveId],
        actions: &Actions,
    ) -> (Option<String>, bool) {
        #[cfg(feature = "forms")]
        {
            let srch = scope.kit_search_input(cx, id);
            if srch.cleared(actions).is_some() {
                return (Some(String::new()), false);
            }
            if let Some((_, q)) = srch.submitted(actions) {
                return (Some(q), true);
            }
            if let Some((_, q)) = srch.queried(actions) {
                return (Some(q), false);
            }
            if let Some(q) = srch.draft_changed(actions) {
                if !srch.is_composing() {
                    return (Some(q), false);
                }
            }
            (None, false)
        }
        #[cfg(not(feature = "forms"))]
        {
            let inp = scope.kit_text_input(cx, id);
            if let Some((q, _)) = inp.returned(actions) {
                return (Some(q), true);
            }
            if let Some(q) = inp.changed(actions) {
                return (Some(q), false);
            }
            (None, false)
        }
    }

    /// Filters the left navigation sidebar in real time from `self.sidebar_filter_query`,
    /// hiding empty section headings/spacers and revealing an empty-state reset prompt when 0 match.
    pub(crate) fn apply_sidebar_filter(&mut self, cx: &mut Cx, ui: &WidgetRef) {
        Self::hide_unbuilt_feature_widgets(cx, ui);
        let q = self.sidebar_filter_query.trim();
        let active = self.active_page();
        let sidebar = ui.widget(cx, ids!(left_sidebar));

        let matched_set: Option<Vec<PageId>> = (!q.is_empty()).then(|| rank_search_pages(q));
        self.sidebar_matches = matched_set.clone().unwrap_or_else(|| PageId::ALL.to_vec());

        let mut docs_vis = 0usize;
        let mut blocks_vis = 0usize;
        let mut comps_vis = 0usize;

        for page in PAGES {
            let show = matched_set
                .as_ref()
                .is_none_or(|list| list.contains(&page.id));
            let btn = sidebar.web_nav_button(cx, page.sidebar_id);
            btn.set_visible(cx, show);
            btn.set_active(cx, page.id == active);
            if show {
                match page.section {
                    TopSection::Docs => docs_vis += 1,
                    TopSection::Blocks => blocks_vis += 1,
                    TopSection::Components => comps_vis += 1,
                }
            }
        }

        sidebar
            .view(cx, ids!(sidebar_sec_docs))
            .set_visible(cx, docs_vis > 0);
        sidebar
            .view(cx, ids!(sidebar_sec_blocks))
            .set_visible(cx, blocks_vis > 0);
        sidebar
            .view(cx, ids!(sidebar_sec_components))
            .set_visible(cx, comps_vis > 0);

        let total_vis = docs_vis + blocks_vis + comps_vis;
        sidebar
            .view(cx, ids!(sidebar_filter_empty))
            .set_visible(cx, total_vis == 0);
        if !q.is_empty() {
            sidebar
                .view(cx, ids!(left_sidebar_scroll))
                .set_scroll_pos(cx, dvec2(0.0, 0.0));
        }
    }

    pub(crate) fn clear_sidebar_filter(&mut self, cx: &mut Cx, ui: &WidgetRef) {
        self.sidebar_filter_query.clear();
        Self::reset_portal_search_box(cx, ui, ids!(sidebar_filter_input));
        self.apply_sidebar_filter(cx, ui);
    }

    pub(crate) fn update_search_results(&mut self, cx: &mut Cx, ui: &WidgetRef, query: &str) {
        self.search_matches = rank_search_pages(query);
        self.search_selected_index = 0;
        self.sync_command_search_slots(cx, ui, query);
    }

    pub(crate) fn step_command_search_highlight(
        &mut self,
        cx: &mut Cx,
        ui: &WidgetRef,
        delta: isize,
    ) {
        let count = self.search_matches.len().min(CMD_SEARCH_SLOTS);
        if count == 0 {
            return;
        }
        let next =
            (self.search_selected_index as isize + delta).rem_euclid(count as isize) as usize;
        if next != self.search_selected_index {
            self.search_selected_index = next;
            let dlg = ui.widget(cx, ids!(cmd_search_dialog));
            for slot_i in 0..CMD_SEARCH_SLOTS {
                dlg.web_nav_button(cx, Self::cmd_result_slot_id(slot_i))
                    .set_active(cx, slot_i == self.search_selected_index);
            }
            let row_h = 32.0;
            let target_y = ((next as f64) * row_h - 96.0).max(0.0);
            dlg.view(cx, ids!(cmd_results_scroll))
                .set_scroll_pos(cx, dvec2(0.0, target_y));
        }
    }

    fn sync_command_search_slots(&self, cx: &mut Cx, ui: &WidgetRef, query: &str) {
        let dlg = ui.widget(cx, ids!(cmd_search_dialog));
        let total = self.search_matches.len();
        let status = if query.trim().is_empty() {
            format!("{total} pages · ↑↓ navigate · ↵ open")
        } else if total == 0 {
            "0 matches · Try another component name or keyword".to_owned()
        } else {
            format!("{total} matches · ↑↓ navigate · ↵ open")
        };
        dlg.label(cx, ids!(cmd_search_count)).set_text(cx, &status);
        dlg.widget(cx, ids!(cmd_search_empty))
            .set_visible(cx, total == 0);

        for slot_i in 0..CMD_SEARCH_SLOTS {
            let btn = dlg.web_nav_button(cx, Self::cmd_result_slot_id(slot_i));
            if let Some(&pid) = self.search_matches.get(slot_i) {
                let m = pid.meta();
                let group = match m.section {
                    TopSection::Docs => "Docs",
                    TopSection::Components => "Components",
                    TopSection::Blocks => "Blocks",
                };
                btn.set_visible(cx, true);
                btn.set_active(cx, slot_i == self.search_selected_index);
                btn.set_text(cx, &format!("{}  ·  {}", m.title, group));
            } else {
                btn.set_visible(cx, false);
            }
        }
        dlg.view(cx, ids!(cmd_results_scroll))
            .set_scroll_pos(cx, dvec2(0.0, 0.0));
    }

    pub(crate) fn open_command_search(&mut self, cx: &mut Cx, ui: &WidgetRef) {
        self.close_active_page_overlays(cx, ui);
        Self::reset_portal_search_box(cx, ui, ids!(cmd_search_input));
        self.update_search_results(cx, ui, "");
        ui.kit_dialog(cx, ids!(cmd_search_dialog)).open(cx);
        Self::focus_portal_search_box(cx, ui, ids!(cmd_search_input));
    }

    pub(crate) fn handle_search_key_event(
        &mut self,
        cx: &mut Cx,
        ui: &WidgetRef,
        ke: &KeyEvent,
        blocked_by_recorder: bool,
    ) -> bool {
        if ui.kit_dialog(cx, ids!(cmd_search_dialog)).is_open() {
            match ke.key_code {
                KeyCode::ArrowDown => {
                    self.step_command_search_highlight(cx, ui, 1);
                    return true;
                }
                KeyCode::ArrowUp => {
                    self.step_command_search_highlight(cx, ui, -1);
                    return true;
                }
                _ => return false,
            }
        }

        if blocked_by_recorder || ke.is_repeat {
            return false;
        }
        if ke.key_code == KeyCode::KeyK && (ke.modifiers.logo || ke.modifiers.control) {
            self.open_command_search(cx, ui);
            return true;
        }
        // Quick `/` shortcut (matching ui.shadcn.com & GitHub) when no text editor is focused:
        if ke.key_code == KeyCode::Slash
            && !ke.modifiers.logo
            && !ke.modifiers.control
            && !ke.modifiers.alt
            && !ke.modifiers.shift
            && !Self::any_text_editor_focused(cx)
        {
            if ui.view(cx, ids!(left_sidebar)).visible() {
                Self::focus_portal_search_box(cx, ui, ids!(sidebar_filter_input));
            } else {
                self.open_command_search(cx, ui);
            }
            return true;
        }
        false
    }

    pub(crate) fn any_text_editor_focused(cx: &Cx) -> bool {
        #[cfg(feature = "workbench")]
        {
            is_text_editor_focused(cx)
        }
        #[cfg(not(feature = "workbench"))]
        {
            !cx.key_focus().is_empty()
        }
    }
}

pub(crate) fn rank_search_pages(query: &str) -> Vec<PageId> {
    let q = query.trim().to_ascii_lowercase();
    if q.is_empty() {
        return PAGES.iter().map(|p| p.id).collect();
    }
    let q_compact: String = q.chars().filter(|c| c.is_ascii_alphanumeric()).collect();
    let direct_slug_hit = PageId::from_slug(&q);

    let mut scored: Vec<(u8, u8, usize, PageId)> = Vec::new();
    for (idx, page) in PAGES.iter().enumerate() {
        let title_lower = page.title.to_ascii_lowercase();
        let title_compact: String = title_lower
            .chars()
            .filter(|c| c.is_ascii_alphanumeric())
            .collect();
        let slug_compact: String = page
            .slug
            .chars()
            .filter(|c| c.is_ascii_alphanumeric())
            .collect();
        let kit_compact = format!("kit{title_compact}");
        let section_rank = match page.section {
            TopSection::Components => 0,
            TopSection::Blocks => 1,
            TopSection::Docs => 2,
        };

        let tier = if direct_slug_hit == Some(page.id)
            || title_lower == q
            || page.slug == q
            || page.default_case_id == q
            || (!q_compact.is_empty()
                && (title_compact == q_compact
                    || slug_compact == q_compact
                    || (page.section == TopSection::Components && kit_compact == q_compact)))
        {
            Some(0)
        } else if title_lower.starts_with(&q)
            || page.slug.starts_with(&q)
            || (!q_compact.is_empty()
                && (title_compact.starts_with(&q_compact)
                    || (page.section == TopSection::Components
                        && kit_compact.starts_with(&q_compact))))
        {
            Some(1)
        } else if title_lower.contains(&q)
            || page.slug.contains(&q)
            || page.default_case_id.contains(&q)
            || (!q_compact.is_empty() && title_compact.contains(&q_compact))
        {
            Some(2)
        } else if page.keywords.to_ascii_lowercase().contains(&q) {
            Some(3)
        } else if page.lead.to_ascii_lowercase().contains(&q) {
            Some(4)
        } else {
            None
        };

        if let Some(t) = tier {
            scored.push((t, section_rank, idx, page.id));
        }
    }
    scored.sort_by_key(|&(t, sr, idx, _)| (t, sr, idx));
    scored.into_iter().map(|(_, _, _, id)| id).collect()
}
