//! `ui.shadcn.com`-faithful Makepad WebAssembly / WebGL2 documentation & component portal.
//!
//! Architecture & performance invariants:
//! - `left_sidebar_scroll` and `center_scroll` use `new_batch: true` (`ViewOptimize::DrawList`) so
//!   vertical scrolling updates GPU `view_shift` without dirtying surrounding chrome.
//! - `PortalState::handle_actions` short-circuits `ViewAction` / `ScrollBarAction` /
//!   `ScrollBarsAction` ticks in O(1) (`0` widget-tree borrows during scroll & hover) and
//!   dispatches page demo actions strictly to `self.active_page()`.
//! - Heavy interactive page groups initialize lazily on first visit (`ensure_page_group_initialized`).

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
mod pages_shadcn_a;
mod pages_shadcn_b;
mod pages_shadcn_c;
mod pages_workbench;
mod pages_workbench_block;
mod resident_demos;
mod search;
mod settings_block;
pub mod theme;
pub mod widgets;

use catalog::{
    install_cargo_snippet_for, with_line_numbers, PageId, TopSection, INSTALL_NIX_SNIPPET, PAGES,
};
#[cfg(test)]
use search::rank_search_pages;
use search::CMD_SEARCH_SLOTS;
use settings_block::SettingsSnapshot;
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

                // Sticky Top Site Header (`height: 64`, borderless open chrome matching ui.shadcn.com)
                top_header := FlowView{
                    width: Fill height: 64
                    flow: Right align: Align{y: 0.5}
                    padding: Inset{left: 24 right: 24 top: 0 bottom: 0}
                    spacing: 4

                    mobile_menu_btn := KitButtonOutline{
                        visible: false
                        height: 30
                        draw_bg.border_radius: 8.0
                        text: "Menu"
                    }

                    mobile_search_btn := KitIconButtonOutline{
                        visible: false
                        width: 30
                        height: 30
                        draw_bg.border_radius: 8.0
                        a11y_name: "Search documentation"
                        draw_icon.svg: mod.kit.icons.search
                    }

                    // Brand cluster (`// makepad/kit v0.5`)
                    View{
                        width: Fit height: 32 flow: Right align: Align{y: 0.5}
                        padding: Inset{left: 2 right: 10} spacing: 7
                        BrandMark{}
                        brand_home_btn := TopNavItem{
                            height: 30
                            padding: Inset{left: 4 right: 6 top: 0 bottom: 0}
                            muted_when_inactive: false
                            a11y_name: "Makepad Kit Home"
                            text: "makepad/kit"
                            draw_text +: {
                                text_style: mod.kit.semibold{ font_size: 11.0 }
                            }
                        }
                        SecondaryPill{
                            height: 20
                            padding: Inset{left: 7 right: 7}
                            header_version_pill := KitLabelCaption{ text: "v0.6" }
                        }
                    }

                    top_nav_cluster := FlowView{
                        width: Fit height: 32 flow: Right align: Align{y: 0.5} spacing: 2
                        top_nav_docs := TopNavItem{ text: "Docs" }
                        top_nav_components := TopNavItem{ text: "Components" active: true }
                        top_nav_blocks := TopNavItem{ text: "Blocks" }
                    }

                    View{ width: Fill height: 1 }

                    // Search documentation... `⌘K` trigger pill (`256×32`, radius 10, matching ui.shadcn.com)
                    search_pill := RoundedView{
                        width: 256 height: 32
                        clip_x: false clip_y: false
                        flow: Right align: Align{y: 0.5}
                        padding: Inset{left: 11 right: 7 top: 0 bottom: 0}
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
                            KitLabelCaption{ selectable: false text: "⌘K" }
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
                        View{ width: 2 height: 1 }
                        SolidView{ width: 1 height: 16 draw_bg.color: wp.border }
                        View{ width: 4 height: 1 }
                        cta_blocks_btn := KitButtonSm{
                            draw_bg.border_radius: 8.0
                            icon_walk: Walk{ width: 13 height: 13 }
                            draw_icon.svg: mod.kit.icons.plus
                            text: "Blocks"
                        }
                    }
                }

                // Three-Column shadcn/ui Documentation Shell
                View{
                    width: Fill height: Fill flow: Right

                    // Column 1: Left Navigation Sidebar (`240px`) with sticky top-left component filter
                    left_sidebar := View{
                        width: 240 height: Fill flow: Right
                        View{
                            width: 239 height: Fill flow: Down

                            FlowView{
                                width: Fill height: Fit flow: Down
                                padding: Inset{top: 8 bottom: 10 left: 20 right: 16}
                                sidebar_filter_input := PortalSearchBox{
                                    a11y_name: "Filter components"
                                    empty_text: "Filter components..."
                                }
                            }

                            left_sidebar_scroll := PortalScrollYView{
                                new_batch: true
                                width: Fill height: Fill flow: Down
                                padding: Inset{top: 2 bottom: 36 left: 20 right: 16}
                                spacing: 2

                                sidebar_filter_empty := FlowView{
                                    visible: false
                                    width: Fill height: Fit flow: Down
                                    padding: Inset{top: 6 bottom: 10 left: 6 right: 6}
                                    spacing: 8
                                    KitLabelCaption{
                                        width: Fill
                                        text: "No matching components."
                                    }
                                    sidebar_filter_reset_btn := KitButtonOutline{
                                        width: Fit
                                        height: 26
                                        draw_bg.border_radius: 7.0
                                        text: "Clear filter"
                                    }
                                }

                                sidebar_sec_docs := FlowView{
                                    width: Fill height: Fit flow: Down
                                    SidebarSectionLabel{ text: "Getting Started" }
                                    View{ height: 2 width: Fill }
                                }
                                nav_intro := SidebarNavItem{ text: "Introduction" }
                                nav_install := SidebarNavItem{ text: "Installation" }

                                sidebar_sec_blocks := FlowView{
                                    width: Fill height: Fit flow: Down
                                    View{ height: 12 width: Fill }
                                    SidebarSectionLabel{ text: "Blocks" }
                                    View{ height: 2 width: Fill }
                                }
                                nav_settings := SidebarNavItem{ text: "Workspace Settings" }
                                nav_create_project := SidebarNavItem{ text: "Create Project" }
                                nav_data_workbench := SidebarNavItem{ text: "Data Workbench" }
                                nav_graph_studio := SidebarNavItem{ text: "Graph Studio" }
                                nav_adaptive_workspace := SidebarNavItem{ text: "Adaptive Workspace" }

                                sidebar_sec_components := FlowView{
                                    width: Fill height: Fit flow: Down
                                    View{ height: 14 width: Fill }
                                    SidebarSectionLabel{ text: "Components" }
                                    View{ height: 2 width: Fill }
                                }
                                nav_accordion := SidebarNavItem{ text: "Accordion" }
                                nav_alert := SidebarNavItem{ text: "Alert" }
                                nav_alert_dialog := SidebarNavItem{ text: "Alert Dialog" }
                                nav_aspect_ratio := SidebarNavItem{ text: "Aspect Ratio" }
                                nav_attachment := SidebarNavItem{ text: "Attachment" }
                                nav_avatar := SidebarNavItem{ text: "Avatar" }
                                nav_badge := SidebarNavItem{ text: "Badge" }
                                nav_breadcrumb := SidebarNavItem{ text: "Breadcrumb" }
                                nav_bubble := SidebarNavItem{ text: "Bubble" }
                                nav_button := SidebarNavItem{ text: "Button" active: true }
                                nav_button_group := SidebarNavItem{ text: "Button Group" }
                                nav_calendar := SidebarNavItem{ text: "Calendar" }
                                nav_canvas_viewport := SidebarNavItem{ text: "Canvas Viewport" }
                                nav_card := SidebarNavItem{ text: "Card" }
                                nav_carousel := SidebarNavItem{ text: "Carousel" }
                                nav_chart := SidebarNavItem{ text: "Chart" }
                                nav_checkbox := SidebarNavItem{ text: "Checkbox" }
                                nav_code_block := SidebarNavItem{ text: "Code Block" }
                                nav_collapsible := SidebarNavItem{ text: "Collapsible" }
                                nav_color_picker := SidebarNavItem{ text: "Color Picker" }
                                nav_combobox := SidebarNavItem{ text: "Combobox" }
                                nav_command_palette := SidebarNavItem{ text: "Command Palette" }
                                nav_context_menu := SidebarNavItem{ text: "Context Menu" }
                                nav_data_grid := SidebarNavItem{ text: "Data Grid" }
                                nav_date_picker := SidebarNavItem{ text: "Date Picker" }
                                nav_dialog := SidebarNavItem{ text: "Dialog" }
                                nav_direction := SidebarNavItem{ text: "Direction" }
                                nav_divider := SidebarNavItem{ text: "Divider" }
                                nav_dock_layout := SidebarNavItem{ text: "Dock Layout" }
                                nav_drawer := SidebarNavItem{ text: "Drawer" }
                                nav_dropdown_menu := SidebarNavItem{ text: "Dropdown Menu" }
                                nav_empty_state := SidebarNavItem{ text: "Empty State" }
                                nav_field := SidebarNavItem{ text: "Field" }
                                nav_file_drop := SidebarNavItem{ text: "File Drop" }
                                nav_form := SidebarNavItem{ text: "Form" }
                                nav_graph_controls := SidebarNavItem{ text: "Graph Controls" }
                                nav_hover_card := SidebarNavItem{ text: "Hover Card" }
                                nav_icon := SidebarNavItem{ text: "Icon" }
                                nav_icon_button := SidebarNavItem{ text: "Icon Button" }
                                nav_inline_rename := SidebarNavItem{ text: "Inline Rename" }
                                nav_input := SidebarNavItem{ text: "Input" }
                                nav_input_group := SidebarNavItem{ text: "Input Group" }
                                nav_input_otp := SidebarNavItem{ text: "Input OTP" }
                                nav_inspector_panel := SidebarNavItem{ text: "Inspector Panel" }
                                nav_item := SidebarNavItem{ text: "Item" }
                                nav_kbd := SidebarNavItem{ text: "Kbd" }
                                nav_label := SidebarNavItem{ text: "Label" }
                                nav_markdown_view := SidebarNavItem{ text: "Markdown View" }
                                nav_marker := SidebarNavItem{ text: "Marker" }
                                nav_menubar := SidebarNavItem{ text: "Menubar" }
                                nav_message := SidebarNavItem{ text: "Message" }
                                nav_message_scroller := SidebarNavItem{ text: "Message Scroller" }
                                nav_mini_map := SidebarNavItem{ text: "Mini Map" }
                                nav_native_select := SidebarNavItem{ text: "Native Select" }
                                nav_navigation_menu := SidebarNavItem{ text: "Navigation Menu" }
                                nav_navigation_stack := SidebarNavItem{ text: "Navigation Stack" }
                                nav_node_graph := SidebarNavItem{ text: "Node Graph" }
                                nav_number_input := SidebarNavItem{ text: "Number Input" }
                                nav_pagination := SidebarNavItem{ text: "Pagination" }
                                nav_password_input := SidebarNavItem{ text: "Password Input" }
                                nav_popover := SidebarNavItem{ text: "Popover" }
                                nav_progress := SidebarNavItem{ text: "Progress" }
                                nav_property_grid := SidebarNavItem{ text: "Property Grid" }
                                nav_questionnaire := SidebarNavItem{ text: "Questionnaire" }
                                nav_radio_group := SidebarNavItem{ text: "Radio Group" }
                                nav_scroll_area := SidebarNavItem{ text: "Scroll Area" }
                                nav_search_input := SidebarNavItem{ text: "Search Input" }
                                nav_select := SidebarNavItem{ text: "Select" }
                                nav_sheet := SidebarNavItem{ text: "Sheet" }
                                nav_shortcut_recorder := SidebarNavItem{ text: "Shortcut Recorder" }
                                nav_sidebar := SidebarNavItem{ text: "Sidebar" }
                                nav_skeleton := SidebarNavItem{ text: "Skeleton" }
                                nav_slider := SidebarNavItem{ text: "Slider" }
                                nav_spinner := SidebarNavItem{ text: "Spinner" }
                                nav_split_pane := SidebarNavItem{ text: "Split Pane" }
                                nav_switch := SidebarNavItem{ text: "Switch" }
                                nav_table := SidebarNavItem{ text: "Table" }
                                nav_tabs := SidebarNavItem{ text: "Tabs" }
                                nav_tag_input := SidebarNavItem{ text: "Tag Input" }
                                nav_textarea := SidebarNavItem{ text: "Textarea" }
                                nav_time_picker := SidebarNavItem{ text: "Time Picker" }
                                nav_toast := SidebarNavItem{ text: "Toast" }
                                nav_toggle := SidebarNavItem{ text: "Toggle" }
                                nav_toggle_group := SidebarNavItem{ text: "Toggle Group" }
                                nav_toolbar := SidebarNavItem{ text: "Toolbar" }
                                nav_tooltip := SidebarNavItem{ text: "Tooltip" }
                                nav_trace := SidebarNavItem{ text: "Trace" }
                                nav_tree_view := SidebarNavItem{ text: "Tree View" }
                                nav_typography := SidebarNavItem{ text: "Typography" }
                                nav_virtual_list := SidebarNavItem{ text: "Virtual List" }
                            }
                        }
                        SolidView{
                            width: 1 height: Fill
                            margin: Inset{top: 12 bottom: 20}
                            draw_bg.color: wp.subtle_border
                        }
                    }

                    // Column 2: Center Main Documentation Scroll (GPU-isolated DrawList batch)
                    center_scroll := PortalScrollYView{
                        new_batch: true
                        width: Fill height: Fill flow: Down
                        align: Align{x: 0.5}
                        padding: Inset{top: 36 bottom: 64 left: 32 right: 32}

                        center_column := FlowView{
                            width: 672 height: Fit flow: Down

                            // H1 + Copy Page + Previous / Next Icon Buttons (same row, matching ui.shadcn.com)
                            center_title_bar := FlowView{
                                width: Fill height: Fit flow: Right align: Align{y: 0.5}
                                spacing: 6
                                page_h1 := H1{ width: Fill text: "Button" }
                                copy_page_btn := KitButtonSecondary{
                                    height: 28
                                    padding: Inset{left: 10 right: 10}
                                    draw_bg.border_radius: 8.0
                                    icon_walk: Walk{ width: 14 height: 14 }
                                    draw_icon.svg: mod.kit.icons.copy
                                    draw_text +: { text_style: mod.kit.medium{ font_size: 9.6 } }
                                    a11y_name: "Copy Page"
                                    text: "Copy Page"
                                }
                                prev_page_btn := KitIconButtonSecondary{
                                    width: 28
                                    height: 28
                                    draw_bg.border_radius: 8.0
                                    icon_walk: Walk{ width: 15 height: 15 }
                                    a11y_name: "Previous page"
                                    draw_icon.svg: mod.kit.icons.chevron_left
                                }
                                next_page_btn := KitIconButtonSecondary{
                                    width: 28
                                    height: 28
                                    draw_bg.border_radius: 8.0
                                    icon_walk: Walk{ width: 15 height: 15 }
                                    a11y_name: "Next page"
                                    draw_icon.svg: mod.kit.icons.chevron_right
                                }
                            }

                            View{ height: 8 width: Fill }
                            page_lead := Lead{
                                text: "Displays a button or a component that looks like a button."
                            }
                            View{ height: 20 width: Fill }

                            // Underline Spec Tabs (`Makepad Base` · `Rust API` · `Tokens & A11y`)
                            center_subtab_bar := FlowView{
                                width: Fill height: 34 flow: Right align: Align{y: 0.5}
                                spacing: 20
                                subtab_preview := UnderlineTab{ text: "Makepad Base" active: true }
                                subtab_rust := UnderlineTab{ text: "Rust API" }
                                subtab_specs := UnderlineTab{ text: "Tokens & A11y" }
                                View{ width: Fill height: 1 }
                                live_event_pill := KitLabelCaption{ text: "Interactive · WebGL2" }
                            }
                            View{ height: 22 width: Fill }

                            // Optional Rust API / Tokens Inspector Card when subtab != Preview
                            subtab_callout := CodeBox{
                                visible: false
                                subtab_callout_nums := CodeNums{ text: " 1" }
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
                            page_aspect_ratio := AspectRatioPage{ visible: false }
                            page_button_group := ButtonGroupPage{ visible: false }
                            page_card := CardPage{ visible: false }
                            page_code_block := CodeBlockPage{ visible: false }
                            page_direction := DirectionPage{ visible: false }
                            page_item := ItemPage{ visible: false }
                            page_kbd := KbdPage{ visible: false }
                            page_scroll_area := ScrollAreaPage{ visible: false }
                            page_typography := TypographyPage{ visible: false }
                            page_accordion := AccordionPage{ visible: false }
                            page_collapsible := CollapsiblePage{ visible: false }
                            page_input_group := InputGroupPage{ visible: false }
                            page_input_otp := InputOtpPage{ visible: false }
                            page_native_select := NativeSelectPage{ visible: false }
                            page_questionnaire := QuestionnairePage{ visible: false }
                            page_toggle := TogglePage{ visible: false }
                            page_toggle_group := ToggleGroupPage{ visible: false }
                            page_avatar := AvatarPage{ visible: false }
                            page_spinner := SpinnerPage{ visible: false }
                            page_calendar := CalendarPage{ visible: false }
                            page_attachment := AttachmentPage{ visible: false }
                            page_alert_dialog := AlertDialogPage{ visible: false }
                            page_dropdown_menu := DropdownMenuPage{ visible: false }
                            page_hover_card := HoverCardPage{ visible: false }
                            page_menubar := MenubarPage{ visible: false }
                            page_navigation_menu := NavigationMenuPage{ visible: false }
                            page_carousel := CarouselPage{ visible: false }
                            page_sheet := SheetPage{ visible: false }
                            page_chart := ChartPage{ visible: false }
                            page_bubble := BubblePage{ visible: false }
                            page_marker := MarkerPage{ visible: false }
                            page_message := MessagePage{ visible: false }
                            page_message_scroller := MessageScrollerPage{ visible: false }
                            page_trace := TracePage{ visible: false }

                            // Shared Component Installation & Usage Section
                            component_footer_docs := FlowView{
                                width: Fill height: Fit flow: Down
                                View{ height: 36 width: Fill }
                                H2{ text: "Installation" }
                                View{ height: 10 width: Fill }
                                FlowView{
                                    width: Fill height: 34 flow: Right align: Align{y: 0.5}
                                    spacing: 18
                                    inst_tab_cargo := UnderlineTab{ text: "Cargo.toml" active: true }
                                    inst_tab_nix := UnderlineTab{ text: "Web Build (Nix)" }
                                    View{ width: Fill height: 1 }
                                    copy_install_btn := KitButtonGhost{
                                        height: 26
                                        draw_bg.border_radius: 6.0
                                        icon_walk: Walk{ width: 13 height: 13 }
                                        draw_icon.svg: mod.kit.icons.copy
                                        text: "Copy"
                                    }
                                }
                                View{ height: 12 width: Fill }
                                CodeBox{
                                    inst_code_nums := CodeNums{ text: " 1\n 2" }
                                    inst_code_body := CodeBody{ text: "" }
                                }

                                View{ height: 32 width: Fill }
                                FlowView{
                                    width: Fill height: 28 flow: Right align: Align{y: 0.5}
                                    H2{ text: "Usage" }
                                    View{ width: Fill height: 1 }
                                    copy_usage_btn := KitButtonGhost{
                                        height: 26
                                        draw_bg.border_radius: 6.0
                                        icon_walk: Walk{ width: 13 height: 13 }
                                        draw_icon.svg: mod.kit.icons.copy
                                        text: "Copy"
                                    }
                                }
                                View{ height: 12 width: Fill }
                                CodeBox{
                                    usage_code_nums := CodeNums{ text: " 1" }
                                    usage_code_body := CodeBody{ text: "" }
                                }
                            }

                            // Bottom Pager Row (`← Previous` / `Next →`)
                            View{ height: 36 width: Fill }
                            SolidView{ width: Fill height: 1 draw_bg.color: wp.subtle_border }
                            View{ height: 20 width: Fill }
                            center_footer_pager := FlowView{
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
                            draw_selection +: { color: mod.kit.palette.selection }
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
                        KitEuclideanView{
                            width: Fill height: Fit flow: Down
                            clip_x: false clip_y: false
                            padding: 16 spacing: 8
                            draw_bg +: {
                                color: wp.callout_bg
                                border_color: wp.callout_bg
                                border_size: 0.0
                                border_radius: 14.0
                                top_stage_mode: 0.0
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
                    description: "Filter components, getting started guides, and interactive blocks."
                    confirm_text: "Open selected"
                    cancel_text: "Close"
                    card +: {
                        width: 488
                        body +: {
                            spacing: 6
                            cmd_search_input := PortalSearchBox{
                                height: 34.0
                                a11y_name: "Search documentation query"
                                empty_text: "Type a component, block, or keyword (e.g. picker, table, sso)..."
                            }
                            cmd_search_count := KitLabelCaption{
                                width: Fill
                                text: "97 pages · ↑↓ navigate · ↵ open"
                            }
                            cmd_results_scroll := PortalScrollYView{
                                width: Fill
                                height: 256
                                flow: Down
                                spacing: 2
                                cmd_search_empty := KitLabelMuted{
                                    visible: false
                                    width: Fill
                                    text: "No documentation pages matched your query."
                                }
                                cmd_res_0 := SidebarItem{ text: "Button  ·  Components" active: true }
                                cmd_res_1 := SidebarItem{ text: "Checkbox  ·  Components" }
                                cmd_res_2 := SidebarItem{ text: "Dialog  ·  Components" }
                                cmd_res_3 := SidebarItem{ text: "Field  ·  Components" }
                                cmd_res_4 := SidebarItem{ text: "Select  ·  Components" }
                                cmd_res_5 := SidebarItem{ text: "Workspace Settings  ·  Blocks" }
                                cmd_res_6 := SidebarItem{ text: "Date Picker  ·  Components" }
                                cmd_res_7 := SidebarItem{ text: "Time Picker  ·  Components" }
                                cmd_res_8 := SidebarItem{ text: "Color Picker  ·  Components" }
                                cmd_res_9 := SidebarItem{ text: "Tag Input  ·  Components" }
                                cmd_res_10 := SidebarItem{ text: "Data Grid  ·  Components" }
                                cmd_res_11 := SidebarItem{ text: "Node Graph  ·  Components" }
                            }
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
                ShadcnOverlayModals{}
                ShadcnAdaptiveModals{}

                host := KitHost{}
            }
        }
    }
}

#[derive(Default)]
struct LazyPageInitFlags {
    settings_block: bool,
    #[cfg(feature = "forms")]
    forms: bool,
    #[cfg(feature = "overlays")]
    overlays: bool,
    #[cfg(feature = "feedback")]
    feedback: bool,
    #[cfg(all(feature = "forms", feature = "overlays", feature = "feedback"))]
    create_project: bool,
    #[cfg(all(
        feature = "forms",
        feature = "overlays",
        feature = "feedback",
        feature = "workbench",
        feature = "data",
        feature = "dock"
    ))]
    data_workbench: bool,
    #[cfg(feature = "workbench")]
    workbench: bool,
    #[cfg(feature = "data")]
    data_virtual_list: bool,
    #[cfg(feature = "data")]
    data_tree_view: bool,
    #[cfg(feature = "data")]
    data_table: bool,
    #[cfg(feature = "data")]
    data_data_grid: bool,
    #[cfg(feature = "data")]
    data_pagination: bool,
    #[cfg(feature = "dock")]
    dock: bool,
    #[cfg(feature = "graph")]
    graph: bool,
    #[cfg(all(
        feature = "forms",
        feature = "feedback",
        feature = "workbench",
        feature = "graph",
        feature = "inspector",
        feature = "rich-text"
    ))]
    graph_studio: bool,
    #[cfg(any(feature = "workbench", feature = "inspector", feature = "rich-text"))]
    inspector: bool,
    #[cfg(feature = "adaptive")]
    adaptive: bool,
    #[cfg(feature = "pickers")]
    pickers: bool,
    #[cfg(any(feature = "feedback", feature = "dropzone"))]
    content_input: bool,
    #[cfg(all(
        feature = "forms",
        feature = "feedback",
        feature = "adaptive",
        feature = "pickers",
        feature = "dropzone"
    ))]
    adaptive_workspace: bool,
}

