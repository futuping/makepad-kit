//! `ui.shadcn.com`-faithful Makepad WebAssembly / WebGL2 documentation & component portal.
pub use makepad_kit::makepad_widgets;
use makepad_kit::prelude::*;

pub mod catalog;
mod pages_a;
mod pages_adaptive;
mod pages_adaptive_workspace;
mod pages_b;
mod pages_blocks;
mod pages_content_input;
mod pages_data;
mod pages_dock;
mod pages_feedback;
mod pages_forms;
mod pages_graph;
mod pages_graph_studio;
mod pages_inspector;
mod pages_overlays;
mod pages_pickers;
mod pages_workbench;
mod pages_workbench_block;
pub mod theme;
pub mod widgets;

use catalog::{
    install_cargo_snippet_for, with_line_numbers, PageId, TopSection, INSTALL_NIX_SNIPPET, PAGES,
};
use widgets::WebNavButtonWidgetRefExt;

script_mod! {
    use mod.prelude.widgets.*
    use mod.widgets.*
    use mod.kit.*
    use mod.web.*
    use mod.web_ui.*
    use mod.web_pages.*
    let wp = mod.web_palette

    mod.web_root = {}
    mod.web_root.PortalUi = Root{
        main_window := Window{
            window.title: "Makepad Kit — shadcn/ui Base Components for Rust & WebGL2"
            window.inner_size: vec2(1380, 880)
            pass.clear_color: wp.surface
            body +: {
                flow: Down

                // Sticky Top Site Header (`height: 58`, matching ui.shadcn.com)
                FlowView{
                    width: Fill height: 58
                    flow: Right align: Align{y: 0.5}
                    padding: Inset{left: 24 right: 24 top: 0 bottom: 0}
                    spacing: 4

                    mobile_menu_btn := KitButtonOutline{
                        visible: false
                        height: 30
                        draw_bg.border_radius: 8.0
                        text: "Menu"
                    }

                    // Brand cluster (`// makepad/kit v0.1`)
                    View{
                        width: Fit height: 32 flow: Right align: Align{y: 0.5}
                        padding: Inset{left: 4 right: 10} spacing: 8
                        BrandMark{}
                        Label{
                            padding: 0
                            text: "makepad/kit"
                            draw_text +: {
                                color: wp.foreground
                                text_style: mod.kit.semibold{ font_size: 11.0 }
                            }
                        }
                        SecondaryPill{
                            height: 20
                            padding: Inset{left: 7 right: 7}
                            header_version_pill := KitLabelCaption{ text: "v0.5" }
                        }
                    }

                    top_nav_cluster := FlowView{
                        width: Fit height: 32 flow: Right align: Align{y: 0.5} spacing: 4
                        top_nav_docs := TopNavItem{ text: "Docs" }
                        top_nav_components := TopNavItem{ text: "Components" active: true }
                        top_nav_blocks := TopNavItem{ text: "Blocks" }
                    }

                    View{ width: Fill height: 1 }

                    // Search documentation... `⌘K` trigger pill
                    search_pill := RoundedView{
                        width: 242 height: 32
                        clip_x: false clip_y: false
                        flow: Right align: Align{y: 0.5}
                        padding: Inset{left: 10 right: 6 top: 0 bottom: 0}
                        spacing: 6
                        draw_bg +: {
                            color_dither: 0.0
                            color: wp.search_bg
                            border_color: wp.search_border
                            border_size: 1.0
                            border_radius: 10.0
                        }
                        KitIconSm{ draw_icon.svg: mod.kit.icons.search }
                        search_trigger_btn := SidebarItem{
                            width: Fill
                            height: 28
                            padding: Inset{left: 2 right: 4}
                            muted_when_inactive: true
                            a11y_name: "Search documentation"
                            text: "Search documentation..."
                            draw_bg +: { bg_hover: uniform(#0000) }
                            draw_text +: { text_style: mod.kit.medium{ font_size: 9.75 } }
                        }
                        RoundedView{
                            width: Fit height: 20
                            align: Center
                            padding: Inset{left: 6 right: 6}
                            draw_bg +: {
                                color: wp.keycap_bg
                                border_color: wp.border
                                border_size: 1.0
                                border_radius: 5.0
                            }
                            KitLabelCaption{ text: "⌘K" }
                        }
                    }

                    header_extra_a := FlowView{
                        width: Fit height: 32 flow: Right align: Align{y: 0.5} spacing: 4
                        View{ width: 6 height: 1 }
                        SolidView{ width: 1 height: 16 draw_bg.color: wp.border }
                        View{ width: 4 height: 1 }

                        repo_copy_btn := KitButtonGhost{
                            height: 30
                            draw_bg.border_radius: 8.0
                            text: "GitHub"
                        }

                        SolidView{ width: 1 height: 16 draw_bg.color: wp.border }
                        View{ width: 2 height: 1 }
                    }

                    theme_toggle_btn := ThemeToggleBtn{}

                    header_extra_b := FlowView{
                        width: Fit height: 32 flow: Right align: Align{y: 0.5} spacing: 4
                        View{ width: 4 height: 1 }
                        cta_blocks_btn := KitButtonSm{
                            text: "+ Blocks"
                        }
                    }
                }

                SolidView{ width: Fill height: 1 draw_bg.color: wp.subtle_border }

                // Three-Column shadcn/ui Documentation Shell
                View{
                    width: Fill height: Fill flow: Right

                    // Column 1: Left Navigation Sidebar (`236px`)
                    left_sidebar := View{
                        width: 236 height: Fill flow: Right
                        ScrollYView{
                            width: 235 height: Fill flow: Down
                            padding: Inset{top: 22 bottom: 36 left: 16 right: 14}
                            spacing: 2

                            SidebarSectionLabel{ text: "Getting Started" }
                            View{ height: 4 width: Fill }
                            nav_intro := SidebarItem{ text: "Introduction" }
                            nav_install := SidebarItem{ text: "Installation" }

                            View{ height: 14 width: Fill }
                            SidebarSectionLabel{ text: "Blocks" }
                            View{ height: 4 width: Fill }
                            nav_settings := SidebarItem{ text: "Workspace Settings" }
                            nav_create_project := SidebarItem{ text: "Create Project" }
                            nav_data_workbench := SidebarItem{ text: "Data Workbench" }
                            nav_graph_studio := SidebarItem{ text: "Graph Studio" }
                            nav_adaptive_workspace := SidebarItem{ text: "Adaptive Workspace" }

                            View{ height: 18 width: Fill }
                            SidebarSectionLabel{ text: "Components" }
                            View{ height: 4 width: Fill }
                            nav_alert := SidebarItem{ text: "Alert" }
                            nav_badge := SidebarItem{ text: "Badge" }
                            nav_breadcrumb := SidebarItem{ text: "Breadcrumb" }
                            nav_button := SidebarItem{ text: "Button" active: true }
                            nav_canvas_viewport := SidebarItem{ text: "Canvas Viewport" }
                            nav_checkbox := SidebarItem{ text: "Checkbox" }
                            nav_color_picker := SidebarItem{ text: "Color Picker" }
                            nav_combobox := SidebarItem{ text: "Combobox" }
                            nav_command_palette := SidebarItem{ text: "Command Palette" }
                            nav_context_menu := SidebarItem{ text: "Context Menu" }
                            nav_data_grid := SidebarItem{ text: "Data Grid" }
                            nav_date_picker := SidebarItem{ text: "Date Picker" }
                            nav_dialog := SidebarItem{ text: "Dialog" }
                            nav_divider := SidebarItem{ text: "Divider" }
                            nav_dock_layout := SidebarItem{ text: "Dock Layout" }
                            nav_drawer := SidebarItem{ text: "Drawer" }
                            nav_empty_state := SidebarItem{ text: "Empty State" }
                            nav_field := SidebarItem{ text: "Field" }
                            nav_file_drop := SidebarItem{ text: "File Drop" }
                            nav_form := SidebarItem{ text: "Form" }
                            nav_graph_controls := SidebarItem{ text: "Graph Controls" }
                            nav_icon := SidebarItem{ text: "Icon" }
                            nav_icon_button := SidebarItem{ text: "Icon Button" }
                            nav_inline_rename := SidebarItem{ text: "Inline Rename" }
                            nav_input := SidebarItem{ text: "Input" }
                            nav_inspector_panel := SidebarItem{ text: "Inspector Panel" }
                            nav_markdown_view := SidebarItem{ text: "Markdown View" }
                            nav_mini_map := SidebarItem{ text: "Mini Map" }
                            nav_navigation_stack := SidebarItem{ text: "Navigation Stack" }
                            nav_node_graph := SidebarItem{ text: "Node Graph" }
                            nav_number_input := SidebarItem{ text: "Number Input" }
                            nav_pagination := SidebarItem{ text: "Pagination" }
                            nav_password_input := SidebarItem{ text: "Password Input" }
                            nav_radio_group := SidebarItem{ text: "Radio Group" }
                            nav_search_input := SidebarItem{ text: "Search Input" }
                            nav_shortcut_recorder := SidebarItem{ text: "Shortcut Recorder" }
                            nav_sidebar := SidebarItem{ text: "Sidebar" }
                            nav_skeleton := SidebarItem{ text: "Skeleton" }
                            nav_slider := SidebarItem{ text: "Slider" }
                            nav_split_pane := SidebarItem{ text: "Split Pane" }
                            nav_textarea := SidebarItem{ text: "Textarea" }
                            nav_label := SidebarItem{ text: "Label" }
                            nav_popover := SidebarItem{ text: "Popover" }
                            nav_progress := SidebarItem{ text: "Progress" }
                            nav_property_grid := SidebarItem{ text: "Property Grid" }
                            nav_select := SidebarItem{ text: "Select" }
                            nav_switch := SidebarItem{ text: "Switch" }
                            nav_table := SidebarItem{ text: "Table" }
                            nav_tabs := SidebarItem{ text: "Tabs" }
                            nav_tag_input := SidebarItem{ text: "Tag Input" }
                            nav_time_picker := SidebarItem{ text: "Time Picker" }
                            nav_toast := SidebarItem{ text: "Toast" }
                            nav_toolbar := SidebarItem{ text: "Toolbar" }
                            nav_tooltip := SidebarItem{ text: "Tooltip" }
                            nav_tree_view := SidebarItem{ text: "Tree View" }
                            nav_virtual_list := SidebarItem{ text: "Virtual List" }
                        }
                        SolidView{ width: 1 height: Fill draw_bg.color: wp.subtle_border }
                    }

                    // Column 2: Center Main Documentation Scroll
                    center_scroll := ScrollYView{
                        width: Fill height: Fill flow: Down
                        align: Align{x: 0.5}
                        padding: Inset{top: 36 bottom: 56 left: 28 right: 28}

                        center_column := FlowView{
                            width: 704 height: Fit flow: Down

                            // H1 + Copy DSL + Previous / Next Arrows (wraps cleanly on 320px/390px)
                            FlowView{
                                width: Fill height: Fit flow: Right{ wrap: true } align: Align{y: 0.5}
                                spacing: 6
                                page_h1 := H1{ text: "Button" }
                                View{ width: Fill height: 1 }
                                copy_page_btn := KitButtonSecondary{
                                    height: 28
                                    draw_bg.border_radius: 8.0
                                    text: "Copy DSL"
                                }
                                prev_page_btn := KitButtonSecondary{
                                    width: 28
                                    height: 28
                                    padding: 0
                                    draw_bg.border_radius: 8.0
                                    a11y_name: "Previous page"
                                    text: "←"
                                }
                                next_page_btn := KitButtonSecondary{
                                    width: 28
                                    height: 28
                                    padding: 0
                                    draw_bg.border_radius: 8.0
                                    a11y_name: "Next page"
                                    text: "→"
                                }
                            }

                            View{ height: 8 width: Fill }
                            page_lead := Lead{
                                text: "Displays a button or a component that looks like a button."
                            }
                            View{ height: 18 width: Fill }

                            // Underline Spec Tabs (`Makepad Base` · `Rust API` · `Tokens & A11y`)
                            FlowView{
                                width: Fill height: 34 flow: Right align: Align{y: 0.5}
                                spacing: 20
                                subtab_preview := UnderlineTab{ text: "Makepad Base" active: true }
                                subtab_rust := UnderlineTab{ text: "Rust API" }
                                subtab_specs := UnderlineTab{ text: "Tokens & A11y" }
                                View{ width: Fill height: 1 }
                                live_event_pill := KitLabelCaption{ text: "Interactive · WebGL2" }
                            }
                            SolidView{ width: Fill height: 1 draw_bg.color: wp.subtle_border }
                            View{ height: 22 width: Fill }

                            // Optional Rust API / Tokens Inspector Card when subtab != Preview
                            subtab_callout := CodeBox{
                                visible: false
                                CodeNums{ text: " 1\n 2\n 3" }
                                subtab_callout_text := CodeBody{ text: "" }
                            }
                            subtab_spacer := View{ visible: false height: 18 width: Fill }

                            // Mounted Documentation & Component Pages (only active one is visible)
                            page_intro := IntroPage{ visible: false }
                            page_install := InstallPage{ visible: false }
                            page_settings := SettingsPage{ visible: false }
                            page_create_project := CreateProjectPage{ visible: false }
                            page_data_workbench := DataWorkbenchPage{ visible: false }
                            page_graph_studio := GraphStudioPage{ visible: false }
                            page_adaptive_workspace := AdaptiveWorkspacePage{ visible: false }
                            page_alert := AlertPage{ visible: false }
                            page_badge := BadgePage{ visible: false }
                            page_breadcrumb := BreadcrumbPage{ visible: false }
                            page_button := ButtonPage{ visible: true }
                            page_canvas_viewport := CanvasViewportPage{ visible: false }
                            page_checkbox := CheckboxPage{ visible: false }
                            page_color_picker := ColorPickerPage{ visible: false }
                            page_combobox := ComboboxPage{ visible: false }
                            page_command_palette := CommandPalettePage{ visible: false }
                            page_context_menu := ContextMenuPage{ visible: false }
                            page_data_grid := DataGridPage{ visible: false }
                            page_date_picker := DatePickerPage{ visible: false }
                            page_dialog := DialogPage{ visible: false }
                            page_divider := DividerPage{ visible: false }
                            page_dock_layout := DockLayoutPage{ visible: false }
                            page_drawer := DrawerPage{ visible: false }
                            page_empty_state := EmptyStatePage{ visible: false }
                            page_field := FieldPage{ visible: false }
                            page_file_drop := FileDropPage{ visible: false }
                            page_form := FormPage{ visible: false }
                            page_graph_controls := GraphControlsPage{ visible: false }
                            page_icon := IconPage{ visible: false }
                            page_icon_button := IconButtonPage{ visible: false }
                            page_inline_rename := InlineRenamePage{ visible: false }
                            page_input := InputPage{ visible: false }
                            page_inspector_panel := InspectorPanelPage{ visible: false }
                            page_markdown_view := MarkdownViewPage{ visible: false }
                            page_mini_map := MiniMapPage{ visible: false }
                            page_navigation_stack := NavigationStackPage{ visible: false }
                            page_node_graph := NodeGraphPage{ visible: false }
                            page_number_input := NumberInputPage{ visible: false }
                            page_pagination := PaginationPage{ visible: false }
                            page_password_input := PasswordInputPage{ visible: false }
                            page_radio_group := RadioGroupPage{ visible: false }
                            page_search_input := SearchInputPage{ visible: false }
                            page_shortcut_recorder := ShortcutRecorderPage{ visible: false }
                            page_sidebar := SidebarPage{ visible: false }
                            page_skeleton := SkeletonPage{ visible: false }
                            page_slider := SliderPage{ visible: false }
                            page_split_pane := SplitPanePage{ visible: false }
                            page_textarea := TextareaPage{ visible: false }
                            page_label := LabelPage{ visible: false }
                            page_popover := PopoverPage{ visible: false }
                            page_progress := ProgressPage{ visible: false }
                            page_property_grid := PropertyGridPage{ visible: false }
                            page_select := SelectPage{ visible: false }
                            page_switch := SwitchPage{ visible: false }
                            page_table := TablePage{ visible: false }
                            page_tabs := TabsPage{ visible: false }
                            page_tag_input := TagInputPage{ visible: false }
                            page_time_picker := TimePickerPage{ visible: false }
                            page_toast := ToastPage{ visible: false }
                            page_toolbar := ToolbarPage{ visible: false }
                            page_tooltip := TooltipPage{ visible: false }
                            page_tree_view := TreeViewPage{ visible: false }
                            page_virtual_list := VirtualListPage{ visible: false }

                            // Shared Component Installation & Usage Section
                            component_footer_docs := FlowView{
                                width: Fill height: Fit flow: Down
                                View{ height: 32 width: Fill }
                                H2{ text: "Installation" }
                                View{ height: 8 width: Fill }
                                FlowView{
                                    width: Fill height: 34 flow: Right align: Align{y: 0.5}
                                    spacing: 18
                                    inst_tab_cargo := UnderlineTab{ text: "Cargo.toml" active: true }
                                    inst_tab_nix := UnderlineTab{ text: "Web Build (Nix)" }
                                    View{ width: Fill height: 1 }
                                    copy_install_btn := KitButtonGhost{
                                        height: 26
                                        draw_bg.border_radius: 6.0
                                        text: "Copy"
                                    }
                                }
                                SolidView{ width: Fill height: 1 draw_bg.color: wp.subtle_border }
                                View{ height: 12 width: Fill }
                                CodeBox{
                                    inst_code_nums := CodeNums{ text: " 1\n 2" }
                                    inst_code_body := CodeBody{ text: "" }
                                }

                                View{ height: 28 width: Fill }
                                FlowView{
                                    width: Fill height: 28 flow: Right align: Align{y: 0.5}
                                    H2{ text: "Usage" }
                                    View{ width: Fill height: 1 }
                                    copy_usage_btn := KitButtonGhost{
                                        height: 26
                                        draw_bg.border_radius: 6.0
                                        text: "Copy"
                                    }
                                }
                                View{ height: 10 width: Fill }
                                CodeBox{
                                    usage_code_nums := CodeNums{ text: " 1" }
                                    usage_code_body := CodeBody{ text: "" }
                                }
                            }

                            // Bottom Pager Row (`← Previous` / `Next →`)
                            View{ height: 36 width: Fill }
                            SolidView{ width: Fill height: 1 draw_bg.color: wp.subtle_border }
                            View{ height: 20 width: Fill }
                            FlowView{
                                width: Fill height: 32 flow: Right align: Align{y: 0.5}
                                footer_prev_btn := KitButtonOutline{
                                    height: 30
                                    draw_bg.border_radius: 8.0
                                    text: "← Workspace Settings"
                                }
                                View{ width: Fill height: 1 }
                                footer_next_btn := KitButtonOutline{
                                    height: 30
                                    draw_bg.border_radius: 8.0
                                    text: "Checkbox →"
                                }
                            }
                        }
                    }

                    // Column 3: Right `On This Page` Table of Contents & Callout Rail (`248px`)
                    right_toc_rail := FlowView{
                        width: 248 height: Fill flow: Down
                        padding: Inset{top: 28 bottom: 24 left: 16 right: 24}
                        spacing: 4

                        Label{
                            padding: 0
                            text: "On This Page"
                            draw_text +: {
                                color: wp.muted
                                text_style: mod.kit.medium{ font_size: 9.0 }
                            }
                        }
                        View{ height: 6 width: Fill }
                        toc_0 := TocItem{ text: "Overview" active: true }
                        toc_1 := TocItem{ text: "Installation" }
                        toc_2 := TocItem{ text: "Variants" }
                        toc_3 := TocItem{ text: "Size" }
                        toc_4 := TocItem{ text: "Disabled" }

                        View{ height: 24 width: Fill }
                        RoundedView{
                            width: Fill height: Fit flow: Down
                            clip_x: false clip_y: false
                            padding: 16 spacing: 8
                            draw_bg +: {
                                color_dither: 0.0
                                color: wp.callout_bg
                                border_color: wp.callout_bg
                                border_size: 0.0
                                border_radius: 14.0
                            }
                            H3{ width: Fill text: "Build with Makepad Kit" }
                            rail_callout_body := BodyCopy{
                                text: "GPU-rendered Rust components aligned to shadcn/ui Base. Zero DOM layout overhead."
                            }
                            View{ height: 4 width: Fill }
                            rail_open_block_btn := KitButtonOutline{
                                height: 28
                                draw_bg.border_radius: 8.0
                                text: "Open Settings Block"
                            }
                        }
                    }
                }

                // Modal Dialogs (Command Search `⌘K`, Dialog page demos, and Settings Block modals)
                cmd_search_dialog := KitDialog{
                    title: "Search documentation"
                    description: "Filter components, getting started guides and interactive blocks."
                    confirm_text: "Open first match"
                    cancel_text: "Close"
                    card +: {
                        width: 460
                        body +: {
                            spacing: 6
                            cmd_search_input := KitTextInput{
                                width: Fill
                                a11y_name: "Search documentation query"
                                empty_text: "Type a component or keyword (e.g. button, select, sso)..."
                            }
                            View{ height: 4 width: Fill }
                            cmd_res_0 := SidebarItem{ text: "Button — Components" active: true }
                            cmd_res_1 := SidebarItem{ text: "Checkbox — Components" }
                            cmd_res_2 := SidebarItem{ text: "Dialog — Components" }
                            cmd_res_3 := SidebarItem{ text: "Field — Components" }
                            cmd_res_4 := SidebarItem{ text: "Select — Components" }
                            cmd_res_5 := SidebarItem{ text: "Workspace Settings — Blocks" }
                        }
                    }
                }

                rollout_dialog := KitDialog{
                    title: "Configure rollout"
                    description: "Press Escape inside the open Select menu to return here first; press Escape again to close the dialog."
                    confirm_text: "Save rollout"
                    cancel_text: "Cancel"
                    card +: {
                        body +: {
                            dlg_region_select := KitSelect{
                                width: Fill
                                a11y_name: "Rollout target"
                                option_ids: ["us-east", "gov-locked", "eu-central"]
                                options: ["US East (Primary)", "GovCloud (Unsupported)", "EU Central (Failover)"]
                                disabled_ids: ["gov-locked"]
                                selected_id: "us-east"
                            }
                            dlg_note_input := KitTextInput{
                                width: Fill
                                a11y_name: "Release note"
                                empty_text: "Deployment summary..."
                            }
                        }
                    }
                }

                danger_dialog := KitDialog{
                    title: "Delete staging environment?"
                    description: "All preview deployments and logs will be permanently removed."
                    destructive: true
                    confirm_text: "Delete environment"
                    cancel_text: "Cancel"
                }

                blk_save_dialog := KitDialog{
                    title: "Confirm settings update"
                    description: "Choose a rollout window to apply your validated workspace settings."
                    confirm_text: "Apply changes"
                    cancel_text: "Keep editing"
                    card +: {
                        body +: {
                            blk_dlg_summary := KitLabelCaption{
                                width: Fill
                                text: "Staged: Acme Design"
                            }
                            blk_dlg_rollout := KitSelect{
                                width: Fill
                                a11y_name: "Rollout window"
                                option_ids: ["immediate", "canary-2h", "freeze-locked"]
                                options: ["Immediate rollout", "2-hour canary", "Holiday freeze (Locked)"]
                                disabled_ids: ["freeze-locked"]
                                selected_id: "immediate"
                            }
                        }
                    }
                }

                blk_discard_dialog := KitDialog{
                    title: "Discard unsaved changes?"
                    description: "Your edits will revert to the last committed workspace configuration."
                    destructive: true
                    confirm_text: "Discard changes"
                    cancel_text: "Keep editing"
                }

                CreateProjectModals{}
                DataWorkbenchModals{}
                WorkbenchModals{}

                host := KitHost{}
            }
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct SettingsSnapshot {
    name: String,
    slug: String,
    region_id: String,
    channel_id: String,
    sec_alerts: bool,
    bill_alerts: bool,
    sso_ready: bool,
    backups: bool,
    two_fa: bool,
    rollout_id: String,
}

impl Default for SettingsSnapshot {
    fn default() -> Self {
        Self {
            name: "Acme Design".to_owned(),
            slug: "acme-design".to_owned(),
            region_id: "eu-legacy".to_owned(),
            channel_id: "stable".to_owned(),
            sec_alerts: true,
            bill_alerts: false,
            sso_ready: false,
            backups: true,
            two_fa: false,
            rollout_id: "immediate".to_owned(),
        }
    }
}

#[derive(Default)]
pub struct PortalState {
    initialized: bool,
    current_page: Option<PageId>,
    subtab_index: usize,
    install_nix_tab: bool,
    active_toc: usize,
    events_count: usize,
    last_event: String,
    select_reversed: bool,
    search_matches: Vec<PageId>,
    #[cfg(feature = "forms")]
    ta_hero_submits: usize,
    #[cfg(feature = "forms")]
    ta_ime_changes: usize,
    #[cfg(feature = "forms")]
    ta_ime_submits: usize,
    #[cfg(feature = "forms")]
    ta_ime_echoes: usize,
    #[cfg(feature = "forms")]
    applying_ta_programmatic: bool,
    #[cfg(feature = "forms")]
    pw_hero_toggles: usize,
    #[cfg(feature = "forms")]
    srch_ime_drafts: usize,
    #[cfg(feature = "forms")]
    srch_ime_queries: usize,
    #[cfg(feature = "forms")]
    srch_ime_clears: usize,
    #[cfg(feature = "forms")]
    srch_ime_ignored_stale: usize,
    #[cfg(feature = "forms")]
    pending_srch_ime_sim: Option<bool>,
    #[cfg(feature = "forms")]
    rg_dup_echoes: usize,
    #[cfg(feature = "forms")]
    applying_rg_programmatic: bool,
    #[cfg(feature = "forms")]
    sl_hero_previews: usize,
    #[cfg(feature = "forms")]
    sl_hero_commits: usize,
    #[cfg(feature = "forms")]
    sl_hero_canceled: usize,
    #[cfg(feature = "forms")]
    sl_tx_commits: usize,
    #[cfg(feature = "forms")]
    sl_tx_canceled: usize,
    #[cfg(feature = "forms")]
    cb_hero_echoes: usize,
    #[cfg(feature = "forms")]
    applying_cb_programmatic: bool,
    #[cfg(feature = "forms")]
    cb_async_ignored_stale: usize,
    #[cfg(feature = "forms")]
    cb_async_retries: usize,
    #[cfg(feature = "forms")]
    form_hero_commits: usize,
    #[cfg(feature = "forms")]
    form_hero_requests: usize,
    #[cfg(feature = "forms")]
    form_hero_echoes: usize,
    #[cfg(feature = "forms")]
    form_hero_pending_ticket: Option<FormSubmitTicket>,
    #[cfg(feature = "forms")]
    form_reject_requests: usize,
    #[cfg(feature = "forms")]
    form_reject_ignored_stale: usize,
    #[cfg(feature = "forms")]
    form_reject_last_ticket: Option<FormSubmitTicket>,
    #[cfg(feature = "overlays")]
    pop_trap_clicks: usize,
    #[cfg(feature = "overlays")]
    pop_trigger_mounted: bool,
    #[cfg(feature = "overlays")]
    ctx_hero_invocations: usize,
    #[cfg(feature = "feedback")]
    alert_hero_actions: usize,
    #[cfg(feature = "feedback")]
    badge_btn_clicks: usize,
    #[cfg(feature = "feedback")]
    toast_actions: usize,
    #[cfg(feature = "feedback")]
    toast_dismissed: usize,
    #[cfg(feature = "feedback")]
    toast_seq: usize,
    #[cfg(feature = "feedback")]
    empty_actions: usize,
    #[cfg(all(feature = "forms", feature = "overlays", feature = "feedback"))]
    create_project: pages_blocks::CreateProjectBlockState,
    #[cfg(all(
        feature = "forms",
        feature = "overlays",
        feature = "feedback",
        feature = "workbench",
        feature = "data",
        feature = "dock"
    ))]
    data_workbench: pages_workbench_block::DataWorkbenchBlockState,
    #[cfg(all(
        feature = "forms",
        feature = "feedback",
        feature = "workbench",
        feature = "graph",
        feature = "inspector",
        feature = "rich-text"
    ))]
    graph_studio: pages_graph_studio::GraphStudioBlockState,
    #[cfg(feature = "workbench")]
    workbench_pages: pages_workbench::WorkbenchPagesState,
    #[cfg(feature = "data")]
    data_pages: pages_data::DataPagesState,
    #[cfg(feature = "dock")]
    dock_pages: pages_dock::DockPagesState,
    #[cfg(feature = "graph")]
    graph_pages: pages_graph::GraphPagesState,
    #[cfg(feature = "adaptive")]
    adaptive_pages: pages_adaptive::AdaptivePagesState,
    #[cfg(feature = "pickers")]
    pickers_pages: pages_pickers::PickersPagesState,
    content_input_pages: pages_content_input::ContentInputPagesState,
    adaptive_workspace: pages_adaptive_workspace::AdaptiveWorkspaceBlockState,
    inspector_pages: pages_inspector::InspectorPagesState,

    // Embedded Workspace Settings Block state
    committed: SettingsSnapshot,
    draft: SettingsSnapshot,
    commit_seq: usize,
    echo_count: usize,
    applying_programmatic: bool,
    last_settings_note: String,
}

