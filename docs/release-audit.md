# Makepad Kit 98 项全清单审查与发布准备审计 (`R1` + `v0.6` · `K-001`..`K-098`)

本文件将 [docs/components.csv](components.csv) 中全部 98 个 `K` 编号（**90 项已交付组件**，100% 覆盖 `ui.shadcn.com/docs/components/base/*` 全部 66 项官方 Base 组件 + 24 项工作台/图编辑/虚拟化增强组件，外加 8 项隔离候选实验）与实际源码、Web 门户路由（[catalog.rs](../apps/gallery/src/web_shell/catalog.rs)）、独立外部消费者、自动化测试、稳定等级及第三方资源许可逐一核对。

---

## 1. 稳定等级定义与总体统计

| 等级 | 计数 | 范围与判定依据 |
|---|---:|---|
| **Stable（稳定）** | `35` | `v0.1` 常驻基础/表单/浮层（`K-001`..`K-012` + `KitHost`）、`v0.2` `forms`/`overlays`/`feedback` 核心组件（`K-013`..`K-026`）及 `v0.6` 9 项常驻 `shadcn/ui Base` 基础原语（`K-065`..`K-073`：`AspectRatio`、`ButtonGroup`、`Card`、`CodeBlock`、`Direction`、`Item`、`Kbd`、`ScrollArea`、`Typography`）。 |
| **Preview（预览）** | `51` | `v0.3` 工作台/数据/停靠（`K-027`..`K-040`）、`v0.4` 工作区编辑与文档（`K-045`..`K-048`）、`v0.5` 自适应/选择器/文件导入（`K-049`..`K-056`）及 `v0.6` 25 项可选特性 `shadcn/ui Base` 组件（`K-074`..`K-098`）。 |
| **Experimental（实验）** | `4` | `v0.4` `graph` 画布与节点图引擎（`K-041`..`K-044`），受 `features = ["graph"]` 严格隔离。 |
| **Candidate（候选实验）** | `8` | `X1`–`X3`（`K-057`..`K-064`），严格隔离于默认关闭的 `features = ["candidates"]`（详见 [candidates.md](candidates.md)），**不计入 90 项已交付组件**。 |

- **分发状态声明**：工作区 `Cargo.toml` 当前保持 `version = "0.0.1"`、`publish = false`，**尚未发布至 `crates.io`**；外部项目通过本地 `path` 或精确锁定的 Git `rev` 消费（详见 [migration.md](migration.md) 与 [README.md](../README.md)）。

---

## 2. 56 项计划组件逐项核对表 (`K-001`..`K-056`)