#[derive(Default)]
pub struct PortalState {
    initialized: bool,
    lazy_init: LazyPageInitFlags,
    current_page: Option<PageId>,
    subtab_index: usize,
    install_nix_tab: bool,
    active_toc: usize,
    events_count: usize,
    last_event: String,
    select_reversed: bool,
    sidebar_filter_query: String,
    sidebar_matches: Vec<PageId>,
    search_matches: Vec<PageId>,
    search_selected_index: usize,
    last_viewport_width: f64,
    scroll_goal_y: Option<(f64, f64)>,
    scroll_latch_dirty: bool,
    last_scroll_event_time: Option<f64>,
    pre_event_center_scroll_y: Option<f64>,
    stationary_center_scroll_lock: bool,
    stationary_lock_anchor_abs: Option<Vec2d>,
    last_center_scroll_time: Option<f64>,

    #[cfg(feature = "forms")]
    pub(crate) ta_hero_submits: usize,
    #[cfg(feature = "forms")]
    pub(crate) ta_ime_changes: usize,
    #[cfg(feature = "forms")]
    pub(crate) ta_ime_submits: usize,
    #[cfg(feature = "forms")]
    pub(crate) ta_ime_echoes: usize,
    #[cfg(feature = "forms")]
    pub(crate) applying_ta_programmatic: bool,
    #[cfg(feature = "forms")]
    pub(crate) pw_hero_toggles: usize,
    #[cfg(feature = "forms")]
    pub(crate) srch_ime_drafts: usize,
    #[cfg(feature = "forms")]
    pub(crate) srch_ime_queries: usize,
    #[cfg(feature = "forms")]
    pub(crate) srch_ime_clears: usize,
    #[cfg(feature = "forms")]
    pub(crate) srch_ime_ignored_stale: usize,
    #[cfg(feature = "forms")]
    pub(crate) pending_srch_ime_sim: Option<bool>,
    #[cfg(feature = "forms")]
    pub(crate) rg_dup_echoes: usize,
    #[cfg(feature = "forms")]
    pub(crate) applying_rg_programmatic: bool,
    #[cfg(feature = "forms")]
    pub(crate) sl_hero_previews: usize,
    #[cfg(feature = "forms")]
    pub(crate) sl_hero_commits: usize,
    #[cfg(feature = "forms")]
    pub(crate) sl_hero_canceled: usize,
    #[cfg(feature = "forms")]
    pub(crate) sl_tx_commits: usize,
    #[cfg(feature = "forms")]
    pub(crate) sl_tx_canceled: usize,
    #[cfg(feature = "forms")]
    pub(crate) cb_hero_echoes: usize,
    #[cfg(feature = "forms")]
    pub(crate) applying_cb_programmatic: bool,
    #[cfg(feature = "forms")]
    pub(crate) cb_async_ignored_stale: usize,
    #[cfg(feature = "forms")]
    pub(crate) cb_async_retries: usize,
    #[cfg(feature = "forms")]
    pub(crate) form_hero_commits: usize,
    #[cfg(feature = "forms")]
    pub(crate) form_hero_requests: usize,
    #[cfg(feature = "forms")]
    pub(crate) form_hero_echoes: usize,
    #[cfg(feature = "forms")]
    pub(crate) form_hero_pending_ticket: Option<FormSubmitTicket>,
    #[cfg(feature = "forms")]
    pub(crate) form_reject_requests: usize,
    #[cfg(feature = "forms")]
    pub(crate) form_reject_ignored_stale: usize,
    #[cfg(feature = "forms")]
    pub(crate) form_reject_last_ticket: Option<FormSubmitTicket>,