pub fn register_all(vm: &mut ScriptVm) {
    if !vm.is_reload() {
        set_base_theme(vm.cx_mut(), BaseTheme::Light);
    }
    makepad_widgets::script_mod(vm);
    makepad_kit::script_mod(vm);
    theme::register_web_palette(vm);
    widgets::script_mod(vm);
    theme::script_mod(vm);
    pages_a::script_mod(vm);
    pages_b::script_mod(vm);
    pages_blocks::script_mod(vm);
    pages_feedback::script_mod(vm);
    pages_forms::script_mod(vm);
    pages_overlays::script_mod(vm);
    pages_workbench::script_mod(vm);
    pages_workbench_block::script_mod(vm);
    pages_graph_studio::script_mod(vm);
    pages_data::script_mod(vm);
    pages_dock::script_mod(vm);
    pages_graph::script_mod(vm);
    pages_adaptive::script_mod(vm);
    pages_adaptive_workspace::script_mod(vm);
    pages_pickers::script_mod(vm);
    pages_content_input::script_mod(vm);
    pages_inspector::register_scripts(vm);
    self::script_mod(vm);
}

impl PortalState {
    pub fn ensure_init(&mut self, cx: &mut Cx, ui: &WidgetRef, initial_page: PageId) {
        if self.initialized {
            return;
        }
        self.initialized = true;
        let startup_page = Self::web_hash_page(cx).unwrap_or(initial_page);
        self.current_page = Some(startup_page);
        self.committed = SettingsSnapshot::default();
        self.draft = self.committed.clone();
        self.commit_seq = 1;
        self.search_matches = PageId::ALL.iter().copied().take(6).collect();
        self.apply_settings_snapshot_to_widgets(cx, ui, &self.committed.clone());
        ui.kit_text_input(cx, ids!(blk_id_readonly))
            .set_text_reset(cx, "ws_01J9MAKEPADKIT");
        self.last_settings_note =
            "Ready. Enroll SSO & hardware key before enabling 2FA.".to_owned();
        #[cfg(feature = "forms")]
        {
            self.applying_cb_programmatic = true;
            let cb_hero = ui.kit_combo_box(cx, ids!(cb_hero));
            let _ = cb_hero.set_options(
                cx,
                vec![
                    SelectOption::new("u7", "Lee"),
                    SelectOption::new("u9", "Lee"),
                    SelectOption::disabled("u-legacy", "Legacy Owner (Disabled)"),
                    SelectOption::new("u12", "陈默 (Chen Mo)"),
                    SelectOption::new("u15", "Priya Nair"),
                ],
            );
            let _ = cb_hero.set_selected_id(cx, "u7");
            let cb_async = ui.kit_combo_box(cx, ids!(cb_async));
            let _ = cb_async.set_options(cx, Self::sample_async_combo_members(""));
            self.applying_cb_programmatic = false;
            self.form_hero_commits = 1;
            self.init_forms_demo(cx, ui);
        }
        #[cfg(feature = "overlays")]
        {
            self.pop_trigger_mounted = true;
            let entries = Self::sample_portal_context_entries();
            ui.kit_context_menu(cx, ids!(ctx_hero))
                .set_entries(cx, entries.clone());
            ui.kit_context_menu(cx, ids!(ctx_row_a))
                .set_entries(cx, entries.clone());
            ui.kit_context_menu(cx, ids!(ctx_row_b))
                .set_entries(cx, entries);
        }
        #[cfg(all(feature = "forms", feature = "overlays", feature = "feedback"))]
        self.create_project.init(cx, ui);
        #[cfg(all(
            feature = "forms",
            feature = "overlays",
            feature = "feedback",
            feature = "workbench",
            feature = "data",
            feature = "dock"
        ))]
        self.data_workbench.init(cx, ui);
        #[cfg(feature = "feedback")]
        {
            let filter_w = ui.widget(cx, ids!(empty_filter_input));
            ui.kit_empty_state(cx, ids!(empty_hero))
                .set_focus_return_target(&filter_w);
        }
        #[cfg(feature = "workbench")]
        self.workbench_pages.init(cx, ui);
        #[cfg(feature = "data")]
        self.data_pages.init(cx, ui);
        #[cfg(feature = "dock")]
        self.dock_pages.init(cx, ui);
        #[cfg(feature = "graph")]
        self.graph_pages.init(cx, ui);
        #[cfg(all(
            feature = "forms",
            feature = "feedback",
            feature = "workbench",
            feature = "graph",
            feature = "inspector",
            feature = "rich-text"
        ))]
        self.graph_studio.init(cx, ui);
        self.inspector_pages.init(cx, ui);
        #[cfg(feature = "adaptive")]
        self.adaptive_pages.init(cx, ui);
        #[cfg(feature = "pickers")]
        self.pickers_pages.init(cx, ui);
        self.content_input_pages.init(cx, ui);
        #[cfg(all(
            feature = "forms",
            feature = "feedback",
            feature = "adaptive",
            feature = "pickers",
            feature = "dropzone"
        ))]
        self.adaptive_workspace.init(cx, ui);
        self.sync_page(cx, ui, false);
    }

    fn web_hash_page(cx: &Cx) -> Option<PageId> {
        if let OsType::Web(params) = cx.os_type() {
            PageId::from_slug(&params.hash)
        } else {
            None
        }
    }

    fn active_page(&self) -> PageId {
        self.current_page.unwrap_or(PageId::Button)
    }

    fn apply_responsive_chrome(&self, cx: &mut Cx, ui: &WidgetRef, width: f64) {
        if width <= 0.0 {
            return;
        }
        let show_toc = width >= 1140.0;
        let show_sidebar = width >= 840.0;
        let show_search_pill = width >= 680.0;
        let show_full_header = width >= 560.0;
        ui.view(cx, ids!(right_toc_rail)).set_visible(cx, show_toc);
        ui.view(cx, ids!(left_sidebar))
            .set_visible(cx, show_sidebar);
        ui.view(cx, ids!(search_pill))
            .set_visible(cx, show_search_pill);
        ui.view(cx, ids!(top_nav_cluster))
            .set_visible(cx, show_full_header);
        ui.view(cx, ids!(header_extra_a))
            .set_visible(cx, show_full_header);
        ui.view(cx, ids!(header_extra_b))
            .set_visible(cx, show_full_header);
        ui.widget(cx, ids!(live_event_pill))
            .set_visible(cx, show_full_header);
        ui.widget(cx, ids!(mobile_menu_btn))
            .set_visible(cx, !show_sidebar);

        let pad = if width < 520.0 { 12.0 } else { 28.0 };
        let side_w = if show_sidebar { 236.0 } else { 0.0 };
        let toc_w = if show_toc { 248.0 } else { 0.0 };
        let col_w = (width - side_w - toc_w - pad * 2.0).clamp(272.0, 704.0);
        if let Some(mut sc) = ui.widget(cx, ids!(center_scroll)).borrow_mut::<View>() {
            sc.layout.padding.left = pad;
            sc.layout.padding.right = pad;
        }
        if let Some(mut col) = ui.widget(cx, ids!(center_column)).borrow_mut::<View>() {
            col.walk.width = Size::Fixed(col_w);
        }
    }

    pub fn sync_page(&mut self, cx: &mut Cx, ui: &WidgetRef, reset_scroll: bool) {
        let active = self.active_page();
        let meta = active.meta();

        for page in PAGES {
            let is_cur = page.id == active;
            ui.web_nav_button(cx, page.sidebar_id)
                .set_active(cx, is_cur);
            ui.view(cx, page.container_id).set_visible(cx, is_cur);
        }
        #[cfg(not(feature = "forms"))]
        {
            for (nav_id, page_id) in [
                (ids!(nav_combobox), ids!(page_combobox)),
                (ids!(nav_form), ids!(page_form)),
                (ids!(nav_number_input), ids!(page_number_input)),
                (ids!(nav_password_input), ids!(page_password_input)),
                (ids!(nav_radio_group), ids!(page_radio_group)),
                (ids!(nav_search_input), ids!(page_search_input)),
                (ids!(nav_slider), ids!(page_slider)),
                (ids!(nav_textarea), ids!(page_textarea)),
            ] {
                ui.web_nav_button(cx, nav_id).set_visible(cx, false);
                ui.view(cx, page_id).set_visible(cx, false);
            }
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
        {
            for (nav_id, page_id) in [
                (ids!(nav_context_menu), ids!(page_context_menu)),
                (ids!(nav_popover), ids!(page_popover)),
            ] {
                ui.web_nav_button(cx, nav_id).set_visible(cx, false);
                ui.view(cx, page_id).set_visible(cx, false);
            }
        }
        #[cfg(not(feature = "feedback"))]
        {
            for (nav_id, page_id) in [
                (ids!(nav_alert), ids!(page_alert)),
                (ids!(nav_badge), ids!(page_badge)),
                (ids!(nav_empty_state), ids!(page_empty_state)),
                (ids!(nav_progress), ids!(page_progress)),
                (ids!(nav_skeleton), ids!(page_skeleton)),
                (ids!(nav_toast), ids!(page_toast)),
            ] {
                ui.web_nav_button(cx, nav_id).set_visible(cx, false);
                ui.view(cx, page_id).set_visible(cx, false);
            }
        }
        #[cfg(not(feature = "dropzone"))]
        {
            ui.web_nav_button(cx, ids!(nav_file_drop))
                .set_visible(cx, false);
            ui.view(cx, ids!(page_file_drop)).set_visible(cx, false);
        }
        #[cfg(not(feature = "workbench"))]
        {
            for (nav_id, page_id) in [
                (ids!(nav_breadcrumb), ids!(page_breadcrumb)),
                (ids!(nav_command_palette), ids!(page_command_palette)),
                (ids!(nav_shortcut_recorder), ids!(page_shortcut_recorder)),
                (ids!(nav_sidebar), ids!(page_sidebar)),
                (ids!(nav_split_pane), ids!(page_split_pane)),
                (ids!(nav_tabs), ids!(page_tabs)),
                (ids!(nav_toolbar), ids!(page_toolbar)),
            ] {
                ui.web_nav_button(cx, nav_id).set_visible(cx, false);
                ui.view(cx, page_id).set_visible(cx, false);
            }
        }
        #[cfg(not(feature = "data"))]
        {
            for (nav_id, page_id) in [
                (ids!(nav_data_grid), ids!(page_data_grid)),
                (ids!(nav_pagination), ids!(page_pagination)),
                (ids!(nav_table), ids!(page_table)),
                (ids!(nav_tree_view), ids!(page_tree_view)),
                (ids!(nav_virtual_list), ids!(page_virtual_list)),
            ] {
                ui.web_nav_button(cx, nav_id).set_visible(cx, false);
                ui.view(cx, page_id).set_visible(cx, false);
            }
        }
        #[cfg(not(feature = "dock"))]
        {
            ui.web_nav_button(cx, ids!(nav_dock_layout))
                .set_visible(cx, false);
            ui.view(cx, ids!(page_dock_layout)).set_visible(cx, false);
        }
        #[cfg(not(feature = "adaptive"))]
        {
            for (nav_id, page_id) in [
                (ids!(nav_drawer), ids!(page_drawer)),
                (ids!(nav_navigation_stack), ids!(page_navigation_stack)),
            ] {
                ui.web_nav_button(cx, nav_id).set_visible(cx, false);
                ui.view(cx, page_id).set_visible(cx, false);
            }
        }
        #[cfg(not(feature = "pickers"))]
        {
            for (nav_id, page_id) in [
                (ids!(nav_color_picker), ids!(page_color_picker)),
                (ids!(nav_date_picker), ids!(page_date_picker)),
                (ids!(nav_tag_input), ids!(page_tag_input)),
                (ids!(nav_time_picker), ids!(page_time_picker)),
            ] {
                ui.web_nav_button(cx, nav_id).set_visible(cx, false);
                ui.view(cx, page_id).set_visible(cx, false);
            }
        }
        #[cfg(not(feature = "graph"))]
        {
            for (nav_id, page_id) in [
                (ids!(nav_canvas_viewport), ids!(page_canvas_viewport)),
                (ids!(nav_graph_controls), ids!(page_graph_controls)),
            ] {
                ui.web_nav_button(cx, nav_id).set_visible(cx, false);
                ui.view(cx, page_id).set_visible(cx, false);
            }
        }

        let comp_count = PageId::component_count();
        ui.label(cx, ids!(rail_callout_body)).set_text(
            cx,
            &format!(
                "{comp_count} GPU-rendered Rust components aligned to shadcn/ui Base. Zero DOM layout overhead."
            ),
        );
        ui.button(cx, ids!(intro_count_pill))
            .set_text(cx, &format!("{comp_count} Controls"));

        ui.web_nav_button(cx, ids!(top_nav_docs))
            .set_active(cx, meta.section == TopSection::Docs);
        ui.web_nav_button(cx, ids!(top_nav_components))
            .set_active(cx, meta.section == TopSection::Components);
        ui.web_nav_button(cx, ids!(top_nav_blocks))
            .set_active(cx, meta.section == TopSection::Blocks);

        ui.label(cx, ids!(page_h1)).set_text(cx, meta.title);
        ui.label(cx, ids!(page_lead)).set_text(cx, meta.lead);
        ui.button(cx, ids!(copy_page_btn)).set_text(cx, "Copy DSL");

        let show_component_docs = meta.section == TopSection::Components;
        ui.view(cx, ids!(component_footer_docs))
            .set_visible(cx, show_component_docs);

        let cargo_snippet = install_cargo_snippet_for(meta.feature);
        let install_src: &str = if self.install_nix_tab {
            INSTALL_NIX_SNIPPET
        } else {
            &cargo_snippet
        };
        let (inst_nums, inst_body) = with_line_numbers(install_src);
        ui.label(cx, ids!(inst_code_nums)).set_text(cx, &inst_nums);
        ui.label(cx, ids!(inst_code_body)).set_text(cx, &inst_body);
        ui.web_nav_button(cx, ids!(inst_tab_cargo))
            .set_active(cx, !self.install_nix_tab);
        ui.web_nav_button(cx, ids!(inst_tab_nix))
            .set_active(cx, self.install_nix_tab);
        ui.button(cx, ids!(copy_install_btn)).set_text(cx, "Copy");

        let (usage_nums, usage_body) = with_line_numbers(meta.usage_code);
        ui.label(cx, ids!(usage_code_nums))
            .set_text(cx, &usage_nums);
        ui.label(cx, ids!(usage_code_body))
            .set_text(cx, &usage_body);
        ui.button(cx, ids!(copy_usage_btn)).set_text(cx, "Copy");

        // Subtabs (`Makepad Base`, `Rust API`, `Tokens & A11y`)
        ui.web_nav_button(cx, ids!(subtab_preview))
            .set_active(cx, self.subtab_index == 0);
        ui.web_nav_button(cx, ids!(subtab_rust))
            .set_active(cx, self.subtab_index == 1);
        ui.web_nav_button(cx, ids!(subtab_specs))
            .set_active(cx, self.subtab_index == 2);
        let show_callout = self.subtab_index != 0;
        ui.view(cx, ids!(subtab_callout))
            .set_visible(cx, show_callout);
        ui.view(cx, ids!(subtab_spacer))
            .set_visible(cx, show_callout);
        if self.subtab_index == 1 {
            ui.label(cx, ids!(subtab_callout_text))
                .set_text(cx, meta.usage_code);
        } else if self.subtab_index == 2 {
            let spec_text = "// Theme palette : mod.kit.palette (shadcn/ui Base Light & Dark)\n// Focus ring    : 3px outer halo, disabled controls skipped by Tab/Shift+Tab\n// Overlay host  : Mount single `host := KitHost{}` at end of Window.body";
            ui.label(cx, ids!(subtab_callout_text))
                .set_text(cx, spec_text);
        }

        // Right-rail `On This Page` links
        let toc_ids = [
            ids!(toc_0),
            ids!(toc_1),
            ids!(toc_2),
            ids!(toc_3),
            ids!(toc_4),
        ];
        for (idx, id) in toc_ids.iter().enumerate() {
            let btn = ui.web_nav_button(cx, *id);
            btn.set_text(cx, meta.toc[idx].0);
            btn.set_active(cx, idx == self.active_toc);
        }

        // Footer pager labels
        let prev_title = format!("← {}", active.prev().meta().title);
        let next_title = format!("{} →", active.next().meta().title);
        ui.button(cx, ids!(footer_prev_btn))
            .set_text(cx, &prev_title);
        ui.button(cx, ids!(footer_next_btn))
            .set_text(cx, &next_title);

        let pill = if self.events_count == 0 {
            "Interactive · WebGL2".to_owned()
        } else {
            format!("{} · #{}", self.last_event, self.events_count)
        };
        ui.label(cx, ids!(live_event_pill)).set_text(cx, &pill);
        let note = self.last_settings_note.clone();
        self.sync_settings_status(cx, ui, &note);

        if reset_scroll {
            self.active_toc = 0;
            ui.web_nav_button(cx, ids!(toc_0)).set_active(cx, true);
            for id in &toc_ids[1..] {
                ui.web_nav_button(cx, *id).set_active(cx, false);
            }
            ui.view(cx, ids!(center_scroll))
                .set_scroll_pos(cx, dvec2(0.0, 0.0));
        }
    }

    fn navigate_to(&mut self, cx: &mut Cx, ui: &WidgetRef, target: PageId) {
        self.navigate_to_inner(cx, ui, target, true);
    }

    fn navigate_to_inner(
        &mut self,
        cx: &mut Cx,
        ui: &WidgetRef,
        target: PageId,
        push_browser_url: bool,
    ) {
        #[cfg(feature = "forms")]
        {
            ui.kit_password_input(cx, ids!(pw_hero))
                .set_revealed(cx, false);
            ui.kit_password_input(cx, ids!(pw_reveal_sel))
                .set_revealed(cx, false);
            ui.kit_combo_box(cx, ids!(cb_hero)).close(cx);
            ui.kit_combo_box(cx, ids!(cb_async)).close(cx);
            ui.kit_combo_box(cx, ids!(form_owner)).close(cx);
        }
        #[cfg(feature = "overlays")]
        {
            ui.kit_popover(cx, ids!(pop_hero)).close(cx);
            ui.kit_popover(cx, ids!(pop_corner_tl)).close(cx);
            ui.kit_popover(cx, ids!(pop_corner_tr)).close(cx);
            ui.kit_popover(cx, ids!(pop_ephemeral)).close(cx);
            ui.kit_context_menu(cx, ids!(ctx_hero)).close(cx);
        }
        #[cfg(feature = "feedback")]
        if target != PageId::Toast {
            let _ = ui.kit_toast(cx, ids!(portal_toaster)).clear_all(cx);
        }
        #[cfg(all(feature = "forms", feature = "overlays", feature = "feedback"))]
        if target != PageId::CreateProject {
            ui.kit_password_input(cx, ids!(cp_secret))
                .set_revealed(cx, false);
            ui.kit_combo_box(cx, ids!(cp_owner)).close(cx);
            ui.kit_popover(cx, ids!(cp_quota_pop)).close(cx);
            ui.kit_context_menu(cx, ids!(cp_ctx_menu)).close(cx);
            let _ = ui.kit_toast(cx, ids!(cp_toaster)).clear_all(cx);
        }
        #[cfg(all(
            feature = "forms",
            feature = "overlays",
            feature = "feedback",
            feature = "workbench",
            feature = "data",
            feature = "dock"
        ))]
        if target != PageId::DataWorkbench {
            self.data_workbench.close_overlays(cx, ui);
        }
        #[cfg(feature = "adaptive")]
        if target != PageId::Drawer {
            self.adaptive_pages.close_overlays(cx, ui);
        }
        #[cfg(feature = "pickers")]
        self.pickers_pages.close_overlays(cx, ui);
        #[cfg(all(
            feature = "forms",
            feature = "feedback",
            feature = "adaptive",
            feature = "pickers",
            feature = "dropzone"
        ))]
        if target != PageId::AdaptiveWorkspace {
            self.adaptive_workspace.close_overlays(cx, ui);
        }
        cx.set_key_focus(Area::Empty);
        self.current_page = Some(target);
        self.active_toc = 0;
        if push_browser_url {
            let next_url = if let OsType::Web(params) = cx.os_type() {
                Some(format!(
                    "{}{}#{}",
                    params.pathname,
                    params.search,
                    target.meta().slug
                ))
            } else {
                None
            };
            if let Some(url) = next_url {
                cx.browser_update_url(&url, false);
            }
        }
        self.sync_page(cx, ui, true);
    }

    /// Resolves the actual drawn Y scroll target of a right-rail `On This Page` entry by
    /// inspecting live `H2` section headings inside the active page and installation footer,
    /// so dynamic line wrapping and narrow viewports scroll accurately without fixed pixel drift.
    fn resolve_toc_scroll_y(&self, cx: &Cx, ui: &WidgetRef, idx: usize) -> f64 {
        let meta = self.active_page().meta();
        if idx == 0 {
            return 0.0;
        }
        let col_area = ui.view(cx, ids!(center_column)).area();
        if !col_area.is_valid(cx) {
            return meta.toc[idx].1;
        }
        let col_top = col_area.rect(cx).pos.y;
        let target_title = meta.toc[idx].0.trim().to_ascii_lowercase();

        let mut headings: Vec<(String, f64)> = Vec::new();
        let mut collect_from = |container: WidgetRef| {
            container.children(&mut |_, child| {
                // Note: `WidgetRef::text()` and `WidgetRef::area()` take `borrow_mut()` internally,
                // so read everything directly from `&*lbl` without re-borrowing `child`!
                let info = child.borrow::<Label>().map(|lbl| {
                    (
                        lbl.draw_text.text_style.font_size,
                        WidgetNode::area(&*lbl),
                        Widget::text(&*lbl),
                    )
                });
                if let Some((fs, area, raw_text)) = info {
                    if (13.5..=14.5).contains(&fs) && area.is_valid(cx) {
                        let r = area.rect(cx);
                        if r.size.y > 0.0 {
                            let y = (r.pos.y - col_top - 12.0).max(0.0);
                            headings.push((raw_text.trim().to_ascii_lowercase(), y));
                        }
                    }
                }
            });
        };
        collect_from(ui.widget(cx, meta.container_id));
        if meta.section == TopSection::Components {
            collect_from(ui.widget(cx, ids!(component_footer_docs)));
        }
        if let Some((_, y)) = headings.iter().find(|(h, _)| {
            h == &target_title || h.contains(&target_title) || target_title.contains(h.as_str())
        }) {
            return *y;
        }
        if let Some((_, y)) = headings.get(idx - 1) {
            return *y;
        }
        meta.toc[idx].1
    }

    fn record_event(&mut self, cx: &mut Cx, ui: &WidgetRef, label: impl Into<String>) {
        self.events_count += 1;
        self.last_event = label.into();
        let pill = format!("{} · #{}", self.last_event, self.events_count);
        ui.label(cx, ids!(live_event_pill)).set_text(cx, &pill);
    }

    fn update_search_results(&mut self, cx: &mut Cx, ui: &WidgetRef, query: &str) {
        self.search_matches = rank_search_pages(query);
        let slots = [
            ids!(cmd_res_0),
            ids!(cmd_res_1),
            ids!(cmd_res_2),
            ids!(cmd_res_3),
            ids!(cmd_res_4),
            ids!(cmd_res_5),
        ];
        for (i, slot) in slots.iter().enumerate() {
            let btn = ui.web_nav_button(cx, *slot);
            if let Some(&pid) = self.search_matches.get(i) {
                let m = pid.meta();
                let group = match m.section {
                    TopSection::Docs => "Docs",
                    TopSection::Components => "Components",
                    TopSection::Blocks => "Blocks",
                };
                btn.set_visible(cx, true);
                btn.set_active(cx, i == 0);
                btn.set_text(cx, &format!("{}  ·  {}", m.title, group));
            } else {
                btn.set_visible(cx, false);
            }
        }
    }

    fn open_command_search(&mut self, cx: &mut Cx, ui: &WidgetRef) {
        ui.kit_text_input(cx, ids!(cmd_search_input))
            .set_text_reset(cx, "");
        self.update_search_results(cx, ui, "");
        ui.kit_dialog(cx, ids!(cmd_search_dialog)).open(cx);
    }

    // --- Workspace Settings Block logic ---
    fn apply_settings_snapshot_to_widgets(
        &mut self,
        cx: &mut Cx,
        ui: &WidgetRef,
        snap: &SettingsSnapshot,
    ) {
        self.applying_programmatic = true;
        let name_field = ui.kit_field(cx, ids!(blk_name_field));
        name_field.input().set_text_reset(cx, &snap.name);
        name_field.set_error(cx, "");

        let slug_field = ui.kit_field(cx, ids!(blk_slug_field));
        slug_field.input().set_text_reset(cx, &snap.slug);
        slug_field.set_error(cx, "");

        let _ = ui
            .kit_select(cx, ids!(blk_region_select))
            .restore_selected_id(cx, &snap.region_id);
        let _ = ui
            .kit_select(cx, ids!(blk_channel_select))
            .restore_selected_id(cx, &snap.channel_id);

        ui.kit_check_box(cx, ids!(blk_sec_alerts_cb))
            .set_checked(cx, snap.sec_alerts);
        ui.kit_check_box(cx, ids!(blk_bill_alerts_cb))
            .set_checked(cx, snap.bill_alerts);
        let parent_state = match (snap.sec_alerts, snap.bill_alerts) {
            (true, true) => CheckBoxState::Checked,
            (false, false) => CheckBoxState::Unchecked,
            _ => CheckBoxState::Mixed,
        };
        ui.kit_check_box(cx, ids!(blk_all_alerts_cb))
            .set_state(cx, parent_state);
        ui.kit_check_box(cx, ids!(blk_sso_ready_cb))
            .set_checked(cx, snap.sso_ready);
        ui.kit_switch(cx, ids!(blk_backups_sw))
            .set_checked(cx, snap.backups);
        ui.kit_switch(cx, ids!(blk_two_fa_sw))
            .set_checked(cx, snap.two_fa);
        let _ = ui
            .kit_select(cx, ids!(blk_dlg_rollout))
            .restore_selected_id(cx, &snap.rollout_id);
        self.applying_programmatic = false;
    }

    fn validate_settings(&self, cx: &mut Cx, ui: &WidgetRef) -> bool {
        let name_err = if self.draft.name.trim().is_empty() {
            "Workspace name is required."
        } else {
            ""
        };
        ui.kit_field(cx, ids!(blk_name_field))
            .set_error(cx, name_err);

        let slug = self.draft.slug.as_str();
        let slug_valid = slug.len() >= 3
            && !slug.starts_with('-')
            && !slug.ends_with('-')
            && slug
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-');
        let slug_err = if !slug_valid {
            "Use 3+ lowercase letters, digits or hyphens (no edge hyphens)."
        } else {
            ""
        };
        ui.kit_field(cx, ids!(blk_slug_field))
            .set_error(cx, slug_err);
        name_err.is_empty() && slug_err.is_empty()
    }

    fn sync_settings_status(&mut self, cx: &mut Cx, ui: &WidgetRef, note: &str) {
        self.last_settings_note = note.to_owned();
        let dirty = self.draft != self.committed;
        let has_err = ui.kit_field(cx, ids!(blk_name_field)).input().invalid()
            || ui.kit_field(cx, ids!(blk_slug_field)).input().invalid();
        let (badge, sync_a11y) = if has_err {
            ("State: Fix validation errors", "Validation errors pending")
        } else if dirty {
            ("State: Unsaved changes", "Unsaved edits pending")
        } else {
            ("State: Saved", "Settings synced")
        };
        ui.label(cx, ids!(blk_state_badge)).set_text(cx, badge);
        ui.kit_icon(cx, ids!(blk_sync_icon))
            .set_a11y_name(cx, sync_a11y);
        ui.label(cx, ids!(blk_status_note)).set_text(cx, note);
        ui.label(cx, ids!(blk_echo_label))
            .set_text(cx, &format!("Echoes: {}", self.echo_count));
        let summary = format!(
            "Committed#{}: {} | {} | {} | {} | backups={} | 2fa={} | rollout={}",
            self.commit_seq,
            self.committed.name,
            self.committed.slug,
            self.committed.region_id,
            self.committed.channel_id,
            if self.committed.backups { "on" } else { "off" },
            if self.committed.two_fa { "on" } else { "off" },
            self.committed.rollout_id,
        );
        ui.label(cx, ids!(blk_committed_summary))
            .set_text(cx, &summary);
    }

    pub fn handle_event(&mut self, cx: &mut Cx, ui: &WidgetRef, event: &Event) {
        if let Event::WindowGeomChange(geom) = event {
            self.apply_responsive_chrome(cx, ui, geom.new_geom.inner_size.x);
        }
        #[cfg(feature = "adaptive")]
        self.adaptive_pages.handle_event(cx, ui, event);
        #[cfg(all(
            feature = "forms",
            feature = "feedback",
            feature = "adaptive",
            feature = "pickers",
            feature = "dropzone"
        ))]
        if self.active_page() == PageId::AdaptiveWorkspace {
            self.adaptive_workspace.handle_event(cx, ui, event);
        }
        if matches!(event, Event::Signal) {
            if let Some(target) = Self::web_hash_page(cx) {
                if Some(target) != self.current_page {
                    self.navigate_to_inner(cx, ui, target, false);
                }
            }
        }
        #[cfg(feature = "workbench")]
        if self.workbench_pages.handle_key_event(cx, ui, event) {
            return;
        }
        if let Event::KeyDown(ke) = event {
            #[cfg(all(
                feature = "forms",
                feature = "overlays",
                feature = "feedback",
                feature = "workbench",
                feature = "data",
                feature = "dock"
            ))]
            if self.active_page() == PageId::DataWorkbench {
                if let Some(note) = self.data_workbench.handle_key_event(cx, ui, event) {
                    self.record_event(cx, ui, note);
                    return;
                }
            }
            #[cfg(all(
                feature = "forms",
                feature = "feedback",
                feature = "workbench",
                feature = "graph",
                feature = "inspector",
                feature = "rich-text"
            ))]
            if self.active_page() == PageId::GraphStudio {
                if let Some(note) = self.graph_studio.handle_key_event(cx, ui, event) {
                    self.record_event(cx, ui, note);
                    return;
                }
            }
            let blocked = {
                #[cfg(feature = "workbench")]
                {
                    let wb_cap = self.workbench_pages.is_capturing_keys(cx, ui);
                    #[cfg(all(
                        feature = "forms",
                        feature = "overlays",
                        feature = "feedback",
                        feature = "data",
                        feature = "dock"
                    ))]
                    let dw_cap = self.data_workbench.is_capturing_keys(cx, ui);
                    #[cfg(not(all(
                        feature = "forms",
                        feature = "overlays",
                        feature = "feedback",
                        feature = "data",
                        feature = "dock"
                    )))]
                    let dw_cap = false;
                    wb_cap || dw_cap
                }
                #[cfg(not(feature = "workbench"))]
                {
                    false
                }
            };
            if !blocked
                && ke.key_code == KeyCode::KeyK
                && (ke.modifiers.logo || ke.modifiers.control)
                && !ke.is_repeat
            {
                self.open_command_search(cx, ui);
            }
        }
        #[cfg(feature = "forms")]
        if let Some(is_preedit) = self.pending_srch_ime_sim {
            let srch_ime = ui.kit_search_input(cx, ids!(srch_ime));
            if srch_ime.focused(cx) {
                self.pending_srch_ime_sim = None;
                let ev = Event::TextInput(TextInputEvent {
                    input: if is_preedit {
                        "项目".to_owned()
                    } else {
                        "项目组".to_owned()
                    },
                    replace_last: is_preedit,
                    was_paste: false,
                    composition: None,
                    full_state_sync: None,
                    replace_range: None,
                });
                let sim_actions = cx.capture_actions(|cx| {
                    ui.widget(cx, ids!(srch_ime))
                        .handle_event(cx, &ev, &mut Scope::empty());
                });
                if srch_ime.draft_changed(&sim_actions).is_some() {
                    self.srch_ime_drafts += 1;
                }
                if srch_ime.queried(&sim_actions).is_some() {
                    self.srch_ime_queries += 1;
                }
                self.update_srch_ime_status(cx, ui);
                if is_preedit {
                    self.record_event(cx, ui, "Simulated IME preedit (Query suppressed)");
                } else {
                    self.record_event(
                        cx,
                        ui,
                        format!("Committed IME query epoch#{}", srch_ime.query_epoch()),
                    );
                }
            }
        }
        #[cfg(all(
            feature = "forms",
            feature = "overlays",
            feature = "feedback",
            feature = "workbench",
            feature = "data",
            feature = "dock"
        ))]
        if matches!(event, Event::Draw(_)) && self.active_page() == PageId::DataWorkbench {
            self.data_workbench.post_draw_sync(cx, ui);
        }
    }

    pub fn handle_actions(&mut self, cx: &mut Cx, ui: &WidgetRef, actions: &Actions) {
        // 1. Theme toggle
        if ui
            .web_nav_button(cx, ids!(theme_toggle_btn))
            .clicked(actions)
        {
            let next = if base_theme(cx) == BaseTheme::Light {
                BaseTheme::Dark
            } else {
                BaseTheme::Light
            };
            set_base_theme(cx, next);
            cx.request_style_reload();
            return;
        }

        // 2. Top nav & quick CTA jumps
        if ui.web_nav_button(cx, ids!(top_nav_docs)).clicked(actions) {
            if self.active_page().meta().section != TopSection::Docs {
                self.navigate_to(cx, ui, PageId::Introduction);
            }
            return;
        }
        if ui
            .web_nav_button(cx, ids!(top_nav_components))
            .clicked(actions)
            || ui.button(cx, ids!(intro_try_components)).clicked(actions)
        {
            if self.active_page().meta().section != TopSection::Components {
                self.navigate_to(cx, ui, PageId::Button);
            }
            return;
        }
        if ui.web_nav_button(cx, ids!(top_nav_blocks)).clicked(actions)
            || ui.button(cx, ids!(cta_blocks_btn)).clicked(actions)
            || ui.button(cx, ids!(rail_open_block_btn)).clicked(actions)
            || ui.button(cx, ids!(intro_try_settings)).clicked(actions)
        {
            self.navigate_to(cx, ui, PageId::WorkspaceSettings);
            return;
        }

        // 3. Command Search (`⌘K` / Search bar / Mobile Menu)
        if ui
            .web_nav_button(cx, ids!(search_trigger_btn))
            .clicked(actions)
            || ui.button(cx, ids!(mobile_menu_btn)).clicked(actions)
        {
            self.open_command_search(cx, ui);
            return;
        }
        let search_input = ui.kit_text_input(cx, ids!(cmd_search_input));
        if let Some(q) = search_input.changed(actions) {
            self.update_search_results(cx, ui, &q);
            return;
        }
        if search_input.returned(actions).is_some()
            || ui
                .kit_dialog(cx, ids!(cmd_search_dialog))
                .confirmed(actions)
        {
            if let Some(&first) = self.search_matches.first() {
                ui.kit_dialog(cx, ids!(cmd_search_dialog)).close(cx);
                self.navigate_to(cx, ui, first);
            }
            return;
        }
        let res_slots = [
            ids!(cmd_res_0),
            ids!(cmd_res_1),
            ids!(cmd_res_2),
            ids!(cmd_res_3),
            ids!(cmd_res_4),
            ids!(cmd_res_5),
        ];
        for (i, slot) in res_slots.iter().enumerate() {
            if ui.web_nav_button(cx, *slot).clicked(actions) {
                if let Some(&target) = self.search_matches.get(i) {
                    ui.kit_dialog(cx, ids!(cmd_search_dialog)).close(cx);
                    self.navigate_to(cx, ui, target);
                }
                return;
            }
        }

        // 4. Sidebar page navigation
        for page in PAGES {
            if ui.web_nav_button(cx, page.sidebar_id).clicked(actions) {
                self.navigate_to(cx, ui, page.id);
                return;
            }
        }

        // 5. Previous / Next pager buttons
        if ui.button(cx, ids!(prev_page_btn)).clicked(actions)
            || ui.button(cx, ids!(footer_prev_btn)).clicked(actions)
        {
            let target = self.active_page().prev();
            self.navigate_to(cx, ui, target);
            return;
        }
        if ui.button(cx, ids!(next_page_btn)).clicked(actions)
            || ui.button(cx, ids!(footer_next_btn)).clicked(actions)
        {
            let target = self.active_page().next();
            self.navigate_to(cx, ui, target);
            return;
        }

        // 6. Copy buttons & Subtabs & Right-rail TOC
        if ui.button(cx, ids!(copy_page_btn)).clicked(actions) {
            cx.copy_to_clipboard(self.active_page().meta().hero_code);
            ui.button(cx, ids!(copy_page_btn)).set_text(cx, "Copied");
            self.record_event(cx, ui, "Copied page DSL");
            return;
        }
        if ui.button(cx, ids!(repo_copy_btn)).clicked(actions) {
            cx.copy_to_clipboard("https://github.com/futuping/makepad-kit");
            self.record_event(cx, ui, "Copied GitHub URL");
            return;
        }
        if ui.button(cx, ids!(copy_install_btn)).clicked(actions) {
            let cargo_src = install_cargo_snippet_for(self.active_page().meta().feature);
            let src: &str = if self.install_nix_tab {
                INSTALL_NIX_SNIPPET
            } else {
                &cargo_src
            };
            cx.copy_to_clipboard(src);
            ui.button(cx, ids!(copy_install_btn)).set_text(cx, "Copied");
            return;
        }
        if ui.button(cx, ids!(copy_usage_btn)).clicked(actions) {
            cx.copy_to_clipboard(self.active_page().meta().usage_code);
            ui.button(cx, ids!(copy_usage_btn)).set_text(cx, "Copied");
            return;
        }
        if ui.web_nav_button(cx, ids!(subtab_preview)).clicked(actions) {
            self.subtab_index = 0;
            self.sync_page(cx, ui, false);
            return;
        }
        if ui.web_nav_button(cx, ids!(subtab_rust)).clicked(actions) {
            self.subtab_index = 1;
            self.sync_page(cx, ui, false);
            return;
        }
        if ui.web_nav_button(cx, ids!(subtab_specs)).clicked(actions) {
            self.subtab_index = 2;
            self.sync_page(cx, ui, false);
            return;
        }
        if ui.web_nav_button(cx, ids!(inst_tab_cargo)).clicked(actions) {
            self.install_nix_tab = false;
            self.sync_page(cx, ui, false);
            return;
        }
        if ui.web_nav_button(cx, ids!(inst_tab_nix)).clicked(actions) {
            self.install_nix_tab = true;
            self.sync_page(cx, ui, false);
            return;
        }

        let toc_ids = [
            ids!(toc_0),
            ids!(toc_1),
            ids!(toc_2),
            ids!(toc_3),
            ids!(toc_4),
        ];
        for (idx, id) in toc_ids.iter().enumerate() {
            if ui.web_nav_button(cx, *id).clicked(actions) {
                self.active_toc = idx;
                let y = self.resolve_toc_scroll_y(cx, ui, idx);
                ui.view(cx, ids!(center_scroll))
                    .set_scroll_pos(cx, dvec2(0.0, y));
                self.sync_page(cx, ui, false);
                return;
            }
        }

        // 7. Interactive Component Demos
        for (btn_id, name) in [
            (ids!(btn_hero_outline), "Button (Outline)"),
            (ids!(btn_hero_icon), "Submit Icon"),
            (ids!(btn_default), "Default"),
            (ids!(btn_secondary), "Secondary"),
            (ids!(btn_outline), "Outline"),
            (ids!(btn_ghost), "Ghost"),
            (ids!(btn_destructive), "Destructive"),
            (ids!(btn_link), "Link"),
            (ids!(btn_xs), "Extra Small"),
            (ids!(btn_sm), "Small"),
            (ids!(btn_md), "Default (32px)"),
            (ids!(btn_lg), "Large"),
            (ids!(ib_default), "IconButton Default"),
            (ids!(ib_secondary), "IconButton Secondary"),
            (ids!(ib_outline), "IconButton Outline"),
            (ids!(ib_ghost), "IconButton Ghost"),
            (ids!(ib_destructive), "IconButton Destructive"),
            (ids!(ib_xs), "IconButton 24px"),
            (ids!(ib_sm), "IconButton 28px"),
            (ids!(ib_md), "IconButton 32px"),
            (ids!(ib_lg), "IconButton 36px"),
            (ids!(ib_tipped), "Search IconButton"),
            (ids!(tip_top_btn), "Tooltip Top"),
            (ids!(tip_bottom_btn), "Tooltip Bottom"),
            (ids!(tip_right_btn), "Tooltip Right"),
        ] {
            if ui.button(cx, btn_id).clicked(actions) {
                self.record_event(cx, ui, format!("Clicked {name}"));
                return;
            }
        }

        if ui.button(cx, ids!(dlg_open_btn)).clicked(actions) {
            ui.kit_dialog(cx, ids!(rollout_dialog)).open(cx);
            self.record_event(cx, ui, "Opened Rollout Dialog");
            return;
        }
        if ui.button(cx, ids!(dlg_danger_btn)).clicked(actions) {
            ui.kit_dialog(cx, ids!(danger_dialog)).open(cx);
            self.record_event(cx, ui, "Opened Destructive Dialog");
            return;
        }
        if ui.kit_dialog(cx, ids!(rollout_dialog)).confirmed(actions) {
            self.record_event(cx, ui, "Confirmed Rollout");
            return;
        }
        if ui.kit_dialog(cx, ids!(danger_dialog)).confirmed(actions) {
            self.record_event(cx, ui, "Confirmed Delete");
            return;
        }

        if ui.button(cx, ids!(sel_reorder_btn)).clicked(actions) {
            self.select_reversed = !self.select_reversed;
            let mut opts = vec![
                SelectOption::new("us-east", "US East (Virginia)"),
                SelectOption::disabled("gov-restricted", "GovCloud (Unsupported)"),
                SelectOption::new("eu-central", "EU Central (Frankfurt)"),
                SelectOption::new("ap-tokyo", "AP Northeast (Tokyo)"),
            ];
            if self.select_reversed {
                opts.reverse();
            }
            ui.kit_select(cx, ids!(sel_default)).set_options(cx, opts);
            self.record_event(cx, ui, "Reordered Select options (ID preserved)");
            return;
        }
        if let Some(id) = ui.kit_select(cx, ids!(sel_default)).changed(actions) {
            self.record_event(cx, ui, format!("Selected {id}"));
            return;
        }

        let fld_req = ui.kit_field(cx, ids!(fld_required));
        if let Some(val) = fld_req.changed(actions) {
            if !fld_req.input().is_composing() {
                let norm = val.trim_start().replace(' ', "-").to_ascii_lowercase();
                let _ = fld_req.input().sync_external_text(cx, &norm);
                let err = if !norm.is_empty() && norm.len() < 3 {
                    "Enter at least 3 characters."
                } else {
                    ""
                };
                fld_req.set_error(cx, err);
                self.record_event(cx, ui, format!("Slug -> {norm}"));
            }
            return;
        }

        // 8. Optional `forms` & `overlays` Interactive Component Demos
        #[cfg(feature = "forms")]
        if self.handle_forms_page_actions(cx, ui, actions) {
            return;
        }
        #[cfg(feature = "overlays")]
        if self.handle_overlays_page_actions(cx, ui, actions) {
            return;
        }
        #[cfg(feature = "feedback")]
        if self.handle_feedback_page_actions(cx, ui, actions) {
            return;
        }
        #[cfg(all(feature = "forms", feature = "overlays", feature = "feedback"))]
        if self.create_project.handle_actions(cx, ui, actions) {
            return;
        }
        #[cfg(all(
            feature = "forms",
            feature = "overlays",
            feature = "feedback",
            feature = "workbench",
            feature = "data",
            feature = "dock"
        ))]
        if let Some(note) = self.data_workbench.handle_actions(cx, ui, actions) {
            self.record_event(cx, ui, note);
            return;
        }
        #[cfg(feature = "workbench")]
        if let Some(note) = self.workbench_pages.handle_actions(cx, ui, actions) {
            self.record_event(cx, ui, note);
            return;
        }
        #[cfg(feature = "data")]
        if let Some(note) = self.data_pages.handle_actions(cx, ui, actions) {
            self.record_event(cx, ui, note);
            return;
        }
        #[cfg(feature = "dock")]
        if let Some(note) = self.dock_pages.handle_actions(cx, ui, actions) {
            self.record_event(cx, ui, note);
            return;
        }
        #[cfg(feature = "graph")]
        if let Some(note) = self.graph_pages.handle_actions(cx, ui, actions) {
            self.record_event(cx, ui, note);
            return;
        }
        #[cfg(all(
            feature = "forms",
            feature = "feedback",
            feature = "workbench",
            feature = "graph",
            feature = "inspector",
            feature = "rich-text"
        ))]
        if let Some(note) = self.graph_studio.handle_actions(cx, ui, actions) {
            self.record_event(cx, ui, note);
            return;
        }
        if let Some(note) = self.inspector_pages.handle_actions(cx, ui, actions) {
            self.record_event(cx, ui, note);
            return;
        }
        #[cfg(feature = "adaptive")]
        if let Some(note) = self.adaptive_pages.handle_actions(cx, ui, actions) {
            self.record_event(cx, ui, note);
            return;
        }
        #[cfg(feature = "pickers")]
        if let Some(note) = self.pickers_pages.handle_actions(cx, ui, actions) {
            self.record_event(cx, ui, note);
            return;
        }
        if let Some(note) = self.content_input_pages.handle_actions(cx, ui, actions) {
            self.record_event(cx, ui, note);
            return;
        }
        #[cfg(all(
            feature = "forms",
            feature = "feedback",
            feature = "adaptive",
            feature = "pickers",
            feature = "dropzone"
        ))]
        if let Some(note) = self.adaptive_workspace.handle_actions(cx, ui, actions) {
            self.record_event(cx, ui, note);
            return;
        }

        // 9. Embedded Workspace Settings Block Actions
        self.handle_settings_block_actions(cx, ui, actions);
    }

    #[cfg(feature = "overlays")]
    fn sample_portal_context_entries() -> Vec<ContextMenuEntry> {
        vec![
            ContextMenuEntry::section_label("Project actions"),
            ContextMenuEntry::command("inspect", "Inspect quota").with_shortcut("⌘I"),
            ContextMenuEntry::command("duplicate", "Duplicate target").with_shortcut("⌘D"),
            ContextMenuEntry::command("archive-locked", "Archive (Locked)").disabled(),
            ContextMenuEntry::separator(),
            ContextMenuEntry::submenu(
                "share",
                "Share with team",
                vec![
                    ContextMenuEntry::command("copy-link", "Copy invite link"),
                    ContextMenuEntry::separator(),
                    ContextMenuEntry::command("scim-locked", "SCIM sync (Enterprise)").disabled(),
                    ContextMenuEntry::submenu(
                        "export",
                        "Export snapshot",
                        vec![
                            ContextMenuEntry::command("export-json", "Export JSON"),
                            ContextMenuEntry::command("export-csv", "Export CSV"),
                        ],
                    ),
                ],
            ),
            ContextMenuEntry::separator(),
            ContextMenuEntry::command("delete", "Delete project").destructive(),
        ]
    }

    #[cfg(feature = "overlays")]
    fn handle_overlays_page_actions(
        &mut self,
        cx: &mut Cx,
        ui: &WidgetRef,
        actions: &Actions,
    ) -> bool {
        // K-021 Popover demos
        let pop_hero = ui.kit_popover(cx, ids!(pop_hero));
        if ui.button(cx, ids!(pop_apply_btn)).clicked(actions) {
            let w = ui.kit_field(cx, ids!(pop_w_field)).text();
            let mw = ui.kit_field(cx, ids!(pop_maxw_field)).text();
            pop_hero.close(cx);
            ui.label(cx, ids!(pop_hero_status)).set_text(
                cx,
                &format!("popover/default · Width: {w} · Max: {mw} · LastClose: Apply"),
            );
            self.record_event(cx, ui, format!("Applied Popover ({w})"));
            return true;
        }
        if let Some(reason) = pop_hero.closed(actions) {
            let w = ui.kit_field(cx, ids!(pop_w_field)).text();
            let mw = ui.kit_field(cx, ids!(pop_maxw_field)).text();
            ui.label(cx, ids!(pop_hero_status)).set_text(
                cx,
                &format!("popover/default · Width: {w} · Max: {mw} · LastClose: {reason:?}"),
            );
            self.record_event(cx, ui, format!("Popover closed ({reason:?})"));
            return true;
        }
        if ui.button(cx, ids!(pop_trap_btn)).clicked(actions) {
            self.pop_trap_clicks += 1;
            ui.button(cx, ids!(pop_trap_btn))
                .set_text(cx, &format!("Background trap ({})", self.pop_trap_clicks));
            self.record_event(cx, ui, format!("Trap click #{}", self.pop_trap_clicks));
            return true;
        }

        if ui.button(cx, ids!(pop_scroll_jump_btn)).clicked(actions) {
            ui.view(cx, ids!(pop_scroll_demo))
                .set_scroll_pos(cx, dvec2(0.0, 160.0));
            ui.label(cx, ids!(pop_scroll_status))
                .set_text(cx, "Scrolled +160px");
            return true;
        }
        if ui.button(cx, ids!(pop_scroll_reset_btn)).clicked(actions) {
            ui.view(cx, ids!(pop_scroll_demo))
                .set_scroll_pos(cx, dvec2(0.0, 0.0));
            ui.label(cx, ids!(pop_scroll_status))
                .set_text(cx, "Scroll reset to 0px");
            return true;
        }
        for (cid, label) in [
            (ids!(pop_corner_tl), "Top-Left"),
            (ids!(pop_corner_tr), "Top-Right"),
        ] {
            if let Some(reason) = ui.kit_popover(cx, cid).closed(actions) {
                ui.label(cx, ids!(pop_scroll_status))
                    .set_text(cx, &format!("{label} closed: {reason:?}"));
                return true;
            }
        }

        if ui
            .button(cx, ids!(pop_ephemeral_delete_btn))
            .clicked(actions)
        {
            self.pop_trigger_mounted = false;
            ui.view(cx, ids!(pop_unmount_wrap)).set_visible(cx, false);
            ui.button(cx, ids!(pop_toggle_mount_btn))
                .set_text(cx, "Remount trigger");
            return true;
        }
        if ui.button(cx, ids!(pop_toggle_mount_btn)).clicked(actions) {
            self.pop_trigger_mounted = !self.pop_trigger_mounted;
            ui.view(cx, ids!(pop_unmount_wrap))
                .set_visible(cx, self.pop_trigger_mounted);
            ui.button(cx, ids!(pop_toggle_mount_btn)).set_text(
                cx,
                if self.pop_trigger_mounted {
                    "Unmount trigger"
                } else {
                    "Remount trigger"
                },
            );
            ui.label(cx, ids!(pop_unmount_status)).set_text(
                cx,
                if self.pop_trigger_mounted {
                    "popover/anchor-unmount · Trigger: Mounted"
                } else {
                    "popover/anchor-unmount · Trigger: Unmounted"
                },
            );
            return true;
        }
        if let Some(reason) = ui.kit_popover(cx, ids!(pop_ephemeral)).closed(actions) {
            ui.label(cx, ids!(pop_unmount_status))
                .set_text(cx, &format!("popover/anchor-unmount · Closed: {reason:?}"));
            self.record_event(cx, ui, format!("Ephemeral Popover -> {reason:?}"));
            return true;
        }

        // K-022 ContextMenu demos
        let ctx_hero = ui.kit_context_menu(cx, ids!(ctx_hero));
        if ui.button(cx, ids!(ctx_hero_open_btn)).clicked(actions) {
            ctx_hero.open(cx);
            self.record_event(cx, ui, "Opened ContextMenu");
            return true;
        }
        if let Some((target_id, command_id)) = ctx_hero.invoked(actions) {
            self.ctx_hero_invocations += 1;
            ui.label(cx, ids!(ctx_hero_status)).set_text(
                cx,
                &format!(
                    "context-menu/default · Invocations: {} · Last: {target_id}:{command_id}",
                    self.ctx_hero_invocations
                ),
            );
            self.record_event(cx, ui, format!("ContextMenu {target_id} -> {command_id}"));
            return true;
        }
        if let Some((target_id, reason)) = ctx_hero.dismissed(actions) {
            ui.label(cx, ids!(ctx_hero_status)).set_text(
                cx,
                &format!(
                    "context-menu/default · Invocations: {} · Dismissed({target_id}, {reason:?})",
                    self.ctx_hero_invocations
                ),
            );
            return true;
        }

        let ctx_a = ui.kit_context_menu(cx, ids!(ctx_row_a));
        let ctx_b = ui.kit_context_menu(cx, ids!(ctx_row_b));
        if ui.button(cx, ids!(ctx_open_a_btn)).clicked(actions) {
            ctx_a.open(cx);
            return true;
        }
        if ui.button(cx, ids!(ctx_open_b_btn)).clicked(actions) {
            ctx_b.open(cx);
            return true;
        }
        for ctx_ref in [&ctx_a, &ctx_b] {
            if let Some(tid) = ctx_ref.opened(actions) {
                ui.label(cx, ids!(ctx_rows_status))
                    .set_text(cx, &format!("Opened target: {tid:?}"));
                return true;
            }
            if let Some((tid, cmd)) = ctx_ref.invoked(actions) {
                ui.label(cx, ids!(ctx_rows_status))
                    .set_text(cx, &format!("Target: {tid} · Command: {cmd}"));
                self.record_event(cx, ui, format!("{tid} -> {cmd}"));
                return true;
            }
        }
        false
    }

    #[cfg(feature = "feedback")]
    fn handle_feedback_page_actions(
        &mut self,
        cx: &mut Cx,
        ui: &WidgetRef,
        actions: &Actions,
    ) -> bool {
        // K-024 Alert demos
        let alert_ok = ui.kit_alert(cx, ids!(alert_hero_success));
        let alert_err = ui.kit_alert(cx, ids!(alert_hero_err));
        if ui.button(cx, ids!(alert_restore_btn)).clicked(actions) {
            ui.widget(cx, ids!(alert_hero_success))
                .set_visible(cx, true);
            ui.label(cx, ids!(alert_hero_status)).set_text(
                cx,
                &format!(
                    "alert/default · Restored · Actions: {}",
                    self.alert_hero_actions
                ),
            );
            return true;
        }
        if alert_ok.action_clicked(actions) || alert_err.action_clicked(actions) {
            self.alert_hero_actions += 1;
            ui.label(cx, ids!(alert_hero_status)).set_text(
                cx,
                &format!(
                    "alert/default · Role::Status vs Role::Alert · Actions: {}",
                    self.alert_hero_actions
                ),
            );
            self.record_event(cx, ui, format!("Alert action #{}", self.alert_hero_actions));
            return true;
        }
        if alert_ok.dismissed(actions) {
            ui.label(cx, ids!(alert_hero_status)).set_text(
                cx,
                &format!(
                    "alert/default · Dismissed success alert · Actions: {}",
                    self.alert_hero_actions
                ),
            );
            self.record_event(cx, ui, "Dismissed Alert");
            return true;
        }

        let alert_narrow = ui.kit_alert(cx, ids!(alert_narrow));
        if let Some(scale_200) = ui.kit_switch(cx, ids!(alert_200_sw)).changed(actions) {
            let scale = if scale_200 { 2.0 } else { 1.0 };
            alert_narrow.set_font_scale(cx, scale);
            ui.label(cx, ids!(alert_narrow_status)).set_text(
                cx,
                &format!(
                    "alert/narrow-action · Wrapped: true · Scale: {}%",
                    (scale * 100.0) as u32
                ),
            );
            self.record_event(
                cx,
                ui,
                format!("Alert font scale -> {}%", (scale * 100.0) as u32),
            );
            return true;
        }
        if ui.button(cx, ids!(alert_narrow_reset_btn)).clicked(actions) {
            ui.widget(cx, ids!(alert_narrow)).set_visible(cx, true);
            return true;
        }
        if alert_narrow.action_clicked(actions) {
            self.record_event(cx, ui, "Clicked wrapped narrow Alert action");
            return true;
        }

        // K-025 Badge demos
        let badge_btn = ui.kit_badge(cx, ids!(badge_interactive_btn));
        if badge_btn.clicked(actions) {
            self.badge_btn_clicks += 1;
            ui.label(cx, ids!(badge_hero_status)).set_text(
                cx,
                &format!(
                    "badge/default · Static badges skip Tab; KitBadgeButton clicks: {}",
                    self.badge_btn_clicks
                ),
            );
            self.record_event(
                cx,
                ui,
                format!("BadgeButton click #{}", self.badge_btn_clicks),
            );
            return true;
        }
        let badge_count = ui.kit_badge(cx, ids!(badge_count));
        let mut badge_changed = false;
        if ui.button(cx, ids!(badge_set_0_btn)).clicked(actions) {
            badge_count.set_count(cx, 0);
            badge_changed = true;
        }
        if ui.button(cx, ids!(badge_set_99_btn)).clicked(actions) {
            badge_count.set_count(cx, 99);
            badge_changed = true;
        }
        if ui.button(cx, ids!(badge_set_100_btn)).clicked(actions) {
            badge_count.set_count(cx, 100);
            badge_changed = true;
        }
        if let Some(hide_zero) = ui.kit_switch(cx, ids!(badge_hide_zero_sw)).changed(actions) {
            badge_count.set_zero_policy(
                cx,
                if hide_zero {
                    BadgeZeroPolicy::HideZero
                } else {
                    BadgeZeroPolicy::ShowZero
                },
            );
            badge_changed = true;
        }
        if badge_changed {
            if let Some(d) = badge_count.display() {
                ui.label(cx, ids!(badge_overflow_status)).set_text(
                    cx,
                    &format!(
                        "badge/overflow · Visible: {} · Visual: {:?} · Accessible: {:?}",
                        d.visible, d.visual_text, d.a11y_label
                    ),
                );
            }
            return true;
        }

        // K-026 Progress demos
        let prog_hero = ui.kit_progress(cx, ids!(prog_hero));
        if ui.button(cx, ids!(prog_indet_btn)).clicked(actions) {
            prog_hero.set_indeterminate(cx, true);
            ui.label(cx, ids!(prog_hero_status)).set_text(
                cx,
                "progress/default · Mode: Indeterminate · Complete: false",
            );
            self.record_event(cx, ui, "Progress -> Indeterminate");
            return true;
        }
        if ui.button(cx, ids!(prog_40_btn)).clicked(actions) {
            prog_hero.set_value(cx, 40.0);
            ui.label(cx, ids!(prog_hero_status)).set_text(
                cx,
                "progress/default · Mode: Determinate(40%) · Complete: false",
            );
            self.record_event(cx, ui, "Progress -> 40%");
            return true;
        }
        if ui.button(cx, ids!(prog_100_btn)).clicked(actions) {
            prog_hero.set_value(cx, 100.0);
            ui.label(cx, ids!(prog_hero_status)).set_text(
                cx,
                "progress/default · Mode: Determinate(100%) · Complete: true",
            );
            self.record_event(cx, ui, "Progress -> 100% (complete)");
            return true;
        }

        let prog_rm = ui.kit_progress(cx, ids!(prog_rm));
        if let Some(rm) = ui.kit_switch(cx, ids!(prog_rm_sw)).changed(actions) {
            prog_rm.set_reduced_motion(cx, rm);
            ui.label(cx, ids!(prog_rm_status)).set_text(
                cx,
                &format!("progress/reduced-motion · ContinuousRedraw: {}", !rm),
            );
            return true;
        }

        // K-023 Toast demos
        let toaster = ui.kit_toast(cx, ids!(portal_toaster));
        let mut toast_touched = false;
        if ui.button(cx, ids!(toast_success_btn)).clicked(actions) {
            self.toast_seq += 1;
            let _ = toaster.show(
                cx,
                ToastSpec::new("toast-project", "Project workspace created")
                    .with_tone(ToastTone::Success)
                    .with_description(format!("Revision #{} committed locally.", self.toast_seq)),
            );
            toast_touched = true;
            self.record_event(cx, ui, "Enqueued Success Toast (focus preserved)");
        }
        if ui.button(cx, ids!(toast_err_btn)).clicked(actions) {
            self.toast_seq += 1;
            let _ = toaster.show(
                cx,
                ToastSpec::new(
                    format!("toast-err-{}", self.toast_seq),
                    "Deploy rollback available",
                )
                .with_tone(ToastTone::Destructive)
                .with_description("Canary metrics exceeded threshold.")
                .with_action("Undo"),
            );
            toast_touched = true;
            self.record_event(cx, ui, "Enqueued Destructive Toast with Undo");
        }
        if ui.button(cx, ids!(toast_dedup_btn)).clicked(actions) {
            self.toast_seq += 1;
            let _ = toaster.show(
                cx,
                ToastSpec::new(
                    "toast-project",
                    format!("Project updated (v{})", self.toast_seq),
                )
                .with_tone(ToastTone::Info)
                .with_description("Deduplicated in place by stable ID `toast-project`."),
            );
            toast_touched = true;
            self.record_event(cx, ui, "Deduplicated Toast `toast-project`");
        }
        if ui.button(cx, ids!(toast_burst_btn)).clicked(actions) {
            for i in 1..=5 {
                self.toast_seq += 1;
                let _ = toaster.show(
                    cx,
                    ToastSpec::new(
                        format!("burst-{}-{i}", self.toast_seq),
                        format!("Queued job #{i}"),
                    )
                    .with_tone(if i % 2 == 0 {
                        ToastTone::Info
                    } else {
                        ToastTone::Success
                    })
                    .with_duration_ms(4_000),
                );
            }
            toast_touched = true;
            self.record_event(cx, ui, "Enqueued 5 concurrent Toasts (3 visible + 2 FIFO)");
        }
        if ui.button(cx, ids!(toast_step_btn)).clicked(actions) {
            let _ = toaster.advance_time_ms(cx, 2_000);
            toast_touched = true;
        }
        if ui.button(cx, ids!(toast_clear_btn)).clicked(actions) {
            let _ = toaster.clear_all(cx);
            toast_touched = true;
        }
        if let Some(id) = toaster.action_clicked(actions) {
            self.toast_actions += 1;
            toast_touched = true;
            self.record_event(cx, ui, format!("Toast Action Undo ({id})"));
        }
        let dismissed = toaster.dismissed(actions);
        if !dismissed.is_empty() {
            self.toast_dismissed += dismissed.len();
            toast_touched = true;
        }
        if toast_touched {
            ui.label(cx, ids!(toast_hero_status)).set_text(
                cx,
                &format!(
                    "toast/default · Visible: {} · Queued: {} · Actions: {}",
                    toaster.visible_count(),
                    toaster.pending_count(),
                    self.toast_actions
                ),
            );
            ui.label(cx, ids!(toast_queue_status)).set_text(
                cx,
                &format!(
                    "toast/pause-queue · Paused: {} · Dismissed: {}",
                    toaster.is_paused(),
                    self.toast_dismissed
                ),
            );
            return true;
        }

        // K-038 EmptyState demos
        let empty = ui.kit_empty_state(cx, ids!(empty_hero));
        let mut empty_changed = false;
        if ui.button(cx, ids!(empty_mode_init_btn)).clicked(actions) {
            empty.set_kind(cx, EmptyStateKind::InitialEmpty);
            empty_changed = true;
        }
        if ui.button(cx, ids!(empty_mode_filt_btn)).clicked(actions) {
            empty.set_kind(cx, EmptyStateKind::FilteredEmpty);
            empty_changed = true;
        }
        if ui.button(cx, ids!(empty_mode_perm_btn)).clicked(actions) {
            empty.set_kind(cx, EmptyStateKind::NoPermission);
            empty_changed = true;
        }
        if ui.button(cx, ids!(empty_mode_err_btn)).clicked(actions) {
            empty.set_kind(cx, EmptyStateKind::Error);
            empty_changed = true;
        }
        if let Some(ld) = ui.kit_switch(cx, ids!(empty_loading_sw)).changed(actions) {
            empty.set_loading(cx, ld);
            empty_changed = true;
        }
        if let Some(intent) = empty.action_triggered(actions) {
            self.empty_actions += 1;
            if intent == EmptyStateActionIntent::ClearFilter {
                let _ = ui
                    .kit_text_input(cx, ids!(empty_filter_input))
                    .sync_external_text(cx, "");
            }
            empty_changed = true;
            self.record_event(cx, ui, format!("EmptyState -> {intent:?}"));
        }
        if empty_changed {
            ui.label(cx, ids!(empty_hero_status)).set_text(
                cx,
                &format!(
                    "empty-state/filtered-empty · Mode: {:?} · Loading: {} · Actions: {}",
                    empty.kind(),
                    empty.is_loading(),
                    self.empty_actions
                ),
            );
            return true;
        }
        false
    }

    #[cfg(feature = "forms")]
    fn handle_forms_page_actions(
        &mut self,
        cx: &mut Cx,
        ui: &WidgetRef,
        actions: &Actions,
    ) -> bool {
        let ta_hero = ui.kit_text_area(cx, ids!(ta_hero));
        if ui.button(cx, ids!(ta_norm_btn)).clicked(actions) {
            let trimmed = ta_hero
                .text()
                .lines()
                .map(str::trim_end)
                .collect::<Vec<_>>()
                .join("\n");
            let _ = ta_hero.sync_external_text(cx, &trimmed);
            let lines = trimmed.split('\n').count();
            ui.label(cx, ids!(ta_hero_status)).set_text(
                cx,
                &format!(
                    "text-area/default · Lines: {lines} · Submits: {}",
                    self.ta_hero_submits
                ),
            );
            self.record_event(cx, ui, "Normalized Textarea lines");
            return true;
        }
        if let Some(val) = ta_hero.changed(actions) {
            let lines = val.split('\n').count();
            ui.label(cx, ids!(ta_hero_status)).set_text(
                cx,
                &format!(
                    "text-area/default · Lines: {lines} · Submits: {}",
                    self.ta_hero_submits
                ),
            );
            return true;
        }
        if ta_hero.submitted(actions).is_some() {
            self.ta_hero_submits += 1;
            let lines = ta_hero.text().split('\n').count();
            ui.label(cx, ids!(ta_hero_status)).set_text(
                cx,
                &format!(
                    "text-area/default · Lines: {lines} · Submits: {}",
                    self.ta_hero_submits
                ),
            );
            self.record_event(cx, ui, format!("Textarea Submit #{}", self.ta_hero_submits));
            return true;
        }

        let ta_ime = ui.kit_text_area(cx, ids!(ta_ime));
        if let Some(on) = ui.kit_switch(cx, ids!(ta_shortcut_sw)).changed(actions) {
            ta_ime.set_submit_on_shortcut(on);
            self.record_event(
                cx,
                ui,
                if on {
                    "Textarea shortcut enabled"
                } else {
                    "Textarea shortcut disabled"
                },
            );
            return true;
        }
        if ta_ime.changed(actions).is_some() {
            if self.applying_ta_programmatic {
                self.ta_ime_echoes += 1;
            } else {
                self.ta_ime_changes += 1;
            }
            ui.label(cx, ids!(ta_ime_counts)).set_text(
                cx,
                &format!(
                    "Changes: {} · Submits: {} · Echoes: {}",
                    self.ta_ime_changes, self.ta_ime_submits, self.ta_ime_echoes
                ),
            );
            return true;
        }
        if ta_ime.submitted(actions).is_some() {
            self.ta_ime_submits += 1;
            ui.label(cx, ids!(ta_ime_counts)).set_text(
                cx,
                &format!(
                    "Changes: {} · Submits: {} · Echoes: {}",
                    self.ta_ime_changes, self.ta_ime_submits, self.ta_ime_echoes
                ),
            );
            self.record_event(
                cx,
                ui,
                format!("IME Textarea Submit #{}", self.ta_ime_submits),
            );
            return true;
        }

        // K-014 PasswordInput demos (strictly redacted summaries; never log plaintext)
        let pw_hero = ui.kit_password_input(cx, ids!(pw_hero));
        if ui.button(cx, ids!(pw_seed_btn)).clicked(actions) {
            pw_hero.set_text_reset(cx, "synthetic_sample_01");
            self.update_pw_hero_status(cx, ui);
            self.record_event(cx, ui, "Seeded masked synthetic password sample");
            return true;
        }
        if pw_hero.changed(actions).is_some() {
            self.update_pw_hero_status(cx, ui);
            return true;
        }
        if let Some(revealed) = pw_hero.visibility_changed(actions) {
            self.pw_hero_toggles += 1;
            self.update_pw_hero_status(cx, ui);
            self.record_event(
                cx,
                ui,
                if revealed {
                    "Password visibility -> Revealed"
                } else {
                    "Password visibility -> Masked"
                },
            );
            return true;
        }

        let pw_sel = ui.kit_password_input(cx, ids!(pw_reveal_sel));
        if ui.button(cx, ids!(pw_select_emoji_btn)).clicked(actions) {
            let txt = ui.widget(cx, ids!(pw_reveal_sel)).text();
            if let Some(start) = txt.find("👩‍💻") {
                let end = start + "👩‍💻".len();
                pw_sel.focus(cx);
                pw_sel.set_selection(
                    cx,
                    makepad_kit::makepad_widgets::makepad_draw::text::selection::Selection {
                        anchor:
                            makepad_kit::makepad_widgets::makepad_draw::text::selection::Cursor {
                                index: start,
                                prefer_next_row: false,
                            },
                        cursor:
                            makepad_kit::makepad_widgets::makepad_draw::text::selection::Cursor {
                                index: end,
                                prefer_next_row: false,
                            },
                    },
                );
            }
            self.update_pw_sel_status(cx, ui);
            self.record_event(cx, ui, "Selected ZWJ Emoji span in PasswordInput");
            return true;
        }
        if ui.button(cx, ids!(pw_reset_btn)).clicked(actions) {
            pw_sel.set_text_reset(cx, "示例 口令👩‍💻01");
            self.update_pw_sel_status(cx, ui);
            self.record_event(cx, ui, "Reset PasswordInput specimen (Masked)");
            return true;
        }
        if pw_sel.changed(actions).is_some() || pw_sel.visibility_changed(actions).is_some() {
            self.update_pw_sel_status(cx, ui);
            return true;
        }

        // K-018 SearchInput demos
        let srch_hero = ui.kit_search_input(cx, ids!(srch_hero));
        if let Some((epoch, query)) = srch_hero.queried(actions) {
            self.update_srch_hero_matches(cx, ui, epoch, &query);
            self.record_event(cx, ui, format!("SearchInput Query epoch#{epoch}"));
            return true;
        }
        if let Some(epoch) = srch_hero.cleared(actions) {
            self.update_srch_hero_matches(cx, ui, epoch, "");
            self.record_event(cx, ui, format!("SearchInput Cleared epoch#{epoch}"));
            return true;
        }

        let srch_ime = ui.kit_search_input(cx, ids!(srch_ime));
        if ui.button(cx, ids!(srch_preedit_btn)).clicked(actions) {
            srch_ime.focus(cx);
            self.pending_srch_ime_sim = Some(true);
            return true;
        }
        if ui.button(cx, ids!(srch_commit_btn)).clicked(actions) {
            srch_ime.focus(cx);
            self.pending_srch_ime_sim = Some(false);
            return true;
        }
        if ui.button(cx, ids!(srch_stale_btn)).clicked(actions) {
            let stale_epoch = srch_ime.query_epoch().saturating_sub(1);
            if stale_epoch < srch_ime.query_epoch() || srch_ime.query_epoch() == 0 {
                self.srch_ime_ignored_stale += 1;
            }
            self.update_srch_ime_status(cx, ui);
            self.record_event(cx, ui, "Ignored stale async search response");
            return true;
        }
        let mut srch_ime_touched = false;
        if srch_ime.draft_changed(actions).is_some() {
            self.srch_ime_drafts += 1;
            srch_ime_touched = true;
        }
        if srch_ime.queried(actions).is_some() {
            self.srch_ime_queries += 1;
            srch_ime_touched = true;
        }
        if srch_ime.cleared(actions).is_some() {
            self.srch_ime_clears += 1;
            srch_ime_touched = true;
        }
        if srch_ime_touched {
            self.update_srch_ime_status(cx, ui);
            return true;
        }

        // K-015 NumberInput demos
        let num_hero = ui.kit_number_input(cx, ids!(num_hero));
        if ui.button(cx, ids!(num_add_ten_btn)).clicked(actions) {
            for _ in 0..10 {
                let _ = num_hero.step_by(cx, 1);
            }
            ui.label(cx, ids!(num_hero_status)).set_text(
                cx,
                &format!(
                    "number-input/default · Committed: {} · Draft: {:?}",
                    num_hero
                        .value()
                        .map_or("None".to_owned(), |v| format!("{v}")),
                    num_hero.draft()
                ),
            );
            self.record_event(cx, ui, format!("Stepped +0.1×10 -> {}", num_hero.draft()));
            return true;
        }
        if num_hero.draft_changed(actions).is_some()
            || num_hero.committed(actions).is_some()
            || num_hero.rejected(actions).is_some()
        {
            let status_tag = if let Some(err) = num_hero.last_error() {
                format!("Rejected ({})", err.message())
            } else {
                format!(
                    "Committed: {}",
                    num_hero
                        .value()
                        .map_or("None".to_owned(), |v| format!("{v}"))
                )
            };
            ui.label(cx, ids!(num_hero_status)).set_text(
                cx,
                &format!(
                    "number-input/default · {status_tag} · Draft: {:?}",
                    num_hero.draft()
                ),
            );
            return true;
        }

        let num_partial = ui.kit_number_input(cx, ids!(num_partial));
        if ui.button(cx, ids!(num_minus_draft_btn)).clicked(actions) {
            ui.widget(cx, ids!(num_partial)).set_text(cx, "-");
            ui.label(cx, ids!(num_partial_status)).set_text(
                cx,
                &format!(
                    "Committed: {} · Draft: {:?} · Status: Incomplete draft",
                    num_partial
                        .value()
                        .map_or("None".to_owned(), |v| format!("{v}")),
                    num_partial.draft()
                ),
            );
            self.record_event(cx, ui, "Entered partial '-' draft (committed intact)");
            return true;
        }
        if ui.button(cx, ids!(num_revert_btn)).clicked(actions) {
            num_partial.revert_draft(cx);
            ui.label(cx, ids!(num_partial_status)).set_text(
                cx,
                &format!(
                    "Committed: {} · Draft: {:?} · Status: Reverted",
                    num_partial
                        .value()
                        .map_or("None".to_owned(), |v| format!("{v}")),
                    num_partial.draft()
                ),
            );
            self.record_event(cx, ui, "Reverted NumberInput draft");
            return true;
        }
        if num_partial.draft_changed(actions).is_some()
            || num_partial.committed(actions).is_some()
            || num_partial.rejected(actions).is_some()
        {
            let st = match num_partial.last_error() {
                Some(e) => e.message(),
                None => "OK".to_owned(),
            };
            ui.label(cx, ids!(num_partial_status)).set_text(
                cx,
                &format!(
                    "Committed: {} · Draft: {:?} · Status: {st}",
                    num_partial
                        .value()
                        .map_or("None".to_owned(), |v| format!("{v}")),
                    num_partial.draft()
                ),
            );
            return true;
        }

        // K-016 RadioGroup demos
        let rg_hero = ui.kit_radio_group(cx, ids!(rg_hero));
        if let Some(id) = rg_hero.changed(actions) {
            ui.label(cx, ids!(rg_hero_status))
                .set_text(cx, &format!("radio-group/default · SelectedId: {id:?}"));
            self.record_event(cx, ui, format!("RadioGroup -> {id}"));
            return true;
        }

        let rg_dup = ui.kit_radio_group(cx, ids!(rg_dup));
        if ui.button(cx, ids!(rg_drop_active_btn)).clicked(actions) {
            let cur = rg_dup.selected_id();
            let all_opts = vec![
                SelectOption::new("seat-u7", "Lee (Team Member)"),
                SelectOption::disabled("seat-locked", "Archived Seat (Disabled)"),
                SelectOption::new("seat-u9", "Lee (Team Member)"),
            ];
            let filtered: Vec<SelectOption> = all_opts
                .into_iter()
                .filter(|o| Some(o.id.as_str()) != cur.as_deref())
                .collect();
            self.applying_rg_programmatic = true;
            rg_dup.set_options(cx, filtered);
            self.applying_rg_programmatic = false;
            ui.label(cx, ids!(rg_dup_status)).set_text(
                cx,
                &format!(
                    "ID: {:?} · Echoes: {}",
                    rg_dup.selected_id().unwrap_or_else(|| "None".to_owned()),
                    self.rg_dup_echoes
                ),
            );
            self.record_event(cx, ui, "Removed active RadioGroup option (Echoes: 0)");
            return true;
        }
        if ui.button(cx, ids!(rg_restore_opts_btn)).clicked(actions) {
            self.applying_rg_programmatic = true;
            rg_dup.set_options(
                cx,
                vec![
                    SelectOption::new("seat-u7", "Lee (Team Member)"),
                    SelectOption::disabled("seat-locked", "Archived Seat (Disabled)"),
                    SelectOption::new("seat-u9", "Lee (Team Member)"),
                ],
            );
            let _ = rg_dup.set_selected_id(cx, "seat-u7");
            self.applying_rg_programmatic = false;
            ui.label(cx, ids!(rg_dup_status)).set_text(
                cx,
                &format!("ID: \"seat-u7\" · Echoes: {}", self.rg_dup_echoes),
            );
            return true;
        }
        if let Some(id) = rg_dup.changed(actions) {
            if self.applying_rg_programmatic {
                self.rg_dup_echoes += 1;
            }
            ui.label(cx, ids!(rg_dup_status))
                .set_text(cx, &format!("ID: {id:?} · Echoes: {}", self.rg_dup_echoes));
            self.record_event(cx, ui, format!("Selected seat {id}"));
            return true;
        }

        // K-017 Slider demos
        let sl_hero = ui.kit_slider(cx, ids!(sl_hero));
        let mut sl_hero_touched = false;
        if sl_hero.preview(actions).is_some() {
            self.sl_hero_previews += 1;
            sl_hero_touched = true;
        }
        if let Some(c) = sl_hero.committed(actions) {
            self.sl_hero_commits += 1;
            sl_hero_touched = true;
            self.record_event(cx, ui, format!("Slider committed {c}"));
        }
        if sl_hero.cancelled(actions).is_some() {
            self.sl_hero_canceled += 1;
            sl_hero_touched = true;
        }
        if sl_hero_touched {
            ui.label(cx, ids!(sl_hero_val))
                .set_text(cx, &format!("{} days", sl_hero.display_value()));
            ui.label(cx, ids!(sl_hero_status)).set_text(
                cx,
                &format!(
                    "slider/default · Previews: {} · Commits: {} · Canceled: {}",
                    self.sl_hero_previews, self.sl_hero_commits, self.sl_hero_canceled
                ),
            );
            return true;
        }

        let sl_tx = ui.kit_slider(cx, ids!(sl_tx));
        let mut sl_tx_touched = false;
        if sl_tx.preview(actions).is_some() {
            sl_tx_touched = true;
        }
        if sl_tx.committed(actions).is_some() {
            self.sl_tx_commits += 1;
            sl_tx_touched = true;
        }
        if sl_tx.cancelled(actions).is_some() {
            self.sl_tx_canceled += 1;
            sl_tx_touched = true;
        }
        if sl_tx_touched {
            ui.label(cx, ids!(sl_tx_status)).set_text(
                cx,
                &format!(
                    "Display: {} · Committed: {} · Commits: {} · Canceled: {}",
                    sl_tx.display_value(),
                    sl_tx.value(),
                    self.sl_tx_commits,
                    self.sl_tx_canceled
                ),
            );
            return true;
        }

        // K-019 Combobox demos
        let cb_hero = ui.kit_combo_box(cx, ids!(cb_hero));
        if let Some(ctrl_on) = ui.kit_switch(cx, ids!(cb_ctrl_sw)).changed(actions) {
            cb_hero.set_controlled(ctrl_on);
            self.update_cb_hero_status(cx, ui, None);
            return true;
        }
        if ui.button(cx, ids!(cb_legacy_btn)).clicked(actions) {
            self.applying_cb_programmatic = true;
            let _ = cb_hero.restore_selected_id(cx, "u-legacy", None);
            self.applying_cb_programmatic = false;
            self.update_cb_hero_status(cx, ui, Some("Rolled back u-legacy"));
            self.record_event(cx, ui, "Rolled back disabled u-legacy (Echoes: 0)");
            return true;
        }
        if let Some(id) = cb_hero.changed(actions) {
            if self.applying_cb_programmatic {
                self.cb_hero_echoes += 1;
            } else if cb_hero.controlled() {
                if id == "u9" {
                    self.update_cb_hero_status(cx, ui, Some("Host rejected u9"));
                    self.record_event(cx, ui, "Rejected u9 (kept current owner)");
                    return true;
                }
                self.applying_cb_programmatic = true;
                if id.is_empty() {
                    let _ = cb_hero.restore_selected_id(cx, "", None);
                } else {
                    let _ = cb_hero.set_selected_id(cx, &id);
                }
                self.applying_cb_programmatic = false;
            }
            self.update_cb_hero_status(cx, ui, None);
            self.record_event(cx, ui, format!("Combobox -> {id:?}"));
            return true;
        }
        if cb_hero.cleared(actions).is_some() {
            self.update_cb_hero_status(cx, ui, None);
            return true;
        }

        let cb_async = ui.kit_combo_box(cx, ids!(cb_async));
        if ui.button(cx, ids!(cb_sim_ba_btn)).clicked(actions) {
            cb_async.close(cx);
            let mut ticket_a_opt = None;
            let mut ticket_b_opt = None;
            let _ = cx.capture_actions(|cx| {
                ticket_a_opt = cb_async.query_by_user(cx, "al");
                ticket_b_opt = cb_async.query_by_user(cx, "Lee");
            });
            if let (Some(ticket_a), Some(ticket_b)) = (ticket_a_opt, ticket_b_opt) {
                let _ = cb_async.apply_async_results(
                    cx,
                    &ticket_b,
                    Self::sample_async_combo_members("lee"),
                );
                if cb_async
                    .apply_async_results(
                        cx,
                        &ticket_a,
                        vec![SelectOption::new("stale-a", "Stale Alpha")],
                    )
                    .is_err()
                {
                    self.cb_async_ignored_stale += 1;
                }
                if cb_async
                    .apply_async_error(cx, &ticket_a, "Stale A timeout", true)
                    .is_err()
                {
                    self.cb_async_ignored_stale += 1;
                }
            }
            self.update_cb_async_status(cx, ui);
            self.record_event(cx, ui, "Resolved B first; rejected late A result & error");
            return true;
        }
        if ui.button(cx, ids!(cb_sim_err_btn)).clicked(actions) {
            cb_async.close(cx);
            let mut ticket_opt = None;
            let _ = cx.capture_actions(|cx| {
                ticket_opt = cb_async.open(cx);
            });
            if let Some(ticket) = ticket_opt {
                let _ =
                    cb_async.apply_async_error(cx, &ticket, "Directory lookup timed out.", true);
            }
            self.update_cb_async_status(cx, ui);
            self.record_event(cx, ui, "Injected retryable Combobox error");
            return true;
        }
        if ui.button(cx, ids!(cb_sim_empty_btn)).clicked(actions) {
            cb_async.close(cx);
            let mut ticket_opt = None;
            let _ = cx.capture_actions(|cx| {
                ticket_opt = cb_async.open(cx);
            });
            if let Some(ticket) = ticket_opt {
                let _ = cb_async.apply_async_results(cx, &ticket, Vec::new());
            }
            self.update_cb_async_status(cx, ui);
            self.record_event(cx, ui, "Applied empty Combobox dataset");
            return true;
        }
        if let Some(retry_ticket) = cb_async.retry_requested(actions) {
            self.cb_async_retries += 1;
            let _ = cb_async.apply_async_results(
                cx,
                &retry_ticket,
                Self::sample_async_combo_members(&retry_ticket.query_text),
            );
            self.update_cb_async_status(cx, ui);
            self.record_event(cx, ui, format!("Combobox Retry #{}", self.cb_async_retries));
            return true;
        }
        if let Some(ticket) = cb_async.queried(actions) {
            let _ = cb_async.apply_async_results(
                cx,
                &ticket,
                Self::sample_async_combo_members(&ticket.query_text),
            );
            self.update_cb_async_status(cx, ui);
            return true;
        }
        if cb_async.changed(actions).is_some() || cb_async.cleared(actions).is_some() {
            self.update_cb_async_status(cx, ui);
            return true;
        }

        // K-020 Form demos (`form/default`, `form/reject-submit`)
        let form_hero = ui.kit_form(cx, ids!(form_hero));
        if ui.button(cx, ids!(form_offscreen_err_btn)).clicked(actions) {
            ui.kit_field(cx, ids!(form_name))
                .input()
                .set_text_reset(cx, "");
            ui.view(cx, ids!(form_hero.body))
                .set_scroll_pos(cx, dvec2(0.0, 260.0));
            ui.kit_number_input(cx, ids!(form_quota)).focus(cx);
            self.update_form_hero_status(cx, ui, Some("Cleared top Name & scrolled to bottom"));
            self.record_event(cx, ui, "Prepared off-screen first-invalid Name");
            return true;
        }
        if ui.button(cx, ids!(form_resolve_ok_btn)).clicked(actions) {
            if let Some(ticket) = self.form_hero_pending_ticket.take() {
                if form_hero.complete_submit_success(cx, &ticket).is_ok() {
                    self.form_hero_commits += 1;
                    self.update_form_hero_status(cx, ui, Some("Resolved in-flight submit"));
                    self.record_event(cx, ui, format!("Form Committed#{}", self.form_hero_commits));
                }
            }
            return true;
        }
        if let Some(ticket) = form_hero.submitted(actions) {
            self.form_hero_requests += 1;
            let hold = ui.kit_switch(cx, ids!(form_hold_sw)).checked();
            if hold {
                self.form_hero_pending_ticket = Some(ticket);
                self.update_form_hero_status(cx, ui, Some("In-flight (locked)"));
                self.record_event(cx, ui, "Form Submit in-flight (click Resolve OK)");
            } else {
                let _ = form_hero.complete_submit_success(cx, &ticket);
                self.form_hero_commits += 1;
                self.update_form_hero_status(cx, ui, Some("Saved"));
                self.record_event(cx, ui, format!("Form Committed#{}", self.form_hero_commits));
            }
            return true;
        }
        if let Some((first_bad, _)) = form_hero.validation_failed(actions) {
            self.update_form_hero_status(
                cx,
                ui,
                Some(&format!("Scrolled & focused first invalid `{first_bad}`")),
            );
            self.record_event(cx, ui, format!("Form first invalid -> {first_bad}"));
            return true;
        }
        if form_hero.cancelled(actions).is_some() {
            self.form_hero_pending_ticket = None;
            self.update_form_hero_status(
                cx,
                ui,
                Some("Rolled back committed snapshot (eu-legacy & u-legacy)"),
            );
            self.record_event(cx, ui, "Form Cancelled (Echoes: 0)");
            return true;
        }
        if form_hero.field_changed(actions).is_some() {
            self.update_form_hero_status(cx, ui, None);
            return true;
        }

        let form_reject = ui.kit_form(cx, ids!(form_reject));
        if ui.button(cx, ids!(form_sim_stale_btn)).clicked(actions) {
            let fake_ticket = self
                .form_reject_last_ticket
                .clone()
                .unwrap_or(FormSubmitTicket {
                    form_epoch: 0,
                    submit_seq: 0,
                    draft_revision: 0,
                    values: std::collections::BTreeMap::new(),
                });
            if form_reject
                .complete_submit_success(cx, &fake_ticket)
                .is_err()
            {
                self.form_reject_ignored_stale += 1;
            }
            self.update_form_reject_status(cx, ui, "Rejected stale response (draft intact)");
            self.record_event(cx, ui, "Rejected stale FormSubmitTicket");
            return true;
        }
        if let Some(ticket) = form_reject.submitted(actions) {
            self.form_reject_requests += 1;
            self.form_reject_last_ticket = Some(ticket.clone());
            let slug = ticket.values.get("slug").map(String::as_str).unwrap_or("");
            if slug == "taken" {
                let _ = form_reject.complete_submit_failure(
                    cx,
                    &ticket,
                    Some("Handle conflict in organization.".to_owned()),
                    &[(
                        "slug".to_owned(),
                        "Handle `taken` is already reserved.".to_owned(),
                    )],
                );
                self.update_form_reject_status(cx, ui, "Server rejected `taken` (draft preserved)");
                self.record_event(cx, ui, "Form server reject preserved draft");
            } else {
                let _ = form_reject.complete_submit_success(cx, &ticket);
                self.update_form_reject_status(cx, ui, "Accepted unique handle");
                self.record_event(cx, ui, format!("Form accepted `{slug}`"));
            }
            return true;
        }
        if form_reject.validation_failed(actions).is_some()
            || form_reject.cancelled(actions).is_some()
            || form_reject.field_changed(actions).is_some()
        {
            self.update_form_reject_status(cx, ui, "Updated");
            return true;
        }
        false
    }

    #[cfg(feature = "forms")]
    fn update_pw_hero_status(&self, cx: &mut Cx, ui: &WidgetRef) {
        let pw = ui.kit_password_input(cx, ids!(pw_hero));
        let mode = if pw.is_revealed() {
            "Revealed"
        } else {
            "Masked"
        };
        ui.label(cx, ids!(pw_hero_status)).set_text(
            cx,
            &format!(
                "password-input/default · Summary: {} · {mode} · Toggles: {}",
                pw.redacted_summary(),
                self.pw_hero_toggles
            ),
        );
    }

    #[cfg(feature = "forms")]
    fn update_pw_sel_status(&self, cx: &mut Cx, ui: &WidgetRef) {
        let pw = ui.kit_password_input(cx, ids!(pw_reveal_sel));
        let mode = if pw.is_revealed() {
            "Revealed"
        } else {
            "Masked"
        };
        let sel_chars = pw.selected_text().chars().count();
        ui.label(cx, ids!(pw_sel_status)).set_text(
            cx,
            &format!(
                "Summary: {} · {mode} · SelectedChars: {sel_chars}",
                pw.redacted_summary()
            ),
        );
    }

    #[cfg(feature = "forms")]
    fn update_srch_hero_matches(&self, cx: &mut Cx, ui: &WidgetRef, epoch: u64, query: &str) {
        const MEMBERS: &[&str] = &[
            "Lee (u7 · Core)",
            "Lee (u9 · Security)",
            "陈默 (u12 · Infra)",
            "Priya Nair (u15 · Design)",
        ];
        let q = query.trim().to_lowercase();
        let hits: Vec<&str> = MEMBERS
            .iter()
            .copied()
            .filter(|m| q.is_empty() || m.to_lowercase().contains(&q))
            .collect();
        let list_str = if hits.is_empty() {
            "Matches (0): No members matched.".to_owned()
        } else {
            format!("Matches ({}): {}", hits.len(), hits.join(" · "))
        };
        ui.label(cx, ids!(srch_hero_matches))
            .set_text(cx, &list_str);
        ui.label(cx, ids!(srch_hero_status)).set_text(
            cx,
            &format!(
                "search-input/default · Epoch: {epoch} · ActiveQuery: {:?}",
                query.trim()
            ),
        );
    }

    #[cfg(feature = "forms")]
    fn sample_async_combo_members(query: &str) -> Vec<SelectOption> {
        let all = [
            SelectOption::new("dir-u7", "Lee (Core Platform)"),
            SelectOption::new("dir-u9", "Lee (Security Ops)"),
            SelectOption::new("dir-u12", "陈默 · Chen Mo"),
            SelectOption::new("dir-u15", "Priya Nair"),
            SelectOption::disabled("dir-archived", "Archived Bot (Disabled)"),
        ];
        let needle = query.trim().to_lowercase();
        if needle.is_empty() {
            return all.to_vec();
        }
        all.into_iter()
            .filter(|o| o.label.to_lowercase().contains(&needle))
            .collect()
    }

    #[cfg(feature = "forms")]
    fn update_cb_hero_status(&self, cx: &mut Cx, ui: &WidgetRef, note: Option<&str>) {
        let cb = ui.kit_combo_box(cx, ids!(cb_hero));
        let suffix = note.map_or_else(String::new, |n| format!(" · {n}"));
        ui.label(cx, ids!(cb_hero_status)).set_text(
            cx,
            &format!(
                "combo-box/default · Selected: {:?} ({:?}) · Echoes: {}{suffix}",
                cb.selected_id(),
                cb.selected_label(),
                self.cb_hero_echoes
            ),
        );
    }

    #[cfg(feature = "forms")]
    fn init_forms_demo(&self, cx: &mut Cx, ui: &WidgetRef) {
        let form_hero = ui.kit_form(cx, ids!(form_hero));
        // Deliberately register `quota` first and `name` last to prove visual focus-order sorting!
        form_hero.register_field(
            cx,
            "quota",
            ids!(form_quota),
            Some(std::rc::Rc::new(|v, _| {
                let parsed = v.trim().parse::<f64>().ok()?;
                (!(1.0..=500.0).contains(&parsed))
                    .then(|| "Quota must be between 1 and 500 GiB.".to_owned())
            })),
        );
        form_hero.bind_error_label(cx, "quota", ids!(form_quota_err));
        form_hero.register_field(
            cx,
            "owner",
            ids!(form_owner),
            Some(std::rc::Rc::new(|v, _| {
                v.trim()
                    .is_empty()
                    .then(|| "Select a project owner.".to_owned())
            })),
        );
        form_hero.bind_error_label(cx, "owner", ids!(form_owner_err));
        form_hero.register_field(cx, "region", ids!(form_region), None);
        form_hero.register_field(
            cx,
            "slug",
            ids!(form_slug),
            Some(std::rc::Rc::new(|v, _| {
                let ok = v.len() >= 3
                    && v.chars()
                        .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-');
                (!ok).then(|| "Use 3+ lowercase letters, digits, or hyphens.".to_owned())
            })),
        );
        form_hero.register_field(
            cx,
            "name",
            ids!(form_name),
            Some(std::rc::Rc::new(|v, _| {
                v.trim()
                    .is_empty()
                    .then(|| "Project name is required.".to_owned())
            })),
        );

        let form_reject = ui.kit_form(cx, ids!(form_reject));
        form_reject.register_field(
            cx,
            "slug",
            ids!(form_rej_slug),
            Some(std::rc::Rc::new(|v, _| {
                let ok = v.len() >= 3
                    && v.chars()
                        .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-');
                (!ok).then(|| "Use 3+ lowercase letters, digits, or hyphens.".to_owned())
            })),
        );
        form_reject.register_field(cx, "note", ids!(form_rej_note), None);
    }

    #[cfg(feature = "forms")]
    fn update_form_hero_status(&self, cx: &mut Cx, ui: &WidgetRef, note: Option<&str>) {
        let form = ui.kit_form(cx, ids!(form_hero));
        let state_tag = if form.is_submitting() {
            "Submitting"
        } else if form.is_dirty() {
            "Dirty"
        } else {
            "Clean"
        };
        let suffix = note.map_or_else(String::new, |n| format!(" · {n}"));
        ui.label(cx, ids!(form_hero_status)).set_text(
            cx,
            &format!(
                "form/default · {state_tag} · Committed#{} · Requests: {} · Echoes: {}{suffix}",
                self.form_hero_commits, self.form_hero_requests, self.form_hero_echoes
            ),
        );
    }

    #[cfg(feature = "forms")]
    fn update_form_reject_status(&self, cx: &mut Cx, ui: &WidgetRef, note: &str) {
        ui.label(cx, ids!(form_reject_status)).set_text(
            cx,
            &format!(
                "form/reject-submit · {note} · Requests: {} · IgnoredStale: {}",
                self.form_reject_requests, self.form_reject_ignored_stale
            ),
        );
    }

    #[cfg(feature = "forms")]
    fn update_cb_async_status(&self, cx: &mut Cx, ui: &WidgetRef) {
        let cb = ui.kit_combo_box(cx, ids!(cb_async));
        let st = match cb.load_state() {
            ComboBoxLoadState::Idle => "Idle".to_owned(),
            ComboBoxLoadState::Loading { .. } => "Loading".to_owned(),
            ComboBoxLoadState::Error { message, .. } => format!("Error({message})"),
        };
        ui.label(cx, ids!(cb_async_status)).set_text(
            cx,
            &format!(
                "combo-box/stale-results · Epoch: {} · State: {st} · IgnoredStale: {} · Retries: {}",
                cb.instance_epoch(),
                self.cb_async_ignored_stale,
                self.cb_async_retries
            ),
        );
    }

    #[cfg(feature = "forms")]
    fn update_srch_ime_status(&self, cx: &mut Cx, ui: &WidgetRef) {
        let epoch = ui.kit_search_input(cx, ids!(srch_ime)).query_epoch();
        ui.label(cx, ids!(srch_ime_status)).set_text(
            cx,
            &format!(
                "Drafts: {} · Queries: {} · Clears: {} · Epoch: {epoch} · IgnoredStale: {}",
                self.srch_ime_drafts,
                self.srch_ime_queries,
                self.srch_ime_clears,
                self.srch_ime_ignored_stale
            ),
        );
    }

    fn handle_settings_block_actions(&mut self, cx: &mut Cx, ui: &WidgetRef, actions: &Actions) {
        if self.applying_programmatic {
            self.echo_count += 1;
            return;
        }

        if ui.button(cx, ids!(blk_copy_id_btn)).clicked(actions) {
            cx.copy_to_clipboard("ws_01J9MAKEPADKIT");
            self.sync_settings_status(cx, ui, "Copied workspace ID ws_01J9MAKEPADKIT.");
            self.record_event(cx, ui, "Copied Workspace ID");
            return;
        }

        let name_field = ui.kit_field(cx, ids!(blk_name_field));
        if let Some(val) = name_field.changed(actions) {
            self.draft.name = val;
            let _ = self.validate_settings(cx, ui);
            self.sync_settings_status(cx, ui, "Updated workspace name draft.");
        }

        let slug_field = ui.kit_field(cx, ids!(blk_slug_field));
        if let Some(val) = slug_field.changed(actions) {
            if !slug_field.input().is_composing() {
                let norm = val.trim_start().replace(' ', "-").to_ascii_lowercase();
                let _ = slug_field.input().sync_external_text(cx, &norm);
                self.draft.slug = norm;
            } else {
                self.draft.slug = val;
            }
            let _ = self.validate_settings(cx, ui);
            self.sync_settings_status(cx, ui, "Normalized workspace handle.");
        }

        if let Some(id) = ui.kit_select(cx, ids!(blk_region_select)).changed(actions) {
            self.draft.region_id = id;
            self.sync_settings_status(cx, ui, "Updated target data region.");
        }
        if let Some(id) = ui.kit_select(cx, ids!(blk_channel_select)).changed(actions) {
            self.draft.channel_id = id;
            self.sync_settings_status(cx, ui, "Updated release channel.");
        }

        if let Some(all_on) = ui
            .kit_check_box(cx, ids!(blk_all_alerts_cb))
            .changed(actions)
        {
            self.draft.sec_alerts = all_on;
            self.draft.bill_alerts = all_on;
            ui.kit_check_box(cx, ids!(blk_sec_alerts_cb))
                .set_checked(cx, all_on);
            ui.kit_check_box(cx, ids!(blk_bill_alerts_cb))
                .set_checked(cx, all_on);
            self.sync_settings_status(cx, ui, "Updated all notification scopes.");
        }
        for (cid, is_sec) in [
            (ids!(blk_sec_alerts_cb), true),
            (ids!(blk_bill_alerts_cb), false),
        ] {
            if let Some(checked) = ui.kit_check_box(cx, cid).changed(actions) {
                if is_sec {
                    self.draft.sec_alerts = checked;
                } else {
                    self.draft.bill_alerts = checked;
                }
                let parent = match (self.draft.sec_alerts, self.draft.bill_alerts) {
                    (true, true) => CheckBoxState::Checked,
                    (false, false) => CheckBoxState::Unchecked,
                    _ => CheckBoxState::Mixed,
                };
                ui.kit_check_box(cx, ids!(blk_all_alerts_cb))
                    .set_state(cx, parent);
                self.sync_settings_status(cx, ui, "Updated notification scope.");
            }
        }

        if let Some(sso) = ui
            .kit_check_box(cx, ids!(blk_sso_ready_cb))
            .changed(actions)
        {
            self.draft.sso_ready = sso;
            if !sso && self.draft.two_fa {
                self.draft.two_fa = false;
                ui.kit_switch(cx, ids!(blk_two_fa_sw))
                    .set_checked(cx, false);
                self.sync_settings_status(cx, ui, "SSO unenrolled; hardware 2FA turned off.");
            } else {
                self.sync_settings_status(
                    cx,
                    ui,
                    if sso {
                        "SSO enrolled. Hardware 2FA can now be enabled."
                    } else {
                        "Enroll SSO & hardware key before enabling 2FA."
                    },
                );
            }
        }

        if let Some(backups) = ui.kit_switch(cx, ids!(blk_backups_sw)).changed(actions) {
            self.draft.backups = backups;
            self.sync_settings_status(cx, ui, "Updated daily backup schedule.");
        }

        if let Some(want_2fa) = ui.kit_switch(cx, ids!(blk_two_fa_sw)).changed(actions) {
            if want_2fa && !self.draft.sso_ready {
                ui.kit_switch(cx, ids!(blk_two_fa_sw))
                    .set_checked(cx, false);
                self.sync_settings_status(
                    cx,
                    ui,
                    "Blocked: check 'Hardware key & SSO enrolled' before enabling 2FA.",
                );
            } else {
                self.draft.two_fa = want_2fa;
                ui.kit_switch(cx, ids!(blk_two_fa_sw))
                    .set_checked(cx, want_2fa);
                self.sync_settings_status(cx, ui, "Updated hardware 2FA policy.");
            }
        }

        if ui.button(cx, ids!(blk_cancel_btn)).clicked(actions) {
            if self.draft == self.committed {
                let snap = self.committed.clone();
                self.apply_settings_snapshot_to_widgets(cx, ui, &snap);
                self.sync_settings_status(cx, ui, "No unsaved edits to discard.");
            } else {
                ui.kit_dialog(cx, ids!(blk_discard_dialog)).open(cx);
            }
        }

        if ui.button(cx, ids!(blk_save_btn)).clicked(actions) {
            if !self.validate_settings(cx, ui) {
                if ui.kit_field(cx, ids!(blk_name_field)).input().invalid() {
                    ui.kit_field(cx, ids!(blk_name_field)).input().focus(cx);
                } else {
                    ui.kit_field(cx, ids!(blk_slug_field)).input().focus(cx);
                }
                self.sync_settings_status(cx, ui, "Fix validation errors before saving.");
            } else if self.draft == self.committed {
                self.sync_settings_status(cx, ui, "No changes to save.");
            } else {
                let staged = format!(
                    "Staged: {} ({}) · region={} · channel={} · 2fa={}",
                    self.draft.name,
                    self.draft.slug,
                    self.draft.region_id,
                    self.draft.channel_id,
                    if self.draft.two_fa { "on" } else { "off" }
                );
                ui.label(cx, ids!(blk_dlg_summary)).set_text(cx, &staged);
                let _ = ui
                    .kit_select(cx, ids!(blk_dlg_rollout))
                    .restore_selected_id(cx, &self.committed.rollout_id);
                ui.kit_dialog(cx, ids!(blk_save_dialog)).open(cx);
            }
        }

        if ui
            .kit_dialog(cx, ids!(blk_discard_dialog))
            .confirmed(actions)
        {
            let snap = self.committed.clone();
            self.draft = snap.clone();
            self.apply_settings_snapshot_to_widgets(cx, ui, &snap);
            self.sync_settings_status(cx, ui, "Reverted all edits to last committed snapshot.");
            self.record_event(cx, ui, "Discarded Settings edits");
        }

        if ui.kit_dialog(cx, ids!(blk_save_dialog)).confirmed(actions) {
            let rollout = ui
                .kit_select(cx, ids!(blk_dlg_rollout))
                .selected_id()
                .unwrap_or_else(|| "immediate".to_owned());
            self.draft.rollout_id = rollout;
            self.committed = self.draft.clone();
            self.commit_seq += 1;
            self.sync_settings_status(cx, ui, "Applied workspace settings update.");
            self.record_event(cx, ui, format!("Committed#{}", self.commit_seq));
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn portal_catalog_has_unique_pages_and_non_empty_numbered_snippets() {
        assert_eq!(PageId::ALL.len(), PAGES.len());
        for (index, &page) in PageId::ALL.iter().enumerate() {
            let meta = page.meta();
            assert_eq!(page.index(), index, "duplicate page {page:?}");
            assert_eq!(meta.id, page);
            assert_eq!(page.next().prev(), page);
            assert_eq!(
                PageId::from_slug(meta.slug),
                Some(page),
                "slug {} must round-trip",
                meta.slug
            );
            assert_eq!(
                PageId::from_slug(&format!("#{}", meta.slug)),
                Some(page),
                "hash #{} must round-trip",
                meta.slug
            );
            assert!(!meta.default_case_id.is_empty());
            assert!(!meta.sidebar_id.is_empty() && !meta.container_id.is_empty());
            for earlier in &PAGES[..index] {
                assert_ne!(earlier.sidebar_id, meta.sidebar_id);
                assert_ne!(earlier.container_id, meta.container_id);
                assert_ne!(earlier.slug, meta.slug);
            }
            assert!(!meta.title.is_empty());
            assert!(!meta.lead.is_empty());
            assert!(!meta.hero_code.is_empty());
            assert!(!meta.usage_code.is_empty());
            let (nums, body) = with_line_numbers(meta.hero_code);
            assert_eq!(nums.lines().count(), body.lines().count());
            if let Some(feat) = meta.feature {
                let cargo_toml = install_cargo_snippet_for(Some(feat));
                for token in feat.split(',') {
                    assert!(cargo_toml.contains(token.trim()));
                }
            }
        }
        assert_eq!(PageId::from_slug("#does-not-exist"), None);
        assert_eq!(PageId::from_slug("text-input"), Some(PageId::Input));
        assert_eq!(PageId::from_slug("check-box"), Some(PageId::Checkbox));
        #[cfg(feature = "forms")]
        {
            assert_eq!(
                PageId::from_slug("password-input"),
                Some(PageId::PasswordInput)
            );
            assert_eq!(
                PageId::PasswordInput.meta().default_case_id,
                "password-input/default"
            );
            assert_eq!(PageId::from_slug("search-input"), Some(PageId::SearchInput));
            assert_eq!(
                PageId::SearchInput.meta().default_case_id,
                "search-input/default"
            );
            assert_eq!(PageId::from_slug("text-area"), Some(PageId::Textarea));
            assert_eq!(PageId::Textarea.meta().default_case_id, "text-area/default");
            assert_eq!(PageId::Textarea.meta().feature, Some("forms"));
            assert_eq!(PageId::from_slug("number-input"), Some(PageId::NumberInput));
            assert_eq!(PageId::from_slug("radio-group"), Some(PageId::RadioGroup));
            assert_eq!(PageId::from_slug("slider"), Some(PageId::Slider));
            assert_eq!(PageId::from_slug("combobox"), Some(PageId::Combobox));
            assert_eq!(PageId::from_slug("combo-box"), Some(PageId::Combobox));
            assert_eq!(PageId::Combobox.meta().default_case_id, "combo-box/default");
            assert_eq!(PageId::Combobox.meta().feature, Some("forms"));
            assert_eq!(PageId::from_slug("form"), Some(PageId::Form));
            assert_eq!(PageId::from_slug("kitform"), Some(PageId::Form));
            assert_eq!(PageId::Form.meta().default_case_id, "form/default");
            assert_eq!(PageId::Form.meta().feature, Some("forms"));
            assert!(PageId::component_count() >= 20);
        }
        #[cfg(feature = "overlays")]
        {
            assert_eq!(PageId::from_slug("context-menu"), Some(PageId::ContextMenu));
            assert_eq!(
                PageId::ContextMenu.meta().default_case_id,
                "context-menu/default"
            );
            assert_eq!(PageId::ContextMenu.meta().feature, Some("overlays"));
            assert_eq!(PageId::from_slug("popover"), Some(PageId::Popover));
            assert_eq!(PageId::Popover.meta().default_case_id, "popover/default");
            assert_eq!(PageId::Popover.meta().feature, Some("overlays"));
        }
        #[cfg(feature = "feedback")]
        {
            assert_eq!(PageId::from_slug("alert"), Some(PageId::Alert));
            assert_eq!(PageId::Alert.meta().default_case_id, "alert/default");
            assert_eq!(PageId::Alert.meta().feature, Some("feedback"));
            assert_eq!(PageId::from_slug("badge"), Some(PageId::Badge));
            assert_eq!(PageId::Badge.meta().default_case_id, "badge/default");
            assert_eq!(PageId::from_slug("empty-state"), Some(PageId::EmptyState));
            assert_eq!(PageId::from_slug("empty"), Some(PageId::EmptyState));
            assert_eq!(
                PageId::EmptyState.meta().default_case_id,
                "empty-state/default"
            );
            assert_eq!(PageId::from_slug("progress"), Some(PageId::Progress));
            assert_eq!(PageId::Progress.meta().default_case_id, "progress/default");
            assert_eq!(PageId::from_slug("toast"), Some(PageId::Toast));
            assert_eq!(PageId::from_slug("sonner"), Some(PageId::Toast));
            assert_eq!(PageId::Toast.meta().default_case_id, "toast/default");
            assert!(PageId::component_count() >= 17);
        }
        #[cfg(all(feature = "forms", feature = "overlays", feature = "feedback"))]
        {
            assert_eq!(
                PageId::from_slug("create-project"),
                Some(PageId::CreateProject)
            );
            assert_eq!(PageId::CreateProject.meta().section, TopSection::Blocks);
            assert!(PageId::component_count() >= 26);
        }
        #[cfg(feature = "workbench")]
        {
            assert_eq!(
                PageId::from_slug("command-palette"),
                Some(PageId::CommandPalette)
            );
            assert_eq!(PageId::from_slug("cmdk"), Some(PageId::CommandPalette));
            assert_eq!(
                PageId::CommandPalette.meta().default_case_id,
                "command-palette/default"
            );
            assert_eq!(PageId::CommandPalette.meta().feature, Some("workbench"));
            assert_eq!(
                PageId::from_slug("shortcut-recorder"),
                Some(PageId::ShortcutRecorder)
            );
            assert_eq!(
                PageId::ShortcutRecorder.meta().default_case_id,
                "shortcut-recorder/default"
            );
            assert_eq!(PageId::ShortcutRecorder.meta().feature, Some("workbench"));
            assert_eq!(PageId::from_slug("breadcrumb"), Some(PageId::Breadcrumb));
            assert_eq!(PageId::from_slug("sidebar"), Some(PageId::Sidebar));
            assert_eq!(PageId::from_slug("split-pane"), Some(PageId::SplitPane));
            assert_eq!(PageId::from_slug("resizable"), Some(PageId::SplitPane));
            assert_eq!(PageId::from_slug("tabs"), Some(PageId::Tabs));
            assert_eq!(PageId::from_slug("toolbar"), Some(PageId::Toolbar));
        }
        #[cfg(feature = "data")]
        {
            assert_eq!(PageId::from_slug("data-grid"), Some(PageId::DataGrid));
            assert_eq!(PageId::from_slug("datagrid"), Some(PageId::DataGrid));
            assert_eq!(PageId::DataGrid.meta().default_case_id, "data-grid/default");
            assert_eq!(PageId::from_slug("pagination"), Some(PageId::Pagination));
            assert_eq!(
                PageId::Pagination.meta().default_case_id,
                "pagination/default"
            );
            assert_eq!(PageId::from_slug("table"), Some(PageId::Table));
            assert_eq!(PageId::Table.meta().default_case_id, "table/default");
            assert_eq!(PageId::from_slug("tree-view"), Some(PageId::TreeView));
            assert_eq!(PageId::from_slug("filetree"), Some(PageId::TreeView));
            assert_eq!(PageId::TreeView.meta().default_case_id, "tree-view/default");
            assert_eq!(PageId::TreeView.meta().feature, Some("data"));
            assert_eq!(PageId::from_slug("virtual-list"), Some(PageId::VirtualList));
            assert_eq!(
                PageId::VirtualList.meta().default_case_id,
                "virtual-list/default"
            );
            assert_eq!(PageId::VirtualList.meta().feature, Some("data"));
            assert!(PageId::component_count() >= 17);
        }
        #[cfg(all(
            feature = "forms",
            feature = "overlays",
            feature = "feedback",
            feature = "workbench",
            feature = "data"
        ))]
        assert!(PageId::component_count() >= 39);
        #[cfg(feature = "dock")]
        {
            assert_eq!(PageId::from_slug("dock-layout"), Some(PageId::DockLayout));
            assert_eq!(PageId::from_slug("dock"), Some(PageId::DockLayout));
            assert_eq!(
                PageId::DockLayout.meta().default_case_id,
                "dock-layout/default"
            );
            assert_eq!(PageId::DockLayout.meta().feature, Some("dock"));
        }
        #[cfg(all(
            feature = "forms",
            feature = "overlays",
            feature = "feedback",
            feature = "workbench",
            feature = "data",
            feature = "dock"
        ))]
        {
            assert!(PageId::component_count() >= 40);
            assert_eq!(
                PageId::from_slug("data-workbench"),
                Some(PageId::DataWorkbench)
            );
            assert_eq!(PageId::DataWorkbench.meta().section, TopSection::Blocks);
        }
        #[cfg(feature = "graph")]
        {
            assert_eq!(
                PageId::from_slug("canvas-viewport"),
                Some(PageId::CanvasViewport)
            );
            assert_eq!(
                PageId::from_slug("graph-controls"),
                Some(PageId::GraphControls)
            );
            assert_eq!(
                PageId::CanvasViewport.meta().default_case_id,
                "canvas-viewport/default"
            );
            assert_eq!(
                PageId::GraphControls.meta().default_case_id,
                "graph-controls/default"
            );
            assert_eq!(PageId::CanvasViewport.meta().feature, Some("graph"));
            assert_eq!(PageId::GraphControls.meta().feature, Some("graph"));
            assert_eq!(PageId::from_slug("node-graph"), Some(PageId::NodeGraph));
            assert_eq!(PageId::from_slug("mini-map"), Some(PageId::MiniMap));
            assert_eq!(
                PageId::NodeGraph.meta().default_case_id,
                "node-graph/default"
            );
            assert_eq!(PageId::MiniMap.meta().default_case_id, "mini-map/default");
            assert_eq!(PageId::NodeGraph.meta().feature, Some("graph"));
            assert_eq!(PageId::MiniMap.meta().feature, Some("graph"));
        }
        #[cfg(feature = "adaptive")]
        {
            assert_eq!(PageId::from_slug("drawer"), Some(PageId::Drawer));
            assert_eq!(PageId::from_slug("sheet"), Some(PageId::Drawer));
            assert_eq!(PageId::Drawer.meta().default_case_id, "drawer/default");
            assert_eq!(PageId::Drawer.meta().feature, Some("adaptive"));
            assert_eq!(
                PageId::from_slug("navigation-stack"),
                Some(PageId::NavigationStack)
            );
            assert_eq!(
                PageId::from_slug("nav-stack"),
                Some(PageId::NavigationStack)
            );
            assert_eq!(
                PageId::NavigationStack.meta().default_case_id,
                "navigation-stack/default"
            );
            assert_eq!(PageId::NavigationStack.meta().feature, Some("adaptive"));
        }
        #[cfg(feature = "pickers")]
        {
            assert_eq!(PageId::from_slug("date-picker"), Some(PageId::DatePicker));
            assert_eq!(
                PageId::DatePicker.meta().default_case_id,
                "date-picker/default"
            );
            assert_eq!(PageId::DatePicker.meta().feature, Some("pickers"));
            assert_eq!(PageId::from_slug("time-picker"), Some(PageId::TimePicker));
            assert_eq!(
                PageId::TimePicker.meta().default_case_id,
                "time-picker/default"
            );
            assert_eq!(PageId::from_slug("color-picker"), Some(PageId::ColorPicker));
            assert_eq!(
                PageId::ColorPicker.meta().default_case_id,
                "color-picker/default"
            );
            assert_eq!(PageId::from_slug("tag-input"), Some(PageId::TagInput));
            assert_eq!(PageId::TagInput.meta().default_case_id, "tag-input/default");
        }
        #[cfg(feature = "feedback")]
        {
            assert_eq!(PageId::from_slug("skeleton"), Some(PageId::Skeleton));
            assert_eq!(PageId::Skeleton.meta().default_case_id, "skeleton/default");
            assert_eq!(PageId::Skeleton.meta().feature, Some("feedback"));
        }
        #[cfg(feature = "dropzone")]
        {
            assert_eq!(PageId::from_slug("file-drop"), Some(PageId::FileDrop));
            assert_eq!(PageId::FileDrop.meta().default_case_id, "file-drop/default");
            assert_eq!(PageId::FileDrop.meta().feature, Some("dropzone"));
        }
        #[cfg(all(
            feature = "forms",
            feature = "overlays",
            feature = "feedback",
            feature = "workbench",
            feature = "data",
            feature = "dock",
            feature = "graph",
            feature = "inspector",
            feature = "rich-text",
            feature = "adaptive",
            feature = "pickers",
            feature = "dropzone"
        ))]
        assert_eq!(PageId::component_count(), 56);

        // Guard against duplicate top-level `id := Widget{...}` bindings across live page modules:
        let mut seen = std::collections::BTreeMap::<String, String>::new();
        let shell_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/web_shell");
        for entry in std::fs::read_dir(&shell_dir).expect("read web_shell dir") {
            let path = entry.expect("dir entry").path();
            let Some(name) = path.file_name().and_then(|s| s.to_str()) else {
                continue;
            };
            if !name.ends_with(".rs") || name == "catalog.rs" {
                continue;
            }
            let src = std::fs::read_to_string(&path).expect("read web_shell file");
            for (line_idx, raw_line) in src.lines().enumerate() {
                let s = raw_line.trim();
                if s.starts_with("//") || s.starts_with("text:") {
                    continue;
                }
                if let Some((lhs, rhs)) = s.split_once(":=") {
                    let id = lhs.trim();
                    let rhs_trim = rhs.trim();
                    if !id.is_empty()
                        && id != "cb_disabled"
                        && id.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
                        && rhs_trim
                            .chars()
                            .next()
                            .is_some_and(|c| c.is_ascii_uppercase())
                    {
                        let loc = format!("{name}:{}", line_idx + 1);
                        if let Some(prev) = seen.insert(id.to_owned(), loc.clone()) {
                            panic!(
                                "Duplicate portal widget binding `{id}` in {loc} and {prev} (causes `ui.<widget>(ids!({id}))` collision!)"
                            );
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn resident_controls_have_public_component_pages() {
        for page in [
            PageId::Label,
            PageId::Icon,
            PageId::Divider,
            PageId::Button,
            PageId::IconButton,
            PageId::Input,
            PageId::Checkbox,
            PageId::Switch,
            PageId::Field,
            PageId::Select,
            PageId::Tooltip,
            PageId::Dialog,
        ] {
            let meta = page.meta();
            assert_eq!(meta.id, page);
            assert_eq!(meta.section, TopSection::Components);
        }
        assert_eq!(PageId::WorkspaceSettings.meta().section, TopSection::Blocks);
    }

    #[test]
    fn portal_toc_resolves_live_h2_positions_without_refcell_reborrow() {
        makepad_widgets::test_cx::on_test_cx(|| {
            let mut cx = makepad_widgets::test_cx::checkout_test_cx(register_all);
            let ui = cx.with_vm(|vm| {
                let val = script_eval!(vm, {
                    use mod.web_root.*
                    PortalUi{}
                });
                WidgetRef::script_from_value(vm, val)
            });
            let mut state = PortalState::default();
            #[cfg(feature = "forms")]
            let start = PageId::Textarea;
            #[cfg(not(feature = "forms"))]
            let start = PageId::Button;
            state.ensure_init(&mut cx, &ui, start);

            cx.widget_tree().set_root_widget(ui.clone());
            {
                let pass = DrawPass::new(&mut cx);
                cx.passes[pass.draw_pass_id()].dpi_factor = Some(2.0);
                let mut list = DrawList2d::new(&mut cx);
                let event = DrawEvent::default();
                let mut draw = CxDraw::new(&mut cx, &event);
                let mut cx2d = Cx2d::new(&mut draw);
                cx2d.begin_pass(&pass, Some(2.0));
                list.begin_always(&mut cx2d);
                cx2d.begin_root_turtle(dvec2(1380.0, 880.0), Layout::flow_down());
                let walk = ui.walk(cx2d.cx.cx);
                let _ = ui.draw_walk(&mut cx2d, &mut Scope::empty(), walk);
                cx2d.end_pass_sized_turtle();
                list.end(&mut cx2d);
                cx2d.end_pass(&pass);
            }

            let mut ys = Vec::new();
            for idx in 0..5 {
                ys.push(state.resolve_toc_scroll_y(&cx, &ui, idx));
            }
            assert_eq!(ys[0], 0.0);
            assert!(
                ys[1] > 0.0,
                "expected measured H2 scroll offset > 0, got {ys:?}"
            );
            assert!(
                ys[2] > ys[1],
                "expected monotonic H2 scroll offsets, got {ys:?}"
            );
        });
    }

    #[cfg(all(
        feature = "forms",
        feature = "overlays",
        feature = "feedback",
        feature = "workbench",
        feature = "data",
        feature = "dock",
        feature = "graph",
        feature = "inspector",
        feature = "rich-text",
        feature = "adaptive",
        feature = "pickers",
        feature = "dropzone"
    ))]
    #[test]
    fn release_audit_covers_all_64_components_and_matches_catalog_1_to_1() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .and_then(|p| p.parent())
            .expect("workspace root");
        let csv = std::fs::read_to_string(root.join("docs/components.csv"))
            .expect("read docs/components.csv");
        let audit = std::fs::read_to_string(root.join("docs/release-audit.md"))
            .expect("read docs/release-audit.md");
        let candidates = std::fs::read_to_string(root.join("docs/candidates.md"))
            .expect("read docs/candidates.md");

        let catalog_cases: std::collections::BTreeSet<&str> = PageId::ALL
            .iter()
            .filter(|p| p.meta().section == TopSection::Components)
            .map(|p| p.meta().default_case_id)
            .collect();
        assert_eq!(catalog_cases.len(), 56);

        let mut planned_count = 0usize;
        let mut candidate_count = 0usize;
        for (idx, line) in csv.lines().skip(1).enumerate() {
            let line = line.trim();
            if line.is_empty() {
                continue;
            }
            let cols: Vec<&str> = line.split(',').collect();
            let k_id = cols[0];
            let expected_id = format!("K-{:03}", idx + 1);
            assert_eq!(k_id, expected_id, "components.csv ordering mismatch");
            assert!(
                audit.contains(&format!("| {k_id} |")),
                "docs/release-audit.md missing row for {k_id}"
            );
            let milestone = cols[1];
            // Default story key is second-to-last column unless prerequisite column had quoted comma:
            let default_key = cols
                .iter()
                .find(|c| c.ends_with("/default"))
                .copied()
                .unwrap_or_else(|| panic!("missing */default key in {line}"));
            if milestone == "候选" {
                candidate_count += 1;
                assert!(
                    candidates.contains(k_id) && candidates.contains(default_key),
                    "docs/candidates.md missing {k_id} ({default_key})"
                );
            } else {
                planned_count += 1;
                assert!(
                    catalog_cases.contains(default_key),
                    "Portal catalog missing planned component default_case_id {default_key} ({k_id})"
                );
            }
        }
        assert_eq!(planned_count, 56);
        assert_eq!(candidate_count, 8);
    }

    #[test]
    fn cmd_k_search_ranks_every_page_and_tail_component_first_by_title_slug_and_kit_alias() {
        for page in PAGES {
            let by_title = rank_search_pages(page.title);
            assert_eq!(
                by_title.first().copied(),
                Some(page.id),
                "title search {:?} did not rank {:?} first: {:?}",
                page.title,
                page.id,
                by_title
            );

            let by_slug = rank_search_pages(page.slug);
            assert_eq!(
                by_slug.first().copied(),
                Some(page.id),
                "slug search {:?} did not rank {:?} first: {:?}",
                page.slug,
                page.id,
                by_slug
            );

            let compact: String = page
                .title
                .chars()
                .filter(|c| c.is_ascii_alphanumeric())
                .collect();
            let by_compact = rank_search_pages(&compact);
            assert_eq!(
                by_compact.first().copied(),
                Some(page.id),
                "compact search {:?} did not rank {:?} first: {:?}",
                compact,
                page.id,
                by_compact
            );

            if page.section == TopSection::Components {
                let kit_alias = format!("Kit{compact}");
                let by_kit = rank_search_pages(&kit_alias);
                assert_eq!(
                    by_kit.first().copied(),
                    Some(page.id),
                    "Kit alias search {:?} did not rank {:?} first: {:?}",
                    kit_alias,
                    page.id,
                    by_kit
                );
            }
        }
    }
}