| 编号 | 组件 | 公开 DSL 模板 | Cargo 特性 | 默认键 / 重点边界键 | 门户入口 | 源码路径 | 外部消费工程 | 自动化测试 | 等级 |
|---|---|---|---|---|---|---|---|---|---|
| K-001 | Label | `KitLabel`, `KitLabelMuted`, `KitLabelCaption`, `KitLabelTitle` | 常驻 | `label/default`, `label/baseline`, `label/ellipsis` | `#label` | `crates/kit/src/components/label.rs` | `kit-only`, `lite-settings`, `studio-workspace` | `label_baselines_align_*`, `foundation.py`, `resident_audit_q.py` | **Stable** |
| K-002 | Icon | `KitIcon`, `KitIconXs`, `KitIconSm`, `KitIconLg`, `KitIconMuted` | 常驻 | `icon/default`, `icon/named`, `icon/missing` | `#icon` | `crates/kit/src/components/icon.rs` | `kit-only`, `lite-settings`, `studio-workspace` | `decorative_icons_hide_*`, `foundation.py`, `resident_audit_q.py` | **Stable** |
| K-003 | Divider | `KitDivider`, `KitDividerVertical` | 常驻 | `divider/default`, `divider/vertical`, `divider/labelled` | `#divider` | `crates/kit/src/components/divider.rs` | `kit-only`, `lite-settings`, `studio-workspace` | `dividers_and_icon_buttons_*`, `foundation.py`, `resident_audit_q.py` | **Stable** |
| K-004 | Button | `KitButton` + `Secondary`/`Outline`/`Ghost`/`Destructive`/`Link` × `Xs`/`Sm`/`Lg` | 常驻 | `button/default`, `button/disabled` | `#button` | `crates/kit/src/components/button.rs` | `kit-only`, `lite-settings`, `studio-workspace` | `button.py`, `compare.py` (`99.693%` / `99.738%`), `navigation` | **Stable** |
| K-005 | IconButton | `KitIconButton` + `Secondary`/`Outline`/`Ghost`/`Destructive` × `Xs`/`Sm`/`Lg` | 常驻 | `icon-button/default`, `icon-button/tipped`, `icon-button/disabled` | `#icon-button` | `crates/kit/src/components/icon_button.rs` | `kit-only`, `lite-settings`, `studio-workspace` | `dividers_and_icon_buttons_*`, `foundation.py`, `resident_audit_q.py` | **Stable** |
| K-006 | TextInput | `KitTextInput`, `KitTextInputSm`, `KitTextInputLg` | 常驻 | `text-input/default`, `text-input/invalid`, `text-input/read-only` | `#input` | `crates/kit/src/components/text_input.rs` | `kit-only`, `lite-settings`, `studio-workspace` | `text_input_drag_selection_*`, `text_input_ime_enter_*`, `forms.py` | **Stable** |
| K-007 | CheckBox | `KitCheckBox` | 常驻 | `check-box/default`, `check-box/mixed`, `check-box/controlled` | `#checkbox` | `crates/kit/src/components/check_box.rs` | `kit-only`, `lite-settings`, `studio-workspace` | `check_box_and_switch_*`, `forms.py`, `resident_audit_q.py` | **Stable** |
| K-008 | Switch | `KitSwitch`, `KitSwitchSm` | 常驻 | `switch/default`, `switch/checked`, `switch/controlled` | `#switch` | `crates/kit/src/components/switch.rs` | `kit-only`, `lite-settings`, `studio-workspace` | `check_box_and_switch_*`, `forms.py`, `settings.py`, `resident_audit_q.py` | **Stable** |
| K-009 | Field | `KitField` | 常驻 | `field/default`, `field/error`, `field/required` | `#field` | `crates/kit/src/components/field.rs` | `kit-only`, `lite-settings`, `studio-workspace` | `field_associates_label_*`, `forms.py`, `resident_audit_q.py` | **Stable** |
| K-010 | Select | `KitSelect`, `KitSelectSm` | 常驻 | `select/default`, `select/reorder`, `select/disabled` | `#select` | `crates/kit/src/components/select.rs` | `kit-only`, `lite-settings`, `studio-workspace` | `select_preserves_stable_id_*`, `overlays.py`, `resident_audit_q.py` | **Stable** |
| K-011 | Tooltip | `KitTooltip` | 常驻 | `tooltip/default`, `tooltip/bottom`, `tooltip/side` | `#tooltip` | `crates/kit/src/components/tooltip.rs` | `kit-only`, `studio-workspace` | `tooltip_flips_at_edges_*`, `overlays.py`, `resident_audit_q.py` | **Stable** |
| K-012 | Dialog | `KitDialog` (+ `KitHost`) | 常驻 | `dialog/default`, `dialog/destructive` | `#dialog` | `crates/kit/src/components/dialog.rs` | `kit-only`, `lite-settings`, `studio-workspace` | `dialog_traps_focus_*`, `overlays.py`, `settings.py`, `resident_audit_q.py` | **Stable** |
| K-013 | TextArea | `KitTextArea` | `forms` | `text-area/default`, `text-area/ime-enter` | `#textarea` | `crates/kit/src/components/text_area.rs` | `kit-only`, `lite-settings`, `studio-workspace` | `textarea_enter_respects_ime_*`, `text_area_ime_*`, `advanced_forms.py` | **Stable** |
| K-014 | PasswordInput | `KitPasswordInput` | `forms` | `password-input/default`, `password-input/reveal-selection` | `#password-input` | `crates/kit/src/components/password_input.rs` | `kit-only`, `studio-workspace` | `password_input_preserves_*`, `advanced_forms.py`, `create_project.py` | **Stable** |
| K-015 | NumberInput | `KitNumberInput` | `forms` | `number-input/default`, `number-input/partial-decimal` | `#number-input` | `crates/kit/src/components/number_input.rs` | `kit-only`, `lite-settings`, `studio-workspace` | `number_input_fixed_point_*`, `advanced_forms.py` | **Stable** |
| K-016 | RadioGroup | `KitRadioGroup`, `KitRadioGroupHorizontal` | `forms` | `radio-group/default`, `radio-group/skip-disabled` | `#radio-group` | `crates/kit/src/components/radio_group.rs` | `kit-only`, `studio-workspace` | `radio_group_roving_tab_stop_*`, `advanced_forms.py` | **Stable** |
| K-017 | Slider | `KitSlider` | `forms` | `slider/default`, `slider/cancel-drag` | `#slider` | `crates/kit/src/components/slider.rs` | `kit-only`, `studio-workspace` | `slider_quantization_*`, `advanced_forms.py` | **Stable** |
| K-018 | SearchInput | `KitSearchInput` | `forms` | `search-input/default`, `search-input/clear-composing` | `#search-input` | `crates/kit/src/components/search_input.rs` | `kit-only`, `studio-workspace` | `password_and_search_*`, `advanced_forms.py`, `graph_studio.py` | **Stable** |
| K-019 | ComboBox | `KitComboBox` | `forms` | `combo-box/default`, `combo-box/stale-results` | `#combobox` | `crates/kit/src/components/combo_box.rs` | `kit-only`, `studio-workspace` | `combobox_six_mandatory_*`, `b6_long_combobox_10k_*`, `advanced_forms.py` | **Stable** |
| K-020 | Form | `KitForm`, `KitFormErrorLabel` | `forms` | `form/default`, `form/reject-submit` | `#form` | `crates/kit/src/components/form.rs` | `kit-only`, `studio-workspace` | `form_state_tracks_dirty_*`, `advanced_forms.py`, `create_project.py` | **Stable** |
| K-021 | Popover | `KitPopover` | `overlays` | `popover/default`, `popover/anchor-unmount` | `#popover` | `crates/kit/src/components/popover.rs` | `kit-only`, `studio-workspace` | `popover_four_corners_*`, `advanced_overlays.py` | **Stable** |
| K-022 | ContextMenu | `KitContextMenu` | `overlays` | `context-menu/default`, `context-menu/submenu-escape` | `#context-menu` | `crates/kit/src/components/context_menu.rs` | `kit-only`, `studio-workspace` | `context_menu_submenu_*`, `advanced_overlays.py`, `workbench.py` | **Stable** |
| K-023 | Toast | `KitToast`, `KitToaster`, `KitToastCard` | `feedback` | `toast/default`, `toast/pause-queue` | `#toast` | `crates/kit/src/components/toast.rs` | `kit-only`, `lite-settings`, `studio-workspace` | `toast_queue_deduplicates_*`, `feedback.py`, `create_project.py` | **Stable** |
| K-024 | Alert | `KitAlert`, `KitAlertInfo`, `KitAlertSuccess`, `KitAlertWarning`, `KitAlertDestructive` | `feedback` | `alert/default`, `alert/narrow-action` | `#alert` | `crates/kit/src/components/alert.rs` | `kit-only`, `lite-settings`, `studio-workspace` | `alert_tones_wrap_*`, `feedback.py` | **Stable** |
| K-025 | Badge | `KitBadge`, `KitBadgeSecondary`, `KitBadgeOutline`, `KitBadgeDestructive`, `KitBadgeButton` | `feedback` | `badge/default`, `badge/overflow` | `#badge` | `crates/kit/src/components/badge.rs` | `kit-only`, `lite-settings`, `studio-workspace` | `badge_zero_policy_*`, `feedback.py` | **Stable** |
| K-026 | Progress | `KitProgress` | `feedback` | `progress/default`, `progress/reduced-motion` | `#progress` | `crates/kit/src/components/progress.rs` | `kit-only`, `studio-workspace` | `progress_sequence_*`, `feedback.py` | **Stable** |
| K-027 | Toolbar | `KitToolbar` | `workbench` | `toolbar/default`, `toolbar/overflow` | `#toolbar` | `crates/kit/src/components/toolbar.rs` | `kit-only`, `studio-workspace` | `toolbar_collapses_*`, `workbench_controls.py`, `workbench.py` | **Preview** |
| K-028 | Tabs | `KitTabs`, `KitTabsLine` | `workbench` | `tabs/default`, `tabs/close-active` | `#tabs` | `crates/kit/src/components/tabs.rs` | `kit-only`, `studio-workspace` | `tabs_separate_close_*`, `workbench_controls.py`, `workbench.py` | **Preview** |
| K-029 | Sidebar | `KitSidebar` | `workbench` | `sidebar/default`, `sidebar/collapse` | `#sidebar` | `crates/kit/src/components/sidebar.rs` | `kit-only`, `studio-workspace` | `sidebar_preserves_*`, `workbench_controls.py` | **Preview** |
| K-030 | SplitPane | `KitSplitPane`, `KitSplitPaneVertical` | `workbench` | `split-pane/default`, `split-pane/min-constraints` | `#split-pane` | `crates/kit/src/components/split_pane.rs` | `kit-only`, `studio-workspace` | `split_pane_prioritizes_*`, `workbench_controls.py` | **Preview** |
| K-031 | CommandPalette | `KitCommandPalette` | `workbench` | `command-palette/default`, `command-palette/scope-conflict` | `#command-palette` | `crates/kit/src/components/command_palette.rs` | `kit-only`, `studio-workspace` | `command_palette_filters_*`, `workbench_controls.py`, `workbench.py` | **Preview** |
| K-032 | ShortcutRecorder | `KitShortcutRecorder` | `workbench` | `shortcut-recorder/default`, `shortcut-recorder/record-cancel` | `#shortcut-recorder` | `crates/kit/src/components/shortcut_recorder.rs` | `kit-only`, `studio-workspace` | `shortcut_recorder_blocks_*`, `workbench_controls.py`, `workbench.py` | **Preview** |
| K-033 | Breadcrumb | `KitBreadcrumb` | `workbench` | `breadcrumb/default`, `breadcrumb/long-path` | `#breadcrumb` | `crates/kit/src/components/breadcrumb.rs` | `kit-only`, `studio-workspace` | `breadcrumb_20_levels_*`, `workbench_controls.py` | **Preview** |
| K-034 | VirtualList | `KitVirtualList` | `data` | `virtual-list/default`, `virtual-list/recycle-focus` | `#virtual-list` | `crates/kit/src/components/virtual_list.rs` | `kit-only`, `studio-workspace` | `virtual_list_10k_*`, `data_controls.py`, `workbench.py` | **Preview** |
| K-035 | TreeView | `KitTreeView` | `data` | `tree-view/default`, `tree-view/reorder` | `#tree-view` | `crates/kit/src/components/tree_view.rs` | `kit-only`, `studio-workspace` | `tree_view_separates_*`, `data_controls.py`, `workbench.py` | **Preview** |
| K-036 | Table | `KitTable` | `data` | `table/default`, `table/empty-long` | `#table` | `crates/kit/src/components/table.rs` | `kit-only`, `studio-workspace` | `table_preserves_headers_*`, `data_controls.py` | **Preview** |
| K-037 | DataGrid | `KitDataGrid` | `data` | `data-grid/default`, `data-grid/sort-mid-edit` | `#data-grid` | `crates/kit/src/components/data_grid.rs` | `kit-only`, `studio-workspace` | `data_grid_10k_x_12_*`, `data_controls.py`, `workbench.py` | **Preview** |
| K-038 | EmptyState | `KitEmptyState` | `feedback` | `empty-state/default`, `empty-state/filtered-empty` | `#empty-state` | `crates/kit/src/components/empty_state.rs` | `kit-only`, `studio-workspace` | `empty_state_suppresses_*`, `b4_empty_state_*`, `feedback.py` | **Preview** |
| K-039 | Pagination | `KitPagination` | `data` | `pagination/default`, `pagination/delete-last` | `#pagination` | `crates/kit/src/components/pagination.rs` | `kit-only`, `studio-workspace` | `pagination_21_items_*`, `data_controls.py` | **Preview** |
| K-040 | DockLayout | `KitDockLayout` | `dock` | `dock-layout/default`, `dock-layout/missing-panel` | `#dock-layout` | `crates/kit/src/components/dock_layout.rs` | `kit-only`, `studio-workspace` | `dock_schema1_roundtrips_*`, `dock_controls.py`, `workbench.py` | **Preview** |
| K-041 | CanvasViewport | `KitCanvasViewport` | `graph` | `canvas-viewport/default`, `canvas-viewport/zoom-anchor` | `#canvas-viewport` | `crates/kit/src/components/canvas_viewport.rs` | `kit-only`, `studio-workspace` | `rebased_camera_*`, `c1_canvas_viewport_*`, `graph_controls.py` | **Experimental** |
| K-042 | NodeGraph | `KitNodeGraph` | `graph` | `node-graph/default`, `node-graph/abort-revision` | `#node-graph` | `crates/kit/src/components/node_graph.rs` | `kit-only`, `studio-workspace` | `three_nodes_hundred_moves_*`, `node_graph.py`, `graph_studio.py` | **Experimental** |
| K-043 | MiniMap | `KitMiniMap` | `graph` | `mini-map/default`, `mini-map/feedback-loop` | `#mini-map` | `crates/kit/src/components/mini_map.rs` | `kit-only`, `studio-workspace` | `minimap_transform_*`, `node_graph.py`, `graph_studio.py` | **Experimental** |
| K-044 | GraphControls | `KitGraphControls` | `graph` | `graph-controls/default`, `graph-controls/keyboard-fit` | `#graph-controls` | `crates/kit/src/components/graph_controls.rs` | `kit-only`, `studio-workspace` | `graph_controls_state_*`, `graph_controls.py`, `graph_studio.py` | **Experimental** |
| K-045 | InlineRename | `KitInlineRename` | `workbench` | `inline-rename/default`, `inline-rename/rename-rejected` | `#inline-rename` | `crates/kit/src/components/inline_rename.rs` | `kit-only`, `studio-workspace` | `inline_rename_guards_*`, `inspector_controls.py`, `graph_studio.py` | **Preview** |
| K-046 | PropertyGrid | `KitPropertyGrid` | `inspector` | `property-grid/default`, `property-grid/mixed-values` | `#property-grid` | `crates/kit/src/components/property_grid.rs` | `kit-only`, `studio-workspace` | `property_grid_distinguishes_*`, `inspector_controls.py`, `graph_studio.py` | **Preview** |
| K-047 | InspectorPanel | `KitInspectorPanel` | `inspector` | `inspector-panel/default`, `inspector-panel/stale-target` | `#inspector-panel` | `crates/kit/src/components/inspector_panel.rs` | `kit-only`, `studio-workspace` | `inspector_panel_guards_*`, `inspector_controls.py`, `graph_studio.py` | **Preview** |
| K-048 | MarkdownView | `KitMarkdownView` | `rich-text` | `markdown-view/default`, `markdown-view/link-intent` | `#markdown-view` | `crates/kit/src/components/markdown_view.rs` | `kit-only`, `studio-workspace` | `markdown_parser_strips_*`, `inspector_controls.py`, `graph_studio.py` | **Preview** |
| K-049 | Drawer | `KitDrawer`, `KitDrawerLeft`, `KitDrawerBottom` | `adaptive` | `drawer/default`, `drawer/resize-open` | `#drawer` | `crates/kit/src/components/drawer.rs` | `kit-only`, `studio-workspace` | `drawer_preserves_state_*`, `adaptive_controls.py`, `adaptive_workspace.py` | **Preview** |
| K-050 | NavigationStack | `KitNavigationStack` | `adaptive` | `navigation-stack/default`, `navigation-stack/restore-scroll` | `#navigation-stack` | `crates/kit/src/components/navigation_stack.rs` | `kit-only`, `studio-workspace` | `navigation_stack_preserves_*`, `adaptive_controls.py`, `adaptive_workspace.py` | **Preview** |
| K-051 | DatePicker | `KitDatePicker`, `KitDateRangePicker` | `pickers` | `date-picker/default`, `date-picker/leap-range` | `#date-picker` | `crates/kit/src/components/date_picker.rs` | `kit-only`, `studio-workspace` | `date_picker_validates_*`, `picker_controls.py`, `adaptive_workspace.py` | **Preview** |
| K-052 | TimePicker | `KitTimePicker`, `KitTimePicker12h` | `pickers` | `time-picker/default`, `time-picker/midnight` | `#time-picker` | `crates/kit/src/components/time_picker.rs` | `kit-only`, `studio-workspace` | `time_picker_roundtrips_*`, `picker_controls.py`, `adaptive_workspace.py` | **Preview** |
| K-053 | ColorPicker | `KitColorPicker` | `pickers` | `color-picker/default`, `color-picker/cancel-alpha` | `#color-picker` | `crates/kit/src/components/color_picker.rs` | `kit-only`, `studio-workspace` | `color_picker_preserves_*`, `picker_controls.py`, `adaptive_workspace.py` | **Preview** |
| K-054 | TagInput | `KitTagInput` | `pickers` | `tag-input/default`, `tag-input/ime-backspace` | `#tag-input` | `crates/kit/src/components/tag_input.rs` | `kit-only`, `studio-workspace` | `tag_input_guards_ime_*`, `picker_controls.py`, `adaptive_workspace.py` | **Preview** |
| K-055 | Skeleton | `KitSkeleton`, `KitSkeletonCircle`, `KitSkeletonText`, `KitSkeletonRegion` | `feedback` | `skeleton/default`, `skeleton/layout-stability` | `#skeleton` | `crates/kit/src/components/skeleton.rs` | `kit-only`, `studio-workspace` | `skeleton_reserves_exact_*`, `content_input_controls.py`, `adaptive_workspace.py` | **Preview** |
| K-056 | FileDrop | `KitFileDrop` | `dropzone` | `file-drop/default`, `file-drop/partial-reject` | `#file-drop` | `crates/kit/src/components/file_drop.rs` | `kit-only`, `studio-workspace` | `file_drop_shares_intake_*`, `content_input_controls.py`, `adaptive_workspace.py` | **Preview** |
| K-065 | AspectRatio | `KitAspectRatio` | 常驻 | `aspect-ratio/default` | `#aspect-ratio` | `crates/kit/src/components/primitives_ext.rs` | `kit-only` | `v06_shadcn_code_block_*` | **Stable** |
| K-066 | ButtonGroup | `KitButtonGroup`, `KitButtonGroupVertical` | 常驻 | `button-group/default` | `#button-group` | `crates/kit/src/components/primitives_ext.rs` | `kit-only` | `v06_shadcn_code_block_*` | **Stable** |
| K-067 | Card | `KitCard`, `KitCardSm`, `KitCardHeader`, `KitCardTitle`, `KitCardDescription`, `KitCardContent`, `KitCardFooter` | 常驻 | `card/default` | `#card` | `crates/kit/src/components/primitives_ext.rs` | `kit-only` | `v06_shadcn_code_block_*` | **Stable** |
| K-068 | CodeBlock | `KitCodeBlock`, `KitCodeContainer` | 常驻 | `code-block/default` | `#code-block` | `crates/kit/src/components/code_block.rs` | `kit-only` | `v06_shadcn_code_block_*` | **Stable** |
| K-069 | Direction | `KitDirection` | 常驻 | `direction/default` | `#direction` | `crates/kit/src/components/primitives_ext.rs` | `kit-only` | `v06_shadcn_code_block_*` | **Stable** |
| K-070 | Item | `KitItem`, `KitItemOutline`, `KitItemMuted`, `KitItemSm` | 常驻 | `item/default` | `#item` | `crates/kit/src/components/primitives_ext.rs` | `kit-only` | `v06_shadcn_code_block_*` | **Stable** |
| K-071 | Kbd | `KitKbd`, `KitKbdGroup` | 常驻 | `kbd/default` | `#kbd` | `crates/kit/src/components/primitives_ext.rs` | `kit-only` | `v06_shadcn_code_block_*` | **Stable** |
| K-072 | ScrollArea | `KitScrollArea`, `KitScrollAreaHorizontal`, `KitScrollAreaBoth` | 常驻 | `scroll-area/default` | `#scroll-area` | `crates/kit/src/components/primitives_ext.rs` | `kit-only` | `v06_shadcn_code_block_*` | **Stable** |
| K-073 | Typography | `KitTypography`, `KitTypoH1`..`KitTypoH4`, `KitTypoLead`, `KitTypoP`, `KitTypoBlockquote`, `KitTypoInlineCode` | 常驻 | `typography/default` | `#typography` | `crates/kit/src/components/primitives_ext.rs` | `kit-only` | `v06_shadcn_code_block_*` | **Stable** |
| K-074 | Accordion | `KitAccordion` | `forms` | `accordion/default` | `#accordion` | `crates/kit/src/components/forms_ext.rs` | `makepad-kit-gallery` | `accordion_*`, `v06_shadcn_*` | **Preview** |
| K-075 | Collapsible | `KitCollapsible` | `forms` | `collapsible/default` | `#collapsible` | `crates/kit/src/components/forms_ext.rs` | `makepad-kit-gallery` | `v06_shadcn_*` | **Preview** |
| K-076 | InputGroup | `KitInputGroup` | `forms` | `input-group/default` | `#input-group` | `crates/kit/src/components/forms_ext.rs` | `makepad-kit-gallery` | `v06_shadcn_*` | **Preview** |
| K-077 | InputOtp | `KitInputOtp` | `forms` | `input-otp/default` | `#input-otp` | `crates/kit/src/components/forms_ext.rs` | `makepad-kit-gallery` | `otp_*`, `v06_shadcn_*` | **Preview** |
| K-078 | NativeSelect | `KitNativeSelect` | `forms` | `native-select/default` | `#native-select` | `crates/kit/src/components/forms_ext.rs` | `makepad-kit-gallery` | `v06_shadcn_*` | **Preview** |
| K-079 | Questionnaire | `KitQuestionnaire` | `forms` | `questionnaire/default` | `#questionnaire` | `crates/kit/src/components/forms_ext.rs` | `makepad-kit-gallery` | `questionnaire_*`, `v06_shadcn_*` | **Preview** |
| K-080 | Toggle | `KitToggle`, `KitToggleOutline`, `KitToggleSm`, `KitToggleLg` | `forms` | `toggle/default` | `#toggle` | `crates/kit/src/components/forms_ext.rs` | `makepad-kit-gallery` | `v06_shadcn_*` | **Preview** |
| K-081 | ToggleGroup | `KitToggleGroup`, `KitToggleGroupOutline` | `forms` | `toggle-group/default` | `#toggle-group` | `crates/kit/src/components/forms_ext.rs` | `makepad-kit-gallery` | `toggle_group_*`, `v06_shadcn_*` | **Preview** |
| K-082 | Avatar | `KitAvatar`, `KitAvatarSm`, `KitAvatarLg`, `KitAvatarSquare`, `KitAvatarGroup` | `feedback` | `avatar/default` | `#avatar` | `crates/kit/src/components/feedback_ext.rs` | `makepad-kit-gallery` | `avatar_initials_*`, `v06_shadcn_*` | **Preview** |
| K-083 | Spinner | `KitSpinner`, `KitSpinnerSm`, `KitSpinnerLg` | `feedback` | `spinner/default` | `#spinner` | `crates/kit/src/components/feedback_ext.rs` | `makepad-kit-gallery` | `v06_shadcn_*` | **Preview** |
| K-084 | Calendar | `KitCalendar`, `KitCalendarRange` | `pickers` | `calendar/default` | `#calendar` | `crates/kit/src/components/calendar.rs` | `makepad-kit-gallery` | `v06_shadcn_*` | **Preview** |
| K-085 | Attachment | `KitAttachment`, `KitAttachmentChip` | `dropzone` | `attachment/default` | `#attachment` | `crates/kit/src/components/attachment.rs` | `makepad-kit-gallery` | `format_byte_size_*` | **Preview** |
| K-086 | AlertDialog | `KitAlertDialog`, `KitAlertDialogDestructive` | `overlays` | `alert-dialog/default` | `#alert-dialog` | `crates/kit/src/components/overlays_ext.rs` | `makepad-kit-gallery` | `v06_shadcn_alert_dialog_*` | **Preview** |
| K-087 | DropdownMenu | `KitDropdownMenu` | `overlays` | `dropdown-menu/default` | `#dropdown-menu` | `crates/kit/src/components/overlays_ext.rs` | `makepad-kit-gallery` | `v06_shadcn_*` | **Preview** |
| K-088 | HoverCard | `KitHoverCard` | `overlays` | `hover-card/default` | `#hover-card` | `crates/kit/src/components/overlays_ext.rs` | `makepad-kit-gallery` | `v06_shadcn_*` | **Preview** |
| K-089 | Menubar | `KitMenubar` | `workbench` | `menubar/default` | `#menubar` | `crates/kit/src/components/workbench_ext.rs` | `makepad-kit-gallery` | `v06_shadcn_*` | **Preview** |
| K-090 | NavigationMenu | `KitNavigationMenu` | `workbench` | `navigation-menu/default` | `#navigation-menu` | `crates/kit/src/components/workbench_ext.rs` | `makepad-kit-gallery` | `v06_shadcn_*` | **Preview** |
| K-091 | Carousel | `KitCarousel` | `adaptive` | `carousel/default` | `#carousel` | `crates/kit/src/components/adaptive_ext.rs` | `makepad-kit-gallery` | `carousel_*`, `v06_shadcn_*` | **Preview** |
| K-092 | Sheet | `KitSheet`, `KitSheetLeft`, `KitSheetTop`, `KitSheetBottom` | `adaptive` | `sheet/default` | `#sheet` | `crates/kit/src/components/adaptive_ext.rs` | `makepad-kit-gallery` | `v06_shadcn_*` | **Preview** |
| K-093 | Chart | `KitChart`, `KitChartLine`, `KitChartArea` | `data` | `data-chart/default` | `#chart` | `crates/kit/src/components/chart.rs` | `makepad-kit-gallery` | `chart_model_*`, `v06_shadcn_*` | **Preview** |
| K-094 | Bubble | `KitBubble`, `KitBubbleUser` | `rich-text` | `bubble/default` | `#bubble` | `crates/kit/src/components/conversation.rs` | `makepad-kit-gallery` | `v06_shadcn_*` | **Preview** |
| K-095 | Marker | `KitMarker`, `KitMarkerInfo`, `KitMarkerSuccess`, `KitMarkerWarning`, `KitMarkerDestructive` | `rich-text` | `marker/default` | `#marker` | `crates/kit/src/components/conversation.rs` | `makepad-kit-gallery` | `v06_shadcn_*` | **Preview** |
| K-096 | Message | `KitMessage`, `KitMessageUser` | `rich-text` | `message/default` | `#message` | `crates/kit/src/components/conversation.rs` | `makepad-kit-gallery` | `v06_shadcn_*` | **Preview** |
| K-097 | MessageScroller | `KitMessageScroller` | `rich-text` | `message-scroller/default` | `#message-scroller` | `crates/kit/src/components/conversation.rs` | `makepad-kit-gallery` | `message_stream_*` | **Preview** |
| K-098 | Trace | `KitTrace` | `rich-text` | `trace/default` | `#trace` | `crates/kit/src/components/conversation.rs` | `makepad-kit-gallery` | `trace_tree_*` | **Preview** |