    #[cfg(feature = "overlays")]
    pub(crate) pop_trap_clicks: usize,
    #[cfg(feature = "overlays")]
    pub(crate) pop_trigger_mounted: bool,
    #[cfg(feature = "overlays")]
    pub(crate) ctx_hero_invocations: usize,

    #[cfg(feature = "feedback")]
    pub(crate) alert_hero_actions: usize,
    #[cfg(feature = "feedback")]
    pub(crate) badge_btn_clicks: usize,
    #[cfg(feature = "feedback")]
    pub(crate) toast_actions: usize,
    #[cfg(feature = "feedback")]
    pub(crate) toast_dismissed: usize,
    #[cfg(feature = "feedback")]
    pub(crate) toast_seq: usize,
    #[cfg(feature = "feedback")]
    pub(crate) empty_actions: usize,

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
    #[cfg(any(feature = "feedback", feature = "dropzone"))]
    content_input_pages: pages_content_input::ContentInputPagesState,
    #[cfg(all(
        feature = "forms",
        feature = "feedback",
        feature = "adaptive",
        feature = "pickers",
        feature = "dropzone"
    ))]
    adaptive_workspace: pages_adaptive_workspace::AdaptiveWorkspaceBlockState,
    #[cfg(any(feature = "workbench", feature = "inspector", feature = "rich-text"))]
    inspector_pages: pages_inspector::InspectorPagesState,
    shadcn_resident: pages_shadcn_a::ShadcnResidentState,
    shadcn_forms_feedback: pages_shadcn_b::ShadcnFormsFeedbackState,
    shadcn_overlays_data: pages_shadcn_c::ShadcnOverlaysDataState,
    pub doc_selection: DocumentSelectionController,

    // Embedded Workspace Settings Block state
    pub(crate) committed: SettingsSnapshot,
    pub(crate) draft: SettingsSnapshot,
    pub(crate) commit_seq: usize,
    pub(crate) echo_count: usize,
    pub(crate) applying_programmatic: bool,
    pub(crate) last_settings_note: String,
}

pub fn register_all(vm: &mut ScriptVm) {
    if !vm.is_reload() {
        set_base_theme(vm.cx_mut(), BaseTheme::Light);
    }
    makepad_widgets::script_mod(vm);
    makepad_kit::script_mod(vm);
    theme::register_web_palette(vm);
    widgets::register_widgets(vm);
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
    pages_shadcn_a::script_mod(vm);
    pages_shadcn_b::register_scripts(vm);
    pages_shadcn_c::register_scripts(vm);
    self::script_mod(vm);
}

impl PortalState {
    pub fn ensure_init(&mut self, cx: &mut Cx, ui: &WidgetRef, initial_page: PageId) {
        if self.initialized {
            return;
        }
        self.initialized = true;
        // Disable primary-button mouse drag-scrolling so mouse/trackpad primary drags perform
        // native text selection across the portal while touch devices retain momentum scrolling.
        cx.set_mouse_drag_scrolling(false);
        let startup_page = Self::web_hash_page(cx).unwrap_or(initial_page);
        self.current_page = Some(startup_page);
        self.committed = SettingsSnapshot::default();
        self.draft = self.committed.clone();
        self.commit_seq = 1;
        self.last_settings_note =
            "Ready. Enroll SSO & hardware key before enabling 2FA.".to_owned();
        self.search_matches = PageId::ALL.to_vec();
        self.sidebar_matches = self.search_matches.clone();

        let comp_count = PageId::component_count();
        ui.label(cx, ids!(rail_callout_body)).set_text(
            cx,
            &format!(
                "{comp_count} GPU-rendered Rust components aligned to shadcn/ui Base. Zero DOM layout overhead."
            ),
        );
        ui.button(cx, ids!(intro_count_pill))
            .set_text(cx, &format!("{comp_count} Controls"));

        self.ensure_page_group_initialized(cx, ui, startup_page);
        self.sync_page(cx, ui, false);
    }

    /// Lazily initializes the widget state for `page`'s group on first visit so initial portal
    /// boot does not pay for all 63 pages (including 10,000-row virtual grids/workbenches).
    fn ensure_page_group_initialized(&mut self, cx: &mut Cx, ui: &WidgetRef, page: PageId) {
        match page {
            PageId::WorkspaceSettings if !self.lazy_init.settings_block => {
                self.lazy_init.settings_block = true;
                self.init_settings_block(cx, ui);
            }
            #[cfg(feature = "forms")]
            PageId::Combobox
            | PageId::Form
            | PageId::NumberInput
            | PageId::PasswordInput
            | PageId::RadioGroup
            | PageId::SearchInput
            | PageId::Slider
            | PageId::Textarea
                if !self.lazy_init.forms =>
            {
                self.lazy_init.forms = true;
                self.init_forms_group(cx, ui);
            }
            #[cfg(feature = "overlays")]
            PageId::ContextMenu | PageId::Popover if !self.lazy_init.overlays => {
                self.lazy_init.overlays = true;
                self.init_overlays_group(cx, ui);
            }
            #[cfg(feature = "feedback")]
            PageId::Alert
            | PageId::Badge
            | PageId::EmptyState
            | PageId::Progress
            | PageId::Toast
                if !self.lazy_init.feedback =>
            {
                self.lazy_init.feedback = true;
                self.init_feedback_group(cx, ui);
            }
            #[cfg(all(feature = "forms", feature = "overlays", feature = "feedback"))]
            PageId::CreateProject if !self.lazy_init.create_project => {
                self.lazy_init.create_project = true;
                self.create_project.init(cx, ui);
            }
            #[cfg(all(
                feature = "forms",
                feature = "overlays",
                feature = "feedback",
                feature = "workbench",
                feature = "data",
                feature = "dock"
            ))]
            PageId::DataWorkbench if !self.lazy_init.data_workbench => {
                self.lazy_init.data_workbench = true;
                self.data_workbench.init(cx, ui);
            }
            #[cfg(feature = "workbench")]
            PageId::Breadcrumb
            | PageId::CommandPalette
            | PageId::ShortcutRecorder
            | PageId::Sidebar
            | PageId::SplitPane
            | PageId::Tabs
            | PageId::Toolbar
                if !self.lazy_init.workbench =>
            {
                self.lazy_init.workbench = true;
                self.workbench_pages.init(cx, ui);
            }
            #[cfg(feature = "data")]
            PageId::VirtualList if !self.lazy_init.data_virtual_list => {
                self.lazy_init.data_virtual_list = true;
                self.data_pages.init_virtual_list(cx, ui);
            }
            #[cfg(feature = "data")]
            PageId::TreeView if !self.lazy_init.data_tree_view => {
                self.lazy_init.data_tree_view = true;
                self.data_pages.init_tree_view(cx, ui);
            }
            #[cfg(feature = "data")]
            PageId::Table if !self.lazy_init.data_table => {
                self.lazy_init.data_table = true;
                self.data_pages.init_table(cx, ui);
            }
            #[cfg(feature = "data")]
            PageId::DataGrid if !self.lazy_init.data_data_grid => {
                self.lazy_init.data_data_grid = true;
                self.data_pages.init_data_grid(cx, ui);
            }
            #[cfg(feature = "data")]
            PageId::Pagination if !self.lazy_init.data_pagination => {
                self.lazy_init.data_pagination = true;
                self.data_pages.init_pagination(cx, ui);
            }
            #[cfg(feature = "dock")]
            PageId::DockLayout if !self.lazy_init.dock => {
                self.lazy_init.dock = true;
                self.dock_pages.init(cx, ui);
            }
            #[cfg(feature = "graph")]
            PageId::CanvasViewport
            | PageId::GraphControls
            | PageId::MiniMap
            | PageId::NodeGraph
                if !self.lazy_init.graph =>
            {
                self.lazy_init.graph = true;
                self.graph_pages.init(cx, ui);
            }
            #[cfg(all(
                feature = "forms",
                feature = "feedback",
                feature = "workbench",
                feature = "graph",
                feature = "inspector",
                feature = "rich-text"
            ))]
            PageId::GraphStudio if !self.lazy_init.graph_studio => {
                self.lazy_init.graph_studio = true;
                self.graph_studio.init(cx, ui);
            }
            #[cfg(feature = "workbench")]
            PageId::InlineRename if !self.lazy_init.inspector => {
                self.lazy_init.inspector = true;
                self.inspector_pages.init(cx, ui);
            }
            #[cfg(feature = "inspector")]
            PageId::InspectorPanel | PageId::PropertyGrid if !self.lazy_init.inspector => {
                self.lazy_init.inspector = true;
                self.inspector_pages.init(cx, ui);
            }
            #[cfg(feature = "rich-text")]
            PageId::MarkdownView if !self.lazy_init.inspector => {
                self.lazy_init.inspector = true;
                self.inspector_pages.init(cx, ui);
            }
            #[cfg(feature = "adaptive")]
            PageId::Drawer | PageId::NavigationStack if !self.lazy_init.adaptive => {
                self.lazy_init.adaptive = true;
                self.adaptive_pages.init(cx, ui);
            }
            #[cfg(feature = "pickers")]
            PageId::ColorPicker | PageId::DatePicker | PageId::TagInput | PageId::TimePicker
                if !self.lazy_init.pickers =>
            {
                self.lazy_init.pickers = true;
                self.pickers_pages.init(cx, ui);
            }
            #[cfg(feature = "dropzone")]
            PageId::FileDrop if !self.lazy_init.content_input => {
                self.lazy_init.content_input = true;
                self.content_input_pages.init(cx, ui);
            }
            #[cfg(feature = "feedback")]
            PageId::Skeleton if !self.lazy_init.content_input => {
                self.lazy_init.content_input = true;
                self.content_input_pages.init(cx, ui);
            }
            #[cfg(all(
                feature = "forms",
                feature = "feedback",
                feature = "adaptive",
                feature = "pickers",
                feature = "dropzone"
            ))]
            PageId::AdaptiveWorkspace if !self.lazy_init.adaptive_workspace => {
                self.lazy_init.adaptive_workspace = true;
                self.adaptive_workspace.init(cx, ui);
            }
            _ => {}
        }
    }

    fn web_hash_page(cx: &Cx) -> Option<PageId> {
        if let OsType::Web(params) = cx.os_type() {
            PageId::from_slug(&params.hash)
        } else {
            None
        }
    }

    pub(crate) fn active_page(&self) -> PageId {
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
        let hdr = ui.widget(cx, ids!(top_header));
        hdr.view(cx, ids!(search_pill))
            .set_visible(cx, show_search_pill);
        hdr.view(cx, ids!(top_nav_cluster))
            .set_visible(cx, show_full_header);
        hdr.view(cx, ids!(header_extra_a))
            .set_visible(cx, show_full_header);
        hdr.view(cx, ids!(header_extra_b))
            .set_visible(cx, show_full_header);
        hdr.widget(cx, ids!(mobile_menu_btn))
            .set_visible(cx, !show_sidebar);
        hdr.widget(cx, ids!(mobile_search_btn))
            .set_visible(cx, !show_search_pill);
        ui.widget(cx, ids!(live_event_pill))
            .set_visible(cx, show_full_header);

        let copy_label = if width < 480.0 { "Copy" } else { "Copy Page" };
        ui.widget(cx, ids!(center_title_bar))
            .button(cx, ids!(copy_page_btn))
            .set_text(cx, copy_label);

        let pad = if width < 520.0 { 12.0 } else { 32.0 };
        let side_w = if show_sidebar { 240.0 } else { 0.0 };
        let toc_w = if show_toc { 248.0 } else { 0.0 };
        let max_col_w = if self.active_page().meta().section == TopSection::Blocks {
            720.0
        } else {
            672.0
        };
        let col_w = (width - side_w - toc_w - pad * 2.0).clamp(272.0, max_col_w);
        if let Some(mut sc) = ui.widget(cx, ids!(center_scroll)).borrow_mut::<View>() {
            sc.layout.padding.left = pad;
            sc.layout.padding.right = pad;
        }
        if let Some(mut col) = ui.widget(cx, ids!(center_column)).borrow_mut::<View>() {
            col.walk.width = Size::Fixed(col_w);
        }
    }

    pub fn sync_page(&mut self, cx: &mut Cx, ui: &WidgetRef, reset_scroll: bool) {
        self.doc_selection.clear(cx);
        let active = self.active_page();
        let _ = active;
        self.ensure_page_group_initialized(cx, ui, active);
        let meta = active.meta();

        #[cfg(feature = "forms")]
        if active != PageId::NativeSelect {
            ui.kit_native_select(cx, ids!(shx_nsel_hero))
                .close_popup(cx);
            ui.kit_native_select(cx, ids!(shx_nsel_sm)).close_popup(cx);
        }

        let center_col = ui.widget(cx, ids!(center_column));
        for page in PAGES {
            let is_cur = page.id == active;
            center_col
                .view(cx, page.container_id)
                .set_visible(cx, is_cur);
        }
        self.apply_sidebar_filter(cx, ui);

        let hdr = ui.widget(cx, ids!(top_header));
        hdr.web_nav_button(cx, ids!(top_nav_docs))
            .set_active(cx, meta.section == TopSection::Docs);
        hdr.web_nav_button(cx, ids!(top_nav_components))
            .set_active(cx, meta.section == TopSection::Components);
        hdr.web_nav_button(cx, ids!(top_nav_blocks))
            .set_active(cx, meta.section == TopSection::Blocks);

        let title_bar = center_col.widget(cx, ids!(center_title_bar));
        title_bar.label(cx, ids!(page_h1)).set_text(cx, meta.title);
        let copy_label = if self.last_viewport_width > 0.0 && self.last_viewport_width < 480.0 {
            "Copy"
        } else {
            "Copy Page"
        };
        title_bar
            .button(cx, ids!(copy_page_btn))
            .set_text(cx, copy_label);
        center_col
            .label(cx, ids!(page_lead))
            .set_text(cx, meta.lead);

        if self.last_viewport_width > 0.0 {
            self.apply_responsive_chrome(cx, ui, self.last_viewport_width);
        } else {
            let max_col_w = if meta.section == TopSection::Blocks {
                720.0
            } else {
                672.0
            };
            if let Some(mut col) = center_col.borrow_mut::<View>() {
                col.walk.width = Size::Fixed(max_col_w);
            }
        }

        #[cfg(feature = "overlays")]
        if self.lazy_init.overlays {
            ui.widget(cx, ids!(page_popover))
                .view(cx, ids!(pop_unmount_wrap))
                .set_visible(cx, self.pop_trigger_mounted);
        }

        let show_component_docs = meta.section == TopSection::Components;
        let footer_docs = center_col.widget(cx, ids!(component_footer_docs));
        footer_docs.set_visible(cx, show_component_docs);
        if show_component_docs {
            let cargo_snippet = install_cargo_snippet_for(meta.feature);
            let install_src: &str = if self.install_nix_tab {
                INSTALL_NIX_SNIPPET
            } else {
                &cargo_snippet
            };
            let (inst_nums, inst_body) = with_line_numbers(install_src);
            footer_docs
                .label(cx, ids!(inst_code_nums))
                .set_text(cx, &inst_nums);
            footer_docs
                .label(cx, ids!(inst_code_body))
                .set_text(cx, &inst_body);
            footer_docs
                .web_nav_button(cx, ids!(inst_tab_cargo))
                .set_active(cx, !self.install_nix_tab);
            footer_docs
                .web_nav_button(cx, ids!(inst_tab_nix))
                .set_active(cx, self.install_nix_tab);
            footer_docs
                .button(cx, ids!(copy_install_btn))
                .set_text(cx, "Copy");

            let (usage_nums, usage_body) = with_line_numbers(meta.usage_code);
            footer_docs
                .label(cx, ids!(usage_code_nums))
                .set_text(cx, &usage_nums);
            footer_docs
                .label(cx, ids!(usage_code_body))
                .set_text(cx, &usage_body);
            footer_docs
                .button(cx, ids!(copy_usage_btn))
                .set_text(cx, "Copy");
        }

        // Subtabs (`Makepad Base`, `Rust API`, `Tokens & A11y`)
        let subtabs = center_col.widget(cx, ids!(center_subtab_bar));
        subtabs
            .web_nav_button(cx, ids!(subtab_preview))
            .set_active(cx, self.subtab_index == 0);
        subtabs
            .web_nav_button(cx, ids!(subtab_rust))
            .set_active(cx, self.subtab_index == 1);
        subtabs
            .web_nav_button(cx, ids!(subtab_specs))
            .set_active(cx, self.subtab_index == 2);
        let pill = if self.events_count == 0 {
            "Interactive · WebGL2".to_owned()
        } else {
            format!("{} · #{}", self.last_event, self.events_count)
        };
        subtabs.label(cx, ids!(live_event_pill)).set_text(cx, &pill);

        let show_callout = self.subtab_index != 0;
        center_col
            .kit_code_container(cx, ids!(subtab_callout))
            .set_visible(cx, show_callout);
        center_col
            .view(cx, ids!(subtab_spacer))
            .set_visible(cx, show_callout);
        if self.subtab_index == 1 {
            let (nums, body) = with_line_numbers(meta.usage_code);
            center_col
                .label(cx, ids!(subtab_callout_nums))
                .set_text(cx, &nums);
            center_col
                .label(cx, ids!(subtab_callout_text))
                .set_text(cx, &body);
        } else if self.subtab_index == 2 {
            let spec_text = "// Theme palette : mod.kit.palette (shadcn/ui Base Light & Dark)\n// Focus ring    : 3px outer halo; disabled stops skipped by Tab\n// Overlay host  : Single `host := KitHost{}` at end of Window.body";
            let (nums, body) = with_line_numbers(spec_text);
            center_col
                .label(cx, ids!(subtab_callout_nums))
                .set_text(cx, &nums);
            center_col
                .label(cx, ids!(subtab_callout_text))
                .set_text(cx, &body);
        }

        // Right-rail `On This Page` links
        let toc_rail = ui.widget(cx, ids!(right_toc_rail));
        let toc_ids = [
            ids!(toc_0),
            ids!(toc_1),
            ids!(toc_2),
            ids!(toc_3),
            ids!(toc_4),
        ];
        for (idx, id) in toc_ids.iter().enumerate() {
            let btn = toc_rail.web_nav_button(cx, *id);
            btn.set_text(cx, meta.toc[idx].0);
            btn.set_active(cx, idx == self.active_toc);
        }

        // Footer pager labels
        let pager = center_col.widget(cx, ids!(center_footer_pager));
        let prev_title = format!("← {}", active.prev().meta().title);
        let next_title = format!("{} →", active.next().meta().title);
        pager
            .button(cx, ids!(footer_prev_btn))
            .set_text(cx, &prev_title);
        pager
            .button(cx, ids!(footer_next_btn))
            .set_text(cx, &next_title);

        if active == PageId::WorkspaceSettings {
            let note = self.last_settings_note.clone();
            self.sync_settings_status(cx, ui, &note);
        }

        if reset_scroll {
            self.active_toc = 0;
            self.scroll_goal_y = None;
            self.scroll_latch_dirty = true;
            self.pre_event_center_scroll_y = None;
            self.stationary_center_scroll_lock = false;
            self.stationary_lock_anchor_abs = None;
            toc_rail
                .web_nav_button(cx, ids!(toc_0))
                .set_active(cx, true);
            for id in &toc_ids[1..] {
                toc_rail.web_nav_button(cx, *id).set_active(cx, false);
            }
            let center = ui.view(cx, ids!(center_scroll));
            center.set_scroll_pos(cx, dvec2(0.0, 0.0));
            center.redraw(cx);
        }

        if self.last_viewport_width > 0.0 {
            self.apply_responsive_chrome(cx, ui, self.last_viewport_width);
        }
    }

    pub(crate) fn navigate_to(&mut self, cx: &mut Cx, ui: &WidgetRef, target: PageId) {
        self.navigate_to_inner(cx, ui, target, true);
    }

    pub(crate) fn close_active_page_overlays(&mut self, cx: &mut Cx, ui: &WidgetRef) {
        let cur = self.active_page();
        self.close_page_overlays(cx, ui, cur);
    }

    fn close_page_overlays_on_leave(
        &mut self,
        cx: &mut Cx,
        ui: &WidgetRef,
        prev: PageId,
        next: PageId,
    ) {
        if prev != next {
            self.close_page_overlays(cx, ui, prev);
        }
    }

    fn close_page_overlays(&mut self, cx: &mut Cx, ui: &WidgetRef, prev: PageId) {
        let _ = (&mut *cx, ui, prev);
        #[cfg(feature = "forms")]
        match prev {
            PageId::PasswordInput => {
                ui.kit_password_input(cx, ids!(pw_hero))
                    .set_revealed(cx, false);
                ui.kit_password_input(cx, ids!(pw_reveal_sel))
                    .set_revealed(cx, false);
            }
            PageId::Combobox => {
                ui.kit_combo_box(cx, ids!(cb_hero)).close(cx);
                ui.kit_combo_box(cx, ids!(cb_async)).close(cx);
            }
            PageId::Form => {
                ui.kit_combo_box(cx, ids!(form_owner)).close(cx);
            }
            _ => {}
        }
        #[cfg(feature = "overlays")]
        match prev {
            PageId::Popover => {
                ui.kit_popover(cx, ids!(pop_hero)).close(cx);
                ui.kit_popover(cx, ids!(pop_corner_tl)).close(cx);
                ui.kit_popover(cx, ids!(pop_corner_tr)).close(cx);
                ui.kit_popover(cx, ids!(pop_ephemeral)).close(cx);
            }
            PageId::ContextMenu => {
                ui.kit_context_menu(cx, ids!(ctx_hero)).close(cx);
            }
            _ => {}
        }
        #[cfg(feature = "feedback")]
        if prev == PageId::Toast {
            let _ = ui.kit_toast(cx, ids!(portal_toaster)).clear_all(cx);
        }
        #[cfg(all(feature = "forms", feature = "overlays", feature = "feedback"))]
        if prev == PageId::CreateProject {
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
        if prev == PageId::DataWorkbench {
            self.data_workbench.close_overlays(cx, ui);
        }
        #[cfg(feature = "adaptive")]
        if prev == PageId::Drawer {
            self.adaptive_pages.close_overlays(cx, ui);
        }
        #[cfg(feature = "pickers")]
        if matches!(
            prev,
            PageId::DatePicker | PageId::TimePicker | PageId::ColorPicker
        ) {
            self.pickers_pages.close_overlays(cx, ui);
        }
        #[cfg(all(
            feature = "forms",
            feature = "feedback",
            feature = "adaptive",
            feature = "pickers",
            feature = "dropzone"
        ))]
        if prev == PageId::AdaptiveWorkspace {
            self.adaptive_workspace.close_overlays(cx, ui);
        }
        self.shadcn_overlays_data.close_overlays(cx, ui);
    }

    fn navigate_to_inner(
        &mut self,
        cx: &mut Cx,
        ui: &WidgetRef,
        target: PageId,
        push_browser_url: bool,
    ) {
        let prev = self.active_page();
        self.close_page_overlays_on_leave(cx, ui, prev, target);
        cx.set_key_focus(Area::Empty);
        self.scroll_latch_dirty = true;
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
    /// inspecting live `H2` section headings inside the active page and installation footer.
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

    pub(crate) fn record_event(&mut self, cx: &mut Cx, ui: &WidgetRef, label: impl Into<String>) {
        self.events_count += 1;
        self.last_event = label.into();
        let pill = format!("{} · #{}", self.last_event, self.events_count);
        ui.widget(cx, ids!(center_subtab_bar))
            .label(cx, ids!(live_event_pill))
            .set_text(cx, &pill);
    }

    fn is_over_left_sidebar(cx: &Cx, ui: &WidgetRef, abs: Vec2d) -> bool {
        let sb = ui.view(cx, ids!(left_sidebar));
        if !sb.visible() {
            return false;
        }
        let scroll_area = ui.view(cx, ids!(left_sidebar_scroll)).area();
        (abs.x < 240.0 && abs.y >= 64.0)
            || (scroll_area.is_valid(cx) && scroll_area.clipped_rect(cx).contains(abs))
    }

    fn same_sweep_owner(a: Area, b: Area) -> bool {
        match (a, b) {
            (Area::Instance(x), Area::Instance(y)) => {
                x.draw_list_id == y.draw_list_id
                    && x.draw_item_id == y.draw_item_id
                    && x.instance_offset == y.instance_offset
            }
            (Area::Rect(x), Area::Rect(y)) => {
                x.draw_list_id == y.draw_list_id && x.rect_id == y.rect_id
            }
            (Area::Empty, Area::Empty) => true,
            _ => false,
        }
    }

    fn release_scroll_latch_axis(
        cx: &mut Cx,
        ui: &WidgetRef,
        se: &makepad_widgets::event::ScrollEvent,
        owner: Area,
        axis: Vec2Index,
    ) {
        if owner.is_empty() || !owner.is_valid(cx) {
            return;
        }
        let header_area = ui.view(cx, ids!(top_header)).area();
        let left_area = ui.view(cx, ids!(left_sidebar_scroll)).area();
        let center_area = ui.view(cx, ids!(center_scroll)).area();
        let guard = [header_area, left_area, center_area]
            .into_iter()
            .find(|g| g.is_valid(cx) && !Self::same_sweep_owner(*g, owner));
        if let Some(g) = guard {
            cx.sweep_lock(g);
            let _ = cx.is_scroll_owner(se, owner, axis, false);
            cx.sweep_unlock(g);
        }
    }

    /// Pre-dispatch scroll-latch sanitizer called before `ui.handle_event`.
    ///
    /// Web/wheel `ScrollPhase::None` events otherwise latch `CxScrollLatch` for
    /// `WHEEL_LATCH_TIMEOUT` (`500ms`) + smooth-glide duration (`~250ms`), which can trap
    /// subsequent scrolls on a previously hovered pane (`left_sidebar_scroll` vs `center_scroll`),
    /// a hidden page's inner scroller after navigation, or an inner scroller pinned at its limit.
    pub fn prepare_event(&mut self, cx: &mut Cx, ui: &WidgetRef, event: &Event) {
        match event {
            Event::MouseDown(_) | Event::TouchUpdate(_) | Event::WindowLostFocus(_) => {
                self.stationary_center_scroll_lock = false;
                self.stationary_lock_anchor_abs = None;
                return;
            }
            Event::MouseMove(mm) => {
                if self.stationary_center_scroll_lock {
                    let dt = self
                        .last_center_scroll_time
                        .map_or(1.0, |t| (mm.time - t).max(0.0));
                    let moved = self
                        .stationary_lock_anchor_abs
                        .map_or(0.0, |a| (mm.abs - a).length());
                    if (dt > 0.18 && moved > 3.0)
                        || moved > 24.0
                        || Self::is_over_left_sidebar(cx, ui, mm.abs)
                    {
                        self.stationary_center_scroll_lock = false;
                        self.stationary_lock_anchor_abs = None;
                    }
                }
                return;
            }
            Event::Scroll(_) => {}
            _ => return,
        }
        let Event::Scroll(se) = event else {
            return;
        };
        self.pre_event_center_scroll_y = None;
        if cx.sweep_lock_area().is_some() || cx.fingers.blocked_scrolling_exception_area().is_some()
        {
            self.stationary_center_scroll_lock = false;
            self.stationary_lock_anchor_abs = None;
            return;
        }
        let over_left = Self::is_over_left_sidebar(cx, ui, se.abs);
        if over_left {
            self.stationary_center_scroll_lock = false;
            self.stationary_lock_anchor_abs = None;
        } else if self.stationary_center_scroll_lock {
            let dt = self
                .last_center_scroll_time
                .map_or(1.0, |t| (se.time - t).max(0.0));
            let moved = self
                .stationary_lock_anchor_abs
                .map_or(0.0, |a| (se.abs - a).length());
            if (dt > 0.18 && moved > 3.0) || moved > 24.0 {
                self.stationary_center_scroll_lock = false;
                self.stationary_lock_anchor_abs = None;
            }
        }
        let rested = self
            .last_scroll_event_time
            .is_none_or(|prev| se.time < prev || (se.time - prev) > 0.16);
        self.last_scroll_event_time = Some(se.time);
        let dirty = std::mem::take(&mut self.scroll_latch_dirty);
        let root_dl = ui.view(cx, ids!(top_header)).area().draw_list_id();
        let left_dl = ui
            .view(cx, ids!(left_sidebar_scroll))
            .borrow()
            .and_then(|v| v.draw_list_id());
        let center_dl = ui
            .view(cx, ids!(center_scroll))
            .borrow()
            .and_then(|v| v.draw_list_id());
        let owner_x = cx.scroll_owner(Vec2Index::X);
        if !owner_x.is_empty() {
            let ox_dl = owner_x.draw_list_id();
            let ox_desynced = (root_dl.is_some() && ox_dl == root_dl)
                || (left_dl.is_some() && ox_dl == left_dl)
                || (center_dl.is_some() && ox_dl == center_dl);
            if dirty
                || rested
                || ox_desynced
                || !owner_x.is_valid(cx)
                || !owner_x.clipped_rect(cx).contains(se.abs)
            {
                Self::release_scroll_latch_axis(cx, ui, se, owner_x, Vec2Index::X);
            }
        }
        let owner_y = cx.scroll_owner(Vec2Index::Y);
        if !owner_y.is_empty() {
            let owner_dl = owner_y.draw_list_id();
            let owner_is_left = left_dl.is_some() && owner_dl == left_dl;
            let owner_is_center = center_dl.is_some() && owner_dl == center_dl;
            let crossed_column = owner_is_left != over_left;
            let is_inner_or_desynced = !owner_is_left && !owner_is_center;
            let center_rested = !self.stationary_center_scroll_lock && owner_is_center && rested;
            if dirty
                || !owner_y.is_valid(cx)
                || crossed_column
                || is_inner_or_desynced
                || center_rested
            {
                Self::release_scroll_latch_axis(cx, ui, se, owner_y, Vec2Index::Y);
            }
        }
        if self.stationary_center_scroll_lock
            && !over_left
            && !se.modifiers.control
            && !se.modifiers.logo
            && se.scroll.y.abs() > f64::EPSILON
            && se.scroll.y.abs() >= se.scroll.x.abs()
        {
            let center = ui.view(cx, ids!(center_scroll));
            if let Some(ext) = center.scroll_extent() {
                let max_y = ext.max().y;
                if max_y > 0.5 {
                    let next_y = (ext.pos.y + se.scroll.y).clamp(0.0, max_y);
                    self.scroll_goal_y = None;
                    self.last_center_scroll_time = Some(se.time);
                    if (next_y - ext.pos.y).abs() > 0.01 {
                        center.set_scroll_pos(cx, dvec2(0.0, next_y));
                        center.redraw(cx);
                    }
                    se.handled_y.set(true);
                    return;
                }
            }
        }
        if !over_left {
            self.pre_event_center_scroll_y = ui
                .view(cx, ids!(center_scroll))
                .scroll_extent()
                .map(|ext| ext.pos.y);
        }
    }

    fn build_selection_regions(&self, cx: &mut Cx, ui: &WidgetRef) -> Vec<SelectableRegionSpec> {
        let (mut regions, modal_locked) = collect_active_overlay_selection_regions(cx, ui);
        if !modal_locked {
            let win_area = ui.widget(cx, ids!(main_window)).area();
            let win_backdrop = (!win_area.is_empty()).then_some(win_area);
            regions.push(
                SelectableRegionSpec::inline(
                    ui.widget(cx, ids!(center_column)),
                    Some(ui.widget(cx, ids!(center_scroll))),
                    true,
                )
                .with_allowed_backdrop(win_backdrop),
            );
            regions.push(
                SelectableRegionSpec::inline(ui.widget(cx, ids!(right_toc_rail)), None, false)
                    .with_allowed_backdrop(win_backdrop),
            );
            regions.push(
                SelectableRegionSpec::inline(
                    ui.widget(cx, ids!(left_sidebar)),
                    Some(ui.widget(cx, ids!(left_sidebar_scroll))),
                    false,
                )
                .with_allowed_backdrop(win_backdrop),
            );
            regions.push(
                SelectableRegionSpec::inline(ui.widget(cx, ids!(top_header)), None, false)
                    .with_allowed_backdrop(win_backdrop),
            );
        }
        regions
    }

    pub fn handle_event(&mut self, cx: &mut Cx, ui: &WidgetRef, event: &Event) {
        let _sel_scope = SelectableHostScope::enter();
        if let Event::WindowGeomChange(geom) = event {
            self.last_viewport_width = geom.new_geom.inner_size.x;
            self.apply_responsive_chrome(cx, ui, self.last_viewport_width);
        }
        // Forward unhandled vertical wheel/trackpad scrolls over the sticky top header,
        // right-rail `On This Page` column, or margins directly to `center_scroll` so the
        // entire document viewport scrolls seamlessly without dead zones (preserving
        // independent scrolling inside `left_sidebar` and modal/popup `sweep_lock` scopes).
        if let Event::Scroll(se) = event {
            if se.handled_y.get() {
                self.scroll_goal_y = None;
            } else if se.scroll.y.abs() > f64::EPSILON
                && !se.modifiers.control
                && !se.modifiers.logo
                && cx.sweep_lock_area().is_none()
                && cx.fingers.blocked_scrolling_exception_area().is_none()
                && !Self::is_over_left_sidebar(cx, ui, se.abs)
            {
                let center = ui.view(cx, ids!(center_scroll));
                if let Some(ext) = center.scroll_extent() {
                    let max_y = ext.max().y;
                    if max_y > 0.5 {
                        let next_y = (ext.pos.y + se.scroll.y).clamp(0.0, max_y);
                        if (next_y - ext.pos.y).abs() > 0.01 {
                            self.scroll_goal_y = None;
                            center.set_scroll_pos(cx, dvec2(0.0, next_y));
                            center.redraw(cx);
                            se.handled_y.set(true);
                        }
                    }
                }
            }
            if let Some(before_y) = self.pre_event_center_scroll_y.take() {
                if let Some(after_y) = ui
                    .view(cx, ids!(center_scroll))
                    .scroll_extent()
                    .map(|ext| ext.pos.y)
                {
                    if (after_y - before_y).abs() > 0.05 {
                        self.stationary_center_scroll_lock = true;
                        self.stationary_lock_anchor_abs = Some(se.abs);
                        self.last_center_scroll_time = Some(se.time);
                    }
                }
            }
        }
        let active = self.active_page();
        let _ = active;
        #[cfg(feature = "adaptive")]
        if self.lazy_init.adaptive
            && (matches!(active, PageId::Drawer | PageId::NavigationStack)
                || matches!(event, Event::WindowGeomChange(_)))
        {
            self.adaptive_pages.handle_event(cx, ui, event);
        }
        #[cfg(all(
            feature = "forms",
            feature = "feedback",
            feature = "adaptive",
            feature = "pickers",
            feature = "dropzone"
        ))]
        if active == PageId::AdaptiveWorkspace {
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
        if matches!(
            active,
            PageId::Breadcrumb
                | PageId::CommandPalette
                | PageId::ShortcutRecorder
                | PageId::Sidebar
                | PageId::SplitPane
                | PageId::Tabs
                | PageId::Toolbar
        ) && self.workbench_pages.handle_key_event(cx, ui, event)
        {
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
            if active == PageId::DataWorkbench {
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
            if active == PageId::GraphStudio {
                if let Some(note) = self.graph_studio.handle_key_event(cx, ui, event) {
                    self.record_event(cx, ui, note);
                    return;
                }
            }
            let blocked = {
                #[cfg(feature = "workbench")]
                {
                    let wb_cap =
                        self.lazy_init.workbench && self.workbench_pages.is_capturing_keys(cx, ui);
                    #[cfg(all(
                        feature = "forms",
                        feature = "overlays",
                        feature = "feedback",
                        feature = "data",
                        feature = "dock"
                    ))]
                    let dw_cap = self.lazy_init.data_workbench
                        && self.data_workbench.is_capturing_keys(cx, ui);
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
            let search_captured = self.handle_search_key_event(cx, ui, ke, blocked);
            if !search_captured
                && !blocked
                && cx.sweep_lock_area().is_none()
                && !Self::any_text_editor_focused(cx)
                && !ke.modifiers.alt
                && !ke.modifiers.control
            {
                let key_focus_empty = cx.key_focus().is_empty();
                let center = ui.view(cx, ids!(center_scroll));
                if let Some(ext) = center.scroll_extent() {
                    let max_y = ext.max().y;
                    if max_y > 0.5 {
                        let page_step = (ext.visible.y - 72.0).max(160.0);
                        let base_y = self
                            .scroll_goal_y
                            .filter(|(_, t)| ke.time >= *t && (ke.time - *t) < 0.38)
                            .map_or(ext.pos.y, |(y, _)| y);
                        let target_opt = match ke.key_code {
                            KeyCode::ArrowDown if ke.modifiers.logo => Some(max_y),
                            KeyCode::ArrowUp if ke.modifiers.logo => Some(0.0),
                            KeyCode::End if !ke.modifiers.logo => Some(max_y),
                            KeyCode::Home if !ke.modifiers.logo => Some(0.0),
                            KeyCode::PageDown if !ke.modifiers.logo => Some(base_y + page_step),
                            KeyCode::PageUp if !ke.modifiers.logo => Some(base_y - page_step),
                            KeyCode::Space if key_focus_empty && !ke.modifiers.logo => {
                                Some(if ke.modifiers.shift {
                                    base_y - page_step
                                } else {
                                    base_y + page_step
                                })
                            }
                            KeyCode::ArrowDown if key_focus_empty && !ke.modifiers.logo => {
                                Some(base_y + 72.0)
                            }
                            KeyCode::ArrowUp if key_focus_empty && !ke.modifiers.logo => {
                                Some(base_y - 72.0)
                            }
                            _ => None,
                        };
                        if let Some(raw_target) = target_opt {
                            let goal = raw_target.clamp(0.0, max_y);
                            self.scroll_goal_y = Some((goal, ke.time));
                            center.smooth_scroll_to(cx, dvec2(0.0, goal));
                        }
                    }
                }
            }
            let menu_open = ui.kit_host(cx, ids!(host)).has_open_menu(cx);
            let text_editor_focused = Self::any_text_editor_focused(cx);
            let regions = if self.doc_selection.event_needs_regions(event) {
                self.build_selection_regions(cx, ui)
            } else {
                Vec::new()
            };
            self.doc_selection.handle_post_event(
                cx,
                event,
                &regions,
                text_editor_focused,
                blocked || search_captured,
                menu_open,
            );
        } else {
            let menu_open = ui.kit_host(cx, ids!(host)).has_open_menu(cx);
            let text_editor_focused = Self::any_text_editor_focused(cx);
            let regions = if self.doc_selection.event_needs_regions(event) {
                self.build_selection_regions(cx, ui)
            } else {
                Vec::new()
            };
            self.doc_selection.handle_post_event(
                cx,
                event,
                &regions,
                text_editor_focused,
                false,
                menu_open,
            );
        }
        #[cfg(feature = "forms")]
        if let Some(is_preedit) = self.pending_srch_ime_sim {
            let srch_ime = ui.kit_search_input(cx, ids!(srch_ime));
            if srch_ime.focused(cx) {
                self.pending_srch_ime_sim = None;
                let ev = Event::TextInput(TextInputEvent {
                    input: if is_preedit {
                        "project".to_owned()
                    } else {
                        "project-team".to_owned()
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
        if matches!(event, Event::Draw(_)) && active == PageId::DataWorkbench {
            self.data_workbench.post_draw_sync(cx, ui);
        }
    }

    pub fn handle_actions(&mut self, cx: &mut Cx, ui: &WidgetRef, actions: &Actions) {
        // O(1) short-circuit: pure scroll & passive `ViewAction` hover ticks perform 0 widget borrows!
        let has_interactive_action = actions.iter().any(|action| {
            action
                .as_widget_action()
                .is_some_and(|wa| wa.action.downcast_ref::<ViewAction>().is_none())
        });
        if !has_interactive_action {
            return;
        }

        // 1. Top Header Chrome (scoped directly to `top_header`)
        let hdr = ui.widget(cx, ids!(top_header));
        if hdr
            .web_nav_button(cx, ids!(theme_toggle_btn))
            .clicked(actions)
        {
            let next = if base_theme(cx) == BaseTheme::Light {
                BaseTheme::Dark
            } else {
                BaseTheme::Light
            };
            set_base_theme(cx, next);
            self.record_event(
                cx,
                ui,
                if next == BaseTheme::Dark {
                    "Theme: Dark"
                } else {
                    "Theme: Light"
                },
            );
            cx.request_live_edit();
            return;
        }
        if hdr
            .web_nav_button(cx, ids!(brand_home_btn))
            .clicked(actions)
        {
            if self.active_page() != PageId::Introduction {
                self.navigate_to(cx, ui, PageId::Introduction);
            }
            return;
        }
        if hdr.web_nav_button(cx, ids!(top_nav_docs)).clicked(actions) {
            if self.active_page().meta().section != TopSection::Docs {
                self.navigate_to(cx, ui, PageId::Introduction);
            }
            return;
        }
        if hdr
            .web_nav_button(cx, ids!(top_nav_components))
            .clicked(actions)
        {
            if self.active_page().meta().section != TopSection::Components {
                self.navigate_to(cx, ui, PageId::Button);
            }
            return;
        }
        if hdr
            .web_nav_button(cx, ids!(top_nav_blocks))
            .clicked(actions)
            || hdr.button(cx, ids!(cta_blocks_btn)).clicked(actions)
            || ui
                .widget(cx, ids!(right_toc_rail))
                .button(cx, ids!(rail_open_block_btn))
                .clicked(actions)
        {
            self.navigate_to(cx, ui, PageId::WorkspaceSettings);
            return;
        }
        if hdr.button(cx, ids!(repo_copy_btn)).clicked(actions) {
            cx.copy_to_clipboard("https://github.com/futuping/makepad-kit");
            self.record_event(cx, ui, "Copied GitHub URL");
            return;
        }
        if hdr
            .web_nav_button(cx, ids!(search_trigger_btn))
            .clicked(actions)
            || hdr.button(cx, ids!(mobile_menu_btn)).clicked(actions)
            || hdr.button(cx, ids!(mobile_search_btn)).clicked(actions)
        {
            self.open_command_search(cx, ui);
            return;
        }

        // 2. Command Search Modal (`⌘K`)
        let dlg = ui.widget(cx, ids!(cmd_search_dialog));
        let (cmd_q_opt, cmd_submitted) =
            Self::poll_portal_search_box(cx, &dlg, ids!(cmd_search_input), actions);
        if let Some(q) = cmd_q_opt {
            self.update_search_results(cx, ui, &q);
            if cmd_submitted {
                let target = self
                    .search_matches
                    .get(self.search_selected_index)
                    .or_else(|| self.search_matches.first())
                    .copied();
                if let Some(pid) = target {
                    ui.kit_dialog(cx, ids!(cmd_search_dialog)).close(cx);
                    self.navigate_to(cx, ui, pid);
                }
            }
            return;
        }
        if ui
            .kit_dialog(cx, ids!(cmd_search_dialog))
            .confirmed(actions)
        {
            let target = self
                .search_matches
                .get(self.search_selected_index)
                .or_else(|| self.search_matches.first())
                .copied();
            if let Some(pid) = target {
                ui.kit_dialog(cx, ids!(cmd_search_dialog)).close(cx);
                self.navigate_to(cx, ui, pid);
            }
            return;
        }
        for slot_i in 0..CMD_SEARCH_SLOTS {
            if dlg
                .web_nav_button(cx, Self::cmd_result_slot_id(slot_i))
                .clicked(actions)
            {
                if let Some(&target) = self.search_matches.get(slot_i) {
                    ui.kit_dialog(cx, ids!(cmd_search_dialog)).close(cx);
                    self.navigate_to(cx, ui, target);
                }
                return;
            }
        }

        // 3. Left Sidebar Live Component Filter & Navigation (scoped directly to `left_sidebar`)
        let sidebar = ui.widget(cx, ids!(left_sidebar));
        let (side_q_opt, side_submitted) =
            Self::poll_portal_search_box(cx, &sidebar, ids!(sidebar_filter_input), actions);
        if let Some(q) = side_q_opt {
            self.sidebar_filter_query = q;
            self.apply_sidebar_filter(cx, ui);
            if side_submitted {
                if let Some(&top_match) = self.sidebar_matches.first() {
                    self.navigate_to(cx, ui, top_match);
                }
            }
            return;
        }
        if sidebar
            .button(cx, ids!(sidebar_filter_reset_btn))
            .clicked(actions)
        {
            self.clear_sidebar_filter(cx, ui);
            Self::focus_portal_search_box(cx, ui, ids!(sidebar_filter_input));
            return;
        }
        for page in PAGES {
            if sidebar.web_nav_button(cx, page.sidebar_id).clicked(actions) {
                self.navigate_to(cx, ui, page.id);
                return;
            }
        }

        // 4. Center Header, Subtabs, Footer Docs, Pager, and Right-Rail TOC
        let center_col = ui.widget(cx, ids!(center_column));
        let title_bar = center_col.widget(cx, ids!(center_title_bar));
        let pager = center_col.widget(cx, ids!(center_footer_pager));
        if title_bar.button(cx, ids!(prev_page_btn)).clicked(actions)
            || pager.button(cx, ids!(footer_prev_btn)).clicked(actions)
        {
            let target = self.active_page().prev();
            self.navigate_to(cx, ui, target);
            return;
        }
        if title_bar.button(cx, ids!(next_page_btn)).clicked(actions)
            || pager.button(cx, ids!(footer_next_btn)).clicked(actions)
        {
            let target = self.active_page().next();
            self.navigate_to(cx, ui, target);
            return;
        }
        if title_bar.button(cx, ids!(copy_page_btn)).clicked(actions) {
            cx.copy_to_clipboard(self.active_page().meta().hero_code);
            title_bar
                .button(cx, ids!(copy_page_btn))
                .set_text(cx, "Copied");
            self.record_event(cx, ui, "Copied page DSL");
            return;
        }

        let footer_docs = center_col.widget(cx, ids!(component_footer_docs));
        if footer_docs
            .button(cx, ids!(copy_install_btn))
            .clicked(actions)
        {
            let cargo_src = install_cargo_snippet_for(self.active_page().meta().feature);
            let src: &str = if self.install_nix_tab {
                INSTALL_NIX_SNIPPET
            } else {
                &cargo_src
            };
            cx.copy_to_clipboard(src);
            footer_docs
                .button(cx, ids!(copy_install_btn))
                .set_text(cx, "Copied");
            return;
        }
        if footer_docs
            .button(cx, ids!(copy_usage_btn))
            .clicked(actions)
        {
            cx.copy_to_clipboard(self.active_page().meta().usage_code);
            footer_docs
                .button(cx, ids!(copy_usage_btn))
                .set_text(cx, "Copied");
            return;
        }
        if footer_docs
            .web_nav_button(cx, ids!(inst_tab_cargo))
            .clicked(actions)
        {
            self.install_nix_tab = false;
            self.sync_page(cx, ui, false);
            return;
        }
        if footer_docs
            .web_nav_button(cx, ids!(inst_tab_nix))
            .clicked(actions)
        {
            self.install_nix_tab = true;
            self.sync_page(cx, ui, false);
            return;
        }

        let subtabs = center_col.widget(cx, ids!(center_subtab_bar));
        if subtabs
            .web_nav_button(cx, ids!(subtab_preview))
            .clicked(actions)
        {
            self.subtab_index = 0;
            self.sync_page(cx, ui, false);
            return;
        }
        if subtabs
            .web_nav_button(cx, ids!(subtab_rust))
            .clicked(actions)
        {
            self.subtab_index = 1;
            self.sync_page(cx, ui, false);
            return;
        }
        if subtabs
            .web_nav_button(cx, ids!(subtab_specs))
            .clicked(actions)
        {
            self.subtab_index = 2;
            self.sync_page(cx, ui, false);
            return;
        }

        let toc_rail = ui.widget(cx, ids!(right_toc_rail));
        let toc_ids = [
            ids!(toc_0),
            ids!(toc_1),
            ids!(toc_2),
            ids!(toc_3),
            ids!(toc_4),
        ];
        for (idx, id) in toc_ids.iter().enumerate() {
            if toc_rail.web_nav_button(cx, *id).clicked(actions) {
                self.active_toc = idx;
                let y = self.resolve_toc_scroll_y(cx, ui, idx);
                self.scroll_goal_y = None;
                ui.view(cx, ids!(center_scroll))
                    .smooth_scroll_to(cx, dvec2(0.0, y));
                self.sync_page(cx, ui, false);
                return;
            }
        }

        // 5. Active-Page-Only Demo Dispatch (zero hidden-page DFS walks!)
        let active = self.active_page();
        let _ = active;
        if self.handle_resident_page_actions(cx, ui, active, actions) {
            return;
        }

        match active {
            PageId::WorkspaceSettings => {
                self.handle_settings_block_actions(cx, ui, actions);
            }
            #[cfg(feature = "forms")]
            PageId::Combobox
            | PageId::Form
            | PageId::NumberInput
            | PageId::PasswordInput
            | PageId::RadioGroup
            | PageId::SearchInput
            | PageId::Slider
            | PageId::Textarea => {
                let _ = self.handle_forms_page_actions(cx, ui, actions);
            }
            #[cfg(feature = "overlays")]
            PageId::ContextMenu | PageId::Popover => {
                let _ = self.handle_overlays_page_actions(cx, ui, actions);
            }
            #[cfg(feature = "feedback")]
            PageId::Alert
            | PageId::Badge
            | PageId::EmptyState
            | PageId::Progress
            | PageId::Toast => {
                let _ = self.handle_feedback_page_actions(cx, ui, actions);
            }
            #[cfg(all(feature = "forms", feature = "overlays", feature = "feedback"))]
            PageId::CreateProject => {
                let _ = self.create_project.handle_actions(cx, ui, actions);
            }
            #[cfg(all(
                feature = "forms",
                feature = "overlays",
                feature = "feedback",
                feature = "workbench",
                feature = "data",
                feature = "dock"
            ))]
            PageId::DataWorkbench => {
                if let Some(note) = self.data_workbench.handle_actions(cx, ui, actions) {
                    self.record_event(cx, ui, note);
                }
            }
            #[cfg(feature = "workbench")]
            PageId::Breadcrumb
            | PageId::CommandPalette
            | PageId::ShortcutRecorder
            | PageId::Sidebar
            | PageId::SplitPane
            | PageId::Tabs
            | PageId::Toolbar => {
                if let Some(note) = self.workbench_pages.handle_actions(cx, ui, actions) {
                    self.record_event(cx, ui, note);
                }
            }
            #[cfg(feature = "data")]
            PageId::DataGrid
            | PageId::Pagination
            | PageId::Table
            | PageId::TreeView
            | PageId::VirtualList => {
                if let Some(note) = self.data_pages.handle_actions(cx, ui, actions) {
                    self.record_event(cx, ui, note);
                }
            }
            #[cfg(feature = "dock")]
            PageId::DockLayout => {
                if let Some(note) = self.dock_pages.handle_actions(cx, ui, actions) {
                    self.record_event(cx, ui, note);
                }
            }
            #[cfg(feature = "graph")]
            PageId::CanvasViewport
            | PageId::GraphControls
            | PageId::MiniMap
            | PageId::NodeGraph => {
                if let Some(note) = self.graph_pages.handle_actions(cx, ui, actions) {
                    self.record_event(cx, ui, note);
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
            PageId::GraphStudio => {
                if let Some(note) = self.graph_studio.handle_actions(cx, ui, actions) {
                    self.record_event(cx, ui, note);
                }
            }
            #[cfg(feature = "workbench")]
            PageId::InlineRename => {
                if let Some(note) = self.inspector_pages.handle_actions(cx, ui, actions) {
                    self.record_event(cx, ui, note);
                }
            }
            #[cfg(feature = "inspector")]
            PageId::InspectorPanel | PageId::PropertyGrid => {
                if let Some(note) = self.inspector_pages.handle_actions(cx, ui, actions) {
                    self.record_event(cx, ui, note);
                }
            }
            #[cfg(feature = "rich-text")]
            PageId::MarkdownView => {
                if let Some(note) = self.inspector_pages.handle_actions(cx, ui, actions) {
                    self.record_event(cx, ui, note);
                }
            }
            #[cfg(feature = "adaptive")]
            PageId::Drawer | PageId::NavigationStack => {
                if let Some(note) = self.adaptive_pages.handle_actions(cx, ui, actions) {
                    self.record_event(cx, ui, note);
                }
            }
            #[cfg(feature = "pickers")]
            PageId::ColorPicker | PageId::DatePicker | PageId::TagInput | PageId::TimePicker => {
                if let Some(note) = self.pickers_pages.handle_actions(cx, ui, actions) {
                    self.record_event(cx, ui, note);
                }
            }
            #[cfg(feature = "dropzone")]
            PageId::FileDrop => {
                if let Some(note) = self.content_input_pages.handle_actions(cx, ui, actions) {
                    self.record_event(cx, ui, note);
                }
            }
            #[cfg(feature = "feedback")]
            PageId::Skeleton => {
                if let Some(note) = self.content_input_pages.handle_actions(cx, ui, actions) {
                    self.record_event(cx, ui, note);
                }
            }
            #[cfg(all(
                feature = "forms",
                feature = "feedback",
                feature = "adaptive",
                feature = "pickers",
                feature = "dropzone"
            ))]
            PageId::AdaptiveWorkspace => {
                if let Some(note) = self.adaptive_workspace.handle_actions(cx, ui, actions) {
                    self.record_event(cx, ui, note);
                }
            }
            PageId::AspectRatio
            | PageId::ButtonGroup
            | PageId::Card
            | PageId::CodeBlock
            | PageId::Direction
            | PageId::Item
            | PageId::Kbd
            | PageId::ScrollArea
            | PageId::Typography => {
                if let Some(note) = self.shadcn_resident.handle_actions(cx, ui, actions) {
                    self.record_event(cx, ui, note);
                }
            }
            _ => {
                if let Some(note) = self.shadcn_forms_feedback.handle_actions(cx, ui, actions) {
                    self.record_event(cx, ui, note);
                } else if let Some(note) = self.shadcn_overlays_data.handle_actions(cx, ui, actions)
                {
                    self.record_event(cx, ui, note);
                }
            }
        }
    }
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
            let (nums, body) = with_line_numbers(meta.usage_code);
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
        assert_eq!(PageId::component_count(), 90);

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
    fn portal_toc_and_sidebar_live_filter_work_without_refcell_reborrow() {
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

            // Verify Apple HIG viewport scroll forwarding:
            // 1) Scrolling over right-rail TOC (`x=1320`) and top header (`x=700, y=24`) forwards to `center_scroll`;
            // 2) Scrolling over `left_sidebar` (`x=80`) stays isolated to `left_sidebar_scroll`.
            use makepad_widgets::event::{ScrollEvent, ScrollPhase};
            let right_rail_scroll = Event::Scroll(ScrollEvent {
                window_id: CxWindowPool::id_zero(),
                scroll: dvec2(0.0, 120.0),
                abs: dvec2(1320.0, 300.0),
                modifiers: KeyModifiers::default(),
                handled_x: std::cell::Cell::new(false),
                handled_y: std::cell::Cell::new(false),
                is_mouse: true,
                time: 1.0,
                phase: ScrollPhase::None,
            });
            ui.handle_event(&mut cx, &right_rail_scroll, &mut Scope::empty());
            state.handle_event(&mut cx, &ui, &right_rail_scroll);
            let pos_after_right = ui
                .view(&cx, ids!(center_scroll))
                .scroll_extent()
                .unwrap()
                .pos
                .y;
            assert!(
                (pos_after_right - 120.0).abs() < 0.5,
                "right-rail scroll should forward to center_scroll, got {pos_after_right}"
            );

            let header_scroll = Event::Scroll(ScrollEvent {
                window_id: CxWindowPool::id_zero(),
                scroll: dvec2(0.0, 60.0),
                abs: dvec2(700.0, 24.0),
                modifiers: KeyModifiers::default(),
                handled_x: std::cell::Cell::new(false),
                handled_y: std::cell::Cell::new(false),
                is_mouse: true,
                time: 1.1,
                phase: ScrollPhase::None,
            });
            ui.handle_event(&mut cx, &header_scroll, &mut Scope::empty());
            state.handle_event(&mut cx, &ui, &header_scroll);
            let pos_after_header = ui
                .view(&cx, ids!(center_scroll))
                .scroll_extent()
                .unwrap()
                .pos
                .y;
            assert!(
                (pos_after_header - 180.0).abs() < 0.5,
                "top-header scroll should forward to center_scroll, got {pos_after_header}"
            );

            let sidebar_scroll = Event::Scroll(ScrollEvent {
                window_id: CxWindowPool::id_zero(),
                scroll: dvec2(0.0, 90.0),
                abs: dvec2(80.0, 300.0),
                modifiers: KeyModifiers::default(),
                handled_x: std::cell::Cell::new(false),
                handled_y: std::cell::Cell::new(false),
                is_mouse: true,
                time: 1.2,
                phase: ScrollPhase::None,
            });
            state.prepare_event(&mut cx, &ui, &sidebar_scroll);
            ui.handle_event(&mut cx, &sidebar_scroll, &mut Scope::empty());
            state.handle_event(&mut cx, &ui, &sidebar_scroll);
            let pos_after_sidebar = ui
                .view(&cx, ids!(center_scroll))
                .scroll_extent()
                .unwrap()
                .pos
                .y;
            assert!(
                (pos_after_sidebar - 180.0).abs() < 0.5,
                "left-sidebar scroll must not move center_scroll, got {pos_after_sidebar}"
            );

            // Regression: immediate cross-column & post-navigation wheel sequence (< 500ms
            // `WHEEL_LATCH_TIMEOUT`) must never deadlock `left_sidebar_scroll` or `center_scroll`
            // after clicking a left-sidebar component and scrolling up/down once!
            let center_immediate = Event::Scroll(ScrollEvent {
                window_id: CxWindowPool::id_zero(),
                scroll: dvec2(0.0, 110.0),
                abs: dvec2(680.0, 420.0),
                modifiers: KeyModifiers::default(),
                handled_x: std::cell::Cell::new(false),
                handled_y: std::cell::Cell::new(false),
                is_mouse: true,
                time: 1.25,
                phase: ScrollPhase::None,
            });
            state.prepare_event(&mut cx, &ui, &center_immediate);
            ui.handle_event(&mut cx, &center_immediate, &mut Scope::empty());
            state.handle_event(&mut cx, &ui, &center_immediate);
            let pos_after_cross_to_center = ui
                .view(&cx, ids!(center_scroll))
                .scroll_extent()
                .unwrap()
                .pos
                .y;
            assert!(
                (pos_after_cross_to_center - 290.0).abs() < 0.5,
                "center_scroll must move immediately after left-sidebar scroll, got {pos_after_cross_to_center}"
            );

            let center_up = Event::Scroll(ScrollEvent {
                window_id: CxWindowPool::id_zero(),
                scroll: dvec2(0.0, -90.0),
                abs: dvec2(680.0, 420.0),
                modifiers: KeyModifiers::default(),
                handled_x: std::cell::Cell::new(false),
                handled_y: std::cell::Cell::new(false),
                is_mouse: true,
                time: 1.30,
                phase: ScrollPhase::None,
            });
            state.prepare_event(&mut cx, &ui, &center_up);
            ui.handle_event(&mut cx, &center_up, &mut Scope::empty());
            state.handle_event(&mut cx, &ui, &center_up);
            let pos_after_up = ui
                .view(&cx, ids!(center_scroll))
                .scroll_extent()
                .unwrap()
                .pos
                .y;
            assert!(
                (pos_after_up - 200.0).abs() < 0.5,
                "center_scroll must scroll back up cleanly, got {pos_after_up}"
            );

            let center_down_again = Event::Scroll(ScrollEvent {
                window_id: CxWindowPool::id_zero(),
                scroll: dvec2(0.0, 120.0),
                abs: dvec2(680.0, 420.0),
                modifiers: KeyModifiers::default(),
                handled_x: std::cell::Cell::new(false),
                handled_y: std::cell::Cell::new(false),
                is_mouse: true,
                time: 1.35,
                phase: ScrollPhase::None,
            });
            state.prepare_event(&mut cx, &ui, &center_down_again);
            ui.handle_event(&mut cx, &center_down_again, &mut Scope::empty());
            state.handle_event(&mut cx, &ui, &center_down_again);
            let pos_after_down_again = ui
                .view(&cx, ids!(center_scroll))
                .scroll_extent()
                .unwrap()
                .pos
                .y;
            assert!(
                (pos_after_down_again - 320.0).abs() < 0.5,
                "center_scroll must continue scrolling after up/down cycle, got {pos_after_down_again}"
            );

            // Verify keyboard PageDown schedules smooth scroll goal when no widget holds key focus:
            cx.set_key_focus(Area::Empty);
            let page_down = Event::KeyDown(KeyEvent {
                key_code: KeyCode::PageDown,
                is_repeat: false,
                modifiers: KeyModifiers::default(),
                time: 1.5,
            });
            ui.handle_event(&mut cx, &page_down, &mut Scope::empty());
            state.handle_event(&mut cx, &ui, &page_down);
            assert!(
                state.scroll_goal_y.is_some_and(|(goal, _)| goal > 180.0),
                "PageDown should advance smooth scroll goal beyond 180px, got {:?}",
                state.scroll_goal_y
            );

            // Verify subtab clicks (`Makepad Base`, `Rust API`, `Tokens & A11y`) synchronize line numbers
            // and never trap `key_focus` away from page/Vimium keyboard scrolling:
            state.subtab_index = 1;
            state.sync_page(&mut cx, &ui, false);
            assert!(ui.widget(&cx, ids!(subtab_callout)).visible());
            let rust_nums = ui.label(&cx, ids!(subtab_callout_nums)).text();
            let rust_body = ui.label(&cx, ids!(subtab_callout_text)).text();
            assert_eq!(rust_nums.lines().count(), rust_body.lines().count());

            state.subtab_index = 2;
            state.sync_page(&mut cx, &ui, false);
            let spec_nums = ui.label(&cx, ids!(subtab_callout_nums)).text();
            let spec_body = ui.label(&cx, ids!(subtab_callout_text)).text();
            assert_eq!(spec_nums.lines().count(), spec_body.lines().count());

            state.subtab_index = 0;
            state.sync_page(&mut cx, &ui, false);
            assert!(!ui.widget(&cx, ids!(subtab_callout)).visible());

            // Verify top-left sidebar filter hides non-matching items & sections and shows empty state on 0 matches:
            state.sidebar_filter_query = "zzzz_nonexistent_xyz".to_owned();
            state.apply_sidebar_filter(&mut cx, &ui);
            assert!(ui.view(&cx, ids!(sidebar_filter_empty)).visible());
            assert!(!ui.view(&cx, ids!(sidebar_sec_docs)).visible());
            assert!(!ui.view(&cx, ids!(sidebar_sec_components)).visible());

            state.clear_sidebar_filter(&mut cx, &ui);
            assert!(!ui.view(&cx, ids!(sidebar_filter_empty)).visible());
            assert!(ui.view(&cx, ids!(sidebar_sec_docs)).visible());
            assert!(ui.view(&cx, ids!(sidebar_sec_components)).visible());

            // Verify narrow-viewport responsive chrome survives `sync_page` (e.g. Light/Dark reload):
            state.last_viewport_width = 390.0;
            state.sync_page(&mut cx, &ui, false);
            assert!(!ui.view(&cx, ids!(left_sidebar)).visible());
            assert!(!ui.view(&cx, ids!(right_toc_rail)).visible());
            assert!(ui
                .widget(&cx, ids!(top_header))
                .widget(&cx, ids!(mobile_search_btn))
                .visible());
        });
    }

    #[test]
    fn portal_theme_toggle_rebakes_dark_and_light_palettes() {
        makepad_widgets::test_cx::on_test_cx(|| {
            let mut cx = makepad_widgets::test_cx::checkout_test_cx(register_all);
            let build_portal = |vm: &mut ScriptVm| {
                script_eval!(vm, {
                    use mod.web_root.*
                    PortalUi{}
                })
            };
            let mut ui = cx.with_vm(|vm| {
                let val = build_portal(vm);
                WidgetRef::script_from_value(vm, val)
            });
            let mut state = PortalState::default();
            state.ensure_init(&mut cx, &ui, PageId::Button);
            cx.widget_tree().set_root_widget(ui.clone());

            // Draw once so `theme_toggle_btn`'s `Area` has real screen bounds, then send real MouseDown + MouseUp!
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
            let btn_uid = ui
                .widget(&cx, ids!(top_header))
                .widget(&cx, ids!(theme_toggle_btn))
                .widget_uid();
            let actions = cx.capture_actions(|cx| {
                cx.widget_action(btn_uid, widgets::WebNavAction::Clicked);
            });
            state.handle_actions(&mut cx, &ui, &actions);
            assert_eq!(base_theme(&mut cx), BaseTheme::Dark);
            assert!(cx.pending_live_edit_request);

            // Execute the exact LiveEdit Rebake pass that `app_main!` runs AFTER Frame 1 was drawn:
            cx.pending_live_edit_request = false;
            cx.with_vm(|vm| {
                let val = vm.with_reload(|vm| {
                    register_all(vm);
                    makepad_widgets::makepad_platform::script::reload::ScriptVmReload::run_kept_for_reload(vm);
                    build_portal(vm)
                });
                ui.script_apply(vm, &Apply::Rebake, &mut Scope::empty(), val);
            });
            state.sync_page(&mut cx, &ui, false);

            let h1_dark = ui
                .label(&cx, ids!(page_h1))
                .borrow()
                .expect("page_h1")
                .draw_text
                .color;
            assert!(
                h1_dark.x > 0.9,
                "expected light ink (>0.9) on dark theme after Rebake, got {h1_dark:?}"
            );

            // Responsive mobile chrome (`390px`) must also survive `Apply::Rebake` + `sync_page`:
            state.last_viewport_width = 390.0;
            cx.with_vm(|vm| {
                let val = vm.with_reload(|vm| {
                    register_all(vm);
                    makepad_widgets::makepad_platform::script::reload::ScriptVmReload::run_kept_for_reload(vm);
                    build_portal(vm)
                });
                ui.script_apply(vm, &Apply::Rebake, &mut Scope::empty(), val);
            });
            state.sync_page(&mut cx, &ui, false);
            assert!(!ui.view(&cx, ids!(left_sidebar)).visible());
            assert!(!ui.view(&cx, ids!(right_toc_rail)).visible());
            assert_eq!(ui.button(&cx, ids!(copy_page_btn)).text(), "Copy");

            // Also test the exact `App { ui: PortalUi{} }` `script_mod!` wrapper from `makepad-kit-web.rs`!
            mod test_app_dsl {
                use super::*;
                #[derive(Script, ScriptHook)]
                pub struct TestPortalApp {
                    #[live]
                    pub ui: WidgetRef,
                }
                script_mod! {
                    use mod.prelude.widgets.*
                    use mod.web_root.*
                    startup() do #(TestPortalApp::script_component(vm)){
                        ui: PortalUi{}
                    }
                }
            }
            set_base_theme(&mut cx, BaseTheme::Light);
            let mut app = cx.with_vm(|vm| {
                register_all(vm);
                let v = test_app_dsl::script_mod(vm);
                test_app_dsl::TestPortalApp::script_from_value(vm, v)
            });
            let h1_light = app
                .ui
                .label(&cx, ids!(page_h1))
                .borrow()
                .expect("app page_h1 light")
                .draw_text
                .color;
            assert!(
                h1_light.x < 0.2,
                "expected dark ink on light theme, got {h1_light:?}"
            );

            set_base_theme(&mut cx, BaseTheme::Dark);
            cx.with_vm(|vm| {
                let v = vm.with_reload(|vm| {
                    register_all(vm);
                    test_app_dsl::script_mod(vm)
                });
                ScriptApply::script_apply(&mut app, vm, &Apply::Rebake, &mut Scope::empty(), v);
            });
            let h1_app_dark = app
                .ui
                .label(&cx, ids!(page_h1))
                .borrow()
                .expect("app page_h1 dark")
                .draw_text
                .color;
            assert!(
                h1_app_dark.x > 0.9,
                "expected light ink (>0.9) on TestPortalApp after Rebake, got {h1_app_dark:?}"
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
        assert_eq!(catalog_cases.len(), 90);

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
        assert_eq!(planned_count, 90);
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

    #[cfg(all(
        feature = "forms",
        feature = "overlays",
        feature = "feedback",
        feature = "workbench",
        feature = "data",
        feature = "dock"
    ))]
    #[test]
    fn stationary_cursor_page_scroll_never_traps_in_sliding_inner_scrollers_until_pointer_moves() {
        use makepad_widgets::event::{MouseMoveEvent, ScrollEvent, ScrollPhase};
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
            state.ensure_init(&mut cx, &ui, PageId::DataWorkbench);
            cx.widget_tree().set_root_widget(ui.clone());

            let pass = DrawPass::new(&mut cx);
            cx.passes[pass.draw_pass_id()].dpi_factor = Some(2.0);
            let mut list = DrawList2d::new(&mut cx);
            let draw_frame = |cx: &mut Cx, list: &mut DrawList2d, ui: &WidgetRef| {
                let event = DrawEvent::default();
                let mut draw = CxDraw::new(cx, &event);
                let mut cx2d = Cx2d::new(&mut draw);
                cx2d.begin_pass(&pass, Some(2.0));
                list.begin_always(&mut cx2d);
                cx2d.begin_root_turtle(dvec2(1440.0, 900.0), Layout::flow_down());
                let walk = ui.walk(cx2d.cx.cx);
                let _ = ui.draw_walk(&mut cx2d, &mut Scope::empty(), walk);
                cx2d.end_pass_sized_turtle();
                list.end(&mut cx2d);
                cx2d.end_pass(&pass);
            };
            draw_frame(&mut cx, &mut list, &ui);

            // Scroll `center_scroll` down at a stationary pointer `(560, 260)` so `DataWorkbench`'s
            // `KitTreeView` slides underneath `(560, 260)`.
            let down1 = Event::Scroll(ScrollEvent {
                window_id: CxWindowPool::id_zero(),
                scroll: dvec2(0.0, 490.0),
                abs: dvec2(560.0, 260.0),
                modifiers: KeyModifiers::default(),
                handled_x: std::cell::Cell::new(false),
                handled_y: std::cell::Cell::new(false),
                is_mouse: true,
                time: 1.0,
                phase: ScrollPhase::None,
            });
            state.prepare_event(&mut cx, &ui, &down1);
            ui.handle_event(&mut cx, &down1, &mut Scope::empty());
            state.handle_event(&mut cx, &ui, &down1);
            draw_frame(&mut cx, &mut list, &ui);

            let pos_down = ui
                .view(&cx, ids!(center_scroll))
                .scroll_extent()
                .unwrap()
                .pos
                .y;
            assert!(
                pos_down > 400.0 && state.stationary_center_scroll_lock,
                "expected center_scroll > 400px with stationary lock armed, got pos={pos_down}, lock={}",
                state.stationary_center_scroll_lock
            );

            // Even after a 450ms reading pause with the pointer still stationary at `(560, 260)`,
            // scrolling back UP must move `center_scroll` rather than getting swallowed by `KitTreeView`.
            let up1 = Event::Scroll(ScrollEvent {
                window_id: CxWindowPool::id_zero(),
                scroll: dvec2(0.0, -320.0),
                abs: dvec2(560.0, 260.0),
                modifiers: KeyModifiers::default(),
                handled_x: std::cell::Cell::new(false),
                handled_y: std::cell::Cell::new(false),
                is_mouse: true,
                time: 1.45,
                phase: ScrollPhase::None,
            });
            state.prepare_event(&mut cx, &ui, &up1);
            ui.handle_event(&mut cx, &up1, &mut Scope::empty());
            state.handle_event(&mut cx, &ui, &up1);
            let pos_up = ui
                .view(&cx, ids!(center_scroll))
                .scroll_extent()
                .unwrap()
                .pos
                .y;
            assert!(
                pos_up < pos_down - 250.0,
                "stationary cursor scroll-up must move center_scroll instead of trapping in inner scroller: before={pos_down}, after={pos_up}"
            );

            // Once the user intentionally moves the pointer after resting (>180ms, >3px),
            // `stationary_center_scroll_lock` must release cleanly for inner-widget scrolling.
            let move_ev = Event::MouseMove(MouseMoveEvent {
                abs: dvec2(510.0, 230.0),
                window_id: CxWindowPool::id_zero(),
                modifiers: KeyModifiers::default(),
                time: 1.75,
                handled: std::cell::Cell::new(Area::Empty),
                lock_delta: dvec2(0.0, 0.0),
            });
            state.prepare_event(&mut cx, &ui, &move_ev);
            assert!(
                !state.stationary_center_scroll_lock,
                "deliberate pointer move after rest must unlock inner scrollers"
            );
        });
    }

    #[test]
    fn portal_selection_covers_scrolled_prose_toc_rail_and_isolates_open_modals() {
        use makepad_widgets::event::{
            KeyEvent, MouseDownEvent, MouseMoveEvent, MouseUpEvent, ScrollEvent, ScrollPhase,
            TextClipboardEvent,
        };
        use std::cell::{Cell, RefCell};
        use std::rc::Rc;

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
            state.ensure_init(&mut cx, &ui, PageId::Button);
            cx.widget_tree().set_root_widget(ui.clone());

            let draw_frame = |cx: &mut Cx, ui: &WidgetRef| {
                let win_id = CxWindowPool::id_zero();
                cx.windows[win_id].is_created = true;
                cx.windows[win_id].window_geom.inner_size = dvec2(1440.0, 900.0);
                cx.windows[win_id].window_geom.dpi_factor = 2.0;
                cx.redraw_all();
                let event = std::mem::take(&mut cx.new_draw_event);
                cx.redraw_id += 1;
                let mut draw = CxDraw::new(cx, &event);
                let mut cx2d = Cx2d::new(&mut draw);
                let walk = ui.walk(cx2d.cx.cx);
                let _ = ui.draw_walk(&mut cx2d, &mut Scope::empty(), walk);
            };
            let dispatch = |cx: &mut Cx, state: &mut PortalState, ui: &WidgetRef, ev: &Event| {
                let _scope = SelectableHostScope::enter();
                state.prepare_event(cx, ui, ev);
                ui.handle_event(cx, ev, &mut Scope::empty());
                state.handle_event(cx, ui, ev);
            };
            draw_frame(&mut cx, &ui);

            // 1. `Cmd+A` on Button page selects `H1`, `Lead`, `CodeTray`, and Usage `CodeBox`
            //    while strictly excluding closed modal text (`Configure rollout`, `Search documentation`)
            //    and code line numbers:
            let cmd_a = Event::KeyDown(KeyEvent {
                key_code: KeyCode::KeyA,
                is_repeat: false,
                modifiers: KeyModifiers {
                    logo: true,
                    ..Default::default()
                },
                time: 1.0,
            });
            dispatch(&mut cx, &mut state, &ui, &cmd_a);
            let resp = Rc::new(RefCell::new(None));
            dispatch(
                &mut cx,
                &mut state,
                &ui,
                &Event::TextCopy(TextClipboardEvent {
                    response: resp.clone(),
                    rich: Rc::new(RefCell::new(None)),
                }),
            );
            let full_page = resp.borrow().clone().expect("expected full page copy");
            assert!(full_page.contains("Button\nDisplays a button"));
            assert!(full_page.contains("Installation"));
            assert!(full_page.contains("Usage"));
            assert!(
                !full_page.contains("Configure rollout")
                    && !full_page.contains("Search documentation"),
                "closed modal dialogs must never leak into page Cmd+A: {full_page:?}"
            );

            // 2. Dragging across right-rail `"On This Page"` and callout card copies right-rail text:
            let rail = ui.widget(&cx, ids!(right_toc_rail));
            let callout_rect = ui
                .widget(&cx, ids!(rail_callout_body))
                .area()
                .clipped_rect_union(&cx);
            let rail_rect = rail.area().clipped_rect_union(&cx);
            let r_down = Event::MouseDown(MouseDownEvent {
                abs: dvec2(rail_rect.pos.x + 20.0, rail_rect.pos.y + 32.0),
                button: MouseButton::PRIMARY,
                window_id: CxWindowPool::id_zero(),
                modifiers: KeyModifiers::default(),
                time: 2.0,
                handled: Cell::new(Area::Empty),
            });
            let r_move = Event::MouseMove(MouseMoveEvent {
                abs: dvec2(
                    callout_rect.pos.x + callout_rect.size.x - 4.0,
                    callout_rect.pos.y + callout_rect.size.y - 2.0,
                ),
                window_id: CxWindowPool::id_zero(),
                modifiers: KeyModifiers::default(),
                time: 2.05,
                handled: Cell::new(Area::Empty),
                lock_delta: dvec2(0.0, 0.0),
            });
            let r_up = Event::MouseUp(MouseUpEvent {
                abs: dvec2(
                    callout_rect.pos.x + callout_rect.size.x - 4.0,
                    callout_rect.pos.y + callout_rect.size.y - 2.0,
                ),
                button: MouseButton::PRIMARY,
                window_id: CxWindowPool::id_zero(),
                modifiers: KeyModifiers::default(),
                time: 2.1,
            });
            for ev in [&r_down, &r_move, &r_up] {
                dispatch(&mut cx, &mut state, &ui, ev);
            }
            let rail_copied = state
                .doc_selection
                .selected_text()
                .expect("expected right rail selection");
            assert!(
                rail_copied.contains("On This Page")
                    && rail_copied.contains("Build with Makepad Kit")
                    && rail_copied.contains("GPU-rendered Rust components"),
                "right-rail selection mismatch: {rail_copied:?}"
            );

            // 3. Reproduce Wasm Frame-1 sibling-only redraw (`KitHost` redraws alone while
            //    `center_scroll` `new_batch: true` takes `is_not_redrawing()`, desyncing
            //    `center_scroll.area()` on `main_window` from `center_scroll.scroll_bars.area`
            //    on `center_scroll`'s retained `DrawList`), then verify mouse drag-selection
            //    inside `center_scroll` selects `H1` + `Lead` cleanly:
            ui.widget(&cx, ids!(host)).redraw(&mut cx);
            {
                let event = std::mem::take(&mut cx.new_draw_event);
                cx.redraw_id += 1;
                let mut draw = CxDraw::new(&mut cx, &event);
                let mut cx2d = Cx2d::new(&mut draw);
                let walk = ui.walk(cx2d.cx.cx);
                let _ = ui.draw_walk(&mut cx2d, &mut Scope::empty(), walk);
            }
            let h1_rect = ui.widget(&cx, ids!(page_h1)).area().clipped_rect_union(&cx);
            let lead_rect = ui
                .widget(&cx, ids!(page_lead))
                .area()
                .clipped_rect_union(&cx);
            let c_down = Event::MouseDown(MouseDownEvent {
                abs: dvec2(h1_rect.pos.x + 4.0, h1_rect.pos.y + h1_rect.size.y * 0.5),
                button: MouseButton::PRIMARY,
                window_id: CxWindowPool::id_zero(),
                modifiers: KeyModifiers::default(),
                time: 2.5,
                handled: Cell::new(Area::Empty),
            });
            let c_move = Event::MouseMove(MouseMoveEvent {
                abs: dvec2(
                    lead_rect.pos.x + lead_rect.size.x - 2.0,
                    lead_rect.pos.y + lead_rect.size.y - 2.0,
                ),
                window_id: CxWindowPool::id_zero(),
                modifiers: KeyModifiers::default(),
                time: 2.55,
                handled: Cell::new(Area::Empty),
                lock_delta: dvec2(0.0, 0.0),
            });
            let c_up = Event::MouseUp(MouseUpEvent {
                abs: dvec2(
                    lead_rect.pos.x + lead_rect.size.x - 2.0,
                    lead_rect.pos.y + lead_rect.size.y - 2.0,
                ),
                button: MouseButton::PRIMARY,
                window_id: CxWindowPool::id_zero(),
                modifiers: KeyModifiers::default(),
                time: 2.6,
            });
            for ev in [&c_down, &c_move, &c_up] {
                dispatch(&mut cx, &mut state, &ui, ev);
            }
            let center_drag = state
                .doc_selection
                .selected_text()
                .expect("expected center_scroll H1 -> Lead drag selection");
            assert!(
                center_drag.contains("Button") && center_drag.contains("Displays a button"),
                "center_scroll drag selection mismatch: {center_drag:?}"
            );

            // 4. Scroll `center_scroll` down by 120px and verify `view_shift`-mapped drag selection
            //    on `center_column` hits scrolled headings/copy accurately:
            let scroll_ev = Event::Scroll(ScrollEvent {
                window_id: CxWindowPool::id_zero(),
                scroll: dvec2(0.0, 120.0),
                abs: dvec2(560.0, 320.0),
                modifiers: KeyModifiers::default(),
                handled_x: Cell::new(false),
                handled_y: Cell::new(false),
                is_mouse: true,
                time: 3.0,
                phase: ScrollPhase::None,
            });
            dispatch(&mut cx, &mut state, &ui, &scroll_ev);
            draw_frame(&mut cx, &ui);

            // Switch to `Rust API` and `Tokens & A11y` subtabs and verify callout prose is selectable:
            state.subtab_index = 1;
            state.sync_page(&mut cx, &ui, false);
            draw_frame(&mut cx, &ui);
            dispatch(&mut cx, &mut state, &ui, &cmd_a);
            let rust_tab_txt = state
                .doc_selection
                .selected_text()
                .expect("expected Rust API tab text");
            assert!(
                rust_tab_txt.contains("MatchEvent::handle_actions")
                    && rust_tab_txt.contains("Use the six built-in surface recipes"),
                "Rust API tab prose must be selectable: {rust_tab_txt:?}"
            );

            state.subtab_index = 2;
            state.sync_page(&mut cx, &ui, false);
            draw_frame(&mut cx, &ui);
            dispatch(&mut cx, &mut state, &ui, &cmd_a);
            let specs_tab_txt = state
                .doc_selection
                .selected_text()
                .expect("expected Tokens & A11y tab text");
            assert!(
                specs_tab_txt.contains("Theme palette : mod.kit.palette")
                    && specs_tab_txt.contains("Focus ring"),
                "Tokens & A11y tab prose must be selectable: {specs_tab_txt:?}"
            );

            // 4. Open `rollout_dialog` and verify `Cmd+A` isolates strictly to the open modal card:
            ui.kit_dialog(&cx, ids!(rollout_dialog)).open(&mut cx);
            draw_frame(&mut cx, &ui);
            cx.set_key_focus(Area::Empty);
            dispatch(&mut cx, &mut state, &ui, &cmd_a);
            let dlg_txt = state
                .doc_selection
                .selected_text()
                .expect("expected open dialog selection");
            assert!(
                dlg_txt.contains("Configure rollout")
                    && dlg_txt.contains("Press Escape inside the open Select menu")
                    && !dlg_txt.contains("Displays a button"),
                "open KitDialog selection must isolate strictly to modal card: {dlg_txt:?}"
            );
        });
    }
}