---

## 3. 8 项候选实验去向核对表 (`K-057`..`K-064`)

完整实验数据、体积差与决策论证见 [docs/candidates.md](candidates.md)：

| 编号 | 候选名称 | 隔离特性 | 默认键 / 边界键 | 实验源码与样例 | 自动化测试 | 推荐去向 | 等级 |
|---|---|---|---|---|---|---|---|
| K-057 | Chart | `candidates` | `chart/default`, `chart/outlier` | `candidates_x1.rs`, `examples/candidates_x1.rs` | `x1_chart_*`, `candidates_x1.py` | 可选组件（候选孵化） | **Candidate** |
| K-058 | CodeEditor | `candidates` | `code-editor/default`, `code-editor/large-file-ime` | `candidates_x2.rs`, `examples/candidates_x2.rs` | `x2_code_editor_*`, `candidates_x2.py` | 独立包 | **Candidate** |
| K-059 | RichTextEditor | `candidates` | `rich-text-editor/default`, `rich-text-editor/paste-roundtrip` | `candidates_x2.rs`, `examples/candidates_x2.rs` | `x2_rich_text_editor_*`, `candidates_x2.py` | 独立包 | **Candidate** |
| K-060 | MathView | `candidates` | `math-view/default`, `math-view/bad-expression` | `candidates_x1.rs`, `examples/candidates_x1.rs` | `x1_math_view_*`, `candidates_x1.py` | 可选组件（与 `rich-text` 共用依赖） | **Candidate** |
| K-061 | ImageViewer | `candidates` | `image-viewer/default`, `image-viewer/cancel-large` | `candidates_x1.rs`, `examples/candidates_x1.rs` | `x1_image_viewer_*`, `candidates_x1.py` | 应用范例 | **Candidate** |
| K-062 | EdgeEditor | `candidates,graph` | `edge-editor/default`, `edge-editor/cancel-bend` | `candidates_x3.rs`, `examples/candidates_x3.rs` | `x3_edge_editor_*`, `candidates_x3.py` | 暂缓（随实验态 `graph` 孵化） | **Candidate** |
| K-063 | TreeSelect | `candidates` | `tree-select/default`, `tree-select/filter-parent` | `candidates_x3.rs`, `examples/candidates_x3.rs` | `x3_tree_select_*`, `candidates_x3.py` | 可选组件（候选孵化） | **Candidate** |
| K-064 | Kanban | `candidates` | `kanban/default`, `kanban/reject-move` | `candidates_x3.rs`, `examples/candidates_x3.rs` | `x3_kanban_*`, `candidates_x3.py` | 应用范例 | **Candidate** |

---

## 4. 第三方许可证与内置静态资源审计

| 资源 / 依赖 | 位置与范围 | 固定版本 / 摘要 | 许可证 | 审计结论 |
|---|---|---|---|---|
| **Makepad Kit 源码** | `crates/*`, `apps/gallery`, `tests/*` | 工作区 `0.0.1` (`publish = false`) | `MIT OR Apache-2.0`（[LICENSE-MIT](../LICENSE-MIT) / [LICENSE-APACHE](../LICENSE-APACHE)） | 双许可完整保留 |
| **Makepad 上游运行时** | `Cargo.toml` 锁定 Git 依赖 | `rev = "15cf31c3a0f67f762acf7c382b8322554b6415d3"` (`default-features = false`) | `MIT OR Apache-2.0` | 主工作区、`kit-only`、`lite-settings`、`studio-workspace` 四套锁文件均指向同一 rev |
| **Geist & KitText 字体（4 文件）** | `crates/kit/resources/fonts/Geist-{Regular,Medium,SemiBold}.ttf`, `KitText-Medium.ttf` | 源自 Geist `1.800` 可变 TTF (`73894e04...`)；`KitText-Medium.ttf` (`d87f43cc...`) 为重命名 OFL 派生覆盖表 | `SIL Open Font License 1.1`（[OFL.txt](../crates/kit/resources/fonts/OFL.txt)） | 遵循 OFL 重命名与许可证随附条款，由 `KIT_FONT_ASSETS` / `kit_app_main!` 自动声明打包 |
| **Google Noto Sans SC 中文字体（3 文件）** | `crates/kit/resources/fonts/NotoSansSC-{Tier0,Core,Ext}.ttf` | 源自 Google Fonts `NotoSansSC[wght].ttf` (`a3041811...`) 的 400 权重无重叠三层子集（`13fc71db...` / `ccd1720c...` / `a7b7ec2f...`） | `SIL Open Font License 1.1`（[OFL.txt](../crates/kit/resources/fonts/OFL.txt)） | 保留版权声明且不触碰保留字名 `'Source'`，由 `KIT_CJK_FONT_ASSETS` / `kit_app_main!` 自动声明打包 |
| **Lucide 矢量图标（29 文件）** | `crates/kit/resources/icons/*.svg` | `24×24` `stroke-width="2"` + 透明 `24×24` `<rect>` 外框 | `ISC License`（[LICENSE-lucide](../crates/kit/resources/icons/LICENSE-lucide)） | 全部 29 枚图标均属 Lucide ISC 资产，无混入未授权图标 |
| **shadcn/ui 视觉基准参考图** | `tests/visual/shadcn-base.png`, `shadcn-captions.png` | SHA-256 锁定于 [test_compare.py](../tests/visual/test_compare.py) | `MIT License`（[LICENSE-shadcn](../tests/visual/LICENSE-shadcn)） | 仅用于离线测试对比，不打包进运行时或 Wasm 产物 |
| **隐私与路径卫生** | 全仓跟踪文件与构建产物 | 零真实密钥/个人数据，零宿主机用户目录字符串 | — | 由自动化路径卫生脚本与 Wasm 数据段零 `$HOME` 字节断言双重把关 |
