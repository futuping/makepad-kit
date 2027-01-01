//! Makepad Kit. Register upstream widgets, then this crate, then your app.
//! All Button and IconButton recipes keep the upstream ButtonRef and ButtonAction contract.
pub use makepad_widgets;
use makepad_widgets::ScriptVmCx;

#[cfg(feature = "candidates")]
pub mod candidates;
pub mod components;
mod navigation;
pub mod selection;
pub mod theme;

/// Logical Latin & button font asset paths bundled by `makepad-kit` (preserved at 4 entries for backward compatibility).
pub const KIT_FONT_ASSETS: [&str; 4] = [
    "makepad_kit/resources/fonts/Geist-Regular.ttf",
    "makepad_kit/resources/fonts/Geist-Medium.ttf",
    "makepad_kit/resources/fonts/Geist-SemiBold.ttf",
    "makepad_kit/resources/fonts/KitText-Medium.ttf",
];

/// Progressive 3-tier disjoint Google `Noto Sans SC` font assets bundled by `makepad-kit`
/// for zero-tofu (`☒`) CJK rendering across Web (Wasm/WebGL2) and Native Desktop.
pub const KIT_CJK_FONT_ASSETS: [&str; 3] = [
    "makepad_kit/resources/fonts/NotoSansSC-Tier0.ttf",
    "makepad_kit/resources/fonts/NotoSansSC-Core.ttf",
    "makepad_kit/resources/fonts/NotoSansSC-Ext.ttf",
];

/// Wraps Makepad's [`makepad_widgets::app_main!`] while declaring `makepad-kit`'s
/// Geist, `KitText`, and 3-tier Google `Noto Sans SC` font assets in the
/// `makepad.font-assets.v1` packaging manifest so `cargo makepad wasm/desktop/apple/android`
/// bundles all Kit Latin and CJK fonts automatically.
#[macro_export]
macro_rules! kit_app_main {
    ( $app:ident ) => {
        $crate::makepad_widgets::app_main!(
            $app,
            font_assets: [
                "makepad_kit/resources/fonts/Geist-Regular.ttf",
                "makepad_kit/resources/fonts/Geist-Medium.ttf",
                "makepad_kit/resources/fonts/Geist-SemiBold.ttf",
                "makepad_kit/resources/fonts/KitText-Medium.ttf",
                "makepad_kit/resources/fonts/NotoSansSC-Tier0.ttf",
                "makepad_kit/resources/fonts/NotoSansSC-Core.ttf",
                "makepad_kit/resources/fonts/NotoSansSC-Ext.ttf",
            ]
        );
    };
    ( $app:ident, font_assets: [$($asset:expr),* $(,)?] ) => {
        $crate::makepad_widgets::app_main!(
            $app,
            font_assets: [
                "makepad_kit/resources/fonts/Geist-Regular.ttf",
                "makepad_kit/resources/fonts/Geist-Medium.ttf",
                "makepad_kit/resources/fonts/Geist-SemiBold.ttf",
                "makepad_kit/resources/fonts/KitText-Medium.ttf",
                "makepad_kit/resources/fonts/NotoSansSC-Tier0.ttf",
                "makepad_kit/resources/fonts/NotoSansSC-Core.ttf",
                "makepad_kit/resources/fonts/NotoSansSC-Ext.ttf",
                $($asset),*
            ]
        );
    };
    ( $app:ident, configure: $configure:expr ) => {
        $crate::makepad_widgets::app_main!(
            $app,
            font_assets: [
                "makepad_kit/resources/fonts/Geist-Regular.ttf",
                "makepad_kit/resources/fonts/Geist-Medium.ttf",
                "makepad_kit/resources/fonts/Geist-SemiBold.ttf",
                "makepad_kit/resources/fonts/KitText-Medium.ttf",
                "makepad_kit/resources/fonts/NotoSansSC-Tier0.ttf",
                "makepad_kit/resources/fonts/NotoSansSC-Core.ttf",
                "makepad_kit/resources/fonts/NotoSansSC-Ext.ttf",
            ],
            configure: $configure
        );
    };
}

pub mod prelude {
    #[cfg(feature = "candidates")]
    pub use crate::candidates::{
        parse_math_expression, ChartPlottedVertex, ChartSample, ChartSeriesModel,
        ChartSummaryTable, CodeEditorExperiment, EdgeEditorModel, EdgeHitResult, EdgePoint,
        EditableEdgeSpec, ImageAssetMeta, ImageFitMode, ImageLoadTicket, ImageRejectError,
        ImageViewerModel, KanbanBoardModel, KanbanCard, KanbanColumn, KanbanMoveIntent,
        KanbanMoveReject, KitChartExperiment, KitChartExperimentAction, KitChartExperimentRef,
        KitChartExperimentWidgetExt, KitChartExperimentWidgetRefExt, KitEdgeEditorAction,
        KitEdgeEditorExperiment, KitEdgeEditorExperimentRef, KitEdgeEditorExperimentWidgetExt,
        KitEdgeEditorExperimentWidgetRefExt, KitImageViewerExperiment, KitImageViewerExperimentRef,
        KitImageViewerExperimentWidgetExt, KitImageViewerExperimentWidgetRefExt, MathAst,
        MathErrorKind, MathEvalOutcome, RichParagraph, RichSelection, RichStyleMarks,
        RichStyleRange, RichTextEditorExperiment, SyntaxEngineStatus, TreeSelectModel,
        TreeSelectNodeSpec, TreeSelectRow, MAX_MATH_NESTING_DEPTH, MAX_MATH_SOURCE_CHARS,
    };
    #[cfg(feature = "dock")]
    pub use crate::components::dock_layout::{
        DockAxis, DockDropZone, DockMetrics, DockMoveError, DockNode, DockPanelSpec,
        DockRecoveryReport, DockState, FlatDockGroup, KitDockLayout, KitDockLayoutAction,
        KitDockLayoutRef, KitDockLayoutWidgetExt, KitDockLayoutWidgetRefExt, CURRENT_DOCK_SCHEMA,
        MAX_DOCK_DEPTH, MAX_DOCK_RATIO, MIN_DOCK_RATIO,
    };
    #[cfg(feature = "adaptive")]
    pub use crate::components::{
        adaptive_ext::{
            CarouselSlideSpec, CarouselState, KitCarousel, KitCarouselAction, KitCarouselRef,
            KitCarouselWidgetExt, KitCarouselWidgetRefExt, KitSheet, KitSheetAction, KitSheetRef,
            KitSheetSide, KitSheetWidgetExt, KitSheetWidgetRefExt,
        },
        drawer::{
            DrawerCloseReason, DrawerMetrics, DrawerModeTransition, DrawerPresentationMode,
            DrawerSide, DrawerState, DrawerSwipeEnd, DrawerSwipeUpdate, KitDrawer, KitDrawerAction,
            KitDrawerRef, KitDrawerWidgetExt, KitDrawerWidgetRefExt, SafeAreaInsets,
        },
        navigation_stack::{
            DeepLinkRecoveryReport, KitNavigationStack, KitNavigationStackAction,
            KitNavigationStackRef, KitNavigationStackWidgetExt, KitNavigationStackWidgetRefExt,
            NavBackOutcome, NavListItem, NavPageSnapshot, NavRouteEntry, NavigationStackState,
            RestoredRouteView,
        },
    };
    #[cfg(feature = "feedback")]
    pub use crate::components::{
        alert::{
            should_wrap_alert_action, AlertAnnouncementTracker, AlertMetrics, AlertTone, KitAlert,
            KitAlertAction, KitAlertRef, KitAlertWidgetExt, KitAlertWidgetRefExt,
        },
        badge::{
            resolve_badge_display, BadgeDisplay, BadgeMetrics, BadgeVariant, BadgeZeroPolicy,
            KitBadge, KitBadgeAction, KitBadgeRef, KitBadgeWidgetExt, KitBadgeWidgetRefExt,
        },
        empty_state::{
            resolve_empty_state, EmptyStateActionIntent, EmptyStateKind, EmptyStateMetrics,
            EmptyStateResolution, KitEmptyState, KitEmptyStateAction, KitEmptyStateRef,
            KitEmptyStateWidgetExt, KitEmptyStateWidgetRefExt,
        },
        feedback_ext::{
            avatar_initials, DrawKitAvatarDisc, DrawKitSpinnerArc, KitAvatar, KitAvatarRef,
            KitAvatarWidgetExt, KitAvatarWidgetRefExt, KitSpinner, KitSpinnerRef,
            KitSpinnerWidgetExt, KitSpinnerWidgetRefExt,
        },
        progress::{
            KitProgress, KitProgressRef, KitProgressWidgetExt, KitProgressWidgetRefExt,
            ProgressMetrics, ProgressSpec, ProgressState,
        },
        skeleton::{
            AsyncContentPhase, KitSkeleton, KitSkeletonRef, KitSkeletonRegion,
            KitSkeletonRegionRef, KitSkeletonRegionWidgetExt, KitSkeletonRegionWidgetRefExt,
            KitSkeletonWidgetExt, KitSkeletonWidgetRefExt, SkeletonBarState, SkeletonMetrics,
            SkeletonRegionController, SkeletonShape,
        },
        toast::{
            KitToast, KitToastAction, KitToastCard, KitToastCardRef, KitToastCardWidgetExt,
            KitToastCardWidgetRefExt, KitToastRef, KitToastWidgetExt, KitToastWidgetRefExt,
            ToastDismissReason, ToastEnqueueOutcome, ToastEntry, ToastMetrics, ToastQueue,
            ToastSpec, ToastTone,
        },
    };
    #[cfg(feature = "dropzone")]
    pub use crate::components::{
        attachment::{
            format_byte_size, AttachmentPhase, KitAttachment, KitAttachmentAction,
            KitAttachmentRef, KitAttachmentWidgetExt, KitAttachmentWidgetRefExt,
        },
        file_drop::{
            DropEventClaimToken, FileBatchIntakeReport, FileDescriptor, FileDropState,
            FileIntakeIntent, FileIntakePolicy, FileIntakeSource, FileRejectReason, KitFileDrop,
            KitFileDropAction, KitFileDropRef, KitFileDropWidgetExt, KitFileDropWidgetRefExt,
            RejectedFileEntry,
        },
    };
    #[cfg(feature = "workbench")]
    pub use crate::components::{
        breadcrumb::{
            BreadcrumbDisplayItem, BreadcrumbMetrics, BreadcrumbSegment, BreadcrumbState,
            KitBreadcrumb, KitBreadcrumbAction, KitBreadcrumbRef, KitBreadcrumbWidgetExt,
            KitBreadcrumbWidgetRefExt,
        },
        command_palette::{
            is_text_editor_focused, key_code_to_shortcut_key, CommandInvoke, CommandPaletteMetrics,
            CommandPaletteState, CommandRegistry, CommandReject, CommandScope, CommandSpec,
            KitCommandPalette, KitCommandPaletteAction, KitCommandPaletteRef,
            KitCommandPaletteWidgetExt, KitCommandPaletteWidgetRefExt, PaletteEscapeDecision,
            PaletteRow, PlatformStyle, ShortcutChord, ShortcutKey,
        },
        inline_rename::{
            InlineRenameBlurPolicy, InlineRenameOutcome, InlineRenameState, InlineRenameTicket,
            KitInlineRename, KitInlineRenameAction, KitInlineRenameRef, KitInlineRenameWidgetExt,
            KitInlineRenameWidgetRefExt,
        },
        shortcut_recorder::{
            KitShortcutRecorder, KitShortcutRecorderAction, KitShortcutRecorderRef,
            KitShortcutRecorderWidgetExt, KitShortcutRecorderWidgetRefExt, RecorderKeyOutcome,
            RecorderRejectReason, ShortcutConflict, ShortcutRecorderMetrics, ShortcutRecorderState,
        },
        sidebar::{
            KitSidebar, KitSidebarAction, KitSidebarRef, KitSidebarWidgetExt,
            KitSidebarWidgetRefExt, SidebarGroup, SidebarItem, SidebarMetrics, SidebarRow,
            SidebarState, WorkbenchIcon,
        },
        split_pane::{
            KitSplitPane, KitSplitPaneAction, KitSplitPaneRef, KitSplitPaneWidgetExt,
            KitSplitPaneWidgetRefExt, SplitAxis, SplitLayout, SplitPaneMetrics, SplitPaneState,
        },
        tabs::{
            KitTabs, KitTabsAction, KitTabsRef, KitTabsWidgetExt, KitTabsWidgetRefExt,
            TabCloseOutcome, TabSpec, TabsMetrics, TabsState, TabsVariant,
        },
        toolbar::{
            KitToolbar, KitToolbarAction, KitToolbarRef, KitToolbarWidgetExt,
            KitToolbarWidgetRefExt, ToolbarEntry, ToolbarFocusTarget, ToolbarInlineItem,
            ToolbarMetrics, ToolbarPartition, ToolbarState,
        },
        workbench_ext::{
            KitMenubar, KitMenubarAction, KitMenubarRef, KitMenubarWidgetExt,
            KitMenubarWidgetRefExt, KitNavigationMenu, KitNavigationMenuAction,
            KitNavigationMenuRef, KitNavigationMenuWidgetExt, KitNavigationMenuWidgetRefExt,
            MenubarItemSpec, MenubarMenuSpec, NavMenuLinkCard, NavMenuSection,
        },
    };
    pub use crate::components::{
        button::{ButtonMetrics, ButtonSize, ButtonVariant},
        check_box::{
            CheckBoxMetrics, CheckBoxState, KitCheckBox, KitCheckBoxRef, KitCheckBoxWidgetExt,
            KitCheckBoxWidgetRefExt,
        },
        code_block::{
            format_code_with_line_numbers, DrawKitEuclideanBox, KitCodeBlock, KitCodeBlockAction,
            KitCodeBlockRef, KitCodeBlockWidgetExt, KitCodeBlockWidgetRefExt, KitCodeContainer,
            KitCodeContainerRef, KitCodeContainerWidgetExt, KitCodeContainerWidgetRefExt,
            KitEuclideanView, KitEuclideanViewRef, KitEuclideanViewWidgetExt,
            KitEuclideanViewWidgetRefExt,
        },
        dialog::{
            DialogMetrics, KitDialog, KitDialogAction, KitDialogRef, KitDialogWidgetExt,
            KitDialogWidgetRefExt,
        },
        divider::DividerOrientation,
        field::{FieldMetrics, KitField, KitFieldRef, KitFieldWidgetExt, KitFieldWidgetRefExt},
        host::{KitHost, KitHostRef, KitHostWidgetExt, KitHostWidgetRefExt},
        icon::{IconSize, KitIcon, KitIconRef, KitIconWidgetExt, KitIconWidgetRefExt},
        icon_button::{IconButtonMetrics, IconButtonSize, IconButtonVariant},
        label::{LabelMetrics, LabelVariant},
        primitives_ext::{
            KitAspectRatio, KitAspectRatioRef, KitAspectRatioWidgetExt, KitAspectRatioWidgetRefExt,
            KitButtonGroup, KitButtonGroupAction, KitButtonGroupRef, KitButtonGroupWidgetExt,
            KitButtonGroupWidgetRefExt, KitDirection, KitDirectionRef, KitDirectionWidgetExt,
            KitDirectionWidgetRefExt, KitItem, KitItemAction, KitItemRef, KitItemWidgetExt,
            KitItemWidgetRefExt, KitKbd, KitKbdRef, KitKbdWidgetExt, KitKbdWidgetRefExt,
        },
        select::{
            KitSelect, KitSelectAction, KitSelectRef, KitSelectWidgetExt, KitSelectWidgetRefExt,
            SelectMetrics, SelectOption, SelectSize,
        },
        switch::{
            KitSwitch, KitSwitchRef, KitSwitchWidgetExt, KitSwitchWidgetRefExt, SwitchMetrics,
            SwitchSize,
        },
        text_input::{
            KitTextInput, KitTextInputRef, KitTextInputWidgetExt, KitTextInputWidgetRefExt,
            TextInputMetrics, TextInputSize,
        },
        tooltip::{
            KitTooltip, KitTooltipRef, KitTooltipSide, KitTooltipWidgetExt, KitTooltipWidgetRefExt,
            TooltipMetrics, TooltipPlacement,
        },
    };
    #[cfg(feature = "pickers")]
    pub use crate::components::{
        calendar::{
            KitCalendar, KitCalendarAction, KitCalendarRef, KitCalendarWidgetExt,
            KitCalendarWidgetRefExt,
        },
        color_picker::{
            ColorPickerState, ColorSpaceTag, ColorValidationError, ColorValue, KitColorPicker,
            KitColorPickerAction, KitColorPickerRef, KitColorPickerWidgetExt,
            KitColorPickerWidgetRefExt,
        },
        date_picker::{
            CalendarDate, CalendarGridCell, DateDisplayFormat, DatePickerState,
            DateRangeCrossPolicy, DateRangeValue, DateValidationError, KitDatePicker,
            KitDatePickerAction, KitDatePickerRef, KitDatePickerWidgetExt,
            KitDatePickerWidgetRefExt, PickerMetrics, WeekStart, Weekday,
        },
        tag_input::{
            KitTagInput, KitTagInputAction, KitTagInputRef, KitTagInputWidgetExt,
            KitTagInputWidgetRefExt, TagBatchReport, TagDedupPolicy, TagFocusTarget,
            TagInputPolicy, TagInputState, TagItem, TagKeyOutcome, TagRejectReason,
        },
        time_picker::{
            KitTimePicker, KitTimePickerAction, KitTimePickerRef, KitTimePickerWidgetExt,
            KitTimePickerWidgetRefExt, LocalTime, TimeClockFormat, TimeEndOfDayPolicy,
            TimePickerState, TimeValidationError,
        },
    };
    #[cfg(feature = "graph")]
    pub use crate::components::{
        canvas_viewport::{
            adaptive_grid_step, compare_rebased_vs_fixed_origin_32768, sample_c1_comparison_scene,
            CameraComparisonReport, CanvasCameraState, FixedOrigin32kCamera, KitCanvasViewport,
            KitCanvasViewportAction, KitCanvasViewportRef, KitCanvasViewportWidgetExt,
            KitCanvasViewportWidgetRefExt, RebasedCanvasCamera, ScreenPoint, ScreenRect,
            ViewportChange, ViewportChangeKind, ViewportCommand, ViewportEdgeItem,
            ViewportGroupItem, ViewportInsets, ViewportNodeItem, ViewportNodeTone, ViewportScene,
            WorldPoint, WorldRect, DEFAULT_MAX_VIEWPORT_ZOOM, DEFAULT_MIN_VIEWPORT_ZOOM,
            DEFAULT_ZOOM_STEP_FACTOR, MAX_ENGINE_ZOOM, MIN_ENGINE_ZOOM,
        },
        graph_controls::{
            GraphControlCommand, GraphControlReject, GraphControlsMetrics, GraphControlsState,
            KitGraphControls, KitGraphControlsAction, KitGraphControlsRef,
            KitGraphControlsWidgetExt, KitGraphControlsWidgetRefExt,
        },
        mini_map::{
            main_viewport_world_rect, KitMiniMap, KitMiniMapAction, KitMiniMapRef,
            KitMiniMapWidgetExt, KitMiniMapWidgetRefExt, MiniMapNodeItem, MiniMapSnapshot,
            MiniMapTransform,
        },
        node_graph::{
            apply_connect_commit_to_document, apply_move_commit_to_document,
            camera_centering_world_point, sample_c2_node_graph_document, validate_connection,
            ActiveConnectPreview, GraphAbortReason, GraphConnectCommit, GraphConnectReject,
            GraphConnectRules, GraphEdgeKind, GraphEdgeSpec, GraphEndpoint, GraphHitTarget,
            GraphMoveCommit, GraphNodeSpec, GraphPortSide, GraphPortSpec, GraphSpatialIndex,
            KitNodeGraph, KitNodeGraphAction, KitNodeGraphRef, KitNodeGraphWidgetExt,
            KitNodeGraphWidgetRefExt, MarqueeSelection, NodeGraphDocument, NodeGraphState,
            ProjectedEdgeCurve, ProjectedHyperHub, VisibleGraphStats,
        },
    };
    #[cfg(feature = "data")]
    pub use crate::components::{
        chart::{
            ChartKind, ChartModel, ChartSeriesSpec, DrawKitChartSegment, KitChart, KitChartAction,
            KitChartRef, KitChartWidgetExt, KitChartWidgetRefExt,
        },
        data_grid::{
            DataGridMetrics, DataGridState, GridCellCommit, GridCellKey, GridColumnSpec,
            GridCommitError, GridDataError, GridEditSession, GridMountedRow, GridRowSpec,
            GridSortDirection, GridVisibleWindow, KitDataGrid, KitDataGridAction, KitDataGridRef,
            KitDataGridWidgetExt, KitDataGridWidgetRefExt,
        },
        pagination::{
            KitPagination, KitPaginationAction, KitPaginationRef, KitPaginationWidgetExt,
            KitPaginationWidgetRefExt, PaginationMetrics, PaginationRequest, PaginationSlot,
            PaginationState,
        },
        table::{
            KitTable, KitTableAction, KitTableRef, KitTableWidgetExt, KitTableWidgetRefExt,
            ResolvedTableColumnSpan, TableAlign, TableColumnSpec, TableMetrics, TableRowAction,
            TableRowSpec, TableState,
        },
        tree_view::{
            FlatTreeRow, KitTreeView, KitTreeViewAction, KitTreeViewRef, KitTreeViewWidgetExt,
            KitTreeViewWidgetRefExt, TreeDataError, TreeExpandOutcome, TreeKeyAction,
            TreeLoadState, TreeMoveError, TreeNodeSpec, TreeViewMetrics, TreeViewState,
            MAX_TREE_DEPTH,
        },
        virtual_list::{
            FenwickHeights, KitVirtualList, KitVirtualListAction, KitVirtualListRef,
            KitVirtualListWidgetExt, KitVirtualListWidgetRefExt, MountedVirtualRow, ScrollAnchor,
            VirtualListError, VirtualListMetrics, VirtualListState, VirtualRowSpec, VirtualWindow,
        },
    };
    #[cfg(feature = "forms")]
    pub use crate::components::{
        combo_box::{
            validate_unique_combo_options, ComboBoxAsyncReject, ComboBoxCommitOutcome,
            ComboBoxDatasetError, ComboBoxEscapeDecision, ComboBoxLoadState, ComboBoxMetrics,
            ComboBoxQueryTicket, ComboBoxReleaseOutcome, ComboBoxState, KitComboBox,
            KitComboBoxAction, KitComboBoxRef, KitComboBoxWidgetExt, KitComboBoxWidgetRefExt,
        },
        form::{
            FormAsyncReject, FormFieldState, FormMetrics, FormState, FormSubmitOutcome,
            FormSubmitTicket, FormValidator, KitForm, KitFormAction, KitFormErrorLabel, KitFormRef,
            KitFormWidgetExt, KitFormWidgetRefExt,
        },
        forms_ext::{
            AccordionItemSpec, AccordionMode, AccordionState, KitAccordion, KitAccordionAction,
            KitAccordionRef, KitAccordionWidgetExt, KitAccordionWidgetRefExt, KitCollapsible,
            KitCollapsibleAction, KitCollapsibleRef, KitCollapsibleWidgetExt,
            KitCollapsibleWidgetRefExt, KitInputGroup, KitInputGroupAction, KitInputGroupRef,
            KitInputGroupWidgetExt, KitInputGroupWidgetRefExt, KitInputOtp, KitInputOtpAction,
            KitInputOtpRef, KitInputOtpWidgetExt, KitInputOtpWidgetRefExt, KitNativeSelect,
            KitNativeSelectAction, KitNativeSelectRef, KitNativeSelectWidgetExt,
            KitNativeSelectWidgetRefExt, KitQuestionnaire, KitQuestionnaireAction,
            KitQuestionnaireRef, KitQuestionnaireWidgetExt, KitQuestionnaireWidgetRefExt,
            KitToggle, KitToggleAction, KitToggleGroup, KitToggleGroupAction, KitToggleGroupRef,
            KitToggleGroupWidgetExt, KitToggleGroupWidgetRefExt, KitToggleRef, KitToggleWidgetExt,
            KitToggleWidgetRefExt, NativeSelectOption, OtpPattern, OtpState, QuestionnaireAnswer,
            QuestionnaireKind, QuestionnaireState, QuestionnaireStepSpec, ToggleGroupItemSpec,
            ToggleGroupMode, ToggleGroupState,
        },
        number_input::{
            KitNumberInput, KitNumberInputAction, KitNumberInputRef, KitNumberInputWidgetExt,
            KitNumberInputWidgetRefExt, NumberCommitOutcome, NumberDraftStatus, NumberInputError,
            NumberInputMetrics, NumberInputSpec, NumberInputState,
        },
        password_input::{
            redact_secret_preview, KitPasswordInput, KitPasswordInputAction, KitPasswordInputRef,
            KitPasswordInputWidgetExt, KitPasswordInputWidgetRefExt, PasswordInputMetrics,
        },
        radio_group::{
            active_radio_tab_stop_index, cycle_enabled_radio_index, reconcile_radio_selected_id,
            KitRadioGroup, KitRadioGroupAction, KitRadioGroupRef, KitRadioGroupWidgetExt,
            KitRadioGroupWidgetRefExt, RadioGroupMetrics,
        },
        search_input::{
            KitSearchInput, KitSearchInputAction, KitSearchInputRef, KitSearchInputWidgetExt,
            KitSearchInputWidgetRefExt, SearchInputMetrics, SearchInputTracker,
        },
        slider::{
            KitSlider, KitSliderAction, KitSliderRef, KitSliderWidgetExt, KitSliderWidgetRefExt,
            SliderMetrics, SliderSpec, SliderTransaction,
        },
        text_area::{
            decide_textarea_enter, KitTextArea, KitTextAreaRef, KitTextAreaWidgetExt,
            KitTextAreaWidgetRefExt, TextAreaEnterContext, TextAreaEnterDecision, TextAreaMetrics,
        },
    };
    #[cfg(feature = "overlays")]
    pub use crate::components::{
        context_menu::{
            ContextMenuActivateOutcome, ContextMenuEntry, ContextMenuEscapeOutcome,
            ContextMenuLevel, ContextMenuMetrics, ContextMenuSession, KitContextMenu,
            KitContextMenuAction, KitContextMenuRef, KitContextMenuWidgetExt,
            KitContextMenuWidgetRefExt,
        },
        overlays_ext::{
            DropdownMenuEntry, DropdownMenuItemKind, KitAlertDialog, KitAlertDialogAction,
            KitAlertDialogRef, KitAlertDialogWidgetExt, KitAlertDialogWidgetRefExt,
            KitDropdownMenu, KitDropdownMenuAction, KitDropdownMenuRef, KitDropdownMenuWidgetExt,
            KitDropdownMenuWidgetRefExt, KitHoverCard, KitHoverCardAction, KitHoverCardRef,
            KitHoverCardWidgetExt, KitHoverCardWidgetRefExt,
        },
        popover::{
            KitPopover, KitPopoverAction, KitPopoverPlacement, KitPopoverRef, KitPopoverWidgetExt,
            KitPopoverWidgetRefExt, OverlayAlign, OverlayCloseReason, OverlayPlacement,
            OverlaySide, PopoverMetrics,
        },
    };
    #[cfg(feature = "rich-text")]
    pub use crate::components::{
        conversation::{
            ChatTurnSpec, KitBubble, KitBubbleAction, KitBubbleRef, KitBubbleWidgetExt,
            KitBubbleWidgetRefExt, KitMarker, KitMarkerRef, KitMarkerWidgetExt,
            KitMarkerWidgetRefExt, KitMessage, KitMessageAction, KitMessageRef, KitMessageScroller,
            KitMessageScrollerAction, KitMessageScrollerRef, KitMessageScrollerWidgetExt,
            KitMessageScrollerWidgetRefExt, KitMessageWidgetExt, KitMessageWidgetRefExt, KitTrace,
            KitTraceAction, KitTraceRef, KitTraceWidgetExt, KitTraceWidgetRefExt,
            MessageStreamState, TraceStatus, TraceStepSpec, TraceTreeState,
        },
        markdown_view::{
            classify_markdown_url, plain_text_of_spans, sample_c3_markdown_primary,
            sample_c3_markdown_secondary, KitMarkdownView, KitMarkdownViewAction,
            KitMarkdownViewRef, KitMarkdownViewWidgetExt, KitMarkdownViewWidgetRefExt,
            MarkdownBlock, MarkdownCodeBlock, MarkdownDocument, MarkdownLinkSpec,
            MarkdownResourceSpec, MarkdownSpan, MarkdownUrlSafety,
        },
    };
    #[cfg(feature = "inspector")]
    pub use crate::components::{
        inspector_panel::{
            InspectorAsyncOutcome, InspectorPanelState, InspectorSwitchChoice,
            InspectorValidationTicket, KitInspectorPanel, KitInspectorPanelAction,
            KitInspectorPanelRef, KitInspectorPanelWidgetExt, KitInspectorPanelWidgetRefExt,
        },
        property_grid::{
            apply_property_patch_to_targets, sample_c3_property_descriptors,
            sample_c3_targets_mixed, KitPropertyGrid, KitPropertyGridAction, KitPropertyGridRef,
            KitPropertyGridWidgetExt, KitPropertyGridWidgetRefExt, PartialReadOnlyPolicy,
            PropertyBatchPatch, PropertyCommitReject, PropertyDescriptor, PropertyGridState,
            PropertyKind, PropertyTargetSnapshot, PropertyTargetStamp, PropertyValue,
            ResolvedPropertyRow, ResolvedPropertyValue,
        },
    };
    pub use crate::makepad_widgets::*;
    #[cfg(not(feature = "workbench"))]
    pub use crate::navigation::is_text_editor_focused;
    pub use crate::selection::{
        collect_active_overlay_selection_regions, DocumentSelectionController, SelectableHostScope,
        SelectableRegionSpec,
    };
    pub use crate::{kit_app_main, KIT_CJK_FONT_ASSETS, KIT_FONT_ASSETS};
    #[cfg(feature = "graph")]
    pub use makepad_kit_model::{
        generate_benchmark_dag, GraphStudioHistoryEntry, GraphStudioNodeRow, GraphStudioWorkspace,
    };
    #[cfg(feature = "adaptive")]
    pub use makepad_kit_model::{
        AdaptiveBackResolution, AdaptiveBreakpointTier, AdaptiveRecordDraft, AdaptiveWorkspaceModel,
    };
}

pub fn script_mod(vm: &mut makepad_widgets::ScriptVm) {
    theme::install(vm);
    navigation::install(vm.cx_mut());
    components::host::popup_controller::script_mod(vm);
    components::label::script_mod(vm);
    components::icon::script_mod(vm);
    components::divider::script_mod(vm);
    components::button::script_mod(vm);
    components::icon_button::script_mod(vm);
    components::text_input::script_mod(vm);
    components::code_block::script_mod(vm);
    components::primitives_ext::script_mod(vm);
    #[cfg(feature = "forms")]
    {
        components::text_area::script_mod(vm);
        components::password_input::script_mod(vm);
        components::search_input::script_mod(vm);
        components::number_input::script_mod(vm);
        components::radio_group::script_mod(vm);
        components::slider::script_mod(vm);
        components::combo_box::script_mod(vm);
    }
    components::field::script_mod(vm);
    components::check_box::script_mod(vm);
    components::switch::script_mod(vm);
    components::select::script_mod(vm);
    components::tooltip::script_mod(vm);
    components::dialog::script_mod(vm);
    #[cfg(feature = "forms")]
    {
        components::form::script_mod(vm);
        components::forms_ext::script_mod(vm);
    }
    #[cfg(feature = "overlays")]
    {
        components::popover::script_mod(vm);
        components::context_menu::script_mod(vm);
        components::overlays_ext::script_mod(vm);
    }
    #[cfg(feature = "feedback")]
    {
        components::badge::script_mod(vm);
        components::progress::script_mod(vm);
        components::alert::script_mod(vm);
        components::toast::script_mod(vm);
        components::empty_state::script_mod(vm);
        components::skeleton::script_mod(vm);
        components::feedback_ext::script_mod(vm);
    }
    #[cfg(feature = "dropzone")]
    {
        components::file_drop::script_mod(vm);
        components::attachment::script_mod(vm);
    }
    #[cfg(feature = "workbench")]
    {
        components::command_palette::script_mod(vm);
        components::shortcut_recorder::script_mod(vm);
        components::toolbar::script_mod(vm);
        components::tabs::script_mod(vm);
        components::sidebar::script_mod(vm);
        components::split_pane::script_mod(vm);
        components::breadcrumb::script_mod(vm);
        components::inline_rename::script_mod(vm);
        components::workbench_ext::script_mod(vm);
    }
    #[cfg(feature = "inspector")]
    {
        components::property_grid::script_mod(vm);
        components::inspector_panel::script_mod(vm);
    }
    #[cfg(feature = "rich-text")]
    {
        components::markdown_view::script_mod(vm);
        components::conversation::script_mod(vm);
    }
    #[cfg(feature = "data")]
    {
        components::virtual_list::script_mod(vm);
        components::tree_view::script_mod(vm);
        components::table::script_mod(vm);
        components::data_grid::script_mod(vm);
        components::pagination::script_mod(vm);
        components::chart::script_mod(vm);
    }
    #[cfg(feature = "dock")]
    {
        components::dock_layout::script_mod(vm);
    }
    #[cfg(feature = "graph")]
    {
        components::canvas_viewport::script_mod(vm);
        components::graph_controls::script_mod(vm);
        components::node_graph::script_mod(vm);
        components::mini_map::script_mod(vm);
    }
    #[cfg(feature = "adaptive")]
    {
        components::drawer::script_mod(vm);
        components::navigation_stack::script_mod(vm);
        components::adaptive_ext::script_mod(vm);
    }
    #[cfg(feature = "pickers")]
    {
        components::date_picker::script_mod(vm);
        components::time_picker::script_mod(vm);
        components::color_picker::script_mod(vm);
        components::tag_input::script_mod(vm);
        components::calendar::script_mod(vm);
    }
    #[cfg(feature = "candidates")]
    {
        candidates::script_mod(vm);
    }
    components::host::script_mod(vm);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::prelude::*;
    use makepad_widgets::makepad_draw::text::selection::{Cursor, Selection};
    use std::cell::Cell;

    fn register_kit(vm: &mut ScriptVm) {
        set_base_theme(vm.cx_mut(), BaseTheme::Light);
        makepad_widgets::script_mod(vm);
        super::script_mod(vm);
    }

    /// Creates an isolated `Cx` for tests that execute `vm.with_reload(...)`.
    /// Upstream `test_cx::checkout_test_cx` explicitly forbids style hot-reloads on the
    /// shared worker-thread pool because re-running `script_mod` mutates the pooled heap.
    fn fresh_test_cx() -> Box<Cx> {
        let mut cx = Box::new(Cx::new(Box::new(|_, _| {})));
        cx.init_cx_os();
        cx.with_vm(register_kit);
        cx
    }

    struct HeadlessWindow {
        pass: DrawPass,
        draw_list: DrawList2d,
        overlay: Overlay,
        size: DVec2,
    }

    impl HeadlessWindow {
        fn new(cx: &mut Cx, size: DVec2) -> Self {
            let overlay = cx.with_vm(Overlay::script_new);
            let pass = DrawPass::new(cx);
            let draw_list = DrawList2d::new(cx);
            Self {
                pass,
                draw_list,
                overlay,
                size,
            }
        }

        fn draw(&mut self, cx: &mut Cx, root: &mut WidgetRef, dpi_factor: f64) {
            cx.widget_tree().set_root_widget(root.clone());
            self.pass.set_size(cx, self.size);
            cx.passes[self.pass.draw_pass_id()].dpi_factor = Some(dpi_factor);
            let event = DrawEvent {
                redraw_all: true,
                ..Default::default()
            };
            let mut draw = CxDraw::new(cx, &event);
            let mut cx2d = Cx2d::new(&mut draw);
            cx2d.begin_pass(&self.pass, Some(dpi_factor));
            self.draw_list.begin_always(&mut cx2d);
            self.overlay.begin(&mut cx2d);
            cx2d.begin_root_turtle(self.size, Layout::flow_down());
            let walk = root.walk(cx2d.cx.cx);
            let _ = root.draw_walk(&mut cx2d, &mut Scope::empty(), walk);
            cx2d.end_pass_sized_turtle();
            self.overlay.end(&mut cx2d);
            self.draw_list.end(&mut cx2d);
            cx2d.end_pass(&self.pass);
        }
    }

    fn mouse_down(abs: DVec2, time: f64) -> Event {
        Event::MouseDown(MouseDownEvent {
            abs,
            button: MouseButton::PRIMARY,
            window_id: WindowId(0, 1),
            modifiers: KeyModifiers::default(),
            handled: Cell::new(Area::Empty),
            time,
        })
    }

    fn mouse_up(abs: DVec2, time: f64) -> Event {
        Event::MouseUp(MouseUpEvent {
            abs,
            button: MouseButton::PRIMARY,
            window_id: WindowId(0, 1),
            modifiers: KeyModifiers::default(),
            time,
        })
    }

    fn mouse_move(abs: DVec2, time: f64) -> Event {
        Event::MouseMove(MouseMoveEvent {
            abs,
            window_id: WindowId(0, 1),
            modifiers: KeyModifiers::default(),
            handled: Cell::new(Area::Empty),
            lock_delta: dvec2(0.0, 0.0),
            time,
        })
    }

    fn key_down(key_code: KeyCode, time: f64) -> Event {
        Event::KeyDown(KeyEvent {
            key_code,
            is_repeat: false,
            modifiers: KeyModifiers::default(),
            time,
        })
    }

    fn key_up(key_code: KeyCode, time: f64) -> Event {
        Event::KeyUp(KeyEvent {
            key_code,
            is_repeat: false,
            modifiers: KeyModifiers::default(),
            time,
        })
    }

    fn next_frame_event(cx: &mut Cx, frame: u64, time: f64) -> Event {
        let hi = cx.new_next_frame().0;
        Event::NextFrame(NextFrameEvent {
            frame,
            time,
            set: (hi.saturating_sub(256)..hi).map(NextFrame).collect(),
        })
    }

    fn draw_headless(cx: &mut Cx, root: &mut WidgetRef, dpi_factor: f64) {
        let pass = DrawPass::new(cx);
        cx.passes[pass.draw_pass_id()].dpi_factor = Some(dpi_factor);
        let mut list = DrawList2d::new(cx);
        let event = DrawEvent::default();
        let mut draw = CxDraw::new(cx, &event);
        let mut cx2d = Cx2d::new(&mut draw);
        cx2d.begin_pass(&pass, Some(dpi_factor));
        list.begin_always(&mut cx2d);
        cx2d.begin_root_turtle(dvec2(640.0, 480.0), Layout::flow_down());
        let walk = root.walk(cx2d.cx.cx);
        let _ = root.draw_walk(&mut cx2d, &mut Scope::empty(), walk);
        cx2d.end_pass_sized_turtle();
        list.end(&mut cx2d);
        cx2d.end_pass(&pass);
    }

    fn inspect_node<W: Widget + 'static>(cx: &Cx, widget: &WidgetRef) -> a11y_tree::Node {
        let borrowed = widget.borrow::<W>().expect("expected matching widget type");
        let mut node = a11y_tree::Node::default();
        borrowed.semantics(cx, &mut node);
        makepad_widgets::semantics::apply_overrides(&*borrowed, None, cx, &mut node);
        node
    }

    fn settle_focus(cx: &mut Cx, root: &WidgetRef) {
        let prev = cx.key_focus();
        cx.action(());
        cx.handle_actions();
        let focus = cx.key_focus();
        if focus != prev {
            root.handle_event(
                cx,
                &Event::KeyFocus(KeyFocusEvent { prev, focus }),
                &mut Scope::empty(),
            );
        }
    }

    #[test]
    fn label_baselines_align_across_scripts_and_ellipsis_keeps_full_name() {
        makepad_widgets::test_cx::on_test_cx(|| {
            let mut cx = makepad_widgets::test_cx::checkout_test_cx(register_kit);
            let mut root = cx.with_vm(|vm| {
                let val = script_eval!(vm, {
                    use mod.prelude.widgets.*
                    use mod.widgets.*
                    use mod.kit.*
                    View{
                        width: 600 height: 48 flow: Right align: Align{x: 0.0 y: 0.0} spacing: 12
                        en := KitLabel{text: "Typography & Qgp"}
                        zh := KitLabel{text: "中文排版基线一致"}
                        trunc := KitLabel{
                            width: 120
                            max_lines: 1
                            text_overflow: TextOverflow.Ellipsis
                            text: "中文长标题在受限宽度容器内单行省略但无障碍语义树仍保留完整原文说明"
                        }
                        empty := KitLabel{text: ""}
                    }
                });
                WidgetRef::script_from_value(vm, val)
            });

            for dpi in [1.0, 1.25, 2.0] {
                draw_headless(&mut cx, &mut root, dpi);
                let mut baselines = Vec::new();
                for id in [ids!(en), ids!(zh), ids!(trunc), ids!(empty)] {
                    let node = inspect_node::<Label>(&cx, &root.widget(&cx, id));
                    assert_eq!(node.role, a11y_tree::Role::StaticText);
                    let lines = &node.text.as_ref().expect("laid out text").lines;
                    assert_eq!(lines.len(), 1, "expected single row at {dpi}x");
                    baselines.push(lines[0].baseline);
                }
                let span = baselines.iter().copied().fold(f32::NEG_INFINITY, f32::max)
                    - baselines.iter().copied().fold(f32::INFINITY, f32::min);
                assert!(
                    span <= 0.01,
                    "baseline mismatch across EN/ZH/truncated/empty at {dpi}x: {baselines:?}"
                );

                let node = inspect_node::<Label>(&cx, &root.widget(&cx, ids!(trunc)));
                let full = "中文长标题在受限宽度容器内单行省略但无障碍语义树仍保留完整原文说明";
                assert_eq!(node.name, full);
                let text = node.text.expect("text metadata");
                assert_eq!(text.content, full);
                assert!(
                    text.lines[0].rect.w <= 120.5,
                    "truncated row overflowed 120px box: {}",
                    text.lines[0].rect.w
                );
            }
        });
    }

    #[test]
    fn decorative_icons_hide_named_icons_expose_image_and_missing_keeps_slot() {
        makepad_widgets::test_cx::on_test_cx(|| {
            let mut cx = makepad_widgets::test_cx::checkout_test_cx(register_kit);
            let mut root = cx.with_vm(|vm| {
                let val = script_eval!(vm, {
                    use mod.prelude.widgets.*
                    use mod.widgets.*
                    use mod.kit.*
                    View{
                        width: 300 height: 48 flow: Right spacing: 12
                        dec := KitIcon{draw_icon.svg: mod.kit.icons.search}
                        named := KitIcon{a11y_name: "Sync complete" draw_icon.svg: mod.kit.icons.check}
                        script_named := KitIcon{a11y: {label: "Info notice"} draw_icon.svg: mod.kit.icons.info}
                        missing := KitIconLg{}
                    }
                });
                WidgetRef::script_from_value(vm, val)
            });

            draw_headless(&mut cx, &mut root, 1.25);

            let dec_node = inspect_node::<KitIcon>(&cx, &root.widget(&cx, ids!(dec)));
            assert!(dec_node.states.contains(a11y_tree::States::HIDDEN));
            assert!(!dec_node.states.contains(a11y_tree::States::FOCUSABLE));

            for (id, expected) in [
                (ids!(named), "Sync complete"),
                (ids!(script_named), "Info notice"),
            ] {
                let node = inspect_node::<KitIcon>(&cx, &root.widget(&cx, id));
                assert_eq!(node.role, a11y_tree::Role::Image);
                assert_eq!(node.name, expected);
                assert!(!node.states.contains(a11y_tree::States::HIDDEN));
                assert!(!node.states.contains(a11y_tree::States::FOCUSABLE));
            }

            let missing = root.kit_icon(&cx, ids!(missing));
            let rect = missing.area().rect(&cx);
            assert_eq!((rect.size.x, rect.size.y), (20.0, 20.0));
        });
    }

    #[test]
    fn dividers_and_icon_buttons_preserve_semantics_and_navigation_prototype() {
        makepad_widgets::test_cx::on_test_cx(|| {
            let mut cx = makepad_widgets::test_cx::checkout_test_cx(register_kit);
            let mut root = cx.with_vm(|vm| {
                let val = script_eval!(vm, {
                    use mod.prelude.widgets.*
                    use mod.widgets.*
                    use mod.kit.*
                    View{
                        width: 400 height: 120 flow: Down spacing: 8
                        hr := KitDivider{}
                        View{
                            width: Fill height: 36 flow: Right spacing: 8
                            upstream := Button{text: "Native"}
                            vr := KitDividerVertical{}
                            ib_def := KitIconButton{a11y_name: "Add" draw_icon.svg: mod.kit.icons.plus}
                            ib_sec := KitIconButtonSecondary{a11y_name: "Copy" draw_icon.svg: mod.kit.icons.copy}
                            ib_out := KitIconButtonOutline{a11y_name: "Settings" draw_icon.svg: mod.kit.icons.settings}
                            ib_gho := KitIconButtonGhost{a11y_name: "Close" draw_icon.svg: mod.kit.icons.close}
                            ib_des := KitIconButtonDestructive{a11y_name: "Delete" draw_icon.svg: mod.kit.icons.trash}
                            ib_xs := KitIconButtonXs{a11y_name: "Tiny" draw_icon.svg: mod.kit.icons.plus}
                            ib_off := KitIconButton{a11y_name: "Locked" enabled: false draw_icon.svg: mod.kit.icons.plus}
                        }
                    }
                });
                WidgetRef::script_from_value(vm, val)
            });

            draw_headless(&mut cx, &mut root, 1.25);

            for id in [ids!(hr), ids!(vr)] {
                let div = root.widget(&cx, id);
                let node = inspect_node::<Divider>(&cx, &div);
                assert_eq!(node.role, a11y_tree::Role::Separator);
                let rect = div.area().rect(&cx);
                assert!(rect.size.x >= 1.0 && rect.size.y >= 1.0);
            }

            let upstream = root.widget(&cx, ids!(upstream));
            assert!(!navigation::is_kit(&cx, &upstream));

            for id in [
                ids!(ib_def),
                ids!(ib_sec),
                ids!(ib_out),
                ids!(ib_gho),
                ids!(ib_des),
                ids!(ib_xs),
                ids!(ib_off),
            ] {
                let btn = root.widget(&cx, id);
                assert!(
                    navigation::is_kit(&cx, &btn),
                    "IconButton variant must inherit KitButton navigation filter"
                );
            }

            let off_node = inspect_node::<Button>(&cx, &root.widget(&cx, ids!(ib_off)));
            assert_eq!(off_node.role, a11y_tree::Role::Button);
            assert_eq!(off_node.name, "Locked");
            assert!(off_node.states.contains(a11y_tree::States::DISABLED));
        });
    }

    #[test]
    fn text_input_ime_enter_does_not_submit_and_external_write_preserves_selection_and_undo() {
        makepad_widgets::test_cx::on_test_cx(|| {
            let mut cx = makepad_widgets::test_cx::checkout_test_cx(register_kit);
            let mut root = cx.with_vm(|vm| {
                let val = script_eval!(vm, {
                    use mod.prelude.widgets.*
                    use mod.widgets.*
                    use mod.kit.*
                    View{
                        width: 360 height: 80 flow: Down
                        inp := KitTextInput{empty_text: "Handle"}
                    }
                });
                WidgetRef::script_from_value(vm, val)
            });

            draw_headless(&mut cx, &mut root, 2.0);
            let input = root.kit_text_input(&cx, ids!(inp));
            input.focus(&mut cx);
            settle_focus(&mut cx, &root);
            draw_headless(&mut cx, &mut root, 2.0);

            // 1. Simulate Pinyin preedit ("nihao" uncommitted, replace_last = true).
            let preedit = Event::TextInput(TextInputEvent {
                input: "nihao".to_owned(),
                replace_last: true,
                was_paste: false,
                composition: None,
                full_state_sync: None,
                replace_range: None,
            });
            let actions = cx.capture_actions(|cx| {
                root.handle_event(cx, &preedit, &mut Scope::empty());
            });
            assert!(input.is_composing());
            assert_eq!(input.changed(&actions).as_deref(), Some("nihao"));

            // Pressing Enter while composing must finalize preedit and NOT emit Returned.
            let enter = Event::KeyDown(KeyEvent {
                key_code: KeyCode::ReturnKey,
                is_repeat: false,
                modifiers: KeyModifiers::default(),
                time: 0.1,
            });
            let actions = cx.capture_actions(|cx| {
                root.handle_event(cx, &enter, &mut Scope::empty());
            });
            assert!(!input.is_composing());
            assert_eq!(
                input.returned(&actions),
                None,
                "IME candidate Enter must not submit"
            );
            assert_eq!(input.text(), "nihao");

            // Advancing to a new frame and pressing Enter with no composition MUST submit.
            cx.redraw_id += 1;
            let actions = cx.capture_actions(|cx| {
                root.handle_event(cx, &enter, &mut Scope::empty());
            });
            assert_eq!(
                input.returned(&actions).map(|(t, _)| t).as_deref(),
                Some("nihao")
            );

            // 2. External write-back: preserve selection and full undo chain.
            input.set_text_reset(&mut cx, "");
            input.focus(&mut cx);
            settle_focus(&mut cx, &root);
            for (ch, t) in [("hello", 0.2), (" world", 0.3)] {
                let ev = Event::TextInput(TextInputEvent {
                    input: (*ch).to_owned(),
                    replace_last: false,
                    was_paste: true,
                    composition: None,
                    full_state_sync: None,
                    replace_range: None,
                });
                let _ = cx.capture_actions(|cx| {
                    let _ = t;
                    root.handle_event(cx, &ev, &mut Scope::empty());
                });
            }
            assert_eq!(input.text(), "hello world");

            // Select "hello" (0..5) and perform both an identical echo write-back
            // and a controlled suffix normalization ("hello world" -> "hello_world").
            let sel = Selection {
                anchor: Cursor {
                    index: 0,
                    prefer_next_row: false,
                },
                cursor: Cursor {
                    index: 5,
                    prefer_next_row: false,
                },
            };
            input.set_selection(&mut cx, sel);
            root.widget(&cx, ids!(inp)).set_text(&mut cx, "hello world");
            assert_eq!(
                (
                    input.selection().anchor.index,
                    input.selection().cursor.index
                ),
                (0, 5)
            );
            assert_eq!(input.selected_text(), "hello");

            let echo_actions = cx.capture_actions(|cx| {
                root.widget(cx, ids!(inp)).set_text(cx, "hello_world");
            });
            assert_eq!(
                input.changed(&echo_actions),
                None,
                "programmatic write-back must not echo Changed"
            );
            assert_eq!(input.text(), "hello_world");
            assert_eq!(
                (
                    input.selection().anchor.index,
                    input.selection().cursor.index
                ),
                (0, 5)
            );
            assert_eq!(input.selected_text(), "hello");

            // Undo step 1 reverts external normalization; step 2 reverts " world"; step 3 reverts "hello".
            assert!(input.undo(&mut cx));
            assert_eq!(input.text(), "hello world");
            assert!(input.undo(&mut cx));
            assert_eq!(input.text(), "hello");
            assert!(input.undo(&mut cx));
            assert_eq!(input.text(), "");
        });
    }

    #[test]
    fn field_associates_label_required_and_multiline_error_without_shrinking_input() {
        makepad_widgets::test_cx::on_test_cx(|| {
            let mut cx = makepad_widgets::test_cx::checkout_test_cx(register_kit);
            let mut root = cx.with_vm(|vm| {
                let val = script_eval!(vm, {
                    use mod.prelude.widgets.*
                    use mod.widgets.*
                    use mod.kit.*
                    View{
                        width: 220 height: Fit flow: Down spacing: 12
                        handle := KitField{
                            label: "Workspace handle"
                            placeholder: "acme-team"
                            description: "Shown in public URLs."
                            required: true
                            error: "用户名已被占用，请改用仅包含小写字母、数字和连字符的唯一名称，且不少于三个字符。"
                        }
                        locked := KitField{
                            label: "Organization ID"
                            text: "org_01J9"
                            enabled: false
                        }
                    }
                });
                WidgetRef::script_from_value(vm, val)
            });

            draw_headless(&mut cx, &mut root, 1.25);

            let field = root.kit_field(&cx, ids!(handle));
            let input_ref = root.widget(&cx, ids!(handle.input));
            let label_uid = root.widget(&cx, ids!(handle.label_text)).widget_uid().0;
            let desc_uid = root
                .widget(&cx, ids!(handle.description_label))
                .widget_uid()
                .0;
            let err_uid = root.widget(&cx, ids!(handle.error_label)).widget_uid().0;

            let node = inspect_node::<KitTextInput>(&cx, &input_ref);
            assert_eq!(node.role, a11y_tree::Role::TextField);
            assert_eq!(node.name, "Workspace handle");
            assert_eq!(node.placeholder, "acme-team");
            assert!(node.states.contains(a11y_tree::States::REQUIRED));
            assert!(node.states.contains(a11y_tree::States::INVALID));
            assert_eq!(
                node.relations.labelled_by,
                vec![a11y_tree::NodeId::widget(label_uid)]
            );
            assert_eq!(
                node.relations.error_message,
                vec![a11y_tree::NodeId::widget(err_uid)]
            );
            assert!(node
                .relations
                .described_by
                .contains(&a11y_tree::NodeId::widget(desc_uid)));
            assert!(node
                .relations
                .described_by
                .contains(&a11y_tree::NodeId::widget(err_uid)));

            // Error label must wrap onto multiple lines inside 220px without shrinking the 32px input.
            let input_rect = field.input().area().rect(&cx);
            assert_eq!(input_rect.size.y, 32.0);
            assert!((input_rect.size.x - 220.0).abs() <= 0.5);

            let err_node = inspect_node::<Label>(&cx, &root.widget(&cx, ids!(handle.error_label)));
            assert_eq!(err_node.live, a11y_tree::Live::Polite);
            let err_lines = &err_node.text.expect("error layout").lines;
            assert!(
                err_lines.len() >= 2,
                "expected long CJK error to wrap in 220px field, got {} line(s)",
                err_lines.len()
            );

            // Clearing the error clears INVALID while preserving REQUIRED.
            field.set_error(&mut cx, "");
            draw_headless(&mut cx, &mut root, 1.25);
            let cleared_node = inspect_node::<KitTextInput>(&cx, &input_ref);
            assert!(!cleared_node.states.contains(a11y_tree::States::INVALID));
            assert!(cleared_node.states.contains(a11y_tree::States::REQUIRED));

            // Disabled field marks its input disabled and navigable-filter recognizable.
            let locked_input = root.widget(&cx, ids!(locked.input));
            assert!(navigation::is_kit(&cx, &locked_input));
            let locked_node = inspect_node::<KitTextInput>(&cx, &locked_input);
            assert!(locked_node.states.contains(a11y_tree::States::DISABLED));
            assert!(!locked_node.states.contains(a11y_tree::States::EDITABLE));
        });
    }

    #[test]
    fn check_box_and_switch_expose_toggle_semantics_space_activation_and_controlled_rollback() {
        makepad_widgets::test_cx::on_test_cx(|| {
            let mut cx = makepad_widgets::test_cx::checkout_test_cx(register_kit);
            let mut root = cx.with_vm(|vm| {
                let val = script_eval!(vm, {
                    use mod.prelude.widgets.*
                    use mod.widgets.*
                    use mod.kit.*
                    View{
                        width: 480 height: 220 flow: Down spacing: 12
                        cb_off := KitCheckBox{text: "Accept terms"}
                        cb_on := KitCheckBox{text: "Email alerts" checked: true}
                        cb_mix := KitCheckBox{text: "Select all permissions" indeterminate: true}
                        cb_ctrl := KitCheckBox{text: "Guarded policy" controlled: true}
                        cb_dis := KitCheckBox{text: "Archived policy" enabled: false checked: true}
                        sw_def := KitSwitch{text: "Airplane mode"}
                        sw_lead := KitSwitch{width: Fill text: "Automatic backups" checked: true label_before: true}
                        sw_sm := KitSwitchSm{a11y_name: "Compact toggle" checked: true}
                        sw_ctrl := KitSwitch{text: "Require 2FA" controlled: true}
                        sw_dis := KitSwitch{text: "Managed SSO" enabled: false}
                    }
                });
                WidgetRef::script_from_value(vm, val)
            });

            draw_headless(&mut cx, &mut root, 2.0);

            // 1. CheckBox tri-state semantics & navigation recognition
            for (id, expected_toggle) in [
                (ids!(cb_off), a11y_tree::Toggle::Off),
                (ids!(cb_on), a11y_tree::Toggle::On),
                (ids!(cb_mix), a11y_tree::Toggle::Mixed),
            ] {
                let w = root.widget(&cx, id);
                assert!(navigation::is_kit(&cx, &w));
                let node = inspect_node::<KitCheckBox>(&cx, &w);
                assert_eq!(node.role, a11y_tree::Role::CheckBox);
                assert_eq!(node.toggle, expected_toggle);
                assert!(node.actions.contains(a11y_tree::Actions::TOGGLE));
            }

            let dis_cb_node = inspect_node::<KitCheckBox>(&cx, &root.widget(&cx, ids!(cb_dis)));
            assert!(dis_cb_node.states.contains(a11y_tree::States::DISABLED));
            assert!(dis_cb_node.actions.is_empty());

            // Pressing Space on Mixed resolves to Checked (Change(true)), and app rollback
            // restores Mixed with zero echo actions.
            let cb_mix = root.kit_check_box(&cx, ids!(cb_mix));
            cb_mix.focus(&mut cx);
            settle_focus(&mut cx, &root);
            let space = Event::KeyDown(KeyEvent {
                key_code: KeyCode::Space,
                is_repeat: false,
                modifiers: KeyModifiers::default(),
                time: 0.1,
            });
            let actions = cx.capture_actions(|cx| {
                root.handle_event(cx, &space, &mut Scope::empty());
            });
            assert_eq!(cb_mix.changed(&actions), Some(true));
            assert_eq!(cb_mix.state(), CheckBoxState::Checked);

            let rollback_actions = cx.capture_actions(|cx| {
                cb_mix.set_state(cx, CheckBoxState::Mixed);
            });
            assert_eq!(cb_mix.changed(&rollback_actions), None);
            assert_eq!(
                inspect_node::<KitCheckBox>(&cx, &root.widget(&cx, ids!(cb_mix))).toggle,
                a11y_tree::Toggle::Mixed
            );

            // Strict controlled CheckBox emits Change(true) without mutating until accepted.
            let cb_ctrl = root.kit_check_box(&cx, ids!(cb_ctrl));
            cb_ctrl.focus(&mut cx);
            settle_focus(&mut cx, &root);
            let actions = cx.capture_actions(|cx| {
                root.handle_event(cx, &space, &mut Scope::empty());
            });
            assert_eq!(cb_ctrl.changed(&actions), Some(true));
            assert!(!cb_ctrl.checked());

            // 2. Switch Role::Switch, dimensions, Space/Enter parity & controlled rejection
            let sw_def = root.kit_switch(&cx, ids!(sw_def));
            let sw_sm = root.kit_switch(&cx, ids!(sw_sm));
            let sw_ctrl = root.kit_switch(&cx, ids!(sw_ctrl));
            assert!(sw_sm.checked());

            let sw_def_node = inspect_node::<KitSwitch>(&cx, &root.widget(&cx, ids!(sw_def)));
            assert_eq!(sw_def_node.role, a11y_tree::Role::Switch);
            assert_eq!(sw_def_node.name, "Airplane mode");
            assert_eq!(sw_def_node.toggle, a11y_tree::Toggle::Off);

            let sw_sm_w = root.widget(&cx, ids!(sw_sm));
            assert!(navigation::is_kit(&cx, &sw_sm_w));
            let sw_sm_rect = sw_sm_w.area().rect(&cx);
            assert_eq!((sw_sm_rect.size.x, sw_sm_rect.size.y), (24.0, 14.0));

            let sw_lead_w = root.widget(&cx, ids!(sw_lead));
            let sw_lead_rect = sw_lead_w.area().rect(&cx);
            assert!((sw_lead_rect.size.x - 480.0).abs() <= 0.5);
            let pill_rect = sw_lead_w
                .borrow::<KitSwitch>()
                .expect("KitSwitch")
                .track_rect(&cx);
            assert!(
                (pill_rect.pos.x + pill_rect.size.x - (sw_lead_rect.pos.x + sw_lead_rect.size.x))
                    .abs()
                    <= 0.5,
                "trailing switch pill overflowed container: pill={pill_rect:?}, row={sw_lead_rect:?}"
            );
            let sw_sm_node = inspect_node::<KitSwitch>(&cx, &sw_sm_w);
            assert_eq!(sw_sm_node.role, a11y_tree::Role::Switch);
            assert_eq!(sw_sm_node.name, "Compact toggle");
            assert_eq!(sw_sm_node.toggle, a11y_tree::Toggle::On);

            sw_def.focus(&mut cx);
            settle_focus(&mut cx, &root);
            let enter = Event::KeyDown(KeyEvent {
                key_code: KeyCode::ReturnKey,
                is_repeat: false,
                modifiers: KeyModifiers::default(),
                time: 0.2,
            });
            let actions = cx.capture_actions(|cx| {
                root.handle_event(cx, &space, &mut Scope::empty());
            });
            assert_eq!(sw_def.changed(&actions), Some(true));
            assert!(sw_def.checked());
            let actions = cx.capture_actions(|cx| {
                root.handle_event(cx, &enter, &mut Scope::empty());
            });
            assert_eq!(sw_def.changed(&actions), Some(false));
            assert!(!sw_def.checked());

            // Controlled Switch rejected by host stays Off across both Space and a11y TOGGLE.
            sw_ctrl.focus(&mut cx);
            settle_focus(&mut cx, &root);
            let actions = cx.capture_actions(|cx| {
                root.handle_event(cx, &space, &mut Scope::empty());
            });
            assert_eq!(sw_ctrl.changed(&actions), Some(true));
            assert!(!sw_ctrl.checked());
            assert_eq!(
                inspect_node::<KitSwitch>(&cx, &root.widget(&cx, ids!(sw_ctrl))).toggle,
                a11y_tree::Toggle::Off
            );

            let dis_sw_node = inspect_node::<KitSwitch>(&cx, &root.widget(&cx, ids!(sw_dis)));
            assert!(dis_sw_node.states.contains(a11y_tree::States::DISABLED));
            assert!(dis_sw_node.actions.is_empty());
        });
    }

    #[test]
    fn select_preserves_stable_id_on_reorder_rejects_disabled_commits_and_cancels_on_escape() {
        makepad_widgets::test_cx::on_test_cx(|| {
            let mut cx = makepad_widgets::test_cx::checkout_test_cx(register_kit);
            let mut win = HeadlessWindow::new(&mut cx, dvec2(640.0, 480.0));
            let mut root = cx.with_vm(|vm| {
                let val = script_eval!(vm, {
                    use mod.prelude.widgets.*
                    use mod.widgets.*
                    use mod.kit.*
                    View{
                        width: 640 height: 480 flow: Down spacing: 12 padding: 20
                        region := KitSelect{
                            a11y_name: "Deployment region"
                            placeholder: "Choose region"
                            option_ids: ["us-east", "gov-west", "eu-central", "ap-tokyo"]
                            options: ["US East", "GovCloud (Unsupported)", "EU Central", "AP Tokyo"]
                            disabled_ids: ["gov-west"]
                            selected_id: "us-east"
                        }
                        locked_sel := KitSelect{
                            a11y_name: "Locked tier"
                            enabled: false
                            options: ["Enterprise"]
                            selected_id: "Enterprise"
                        }
                        host := KitHost{}
                    }
                });
                WidgetRef::script_from_value(vm, val)
            });

            win.draw(&mut cx, &mut root, 2.0);

            let sel = root.kit_select(&cx, ids!(region));
            let sel_w = root.widget(&cx, ids!(region));
            let locked_w = root.widget(&cx, ids!(locked_sel));
            let host = root.kit_host(&cx, ids!(host));

            assert!(navigation::is_kit(&cx, &sel_w));
            assert!(!navigation::is_unavailable_kit(&cx, &sel_w));
            assert!(navigation::is_unavailable_kit(&cx, &locked_w));

            let node = inspect_node::<KitSelect>(&cx, &sel_w);
            assert_eq!(node.role, a11y_tree::Role::ComboBox);
            assert_eq!(node.name, "Deployment region");
            assert_eq!(node.value, "US East");
            assert!(node.states.contains(a11y_tree::States::HAS_POPUP));
            assert!(node.states.contains(a11y_tree::States::COLLAPSED));

            // Focus and open with Space.
            sel.focus(&mut cx);
            settle_focus(&mut cx, &root);
            root.handle_event(&mut cx, &key_down(KeyCode::Space, 0.1), &mut Scope::empty());
            win.draw(&mut cx, &mut root, 2.0);

            assert!(sel.is_open(&cx));
            assert!(host.has_open_menu(&cx));
            let open_node = inspect_node::<KitSelect>(&cx, &sel_w);
            assert!(open_node.states.contains(a11y_tree::States::EXPANDED));

            let mut parts = Vec::new();
            root.widget(&cx, ids!(host))
                .borrow::<KitHost>()
                .expect("KitHost")
                .semantics_parts(&cx, &mut parts);
            assert_eq!(parts.len(), 5, "expected 1 ListBox + 4 Option parts");
            assert_eq!(parts[0].2.role, a11y_tree::Role::ListBox);
            assert_eq!(parts[2].2.role, a11y_tree::Role::Option);
            assert_eq!(parts[2].2.value, "gov-west");
            assert!(parts[2].2.states.contains(a11y_tree::States::DISABLED));

            // Clicking the disabled option ("gov-west", index 1) must NOT commit or close.
            let dis_row = host.open_menu_row_rect(1).expect("disabled row rect");
            let dis_center = dis_row.pos + dis_row.size * 0.5;
            let actions = cx.capture_actions(|cx| {
                root.handle_event(cx, &mouse_down(dis_center, 0.2), &mut Scope::empty());
                root.handle_event(cx, &mouse_up(dis_center, 0.22), &mut Scope::empty());
            });
            assert_eq!(sel.changed(&actions), None);
            assert!(
                sel.is_open(&cx),
                "disabled option click must leave menu open"
            );
            assert_eq!(sel.selected_id().as_deref(), Some("us-east"));

            // Programmatically selecting a disabled option is also rejected.
            assert!(!sel.set_selected_id(&mut cx, "gov-west"));
            assert_eq!(sel.selected_id().as_deref(), Some("us-east"));

            // ArrowDown from "us-east" (index 0) must skip disabled "gov-west" (index 1) -> "eu-central" (index 2).
            root.handle_event(
                &mut cx,
                &key_down(KeyCode::ArrowDown, 0.3),
                &mut Scope::empty(),
            );
            win.draw(&mut cx, &mut root, 2.0);
            let actions = cx.capture_actions(|cx| {
                root.handle_event(cx, &key_down(KeyCode::ReturnKey, 0.35), &mut Scope::empty());
            });
            settle_focus(&mut cx, &root);
            win.draw(&mut cx, &mut root, 2.0);
            assert_eq!(sel.changed(&actions).as_deref(), Some("eu-central"));
            assert!(!sel.is_open(&cx));
            assert_eq!(sel.selected_id().as_deref(), Some("eu-central"));
            assert_eq!(sel.selected_label().as_deref(), Some("EU Central"));
            assert_eq!(cx.key_focus(), sel_w.area());

            // Reorder options (reverse + insert a new leading item): selected_id stays "eu-central" with zero echo actions.
            let reorder_actions = cx.capture_actions(|cx| {
                sel.set_options(
                    cx,
                    vec![
                        SelectOption::new("sa-east", "South America"),
                        SelectOption::new("ap-tokyo", "AP Tokyo"),
                        SelectOption::new("eu-central", "EU Central"),
                        SelectOption::disabled("gov-west", "GovCloud (Unsupported)"),
                        SelectOption::new("us-east", "US East"),
                    ],
                );
            });
            win.draw(&mut cx, &mut root, 2.0);
            assert_eq!(sel.changed(&reorder_actions), None);
            assert_eq!(sel.selected_id().as_deref(), Some("eu-central"));
            assert_eq!(sel.selected_label().as_deref(), Some("EU Central"));

            // Re-open, move highlight with ArrowDown, then press Escape: cancels without changing ID and returns focus.
            root.handle_event(&mut cx, &key_down(KeyCode::Space, 0.4), &mut Scope::empty());
            win.draw(&mut cx, &mut root, 2.0);
            assert!(sel.is_open(&cx));
            root.handle_event(
                &mut cx,
                &key_down(KeyCode::ArrowDown, 0.45),
                &mut Scope::empty(),
            );
            let esc_actions = cx.capture_actions(|cx| {
                root.handle_event(cx, &key_down(KeyCode::Escape, 0.5), &mut Scope::empty());
                root.handle_event(cx, &key_up(KeyCode::Escape, 0.52), &mut Scope::empty());
            });
            settle_focus(&mut cx, &root);
            win.draw(&mut cx, &mut root, 2.0);
            assert_eq!(sel.changed(&esc_actions), None);
            assert!(!sel.is_open(&cx));
            assert_eq!(sel.selected_id().as_deref(), Some("eu-central"));
            assert_eq!(cx.key_focus(), sel_w.area());
        });
    }

    #[test]
    fn tooltip_flips_at_edges_shows_on_hover_or_focus_and_hides_when_anchor_disappears() {
        makepad_widgets::test_cx::on_test_cx(|| {
            let mut cx = makepad_widgets::test_cx::checkout_test_cx(register_kit);
            let mut win = HeadlessWindow::new(&mut cx, dvec2(640.0, 480.0));
            let mut root = cx.with_vm(|vm| {
                let val = script_eval!(vm, {
                    use mod.prelude.widgets.*
                    use mod.widgets.*
                    use mod.kit.*
                    View{
                        width: 640 height: 480 flow: Down padding: 2
                        top_tip := KitTooltip{
                            text: "Top edge action"
                            placement: KitTooltipSide.Top
                            top_btn := KitIconButtonOutline{
                                a11y_name: "Pinned top button"
                                draw_icon.svg: mod.kit.icons.search
                            }
                        }
                        View{
                            width: Fill height: 410 flow: Right align: Align{x: 1.0 y: 0.5}
                            right_tip := KitTooltip{
                                text: "Wide right-edge tooltip label"
                                placement: KitTooltipSide.Right
                                right_btn := KitIconButtonOutline{
                                    a11y_name: "Pinned right button"
                                    draw_icon.svg: mod.kit.icons.info
                                }
                            }
                        }
                        bottom_tip := KitTooltip{
                            text: "Bottom edge action"
                            placement: KitTooltipSide.Bottom
                            bottom_btn := KitButtonOutline{
                                text: "Bottom anchor"
                            }
                        }
                        host_primary := KitHost{}
                        host_duplicate := KitHost{}
                    }
                });
                WidgetRef::script_from_value(vm, val)
            });

            win.draw(&mut cx, &mut root, 2.0);

            let host_primary = root.kit_host(&cx, ids!(host_primary));
            let host_duplicate = root.kit_host(&cx, ids!(host_duplicate));
            assert!(
                host_primary.is_active_host(),
                "primary KitHost must own the window pass"
            );
            assert!(
                !host_duplicate.is_active_host(),
                "second KitHost in the same window must be deduplicated"
            );

            // 1. Hover near top edge flips Top -> Bottom without overwriting IconButton a11y_name.
            let top_btn = root.widget(&cx, ids!(top_btn));
            let top_rect = top_btn.area().rect(&cx);
            root.handle_event(
                &mut cx,
                &mouse_move(top_rect.pos + top_rect.size * 0.5, 0.1),
                &mut Scope::empty(),
            );
            win.draw(&mut cx, &mut root, 2.0);

            let (tip_text, bubble_rect, side) = host_primary
                .active_tooltip()
                .expect("hovered top button should show tooltip");
            assert_eq!(tip_text, "Top edge action");
            assert_eq!(
                side,
                TooltipPlacement::Bottom,
                "top-edge tooltip must flip below"
            );
            assert!(bubble_rect.pos.y >= top_rect.pos.y + top_rect.size.y);
            assert_eq!(
                inspect_node::<Button>(&cx, &top_btn).name,
                "Pinned top button",
                "tooltip text must never replace anchor a11y_name"
            );
            assert!(
                host_duplicate.active_tooltip().is_none(),
                "duplicate KitHost must not render a second tooltip layer"
            );

            // Hover near right edge flips Right -> Left and clamps within [4..636].
            let right_btn = root.widget(&cx, ids!(right_btn));
            let right_rect = right_btn.area().rect(&cx);
            root.handle_event(
                &mut cx,
                &mouse_move(right_rect.pos + right_rect.size * 0.5, 0.2),
                &mut Scope::empty(),
            );
            win.draw(&mut cx, &mut root, 2.0);
            let (_, right_bubble, right_side) = host_primary
                .active_tooltip()
                .expect("hovered right button should show tooltip");
            assert_eq!(right_side, TooltipPlacement::Left);
            assert!(right_bubble.pos.x + right_bubble.size.x <= right_rect.pos.x);
            assert!(right_bubble.pos.x >= 4.0);

            // Move pointer away -> tooltip dismisses.
            root.handle_event(
                &mut cx,
                &mouse_move(dvec2(300.0, 240.0), 0.25),
                &mut Scope::empty(),
            );
            win.draw(&mut cx, &mut root, 2.0);
            assert!(host_primary.active_tooltip().is_none());

            // 2. Keyboard focus on bottom-edge anchor reveals tooltip flipped Bottom -> Top.
            let bottom_btn = root.widget(&cx, ids!(bottom_btn));
            let bottom_rect = bottom_btn.area().rect(&cx);
            cx.set_key_focus(bottom_btn.area());
            settle_focus(&mut cx, &root);
            win.draw(&mut cx, &mut root, 2.0);

            let (bot_text, bot_bubble, bot_side) = host_primary
                .active_tooltip()
                .expect("keyboard focus must reveal tooltip");
            assert_eq!(bot_text, "Bottom edge action");
            assert_eq!(
                bot_side,
                TooltipPlacement::Top,
                "bottom-edge tooltip must flip above"
            );
            assert!(bot_bubble.pos.y + bot_bubble.size.y <= bottom_rect.pos.y);

            // 3. Anchor hides/destroys -> tooltip disappears immediately on the next frame.
            bottom_btn.set_visible(&mut cx, false);
            cx.redraw_id += 1;
            win.draw(&mut cx, &mut root, 2.0);
            assert!(
                host_primary.active_tooltip().is_none(),
                "tooltip must vanish when its anchor disappears"
            );
        });
    }

    #[test]
    fn dialog_traps_focus_unwinds_select_menu_before_dialog_on_escape_and_blocks_click_through() {
        makepad_widgets::test_cx::on_test_cx(|| {
            let mut cx = makepad_widgets::test_cx::checkout_test_cx(register_kit);
            let mut win = HeadlessWindow::new(&mut cx, dvec2(640.0, 480.0));
            let mut root = cx.with_vm(|vm| {
                let val = script_eval!(vm, {
                    use mod.prelude.widgets.*
                    use mod.widgets.*
                    use mod.kit.*
                    View{
                        width: 640 height: 480 flow: Overlay
                        under_trap := KitButton{
                            width: Fill height: Fill
                            text: "Underneath trap"
                        }
                        opener := KitButtonOutline{
                            text: "Open settings"
                        }
                        dlg := KitDialog{
                            title: "Rollout settings"
                            description: "Select a region before applying."
                            confirm_text: "Apply"
                            cancel_text: "Cancel"
                            card +: {
                                body +: {
                                    dlg_select := KitSelect{
                                        a11y_name: "Dialog region"
                                        option_ids: ["us-east", "eu-west"]
                                        options: ["US East", "EU West"]
                                        selected_id: "us-east"
                                    }
                                    dlg_disabled := KitButton{
                                        text: "Locked action"
                                        enabled: false
                                    }
                                }
                            }
                        }
                        host := KitHost{}
                    }
                });
                WidgetRef::script_from_value(vm, val)
            });

            win.draw(&mut cx, &mut root, 2.0);

            let under_btn = root.button(&cx, ids!(under_trap));
            let opener_w = root.widget(&cx, ids!(opener));
            let dlg = root.kit_dialog(&cx, ids!(dlg));
            let dlg_w = root.widget(&cx, ids!(dlg));
            let dlg_sel = root.kit_select(&cx, ids!(dlg_select));
            let dlg_sel_w = root.widget(&cx, ids!(dlg_select));

            // While closed, dialog reports States::HIDDEN.
            assert!(!dlg.is_open());
            assert!(inspect_node::<KitDialog>(&cx, &dlg_w)
                .states
                .contains(a11y_tree::States::HIDDEN));

            // Focus opener and open dialog.
            cx.set_key_focus(opener_w.area());
            settle_focus(&mut cx, &root);
            dlg.open(&mut cx);
            cx.redraw_id += 1;
            win.draw(&mut cx, &mut root, 2.0);
            settle_focus(&mut cx, &root);
            win.draw(&mut cx, &mut root, 2.0);

            assert!(dlg.is_open());
            let dlg_node = inspect_node::<KitDialog>(&cx, &dlg_w);
            assert_eq!(dlg_node.role, a11y_tree::Role::Dialog);
            assert!(dlg_node.states.contains(a11y_tree::States::MODAL));
            assert!(!dlg_node.states.contains(a11y_tree::States::HIDDEN));

            // Initial focus moves to the first enabled control inside the dialog (`dlg_select`),
            // and `CxDraw::nav_scope_stops` (with `navigation::on_event` Tab masking) traps
            // Tab strictly inside the modal's enabled controls.
            assert_eq!(cx.key_focus(), dlg_sel_w.area());
            let tab_event = key_down(KeyCode::Tab, 0.05);
            for idx in 0..cx.event_hooks.len() {
                let hook = cx.event_hooks[idx];
                hook(&mut cx, &tab_event);
            }
            let trapped_stops = CxDraw::nav_scope_stops(&mut cx, win.draw_list.id());
            assert!(
                trapped_stops.contains(&dlg_sel_w.area()),
                "modal Tab stops must include inner enabled select"
            );
            assert!(
                !trapped_stops.contains(&opener_w.area())
                    && !trapped_stops.contains(&root.widget(&cx, ids!(under_trap)).area()),
                "modal Tab trap must exclude background page stops"
            );
            assert!(
                !trapped_stops.contains(&root.widget(&cx, ids!(dlg_disabled)).area()),
                "modal Tab stops must mask disabled inner KitButton"
            );
            // Restore masked stops via a non-Tab hook turn.
            let noop = mouse_move(dvec2(0.0, 0.0), 0.06);
            for idx in 0..cx.event_hooks.len() {
                let hook = cx.event_hooks[idx];
                hook(&mut cx, &noop);
            }

            // Open `dlg_select` popup menu inside the open `KitDialog` and verify mouse-clicking
            // an option commits cleanly despite `KitDialog`'s underlying scrim sweep lock!
            let host = root.kit_host(&cx, ids!(host));
            root.handle_event(
                &mut cx,
                &key_down(KeyCode::Space, 0.07),
                &mut Scope::empty(),
            );
            cx.redraw_id += 1;
            win.draw(&mut cx, &mut root, 2.0);
            assert!(dlg_sel.is_open(&cx));
            let eu_row = host.open_menu_row_rect(1).expect("EU West row rect");
            let eu_center = eu_row.pos + eu_row.size * 0.5;
            let pick_actions = cx.capture_actions(|cx| {
                root.handle_event(cx, &mouse_down(eu_center, 0.08), &mut Scope::empty());
                root.handle_event(cx, &mouse_up(eu_center, 0.09), &mut Scope::empty());
            });
            settle_focus(&mut cx, &root);
            cx.redraw_id += 1;
            win.draw(&mut cx, &mut root, 2.0);
            assert_eq!(dlg_sel.changed(&pick_actions).as_deref(), Some("eu-west"));
            assert!(!dlg_sel.is_open(&cx));
            assert!(
                dlg.is_open(),
                "picking an option inside modal Select must keep Dialog open"
            );

            // Re-open `dlg_select` popup menu inside the open `KitDialog` to test Escape unwinding.
            root.handle_event(&mut cx, &key_down(KeyCode::Space, 0.1), &mut Scope::empty());
            cx.redraw_id += 1;
            win.draw(&mut cx, &mut root, 2.0);
            assert!(dlg.is_open());
            assert!(dlg_sel.is_open(&cx));

            // Escape #1: closes ONLY the `KitSelect` menu, keeps `KitDialog` open,
            // and restores focus to `dlg_select` inside `KitDialog`.
            let esc1_actions = cx.capture_actions(|cx| {
                root.handle_event(cx, &key_down(KeyCode::Escape, 0.2), &mut Scope::empty());
                root.handle_event(cx, &key_up(KeyCode::Escape, 0.22), &mut Scope::empty());
            });
            settle_focus(&mut cx, &root);
            cx.redraw_id += 1;
            win.draw(&mut cx, &mut root, 2.0);

            assert!(!dlg_sel.is_open(&cx), "first Escape must close Select menu");
            assert!(dlg.is_open(), "first Escape must NOT close Dialog");
            assert!(!dlg.dismissed(&esc1_actions));
            assert_eq!(cx.key_focus(), dlg_sel_w.area());

            // Escape #2: closes `KitDialog` and restores focus to `opener`.
            let esc2_actions = cx.capture_actions(|cx| {
                root.handle_event(cx, &key_down(KeyCode::Escape, 0.3), &mut Scope::empty());
                root.handle_event(cx, &key_up(KeyCode::Escape, 0.32), &mut Scope::empty());
            });
            settle_focus(&mut cx, &root);
            cx.redraw_id += 1;
            win.draw(&mut cx, &mut root, 2.0);

            assert!(!dlg.is_open(), "second Escape must close Dialog");
            assert!(dlg.dismissed(&esc2_actions));
            assert_eq!(
                cx.key_focus(),
                opener_w.area(),
                "closing Dialog must restore focus to opener button"
            );

            // Re-open Dialog and click backdrop directly over `under_trap` at (24, 24):
            // Dialog must dismiss and `under_trap` must NOT receive any click-through!
            dlg.open(&mut cx);
            cx.redraw_id += 1;
            win.draw(&mut cx, &mut root, 2.0);
            assert!(dlg.is_open());

            let backdrop_pt = dvec2(24.0, 24.0);
            let click_actions = cx.capture_actions(|cx| {
                root.handle_event(cx, &mouse_down(backdrop_pt, 0.4), &mut Scope::empty());
                root.handle_event(cx, &mouse_up(backdrop_pt, 0.42), &mut Scope::empty());
            });
            cx.redraw_id += 1;
            win.draw(&mut cx, &mut root, 2.0);

            assert!(!dlg.is_open(), "backdrop click must dismiss Dialog");
            assert!(dlg.dismissed(&click_actions));
            assert!(
                !under_btn.clicked(&click_actions),
                "backdrop dismissal must never click through to underlying controls"
            );
        });
    }

    #[test]
    fn dialog_with_field_and_stacked_modals_focuses_real_nav_stop_and_unwinds_one_level_per_escape()
    {
        makepad_widgets::test_cx::on_test_cx(|| {
            let mut cx = makepad_widgets::test_cx::checkout_test_cx(register_kit);
            let mut win = HeadlessWindow::new(&mut cx, dvec2(640.0, 480.0));
            let mut root = cx.with_vm(|vm| {
                let val = script_eval!(vm, {
                    use mod.prelude.widgets.*
                    use mod.widgets.*
                    use mod.kit.*
                    View{
                        width: 640 height: 480 flow: Down padding: 16 spacing: 12
                        // Declare both dialogs BEFORE `opener` to exercise declaration-order
                        // independence for opener focus restoration and Escape unwinding.
                        dlg_a := KitDialog{
                            title: "Edit workspace"
                            confirm_text: "Save"
                            cancel_text: "Cancel"
                            card +: {
                                body +: {
                                    sec_div := KitDivider{text: "General"}
                                    ws_field := KitField{
                                        label: "Workspace name"
                                        required: true
                                        placeholder: "Acme Studio"
                                    }
                                    tip_locked := KitTooltip{
                                        text: "Locked action"
                                        locked_btn := KitButton{
                                            text: "Locked"
                                            enabled: false
                                        }
                                    }
                                    open_b := KitButtonOutline{
                                        text: "Discard draft"
                                    }
                                }
                            }
                        }
                        dlg_b := KitDialog{
                            title: "Discard changes?"
                            destructive: true
                            confirm_text: "Discard"
                            cancel_text: "Keep editing"
                        }
                        opener := KitButton{
                            text: "Configure workspace"
                        }
                        host := KitHost{}
                    }
                });
                WidgetRef::script_from_value(vm, val)
            });

            win.draw(&mut cx, &mut root, 2.0);

            let opener_w = root.widget(&cx, ids!(opener));
            let dlg_a = root.kit_dialog(&cx, ids!(dlg_a));
            let dlg_b = root.kit_dialog(&cx, ids!(dlg_b));
            let ws_field = root.kit_field(&cx, ids!(ws_field));
            let open_b_w = root.widget(&cx, ids!(open_b));

            // Focus opener and open `dlg_a` (calling `open` twice to prove idempotence).
            cx.set_key_focus(opener_w.area());
            settle_focus(&mut cx, &root);
            dlg_a.open(&mut cx);
            cx.redraw_id += 1;
            win.draw(&mut cx, &mut root, 2.0);
            settle_focus(&mut cx, &root);
            win.draw(&mut cx, &mut root, 2.0);

            let field_input_area = ws_field.input().area();
            assert_eq!(
                cx.key_focus(),
                field_input_area,
                "initial modal focus must land on KitField's inner TextInput NavStop, never on KitDivider or KitField container"
            );
            // Calling `open` again while already open must not overwrite `opener_focus` with `field_input_area`.
            dlg_a.open(&mut cx);

            // Active IME preedit inside `ws_field` must prevent Escape from closing `dlg_a`.
            let preedit = Event::TextInput(TextInputEvent {
                input: "nihao".to_owned(),
                replace_last: true,
                was_paste: false,
                composition: None,
                full_state_sync: None,
                replace_range: None,
            });
            root.handle_event(&mut cx, &preedit, &mut Scope::empty());
            assert!(ws_field.input().is_composing());
            let ime_esc = cx.capture_actions(|cx| {
                root.handle_event(cx, &key_down(KeyCode::Escape, 0.1), &mut Scope::empty());
                root.handle_event(cx, &key_up(KeyCode::Escape, 0.12), &mut Scope::empty());
            });
            assert!(
                dlg_a.is_open() && !dlg_a.dismissed(&ime_esc),
                "Escape during IME preedit must not dismiss enclosing KitDialog"
            );

            // Finalize composition, focus `open_b`, and open stacked `dlg_b` on top of `dlg_a`.
            root.handle_event(
                &mut cx,
                &key_down(KeyCode::ReturnKey, 0.15),
                &mut Scope::empty(),
            );
            assert!(!ws_field.input().is_composing());
            cx.set_key_focus(open_b_w.area());
            settle_focus(&mut cx, &root);
            dlg_b.open(&mut cx);
            cx.redraw_id += 1;
            win.draw(&mut cx, &mut root, 2.0);
            settle_focus(&mut cx, &root);
            win.draw(&mut cx, &mut root, 2.0);
            assert!(dlg_a.is_open() && dlg_b.is_open());

            // Escape #1: closes ONLY topmost `dlg_b`, keeping `dlg_a` open and restoring `open_b`.
            let esc_top = cx.capture_actions(|cx| {
                root.handle_event(cx, &key_down(KeyCode::Escape, 0.2), &mut Scope::empty());
                root.handle_event(cx, &key_up(KeyCode::Escape, 0.22), &mut Scope::empty());
            });
            settle_focus(&mut cx, &root);
            cx.redraw_id += 1;
            win.draw(&mut cx, &mut root, 2.0);

            assert!(
                !dlg_b.is_open(),
                "topmost dialog must close on first Escape"
            );
            assert!(dlg_b.dismissed(&esc_top));
            assert!(
                dlg_a.is_open() && !dlg_a.dismissed(&esc_top),
                "underlying dialog must remain open when topmost dialog unwinds"
            );
            assert_eq!(cx.key_focus(), open_b_w.area());

            // Escape #2: closes `dlg_a` and restores focus to `opener` despite `dlg_a` preceding `opener`.
            let esc_base = cx.capture_actions(|cx| {
                root.handle_event(cx, &key_down(KeyCode::Escape, 0.3), &mut Scope::empty());
                root.handle_event(cx, &key_up(KeyCode::Escape, 0.32), &mut Scope::empty());
            });
            settle_focus(&mut cx, &root);
            cx.redraw_id += 1;
            win.draw(&mut cx, &mut root, 2.0);

            assert!(!dlg_a.is_open());
            assert!(dlg_a.dismissed(&esc_base));
            assert_eq!(
                cx.key_focus(),
                opener_w.area(),
                "opener focus must restore reliably even when dialog precedes opener in DSL"
            );

            // Hiding an open stacked dialog via `set_visible(false)` must cleanly release its
            // modal lock/stack entry so the underlying dialog still unwinds on Escape!
            dlg_a.open(&mut cx);
            dlg_b.open(&mut cx);
            win.draw(&mut cx, &mut root, 2.0);
            assert!(dlg_a.is_open() && dlg_b.is_open());
            root.widget(&cx, ids!(dlg_b)).set_visible(&mut cx, false);
            win.draw(&mut cx, &mut root, 2.0);
            assert!(!dlg_b.is_open() && dlg_a.is_open());
            root.handle_event(
                &mut cx,
                &key_down(KeyCode::Escape, 0.4),
                &mut Scope::empty(),
            );
            root.handle_event(&mut cx, &key_up(KeyCode::Escape, 0.42), &mut Scope::empty());
            win.draw(&mut cx, &mut root, 2.0);
            assert!(
                !dlg_a.is_open(),
                "underlying dialog must remain Escape-dismissable after stacked dialog hides"
            );
        });
    }

    #[test]
    fn theme_reload_preserves_runtime_flags_and_kit_button_navigation_recognition() {
        makepad_widgets::test_cx::on_test_cx(|| {
            let mut cx = fresh_test_cx();
            let mut win = HeadlessWindow::new(&mut cx, dvec2(640.0, 480.0));
            let build_script = |vm: &mut ScriptVm| {
                script_eval!(vm, {
                    use mod.prelude.widgets.*
                    use mod.widgets.*
                    use mod.kit.*
                    View{
                        width: 640 height: 480 flow: Down spacing: 8 padding: 12
                        btn := KitButton{text: "Save"}
                        ib := KitIconButtonOutline{a11y_name: "Edit" draw_icon.svg: mod.kit.icons.settings}
                        inp := KitTextInput{empty_text: "Token"}
                        fld := KitField{label: "Slug" placeholder: "acme"}
                        cb := KitCheckBox{text: "Audit"}
                        sw := KitSwitch{text: "Backups"}
                        sel := KitSelect{
                            a11y_name: "Region"
                            option_ids: ["us-east", "eu-west"]
                            options: ["US East", "EU West"]
                            selected_id: "us-east"
                        }
                        tip := KitTooltip{
                            text: "Helpful hint"
                            placement: KitTooltipSide.Top
                            tip_btn := KitButtonOutline{text: "Anchor"}
                        }
                        dlg := KitDialog{
                            title: "Confirm"
                            confirm_text: "Apply"
                        }
                        host := KitHost{}
                    }
                })
            };
            let mut root = cx.with_vm(|vm| {
                let val = build_script(vm);
                WidgetRef::script_from_value(vm, val)
            });

            win.draw(&mut cx, &mut root, 2.0);

            // Mutate imperative runtime flags across every v0.1 component.
            root.button(&cx, ids!(btn)).set_enabled(&mut cx, false);
            let inp = root.kit_text_input(&cx, ids!(inp));
            inp.set_text(&mut cx, "sec_01");
            inp.set_invalid(&mut cx, true);
            inp.set_read_only(&mut cx, true);
            inp.set_enabled(&mut cx, false);

            let fld = root.kit_field(&cx, ids!(fld));
            fld.set_text(&mut cx, "bad slug");
            fld.set_required(&mut cx, true);
            fld.set_error(&mut cx, "Lowercase letters and hyphens only.");
            fld.set_enabled(&mut cx, false);

            let cb = root.kit_check_box(&cx, ids!(cb));
            cb.set_state(&mut cx, CheckBoxState::Mixed);
            cb.set_invalid(&mut cx, true);
            cb.set_enabled(&mut cx, false);

            let sw = root.kit_switch(&cx, ids!(sw));
            sw.set_checked(&mut cx, true);
            sw.set_enabled(&mut cx, false);

            let sel = root.kit_select(&cx, ids!(sel));
            assert!(sel.set_selected_id(&mut cx, "eu-west"));
            sel.set_invalid(&mut cx, true);
            sel.set_enabled(&mut cx, false);

            let tip = root.kit_tooltip(&cx, ids!(tip));
            tip.set_placement(&mut cx, TooltipPlacement::Right);

            let dlg = root.kit_dialog(&cx, ids!(dlg));
            dlg.set_destructive(&mut cx, true);
            dlg.set_dismissable(&mut cx, false);

            // Simulate theme switch (`Light` -> `Dark`) + `script_mod` re-registration + `Apply::Rebake`.
            set_base_theme(&mut cx, BaseTheme::Dark);
            cx.with_vm(|vm| {
                vm.with_reload(|vm| {
                    makepad_widgets::script_mod(vm);
                    super::script_mod(vm);
                    let reloaded_val = build_script(vm);
                    root.script_apply(vm, &Apply::Rebake, &mut Scope::empty(), reloaded_val);
                });
            });
            win.draw(&mut cx, &mut root, 2.0);

            // Verify KitButton / KitIconButton prototype recognition AND runtime states survived!
            let btn_w = root.widget(&cx, ids!(btn));
            let ib_w = root.widget(&cx, ids!(ib));
            assert!(navigation::is_kit(&cx, &btn_w));
            assert!(navigation::is_kit(&cx, &ib_w));
            assert!(navigation::is_unavailable_kit(&cx, &btn_w));

            assert_eq!(inp.text(), "sec_01");
            assert!(inp.invalid());
            assert!(inp.is_read_only());
            assert!(!inp.enabled());

            assert_eq!(fld.text(), "bad slug");
            assert!(fld.required());
            assert_eq!(fld.error(), "Lowercase letters and hyphens only.");
            assert!(!fld.enabled());

            assert_eq!(cb.state(), CheckBoxState::Mixed);
            assert!(cb.invalid());
            assert!(!cb.enabled());

            assert!(sw.checked());
            assert!(!sw.enabled());

            assert_eq!(sel.selected_id().as_deref(), Some("eu-west"));
            assert!(sel.invalid());
            assert!(!sel.enabled());

            assert_eq!(tip.placement(), TooltipPlacement::Right);
            assert!(root
                .widget(&cx, ids!(dlg))
                .borrow::<KitDialog>()
                .is_some_and(|d| d.destructive && !d.dismissable));
        });
    }

    #[test]
    fn tall_select_menu_clips_and_scrolls_and_grandfathered_rollback_stays_echo_free() {
        makepad_widgets::test_cx::on_test_cx(|| {
            let mut cx = makepad_widgets::test_cx::checkout_test_cx(register_kit);
            let mut win = HeadlessWindow::new(&mut cx, dvec2(640.0, 260.0));
            let mut root = cx.with_vm(|vm| {
                let val = script_eval!(vm, {
                    use mod.prelude.widgets.*
                    use mod.widgets.*
                    use mod.kit.*
                    View{
                        width: 640 height: 260 flow: Down padding: 16
                        sel := KitSelect{
                            a11y_name: "Zone"
                            selected_id: "legacy-v1"
                        }
                        host := KitHost{}
                    }
                });
                WidgetRef::script_from_value(vm, val)
            });

            let sel = root.kit_select(&cx, ids!(sel));
            let host = root.kit_host(&cx, ids!(host));
            let mut opts = vec![SelectOption::disabled(
                "legacy-v1",
                "Legacy v1 (Deprecated)",
            )];
            for i in 1..20 {
                opts.push(SelectOption::new(
                    format!("zone-{i:02}"),
                    format!("Availability Zone {i:02}"),
                ));
            }
            sel.set_options(&mut cx, opts);
            assert!(sel.restore_selected_id(&mut cx, "legacy-v1"));
            win.draw(&mut cx, &mut root, 2.0);

            assert_eq!(sel.selected_id().as_deref(), Some("legacy-v1"));
            assert_eq!(
                sel.selected_label().as_deref(),
                Some("Legacy v1 (Deprecated)")
            );

            // Open tall menu inside 260px-tall viewport: popup must clamp inside [4..256].
            sel.focus(&mut cx);
            settle_focus(&mut cx, &root);
            root.handle_event(&mut cx, &key_down(KeyCode::Space, 0.1), &mut Scope::empty());
            win.draw(&mut cx, &mut root, 2.0);

            let popup = host.open_menu_rect().expect("open menu rect");
            assert!(
                popup.pos.y >= 4.0 && popup.pos.y + popup.size.y <= 256.5,
                "tall menu overflowed 260px viewport: {popup:?}"
            );
            assert!(host.open_menu_row_rect(1).is_some());
            assert!(
                host.open_menu_row_rect(19).is_none(),
                "off-screen bottom row must not report clickable rect before scrolling"
            );

            // Jump to the last enabled option via `End` -> auto-scroll brings row 19 into view.
            root.handle_event(&mut cx, &key_down(KeyCode::End, 0.15), &mut Scope::empty());
            win.draw(&mut cx, &mut root, 2.0);
            assert!(
                host.open_menu_row_rect(19).is_some(),
                "End key must auto-scroll last option into view"
            );
            assert!(
                host.open_menu_row_rect(0).is_none(),
                "top row must scroll out of clipped viewport"
            );

            let commit_actions = cx.capture_actions(|cx| {
                root.handle_event(cx, &key_down(KeyCode::ReturnKey, 0.2), &mut Scope::empty());
            });
            win.draw(&mut cx, &mut root, 2.0);
            assert_eq!(sel.changed(&commit_actions).as_deref(), Some("zone-19"));

            // Re-open and re-pick the already-selected `"zone-19"` -> no spurious Changed action.
            root.handle_event(
                &mut cx,
                &key_down(KeyCode::Space, 0.25),
                &mut Scope::empty(),
            );
            win.draw(&mut cx, &mut root, 2.0);
            let same_actions = cx.capture_actions(|cx| {
                root.handle_event(cx, &key_down(KeyCode::ReturnKey, 0.3), &mut Scope::empty());
            });
            win.draw(&mut cx, &mut root, 2.0);
            assert_eq!(
                sel.changed(&same_actions),
                None,
                "re-picking the current option must not emit spurious Changed"
            );

            // Normal `set_selected_id` rejects disabled `"legacy-v1"`, while `restore_selected_id`
            // restores the grandfathered business value cleanly with zero echo actions.
            assert!(!sel.set_selected_id(&mut cx, "legacy-v1"));
            assert_eq!(sel.selected_id().as_deref(), Some("zone-19"));
            let rollback_actions = cx.capture_actions(|cx| {
                assert!(sel.restore_selected_id(cx, "legacy-v1"));
            });
            assert_eq!(sel.changed(&rollback_actions), None);
            assert_eq!(sel.selected_id().as_deref(), Some("legacy-v1"));
            assert!(!sel.restore_selected_id(&mut cx, "nonexistent-id"));
        });
    }

    #[test]
    fn long_tooltip_wraps_within_max_width_and_pointer_click_does_not_stick_focus_tooltip() {
        makepad_widgets::test_cx::on_test_cx(|| {
            let mut cx = makepad_widgets::test_cx::checkout_test_cx(register_kit);
            let mut win = HeadlessWindow::new(&mut cx, dvec2(640.0, 320.0));
            let mut root = cx.with_vm(|vm| {
                let val = script_eval!(vm, {
                    use mod.prelude.widgets.*
                    use mod.widgets.*
                    use mod.kit.*
                    View{
                        width: 640 height: 320 flow: Down padding: 48
                        tip := KitTooltip{
                            text: "Enabling cross-region replication synchronizes snapshots across all standby zones（包含长中英文混合提示自动折行验证）。"
                            placement: KitTooltipSide.Bottom
                            sw := KitSwitch{text: "Cross-region replication"}
                        }
                        host := KitHost{}
                    }
                });
                WidgetRef::script_from_value(vm, val)
            });

            win.draw(&mut cx, &mut root, 2.0);
            let sw = root.kit_switch(&cx, ids!(sw));
            let sw_w = root.widget(&cx, ids!(sw));
            let host = root.kit_host(&cx, ids!(host));
            let center = sw_w.area().rect(&cx).pos + dvec2(12.0, 9.0);

            // Hover reveals multi-line wrapped bubble clamped to 260px max width.
            root.handle_event(&mut cx, &mouse_move(center, 0.1), &mut Scope::empty());
            win.draw(&mut cx, &mut root, 2.0);
            let (_, bubble, _) = host.active_tooltip().expect("hovered tooltip");
            assert!(
                bubble.size.x <= 260.5 && bubble.size.y >= 38.0,
                "expected wrapped multi-line tooltip within 260px width, got {bubble:?}"
            );

            // Pointer click toggles switch and promotes focus, then moving pointer away must NOT leave a stuck focus tooltip.
            root.handle_event(&mut cx, &mouse_down(center, 0.2), &mut Scope::empty());
            root.handle_event(&mut cx, &mouse_up(center, 0.22), &mut Scope::empty());
            settle_focus(&mut cx, &root);
            assert!(sw.checked());
            assert_eq!(cx.key_focus(), sw_w.area());

            root.handle_event(
                &mut cx,
                &mouse_move(dvec2(500.0, 260.0), 0.3),
                &mut Scope::empty(),
            );
            cx.redraw_id += 1;
            win.draw(&mut cx, &mut root, 2.0);
            assert!(
                host.active_tooltip().is_none(),
                "pointer click must not leave a stuck focus tooltip after pointer moves away"
            );
        });
    }

    #[test]
    fn tooltip_stays_centered_in_deferred_fill_containers_and_pointer_clicks_respect_focus_visible()
    {
        makepad_widgets::test_cx::on_test_cx(|| {
            let mut cx = makepad_widgets::test_cx::checkout_test_cx(register_kit);
            let mut win = HeadlessWindow::new(&mut cx, dvec2(1200.0, 600.0));
            let mut root = cx.with_vm(|vm| {
                let val = script_eval!(vm, {
                    use mod.prelude.widgets.*
                    use mod.widgets.*
                    use mod.kit.*
                    View{
                        width: 1200 height: 600 flow: Down
                        View{ width: Fill height: 58 }
                        // Deferred `height: Fill` content container drawn AFTER `KitHost`
                        View{
                            width: Fill height: Fill flow: Right
                            View{ width: 236 height: Fill }
                            ScrollYView{
                                width: Fill height: Fill flow: Down
                                align: Align{x: 0.5}
                                padding: Inset{left: 28 right: 28 top: 36 bottom: 36}
                                RoundedView{
                                    width: 704 height: Fit
                                    flow: Right align: Center
                                    padding: Inset{top: 56 bottom: 56 left: 32 right: 32}
                                    spacing: 12
                                    tip := KitTooltip{
                                        text: "Revealed on hover or keyboard focus"
                                        placement: KitTooltipSide.Top
                                        top_btn := KitButtonOutline{ text: "Top" }
                                    }
                                    cb := KitCheckBox{ text: "Terms" }
                                    sw := KitSwitch{ text: "Alerts" }
                                    sel := KitSelect{
                                        width: 160
                                        options: ["Alpha", "Beta"]
                                        selected_id: "Alpha"
                                    }
                                }
                            }
                        }
                        host := KitHost{}
                    }
                });
                WidgetRef::script_from_value(vm, val)
            });

            win.draw(&mut cx, &mut root, 2.0);
            let top_btn = root.widget(&cx, ids!(top_btn));
            let host = root.kit_host(&cx, ids!(host));
            let btn_rect = top_btn.area().rect(&cx);
            assert!(
                btn_rect.pos.x > 450.0,
                "expected centered button x > 450, got {btn_rect:?}"
            );
            let btn_center = btn_rect.pos + btn_rect.size * 0.5;

            // Hover `top_btn` and step across 6 redraw + NextFrame animation frames:
            // tooltip must NEVER jump to the un-aligned left edge (`x ~ 296`).
            root.handle_event(&mut cx, &mouse_move(btn_center, 0.1), &mut Scope::empty());
            for step in 0..6 {
                cx.redraw_id += 1;
                win.draw(&mut cx, &mut root, 2.0);
                let (_, bubble, side) = host
                    .active_tooltip()
                    .expect("tooltip stays visible across hover animation frames");
                assert_eq!(side, TooltipPlacement::Top);
                let tip_center_x = bubble.pos.x + bubble.size.x * 0.5;
                assert!(
                    (tip_center_x - btn_center.x).abs() <= 1.5,
                    "frame {step}: tooltip jumped horizontally ({tip_center_x} vs button {btn_center:?}, bubble={bubble:?})"
                );
                let nf = next_frame_event(&mut cx, step as u64 + 1, 0.12 + step as f64 * 0.02);
                root.handle_event(&mut cx, &nf, &mut Scope::empty());
            }

            // Verify `:focus-visible`: mouse-clicking CheckBox / Switch / Select grabs key focus
            // without turning on their visual `focus_visible` halo, while assistive FOCUS turns it on.
            let cb_w = root.widget(&cx, ids!(cb));
            let cb_center = cb_w.area().rect(&cx).pos + dvec2(8.0, 8.0);
            root.handle_event(&mut cx, &mouse_down(cb_center, 0.5), &mut Scope::empty());
            root.handle_event(&mut cx, &mouse_up(cb_center, 0.52), &mut Scope::empty());
            settle_focus(&mut cx, &root);
            cx.redraw_id += 1;
            win.draw(&mut cx, &mut root, 2.0);
            assert_eq!(cx.key_focus(), cb_w.area());
            assert!(
                !cb_w.borrow::<KitCheckBox>().unwrap().is_focus_visible(),
                "mouse click on KitCheckBox must not enable :focus-visible halo"
            );
        });
    }

    #[test]
    fn text_input_drag_selection_is_subpixel_exact_across_cjk_latin_password_overflow_and_double_click(
    ) {
        fn inp_sm_area_for_lock(cx: &Cx, root: &WidgetRef) -> Area {
            root.widget(cx, ids!(inp_sm)).area()
        }
        makepad_widgets::test_cx::on_test_cx(|| {
            let mut cx = makepad_widgets::test_cx::checkout_test_cx(register_kit);
            let mut win = HeadlessWindow::new(&mut cx, dvec2(720.0, 420.0));
            let mut root = cx.with_vm(|vm| {
                let val = script_eval!(vm, {
                    use mod.prelude.widgets.*
                    use mod.widgets.*
                    use mod.kit.*
                    View{
                        width: 720 height: 420 flow: Down padding: 24 spacing: 12
                        inp_sm := KitTextInputSm{ width: 420 a11y_name: "Small mixed" }
                        inp_md := KitTextInput{ width: 420 a11y_name: "Default mixed" }
                        inp_lg := KitTextInputLg{ width: 420 a11y_name: "Large mixed" }
                        inp_narrow := KitTextInput{ width: 180 a11y_name: "Overflow input" }
                        inp_pw := KitTextInput{ width: 240 is_password: true a11y_name: "Secret" }
                        inp_ro := KitTextInput{ width: 260 is_read_only: true a11y_name: "Readonly ID" }
                    }
                });
                WidgetRef::script_from_value(vm, val)
            });

            let sample = "Makepad组件库English中文多选测试";
            for id in [ids!(inp_sm), ids!(inp_md), ids!(inp_lg)] {
                root.kit_text_input(&cx, id).set_text_reset(&mut cx, sample);
            }
            let long_sample = "这是一段用于测试超长中英文混合输入左右越界自动平滑水平滚动与精准命中的文本1234567890";
            root.kit_text_input(&cx, ids!(inp_narrow))
                .set_text_reset(&mut cx, long_sample);
            root.kit_text_input(&cx, ids!(inp_pw))
                .set_text_reset(&mut cx, "密👨‍👩‍👧‍👦a🔑码");
            root.kit_text_input(&cx, ids!(inp_ro))
                .set_text_reset(&mut cx, "ws_01J9MAKEPADKIT");

            // Draw twice so lazy CJK fallback faces settle into cached layouts.
            win.draw(&mut cx, &mut root, 2.0);
            cx.redraw_id += 1;
            win.draw(&mut cx, &mut root, 2.0);

            // 1. Sub-pixel midpoint accuracy across Small (12.8px), Default (14px), and Large (14px),
            //    including vertical pointer drift (±40px outside the input height during captured drag).
            let chars: Vec<(usize, char)> = sample.char_indices().collect();
            for (idx_in_list, id) in [ids!(inp_sm), ids!(inp_md), ids!(inp_lg)]
                .into_iter()
                .enumerate()
            {
                let inp = root.kit_text_input(&cx, id);
                let inp_w = root.widget(&cx, id);
                inp.focus(&mut cx);
                settle_focus(&mut cx, &root);
                cx.redraw_id += 1;
                win.draw(&mut cx, &mut root, 2.0);

                let node = inspect_node::<KitTextInput>(&cx, &inp_w);
                let gx = &node.text.as_ref().expect("text layout").glyph_x;
                assert_eq!(gx.len(), chars.len() + 1);
                let box_rect = inp_w.area().rect(&cx);
                let cy = box_rect.pos.y + box_rect.size.y * 0.5;
                let base_t = 1.0 + idx_in_list as f64 * 5.0;

                // Press just inside character 0 ('M', 25% of its advance).
                let start_x = gx[0] as f64 + (gx[1] - gx[0]) as f64 * 0.25;
                root.handle_event(
                    &mut cx,
                    &mouse_down(dvec2(start_x, cy), base_t),
                    &mut Scope::empty(),
                );
                assert_eq!(inp.selected_text(), "");

                for ci in 0..chars.len() {
                    let x0 = gx[ci] as f64;
                    let x1 = gx[ci + 1] as f64;
                    let w = x1 - x0;
                    assert!(w > 2.0, "expected positive glyph advance at char {ci}: {w}");
                    let drift_y = if ci % 2 == 0 { cy - 42.0 } else { cy + 42.0 };

                    // 42% across character `ci`: must NOT include character `ci` yet.
                    root.handle_event(
                        &mut cx,
                        &mouse_move(dvec2(x0 + w * 0.42, drift_y), base_t + 0.01 * ci as f64),
                        &mut Scope::empty(),
                    );
                    let expected_before = &sample[..chars[ci].0];
                    assert_eq!(
                        inp.selected_text(),
                        expected_before,
                        "42% midpoint check failed at char #{ci} ({:?})",
                        chars[ci].1
                    );

                    // 58% across character `ci`: MUST include character `ci`.
                    root.handle_event(
                        &mut cx,
                        &mouse_move(
                            dvec2(x0 + w * 0.58, drift_y),
                            base_t + 0.01 * ci as f64 + 0.005,
                        ),
                        &mut Scope::empty(),
                    );
                    let end_byte = chars.get(ci + 1).map_or(sample.len(), |(b, _)| *b);
                    assert_eq!(
                        inp.selected_text(),
                        &sample[..end_byte],
                        "58% midpoint check failed at char #{ci} ({:?})",
                        chars[ci].1
                    );
                }
                root.handle_event(
                    &mut cx,
                    &mouse_up(dvec2(gx[chars.len()] as f64, cy), base_t + 0.5),
                    &mut Scope::empty(),
                );
                assert_eq!(inp.selected_text(), sample);
            }

            // 2. Starting a new drag INSIDE an existing full selection must anchor at the new
            //    MouseDown position ("组件库"), never retaining the stale previous anchor (0),
            //    and sub-character MouseMoves inside the same glyph must schedule 0 redraws.
            let md = root.kit_text_input(&cx, ids!(inp_md));
            let md_w = root.widget(&cx, ids!(inp_md));
            let node = inspect_node::<KitTextInput>(&cx, &md_w);
            let gx = node.text.as_ref().unwrap().glyph_x.clone();
            let cy = md_w.area().rect(&cx).pos.y + 16.0;

            // Char #7 is '组', char #10 is 'E' -> dragging from left of '组' to right of '库' selects "组件库".
            let zu_left = gx[7] as f64 + (gx[8] - gx[7]) as f64 * 0.2;
            let ku_right = gx[9] as f64 + (gx[10] - gx[9]) as f64 * 0.8;
            root.handle_event(
                &mut cx,
                &mouse_down(dvec2(zu_left, cy), 20.0),
                &mut Scope::empty(),
            );
            cx.redraw_id += 1;
            win.draw(&mut cx, &mut root, 2.0);
            cx.new_draw_event = DrawEvent::default();
            assert!(!cx.new_draw_event.will_redraw());
            // Five sub-character MouseMoves inside the left half of '组' must schedule 0 redraws.
            for step in 1..=5 {
                let sub_x = gx[7] as f64 + (gx[8] - gx[7]) as f64 * (0.15 + 0.05 * step as f64);
                root.handle_event(
                    &mut cx,
                    &mouse_move(dvec2(sub_x, cy), 20.01 * step as f64),
                    &mut Scope::empty(),
                );
                assert!(
                    !cx.new_draw_event.will_redraw(),
                    "sub-character MouseMove #{step} inside '组' scheduled a redundant redraw"
                );
            }
            root.handle_event(
                &mut cx,
                &mouse_move(dvec2(ku_right, cy), 20.15),
                &mut Scope::empty(),
            );
            assert!(
                cx.new_draw_event.will_redraw(),
                "crossing glyph midpoints must schedule a redraw"
            );
            root.handle_event(
                &mut cx,
                &mouse_up(dvec2(ku_right, cy), 20.2),
                &mut Scope::empty(),
            );
            assert_eq!(
                md.selected_text(),
                "组件库",
                "re-dragging inside an existing selection kept stale anchor"
            );

            // 3. Shift+Click extends from the existing anchor ("组件库" -> "组件库English"), AND
            //    Shift+Click INSIDE the active selection shortens it ("组件") without MouseUp wiping it.
            let h_right = gx[16] as f64 + (gx[17] - gx[16]) as f64 * 0.8;
            let shift_down = Event::MouseDown(MouseDownEvent {
                abs: dvec2(h_right, cy),
                button: MouseButton::PRIMARY,
                window_id: WindowId(0, 1),
                modifiers: KeyModifiers {
                    shift: true,
                    ..Default::default()
                },
                handled: Cell::new(Area::Empty),
                time: 21.0,
            });
            root.handle_event(&mut cx, &shift_down, &mut Scope::empty());
            root.handle_event(
                &mut cx,
                &mouse_up(dvec2(h_right, cy), 21.05),
                &mut Scope::empty(),
            );
            assert_eq!(md.selected_text(), "组件库English");

            let jian_right = gx[8] as f64 + (gx[9] - gx[8]) as f64 * 0.8;
            let shift_shorten = Event::MouseDown(MouseDownEvent {
                abs: dvec2(jian_right, cy),
                button: MouseButton::PRIMARY,
                window_id: WindowId(0, 1),
                modifiers: KeyModifiers {
                    shift: true,
                    ..Default::default()
                },
                handled: Cell::new(Area::Empty),
                time: 22.0,
            });
            root.handle_event(&mut cx, &shift_shorten, &mut Scope::empty());
            root.handle_event(
                &mut cx,
                &mouse_up(dvec2(jian_right, cy), 22.04),
                &mut Scope::empty(),
            );
            assert_eq!(
                md.selected_text(),
                "组件",
                "Shift+Click inside an active selection must shorten it without MouseUp collapsing it"
            );

            // 4. Double-click on "English" selects "English", dragging LEFT onto '组' keeps
            //    "English" anchored ("组件库English"), and dragging RIGHT onto '文' yields "English中文".
            let eng_mid = (gx[12] as f64 + gx[13] as f64) * 0.5;
            root.handle_event(
                &mut cx,
                &mouse_down(dvec2(eng_mid, cy), 25.0),
                &mut Scope::empty(),
            );
            root.handle_event(
                &mut cx,
                &mouse_up(dvec2(eng_mid, cy), 25.04),
                &mut Scope::empty(),
            );
            root.handle_event(
                &mut cx,
                &mouse_down(dvec2(eng_mid, cy), 25.12),
                &mut Scope::empty(),
            );
            assert_eq!(md.selected_text(), "English");

            let zu_mid = (gx[7] as f64 + gx[8] as f64) * 0.5;
            root.handle_event(
                &mut cx,
                &mouse_move(dvec2(zu_mid, cy), 25.18),
                &mut Scope::empty(),
            );
            assert_eq!(
                md.selected_text(),
                "组件库English",
                "double-click + drag left must retain the initially double-clicked word"
            );

            let wen_mid = (gx[18] as f64 + gx[19] as f64) * 0.5;
            root.handle_event(
                &mut cx,
                &mouse_move(dvec2(wen_mid, cy), 25.24),
                &mut Scope::empty(),
            );
            assert_eq!(md.selected_text(), "English中文");
            root.handle_event(
                &mut cx,
                &mouse_up(dvec2(wen_mid, cy), 25.30),
                &mut Scope::empty(),
            );

            // 5. Overflowing narrow input: holding dragged pointer past right edge auto-scrolls
            //    smoothly across NextFrame ticks all the way to the end of 47-char CJK+Latin text.
            let narrow = root.kit_text_input(&cx, ids!(inp_narrow));
            let narrow_w = root.widget(&cx, ids!(inp_narrow));
            let nr = narrow_w.area().rect(&cx);
            let ncy = nr.pos.y + nr.size.y * 0.5;
            root.handle_event(
                &mut cx,
                &mouse_down(dvec2(nr.pos.x + 12.0, ncy), 30.0),
                &mut Scope::empty(),
            );
            root.handle_event(
                &mut cx,
                &mouse_move(dvec2(nr.pos.x + nr.size.x + 28.0, ncy), 30.05),
                &mut Scope::empty(),
            );
            for frame in 0..80 {
                cx.redraw_id += 1;
                win.draw(&mut cx, &mut root, 2.0);
                let nf = next_frame_event(&mut cx, frame + 100, 30.1 + frame as f64 * 0.016);
                root.handle_event(&mut cx, &nf, &mut Scope::empty());
                if narrow.selected_text() == long_sample {
                    break;
                }
            }
            root.handle_event(
                &mut cx,
                &mouse_up(dvec2(nr.pos.x + nr.size.x + 28.0, ncy), 32.0),
                &mut Scope::empty(),
            );
            assert_eq!(
                narrow.selected_text(),
                long_sample,
                "holding drag past right edge must smoothly auto-scroll to end of overflowing CJK text"
            );

            // Now scrolled all the way to the right (`scroll_x == max`): dragging from the right
            // end past `inner_left` must smoothly auto-scroll LEFTWARD all the way back to index 0!
            cx.redraw_id += 1;
            win.draw(&mut cx, &mut root, 2.0);
            root.handle_event(
                &mut cx,
                &mouse_down(dvec2(nr.pos.x + nr.size.x - 12.0, ncy), 33.0),
                &mut Scope::empty(),
            );
            root.handle_event(
                &mut cx,
                &mouse_move(dvec2(nr.pos.x - 28.0, ncy), 33.05),
                &mut Scope::empty(),
            );
            for frame in 0..80 {
                cx.redraw_id += 1;
                win.draw(&mut cx, &mut root, 2.0);
                let nf = next_frame_event(&mut cx, frame + 200, 33.1 + frame as f64 * 0.016);
                root.handle_event(&mut cx, &nf, &mut Scope::empty());
                if narrow.selected_text() == long_sample {
                    break;
                }
            }
            root.handle_event(
                &mut cx,
                &mouse_up(dvec2(nr.pos.x - 28.0, ncy), 35.0),
                &mut Scope::empty(),
            );
            assert_eq!(
                narrow.selected_text(),
                long_sample,
                "holding drag past left edge must smoothly auto-scroll back to start of overflowing CJK text"
            );

            // 6. Password mode maps bullet glyph midpoints to multi-codepoint ZWJ grapheme clusters,
            //    double-click masks the full password without leaking word boundaries,
            //    Read-only mode allows pointer drag selection, and assistive REPLACE_TEXT syncs `text()`.
            let pw = root.kit_text_input(&cx, ids!(inp_pw));
            let pw_w = root.widget(&cx, ids!(inp_pw));
            pw.focus(&mut cx);
            settle_focus(&mut cx, &root);
            cx.redraw_id += 1;
            win.draw(&mut cx, &mut root, 2.0);
            let pw_node = inspect_node::<KitTextInput>(&cx, &pw_w);
            let pw_gx = &pw_node.text.as_ref().unwrap().glyph_x;
            assert_eq!(pw_gx.len(), 6);
            let pw_cy = pw_w.area().rect(&cx).pos.y + 16.0;
            root.handle_event(
                &mut cx,
                &mouse_down(dvec2(pw_gx[1] as f64 + 1.0, pw_cy), 40.0),
                &mut Scope::empty(),
            );
            root.handle_event(
                &mut cx,
                &mouse_move(dvec2(pw_gx[4] as f64 - 0.5, pw_cy), 40.05),
                &mut Scope::empty(),
            );
            root.handle_event(
                &mut cx,
                &mouse_up(dvec2(pw_gx[4] as f64 - 0.5, pw_cy), 40.1),
                &mut Scope::empty(),
            );
            assert_eq!(pw.selected_text(), "👨‍👩‍👧‍👦a🔑");

            // Double-click on a passphrase password selects the entire masked field without leaking spaces.
            pw.set_text_reset(&mut cx, "密 码 pass");
            cx.redraw_id += 1;
            win.draw(&mut cx, &mut root, 2.0);
            let pw_mid = pw_gx[1] as f64 + 2.0;
            root.handle_event(
                &mut cx,
                &mouse_down(dvec2(pw_mid, pw_cy), 41.0),
                &mut Scope::empty(),
            );
            root.handle_event(
                &mut cx,
                &mouse_up(dvec2(pw_mid, pw_cy), 41.03),
                &mut Scope::empty(),
            );
            root.handle_event(
                &mut cx,
                &mouse_down(dvec2(pw_mid, pw_cy), 41.10),
                &mut Scope::empty(),
            );
            root.handle_event(
                &mut cx,
                &mouse_up(dvec2(pw_mid, pw_cy), 41.14),
                &mut Scope::empty(),
            );
            assert_eq!(pw.selected_text(), "密 码 pass");

            let ro = root.kit_text_input(&cx, ids!(inp_ro));
            let ro_w = root.widget(&cx, ids!(inp_ro));
            ro.focus(&mut cx);
            settle_focus(&mut cx, &root);
            cx.redraw_id += 1;
            win.draw(&mut cx, &mut root, 2.0);
            let ro_node = inspect_node::<KitTextInput>(&cx, &ro_w);
            let ro_gx = &ro_node.text.as_ref().unwrap().glyph_x;
            let ro_cy = ro_w.area().rect(&cx).pos.y + 16.0;
            root.handle_event(
                &mut cx,
                &mouse_down(dvec2(ro_gx[3] as f64 + 1.0, ro_cy), 45.0),
                &mut Scope::empty(),
            );
            root.handle_event(
                &mut cx,
                &mouse_move(dvec2(ro_gx[7] as f64 - 0.5, ro_cy), 45.05),
                &mut Scope::empty(),
            );
            root.handle_event(
                &mut cx,
                &mouse_up(dvec2(ro_gx[7] as f64 - 0.5, ro_cy), 45.1),
                &mut Scope::empty(),
            );
            assert_eq!(ro.selected_text(), "01J9");

            // 7. Clicking an overlapping sweep-locked popup/scrim above `inp_ro` must NOT collapse
            //    `inp_ro`'s active selection ("01J9").
            let lock_area = inp_sm_area_for_lock(&cx, &root);
            cx.sweep_lock(lock_area);
            root.handle_event(
                &mut cx,
                &mouse_down(dvec2(ro_gx[4] as f64 + 1.0, ro_cy), 46.0),
                &mut Scope::empty(),
            );
            root.handle_event(
                &mut cx,
                &mouse_up(dvec2(ro_gx[4] as f64 + 1.0, ro_cy), 46.05),
                &mut Scope::empty(),
            );
            cx.sweep_unlock(lock_area);
            assert_eq!(
                ro.selected_text(),
                "01J9",
                "sweep-locked popup click over input must preserve existing selection"
            );

            // Assistive REPLACE_TEXT (Web a11y.js edit action) updates KitTextInput::text() cleanly.
            let replace_req = a11y_tree::ActionRequest {
                req: 1,
                node: a11y_tree::NodeId::NONE,
                action: a11y_tree::Actions::REPLACE_TEXT,
                arg: a11y_tree::ActionArg::Replace(0, 7, "Rust".into()),
            };
            let res = md_w.borrow_mut::<KitTextInput>().unwrap().handle_action(
                &mut cx,
                &replace_req,
                &mut Scope::empty(),
            );
            assert_eq!(res, a11y_tree::ActionResult::Handled);
            assert_eq!(md.text(), "Rust组件库English中文多选测试");
        });
    }

    #[cfg(feature = "forms")]
    #[test]
    fn text_area_ime_newline_shortcut_multiline_drag_autoscroll_and_theme_reload() {
        makepad_widgets::test_cx::on_test_cx(|| {
            let mut cx = fresh_test_cx();
            let mut win = HeadlessWindow::new(&mut cx, dvec2(520.0, 480.0));
            let build_ta_script = |vm: &mut ScriptVm| {
                script_eval!(vm, {
                    use mod.prelude.widgets.*
                    use mod.widgets.*
                    use mod.kit.*
                    View{
                        width: 480 height: 440 flow: Down spacing: 12 padding: 16
                        before_btn := KitButton{ text: "Before" }
                        ta_main := KitTextArea{
                            width: 320
                            a11y_name: "Project description"
                            empty_text: "Describe rollout scope..."
                        }
                        ta_ro := KitTextArea{
                            width: 320
                            a11y_name: "Audit notes"
                            is_read_only: true
                            text: "只读首行\nRead-only line 2"
                        }
                        ta_dis := KitTextArea{
                            width: 320
                            a11y_name: "Locked notes"
                            enabled: false
                            text: "Disabled notes"
                        }
                        after_btn := KitButton{ text: "After" }
                    }
                })
            };
            let mut root = cx.with_vm(|vm| {
                let val = build_ta_script(vm);
                WidgetRef::script_from_value(vm, val)
            });

            win.draw(&mut cx, &mut root, 2.0);

            let ta = root.kit_text_area(&cx, ids!(ta_main));
            let ta_w = root.widget(&cx, ids!(ta_main));
            let ro = root.kit_text_area(&cx, ids!(ta_ro));
            let ro_w = root.widget(&cx, ids!(ta_ro));
            let dis_w = root.widget(&cx, ids!(ta_dis));

            // 1. Semantics & geometry: min-h-16 (>= 64px, default 84px), Role::TextArea, MULTILINE, nav filter.
            let ta_rect = ta_w.area().rect(&cx);
            assert!(
                ta_rect.size.y >= 64.0,
                "expected >= 64px height, got {}",
                ta_rect.size.y
            );
            let ta_node = inspect_node::<KitTextArea>(&cx, &ta_w);
            assert_eq!(ta_node.role, a11y_tree::Role::TextArea);
            assert_eq!(ta_node.name, "Project description");
            assert!(ta_node.states.contains(a11y_tree::States::MULTILINE));
            assert!(ta_node.states.contains(a11y_tree::States::EDITABLE));
            assert!(navigation::is_kit(&cx, &ta_w));
            assert!(!navigation::is_unavailable_kit(&cx, &ta_w));

            let ro_node = inspect_node::<KitTextArea>(&cx, &ro_w);
            assert_eq!(ro_node.role, a11y_tree::Role::TextArea);
            assert!(ro_node.states.contains(a11y_tree::States::READ_ONLY));
            assert!(!ro_node.states.contains(a11y_tree::States::EDITABLE));

            let dis_node = inspect_node::<KitTextArea>(&cx, &dis_w);
            assert!(dis_node.states.contains(a11y_tree::States::DISABLED));
            assert!(dis_node.actions.is_empty());
            assert!(navigation::is_unavailable_kit(&cx, &dis_w));

            // 2. Active IME preedit: Enter and Cmd/Ctrl+Enter finalize composition with 0 newlines & 0 submits.
            ta.focus(&mut cx);
            settle_focus(&mut cx, &root);
            cx.redraw_id += 1;
            win.draw(&mut cx, &mut root, 2.0);

            let primary_mods = KeyModifiers {
                shift: false,
                control: !cfg!(target_vendor = "apple"),
                alt: false,
                logo: cfg!(target_vendor = "apple"),
            };
            let preedit = Event::TextInput(TextInputEvent {
                input: "甲乙".to_owned(),
                replace_last: true,
                was_paste: false,
                composition: None,
                full_state_sync: None,
                replace_range: None,
            });
            let _ = cx.capture_actions(|cx| {
                root.handle_event(cx, &preedit, &mut Scope::empty());
            });
            assert!(ta.is_composing());
            // Conflicting external write during active composition is deferred without clobbering preedit.
            assert_eq!(
                ta.sync_external_text(&mut cx, "外部覆盖"),
                Err(makepad_widgets::text_input::ReplaceRangeError::Composing)
            );
            assert_eq!(ta.text(), "甲乙");

            let shortcut_enter = Event::KeyDown(KeyEvent {
                key_code: KeyCode::ReturnKey,
                is_repeat: false,
                modifiers: primary_mods,
                time: 0.1,
            });
            let ime_actions = cx.capture_actions(|cx| {
                root.handle_event(cx, &shortcut_enter, &mut Scope::empty());
            });
            assert!(!ta.is_composing());
            assert_eq!(
                ta.submitted(&ime_actions),
                None,
                "IME Enter must not submit"
            );
            assert_eq!(ta.text(), "甲乙", "IME Enter must not insert newline");

            // 2b. OS sequence where IME commits candidate (`replace_last: false`) first and dispatches
            //     trailing `ReturnKey` in the same `redraw_id` frame: must also produce 0 newlines & 0 submits.
            ta.set_text_reset(&mut cx, "");
            let preedit2 = Event::TextInput(TextInputEvent {
                input: "nihao".to_owned(),
                replace_last: true,
                was_paste: false,
                composition: None,
                full_state_sync: None,
                replace_range: None,
            });
            let commit2 = Event::TextInput(TextInputEvent {
                input: "甲乙".to_owned(),
                replace_last: false,
                was_paste: false,
                composition: None,
                full_state_sync: None,
                replace_range: None,
            });
            let _ = cx.capture_actions(|cx| {
                root.handle_event(cx, &preedit2, &mut Scope::empty());
                root.handle_event(cx, &commit2, &mut Scope::empty());
            });
            assert!(!ta.is_composing());
            let plain_enter = Event::KeyDown(KeyEvent {
                key_code: KeyCode::ReturnKey,
                is_repeat: false,
                modifiers: KeyModifiers::default(),
                time: 0.11,
            });
            let same_frame_actions = cx.capture_actions(|cx| {
                root.handle_event(cx, &plain_enter, &mut Scope::empty());
            });
            assert_eq!(ta.submitted(&same_frame_actions), None);
            assert_eq!(ta.changed(&same_frame_actions), None);
            assert_eq!(ta.text(), "甲乙");

            // 3. Plain Enter between "甲" and "乙" on next frame inserts exactly one '\n' with 0 submits.
            cx.redraw_id += 1;
            let between_byte = "甲".len();
            ta.set_selection(
                &mut cx,
                Selection {
                    anchor: Cursor {
                        index: between_byte,
                        prefer_next_row: false,
                    },
                    cursor: Cursor {
                        index: between_byte,
                        prefer_next_row: false,
                    },
                },
            );
            let nl_actions = cx.capture_actions(|cx| {
                root.handle_event(cx, &plain_enter, &mut Scope::empty());
            });
            assert_eq!(ta.changed(&nl_actions).as_deref(), Some("甲\n乙"));
            assert_eq!(ta.submitted(&nl_actions), None);
            assert_eq!(ta.text(), "甲\n乙");

            // 4. Explicit Cmd/Ctrl+Enter submits once, suppresses key-repeat, and respects `submit_on_shortcut = false`.
            let sub_actions = cx.capture_actions(|cx| {
                root.handle_event(cx, &shortcut_enter, &mut Scope::empty());
            });
            assert_eq!(
                ta.submitted(&sub_actions).map(|(t, _)| t).as_deref(),
                Some("甲\n乙")
            );
            assert_eq!(ta.changed(&sub_actions), None);
            assert_eq!(ta.text(), "甲\n乙");

            let repeat_shortcut = Event::KeyDown(KeyEvent {
                key_code: KeyCode::ReturnKey,
                is_repeat: true,
                modifiers: primary_mods,
                time: 0.2,
            });
            let rep_actions = cx.capture_actions(|cx| {
                root.handle_event(cx, &repeat_shortcut, &mut Scope::empty());
            });
            assert_eq!(
                ta.submitted(&rep_actions),
                None,
                "held key-repeat must not submit twice"
            );
            assert_eq!(ta.text(), "甲\n乙");

            ta.set_submit_on_shortcut(false);
            let disabled_sub_actions = cx.capture_actions(|cx| {
                root.handle_event(cx, &shortcut_enter, &mut Scope::empty());
            });
            assert_eq!(ta.submitted(&disabled_sub_actions), None);
            assert_eq!(ta.text(), "甲\n乙");
            ta.set_submit_on_shortcut(true);

            // 5. Read-only allows selection without editing or submitting.
            ro.focus(&mut cx);
            settle_focus(&mut cx, &root);
            let ro_actions = cx.capture_actions(|cx| {
                root.handle_event(cx, &plain_enter, &mut Scope::empty());
                root.handle_event(cx, &shortcut_enter, &mut Scope::empty());
            });
            assert_eq!(ro.changed(&ro_actions), None);
            assert_eq!(ro.submitted(&ro_actions), None);
            assert_eq!(ro.text(), "只读首行\nRead-only line 2");

            // 6. Multi-line CJK + ZWJ Emoji + trailing empty line upward drag & vertical edge auto-scroll.
            let sample = "首行👩‍💻测试\n次行 English\n第3行说明\n第4行内容\n第5行结尾\n";
            ta.set_text_reset(&mut cx, sample);
            ta.focus(&mut cx);
            settle_focus(&mut cx, &root);
            // Scroll cursor to the trailing empty 6th line first so bottom rows are visible.
            ta.set_selection(
                &mut cx,
                Selection {
                    anchor: Cursor {
                        index: sample.len(),
                        prefer_next_row: false,
                    },
                    cursor: Cursor {
                        index: sample.len(),
                        prefer_next_row: false,
                    },
                },
            );
            cx.redraw_id += 1;
            win.draw(&mut cx, &mut root, 2.0);

            let node_after = inspect_node::<KitTextArea>(&cx, &ta_w);
            let lines = &node_after.text.as_ref().unwrap().lines;
            assert_eq!(
                lines.len(),
                6,
                "expected 6 rows including trailing empty line"
            );
            let last_line = lines.last().unwrap();
            let start_pt = dvec2(
                last_line.rect.x as f64 + 4.0,
                (last_line.rect.y + last_line.rect.h * 0.5) as f64,
            );
            let box_rect = ta_w.area().rect(&cx);
            let above_top = dvec2(box_rect.pos.x + 12.0, box_rect.pos.y - 28.0);

            root.handle_event(&mut cx, &mouse_down(start_pt, 10.0), &mut Scope::empty());
            assert_eq!(ta.selection().anchor.index, sample.len());

            root.handle_event(&mut cx, &mouse_move(above_top, 10.05), &mut Scope::empty());
            for step in 0..32 {
                cx.redraw_id += 1;
                win.draw(&mut cx, &mut root, 2.0);
                let ev = next_frame_event(&mut cx, step + 1, 10.1 + step as f64 * 0.016);
                root.handle_event(&mut cx, &ev, &mut Scope::empty());
                if ta.selected_text() == sample {
                    break;
                }
            }
            root.handle_event(&mut cx, &mouse_up(above_top, 10.6), &mut Scope::empty());
            assert_eq!(
                (ta.selection().anchor.index, ta.selection().cursor.index),
                (sample.len(), 0),
                "upward drag from trailing empty line past top edge must select whole text cleanly"
            );
            assert_eq!(ta.selected_text(), sample);

            // Verify MouseUp stopped auto-scroll and left zero residual drag selection state.
            ta.set_selection(
                &mut cx,
                Selection {
                    anchor: Cursor {
                        index: 0,
                        prefer_next_row: false,
                    },
                    cursor: Cursor {
                        index: "首行".len(),
                        prefer_next_row: false,
                    },
                },
            );
            cx.redraw_id += 1;
            win.draw(&mut cx, &mut root, 2.0);
            let post_up_nf = next_frame_event(&mut cx, 99, 11.0);
            root.handle_event(&mut cx, &post_up_nf, &mut Scope::empty());
            root.handle_event(&mut cx, &mouse_move(above_top, 11.05), &mut Scope::empty());
            assert_eq!(
                ta.selected_text(),
                "首行",
                "MouseUp must stop vertical auto-scroll and residual mouse drag"
            );

            // 7. External normalization + twice theme reload preserves selection, undo, and flags with 0 echoes.
            ta.set_text_reset(&mut cx, "");
            for piece in ["第一段👩‍💻", "\n第二段 draft"] {
                let ev = Event::TextInput(TextInputEvent {
                    input: (*piece).to_owned(),
                    replace_last: false,
                    was_paste: true,
                    composition: None,
                    full_state_sync: None,
                    replace_range: None,
                });
                let _ = cx.capture_actions(|cx| {
                    root.handle_event(cx, &ev, &mut Scope::empty());
                });
            }
            let zjw_end = "第一段👩‍💻".len();
            ta.set_selection(
                &mut cx,
                Selection {
                    anchor: Cursor {
                        index: 0,
                        prefer_next_row: false,
                    },
                    cursor: Cursor {
                        index: zjw_end,
                        prefer_next_row: false,
                    },
                },
            );
            ta.set_invalid(&mut cx, true);
            ta.set_min_rows(&mut cx, 4);

            let norm_actions = cx.capture_actions(|cx| {
                ta.sync_external_text(cx, "第一段👩‍💻\n第二段 READY")
                    .expect("echo-free sync");
            });
            assert_eq!(ta.changed(&norm_actions), None);
            assert_eq!(ta.selected_text(), "第一段👩‍💻");

            for theme in [BaseTheme::Dark, BaseTheme::Light] {
                set_base_theme(&mut cx, theme);
                cx.with_vm(|vm| {
                    vm.with_reload(|vm| {
                        makepad_widgets::script_mod(vm);
                        super::script_mod(vm);
                        let reloaded_val = build_ta_script(vm);
                        root.script_apply(vm, &Apply::Rebake, &mut Scope::empty(), reloaded_val);
                    });
                });
                cx.redraw_id += 1;
                win.draw(&mut cx, &mut root, 2.0);
            }
            assert!(ta.invalid());
            assert_eq!(ta.min_rows(), 4);
            assert_eq!(ta.selected_text(), "第一段👩‍💻");
            assert!(ta.undo(&mut cx));
            assert_eq!(ta.text(), "第一段👩‍💻\n第二段 draft");
        });
    }

    #[cfg(feature = "forms")]
    #[test]
    fn password_input_preserves_selection_and_focus_without_leaking_and_search_input_gates_ime() {
        makepad_widgets::test_cx::on_test_cx(|| {
            let mut cx = fresh_test_cx();
            let mut win = HeadlessWindow::new(&mut cx, dvec2(560.0, 480.0));
            let build_pw_srch_script = |vm: &mut ScriptVm| {
                script_eval!(vm, {
                    use mod.prelude.widgets.*
                    use mod.widgets.*
                    use mod.kit.*
                    View{
                        width: 520 height: 440 flow: Down spacing: 12 padding: 16
                        pw := KitPasswordInput{
                            width: 320
                            a11y_name: "API token"
                            empty_text: "Enter token"
                        }
                        srch := KitSearchInput{
                            width: 320
                            a11y_name: "Search members"
                            empty_text: "Search owners..."
                        }
                        outside_btn := KitButton{ text: "Outside" }
                        dlg := KitDialog{
                            title: "Quick search"
                            description: "IME Escape unwinds preedit -> clear -> dialog."
                            confirm_text: "Done"
                            cancel_text: "Close"
                            card +: {
                                body +: {
                                    dlg_srch := KitSearchInput{
                                        width: Fill
                                        a11y_name: "Modal search"
                                    }
                                }
                            }
                        }
                        host := KitHost{}
                    }
                })
            };
            let mut root = cx.with_vm(|vm| {
                let val = build_pw_srch_script(vm);
                WidgetRef::script_from_value(vm, val)
            });

            win.draw(&mut cx, &mut root, 2.0);

            // --- Part 1: K-014 KitPasswordInput ---
            let pw = root.kit_password_input(&cx, ids!(pw));
            let pw_in_w = root.widget(&cx, ids!(pw.input));
            assert_eq!(pw.redacted_summary(), "empty");
            assert!(!pw.is_revealed());

            // Seed synthetic sample with CJK + space + multi-codepoint ZWJ Emoji.
            let sample = "口 令👩‍💻01";
            let echo = cx.capture_actions(|cx| {
                pw.set_text_reset(cx, sample);
            });
            assert_eq!(pw.changed(&echo), None);
            assert_eq!(pw.redacted_summary(), "••••••••");
            cx.redraw_id += 1;
            win.draw(&mut cx, &mut root, 2.0);

            // Verify masked semantics expose Role::PasswordField + bullets ONLY (zero plaintext).
            let masked_node = inspect_node::<KitTextInput>(&cx, &pw_in_w);
            assert_eq!(masked_node.role, a11y_tree::Role::PasswordField);
            assert_eq!(masked_node.name, "API token");
            assert!(masked_node.states.contains(a11y_tree::States::PROTECTED));
            assert!(!masked_node.value.contains('口') && !masked_node.value.contains("01"));
            assert!(masked_node.value.chars().all(|c| c == '•'));

            // Double-click on masked bullets selects entire field without leaking space boundaries.
            pw.focus(&mut cx);
            settle_focus(&mut cx, &root);
            cx.redraw_id += 1;
            win.draw(&mut cx, &mut root, 2.0);
            let masked_node = inspect_node::<KitTextInput>(&cx, &pw_in_w);
            let gx = &masked_node.text.as_ref().unwrap().glyph_x;
            let cy = pw_in_w.area().rect(&cx).pos.y + 16.0;
            let pt = dvec2(gx[1] as f64 + 1.5, cy);
            root.handle_event(&mut cx, &mouse_down(pt, 1.0), &mut Scope::empty());
            root.handle_event(&mut cx, &mouse_up(pt, 1.03), &mut Scope::empty());
            root.handle_event(&mut cx, &mouse_down(pt, 1.10), &mut Scope::empty());
            root.handle_event(&mut cx, &mouse_up(pt, 1.13), &mut Scope::empty());
            assert_eq!(pw.selected_text(), sample);

            // Select just the ZWJ Emoji "👩‍💻" while masked, then click Show password button.
            let emoji_start = "口 令".len();
            let emoji_end = "口 令👩‍💻".len();
            pw.set_selection(
                &mut cx,
                Selection {
                    anchor: Cursor {
                        index: emoji_start,
                        prefer_next_row: false,
                    },
                    cursor: Cursor {
                        index: emoji_end,
                        prefer_next_row: false,
                    },
                },
            );
            assert_eq!(pw.selected_text(), "👩‍💻");

            let pw_rect = root.widget(&cx, ids!(pw)).area().rect(&cx);
            let show_btn_rect = root.widget(&cx, ids!(pw.show_btn)).area().rect(&cx);
            assert!(
                show_btn_rect.pos.x >= pw_rect.pos.x
                    && show_btn_rect.pos.x + show_btn_rect.size.x
                        <= pw_rect.pos.x + pw_rect.size.x + 0.5,
                "show_btn {show_btn_rect:?} overflowed KitPasswordInput chrome {pw_rect:?}"
            );
            let show_center = show_btn_rect.pos + show_btn_rect.size * 0.5;
            let toggle_actions = cx.capture_actions(|cx| {
                root.handle_event(cx, &mouse_down(show_center, 2.0), &mut Scope::empty());
                root.handle_event(cx, &mouse_up(show_center, 2.05), &mut Scope::empty());
            });
            settle_focus(&mut cx, &root);
            assert_eq!(pw.visibility_changed(&toggle_actions), Some(true));
            assert!(pw.is_revealed());
            assert!(
                pw.input().focused(&cx),
                "pointer toggle must keep focus in password input"
            );
            assert_eq!(
                (pw.selection().anchor.index, pw.selection().cursor.index),
                (emoji_start, emoji_end),
                "revealing password must preserve exact UTF-8 selection span"
            );
            assert_eq!(pw.selected_text(), "👩‍💻");

            cx.redraw_id += 1;
            win.draw(&mut cx, &mut root, 2.0);
            assert!(!root.widget(&cx, ids!(pw.show_btn)).visible());
            assert!(root.widget(&cx, ids!(pw.hide_btn)).visible());

            // Blurring focus outside `pw` automatically re-masks (`mask_on_blur: true`) while preserving selection.
            let out_area = root.button(&cx, ids!(outside_btn)).area();
            cx.set_key_focus(out_area);
            let blur_actions = cx.capture_actions(|cx| {
                settle_focus(cx, &root);
            });
            assert_eq!(pw.visibility_changed(&blur_actions), Some(false));
            assert!(!pw.is_revealed());
            assert_eq!(pw.selected_text(), "👩‍💻");

            // Also verify ancestor/widget hiding while revealed + unfocused re-masks before redraw.
            pw.focus(&mut cx);
            settle_focus(&mut cx, &root);
            pw.set_revealed(&mut cx, true);
            cx.redraw_id += 1;
            win.draw(&mut cx, &mut root, 2.0);
            assert!(pw.is_revealed());
            root.widget(&cx, ids!(pw)).set_visible(&mut cx, false);
            assert!(!pw.is_revealed());
            root.widget(&cx, ids!(pw)).set_visible(&mut cx, true);
            cx.redraw_id += 1;
            win.draw(&mut cx, &mut root, 2.0);
            assert!(!pw.is_revealed());

            // --- Part 2: K-018 KitSearchInput ---
            let srch = root.kit_search_input(&cx, ids!(srch));
            let srch_in_w = root.widget(&cx, ids!(srch.input));
            let icon_node = inspect_node::<KitIcon>(&cx, &root.widget(&cx, ids!(srch.search_icon)));
            assert!(icon_node.states.contains(a11y_tree::States::HIDDEN));
            let srch_node = inspect_node::<KitTextInput>(&cx, &srch_in_w);
            assert_eq!(srch_node.role, a11y_tree::Role::SearchField);
            assert_eq!(srch_node.name, "Search members");
            assert!(!root.widget(&cx, ids!(srch.clear_btn)).visible());

            // Clearing when already empty emits zero actions.
            let empty_clear = cx.capture_actions(|cx| {
                assert_eq!(srch.clear_by_user(cx), None);
            });
            assert_eq!(srch.cleared(&empty_clear), None);
            assert_eq!(srch.queried(&empty_clear), None);

            // Clicking the leading search icon focuses the inner input.
            let icon_rect = root.widget(&cx, ids!(srch.search_icon)).area().rect(&cx);
            root.handle_event(
                &mut cx,
                &mouse_down(icon_rect.pos + icon_rect.size * 0.5, 5.0),
                &mut Scope::empty(),
            );
            root.handle_event(
                &mut cx,
                &mouse_up(icon_rect.pos + icon_rect.size * 0.5, 5.04),
                &mut Scope::empty(),
            );
            settle_focus(&mut cx, &root);
            assert!(srch.focused(&cx));

            // Simulate multiple IME preedit updates: DraftChanged fires, Query is suppressed!
            // Also verify transitioning from empty -> non-empty schedules a redraw so the
            // newly visible `clear_btn` (`Area::Empty` before first draw) gets laid out!
            cx.new_draw_event = DrawEvent::default();
            for (idx, pre) in ["x", "xiang", "项目"].into_iter().enumerate() {
                let ev = Event::TextInput(TextInputEvent {
                    input: pre.to_owned(),
                    replace_last: true,
                    was_paste: false,
                    composition: None,
                    full_state_sync: None,
                    replace_range: None,
                });
                let acts = cx.capture_actions(|cx| {
                    root.handle_event(cx, &ev, &mut Scope::empty());
                });
                if idx == 0 {
                    assert!(
                        cx.new_draw_event.will_redraw(),
                        "showing clear_btn from Area::Empty must schedule draw_chrome redraw"
                    );
                }
                assert_eq!(srch.draft_changed(&acts).as_deref(), Some(pre));
                assert_eq!(srch.queried(&acts), None, "IME preedit must not emit Query");
            }
            assert!(srch.is_composing());

            // Pressing ReturnKey to confirm candidate finalizes preedit, emits Query once (epoch 1), and does NOT submit!
            let enter = key_down(KeyCode::ReturnKey, 6.0);
            let commit_acts = cx.capture_actions(|cx| {
                root.handle_event(cx, &enter, &mut Scope::empty());
            });
            assert!(!srch.is_composing());
            assert_eq!(srch.queried(&commit_acts), Some((1, "项目".to_owned())));
            assert_eq!(srch.submitted(&commit_acts), None);

            cx.redraw_id += 1;
            win.draw(&mut cx, &mut root, 2.0);
            assert!(root.widget(&cx, ids!(srch.clear_btn)).visible());

            // Clicking Clear button clears text, bumps epoch to 2 (invalidating epoch 1), keeps focus, and allows immediate typing.
            let srch_rect = root.widget(&cx, ids!(srch)).area().rect(&cx);
            let clear_rect = root.widget(&cx, ids!(srch.clear_btn)).area().rect(&cx);
            assert!(
                clear_rect.pos.x >= srch_rect.pos.x
                    && clear_rect.pos.x + clear_rect.size.x
                        <= srch_rect.pos.x + srch_rect.size.x + 0.5,
                "clear_btn {clear_rect:?} overflowed KitSearchInput chrome {srch_rect:?}"
            );
            let clear_pt = clear_rect.pos + clear_rect.size * 0.5;
            let clear_acts = cx.capture_actions(|cx| {
                root.handle_event(cx, &mouse_down(clear_pt, 7.0), &mut Scope::empty());
                root.handle_event(cx, &mouse_up(clear_pt, 7.04), &mut Scope::empty());
            });
            settle_focus(&mut cx, &root);
            assert_eq!(srch.cleared(&clear_acts), Some(2));
            assert_eq!(srch.query_epoch(), 2);
            assert_eq!(root.widget(&cx, ids!(srch)).text(), "");
            assert!(
                srch.focused(&cx),
                "clear button must retain focus on search input"
            );

            let type_after_clear = Event::TextInput(TextInputEvent {
                input: "Rust".to_owned(),
                replace_last: false,
                was_paste: false,
                composition: None,
                full_state_sync: None,
                replace_range: None,
            });
            let after_acts = cx.capture_actions(|cx| {
                root.handle_event(cx, &type_after_clear, &mut Scope::empty());
            });
            assert_eq!(srch.queried(&after_acts), Some((3, "Rust".to_owned())));

            // Standalone Escape priority: 1st Escape exits active IME preedit without clearing;
            // 2nd Escape clears the search query while retaining focus.
            let srch_pre = Event::TextInput(TextInputEvent {
                input: "检索".to_owned(),
                replace_last: true,
                was_paste: false,
                composition: None,
                full_state_sync: None,
                replace_range: None,
            });
            let _ = cx.capture_actions(|cx| {
                root.handle_event(cx, &srch_pre, &mut Scope::empty());
            });
            assert!(srch.is_composing());
            let standalone_esc1 = key_down(KeyCode::Escape, 7.5);
            let s_esc1_acts = cx.capture_actions(|cx| {
                root.handle_event(cx, &standalone_esc1, &mut Scope::empty());
            });
            assert!(!srch.is_composing());
            assert_eq!(srch.cleared(&s_esc1_acts), None);
            assert_eq!(root.widget(&cx, ids!(srch)).text(), "Rust检索");

            let standalone_esc2 = key_down(KeyCode::Escape, 7.6);
            let s_esc2_acts = cx.capture_actions(|cx| {
                root.handle_event(cx, &standalone_esc2, &mut Scope::empty());
            });
            assert_eq!(srch.cleared(&s_esc2_acts), Some(5));
            assert_eq!(root.widget(&cx, ids!(srch)).text(), "");
            assert!(srch.focused(&cx));

            // --- Part 3: Layered Escape inside KitDialog (IME preedit -> topmost modal Dialog) ---
            let dlg = root.kit_dialog(&cx, ids!(dlg));
            dlg.open(&mut cx);
            cx.redraw_id += 1;
            win.draw(&mut cx, &mut root, 2.0);
            settle_focus(&mut cx, &root);
            let dlg_srch = root.kit_search_input(&cx, ids!(dlg_srch));
            assert!(dlg.is_open());
            assert!(dlg_srch.focused(&cx));

            let dlg_pre = Event::TextInput(TextInputEvent {
                input: "候选".to_owned(),
                replace_last: true,
                was_paste: false,
                composition: None,
                full_state_sync: None,
                replace_range: None,
            });
            let _ = cx.capture_actions(|cx| {
                root.handle_event(cx, &dlg_pre, &mut Scope::empty());
            });
            assert!(dlg_srch.is_composing());

            // 1st Escape exits IME composition without closing the dialog.
            let esc1 = key_down(KeyCode::Escape, 8.0);
            let _ = cx.capture_actions(|cx| {
                root.handle_event(cx, &esc1, &mut Scope::empty());
            });
            root.handle_event(&mut cx, &key_up(KeyCode::Escape, 8.02), &mut Scope::empty());
            assert!(!dlg_srch.is_composing());
            assert_eq!(root.widget(&cx, ids!(dlg_srch)).text(), "候选");
            assert!(dlg.is_open());

            // 2nd Escape (with IME finished) closes the topmost modal UI (`KitDialog`).
            let esc2 = key_down(KeyCode::Escape, 8.2);
            let _ = cx.capture_actions(|cx| {
                root.handle_event(cx, &esc2, &mut Scope::empty());
            });
            assert!(!dlg.is_open());

            // --- Part 4: Theme reload (`Light` -> `Dark` -> `Light`) preserves runtime flags & query epoch ---
            pw.set_invalid(&mut cx, true);
            srch.set_text_reset(&mut cx, "retained query");
            srch.set_invalid(&mut cx, true);
            let epoch_before = srch.query_epoch();
            for theme in [BaseTheme::Dark, BaseTheme::Light] {
                set_base_theme(&mut cx, theme);
                cx.with_vm(|vm| {
                    vm.with_reload(|vm| {
                        makepad_widgets::script_mod(vm);
                        super::script_mod(vm);
                        let reloaded_val = build_pw_srch_script(vm);
                        root.script_apply(vm, &Apply::Rebake, &mut Scope::empty(), reloaded_val);
                    });
                });
                cx.redraw_id += 1;
                win.draw(&mut cx, &mut root, 2.0);
            }
            assert!(pw.invalid());
            assert!(!pw.is_revealed());
            assert_eq!(pw.redacted_summary(), "••••••••");
            assert!(srch.invalid());
            assert_eq!(root.widget(&cx, ids!(srch)).text(), "retained query");
            assert_eq!(srch.query_epoch(), epoch_before);
        });
    }

    #[cfg(feature = "forms")]
    #[test]
    fn number_input_radio_group_and_slider_enforce_fixed_point_roving_focus_and_single_commit_drag()
    {
        makepad_widgets::test_cx::on_test_cx(|| {
            let mut cx = fresh_test_cx();
            let mut win = HeadlessWindow::new(&mut cx, dvec2(640.0, 560.0));
            let build_a3_script = |vm: &mut ScriptVm| {
                script_eval!(vm, {
                    use mod.prelude.widgets.*
                    use mod.widgets.*
                    use mod.kit.*
                    View{
                        width: 600 height: 520 flow: Down spacing: 12 padding: 16
                        num := KitNumberInput{
                            width: 320
                            a11y_name: "Quota GiB"
                            has_min: true
                            min: -5.0
                            has_max: true
                            max: 10.0
                            step: 0.1
                            value: 0.0
                        }
                        rg := KitRadioGroup{
                            a11y_name: "Billing tier"
                            option_ids: ["tier-a", "tier-locked", "tier-b"]
                            options: ["Standard", "Legacy (Locked)", "Standard"]
                            disabled_ids: ["tier-locked"]
                            selected_id: "tier-a"
                        }
                        rg_dis := KitRadioGroup{
                            a11y_name: "All disabled group"
                            option_ids: ["x", "y"]
                            options: ["X", "Y"]
                            disabled_ids: ["x", "y"]
                        }
                        sl := KitSlider{
                            width: 212
                            a11y_name: "Retention days"
                            min: 0.0
                            max: 100.0
                            step: 5.0
                            value: 20.0
                        }
                        sl_eq := KitSlider{
                            width: 120
                            a11y_name: "Pinned limit"
                            min: 10.0
                            max: 10.0
                            step: 1.0
                            value: 10.0
                        }
                        after_btn := KitButton{ text: "After" }
                    }
                })
            };
            let mut root = cx.with_vm(|vm| {
                let val = build_a3_script(vm);
                WidgetRef::script_from_value(vm, val)
            });

            win.draw(&mut cx, &mut root, 2.0);

            // --- Part 1: K-015 KitNumberInput ---
            let num = root.kit_number_input(&cx, ids!(num));
            let num_rect = root.widget(&cx, ids!(num)).area().rect(&cx);
            let inc_rect = root.widget(&cx, ids!(num.inc_btn)).area().rect(&cx);
            assert!(
                inc_rect.pos.x + inc_rect.size.x <= num_rect.pos.x + num_rect.size.x + 0.5,
                "inc_btn {inc_rect:?} overflowed KitNumberInput {num_rect:?}"
            );
            let num_in_node = inspect_node::<KitTextInput>(&cx, &root.widget(&cx, ids!(num.input)));
            assert_eq!(num_in_node.role, a11y_tree::Role::SpinButton);
            assert_eq!(num_in_node.name, "Quota GiB");

            // Stepping +0.1 ten times via `+` button / ArrowUp yields exact `"1"` and `1.0`.
            let inc_pt = inc_rect.pos + inc_rect.size * 0.5;
            for step_i in 1..=10 {
                let acts = cx.capture_actions(|cx| {
                    root.handle_event(
                        cx,
                        &mouse_down(inc_pt, step_i as f64 * 0.6),
                        &mut Scope::empty(),
                    );
                    root.handle_event(
                        cx,
                        &mouse_up(inc_pt, step_i as f64 * 0.6 + 0.03),
                        &mut Scope::empty(),
                    );
                });
                assert!(num.committed(&acts).is_some());
            }
            settle_focus(&mut cx, &root);
            assert_eq!(num.value(), Some(1.0));
            assert_eq!(num.draft(), "1");
            assert!(num.input().focused(&cx));

            // Scroll wheel over focused KitNumberInput NEVER mutates value.
            let wheel = Event::Scroll(makepad_platform::event::ScrollEvent {
                abs: inc_pt,
                scroll: dvec2(0.0, 24.0),
                window_id: WindowId(0, 1),
                is_mouse: true,
                modifiers: KeyModifiers::default(),
                handled_x: Cell::new(false),
                handled_y: Cell::new(false),
                time: 8.0,
                phase: Default::default(),
            });
            let wheel_acts = cx.capture_actions(|cx| {
                root.handle_event(cx, &wheel, &mut Scope::empty());
            });
            assert_eq!(num.committed(&wheel_acts), None);
            assert_eq!(num.value(), Some(1.0));

            // Partial draft "-" is editable without mutating committed = 1.0, and Enter rejects it clearly.
            root.widget(&cx, ids!(num)).set_text(&mut cx, "-");
            assert_eq!(num.draft(), "-");
            assert_eq!(num.value(), Some(1.0));
            let reject_acts = cx.capture_actions(|cx| {
                root.handle_event(cx, &key_down(KeyCode::ReturnKey, 8.5), &mut Scope::empty());
            });
            assert_eq!(
                num.rejected(&reject_acts),
                Some(NumberInputError::Incomplete)
            );
            assert_eq!(num.value(), Some(1.0));
            assert!(num.invalid());

            // Escape reverts invalid draft back to "1" cleanly; controlled mode preserves committed on rejection.
            root.handle_event(
                &mut cx,
                &key_down(KeyCode::Escape, 8.6),
                &mut Scope::empty(),
            );
            assert_eq!(num.draft(), "1");
            assert!(!num.invalid());
            num.set_controlled(true);
            let ctrl_acts = cx.capture_actions(|cx| {
                root.handle_event(cx, &key_down(KeyCode::ArrowUp, 8.7), &mut Scope::empty());
            });
            assert_eq!(num.committed(&ctrl_acts), Some(Some(1.1)));
            assert_eq!(
                num.value(),
                Some(1.0),
                "controlled step must wait for host set_value"
            );
            num.set_controlled(false);

            // --- Part 2: K-016 KitRadioGroup ---
            let rg = root.kit_radio_group(&cx, ids!(rg));
            let rg_w = root.widget(&cx, ids!(rg));
            let rg_node = inspect_node::<KitRadioGroup>(&cx, &rg_w);
            assert_eq!(rg_node.role, a11y_tree::Role::RadioGroup);
            assert_eq!(rg_node.name, "Billing tier");

            // Count registered NavStops inside `rg` and `rg_dis`: `rg` MUST register EXACTLY 1 stop,
            // and all-disabled `rg_dis` MUST register 0 stops!
            let all_stops = CxDraw::nav_scope_stops(&mut cx, win.draw_list.draw_list_id());
            let mut rg_item_areas = Vec::new();
            rg_w.children(&mut |_, child| rg_item_areas.push(child.area()));
            assert_eq!(rg_item_areas.len(), 3);
            let rg_stops = all_stops
                .iter()
                .filter(|a| rg_item_areas.contains(a))
                .count();
            assert_eq!(
                rg_stops, 1,
                "KitRadioGroup must expose exactly 1 roving Tab stop"
            );

            let rg_dis_w = root.widget(&cx, ids!(rg_dis));
            let mut rg_dis_areas = Vec::new();
            rg_dis_w.children(&mut |_, child| rg_dis_areas.push(child.area()));
            let rg_dis_stops = all_stops
                .iter()
                .filter(|a| rg_dis_areas.contains(a))
                .count();
            assert_eq!(
                rg_dis_stops, 0,
                "all-disabled KitRadioGroup must expose 0 Tab stops"
            );

            // Focus `rg` -> ArrowDown skips disabled index 1 ("tier-locked") and selects duplicate-label "tier-b"!
            rg.focus(&mut cx);
            settle_focus(&mut cx, &root);
            let step1 = cx.capture_actions(|cx| {
                root.handle_event(cx, &key_down(KeyCode::ArrowDown, 9.0), &mut Scope::empty());
            });
            settle_focus(&mut cx, &root);
            assert_eq!(rg.changed(&step1).as_deref(), Some("tier-b"));
            assert_eq!(rg.selected_id().as_deref(), Some("tier-b"));

            // Another ArrowDown wraps around back to "tier-a"!
            let step2 = cx.capture_actions(|cx| {
                root.handle_event(cx, &key_down(KeyCode::ArrowDown, 9.1), &mut Scope::empty());
            });
            settle_focus(&mut cx, &root);
            assert_eq!(rg.changed(&step2).as_deref(), Some("tier-a"));

            // Deleting currently selected option via `set_options` reconciles to None with 0 echo actions!
            let opt_echo = cx.capture_actions(|cx| {
                rg.set_options(
                    cx,
                    vec![
                        SelectOption::disabled("tier-locked", "Legacy (Locked)"),
                        SelectOption::new("tier-b", "Standard"),
                    ],
                );
            });
            assert_eq!(rg.changed(&opt_echo), None);
            assert_eq!(rg.selected_id(), None);
            assert!(rg.set_selected_id(&mut cx, "tier-b"));

            // --- Part 3: K-017 KitSlider ---
            let sl = root.kit_slider(&cx, ids!(sl));
            let sl_w = root.widget(&cx, ids!(sl));
            let sl_node = inspect_node::<KitSlider>(&cx, &sl_w);
            assert_eq!(sl_node.role, a11y_tree::Role::Slider);
            assert_eq!(
                sl_node.range,
                Some(a11y_tree::RangeValue {
                    min: 0.0,
                    max: 100.0,
                    now: 20.0,
                    step: 5.0,
                })
            );

            // Equal min == max degenerate slider reports finite ratio 0.0 and now = 10.0.
            let sl_eq = root.kit_slider(&cx, ids!(sl_eq));
            assert_eq!(sl_eq.ratio(), 0.0);
            assert_eq!(sl_eq.value(), 10.0);

            // 100 drag moves across `sl` (overshooting past right edge) -> Previews fire, 0 Commits mid-drag,
            // and release emits EXACTLY 1 Commit clamped to 100.0!
            let sr = sl_w.area().rect(&cx);
            let scy = sr.pos.y + sr.size.y * 0.5;
            let down_acts = cx.capture_actions(|cx| {
                root.handle_event(
                    cx,
                    &mouse_down(dvec2(sr.pos.x + 30.0, scy), 10.0),
                    &mut Scope::empty(),
                );
            });
            settle_focus(&mut cx, &root);
            assert_eq!(sl.committed(&down_acts), None);
            assert!(sl.is_dragging());

            let mut move_commits = 0;
            let mut move_previews = 0;
            for step_i in 1..=100 {
                let x = sr.pos.x + 30.0 + (step_i as f64) * 2.4;
                let m_acts = cx.capture_actions(|cx| {
                    root.handle_event(
                        cx,
                        &mouse_move(dvec2(x, scy), 10.0 + step_i as f64 * 0.005),
                        &mut Scope::empty(),
                    );
                });
                if sl.preview(&m_acts).is_some() {
                    move_previews += 1;
                }
                if sl.committed(&m_acts).is_some() {
                    move_commits += 1;
                }
            }
            assert!(move_previews > 0);
            assert_eq!(move_commits, 0, "dragging must never commit before release");
            assert_eq!(sl.value(), 20.0);
            assert_eq!(sl.display_value(), 100.0);

            let up_acts = cx.capture_actions(|cx| {
                root.handle_event(
                    cx,
                    &mouse_up(dvec2(sr.pos.x + 280.0, scy), 11.0),
                    &mut Scope::empty(),
                );
            });
            assert_eq!(sl.committed(&up_acts), Some(100.0));
            assert_eq!(sl.value(), 100.0);
            assert!(!sl.is_dragging());

            // Dragging and pressing Escape mid-drag cancels preview and restores 100.0 with 0 commits!
            root.handle_event(
                &mut cx,
                &mouse_down(dvec2(sr.pos.x + 40.0, scy), 12.0),
                &mut Scope::empty(),
            );
            assert!(sl.display_value() < 100.0);
            let esc_acts = cx.capture_actions(|cx| {
                root.handle_event(cx, &key_down(KeyCode::Escape, 12.1), &mut Scope::empty());
            });
            assert_eq!(sl.cancelled(&esc_acts), Some(100.0));
            assert_eq!(sl.committed(&esc_acts), None);
            assert_eq!(sl.display_value(), 100.0);
            assert_eq!(sl.value(), 100.0);

            let post_esc_up = cx.capture_actions(|cx| {
                root.handle_event(
                    cx,
                    &mouse_up(dvec2(sr.pos.x + 40.0, scy), 12.2),
                    &mut Scope::empty(),
                );
            });
            assert_eq!(sl.committed(&post_esc_up), None);

            // Theme reload (`Light` -> `Dark` -> `Light`) preserves values and flags across all 3 A3 widgets!
            num.set_invalid(&mut cx, true);
            rg.set_invalid(&mut cx, true);
            sl.set_invalid(&mut cx, true);
            for theme in [BaseTheme::Dark, BaseTheme::Light] {
                set_base_theme(&mut cx, theme);
                cx.with_vm(|vm| {
                    vm.with_reload(|vm| {
                        makepad_widgets::script_mod(vm);
                        super::script_mod(vm);
                        let reloaded_val = build_a3_script(vm);
                        root.script_apply(vm, &Apply::Rebake, &mut Scope::empty(), reloaded_val);
                    });
                });
                cx.redraw_id += 1;
                win.draw(&mut cx, &mut root, 2.0);
            }
            assert_eq!(num.value(), Some(1.0));
            assert!(num.invalid());
            assert_eq!(rg.selected_id().as_deref(), Some("tier-b"));
            assert!(rg.invalid());
            assert_eq!(sl.value(), 100.0);
            assert!(sl.invalid());
        });
    }

    #[cfg(feature = "overlays")]
    #[test]
    fn popover_four_corners_scroll_resize_unmount_focus_restore_and_click_away_non_penetration() {
        fn build_popover_script(vm: &mut ScriptVm) -> ScriptValue {
            script_eval!(vm, {
                use mod.prelude.widgets.*
                use mod.widgets.*
                use mod.kit.*
                View{
                    width: Fill height: Fill flow: Down padding: 4 spacing: 6
                    trap_before := KitButtonSecondary{ text: "Trap Before" }

                    scroll_box := View{
                        width: Fill height: 220 flow: Down padding: 2 spacing: 12
                        clip_x: true clip_y: true
                        scroll_bars: ScrollBars{ show_scroll_x: false show_scroll_y: true }

                        View{
                            width: Fill height: 34 flow: Right spacing: 8
                            tl_pop := KitPopover{
                                title: "Top-left quota"
                                description: "Flips Top -> Bottom near top edge."
                                placement: KitPopoverPlacement.TopStart
                                tl_btn := KitButtonOutline{ text: "TL Trigger" }
                                panel +: {
                                    body +: {
                                        tl_disabled := KitButton{ text: "Locked" enabled: false }
                                        tl_field := KitField{ label: "Limit" text: "64" }
                                        tl_apply := KitButtonSm{ text: "Apply" }
                                    }
                                }
                            }
                            View{ width: Fill height: 1 }
                            tr_pop := KitPopover{
                                title: "Top-right info"
                                placement: KitPopoverPlacement.RightStart
                                tr_btn := KitButtonOutline{ text: "TR Trigger" }
                                panel +: {
                                    body +: {
                                        tr_ok := KitButtonSm{ text: "Acknowledge" }
                                    }
                                }
                            }
                        }

                        View{ width: Fill height: 110 }

                        ephemeral_wrap := View{
                            width: Fill height: 34 flow: Right spacing: 8
                            bl_pop := KitPopover{
                                title: "Bottom-left filter"
                                placement: KitPopoverPlacement.BottomStart
                                bl_btn := KitButtonOutline{ text: "BL Trigger" }
                                panel +: {
                                    body +: {
                                        bl_input := KitTextInput{ width: Fill text: "alpha" }
                                    }
                                }
                            }
                            View{ width: Fill height: 1 }
                            br_pop := KitPopover{
                                title: "Bottom-right filter"
                                placement: KitPopoverPlacement.BottomEnd
                                br_btn := KitButtonOutline{ text: "BR Trigger" }
                                panel +: {
                                    body +: {
                                        br_btn_in := KitButtonSm{ text: "Reset" }
                                    }
                                }
                            }
                        }

                        View{ width: Fill height: 360 }
                    }

                    View{ width: Fill height: Fill }
                    bottom_edge_pop := KitPopover{
                        title: "Pinned bottom edge"
                        placement: KitPopoverPlacement.BottomCenter
                        bottom_edge_btn := KitButtonOutline{ text: "Bottom Edge" }
                        panel +: {
                            body +: {
                                bottom_inner_btn := KitButtonSm{ text: "Inside Bottom" }
                            }
                        }
                    }
                    trap_after := KitButtonSecondary{ text: "Trap After" }
                    host := KitHost{}
                }
            })
        }

        let mut cx = fresh_test_cx();
        let mut win = HeadlessWindow::new(&mut cx, dvec2(640.0, 480.0));
        let mut root = cx.with_vm(|vm| {
            let val = build_popover_script(vm);
            WidgetRef::script_from_value(vm, val)
        });
        win.draw(&mut cx, &mut root, 2.0);

        let tl_pop = root.kit_popover(&cx, ids!(tl_pop));
        let tr_pop = root.kit_popover(&cx, ids!(tr_pop));
        let bl_pop = root.kit_popover(&cx, ids!(bl_pop));
        let bottom_edge_pop = root.kit_popover(&cx, ids!(bottom_edge_pop));
        let tl_btn_w = root.widget(&cx, ids!(tl_btn));
        let tl_field = root.kit_field(&cx, ids!(tl_field));
        let trap_before = root.button(&cx, ids!(trap_before));
        let trap_before_w = root.widget(&cx, ids!(trap_before));
        let trap_after = root.button(&cx, ids!(trap_after));
        let trap_after_w = root.widget(&cx, ids!(trap_after));

        // 1. Keyboard open on `tl_btn` flips TopStart -> Bottom, enters first real enabled NavStop
        //    (`tl_field.input()`, skipping `tl_disabled` AND `tl_field` container!), and `Escape`
        //    restores focus to `tl_btn`.
        navigation::set_keyboard_modality(&mut cx, true);
        cx.set_key_focus(tl_btn_w.area());
        settle_focus(&mut cx, &root);
        let open_acts = cx.capture_actions(|cx| {
            root.handle_event(cx, &key_down(KeyCode::ReturnKey, 1.0), &mut Scope::empty());
            root.handle_event(cx, &key_up(KeyCode::ReturnKey, 1.02), &mut Scope::empty());
        });
        assert!(tl_pop.opened(&open_acts));
        assert!(tl_pop.is_open());
        cx.redraw_id += 1;
        win.draw(&mut cx, &mut root, 2.0);
        settle_focus(&mut cx, &root);
        assert_eq!(tl_pop.resolved_side(), Some(OverlaySide::Bottom));
        assert_eq!(
            cx.key_focus(),
            tl_field.input().area(),
            "initial popover focus must skip disabled buttons and non-interactive KitField wrappers"
        );

        // Settle 100ms animation and confirm zero continuous idle redraws!
        let nf1 = next_frame_event(&mut cx, 1, 1.05);
        root.handle_event(&mut cx, &nf1, &mut Scope::empty());
        cx.redraw_id += 1;
        win.draw(&mut cx, &mut root, 2.0);
        let nf2 = next_frame_event(&mut cx, 2, 1.25);
        root.handle_event(&mut cx, &nf2, &mut Scope::empty());
        cx.redraw_id += 1;
        win.draw(&mut cx, &mut root, 2.0);
        let _ = std::mem::take(&mut cx.new_draw_event);
        let nf3 = next_frame_event(&mut cx, 3, 1.40);
        root.handle_event(&mut cx, &nf3, &mut Scope::empty());
        assert!(
            !cx.new_draw_event.will_redraw(),
            "settled open KitPopover must produce zero continuous redraws"
        );

        // Escape closes popover and restores focus straight back to `tl_btn`.
        let esc_acts = cx.capture_actions(|cx| {
            root.handle_event(cx, &key_down(KeyCode::Escape, 1.5), &mut Scope::empty());
            root.handle_event(cx, &key_up(KeyCode::Escape, 1.52), &mut Scope::empty());
        });
        settle_focus(&mut cx, &root);
        cx.redraw_id += 1;
        win.draw(&mut cx, &mut root, 2.0);
        assert_eq!(tl_pop.closed(&esc_acts), Some(OverlayCloseReason::Escape));
        assert!(!tl_pop.is_open());
        assert_eq!(cx.key_focus(), tl_btn_w.area());

        // 2. Right-edge (`tr_pop`) flips RightStart -> Left, and bottom-edge (`bottom_edge_pop`) flips Bottom -> Top.
        tr_pop.open(&mut cx);
        cx.redraw_id += 1;
        win.draw(&mut cx, &mut root, 2.0);
        assert_eq!(tr_pop.resolved_side(), Some(OverlaySide::Left));
        let tr_panel = tr_pop.panel_rect().expect("tr panel rect");
        assert!(tr_panel.pos.x >= 6.0 && tr_panel.pos.x + tr_panel.size.x <= 634.0);
        tr_pop.close(&mut cx);
        cx.redraw_id += 1;
        win.draw(&mut cx, &mut root, 2.0);

        bottom_edge_pop.open(&mut cx);
        cx.redraw_id += 1;
        win.draw(&mut cx, &mut root, 2.0);
        assert_eq!(bottom_edge_pop.resolved_side(), Some(OverlaySide::Top));

        // 3. Outside click non-penetration (both `trap_before` and `trap_after`!) + next click lands normally.
        let before_pt = trap_before_w.area().rect(&cx).pos + dvec2(20.0, 10.0);
        let click1_down = cx.capture_actions(|cx| {
            root.handle_event(cx, &mouse_down(before_pt, 2.0), &mut Scope::empty());
        });
        let click1_up = cx.capture_actions(|cx| {
            root.handle_event(cx, &mouse_up(before_pt, 2.04), &mut Scope::empty());
        });
        cx.redraw_id += 1;
        win.draw(&mut cx, &mut root, 2.0);
        assert_eq!(
            bottom_edge_pop.closed(&click1_down),
            Some(OverlayCloseReason::OutsidePointer)
        );
        assert!(
            !trap_before.pressed(&click1_down)
                && !trap_before.clicked(&click1_down)
                && !trap_before.clicked(&click1_up),
            "dismissing outside press must never penetrate underlying buttons declared before popover"
        );
        assert!(
            cx.sweep_lock_area().is_none(),
            "sweep_lock must release on MouseUp"
        );

        // Next independent click on `trap_before` MUST hit normally!
        let click2_down = cx.capture_actions(|cx| {
            root.handle_event(cx, &mouse_down(before_pt, 2.2), &mut Scope::empty());
        });
        let click2_up = cx.capture_actions(|cx| {
            root.handle_event(cx, &mouse_up(before_pt, 2.24), &mut Scope::empty());
        });
        assert!(trap_before.pressed(&click2_down));
        assert!(
            trap_before.clicked(&click2_up),
            "next click after popover dismissal must not be swallowed"
        );

        // Repeat outside-click test against `trap_after` (declared AFTER popover in tree!).
        bottom_edge_pop.open(&mut cx);
        cx.redraw_id += 1;
        win.draw(&mut cx, &mut root, 2.0);
        let after_pt = trap_after_w.area().rect(&cx).pos + dvec2(20.0, 10.0);
        let click3_down = cx.capture_actions(|cx| {
            root.handle_event(cx, &mouse_down(after_pt, 2.4), &mut Scope::empty());
        });
        let click3_up = cx.capture_actions(|cx| {
            root.handle_event(cx, &mouse_up(after_pt, 2.44), &mut Scope::empty());
        });
        cx.redraw_id += 1;
        win.draw(&mut cx, &mut root, 2.0);
        assert_eq!(
            bottom_edge_pop.closed(&click3_down),
            Some(OverlayCloseReason::OutsidePointer)
        );
        assert!(
            !trap_after.pressed(&click3_down)
                && !trap_after.clicked(&click3_down)
                && !trap_after.clicked(&click3_up),
            "dismissing outside press must never penetrate sibling buttons declared after popover"
        );

        // 4. Shrinking window while `bl_pop` is open clamps panel inside shrunken viewport;
        //    scrolling follows anchor and auto-closes when scrolled completely out of view!
        bl_pop.open(&mut cx);
        cx.redraw_id += 1;
        win.draw(&mut cx, &mut root, 2.0);
        let initial_panel = bl_pop.panel_rect().expect("bl initial panel");

        win.size = dvec2(260.0, 360.0);
        cx.redraw_id += 1;
        win.draw(&mut cx, &mut root, 2.0);
        let shrunk_panel = bl_pop.panel_rect().expect("bl shrunk panel");
        assert!(
            shrunk_panel.size.x <= 248.5,
            "shrunk window must clamp popover width inside viewport margins: {shrunk_panel:?}"
        );
        win.size = dvec2(640.0, 480.0);
        cx.redraw_id += 1;
        win.draw(&mut cx, &mut root, 2.0);

        // Scroll partially (`40px`): popover stays open and follows shifted anchor!
        root.widget(&cx, ids!(scroll_box))
            .set_scroll_pos(&mut cx, dvec2(0.0, 40.0));
        cx.redraw_id += 1;
        win.draw(&mut cx, &mut root, 2.0);
        let nf10 = next_frame_event(&mut cx, 10, 3.0);
        root.handle_event(&mut cx, &nf10, &mut Scope::empty());
        cx.redraw_id += 1;
        win.draw(&mut cx, &mut root, 2.0);
        assert!(
            bl_pop.is_open(),
            "partially scrolled anchor must keep popover open"
        );
        let followed_panel = bl_pop.panel_rect().expect("bl followed panel");
        assert!(
            (followed_panel.pos.y - initial_panel.pos.y).abs() > 10.0,
            "popover must follow scrolling anchor: before={initial_panel:?}, after={followed_panel:?}"
        );

        // Scroll completely out of `scroll_box` (`280px`): auto-closes with `AnchorScrolledOut`!
        root.widget(&cx, ids!(scroll_box))
            .set_scroll_pos(&mut cx, dvec2(0.0, 280.0));
        cx.redraw_id += 1;
        win.draw(&mut cx, &mut root, 2.0);
        let nf11 = next_frame_event(&mut cx, 11, 3.2);
        let scroll_out_acts = cx.capture_actions(|cx| {
            root.handle_event(cx, &nf11, &mut Scope::empty());
        });
        assert_eq!(
            bl_pop.closed(&scroll_out_acts),
            Some(OverlayCloseReason::AnchorScrolledOut)
        );
        assert!(!bl_pop.is_open());
        assert!(cx.sweep_lock_area().is_none());

        // 5. Scroll back, re-open `bl_pop`, verify theme reload preserves `is_open`, then hide
        //    ancestor `ephemeral_wrap` -> `KitHost` watchdog closes with `AnchorUnmounted` & unlocks!
        root.widget(&cx, ids!(scroll_box))
            .set_scroll_pos(&mut cx, dvec2(0.0, 0.0));
        cx.redraw_id += 1;
        win.draw(&mut cx, &mut root, 2.0);
        bl_pop.open(&mut cx);
        cx.redraw_id += 1;
        win.draw(&mut cx, &mut root, 2.0);
        assert!(bl_pop.is_open());

        for theme in [BaseTheme::Dark, BaseTheme::Light] {
            set_base_theme(&mut cx, theme);
            cx.with_vm(|vm| {
                vm.with_reload(|vm| {
                    makepad_widgets::script_mod(vm);
                    super::script_mod(vm);
                    let reloaded_val = build_popover_script(vm);
                    root.script_apply(vm, &Apply::Rebake, &mut Scope::empty(), reloaded_val);
                });
            });
            cx.redraw_id += 1;
            win.draw(&mut cx, &mut root, 2.0);
        }
        assert!(
            bl_pop.is_open(),
            "theme reload must preserve open KitPopover"
        );

        root.widget(&cx, ids!(ephemeral_wrap))
            .set_visible(&mut cx, false);
        let unmount_acts = cx.capture_actions(|cx| {
            cx.redraw_id += 1;
            win.draw(cx, &mut root, 2.0);
        });
        assert_eq!(
            bl_pop.closed(&unmount_acts),
            Some(OverlayCloseReason::AnchorUnmounted)
        );
        assert!(!bl_pop.is_open());
        assert!(
            cx.sweep_lock_area().is_none(),
            "ancestor unmount must release popover sweep_lock cleanly"
        );
    }

    #[cfg(feature = "overlays")]
    #[test]
    fn context_menu_submenu_arrows_escape_stack_target_switch_and_single_invoke() {
        fn secondary_down(abs: DVec2, time: f64) -> Event {
            Event::MouseDown(MouseDownEvent {
                abs,
                button: MouseButton::SECONDARY,
                window_id: WindowId(0, 1),
                modifiers: KeyModifiers::default(),
                handled: Cell::new(Area::Empty),
                time,
            })
        }

        fn secondary_up(abs: DVec2, time: f64) -> Event {
            Event::MouseUp(MouseUpEvent {
                abs,
                button: MouseButton::SECONDARY,
                window_id: WindowId(0, 1),
                modifiers: KeyModifiers::default(),
                time,
            })
        }

        fn build_menu_entries() -> Vec<ContextMenuEntry> {
            vec![
                ContextMenuEntry::section_label("Workspace row"),
                ContextMenuEntry::command("inspect", "Inspect quota").with_shortcut("⌘I"),
                ContextMenuEntry::command("archive-locked", "Archive (locked)").disabled(),
                ContextMenuEntry::separator(),
                ContextMenuEntry::submenu(
                    "share",
                    "Share with team",
                    vec![
                        ContextMenuEntry::command("copy-link", "Copy invite link"),
                        ContextMenuEntry::separator(),
                        ContextMenuEntry::command("scim-locked", "SCIM sync").disabled(),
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

        makepad_widgets::test_cx::on_test_cx(|| {
            let mut cx = makepad_widgets::test_cx::checkout_test_cx(register_kit);
            let mut win = HeadlessWindow::new(&mut cx, dvec2(720.0, 500.0));
            let mut root = cx.with_vm(|vm| {
                let val = script_eval!(vm, {
                    use mod.prelude.widgets.*
                    use mod.widgets.*
                    use mod.kit.*
                    View{
                        width: 720 height: 500 flow: Down padding: 16 spacing: 14
                        View{
                            width: Fill height: Fit flow: Right spacing: 120
                            ctx_a := KitContextMenu{
                                target_id: "proj-alpha"
                                focusable_trigger: true
                                a11y_name: "Project Alpha actions"
                                card_a := RoundedView{
                                    width: 240 height: 48 align: Center
                                    KitLabel{ text: "Project Alpha" }
                                }
                            }
                            ctx_b := KitContextMenu{
                                target_id: "proj-beta"
                                focusable_trigger: true
                                a11y_name: "Project Beta actions"
                                card_b := RoundedView{
                                    width: 240 height: 48 align: Center
                                    KitLabel{ text: "Project Beta" }
                                }
                            }
                        }
                        outer_dialog := KitDialog{
                            title: "Nested menu modal"
                            confirm_text: "OK"
                            cancel_text: "Cancel"
                            card +: {
                                body +: {
                                    dlg_pop := KitPopover{
                                        title: "Popover inside Dialog"
                                        dlg_pop_btn := KitButtonOutline{ text: "Open inner popover" }
                                        panel +: {
                                            body +: {
                                                dlg_ctx := KitContextMenu{
                                                    target_id: "modal-item"
                                                    focusable_trigger: true
                                                    a11y_name: "Modal item actions"
                                                    RoundedView{
                                                        width: 220 height: 36 align: Center
                                                        KitLabel{ text: "Right-click or Shift+F10" }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                        host := KitHost{}
                    }
                });
                WidgetRef::script_from_value(vm, val)
            });

            let ctx_a = root.kit_context_menu(&cx, ids!(ctx_a));
            let ctx_b = root.kit_context_menu(&cx, ids!(ctx_b));
            let dlg_ctx = root.kit_context_menu(&cx, ids!(dlg_ctx));
            let host = root.kit_host(&cx, ids!(host));
            ctx_a.set_entries(&mut cx, build_menu_entries());
            ctx_b.set_entries(&mut cx, build_menu_entries());
            dlg_ctx.set_entries(&mut cx, build_menu_entries());

            win.draw(&mut cx, &mut root, 2.0);

            // 1. Right-click `ctx_a`, then right-click directly onto `ctx_b` without closing first:
            //    immediately retargets to `"proj-beta"` and NEVER reuses `"proj-alpha"`!
            let pt_a = root.widget(&cx, ids!(ctx_a)).area().rect(&cx).pos + dvec2(40.0, 20.0);
            let pt_b = root.widget(&cx, ids!(ctx_b)).area().rect(&cx).pos + dvec2(40.0, 20.0);
            let open_a_acts = cx.capture_actions(|cx| {
                root.handle_event(cx, &secondary_down(pt_a, 1.0), &mut Scope::empty());
                root.handle_event(cx, &secondary_up(pt_a, 1.02), &mut Scope::empty());
            });
            cx.redraw_id += 1;
            win.draw(&mut cx, &mut root, 2.0);
            assert_eq!(ctx_a.opened(&open_a_acts).as_deref(), Some("proj-alpha"));
            assert!(host.has_open_context_menu(&cx));

            let retarget_acts = cx.capture_actions(|cx| {
                root.handle_event(cx, &secondary_down(pt_b, 1.1), &mut Scope::empty());
                root.handle_event(cx, &secondary_up(pt_b, 1.12), &mut Scope::empty());
            });
            cx.redraw_id += 1;
            win.draw(&mut cx, &mut root, 2.0);
            assert_eq!(ctx_b.opened(&retarget_acts).as_deref(), Some("proj-beta"));
            assert!(!ctx_a.is_open(&cx));
            assert!(ctx_b.is_open(&cx));

            // Clicking disabled row (index 2: "archive-locked") must NOT commit or close.
            let dis_rect = host.context_menu_row_rect(0, 2).expect("disabled row");
            let dis_pt = dis_rect.pos + dis_rect.size * 0.5;
            let dis_acts = cx.capture_actions(|cx| {
                root.handle_event(cx, &mouse_down(dis_pt, 1.2), &mut Scope::empty());
                root.handle_event(cx, &mouse_up(dis_pt, 1.22), &mut Scope::empty());
            });
            assert_eq!(ctx_b.invoked(&dis_acts), None);
            assert!(ctx_b.is_open(&cx));

            // Clicking enabled row (index 1: "inspect") + pressing Enter in the same batch
            // fires `Invoked` strictly ONCE for `"proj-beta"` (zero stale `"proj-alpha"`!).
            let inspect_rect = host.context_menu_row_rect(0, 1).expect("inspect row");
            let inspect_pt = inspect_rect.pos + inspect_rect.size * 0.5;
            let invoke_acts = cx.capture_actions(|cx| {
                root.handle_event(cx, &mouse_down(inspect_pt, 1.3), &mut Scope::empty());
                root.handle_event(cx, &mouse_up(inspect_pt, 1.31), &mut Scope::empty());
                root.handle_event(cx, &key_down(KeyCode::ReturnKey, 1.31), &mut Scope::empty());
            });
            let invoked_vec: Vec<_> = invoke_acts
                .iter()
                .filter_map(|a| a.as_widget_action())
                .filter_map(|wa| match wa.cast::<KitContextMenuAction>() {
                    KitContextMenuAction::Invoked {
                        target_id,
                        command_id,
                    } => Some((target_id, command_id)),
                    _ => None,
                })
                .collect();
            assert_eq!(
                invoked_vec,
                vec![("proj-beta".to_owned(), "inspect".to_owned())],
                "MouseUp + Enter must never double-fire or reuse stale target_id"
            );
            assert!(!host.has_open_context_menu(&cx));

            // 2. Full 5-layer stack inside `outer_dialog` -> `dlg_pop` -> `dlg_ctx` (opened by `Shift+F10`)
            //    -> `"share"` submenu -> `"export"` submenu, verifying `ArrowRight` / `ArrowLeft`
            //    and 1-layer-per-`Escape` unwinding all the way out!
            let outer_dialog = root.kit_dialog(&cx, ids!(outer_dialog));
            let dlg_pop = root.kit_popover(&cx, ids!(dlg_pop));
            outer_dialog.open(&mut cx);
            cx.redraw_id += 1;
            win.draw(&mut cx, &mut root, 2.0);
            dlg_pop.open(&mut cx);
            cx.redraw_id += 1;
            win.draw(&mut cx, &mut root, 2.0);
            settle_focus(&mut cx, &root);

            let dlg_ctx_w = root.widget(&cx, ids!(dlg_ctx));
            cx.set_key_focus(dlg_ctx_w.area());
            settle_focus(&mut cx, &root);

            // Shift+F10 opens context menu anchored to `dlg_ctx`.
            root.handle_event(
                &mut cx,
                &Event::KeyDown(KeyEvent {
                    key_code: KeyCode::F10,
                    is_repeat: false,
                    modifiers: KeyModifiers {
                        shift: true,
                        ..KeyModifiers::default()
                    },
                    time: 2.0,
                }),
                &mut Scope::empty(),
            );
            cx.redraw_id += 1;
            win.draw(&mut cx, &mut root, 2.0);
            assert_eq!(host.context_menu_depth(), 1);

            // ArrowDown skips disabled+separator -> "share" submenu; ArrowRight enters depth 2.
            root.handle_event(
                &mut cx,
                &key_down(KeyCode::ArrowDown, 2.1),
                &mut Scope::empty(),
            );
            root.handle_event(
                &mut cx,
                &key_down(KeyCode::ArrowRight, 2.2),
                &mut Scope::empty(),
            );
            cx.redraw_id += 1;
            win.draw(&mut cx, &mut root, 2.0);
            assert_eq!(host.context_menu_depth(), 2);

            // ArrowDown in depth 2 skips separator+disabled -> "export" submenu; ArrowRight enters depth 3.
            root.handle_event(
                &mut cx,
                &key_down(KeyCode::ArrowDown, 2.3),
                &mut Scope::empty(),
            );
            root.handle_event(
                &mut cx,
                &key_down(KeyCode::ArrowRight, 2.4),
                &mut Scope::empty(),
            );
            cx.redraw_id += 1;
            win.draw(&mut cx, &mut root, 2.0);
            assert_eq!(host.context_menu_depth(), 3);

            // ArrowLeft pops depth 3 -> depth 2; ArrowRight re-enters depth 3.
            root.handle_event(
                &mut cx,
                &key_down(KeyCode::ArrowLeft, 2.5),
                &mut Scope::empty(),
            );
            cx.redraw_id += 1;
            win.draw(&mut cx, &mut root, 2.0);
            assert_eq!(host.context_menu_depth(), 2);
            root.handle_event(
                &mut cx,
                &key_down(KeyCode::ArrowRight, 2.6),
                &mut Scope::empty(),
            );
            cx.redraw_id += 1;
            win.draw(&mut cx, &mut root, 2.0);
            assert_eq!(host.context_menu_depth(), 3);

            // Escape #1: depth 3 -> depth 2 (Popover and Dialog remain open!).
            root.handle_event(
                &mut cx,
                &key_down(KeyCode::Escape, 3.0),
                &mut Scope::empty(),
            );
            root.handle_event(&mut cx, &key_up(KeyCode::Escape, 3.02), &mut Scope::empty());
            cx.redraw_id += 1;
            win.draw(&mut cx, &mut root, 2.0);
            assert_eq!(host.context_menu_depth(), 2);
            assert!(dlg_pop.is_open());
            assert!(outer_dialog.is_open());

            // Escape #2: depth 2 -> depth 1 (root context menu still open!).
            root.handle_event(
                &mut cx,
                &key_down(KeyCode::Escape, 3.1),
                &mut Scope::empty(),
            );
            root.handle_event(&mut cx, &key_up(KeyCode::Escape, 3.12), &mut Scope::empty());
            cx.redraw_id += 1;
            win.draw(&mut cx, &mut root, 2.0);
            assert_eq!(host.context_menu_depth(), 1);
            assert!(dlg_pop.is_open());
            assert!(outer_dialog.is_open());

            // Escape #3: closes root context menu & restores focus to `dlg_ctx` (Popover and Dialog still open!).
            root.handle_event(
                &mut cx,
                &key_down(KeyCode::Escape, 3.2),
                &mut Scope::empty(),
            );
            root.handle_event(&mut cx, &key_up(KeyCode::Escape, 3.22), &mut Scope::empty());
            settle_focus(&mut cx, &root);
            cx.redraw_id += 1;
            win.draw(&mut cx, &mut root, 2.0);
            assert_eq!(host.context_menu_depth(), 0);
            assert!(!dlg_ctx.is_open(&cx));
            assert!(dlg_pop.is_open());
            assert!(outer_dialog.is_open());
            assert_eq!(cx.key_focus(), dlg_ctx_w.area());

            // Escape #4: closes `dlg_pop` (Dialog still open!).
            root.handle_event(
                &mut cx,
                &key_down(KeyCode::Escape, 3.3),
                &mut Scope::empty(),
            );
            root.handle_event(&mut cx, &key_up(KeyCode::Escape, 3.32), &mut Scope::empty());
            settle_focus(&mut cx, &root);
            cx.redraw_id += 1;
            win.draw(&mut cx, &mut root, 2.0);
            assert!(!dlg_pop.is_open());
            assert!(outer_dialog.is_open());

            // Escape #5: closes `outer_dialog`!
            root.handle_event(
                &mut cx,
                &key_down(KeyCode::Escape, 3.4),
                &mut Scope::empty(),
            );
            root.handle_event(&mut cx, &key_up(KeyCode::Escape, 3.42), &mut Scope::empty());
            settle_focus(&mut cx, &root);
            cx.redraw_id += 1;
            win.draw(&mut cx, &mut root, 2.0);
            assert!(!outer_dialog.is_open());
        });
    }

    #[cfg(feature = "forms")]
    #[test]
    fn combobox_async_race_duplicate_names_row_swap_reject_retry_and_modal_ime_escape() {
        fn build_combo_script(vm: &mut ScriptVm) -> ScriptValue {
            script_eval!(vm, {
                use mod.prelude.widgets.*
                use mod.widgets.*
                use mod.kit.*
                View{
                    width: 680 height: 460 flow: Down padding: 16 spacing: 12
                    before_btn := KitButtonOutline{ text: "Before" }
                    combo := KitComboBox{
                        width: 260
                        a11y_name: "Project owner"
                        controlled: true
                    }
                    async_combo := KitComboBox{
                        width: 260
                        a11y_name: "Async directory"
                        async_mode: true
                    }
                    after_btn := KitButtonOutline{ text: "After" }
                    dlg := KitDialog{
                        title: "Assign reviewer"
                        confirm_text: "Assign"
                        cancel_text: "Cancel"
                        card +: {
                            body +: {
                                dlg_combo := KitComboBox{
                                    width: Fill
                                    a11y_name: "Reviewer"
                                    async_mode: true
                                }
                            }
                        }
                    }
                    host := KitHost{}
                }
            })
        }

        makepad_widgets::test_cx::on_test_cx(|| {
            let mut cx = makepad_widgets::test_cx::checkout_test_cx(register_kit);
            let mut win = HeadlessWindow::new(&mut cx, dvec2(680.0, 460.0));
            let mut root = cx.with_vm(|vm| {
                let val = build_combo_script(vm);
                WidgetRef::script_from_value(vm, val)
            });

            let combo = root.kit_combo_box(&cx, ids!(combo));
            let async_combo = root.kit_combo_box(&cx, ids!(async_combo));
            let dlg = root.kit_dialog(&cx, ids!(dlg));
            let dlg_combo = root.kit_combo_box(&cx, ids!(dlg_combo));
            let host = root.kit_host(&cx, ids!(host));

            // Duplicate IDs dataset must be rejected without corrupting options!
            assert_eq!(
                combo.set_options(
                    &mut cx,
                    vec![
                        SelectOption::new("u7", "Lee"),
                        SelectOption::new("u7", "Duplicate Lee"),
                    ],
                ),
                Err(ComboBoxDatasetError::DuplicateOptionId("u7".to_owned()))
            );

            // Seed duplicate-label options (`u7`: "Lee", `u9`: "Lee") + disabled legacy option.
            assert!(combo
                .set_options(
                    &mut cx,
                    vec![
                        SelectOption::new("u7", "Lee"),
                        SelectOption::new("u9", "Lee"),
                        SelectOption::disabled("u-legacy", "Legacy Owner (Disabled)"),
                        SelectOption::new("u12", "Chen"),
                    ],
                )
                .is_ok());
            let seed_acts = cx.capture_actions(|cx| {
                assert!(combo.set_selected_id(cx, "u7"));
            });
            assert_eq!(
                combo.changed(&seed_acts),
                None,
                "set_selected_id must be echo-free"
            );

            win.draw(&mut cx, &mut root, 2.0);

            // 1. Single Tab-stop contract: `before_btn` -> `combo.input` -> `async_combo.input` -> `after_btn`
            //    (skipping `clear_btn` and `toggle_btn` even when `clear_btn` is visible!).
            assert!(root.widget(&cx, ids!(combo.clear_btn)).visible());
            let before_area = root.widget(&cx, ids!(before_btn)).area();
            let after_area = root.widget(&cx, ids!(after_btn)).area();
            let tab_event = key_down(KeyCode::Tab, 0.1);
            for idx in 0..cx.event_hooks.len() {
                let hook = cx.event_hooks[idx];
                hook(&mut cx, &tab_event);
            }
            let stops = CxDraw::nav_scope_stops(&mut cx, win.draw_list.id());
            assert_eq!(
                stops,
                vec![
                    before_area,
                    combo.input().area(),
                    async_combo.input().area(),
                    after_area,
                ],
                "Tab stops must include strictly one stop per KitComboBox (skipping clear_btn & toggle_btn)"
            );
            let noop = mouse_move(dvec2(0.0, 0.0), 0.12);
            for idx in 0..cx.event_hooks.len() {
                let hook = cx.event_hooks[idx];
                hook(&mut cx, &noop);
            }

            // 2. Duplicate "Lee" (`u7` selected vs `u9` highlighted): semantics distinguish SELECTED vs FOCUSED!
            combo.focus(&mut cx);
            settle_focus(&mut cx, &root);
            let combo_in_w = root.widget(&cx, ids!(combo.input));
            let closed_node = inspect_node::<KitTextInput>(&cx, &combo_in_w);
            assert_eq!(closed_node.role, a11y_tree::Role::ComboBox);
            assert!(closed_node.states.contains(a11y_tree::States::HAS_POPUP));
            assert!(!closed_node.states.contains(a11y_tree::States::EXPANDED));

            // ArrowDown while closed opens popup; next ArrowDown highlights `u9` ("Lee").
            root.handle_event(
                &mut cx,
                &key_down(KeyCode::ArrowDown, 0.4),
                &mut Scope::empty(),
            );
            cx.redraw_id += 1;
            win.draw(&mut cx, &mut root, 2.0);
            assert!(combo.is_open(&cx));
            let open_node = inspect_node::<KitTextInput>(&cx, &combo_in_w);
            assert!(open_node.states.contains(a11y_tree::States::EXPANDED));

            root.handle_event(
                &mut cx,
                &key_down(KeyCode::ArrowDown, 0.5),
                &mut Scope::empty(),
            );
            cx.redraw_id += 1;
            win.draw(&mut cx, &mut root, 2.0);
            assert_eq!(combo.selected_id().as_deref(), Some("u7"));
            assert_eq!(combo.highlighted_id().as_deref(), Some("u9"));

            let mut host_children = Vec::new();
            if let Some(h) = host.borrow() {
                Widget::semantics_parts(&*h, &cx, &mut host_children);
            }
            let opt_u7 = host_children
                .iter()
                .find(|(_, _, n)| n.role == a11y_tree::Role::Option && n.value == "u7")
                .map(|(_, _, n)| n)
                .expect("u7 option a11y node");
            let opt_u9 = host_children
                .iter()
                .find(|(_, _, n)| n.role == a11y_tree::Role::Option && n.value == "u9")
                .map(|(_, _, n)| n)
                .expect("u9 option a11y node");
            assert_eq!(opt_u7.name, "Lee");
            assert_eq!(opt_u9.name, "Lee");
            assert!(opt_u7.states.contains(a11y_tree::States::SELECTED));
            assert!(!opt_u7.states.contains(a11y_tree::States::FOCUSED));
            assert!(!opt_u9.states.contains(a11y_tree::States::SELECTED));
            assert!(opt_u9.states.contains(a11y_tree::States::FOCUSED));

            // 3. Controlled host rejection + grandfathered disabled rollback (`Echoes: 0`)!
            let reject_acts = cx.capture_actions(|cx| {
                root.handle_event(cx, &key_down(KeyCode::ReturnKey, 0.6), &mut Scope::empty());
            });
            cx.redraw_id += 1;
            win.draw(&mut cx, &mut root, 2.0);
            let changed_vec: Vec<_> = reject_acts
                .iter()
                .filter_map(|a| a.as_widget_action())
                .filter_map(|wa| match wa.cast::<KitComboBoxAction>() {
                    KitComboBoxAction::Changed(id) => Some(id),
                    _ => None,
                })
                .collect();
            assert_eq!(
                changed_vec,
                vec!["u9".to_owned()],
                "must emit single Changed intent"
            );
            assert_eq!(
                combo.selected_id().as_deref(),
                Some("u7"),
                "controlled combobox must keep u7 when host rejects u9"
            );
            assert!(!combo.set_selected_id(&mut cx, "u-legacy"));
            let restore_acts = cx.capture_actions(|cx| {
                assert!(combo.restore_selected_id(cx, "u-legacy", None));
            });
            assert_eq!(
                combo.changed(&restore_acts),
                None,
                "restore_selected_id rollback to grandfathered disabled option must emit zero echoes"
            );
            assert_eq!(combo.selected_id().as_deref(), Some("u-legacy"));
            assert_eq!(combo.selected_label(), "Legacy Owner (Disabled)");

            // 4. Async out-of-order `B` before `A` + stale error rejection + mid-click row swap!
            async_combo.focus(&mut cx);
            settle_focus(&mut cx, &root);
            let q_a_acts = cx.capture_actions(|cx| {
                root.handle_event(
                    cx,
                    &Event::TextInput(TextInputEvent {
                        input: "al".to_owned(),
                        replace_last: false,
                        was_paste: false,
                        composition: None,
                        full_state_sync: None,
                        replace_range: None,
                    }),
                    &mut Scope::empty(),
                );
            });
            let ticket_a = async_combo.queried(&q_a_acts).expect("ticket A");
            let q_b_acts = cx.capture_actions(|cx| {
                root.handle_event(
                    cx,
                    &Event::TextInput(TextInputEvent {
                        input: "pha".to_owned(),
                        replace_last: false,
                        was_paste: false,
                        composition: None,
                        full_state_sync: None,
                        replace_range: None,
                    }),
                    &mut Scope::empty(),
                );
            });
            let ticket_b = async_combo.queried(&q_b_acts).expect("ticket B");
            assert!(ticket_b.query_seq > ticket_a.query_seq);

            // B arrives first!
            assert!(async_combo
                .apply_async_results(
                    &mut cx,
                    &ticket_b,
                    vec![
                        SelectOption::new("u1", "Alpha Core"),
                        SelectOption::new("u9", "Alpha Ops"),
                    ],
                )
                .is_ok());
            cx.redraw_id += 1;
            win.draw(&mut cx, &mut root, 2.0);

            // Late A result AND late A error must both be rejected without overwriting B!
            assert!(matches!(
                async_combo.apply_async_results(
                    &mut cx,
                    &ticket_a,
                    vec![SelectOption::new("stale", "Stale Result")],
                ),
                Err(ComboBoxAsyncReject::StaleSequence { .. })
            ));
            assert!(matches!(
                async_combo.apply_async_error(&mut cx, &ticket_a, "Stale timeout", true),
                Err(ComboBoxAsyncReject::StaleSequence { .. })
            ));
            assert_eq!(async_combo.load_state(), ComboBoxLoadState::Idle);
            assert_eq!(async_combo.visible_options().len(), 2);

            // Press MouseDown on row 1 (`u9`), then async refresh swaps row 1 -> `u2` BEFORE MouseUp!
            let row1_rect = host.open_combo_row_rect(1).expect("combo row 1");
            let row1_pt = row1_rect.pos + row1_rect.size * 0.5;
            root.handle_event(&mut cx, &mouse_down(row1_pt, 1.0), &mut Scope::empty());

            // Simulate newer dataset replacing row 1 (`u9` -> `u2`) while finger is held down.
            assert!(async_combo
                .set_options(
                    &mut cx,
                    vec![
                        SelectOption::new("u1", "Alpha Core"),
                        SelectOption::new("u2", "Swapped Stranger"),
                    ],
                )
                .is_ok());
            cx.redraw_id += 1;
            win.draw(&mut cx, &mut root, 2.0);

            let swap_up_acts = cx.capture_actions(|cx| {
                root.handle_event(cx, &mouse_up(row1_pt, 1.04), &mut Scope::empty());
            });
            assert_eq!(
                async_combo.changed(&swap_up_acts),
                None,
                "row swap between MouseDown (u9) and MouseUp (u2) must NEVER commit u2"
            );
            assert_eq!(async_combo.selected_id(), None);

            // 5. Close + Reopen with identical query text issues fresh epoch/ticket,
            //    Async Error + "Retry" click + Clear session isolation + theme reload!
            assert!(async_combo.set_selected_id(&mut cx, "u1"));
            let epoch_before_close = async_combo.instance_epoch();
            async_combo.close(&mut cx);
            async_combo.set_async_mode(&mut cx, true, false);
            let ticket_c = async_combo.open(&mut cx).expect("ticket C");
            assert!(
                ticket_c.instance_epoch > epoch_before_close,
                "closing and reopening with identical query must not reuse prior session epoch"
            );
            assert!(async_combo
                .apply_async_error(&mut cx, &ticket_c, "Directory service unavailable", true)
                .is_ok());
            cx.redraw_id += 1;
            win.draw(&mut cx, &mut root, 2.0);

            let retry_rect = host.open_combo_retry_rect().expect("retry button rect");
            let retry_pt = retry_rect.pos + retry_rect.size * 0.5;
            let retry_acts = cx.capture_actions(|cx| {
                root.handle_event(cx, &mouse_down(retry_pt, 1.2), &mut Scope::empty());
                root.handle_event(cx, &mouse_up(retry_pt, 1.24), &mut Scope::empty());
            });
            let ticket_d = async_combo
                .retry_requested(&retry_acts)
                .expect("RetryRequested ticket");
            assert_eq!(async_combo.queried(&retry_acts), Some(ticket_d.clone()));
            assert!(ticket_d.query_seq > ticket_c.query_seq);

            // User clears via clear button -> bumps epoch, closes popup, invalidates `ticket_d`!
            cx.redraw_id += 1;
            win.draw(&mut cx, &mut root, 2.0);
            let clear_rect = root
                .widget(&cx, ids!(async_combo.clear_btn))
                .area()
                .rect(&cx);
            let clear_pt = clear_rect.pos + clear_rect.size * 0.5;
            let clear_acts = cx.capture_actions(|cx| {
                root.handle_event(cx, &mouse_down(clear_pt, 1.4), &mut Scope::empty());
                root.handle_event(cx, &mouse_up(clear_pt, 1.44), &mut Scope::empty());
            });
            let bumped_epoch = async_combo.cleared(&clear_acts).expect("cleared epoch");
            assert!(bumped_epoch > ticket_d.instance_epoch);
            assert!(!async_combo.is_open(&cx));

            // Late `ticket_d` response after clear must be rejected (`StaleEpoch`) and NEVER reopen popup!
            assert!(matches!(
                async_combo.apply_async_results(
                    &mut cx,
                    &ticket_d,
                    vec![SelectOption::new("ghost", "Ghost Option")],
                ),
                Err(ComboBoxAsyncReject::StaleEpoch { .. })
            ));
            assert!(!async_combo.is_open(&cx));

            // Theme reload (`Light -> Dark -> Light`) preserves runtime state!
            combo.set_invalid(&mut cx, true);
            for theme in [BaseTheme::Dark, BaseTheme::Light] {
                set_base_theme(&mut cx, theme);
                cx.with_vm(|vm| {
                    vm.with_reload(|vm| {
                        makepad_widgets::script_mod(vm);
                        super::script_mod(vm);
                        let reloaded_val = build_combo_script(vm);
                        root.script_apply(vm, &Apply::Rebake, &mut Scope::empty(), reloaded_val);
                    });
                });
                cx.redraw_id += 1;
                win.draw(&mut cx, &mut root, 2.0);
            }
            assert_eq!(combo.selected_id().as_deref(), Some("u-legacy"));
            assert!(combo.invalid());
            assert!(combo.controlled());

            // 6. Modal `KitDialog` + open `KitComboBox` + Chinese IME composition:
            //    - IME `Enter` confirms candidate without committing option or submitting dialog
            //    - 3-step `Escape`: #1 exits IME -> #2 closes combo popup -> #3 closes dialog!
            dlg.open(&mut cx);
            cx.redraw_id += 1;
            win.draw(&mut cx, &mut root, 2.0);
            settle_focus(&mut cx, &root);
            assert!(dlg.is_open());
            assert!(dlg_combo.focused(&cx));

            let dlg_ticket = dlg_combo.open(&mut cx).expect("dlg combo open ticket");
            assert!(dlg_combo
                .apply_async_results(
                    &mut cx,
                    &dlg_ticket,
                    vec![
                        SelectOption::new("r1", "李明 (Li Ming)"),
                        SelectOption::new("r2", "王芳 (Wang Fang)"),
                    ],
                )
                .is_ok());
            cx.redraw_id += 1;
            win.draw(&mut cx, &mut root, 2.0);
            assert!(dlg_combo.is_open(&cx));

            // Start IME preedit "李": Queried is suppressed during preedit!
            let ime_pre1 = cx.capture_actions(|cx| {
                root.handle_event(
                    cx,
                    &Event::TextInput(TextInputEvent {
                        input: "李".to_owned(),
                        replace_last: true,
                        was_paste: false,
                        composition: None,
                        full_state_sync: None,
                        replace_range: None,
                    }),
                    &mut Scope::empty(),
                );
            });
            assert!(dlg_combo.is_composing());
            assert_eq!(dlg_combo.queried(&ime_pre1), None);

            // Press ReturnKey to finalize IME candidate: must NOT commit r1 or close popup or close dialog!
            let ime_enter = cx.capture_actions(|cx| {
                root.handle_event(cx, &key_down(KeyCode::ReturnKey, 2.0), &mut Scope::empty());
            });
            assert!(!dlg_combo.is_composing());
            assert_eq!(dlg_combo.changed(&ime_enter), None);
            assert!(dlg_combo.queried(&ime_enter).is_some());
            assert!(dlg_combo.is_open(&cx));
            assert!(dlg.is_open());

            // Start second IME preedit "明" (`is_composing() == true`) and run 3-step Escape!
            root.handle_event(
                &mut cx,
                &Event::TextInput(TextInputEvent {
                    input: "明".to_owned(),
                    replace_last: true,
                    was_paste: false,
                    composition: None,
                    full_state_sync: None,
                    replace_range: None,
                }),
                &mut Scope::empty(),
            );
            assert!(dlg_combo.is_composing());

            // Escape #1: cancels IME composition ONLY (popup stays open, dialog stays open!).
            root.handle_event(
                &mut cx,
                &key_down(KeyCode::Escape, 2.2),
                &mut Scope::empty(),
            );
            root.handle_event(&mut cx, &key_up(KeyCode::Escape, 2.22), &mut Scope::empty());
            cx.redraw_id += 1;
            win.draw(&mut cx, &mut root, 2.0);
            assert!(!dlg_combo.is_composing());
            assert!(
                dlg_combo.is_open(&cx),
                "1st Escape during IME must leave KitComboBox popup open"
            );
            assert!(dlg.is_open());

            // Escape #2: closes KitComboBox popup ONLY, keeps focus in editor, dialog stays open!
            root.handle_event(
                &mut cx,
                &key_down(KeyCode::Escape, 2.4),
                &mut Scope::empty(),
            );
            root.handle_event(&mut cx, &key_up(KeyCode::Escape, 2.42), &mut Scope::empty());
            settle_focus(&mut cx, &root);
            cx.redraw_id += 1;
            win.draw(&mut cx, &mut root, 2.0);
            assert!(
                !dlg_combo.is_open(&cx),
                "2nd Escape must close KitComboBox popup"
            );
            assert!(dlg_combo.focused(&cx));
            assert!(
                dlg.is_open(),
                "2nd Escape must NOT dismiss the enclosing KitDialog"
            );

            // Escape #3: closes enclosing KitDialog!
            root.handle_event(
                &mut cx,
                &key_down(KeyCode::Escape, 2.6),
                &mut Scope::empty(),
            );
            root.handle_event(&mut cx, &key_up(KeyCode::Escape, 2.62), &mut Scope::empty());
            settle_focus(&mut cx, &root);
            cx.redraw_id += 1;
            win.draw(&mut cx, &mut root, 2.0);
            assert!(!dlg.is_open(), "3rd Escape must close enclosing KitDialog");
        });
    }

    #[cfg(feature = "forms")]
    #[test]
    fn form_scrolls_offscreen_first_invalid_in_focus_order_locks_inflight_preserves_draft_and_rolls_back_zero_echo(
    ) {
        fn build_form_script(vm: &mut ScriptVm) -> ScriptValue {
            script_eval!(vm, {
                use mod.prelude.widgets.*
                use mod.widgets.*
                use mod.kit.*
                View{
                    width: 620 height: 420 flow: Down padding: 12
                    proj_form := KitForm{
                        width: Fill
                        a11y_name: "Create project form"
                        submit_text: "Create project"
                        submitting_text: "Creating..."
                        cancel_text: "Discard"
                        body +: {
                            height: 180
                            clip_x: false
                            clip_y: true
                            scroll_bars: ScrollBars{ show_scroll_x: false show_scroll_y: true }

                            name_field := KitField{
                                label: "Project name"
                                required: true
                                text: "Acme Cloud"
                            }
                            slug_field := KitField{
                                label: "Project slug"
                                required: true
                                text: "acme-cloud"
                            }
                            region_sel := KitSelect{
                                width: Fill
                                a11y_name: "Primary region"
                                option_ids: ["us-east", "eu-legacy", "ap-tokyo"]
                                options: ["US East", "EU Legacy (Deprecated)", "AP Tokyo"]
                                disabled_ids: ["eu-legacy"]
                                selected_id: "eu-legacy"
                            }
                            owner_cb := KitComboBox{
                                width: Fill
                                a11y_name: "Project owner"
                                option_ids: ["u7", "u9", "u-legacy"]
                                options: ["Lee", "Lee", "Legacy Owner (Disabled)"]
                                disabled_ids: ["u-legacy"]
                                selected_id: "u-legacy"
                            }
                            View{ width: Fill height: 140 }
                            quota_num := KitNumberInput{
                                width: Fill
                                a11y_name: "Quota GiB"
                                has_min: true
                                min: 1.0
                                has_max: true
                                max: 100.0
                                step: 1.0
                                value: 25.0
                            }
                        }
                    }
                    host := KitHost{}
                }
            })
        }

        let mut cx = fresh_test_cx();
        let mut win = HeadlessWindow::new(&mut cx, dvec2(620.0, 420.0));
        let mut root = cx.with_vm(|vm| {
            let val = build_form_script(vm);
            WidgetRef::script_from_value(vm, val)
        });
        cx.widget_tree().set_root_widget(root.clone());

        let form = root.kit_form(&cx, ids!(proj_form));
        let name_field = root.kit_field(&cx, ids!(name_field));
        let slug_field = root.kit_field(&cx, ids!(slug_field));
        let region_sel = root.kit_select(&cx, ids!(region_sel));
        let owner_cb = root.kit_combo_box(&cx, ids!(owner_cb));
        let quota_num = root.kit_number_input(&cx, ids!(quota_num));

        let bind_validators = |cx: &mut Cx, form: &KitFormRef| {
            // Register deliberately OUT OF visual focus order (`quota` first, `name` last!)
            // to prove `KitForm` resolves first-invalid strictly in visual/Tab focus order!
            form.register_field(
                cx,
                "quota",
                ids!(quota_num),
                Some(std::rc::Rc::new(|v, _| {
                    let parsed = v.trim().parse::<f64>().ok()?;
                    (!(1.0..=100.0).contains(&parsed))
                        .then(|| "Quota must be between 1 and 100 GiB.".to_owned())
                })),
            );
            form.register_field(cx, "owner", ids!(owner_cb), None);
            form.register_field(cx, "region", ids!(region_sel), None);
            form.register_field(
                cx,
                "slug",
                ids!(slug_field),
                Some(std::rc::Rc::new(|v, _| {
                    let ok = v.len() >= 3
                        && v.chars()
                            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-');
                    (!ok).then(|| "Use 3+ lowercase letters, digits, or hyphens.".to_owned())
                })),
            );
            form.register_field(
                cx,
                "name",
                ids!(name_field),
                Some(std::rc::Rc::new(|v, _| {
                    v.trim()
                        .is_empty()
                        .then(|| "Project name is required.".to_owned())
                })),
            );
        };
        bind_validators(&mut cx, &form);

        win.draw(&mut cx, &mut root, 2.0);
        assert!(!form.is_dirty());
        assert_eq!(form.committed_value("region").as_deref(), Some("eu-legacy"));
        assert_eq!(form.committed_value("owner").as_deref(), Some("u-legacy"));

        // 1. Make top `name_field` invalid ("") AND bottom `quota_num` invalid ("-"), then scroll
        //    `body` all the way to the bottom (`scroll_y = 260`) so `name_field` is COMPLETELY
        //    scrolled out of view above the 180px scroll viewport!
        name_field.input().focus(&mut cx);
        settle_focus(&mut cx, &root);
        name_field.input().set_text_reset(&mut cx, "");
        quota_num.focus(&mut cx);
        settle_focus(&mut cx, &root);
        root.widget(&cx, ids!(quota_num)).set_text(&mut cx, "-");

        let form_body = root.view(&cx, ids!(proj_form.body));
        form_body.set_scroll_pos(&mut cx, dvec2(0.0, 260.0));
        cx.redraw_id += 1;
        win.draw(&mut cx, &mut root, 2.0);

        let before_scroll_y = form_body
            .borrow()
            .and_then(|v| v.scroll_extent())
            .map_or(0.0, |e| e.pos.y);
        assert!(
            before_scroll_y > 120.0,
            "expected form body scrolled near bottom, got {before_scroll_y}"
        );
        assert_eq!(
            name_field.input().area().clipped_rect(&cx).size.y,
            0.0,
            "name_field must be completely clipped out above viewport before submit"
        );

        // Press Enter in `quota_num` (or click Submit): 0 submit tickets, reveals errors, scrolls
        // UP to off-screen `name_field` (FIRST in focus order, ahead of `quota_num`!), and focuses it!
        let bad_submit_acts = cx.capture_actions(|cx| {
            root.handle_event(cx, &key_down(KeyCode::ReturnKey, 1.0), &mut Scope::empty());
            root.handle_event(cx, &key_up(KeyCode::ReturnKey, 1.02), &mut Scope::empty());
        });
        settle_focus(&mut cx, &root);
        cx.redraw_id += 1;
        win.draw(&mut cx, &mut root, 2.0);

        assert_eq!(form.submitted(&bad_submit_acts), None);
        assert_eq!(
            form.validation_failed(&bad_submit_acts).map(|(first, _)| first),
            Some("name".to_owned()),
            "must target first invalid field in focus order ('name'), not registration order ('quota')"
        );
        assert_eq!(cx.key_focus(), name_field.input().area());
        let after_scroll_y = form_body
            .borrow()
            .and_then(|v| v.scroll_extent())
            .map_or(999.0, |e| e.pos.y);
        let name_full_h = name_field.input().area().rect(&cx).size.y;
        let name_clipped_h = name_field.input().area().clipped_rect(&cx).size.y;
        let field_clipped_h = name_field.area().clipped_rect(&cx).size.y;
        assert!(
            after_scroll_y < 24.0
                && field_clipped_h >= 40.0
                && name_full_h > 10.0
                && (name_clipped_h - name_full_h).abs() < 0.5,
            "off-screen first invalid field must be scrolled into view: scroll_y={after_scroll_y}, field_clipped_h={field_clipped_h}, name_clipped_h={name_clipped_h}/{name_full_h}"
        );

        // 2. Fix `name_field` & `quota_num`, pick new `region` & `owner`, then fire rapid Enter
        //    AND double-click Submit -> STRICTLY ONE `Submitted` ticket!
        root.handle_event(
            &mut cx,
            &Event::TextInput(TextInputEvent {
                input: "Nova Studio".to_owned(),
                replace_last: false,
                was_paste: false,
                composition: None,
                full_state_sync: None,
                replace_range: None,
            }),
            &mut Scope::empty(),
        );
        quota_num.set_value(&mut cx, Some(40.0));
        assert!(region_sel.set_selected_id(&mut cx, "us-east"));
        assert!(owner_cb.set_selected_id(&mut cx, "u9"));
        cx.redraw_id += 1;
        win.draw(&mut cx, &mut root, 2.0);

        let submit_btn_rect = root
            .widget(&cx, ids!(proj_form.form_submit_btn))
            .area()
            .rect(&cx);
        let submit_pt = submit_btn_rect.pos + submit_btn_rect.size * 0.5;
        let burst_acts = cx.capture_actions(|cx| {
            root.handle_event(cx, &key_down(KeyCode::ReturnKey, 2.0), &mut Scope::empty());
            root.handle_event(cx, &key_down(KeyCode::ReturnKey, 2.02), &mut Scope::empty());
            root.handle_event(cx, &mouse_down(submit_pt, 2.04), &mut Scope::empty());
            root.handle_event(cx, &mouse_up(submit_pt, 2.06), &mut Scope::empty());
            root.handle_event(cx, &mouse_down(submit_pt, 2.08), &mut Scope::empty());
            root.handle_event(cx, &mouse_up(submit_pt, 2.10), &mut Scope::empty());
        });
        let submitted_tickets: Vec<FormSubmitTicket> = burst_acts
            .iter()
            .filter_map(|a| a.as_widget_action())
            .filter_map(|wa| match wa.cast::<KitFormAction>() {
                KitFormAction::Submitted(t) => Some(t),
                _ => None,
            })
            .collect();
        assert_eq!(
            submitted_tickets.len(),
            1,
            "rapid Enter + double-click Save must emit strictly ONE submit request"
        );
        let ticket1 = submitted_tickets[0].clone();
        assert!(form.is_submitting());

        // 3. Server failure preserves 100% of live drafts, displays form alert + field error,
        //    focuses `slug_field`, and rejects stale stragglers after user edits draft!
        let fail_first = form
            .complete_submit_failure(
                &mut cx,
                &ticket1,
                Some("Handle conflict in organization.".to_owned()),
                &[("slug".to_owned(), "Handle already taken.".to_owned())],
            )
            .expect("ticket1 failure applies");
        settle_focus(&mut cx, &root);
        cx.redraw_id += 1;
        win.draw(&mut cx, &mut root, 2.0);
        assert_eq!(fail_first.as_deref(), Some("slug"));
        assert!(!form.is_submitting());
        assert_eq!(cx.key_focus(), slug_field.input().area());
        assert_eq!(form.draft_value("name").as_deref(), Some("Nova Studio"));
        assert_eq!(
            form.form_error().as_deref(),
            Some("Handle conflict in organization.")
        );

        // User edits `slug` to `"nova-studio"`; stale `ticket1` response must be rejected!
        slug_field.input().set_text_reset(&mut cx, "");
        root.handle_event(
            &mut cx,
            &Event::TextInput(TextInputEvent {
                input: "nova-studio".to_owned(),
                replace_last: false,
                was_paste: false,
                composition: None,
                full_state_sync: None,
                replace_range: None,
            }),
            &mut Scope::empty(),
        );
        assert_eq!(
            form.complete_submit_success(&mut cx, &ticket1),
            Err(FormAsyncReject::NotInFlight)
        );
        assert_eq!(slug_field.text(), "nova-studio");

        // Theme reload preserves form runtime flags and visible error banner!
        for theme in [BaseTheme::Dark, BaseTheme::Light] {
            set_base_theme(&mut cx, theme);
            cx.with_vm(|vm| {
                vm.with_reload(|vm| {
                    makepad_widgets::script_mod(vm);
                    super::script_mod(vm);
                    let reloaded_val = build_form_script(vm);
                    root.script_apply(vm, &Apply::Rebake, &mut Scope::empty(), reloaded_val);
                });
            });
            cx.redraw_id += 1;
            win.draw(&mut cx, &mut root, 2.0);
        }
        assert_eq!(
            form.form_error().as_deref(),
            Some("Handle conflict in organization.")
        );

        // 4. Cancel restores the entire committed snapshot — INCLUDING grandfathered disabled
        //    `"eu-legacy"` (`KitSelect`) and `"u-legacy"` (`KitComboBox`) — with ZERO echo actions!
        let cancel_rect = root
            .widget(&cx, ids!(proj_form.form_cancel_btn))
            .area()
            .rect(&cx);
        let cancel_pt = cancel_rect.pos + cancel_rect.size * 0.5;
        let cancel_acts = cx.capture_actions(|cx| {
            root.handle_event(cx, &mouse_down(cancel_pt, 3.0), &mut Scope::empty());
            root.handle_event(cx, &mouse_up(cancel_pt, 3.03), &mut Scope::empty());
        });
        cx.redraw_id += 1;
        win.draw(&mut cx, &mut root, 2.0);

        assert!(form.cancelled(&cancel_acts).is_some());
        assert!(!form.is_dirty());
        assert_eq!(form.form_error(), None);
        assert_eq!(name_field.text(), "Acme Cloud");
        assert_eq!(slug_field.text(), "acme-cloud");
        assert_eq!(region_sel.selected_id().as_deref(), Some("eu-legacy"));
        assert_eq!(owner_cb.selected_id().as_deref(), Some("u-legacy"));
        assert_eq!(quota_num.value(), Some(25.0));

        // Zero control Changed/Committed echoes during cancel rollback!
        assert_eq!(name_field.changed(&cancel_acts), None);
        assert_eq!(slug_field.changed(&cancel_acts), None);
        assert_eq!(region_sel.changed(&cancel_acts), None);
        assert_eq!(owner_cb.changed(&cancel_acts), None);
        assert_eq!(quota_num.committed(&cancel_acts), None);
        assert_eq!(form.field_changed(&cancel_acts), None);
    }

    #[cfg(feature = "feedback")]
    #[test]
    fn toast_alert_badge_and_progress_enforce_queue_pause_wrap_exact_a11y_and_reduced_motion_halt()
    {
        fn build_feedback_script(vm: &mut ScriptVm) -> ScriptValue {
            script_eval!(vm, {
                use mod.prelude.widgets.*
                use mod.widgets.*
                use mod.kit.*
                View{
                    width: 640 height: 480 flow: Down padding: 12 spacing: 10
                    active_inp := KitTextInput{
                        width: 240
                        a11y_name: "Focused editor"
                        text: "Keep focus here"
                    }
                    View{
                        width: Fill height: Fit flow: Right spacing: 8
                        b_zero_hide := KitBadge{
                            has_count: true
                            count: 0
                            hide_zero: true
                            a11y_prefix: "Hidden unread"
                        }
                        b_zero_show := KitBadgeSecondary{
                            has_count: true
                            count: 0
                            hide_zero: false
                            a11y_prefix: "Queue"
                        }
                        b_over := KitBadgeDestructive{
                            has_count: true
                            count: 100
                            max_count: 99
                            a11y_prefix: "Unread"
                        }
                        b_btn := KitBadgeButton{
                            text: "Plan: Pro"
                        }
                    }
                    alert_info := KitAlertSuccess{
                        title: "Deployment ready"
                        description: "All regional health checks passed."
                        action_text: "Inspect logs"
                        dismissable: true
                    }
                    View{
                        width: 260 height: Fit flow: Down
                        alert_narrow := KitAlertDestructive{
                            title: "配额即将耗尽"
                            description: "窄窗口长中文与 200% 字号下操作按钮自动换行保持可达。"
                            action_text: "立即扩容"
                            dismissable: true
                            font_scale: 2.0
                        }
                    }
                    prog := KitProgress{
                        width: 300
                        label: "Creating project"
                        show_value: true
                        indeterminate: true
                    }
                    toaster := KitToast{
                        max_visible: 2
                    }
                    host := KitHost{}
                }
            })
        }

        let mut cx = fresh_test_cx();
        let mut win = HeadlessWindow::new(&mut cx, dvec2(640.0, 480.0));
        let mut root = cx.with_vm(|vm| {
            let val = build_feedback_script(vm);
            WidgetRef::script_from_value(vm, val)
        });
        cx.widget_tree().set_root_widget(root.clone());

        let active_inp = root.kit_text_input(&cx, ids!(active_inp));
        let b_zero_hide = root.kit_badge(&cx, ids!(b_zero_hide));
        let b_zero_show = root.kit_badge(&cx, ids!(b_zero_show));
        let b_over = root.kit_badge(&cx, ids!(b_over));
        let b_btn = root.kit_badge(&cx, ids!(b_btn));
        let alert_info = root.kit_alert(&cx, ids!(alert_info));
        let alert_narrow = root.kit_alert(&cx, ids!(alert_narrow));
        let prog = root.kit_progress(&cx, ids!(prog));
        let toaster = root.kit_toast(&cx, ids!(toaster));

        win.draw(&mut cx, &mut root, 2.0);
        active_inp.focus(&mut cx);
        settle_focus(&mut cx, &root);
        assert_eq!(cx.key_focus(), active_inp.area());

        // 1. K-025 Badge: HideZero hides, ShowZero renders "0", 100 > 99 renders "99+" visually
        //    while preserving exact "100" in accessible name & value, and static badges never take focus.
        assert_eq!(b_zero_hide.display().map(|d| d.visible), Some(false));
        assert_eq!(
            b_zero_show.display().map(|d| (d.visual_text, d.a11y_label)),
            Some(("0".to_owned(), "Queue: 0".to_owned()))
        );
        assert_eq!(
            b_over.display().map(|d| (d.visual_text, d.a11y_label)),
            Some(("99+".to_owned(), "Unread: 100".to_owned()))
        );
        let over_node =
            inspect_node::<components::badge::KitBadge>(&cx, &root.widget(&cx, ids!(b_over)));
        assert_eq!(root.widget(&cx, ids!(b_over)).text(), "99+");
        assert_eq!(over_node.name.as_str(), "Unread: 100");
        assert_eq!(over_node.value.as_str(), "100");
        assert!(!over_node.states.contains(a11y_tree::States::FOCUSABLE));

        let btn_node =
            inspect_node::<components::badge::KitBadge>(&cx, &root.widget(&cx, ids!(b_btn)));
        assert_eq!(btn_node.role, a11y_tree::Role::Button);
        assert!(btn_node.states.contains(a11y_tree::States::FOCUSABLE));
        let b_pt = root.widget(&cx, ids!(b_btn)).area().rect(&cx).pos + dvec2(18.0, 10.0);
        let b_acts = cx.capture_actions(|cx| {
            root.handle_event(cx, &mouse_down(b_pt, 1.0), &mut Scope::empty());
            root.handle_event(cx, &mouse_up(b_pt, 1.02), &mut Scope::empty());
        });
        assert!(b_btn.clicked(&b_acts));

        // Re-focus active_inp to prove Toast NEVER steals input focus!
        active_inp.focus(&mut cx);
        settle_focus(&mut cx, &root);
        assert_eq!(cx.key_focus(), active_inp.area());

        // 2. K-024 Alert: Polite Status vs Assertive Alert, non-color-only prefix,
        //    non-repeating live announcements across redraws, and narrow/200% action wrap!
        let info_node =
            inspect_node::<components::alert::KitAlert>(&cx, &root.widget(&cx, ids!(alert_info)));
        assert_eq!(info_node.role, a11y_tree::Role::Status);
        assert_eq!(info_node.live, a11y_tree::Live::Polite);
        assert!(info_node.name.starts_with("Success: Deployment ready"));
        assert!(!alert_info.is_action_wrapped());
        assert_eq!(alert_info.announcement_count(), 1);

        let narrow_node =
            inspect_node::<components::alert::KitAlert>(&cx, &root.widget(&cx, ids!(alert_narrow)));
        assert_eq!(narrow_node.role, a11y_tree::Role::Alert);
        assert_eq!(narrow_node.live, a11y_tree::Live::Assertive);
        assert!(narrow_node.name.starts_with("Error: 配额即将耗尽"));
        assert!(alert_narrow.is_action_wrapped());

        // Redrawing unchanged alerts MUST NOT increment announcement_count!
        cx.redraw_id += 1;
        win.draw(&mut cx, &mut root, 2.0);
        assert_eq!(alert_info.announcement_count(), 1);

        // 3. K-026 Progress: indeterminate animates -> 40% -> 100% -> retry with reduced_motion
        //    schedules ZERO continuous redraws (`!cx.new_draw_event.will_redraw()`), and min==max safe!
        assert!(prog.is_indeterminate());
        assert!(cx.new_draw_event.will_redraw());

        prog.set_value(&mut cx, 40.0);
        cx.redraw_id += 1;
        win.draw(&mut cx, &mut root, 2.0);
        let _ = std::mem::take(&mut cx.new_draw_event);
        win.draw(&mut cx, &mut root, 2.0);
        assert!(!cx.new_draw_event.will_redraw());
        assert_eq!(
            inspect_node::<components::progress::KitProgress>(&cx, &root.widget(&cx, ids!(prog)))
                .value
                .as_str(),
            "40%"
        );

        prog.set_value(&mut cx, 100.0);
        cx.redraw_id += 1;
        win.draw(&mut cx, &mut root, 2.0);
        let _ = std::mem::take(&mut cx.new_draw_event);
        win.draw(&mut cx, &mut root, 2.0);
        assert!(prog.is_complete());
        assert!(!cx.new_draw_event.will_redraw());

        // Retry (indeterminate) WITH `reduced_motion: true` -> 0 continuous redraws!
        prog.set_reduced_motion(&mut cx, true);
        prog.set_indeterminate(&mut cx, true);
        cx.redraw_id += 1;
        win.draw(&mut cx, &mut root, 2.0);
        let _ = std::mem::take(&mut cx.new_draw_event);
        win.draw(&mut cx, &mut root, 2.0);
        assert!(
            !cx.new_draw_event.will_redraw(),
            "reduced_motion indeterminate progress must not schedule continuous NextFrame redraws"
        );

        prog.set_bounds(&mut cx, 10.0, 10.0);
        prog.set_value(&mut cx, 10.0);
        assert_eq!(prog.ratio(), Some(1.0));

        // 4. K-023 Toast: dedup, cap=2 + pending FIFO, zero focus theft, hover pause & resume,
        //    same-frame manual close + timeout single removal, theme reload, and timer teardown!
        assert_eq!(
            toaster.show(
                &mut cx,
                ToastSpec::new("t1", "Project created")
                    .with_tone(ToastTone::Success)
                    .with_action("Undo")
                    .with_duration_ms(1_000),
            ),
            ToastEnqueueOutcome::ShownNew
        );
        assert_eq!(
            toaster.show(
                &mut cx,
                ToastSpec::new("t2", "Quota warning")
                    .with_tone(ToastTone::Warning)
                    .with_duration_ms(2_000),
            ),
            ToastEnqueueOutcome::ShownNew
        );
        assert_eq!(
            toaster.show(
                &mut cx,
                ToastSpec::new("t3", "Queued third")
                    .with_tone(ToastTone::Info)
                    .with_duration_ms(1_500),
            ),
            ToastEnqueueOutcome::QueuedPending
        );
        assert_eq!(
            toaster.show(
                &mut cx,
                ToastSpec::new("t1", "Project created (dedup)")
                    .with_tone(ToastTone::Success)
                    .with_action("Undo")
                    .with_duration_ms(1_000),
            ),
            ToastEnqueueOutcome::UpdatedVisible
        );
        assert_eq!(toaster.visible_count(), 2);
        assert_eq!(toaster.pending_count(), 1);
        assert!(toaster.is_timer_active());
        assert_eq!(
            cx.key_focus(),
            active_inp.area(),
            "showing toasts must NEVER steal focus from the user's active input"
        );

        cx.redraw_id += 1;
        win.draw(&mut cx, &mut root, 2.0);

        // Hover over visible toast stack pauses countdown!
        root.handle_event(
            &mut cx,
            &mouse_move(dvec2(600.0, 440.0), 2.0),
            &mut Scope::empty(),
        );
        assert!(toaster.is_paused());
        assert!(!toaster.is_timer_active());
        assert!(toaster.advance_time_ms(&mut cx, 3_000).is_empty());
        assert_eq!(toaster.remaining_ms("t1"), Some(1_000));

        // Leave hover resumes exact remaining duration!
        root.handle_event(
            &mut cx,
            &mouse_move(dvec2(10.0, 10.0), 2.1),
            &mut Scope::empty(),
        );
        assert!(!toaster.is_paused());
        assert!(toaster.is_timer_active());
        assert!(toaster.advance_time_ms(&mut cx, 600).is_empty());
        assert_eq!(toaster.remaining_ms("t1"), Some(400));

        // Theme reload preserves active toast queue and reduced-motion progress!
        set_base_theme(&mut cx, BaseTheme::Dark);
        cx.with_vm(|vm| {
            vm.with_reload(|vm| {
                makepad_widgets::script_mod(vm);
                super::script_mod(vm);
                let reloaded_val = build_feedback_script(vm);
                root.script_apply(vm, &Apply::Rebake, &mut Scope::empty(), reloaded_val);
            });
        });
        set_base_theme(&mut cx, BaseTheme::Light);
        cx.redraw_id += 1;
        win.draw(&mut cx, &mut root, 2.0);
        assert_eq!(toaster.visible_count(), 2);
        assert_eq!(toaster.pending_count(), 1);

        // Same-frame manual close + timeout advance removes `t1` STRICTLY ONCE!
        let race_acts = cx.capture_actions(|cx| {
            assert!(toaster.dismiss(cx, "t1"));
            let _ = toaster.advance_time_ms(cx, 500);
        });
        let dismissed = toaster.dismissed(&race_acts);
        assert_eq!(
            dismissed,
            vec![("t1".to_owned(), ToastDismissReason::ManualClose)],
            "same-frame close + timeout must emit strictly ONE removal for t1"
        );
        assert_eq!(toaster.visible_ids(), vec!["t2", "t3"]);
        assert_eq!(cx.key_focus(), active_inp.area());

        // Teardown on window destroy stops all timers cleanly!
        toaster.teardown(&mut cx);
        assert_eq!(toaster.visible_count(), 0);
        assert_eq!(toaster.pending_count(), 0);
        assert!(!toaster.is_timer_active());
    }

    #[cfg(feature = "workbench")]
    fn build_workbench_b1_script(vm: &mut ScriptVm) -> ScriptValue {
        script_eval!(vm, {
            use mod.prelude.widgets_internal.*
            use mod.widgets.*
            use mod.kit.*

            View{
                width: 800
                height: 600
                flow: Down
                spacing: 12
                clip_x: false
                clip_y: false

                opener_btn := KitButton{ text: "Open Palette" }
                editor_inp := KitTextInput{ width: 280 a11y_name: "Inline editor" text: "Draft" }
                recorder := KitShortcutRecorder{
                    width: 340
                    command_id: "workbench.palette"
                    label: "Palette"
                    a11y_name: "Palette shortcut"
                }
                palette := KitCommandPalette{}
                host := KitHost{}
            }
        })
    }

    #[cfg(feature = "workbench")]
    #[test]
    fn command_palette_and_shortcut_recorder_enforce_scope_disabled_guard_and_conflict_gate() {
        let mut cx = fresh_test_cx();
        let mut win = HeadlessWindow::new(&mut cx, dvec2(800.0, 600.0));
        let mut root = cx.with_vm(|vm| {
            let val = build_workbench_b1_script(vm);
            WidgetRef::script_from_value(vm, val)
        });

        let save_chord = ShortcutChord::primary_char('s').unwrap();
        let def_chord = ShortcutChord::primary_shift_char('p').unwrap();
        let palette = root.kit_command_palette(&cx, ids!(palette));
        palette.set_platform_style(&mut cx, PlatformStyle::Apple);
        palette.set_commands(
            &mut cx,
            vec![
                CommandSpec::new("file.save", "Save Record")
                    .with_group("File")
                    .with_shortcut(save_chord),
                CommandSpec::new("data.export", "Export CSV").with_group("Data"),
                CommandSpec::new("data.delete", "Delete Row")
                    .with_group("Data")
                    .disabled("Read-only view"),
            ],
        );
        palette.bind_window_shortcut("win-a", save_chord, "file.save", "table-a");
        palette.bind_window_shortcut("win-b", save_chord, "file.save", "table-b");

        let recorder = root.kit_shortcut_recorder(&cx, ids!(recorder));
        recorder.set_platform_style(&mut cx, PlatformStyle::Apple);
        recorder.set_registry(Some(palette.registry()));
        recorder.set_bindings(
            &mut cx,
            "workbench.palette",
            Some(def_chord),
            Some(def_chord),
        );

        win.draw(&mut cx, &mut root, 2.0);

        // 1. Focus `opener_btn`, open palette -> focus enters search input; disabling highlighted
        //    `file.save` mid-session blocks Enter execution; Escape restores `opener_btn` focus!
        let opener_area = root.button(&cx, ids!(opener_btn)).area();
        cx.set_key_focus(opener_area);
        settle_focus(&mut cx, &root);
        assert_eq!(cx.key_focus(), opener_area);

        palette.open(&mut cx, "win-a", "row-9");
        cx.redraw_id += 1;
        win.draw(&mut cx, &mut root, 2.0);
        settle_focus(&mut cx, &root);
        assert!(palette.is_open());
        assert_ne!(cx.key_focus(), Area::Empty);
        assert_ne!(cx.key_focus(), opener_area);
        assert!(crate::components::command_palette::is_text_editor_focused(
            &cx
        ));
        assert_eq!(palette.highlighted_id().as_deref(), Some("file.save"));

        // Disable `file.save` AFTER it is already highlighted -> Enter MUST reject!
        assert!(palette.set_command_enabled(
            &mut cx,
            "file.save",
            false,
            Some("Locked".to_owned())
        ));
        let enter_ev = Event::KeyDown(KeyEvent {
            key_code: KeyCode::ReturnKey,
            is_repeat: false,
            modifiers: KeyModifiers::default(),
            time: 1.0,
        });
        let rej_acts = cx.capture_actions(|cx| {
            root.handle_event(cx, &enter_ev, &mut Scope::empty());
        });
        assert!(palette.invoked(&rej_acts).is_none());
        assert_eq!(
            palette.rejected(&rej_acts),
            Some(CommandReject::Disabled {
                command_id: "file.save".to_owned(),
                reason: Some("Locked".to_owned()),
            })
        );
        assert!(palette.is_open());

        // Escape closes palette and restores focus back to `opener_btn`!
        let esc_ev = Event::KeyDown(KeyEvent {
            key_code: KeyCode::Escape,
            is_repeat: false,
            modifiers: KeyModifiers::default(),
            time: 1.1,
        });
        let esc_acts = cx.capture_actions(|cx| {
            root.handle_event(cx, &esc_ev, &mut Scope::empty());
        });
        assert!(palette.dismissed(&esc_acts));
        assert!(!palette.is_open());
        settle_focus(&mut cx, &root);
        assert_eq!(cx.key_focus(), root.button(&cx, ids!(opener_btn)).area());

        // Reopen, step ArrowDown to `data.export`, press Enter -> invokes & restores focus!
        palette.open(&mut cx, "win-a", "row-9");
        cx.redraw_id += 1;
        win.draw(&mut cx, &mut root, 2.0);
        settle_focus(&mut cx, &root);
        assert_eq!(palette.highlighted_id().as_deref(), Some("data.export"));
        let inv_acts = cx.capture_actions(|cx| {
            root.handle_event(cx, &enter_ev, &mut Scope::empty());
        });
        assert_eq!(
            palette.invoked(&inv_acts),
            Some(CommandInvoke::new("data.export", "row-9", "win-a"))
        );
        assert!(!palette.is_open());
        settle_focus(&mut cx, &root);
        assert_eq!(cx.key_focus(), root.button(&cx, ids!(opener_btn)).area());

        // Re-enable `file.save`; verify dual-window shortcut scope resolution AND recorder block!
        assert!(palette.set_command_enabled(&mut cx, "file.save", true, None));
        let cmd_s_ev = Event::KeyDown(KeyEvent {
            key_code: KeyCode::KeyS,
            is_repeat: false,
            modifiers: KeyModifiers {
                logo: true,
                ..Default::default()
            },
            time: 1.2,
        });
        assert_eq!(
            palette.resolve_key_shortcut(&cx, &cmd_s_ev, "win-a", "fallback", false),
            Some(Ok(CommandInvoke::new("file.save", "table-a", "win-a")))
        );
        assert_eq!(
            palette.resolve_key_shortcut(&cx, &cmd_s_ev, "win-b", "fallback", false),
            Some(Ok(CommandInvoke::new("file.save", "table-b", "win-b")))
        );

        // 2. Start recording on `recorder`: pressing `⌘S` MUST NOT invoke `file.save` AND MUST
        //    surface `ConflictDetected`! Cancelling keeps original `⇧⌘P`.
        recorder.start_recording(&mut cx);
        assert!(recorder.is_capturing());
        assert_eq!(
            palette.resolve_key_shortcut(
                &cx,
                &cmd_s_ev,
                "win-a",
                "table-a",
                recorder.is_capturing()
            ),
            Some(Err(CommandReject::BlockedByRecorder))
        );
        let rec_acts = cx.capture_actions(|cx| {
            root.handle_event(cx, &cmd_s_ev, &mut Scope::empty());
        });
        assert!(recorder.conflict_detected(&rec_acts).is_some());
        assert!(recorder.changed(&rec_acts).is_none());
        recorder.cancel_recording(&mut cx);
        assert_eq!(recorder.chord(), Some(def_chord));
        assert_eq!(recorder.display_text(), "⇧⌘P");

        // Theme reload preserves recorder binding & platform formatting!
        set_base_theme(&mut cx, BaseTheme::Dark);
        cx.with_vm(|vm| {
            vm.with_reload(|vm| {
                makepad_widgets::script_mod(vm);
                super::script_mod(vm);
                let reloaded_val = build_workbench_b1_script(vm);
                root.script_apply(vm, &Apply::Rebake, &mut Scope::empty(), reloaded_val);
            });
        });
        set_base_theme(&mut cx, BaseTheme::Light);
        assert_eq!(recorder.chord(), Some(def_chord));
    }

    #[cfg(feature = "workbench")]
    fn build_workbench_b2_script(vm: &mut ScriptVm) -> ScriptValue {
        script_eval!(vm, {
            use mod.prelude.widgets.*
            use mod.kit.*

            View{
                width: 920
                height: 680
                flow: Down
                spacing: 10
                clip_x: false
                clip_y: false

                toolbar := KitToolbar{ window_id: "win-1" target_id: "grid-1" }
                breadcrumb := KitBreadcrumb{}
                tabs := KitTabs{ controlled_close: true }
                split := KitSplitPane{
                    width: 608
                    height: 280
                    ratio: 0.4
                    default_ratio: 0.4
                    min_first_px: 180.0
                    min_second_px: 160.0
                    first: View{
                        width: Fill height: Fill
                        sidebar := KitSidebar{ header_title: "Explorer" }
                    }
                    second: View{
                        width: Fill height: Fill
                        pane_label := KitLabel{ text: "Main Workspace" }
                    }
                }
                host := KitHost{}
            }
        })
    }

    #[cfg(feature = "workbench")]
    #[test]
    fn toolbar_tabs_sidebar_split_pane_and_breadcrumb_enforce_overflow_neighbor_collapse_and_drift_invariants(
    ) {
        let mut cx = fresh_test_cx();
        let mut win = HeadlessWindow::new(&mut cx, dvec2(920.0, 680.0));
        let mut root = cx.with_vm(|vm| {
            let val = build_workbench_b2_script(vm);
            WidgetRef::script_from_value(vm, val)
        });

        let mut reg = CommandRegistry::new();
        reg.set_commands(vec![
            CommandSpec::new("file.save", "Save").with_group("File"),
            CommandSpec::new("data.run", "Run Query").with_group("Data"),
            CommandSpec::new("data.export", "Export CSV").with_group("Data"),
            CommandSpec::new("data.purge", "Purge").disabled("Read-only"),
        ]);

        // 1. K-027 KitToolbar: priority overflow, narrow-to-1-item, restore-without-duplicates
        let tb = root.kit_toolbar(&cx, ids!(toolbar));
        tb.set_commands_and_entries(
            &mut cx,
            reg,
            vec![
                ToolbarEntry::primary("file.save"),
                ToolbarEntry::separator(),
                ToolbarEntry::secondary("data.run", 1),
                ToolbarEntry::secondary("data.export", 2),
                ToolbarEntry::secondary("data.purge", 3),
                ToolbarEntry::secondary("data.export", 2),
            ],
        );

        // 2. K-028 KitTabs: duplicate names isolated by TabId, controlled close gate, right->left->empty
        let tabs = root.kit_tabs(&cx, ids!(tabs));
        tabs.set_tabs(
            &mut cx,
            vec![
                TabSpec::new("t1", "query.sql").closable(true),
                TabSpec::new("t2", "query.sql").closable(true).dirty(true),
                TabSpec::new("t3", "schema.sql").closable(true),
            ],
        );
        assert!(tabs.set_active_id(&mut cx, Some("t2")));

        // 3. K-029 KitSidebar: group + rail collapse preserving selection across theme reload
        let sb = root.kit_sidebar(&cx, ids!(sidebar));
        sb.set_groups(
            &mut cx,
            vec![SidebarGroup::new(
                "data",
                "Datasets",
                vec![
                    SidebarItem::new("overview", "Overview", WorkbenchIcon::Folder),
                    SidebarItem::new("orders", "Orders", WorkbenchIcon::File).with_badge("42"),
                ],
            )
            .with_fallback("overview")],
        );
        assert!(sb.set_selected_id(&mut cx, Some("orders")));

        // 4. K-033 KitBreadcrumb: 20 levels with duplicate long CJK names
        let bc = root.kit_breadcrumb(&cx, ids!(breadcrumb));
        let segs: Vec<BreadcrumbSegment> = (0..20)
            .map(|i| {
                let label = if i % 6 == 2 {
                    "配置中心 — 多区域集群".to_owned()
                } else {
                    format!("dir-{i}")
                };
                BreadcrumbSegment::new(format!("seg-{i}"), label)
            })
            .collect();
        bc.set_segments(&mut cx, segs);

        win.draw(&mut cx, &mut root, 2.0);

        // Toolbar wide vs narrow (110px -> 1 inline + overflow) vs restored (0 duplicates!)
        assert!(!tb.has_overflow());
        assert_eq!(tb.inline_command_ids().len(), 4);
        tb.set_width_limit(&mut cx, Some(110.0));
        cx.redraw_id += 1;
        win.draw(&mut cx, &mut root, 2.0);
        assert!(tb.has_overflow());
        assert_eq!(tb.inline_command_ids(), vec!["file.save".to_owned()]);
        assert_eq!(tb.overflow_command_ids().len(), 3);
        tb.open_overflow_menu(&mut cx);
        cx.redraw_id += 1;
        win.draw(&mut cx, &mut root, 2.0);
        // Escape closes overflow menu cleanly and restores focus to overflow trigger!
        let esc = Event::KeyDown(KeyEvent {
            key_code: KeyCode::Escape,
            is_repeat: false,
            modifiers: KeyModifiers::default(),
            time: 1.0,
        });
        root.handle_event(&mut cx, &esc, &mut Scope::empty());
        settle_focus(&mut cx, &root);
        // Re-open while overflow button has focus, then commit via ReturnKey KeyDown + KeyUp:
        // must invoke command once AND never re-open menu on KeyUp!
        tb.open_overflow_menu(&mut cx);
        cx.redraw_id += 1;
        win.draw(&mut cx, &mut root, 2.0);
        let ret_down = Event::KeyDown(KeyEvent {
            key_code: KeyCode::ReturnKey,
            is_repeat: false,
            modifiers: KeyModifiers::default(),
            time: 1.1,
        });
        let ret_up = Event::KeyUp(KeyEvent {
            key_code: KeyCode::ReturnKey,
            is_repeat: false,
            modifiers: KeyModifiers::default(),
            time: 1.12,
        });
        let ret_acts = cx.capture_actions(|cx| {
            root.handle_event(cx, &ret_down, &mut Scope::empty());
            root.handle_event(cx, &ret_up, &mut Scope::empty());
        });
        assert_eq!(
            tb.invoked(&ret_acts),
            Some(CommandInvoke::new("data.run", "grid-1", "win-1"))
        );
        assert!(
            !root.kit_host(&cx, ids!(host)).has_open_menu(&cx),
            "ReturnKey KeyUp on focused overflow trigger must never re-open the menu"
        );
        tb.set_width_limit(&mut cx, None);
        cx.redraw_id += 1;
        win.draw(&mut cx, &mut root, 2.0);
        assert!(!tb.has_overflow());
        assert_eq!(tb.inline_command_ids().len(), 4);

        // Tabs close sequence: t2 -> t3 (right) -> t1 (left) -> None (empty state)
        let out1 = tabs.confirm_close(&mut cx, "t2").unwrap();
        assert_eq!(out1.next_active_id.as_deref(), Some("t3"));
        let out2 = tabs.confirm_close(&mut cx, "t3").unwrap();
        assert_eq!(out2.next_active_id.as_deref(), Some("t1"));
        let out3 = tabs.confirm_close(&mut cx, "t1").unwrap();
        assert!(out3.entered_empty_state);
        assert!(tabs.is_empty());

        // Sidebar collapse + Dark theme reload + expand preserves `orders`; deletion falls back to `overview`!
        assert_eq!(sb.toggle_group(&mut cx, "data"), Some(true));
        sb.set_collapsed(&mut cx, true);
        set_base_theme(&mut cx, BaseTheme::Dark);
        cx.with_vm(|vm| {
            vm.with_reload(|vm| {
                makepad_widgets::script_mod(vm);
                super::script_mod(vm);
                let reloaded_val = build_workbench_b2_script(vm);
                root.script_apply(vm, &Apply::Rebake, &mut Scope::empty(), reloaded_val);
            });
        });
        set_base_theme(&mut cx, BaseTheme::Light);
        assert!(sb.is_collapsed());
        assert_eq!(sb.selected_id().as_deref(), Some("orders"));
        sb.set_collapsed(&mut cx, false);
        assert_eq!(sb.toggle_group(&mut cx, "data"), Some(false));
        assert_eq!(
            sb.remove_item(&mut cx, "orders"),
            Some(Some("overview".to_owned()))
        );
        assert_eq!(sb.selected_id().as_deref(), Some("overview"));

        // SplitPane min-constraint primary priority & zero shrink/restore drift
        let sp = root.kit_split_pane(&cx, ids!(split));
        let lay_608 = sp.last_layout().unwrap();
        assert!((lay_608.first_px - 240.0).abs() < 1e-6);
        sp.set_constraints(&mut cx, 400.0, 300.0); // 400 + 300 > 600 -> primary gets 400, second gets 200!
        cx.redraw_id += 1;
        win.draw(&mut cx, &mut root, 2.0);
        let lay_tight = sp.last_layout().unwrap();
        assert_eq!(lay_tight.first_px, 400.0);
        assert_eq!(lay_tight.second_px, 200.0);
        sp.set_constraints(&mut cx, 180.0, 160.0);
        cx.redraw_id += 1;
        win.draw(&mut cx, &mut root, 1.25); // Cross-DPI 1.25x draw: zero ratio drift!
        assert!((sp.last_layout().unwrap().first_px - 240.0).abs() < 1e-6);

        // Breadcrumb 20-level collapse + menu open & Escape focus return
        assert!(bc.has_collapsed_ancestors());
        bc.open_collapsed_menu(&mut cx);
        cx.redraw_id += 1;
        win.draw(&mut cx, &mut root, 2.0);
        root.handle_event(&mut cx, &esc, &mut Scope::empty());
    }

    #[cfg(feature = "data")]
    fn build_data_b3_script(vm: &mut ScriptVm) -> ScriptValue {
        script_eval!(vm, {
            use mod.prelude.widgets.*
            use mod.kit.*

            View{
                width: 860
                height: 620
                flow: Right
                spacing: 12
                clip_x: false
                clip_y: false

                tree := KitTreeView{
                    width: 280
                    height: 300
                }
                vlist := KitVirtualList{
                    width: 540
                    height: 288
                }
                host := KitHost{}
            }
        })
    }

    #[cfg(feature = "data")]
    #[test]
    fn virtual_list_and_tree_view_enforce_10k_bounded_mount_anchor_recycle_lazy_stale_and_duplicate_reorder(
    ) {
        let mut cx = fresh_test_cx();
        let mut win = HeadlessWindow::new(&mut cx, dvec2(860.0, 620.0));
        let mut root = cx.with_vm(|vm| {
            let val = build_data_b3_script(vm);
            WidgetRef::script_from_value(vm, val)
        });

        // 1. K-034 KitVirtualList: 10,000 variable-height rows -> strictly <= 18 mounted widgets!
        let vl = root.kit_virtual_list(&cx, ids!(vlist));
        let rows: Vec<VirtualRowSpec> = (0..10_000)
            .map(|i| {
                let mut r = VirtualRowSpec::new(format!("row-{i}"), format!("Event Log #{i}"));
                if i % 4 == 0 {
                    r = r.with_subtitle(
                        "Multi-line diagnostic payload — 变高日志行与迟到媒体尺寸校准测试",
                    );
                }
                if i == 4200 {
                    r = r.with_error("Checksum mismatch on row-4200");
                }
                r
            })
            .collect();
        vl.try_set_rows(&mut cx, rows).unwrap();

        // 2. K-035 KitTreeView: duplicate `"index.sql"` under two folders + lazy `archive` folder!
        let tv = root.kit_tree_view(&cx, ids!(tree));
        tv.try_set_nodes(
            &mut cx,
            vec![
                TreeNodeSpec::folder("svc-auth", None, "auth"),
                TreeNodeSpec::leaf("auth-idx", Some("svc-auth"), "index.sql"),
                TreeNodeSpec::folder("svc-billing", None, "billing"),
                TreeNodeSpec::leaf("bill-idx", Some("svc-billing"), "index.sql"),
                TreeNodeSpec::lazy_folder("svc-archive", None, "archive (lazy)"),
            ],
        )
        .unwrap();
        let _ = tv.expand_node(&mut cx, "svc-auth");
        let _ = tv.expand_node(&mut cx, "svc-billing");
        assert!(tv.set_selected_id(&mut cx, Some("bill-idx")));
        let _ = tv.set_focused_id(&mut cx, Some("bill-idx"));
        assert_eq!(tv.focused_id().as_deref(), Some("bill-idx"));

        win.draw(&mut cx, &mut root, 2.0);
        assert_eq!(vl.total_row_count(), 10_000);
        assert!(
            vl.mounted_row_count() > 0 && vl.mounted_row_count() <= 18,
            "10k KitVirtualList must mount only visible + overscan rows, got {}",
            vl.mounted_row_count()
        );

        // Select & focus `row-4200`, anchor at `(row-4200, 12.0)`, insert at head & grow height above -> anchor stays `(row-4200, 12.0)`!
        assert!(vl.set_selected_id(&mut cx, Some("row-4200")));
        let _ = vl.set_focused_id(&mut cx, Some("row-4200"));
        assert_eq!(vl.focused_id().as_deref(), Some("row-4200"));
        let _ = vl.scroll_to_row_offset(&mut cx, "row-4200", 12.0);
        cx.redraw_id += 1;
        win.draw(&mut cx, &mut root, 2.0);
        assert_eq!(vl.anchor().unwrap().row_id, "row-4200");
        assert!((vl.anchor().unwrap().in_row_offset_px - 12.0).abs() < 0.5);

        vl.try_insert_rows(
            &mut cx,
            0,
            vec![
                VirtualRowSpec::new("head-a", "Inserted Head A"),
                VirtualRowSpec::new("head-b", "Inserted Head B"),
            ],
        )
        .unwrap();
        let _ = vl.record_measured_height(&mut cx, "row-4190", 136.0);
        cx.redraw_id += 1;
        win.draw(&mut cx, &mut root, 2.0);
        assert_eq!(vl.anchor().unwrap().row_id, "row-4200");

        // Scroll far away to `row-9800` so `row-4200` is recycled: inspect semantics tree to prove
        // zero mounted ListItems leak `SELECTED`, `FOCUSED`, or `INVALID`!
        let _ = vl.scroll_row_into_view(&mut cx, "row-9800");
        cx.redraw_id += 1;
        win.draw(&mut cx, &mut root, 2.0);
        assert!(vl.mounted_row_count() <= 18);
        let mut leaked = Vec::new();
        root.children(&mut |_, child| {
            if child
                .borrow::<crate::components::virtual_list::KitVirtualList>()
                .is_some()
            {
                child.children(&mut |_, row_w| {
                    let node = inspect_node::<crate::components::virtual_list::KitVirtualRowWidget>(
                        &cx, &row_w,
                    );
                    if node.states.contains(a11y_tree::States::SELECTED)
                        || node.states.contains(a11y_tree::States::FOCUSED)
                        || node.states.contains(a11y_tree::States::INVALID)
                    {
                        leaked.push((node.value.as_str().to_owned(), node.states));
                    }
                });
            }
        });
        assert!(
            leaked.is_empty(),
            "recycled KitVirtualRowWidget leaked state onto row-9800 window: {leaked:?}"
        );

        // TreeView: reorder `bill-idx` into `svc-auth` -> selection & focus follow `bill-idx`;
        // collapse `svc-auth` -> focus retreats to `svc-auth` while `selected_id` stays `bill-idx`!
        tv.move_node(&mut cx, "bill-idx", Some("svc-auth"), 0)
            .unwrap();
        assert_eq!(tv.selected_id().as_deref(), Some("bill-idx"));
        assert_eq!(tv.focused_id().as_deref(), Some("bill-idx"));
        let _ = tv.collapse_node(&mut cx, "svc-auth");
        assert_eq!(tv.selected_id().as_deref(), Some("bill-idx"));
        assert_eq!(tv.focused_id().as_deref(), Some("svc-auth"));

        // Lazy expand `svc-archive` -> stale epoch discarded, live epoch applied, theme reload preserves selection!
        let lazy_acts = cx.capture_actions(|cx| {
            let _ = tv.expand_node(cx, "svc-archive");
        });
        let (req_id, ep1) = tv
            .load_children_requested(&lazy_acts)
            .expect("lazy load action");
        assert_eq!(req_id, "svc-archive");
        assert_eq!(
            tv.resolve_lazy_children(
                &mut cx,
                "svc-archive",
                ep1 + 99,
                Ok(vec![TreeNodeSpec::leaf("wrong", None, "wrong.sql")]),
            ),
            Ok(false)
        );
        assert_eq!(
            tv.resolve_lazy_children(
                &mut cx,
                "svc-archive",
                ep1,
                Ok(vec![TreeNodeSpec::leaf("arch-1", None, "2025_q4.parquet")]),
            ),
            Ok(true)
        );

        set_base_theme(&mut cx, BaseTheme::Dark);
        cx.with_vm(|vm| {
            vm.with_reload(|vm| {
                makepad_widgets::script_mod(vm);
                super::script_mod(vm);
                let reloaded_val = build_data_b3_script(vm);
                root.script_apply(vm, &Apply::Rebake, &mut Scope::empty(), reloaded_val);
            });
        });
        set_base_theme(&mut cx, BaseTheme::Light);
        cx.redraw_id += 1;
        win.draw(&mut cx, &mut root, 2.0);
        assert_eq!(vl.selected_id().as_deref(), Some("row-4200"));
        assert_eq!(tv.selected_id().as_deref(), Some("bill-idx"));
    }

    #[cfg(feature = "data")]
    fn build_data_b4_script(vm: &mut ScriptVm) -> ScriptValue {
        vm.eval(script! {
            use mod.prelude.widgets.*
            use mod.kit.*

            View{
                width: Fill
                height: Fill
                flow: Down
                spacing: 10.0
                tbl := KitTable{
                    width: 560.0
                    caption: "Active SQL shards"
                }
                grid := KitDataGrid{
                    width: 640.0
                    height: 272.0
                }
                pager := KitPagination{
                    page: 3
                    page_size: 10
                    total_items: 21
                }
                host := KitHost{}
            }
        })
    }

    #[cfg(feature = "data")]
    #[test]
    fn b4_table_10k_x_12_grid_sort_mid_edit_and_pagination_contracts() {
        let mut cx = fresh_test_cx();
        let val = cx.with_vm(build_data_b4_script);
        let mut root = cx.with_vm(|vm| WidgetRef::script_from_value(vm, val));
        cx.widget_tree().set_root_widget(root.clone());

        let mut win = HeadlessWindow::new(&mut cx, dvec2(820.0, 900.0));
        let tbl = root.widget(&cx, ids!(tbl)).as_kit_table();
        let grid = root.widget(&cx, ids!(grid)).as_kit_data_grid();
        let pager = root.widget(&cx, ids!(pager)).as_kit_pagination();

        // 1. Empty table preserves column headers in the semantic tree!
        tbl.set_columns(
            &mut cx,
            vec![
                TableColumnSpec::new("shard", "Shard").with_weight(0.8),
                TableColumnSpec::new("summary", "Summary").with_weight(2.2),
                TableColumnSpec::new("qps", "QPS")
                    .with_weight(0.8)
                    .with_align(TableAlign::Right),
            ],
        );
        win.draw(&mut cx, &mut root, 2.0);
        let mut header_names = Vec::new();
        root.widget(&cx, ids!(tbl)).children(&mut |_, ch| {
            if ch
                .borrow::<crate::components::table::KitTableCellWidget>()
                .is_some()
            {
                let n = inspect_node::<crate::components::table::KitTableCellWidget>(&cx, &ch);
                if n.role == a11y_tree::Role::ColumnHeader {
                    header_names.push(n.name.as_str().to_owned());
                }
            }
        });
        assert_eq!(header_names, vec!["Shard", "Summary", "QPS"]);

        // Populate table with an ultra-long CJK/Latin cell + trailing action button:
        // verify full un-truncated accessible cell value, strict rect non-overlap, and keyboard action!
        let long_summary =
            "Primary analytics shard — 超长多语言描述文本必须严格截断在列内且可读完整语义绝不覆盖右侧按钮";
        tbl.set_rows(
            &mut cx,
            vec![TableRowSpec::new(
                "sh-01",
                vec![
                    "shard-01".to_owned(),
                    long_summary.to_owned(),
                    "14,820".to_owned(),
                ],
            )
            .with_action(TableRowAction::new("inspect", "Inspect"))],
        );
        cx.redraw_id += 1;
        win.draw(&mut cx, &mut root, 2.0);

        let mut summary_cell_rect = None;
        let mut summary_a11y_val = String::new();
        let mut action_btn_ref = None;
        root.widget(&cx, ids!(tbl)).children(&mut |_, ch| {
            if ch
                .borrow::<crate::components::table::KitTableCellWidget>()
                .is_some()
            {
                let n = inspect_node::<crate::components::table::KitTableCellWidget>(&cx, &ch);
                if n.role == a11y_tree::Role::Cell && n.value.as_str() == long_summary {
                    summary_a11y_val = n.value.as_str().to_owned();
                    summary_cell_rect = Some(ch.area().rect(&cx));
                }
            } else if ch.borrow::<Button>().is_some() {
                action_btn_ref = Some(ch);
            }
        });
        assert_eq!(summary_a11y_val, long_summary);
        let cell_r = summary_cell_rect.expect("summary cell rect");
        let btn_w = action_btn_ref.expect("row action button");
        let btn_r = btn_w.area().rect(&cx);
        assert!(
            cell_r.pos.x + cell_r.size.x <= btn_r.pos.x + 0.5,
            "long cell overlapped trailing action button: cell={cell_r:?}, btn={btn_r:?}"
        );
        cx.set_key_focus(btn_w.area());
        settle_focus(&mut cx, &root);
        let tbl_acts = cx.capture_actions(|cx| {
            let kd = Event::KeyDown(KeyEvent {
                key_code: KeyCode::ReturnKey,
                is_repeat: false,
                modifiers: KeyModifiers::default(),
                time: 0.1,
            });
            let ku = Event::KeyUp(KeyEvent {
                key_code: KeyCode::ReturnKey,
                is_repeat: false,
                modifiers: KeyModifiers::default(),
                time: 0.12,
            });
            root.handle_event(cx, &kd, &mut Scope::empty());
            root.handle_event(cx, &ku, &mut Scope::empty());
        });
        assert_eq!(
            tbl.row_action(&tbl_acts),
            Some(("sh-01".to_owned(), "inspect".to_owned()))
        );

        // 2. 10,000 × 12 DataGrid: bounded mounted rows + sort-mid-edit mutates ONLY R42!
        let cols: Vec<GridColumnSpec> = (0..12)
            .map(|c| {
                let spec = GridColumnSpec::new(format!("C{c}"), format!("Col {c}"), 110.0);
                if c == 0 {
                    spec.read_only()
                } else {
                    spec
                }
            })
            .collect();
        grid.try_set_columns(&mut cx, cols).unwrap();
        let rows: Vec<GridRowSpec> = (0..10_000)
            .map(|r| {
                let cells = (0..12)
                    .map(|c| {
                        if c == 1 {
                            format!("{}", 10_000 - r)
                        } else {
                            format!("R{r}_C{c}")
                        }
                    })
                    .collect();
                GridRowSpec::new(format!("R{r}"), cells)
            })
            .collect();
        grid.try_set_rows(&mut cx, rows).unwrap();
        cx.redraw_id += 1;
        win.draw(&mut cx, &mut root, 2.0);
        assert_eq!(grid.total_row_count(), 10_000);
        assert!(
            grid.mounted_row_count() > 0 && grid.mounted_row_count() <= 16,
            "10k × 12 KitDataGrid mounted too many rows: {}",
            grid.mounted_row_count()
        );

        // Begin editing R42/C3 -> sort C1 Ascending (moving R42 off-screen to index 9957 while R9957 sits at index 42)
        // -> redraw -> press Enter on focused editor -> ONLY R42/C3 changes!
        assert_eq!(
            grid.begin_edit(&mut cx, "R42", "C3"),
            Ok(GridCellKey::new("R42", "C3"))
        );
        assert!(grid.update_edit_draft(&mut cx, "COMMITTED_R42_C3"));
        assert!(grid.sort_by(&mut cx, "C1", GridSortDirection::Ascending));
        cx.redraw_id += 1;
        win.draw(&mut cx, &mut root, 2.0);

        let editor_area = grid
            .borrow()
            .unwrap()
            .editor_input
            .as_kit_text_input()
            .borrow()
            .unwrap()
            .area();
        assert!(
            !editor_area.is_empty(),
            "off-screen sorted active editor must stay mounted"
        );
        let commit_acts = cx.capture_actions(|cx| {
            let _ = grid.commit_edit(cx);
        });
        let committed = grid.cell_committed(&commit_acts).expect("CellCommitted");
        assert_eq!(committed.key, GridCellKey::new("R42", "C3"));
        assert_eq!(
            grid.cell_value("R42", "C3").as_deref(),
            Some("COMMITTED_R42_C3")
        );
        assert_eq!(grid.cell_value("R9957", "C3").as_deref(), Some("R9957_C3"));

        // Deleting R41 mid-edit rejects cleanly without touching neighbor!
        grid.begin_edit(&mut cx, "R41", "C3").unwrap();
        grid.update_edit_draft(&mut cx, "DELETED_DRAFT");
        assert!(grid.remove_row(&mut cx, "R41"));
        let rej_acts = cx.capture_actions(|cx| {
            let _ = grid.commit_edit(cx);
        });
        assert_eq!(
            grid.commit_rejected(&rej_acts),
            Some(GridCommitError::RowDeleted("R41".to_owned()))
        );

        // 3. Pagination: 21 items @ 10/page on Page 3 -> delete sole item -> single Page 2 request!
        assert_eq!(pager.page(), 3);
        let pg_acts = cx.capture_actions(|cx| {
            let req = pager
                .reconcile_known_total(cx, 20)
                .expect("page 2 fallback");
            assert_eq!(req.page, 2);
            // Calling again while loading emits zero duplicate requests!
            assert_eq!(pager.reconcile_known_total(cx, 20), None);
        });
        let reqs: Vec<_> = pg_acts
            .filter_widget_actions_cast::<KitPaginationAction>(
                root.widget(&cx, ids!(pager)).widget_uid(),
            )
            .collect();
        assert_eq!(reqs.len(), 1);
        let KitPaginationAction::PageRequested(req) = reqs[0] else {
            panic!("expected PageRequested");
        };
        assert!(!pager.complete_request(&mut cx, req.epoch + 5, 1, 10, Some(20), false));
        let echo_acts = cx.capture_actions(|cx| {
            assert!(pager.complete_request(cx, req.epoch, 2, 10, Some(20), false));
        });
        assert!(pager.page_requested(&echo_acts).is_none());
        assert_eq!(pager.page(), 2);

        // Style reload preserves DataGrid edits and Pagination page!
        set_base_theme(&mut cx, BaseTheme::Dark);
        cx.with_vm(|vm| {
            vm.with_reload(|vm| {
                makepad_widgets::script_mod(vm);
                super::script_mod(vm);
                let reloaded_val = build_data_b4_script(vm);
                root.script_apply(vm, &Apply::Rebake, &mut Scope::empty(), reloaded_val);
            });
        });
        set_base_theme(&mut cx, BaseTheme::Light);
        cx.redraw_id += 1;
        win.draw(&mut cx, &mut root, 2.0);
        assert_eq!(
            grid.cell_value("R42", "C3").as_deref(),
            Some("COMMITTED_R42_C3")
        );
        assert_eq!(pager.page(), 2);
    }

    #[cfg(feature = "feedback")]
    #[test]
    fn b4_empty_state_loading_anti_flash_no_permission_and_clear_filter_focus_return() {
        let mut cx = fresh_test_cx();
        let val = cx.with_vm(|vm| {
            vm.eval(script! {
                use mod.prelude.widgets.*
                use mod.kit.*

                View{
                    width: Fill
                    height: Fill
                    flow: Down
                    spacing: 12.0
                    filter_in := KitTextInput{
                        width: 240.0
                        text: "nonexistent-shard"
                    }
                    empty := KitEmptyState{
                        loading: true
                    }
                }
            })
        });
        let mut root = cx.with_vm(|vm| WidgetRef::script_from_value(vm, val));
        cx.widget_tree().set_root_widget(root.clone());

        let mut win = HeadlessWindow::new(&mut cx, dvec2(640.0, 480.0));
        let filter_w = root.widget(&cx, ids!(filter_in));
        let empty_w = root.widget(&cx, ids!(empty));
        let empty = empty_w.as_kit_empty_state();
        empty.set_focus_return_target(&filter_w);

        // 1. While `loading == true`: zero "No items" copy in semantics, BUSY state set, zero CTA children!
        win.draw(&mut cx, &mut root, 2.0);
        let n_loading =
            inspect_node::<crate::components::empty_state::KitEmptyState>(&cx, &empty_w);
        assert!(n_loading.states.contains(a11y_tree::States::BUSY));
        assert!(!n_loading.name.as_str().contains("No items"));
        let mut loading_children = 0usize;
        empty_w.children(&mut |_, _| loading_children += 1);
        assert_eq!(loading_children, 0);

        // 2. `NoPermission`: strictly zero CTA button even if custom action copy is provided!
        empty.set_loading(&mut cx, false);
        empty.set_kind(&mut cx, EmptyStateKind::NoPermission);
        empty.set_copy(&mut cx, "", "", "Unauthorized Delete");
        cx.redraw_id += 1;
        win.draw(&mut cx, &mut root, 2.0);
        let mut noperm_children = 0usize;
        empty_w.children(&mut |_, _| noperm_children += 1);
        assert_eq!(noperm_children, 0);

        // 3. `FilteredEmpty`: mounts 1 CTA button; pressing Enter emits `ClearFilter` ONCE and returns focus to `filter_in`!
        empty.set_kind(&mut cx, EmptyStateKind::FilteredEmpty);
        empty.set_copy(&mut cx, "", "", "");
        cx.redraw_id += 1;
        win.draw(&mut cx, &mut root, 2.0);
        let mut cta_btn = None;
        empty_w.children(&mut |_, ch| cta_btn = Some(ch));
        let cta = cta_btn.expect("Clear filter CTA button");
        cx.set_key_focus(cta.area());
        settle_focus(&mut cx, &root);

        let acts = cx.capture_actions(|cx| {
            let kd = Event::KeyDown(KeyEvent {
                key_code: KeyCode::ReturnKey,
                is_repeat: false,
                modifiers: KeyModifiers::default(),
                time: 0.2,
            });
            let ku = Event::KeyUp(KeyEvent {
                key_code: KeyCode::ReturnKey,
                is_repeat: false,
                modifiers: KeyModifiers::default(),
                time: 0.22,
            });
            root.handle_event(cx, &kd, &mut Scope::empty());
            root.handle_event(cx, &ku, &mut Scope::empty());
        });
        assert_eq!(
            empty.action_triggered(&acts),
            Some(EmptyStateActionIntent::ClearFilter)
        );
        cx.action(());
        cx.handle_actions();
        assert!(
            filter_w.as_kit_text_input().focused(&cx),
            "ClearFilter must restore keyboard focus to registered filter input"
        );
    }

    #[cfg(feature = "dock")]
    fn build_dock_b5_script(vm: &mut ScriptVm) -> ScriptValue {
        vm.eval(script! {
            use mod.prelude.widgets.*
            use mod.kit.*

            View{
                width: Fill
                height: Fill
                flow: Down
                spacing: 12.0
                dock_a := KitDockLayout{
                    width: 720.0
                    height: 320.0
                    window_id: "win-a"
                    panel_0_id: "editor"
                    panel_0: View{
                        width: Fill height: Fill
                        ed_input := KitTextInput{ width: 220.0 text: "SELECT * FROM orders;" }
                    }
                }
                dock_b := KitDockLayout{
                    width: 720.0
                    height: 220.0
                    window_id: "win-b"
                }
                host := KitHost{}
            }
        })
    }

    #[cfg(feature = "dock")]
    #[test]
    fn b5_dock_layout_save_reopen_missing_plugin_keyboard_menu_and_dual_instance_isolation() {
        let mut cx = fresh_test_cx();
        let val = cx.with_vm(build_dock_b5_script);
        let mut root = cx.with_vm(|vm| WidgetRef::script_from_value(vm, val));
        cx.widget_tree().set_root_widget(root.clone());

        let mut win = HeadlessWindow::new(&mut cx, dvec2(820.0, 720.0));
        let dock_a = root.widget(&cx, ids!(dock_a)).as_kit_dock_layout();
        let dock_b = root.widget(&cx, ids!(dock_b)).as_kit_dock_layout();

        let mk_panels = |include_plugin: bool| {
            let mut v = vec![
                DockPanelSpec::new("files", "Explorer"),
                DockPanelSpec::new("editor", "SQL Editor").pinned_primary(),
                DockPanelSpec::new("table", "Results"),
            ];
            if include_plugin {
                v.push(DockPanelSpec::new("metrics_plugin", "Metrics Plugin"));
            }
            v
        };
        let default_tree = || {
            DockNode::split(
                DockAxis::Horizontal,
                0.26,
                DockNode::tabs(vec!["files"], "files"),
                DockNode::tabs(vec!["editor", "table"], "editor"),
            )
        };
        dock_a.configure(&mut cx, mk_panels(true), "editor", default_tree());
        dock_b.configure(&mut cx, mk_panels(false), "editor", default_tree());
        win.draw(&mut cx, &mut root, 2.0);

        // 1. Split `metrics_plugin` + `table` into a bottom pane on `dock_a` and serialize `schema: 1` JSON!
        dock_a.restore_from_json(
            &mut cx,
            r#"{
              "schema": 1,
              "root": {
                "axis": "horizontal",
                "ratio": 0.25,
                "first": { "tabs": ["files"], "active": "files" },
                "second": {
                  "axis": "vertical",
                  "ratio": 0.62,
                  "first": { "tabs": ["editor"], "active": "editor" },
                  "second": { "tabs": ["metrics_plugin"], "active": "metrics_plugin" }
                }
              }
            }"#,
        );
        let saved_with_plugin = dock_a.to_json_pretty();
        assert!(saved_with_plugin.contains("\"schema\": 1"));
        assert_eq!(dock_a.groups().len(), 3);

        // 2. Simulate reopening after uninstalling `metrics_plugin`:
        //    - Degraded recovery collapses empty bottom branch, keeps core `editor` visible,
        //      preserves `unrecovered_raw_snapshot`, and mounts `"Reset default"` button!
        dock_a.set_panels(&mut cx, mk_panels(false), "editor");
        let rec_acts = cx.capture_actions(|cx| {
            let rep = dock_a.restore_from_json(cx, &saved_with_plugin);
            assert!(rep.degraded);
            assert_eq!(rep.missing_panels, vec!["metrics_plugin".to_owned()]);
            assert_eq!(
                rep.unrecovered_raw_snapshot.as_deref(),
                Some(saved_with_plugin.as_str())
            );
        });
        assert!(dock_a.degraded_recovered(&rec_acts).is_some());
        assert_eq!(dock_a.groups().len(), 2);
        assert!(dock_a.groups().iter().any(|g| g.active == "editor"));

        cx.redraw_id += 1;
        win.draw(&mut cx, &mut root, 2.0);

        // 3. Keyboard alternative (`"Dock ▾"` button -> `KitHost` menu -> `ReturnKey` KeyDown + KeyUp)
        //    and multi-instance isolation (`dock_b` untouched by `dock_a` reset)!
        let _ = dock_b.move_panel(&mut cx, "table", "root.0", DockDropZone::Bottom, 0.4);
        assert_eq!(dock_b.groups().len(), 3);

        let mut dock_menu_btn = None;
        root.widget(&cx, ids!(dock_a)).children(&mut |id, ch| {
            if id != live_id!(recovery_reset_btn)
                && ch.borrow::<Button>().is_some()
                && dock_menu_btn.is_none()
            {
                dock_menu_btn = Some(ch);
            }
        });
        let mbtn = dock_menu_btn.expect("Dock ▾ menu button");
        cx.set_key_focus(mbtn.area());
        settle_focus(&mut cx, &root);

        // Open `Dock ▾` via ReturnKey (KeyDown + KeyUp must NOT immediately close or re-open!)
        let kd = Event::KeyDown(KeyEvent {
            key_code: KeyCode::ReturnKey,
            is_repeat: false,
            modifiers: KeyModifiers::default(),
            time: 0.1,
        });
        let ku = Event::KeyUp(KeyEvent {
            key_code: KeyCode::ReturnKey,
            is_repeat: false,
            modifiers: KeyModifiers::default(),
            time: 0.12,
        });
        root.handle_event(&mut cx, &kd, &mut Scope::empty());
        root.handle_event(&mut cx, &ku, &mut Scope::empty());
        cx.redraw_id += 1;
        win.draw(&mut cx, &mut root, 2.0);
        assert!(
            root.widget(&cx, ids!(host))
                .as_kit_host()
                .has_open_menu(&cx),
            "Dock ▾ keyboard trigger must open KitHost menu"
        );

        // Jump to `End` ("Reset layout to default") and press ReturnKey -> resets `dock_a` ONLY!
        let end_kd = Event::KeyDown(KeyEvent {
            key_code: KeyCode::End,
            is_repeat: false,
            modifiers: KeyModifiers::default(),
            time: 0.2,
        });
        root.handle_event(&mut cx, &end_kd, &mut Scope::empty());
        let reset_acts = cx.capture_actions(|cx| {
            root.handle_event(cx, &kd, &mut Scope::empty());
            root.handle_event(cx, &ku, &mut Scope::empty());
        });
        assert!(dock_a.reset_triggered(&reset_acts).is_some());
        assert!(dock_a.last_recovery().is_none());
        // `dock_b` MUST still have its 3-pane custom layout!
        assert_eq!(dock_b.groups().len(), 3);

        // Theme reload preserves both `dock_a` and `dock_b` split trees!
        set_base_theme(&mut cx, BaseTheme::Dark);
        cx.with_vm(|vm| {
            vm.with_reload(|vm| {
                makepad_widgets::script_mod(vm);
                super::script_mod(vm);
                let reloaded_val = build_dock_b5_script(vm);
                root.script_apply(vm, &Apply::Rebake, &mut Scope::empty(), reloaded_val);
            });
        });
        set_base_theme(&mut cx, BaseTheme::Light);
        cx.redraw_id += 1;
        win.draw(&mut cx, &mut root, 2.0);
        assert_eq!(dock_a.groups().len(), 2);
        assert_eq!(dock_b.groups().len(), 3);
    }

    #[cfg(feature = "forms")]
    fn build_b6_virtual_combo_script(vm: &mut ScriptVm) -> ScriptValue {
        script_eval!(vm, {
            use mod.prelude.widgets_internal.*
            use mod.widgets.*
            use mod.kit.*

            View{
                width: 640
                height: 420
                flow: Down
                padding: 20.0
                cb_10k := KitComboBox{
                    width: 280.0
                    a11y_name: "Ten thousand shard jump"
                }
                host := KitHost{}
            }
        })
    }

    #[cfg(feature = "forms")]
    #[test]
    fn b6_long_combobox_10k_virtual_window_mounts_bounded_rows_under_forms_only() {
        let mut cx = fresh_test_cx();
        let val = cx.with_vm(build_b6_virtual_combo_script);
        let mut root = cx.with_vm(|vm| WidgetRef::script_from_value(vm, val));
        cx.widget_tree().set_root_widget(root.clone());

        let mut win = HeadlessWindow::new(&mut cx, dvec2(640.0, 420.0));

        let cb = root.kit_combo_box(&cx, ids!(cb_10k));
        let opts: Vec<SelectOption> = (0..10_000)
            .map(|i| {
                SelectOption::new(format!("shard_{i:04}"), format!("Shard #{i:04} · 区域节点"))
            })
            .collect();
        cb.set_options(&mut cx, opts).expect("unique 10k options");
        let _ = cb.set_selected_id(&mut cx, "shard_0000");

        win.draw(&mut cx, &mut root, 2.0);
        cb.open(&mut cx);
        cx.redraw_id += 1;
        win.draw(&mut cx, &mut root, 2.0);

        let host_ref = root.widget(&cx, ids!(host)).as_kit_host();
        let mounted_top = host_ref.open_combo_mounted_row_count();
        assert!(
            (8..=20).contains(&mounted_top),
            "10,000-item KitComboBox must mount bounded virtual window at top (8..=20), got {mounted_top}"
        );
        assert!(host_ref.open_combo_row_rect(0).is_some());
        assert!(host_ref.open_combo_row_rect(5_000).is_none());

        // Check semantic parts: bounded `Role::Option` count (`<= 20`) with `set_size == 10_000`!
        let mut parts = Vec::new();
        root.widget(&cx, ids!(host))
            .borrow::<KitHost>()
            .expect("KitHost")
            .semantics_parts(&cx, &mut parts);
        let opt_parts: Vec<_> = parts
            .iter()
            .filter(|(_, _, n)| n.role == makepad_widgets::a11y_tree::Role::Option)
            .collect();
        assert_eq!(opt_parts.len(), mounted_top);
        assert_eq!(opt_parts[0].2.set_size, 10_000);
        assert_eq!(opt_parts[0].2.pos_in_set, 1);

        // Press `End` key -> jumps highlight to `shard_9999` (row 10,000) in `O(1)` and mounts tail window!
        cb.input().focus(&mut cx);
        settle_focus(&mut cx, &root);
        root.handle_event(
            &mut cx,
            &Event::KeyDown(KeyEvent {
                key_code: KeyCode::End,
                is_repeat: false,
                modifiers: KeyModifiers::default(),
                time: 0.2,
            }),
            &mut Scope::empty(),
        );
        cx.redraw_id += 1;
        win.draw(&mut cx, &mut root, 2.0);
        let mounted_tail = host_ref.open_combo_mounted_row_count();
        assert!(
            (8..=20).contains(&mounted_tail),
            "10,000-item KitComboBox at tail must stay bounded (8..=20), got {mounted_tail}"
        );
        assert!(host_ref.open_combo_row_rect(9_999).is_some());

        let commit_acts = cx.capture_actions(|cx| {
            root.handle_event(
                cx,
                &Event::KeyDown(KeyEvent {
                    key_code: KeyCode::ReturnKey,
                    is_repeat: false,
                    modifiers: KeyModifiers::default(),
                    time: 0.3,
                }),
                &mut Scope::empty(),
            );
        });
        assert_eq!(
            cb.changed(&commit_acts).as_deref(),
            Some("shard_9999"),
            "committing virtualized tail option must select shard_9999"
        );
    }

    fn build_b6_dual_host_window_script(vm: &mut ScriptVm) -> ScriptValue {
        script_eval!(vm, {
            use mod.prelude.widgets_internal.*
            use mod.widgets.*
            use mod.kit.*

            View{
                width: 420
                height: 280
                flow: Down
                padding: 16.0
                sel := KitSelect{
                    width: 200.0
                    a11y_name: "Region"
                    option_ids: ["us-east", "eu-central", "ap-tokyo"]
                    options: ["US East", "EU Central", "AP Tokyo"]
                    selected_id: "us-east"
                }
                host := KitHost{}
            }
        })
    }

    #[test]
    fn b6_multi_window_menu_sweep_lock_and_escape_isolation() {
        let mut cx = fresh_test_cx();
        let val_a = cx.with_vm(build_b6_dual_host_window_script);
        let mut root_a = cx.with_vm(|vm| WidgetRef::script_from_value(vm, val_a));
        let val_b = cx.with_vm(build_b6_dual_host_window_script);
        let mut root_b = cx.with_vm(|vm| WidgetRef::script_from_value(vm, val_b));

        // Combine both window subtrees under one root container so global broadcast events
        // (such as `Event::KeyDown(Escape)`) reach both `host_a` and `host_b` simultaneously,
        // matching real multi-window Makepad `Root` dispatch.
        let win_handle_a = WindowHandle::new(&mut cx);
        let win_handle_b = WindowHandle::new(&mut cx);
        let mut hw_a = HeadlessWindow::new(&mut cx, dvec2(420.0, 280.0));
        let mut hw_b = HeadlessWindow::new(&mut cx, dvec2(420.0, 280.0));
        win_handle_a.set_pass(&mut cx, &hw_a.pass);
        win_handle_b.set_pass(&mut cx, &hw_b.pass);

        hw_a.draw(&mut cx, &mut root_a, 2.0);
        hw_b.draw(&mut cx, &mut root_b, 2.0);

        let sel_a = root_a.kit_select(&cx, ids!(sel));
        let sel_b = root_b.kit_select(&cx, ids!(sel));
        let host_a = root_a.widget(&cx, ids!(host)).as_kit_host();
        let host_b = root_b.widget(&cx, ids!(host)).as_kit_host();

        // 1. Open popup menus in BOTH Window A and Window B simultaneously!
        sel_a.open(&mut cx);
        sel_b.open(&mut cx);
        cx.redraw_id += 1;
        hw_a.draw(&mut cx, &mut root_a, 2.0);
        hw_b.draw(&mut cx, &mut root_b, 2.0);
        assert!(host_a.has_open_menu(&cx), "Window A menu must be open");
        assert!(host_b.has_open_menu(&cx), "Window B menu must be open");

        // 2. Focus Window B (`WindowGotFocus(win_b)`) and broadcast `Escape` to BOTH windows!
        //    Only Window B's menu must close; Window A's menu must remain open!
        let focus_b = Event::WindowGotFocus(win_handle_b.window_id());
        for hook in cx.event_hooks.clone() {
            hook(&mut cx, &focus_b);
        }
        let esc_kd = Event::KeyDown(KeyEvent {
            key_code: KeyCode::Escape,
            is_repeat: false,
            modifiers: KeyModifiers::default(),
            time: 0.2,
        });
        for hook in cx.event_hooks.clone() {
            hook(&mut cx, &esc_kd);
        }
        root_a.handle_event(&mut cx, &esc_kd, &mut Scope::empty());
        root_b.handle_event(&mut cx, &esc_kd, &mut Scope::empty());
        cx.redraw_id += 1;
        hw_a.draw(&mut cx, &mut root_a, 2.0);
        hw_b.draw(&mut cx, &mut root_b, 2.0);

        assert!(
            host_a.has_open_menu(&cx),
            "Escape in focused Window B must NOT close unfocused Window A's open menu"
        );
        assert!(
            !host_b.has_open_menu(&cx),
            "Escape in focused Window B must close Window B's open menu"
        );

        // 3. Re-open Window B's menu (so `host_b` pushes its `sweep_lock` on top of `cx`),
        //    then send a primary click onto row 1 ("EU Central") inside Window A!
        //    Foreign-window `sweep_lock` parking must allow Window A's click to select `"eu-central"`
        //    without closing or disturbing Window B's open menu!
        sel_b.open(&mut cx);
        cx.redraw_id += 1;
        hw_a.draw(&mut cx, &mut root_a, 2.0);
        hw_b.draw(&mut cx, &mut root_b, 2.0);
        assert!(host_b.has_open_menu(&cx));

        let row1_a = host_a.open_menu_row_rect(1).expect("Window A row 1 rect");
        let pt_a = dvec2(
            row1_a.pos.x + row1_a.size.x * 0.5,
            row1_a.pos.y + row1_a.size.y * 0.5,
        );
        let md_a = Event::MouseDown(MouseDownEvent {
            abs: pt_a,
            button: MouseButton::PRIMARY,
            window_id: win_handle_a.window_id(),
            modifiers: KeyModifiers::default(),
            handled: std::cell::Cell::new(Area::Empty),
            time: 0.4,
        });
        let mu_a = Event::MouseUp(MouseUpEvent {
            abs: pt_a,
            button: MouseButton::PRIMARY,
            window_id: win_handle_a.window_id(),
            modifiers: KeyModifiers::default(),
            time: 0.45,
        });
        cx.widget_tree().set_root_widget(root_a.clone());
        for hook in cx.event_hooks.clone() {
            hook(&mut cx, &md_a);
        }
        root_a.handle_event(&mut cx, &md_a, &mut Scope::empty());
        for hook in cx.event_hooks.clone() {
            hook(&mut cx, &mu_a);
        }
        root_a.handle_event(&mut cx, &mu_a, &mut Scope::empty());

        cx.redraw_id += 1;
        hw_a.draw(&mut cx, &mut root_a, 2.0);
        hw_b.draw(&mut cx, &mut root_b, 2.0);
        assert!(
            !host_a.has_open_menu(&cx),
            "Clicking option in Window A must commit and close Window A's menu"
        );
        assert!(
            host_b.has_open_menu(&cx),
            "Window B's menu and sweep_lock must stay completely intact"
        );
    }

    #[cfg(feature = "graph")]
    #[test]
    fn c1_canvas_viewport_and_graph_controls_enforce_rebased_precision_corner_zoom_nested_hit_and_input_focus_guard(
    ) {
        use crate::prelude::*;

        let mut cx = fresh_test_cx();
        let mut root = cx.with_vm(|vm| {
            let val = vm.eval(script! {
                use mod.prelude.widgets.*
                use mod.widgets.*
                use mod.kit.*

                View{
                    width: 820.0
                    height: 560.0
                    flow: Down
                    padding: Inset{left: 112.0 top: 64.0 right: 24.0 bottom: 24.0}
                    spacing: 12.0
                    clip_x: false
                    clip_y: false

                    note_input := KitTextInput{
                        width: 240.0
                        a11y_name: "Graph filter note"
                        text: "probe"
                    }
                    controls := KitGraphControls{}
                    nested_panel := View{
                        width: 640.0
                        height: 360.0
                        padding: Inset{left: 28.0 top: 18.0 right: 0.0 bottom: 0.0}
                        clip_x: false
                        clip_y: false
                        viewport := KitCanvasViewport{
                            width: 600.0
                            height: 320.0
                        }
                    }
                    host := KitHost{}
                }
            });
            WidgetRef::script_from_value(vm, val)
        });
        cx.widget_tree().set_root_widget(root.clone());
        let mut hw = HeadlessWindow::new(&mut cx, dvec2(820.0, 560.0));

        let vp = root.kit_canvas_viewport(&cx, ids!(viewport));
        let ctrls = root.kit_graph_controls(&cx, ids!(controls));
        let note_input = root.kit_text_input(&cx, ids!(note_input));

        // 1. Seed C1 scene inside nested offset panel (`origin != (0, 0)`):
        vp.set_scene(&mut cx, sample_c1_comparison_scene(WorldPoint::ZERO));
        ctrls.sync_from_viewport(&mut cx, &vp);
        hw.draw(&mut cx, &mut root, 2.0);

        let live_rect = vp.live_screen_rect(&cx);
        assert!(
            (live_rect.x - 140.0).abs() < 0.5 && (live_rect.y - 174.0).abs() < 0.5,
            "Nested viewport screen origin must reflect outer + inner offsets, got {live_rect:?}"
        );

        // 2. 4-corner cursor anchor zoom preserves exact world point under cursor:
        for corner in [
            ScreenPoint::new(live_rect.x, live_rect.y),
            ScreenPoint::new(live_rect.x + live_rect.w, live_rect.y),
            ScreenPoint::new(live_rect.x, live_rect.y + live_rect.h),
            ScreenPoint::new(live_rect.x + live_rect.w, live_rect.y + live_rect.h),
        ] {
            let w_before = vp.world_at_screen(&cx, corner);
            let change = vp
                .execute_command(
                    &mut cx,
                    ViewportCommand::ZoomTo {
                        zoom: 1.75,
                        anchor: Some(corner),
                    },
                )
                .expect("ZoomTo");
            assert_eq!(change.kind, ViewportChangeKind::AnchorZoom);
            hw.draw(&mut cx, &mut root, 2.0);
            let w_after = vp.world_at_screen(&cx, corner);
            assert!(
                w_before.distance_to(w_after) < 1e-6,
                "Corner {corner:?} world point drifted across anchor zoom: {w_before:?} -> {w_after:?}"
            );
            let _ = vp.execute_command(&mut cx, ViewportCommand::Reset);
            hw.draw(&mut cx, &mut root, 2.0);
        }

        // 3. Wheel pan vs Cmd/Ctrl+Wheel anchor zoom distinction + hit-vs-draw parity:
        let fit_res = vp
            .execute_command(&mut cx, ViewportCommand::FitAll)
            .expect("FitAll");
        assert_eq!(fit_res.kind, ViewportChangeKind::Fit);
        ctrls.sync_from_viewport(&mut cx, &vp);
        hw.draw(&mut cx, &mut root, 2.0);

        let pan_before = vp.camera_state();
        let scroll_pan = Event::Scroll(makepad_platform::event::ScrollEvent {
            window_id: WindowId(0, 1),
            abs: dvec2(live_rect.x + 200.0, live_rect.y + 120.0),
            scroll: dvec2(30.0, -18.0),
            is_mouse: true,
            modifiers: KeyModifiers::default(),
            handled_x: std::cell::Cell::new(false),
            handled_y: std::cell::Cell::new(false),
            time: 0.1,
            phase: Default::default(),
        });
        let pan_actions = cx.capture_actions(|cx| {
            root.handle_event(cx, &scroll_pan, &mut Scope::empty());
        });
        assert!(vp.viewport_changed(&pan_actions).is_some());
        let pan_after = vp.camera_state();
        assert!((pan_after.pan_x - (pan_before.pan_x - 30.0)).abs() < 1e-6);
        assert!((pan_after.pan_y - (pan_before.pan_y + 18.0)).abs() < 1e-6);
        assert!((pan_after.zoom - pan_before.zoom).abs() < 1e-9);

        let zoom_anchor = dvec2(live_rect.x + 120.0, live_rect.y + 90.0);
        let anchor_w0 = vp.world_at_screen(&cx, ScreenPoint::new(zoom_anchor.x, zoom_anchor.y));
        let scroll_zoom = Event::Scroll(makepad_platform::event::ScrollEvent {
            window_id: WindowId(0, 1),
            abs: zoom_anchor,
            scroll: dvec2(0.0, -40.0),
            is_mouse: true,
            modifiers: KeyModifiers {
                control: true,
                ..KeyModifiers::default()
            },
            handled_x: std::cell::Cell::new(false),
            handled_y: std::cell::Cell::new(false),
            time: 0.2,
            phase: Default::default(),
        });
        let zoom_actions = cx.capture_actions(|cx| {
            root.handle_event(cx, &scroll_zoom, &mut Scope::empty());
        });
        ctrls.sync_actions(&mut cx, &zoom_actions, &vp);
        hw.draw(&mut cx, &mut root, 2.0);
        assert!(vp.camera_state().zoom > pan_after.zoom);
        let anchor_w1 = vp.world_at_screen(&cx, ScreenPoint::new(zoom_anchor.x, zoom_anchor.y));
        assert!(anchor_w0.distance_to(anchor_w1) < 1e-6);

        // Hit-test the visible drawn node `n-norm` at its exact post-zoom screen center,
        // and verify that `n-sink` (pushed outside the right clip edge by left-anchored zoom) is clipped!
        let norm_rect = vp
            .node_screen_rect(&cx, "n-norm")
            .expect("n-norm screen rect");
        let norm_pt = dvec2(
            norm_rect.x + norm_rect.w * 0.5,
            norm_rect.y + norm_rect.h * 0.5,
        );
        assert!(
            norm_pt.x > live_rect.x && norm_pt.x < live_rect.x + live_rect.w,
            "n-norm center {norm_pt:?} must lie inside viewport {live_rect:?}"
        );
        let click_actions = cx.capture_actions(|cx| {
            root.handle_event(
                cx,
                &Event::MouseDown(MouseDownEvent {
                    abs: norm_pt,
                    button: MouseButton::PRIMARY,
                    window_id: WindowId(0, 1),
                    modifiers: KeyModifiers::default(),
                    handled: std::cell::Cell::new(Area::Empty),
                    time: 0.3,
                }),
                &mut Scope::empty(),
            );
            root.handle_event(
                cx,
                &Event::MouseUp(MouseUpEvent {
                    abs: norm_pt,
                    button: MouseButton::PRIMARY,
                    window_id: WindowId(0, 1),
                    modifiers: KeyModifiers::default(),
                    time: 0.35,
                }),
                &mut Scope::empty(),
            );
        });
        assert_eq!(
            vp.node_clicked(&click_actions).as_deref(),
            Some("n-norm"),
            "Clicking exact drawn screen rect inside nested zoomed viewport must hit `n-norm`"
        );

        // 4. Far-world `±10^9` projection & hit-testing + `0×0` collapsed viewport finite matrix:
        let far_origin = WorldPoint::new(1_000_000_000.0, -500_000_000.0);
        vp.set_scene(&mut cx, sample_c1_comparison_scene(far_origin));
        let _ = vp.execute_command(&mut cx, ViewportCommand::FitAll);
        hw.draw(&mut cx, &mut root, 2.0);
        assert!(vp.last_matrix_is_finite());
        let far_cam = vp.live_camera(&cx);
        let far_err = far_cam
            .drawn_screen_via_f32(far_origin)
            .distance_to(far_cam.screen_at(far_origin));
        assert!(
            far_err <= 1.0 / 16.0,
            "±10^9 drawn screen error must stay <= 1/16 lpx, got {far_err}"
        );

        // Collapse nested viewport to 0×0: matrix must remain finite, no NaN/Inf!
        let mut collapsed_hw = HeadlessWindow::new(&mut cx, dvec2(0.0, 0.0));
        cx.redraw_id += 1;
        collapsed_hw.draw(&mut cx, &mut root, 2.0);
        assert!(vp.last_matrix_is_finite());
        cx.redraw_id += 1;
        hw.draw(&mut cx, &mut root, 2.0);
        ctrls.sync_from_viewport(&mut cx, &vp);
        hw.draw(&mut cx, &mut root, 2.0);

        // Focus `note_input` and press `=`, `-`, `0`, `f`, `s` -> 0 commands dispatched!
        cx.set_key_focus(note_input.area());
        settle_focus(&mut cx, &root);
        for kc in [
            KeyCode::Equals,
            KeyCode::Minus,
            KeyCode::Key0,
            KeyCode::KeyF,
            KeyCode::KeyS,
        ] {
            let acts = cx.capture_actions(|cx| {
                root.handle_event(
                    cx,
                    &Event::KeyDown(KeyEvent {
                        key_code: kc,
                        is_repeat: false,
                        modifiers: KeyModifiers::default(),
                        time: 0.5,
                    }),
                    &mut Scope::empty(),
                );
            });
            assert!(
                ctrls.command_triggered(&acts).is_none(),
                "Focused text input must block graph shortcut {kc:?}"
            );
        }
        assert_eq!(ctrls.dispatch_counts().0, 0);

        // Clear text-input focus: keyboard `=` and mouse click on `zoom_in_btn` both enter `dispatch_command`!
        cx.set_key_focus(Area::Empty);
        settle_focus(&mut cx, &root);
        let key_acts = cx.capture_actions(|cx| {
            root.handle_event(
                cx,
                &Event::KeyDown(KeyEvent {
                    key_code: KeyCode::Equals,
                    is_repeat: false,
                    modifiers: KeyModifiers::default(),
                    time: 0.6,
                }),
                &mut Scope::empty(),
            );
        });
        assert_eq!(
            ctrls.command_triggered(&key_acts),
            Some(GraphControlCommand::ZoomIn)
        );
        ctrls.sync_actions(&mut cx, &key_acts, &vp);
        hw.draw(&mut cx, &mut root, 2.0);

        let zin_btn = root.widget(&cx, ids!(controls.zoom_in_btn));
        let zin_rect = crate::components::host::resolved_area_rect(&cx, zin_btn.area())
            .expect("zoom_in_btn rect");
        let zin_pt = dvec2(
            zin_rect.pos.x + zin_rect.size.x * 0.5,
            zin_rect.pos.y + zin_rect.size.y * 0.5,
        );
        let mouse_acts = cx.capture_actions(|cx| {
            root.handle_event(
                cx,
                &Event::MouseDown(MouseDownEvent {
                    abs: zin_pt,
                    button: MouseButton::PRIMARY,
                    window_id: WindowId(0, 1),
                    modifiers: KeyModifiers::default(),
                    handled: std::cell::Cell::new(Area::Empty),
                    time: 0.7,
                }),
                &mut Scope::empty(),
            );
            root.handle_event(
                cx,
                &Event::MouseUp(MouseUpEvent {
                    abs: zin_pt,
                    button: MouseButton::PRIMARY,
                    window_id: WindowId(0, 1),
                    modifiers: KeyModifiers::default(),
                    time: 0.75,
                }),
                &mut Scope::empty(),
            );
        });
        assert_eq!(
            ctrls.command_triggered(&mouse_acts),
            Some(GraphControlCommand::ZoomIn)
        );
        let (shared_cnt, mouse_cnt, key_cnt, _) = ctrls.dispatch_counts();
        assert_eq!((shared_cnt, mouse_cnt, key_cnt), (2, 1, 1));

        // Max zoom disables `zoom_in_btn`, empty selection disables `fit_sel_btn`, empty graph `FitAll` resets cleanly!
        let _ = vp.execute_command(
            &mut cx,
            ViewportCommand::ZoomTo {
                zoom: DEFAULT_MAX_VIEWPORT_ZOOM,
                anchor: None,
            },
        );
        vp.set_selected_ids(&mut cx, &[]);
        ctrls.sync_from_viewport(&mut cx, &vp);
        hw.draw(&mut cx, &mut root, 2.0);
        assert!(root.widget(&cx, ids!(controls.zoom_in_btn)).disabled(&cx));
        assert!(root.widget(&cx, ids!(controls.fit_sel_btn)).disabled(&cx));

        vp.set_scene(&mut cx, ViewportScene::default());
        let empty_fit = vp
            .execute_command(&mut cx, ViewportCommand::FitAll)
            .expect("empty FitAll");
        assert_eq!(empty_fit.kind, ViewportChangeKind::ResetEmpty);
    }

    #[cfg(feature = "graph")]
    #[test]
    fn c2_node_graph_and_minimap_enforce_hit_priority_single_commit_100_moves_aborts_hyperedge_and_one_way_nav(
    ) {
        let mut cx = fresh_test_cx();
        let mut root = cx.with_vm(|vm| {
            let val = vm.eval(script! {
                use mod.prelude.widgets.*
                use mod.widgets.*
                use mod.kit.*

                View{
                    width: 1040.0
                    height: 620.0
                    flow: Down
                    padding: 16.0
                    spacing: 12.0
                    clip_x: false
                    clip_y: false
                    controls := KitGraphControls{}
                    row := View{
                        width: Fill
                        height: Fill
                        flow: Right
                        spacing: 12.0
                        clip_x: false
                        clip_y: false
                        graph := KitNodeGraph{
                            width: 780.0
                            height: 510.0
                        }
                        minimap := KitMiniMap{
                            width: 196.0
                            height: 136.0
                        }
                    }
                    host := KitHost{}
                }
            });
            WidgetRef::script_from_value(vm, val)
        });
        cx.widget_tree().set_root_widget(root.clone());
        let mut hw = HeadlessWindow::new(&mut cx, dvec2(1040.0, 620.0));

        let graph = root.kit_node_graph(&cx, ids!(graph));
        let minimap = root.kit_mini_map(&cx, ids!(minimap));
        let controls = root.kit_graph_controls(&cx, ids!(controls));

        let mut doc = sample_c2_node_graph_document(WorldPoint::ZERO);
        let setup_acts = cx.capture_actions(|cx| {
            assert!(graph.set_document(cx, doc.clone()).is_none());
            minimap.sync_from_node_graph(cx, &graph);
            controls.sync_from_node_graph(cx, &graph);
        });
        assert!(
            setup_acts.is_empty(),
            "programmatic setup must be echo-free"
        );
        hw.draw(&mut cx, &mut root, 2.0);
        cx.capture_actions(|cx| {
            let _ = graph.execute_viewport_command(cx, ViewportCommand::FitAll);
            minimap.sync_from_node_graph(cx, &graph);
            controls.sync_from_node_graph(cx, &graph);
        });
        hw.draw(&mut cx, &mut root, 2.0);

        // 1. Explicit hit priority on real drawn screen coordinates:
        // Clicking `n-norm.norm_out` port on the right border of `n-norm` begins a port connection
        // rather than dragging `n-norm` (`Port > Node > Edge/Hyperedge > Background`).
        let norm_out_pt = graph
            .port_screen_point(&cx, "n-norm", "norm_out")
            .expect("n-norm.norm_out screen point");
        let self_in_pt = graph
            .port_screen_point(&cx, "n-norm", "in_rows")
            .expect("n-norm.in_rows screen point");
        let self_loop_acts = cx.capture_actions(|cx| {
            root.handle_event(
                cx,
                &Event::MouseDown(MouseDownEvent {
                    abs: dvec2(norm_out_pt.x, norm_out_pt.y),
                    button: MouseButton::PRIMARY,
                    window_id: WindowId(0, 1),
                    modifiers: KeyModifiers::default(),
                    handled: Cell::new(Area::Empty),
                    time: 0.1,
                }),
                &mut Scope::empty(),
            );
            root.handle_event(
                cx,
                &Event::MouseMove(MouseMoveEvent {
                    abs: dvec2(self_in_pt.x, self_in_pt.y),
                    lock_delta: Vec2d::default(),
                    window_id: WindowId(0, 1),
                    modifiers: KeyModifiers::default(),
                    handled: Cell::new(Area::Empty),
                    time: 0.15,
                }),
                &mut Scope::empty(),
            );
            root.handle_event(
                cx,
                &Event::MouseUp(MouseUpEvent {
                    abs: dvec2(self_in_pt.x, self_in_pt.y),
                    button: MouseButton::PRIMARY,
                    window_id: WindowId(0, 1),
                    modifiers: KeyModifiers::default(),
                    time: 0.2,
                }),
                &mut Scope::empty(),
            );
        });
        assert!(graph.move_commit_requested(&self_loop_acts).is_none());
        let (_, _, reject_reason) = graph
            .connect_rejected(&self_loop_acts)
            .expect("self-loop must be rejected with explicit reason");
        assert_eq!(reject_reason, GraphConnectReject::SelfLoop);

        // Cycle rejection (`n-sink.feedback -> n-norm.in_rows` closes DAG cycle `n-norm -> n-sink -> n-norm`):
        let sink_out_pt = graph
            .port_screen_point(&cx, "n-sink", "feedback")
            .expect("n-sink.feedback");
        let norm_rows_pt = graph
            .port_screen_point(&cx, "n-norm", "in_rows")
            .expect("n-norm.in_rows");
        let cycle_acts = cx.capture_actions(|cx| {
            root.handle_event(
                cx,
                &Event::MouseDown(MouseDownEvent {
                    abs: dvec2(sink_out_pt.x, sink_out_pt.y),
                    button: MouseButton::PRIMARY,
                    window_id: WindowId(0, 1),
                    modifiers: KeyModifiers::default(),
                    handled: Cell::new(Area::Empty),
                    time: 0.25,
                }),
                &mut Scope::empty(),
            );
            root.handle_event(
                cx,
                &Event::MouseMove(MouseMoveEvent {
                    abs: dvec2(norm_rows_pt.x, norm_rows_pt.y),
                    lock_delta: Vec2d::default(),
                    window_id: WindowId(0, 1),
                    modifiers: KeyModifiers::default(),
                    handled: Cell::new(Area::Empty),
                    time: 0.3,
                }),
                &mut Scope::empty(),
            );
            root.handle_event(
                cx,
                &Event::MouseUp(MouseUpEvent {
                    abs: dvec2(norm_rows_pt.x, norm_rows_pt.y),
                    button: MouseButton::PRIMARY,
                    window_id: WindowId(0, 1),
                    modifiers: KeyModifiers::default(),
                    time: 0.35,
                }),
                &mut Scope::empty(),
            );
        });
        assert_eq!(
            graph.connect_rejected(&cycle_acts).map(|(_, _, r)| r),
            Some(GraphConnectReject::CycleDetected)
        );

        // Valid port connection (`n-source.metrics -> n-norm.in_scale`, `f64 -> f64`):
        let src_metrics_pt = graph
            .port_screen_point(&cx, "n-source", "metrics")
            .expect("n-source.metrics");
        let norm_scale_pt = graph
            .port_screen_point(&cx, "n-norm", "in_scale")
            .expect("n-norm.in_scale");
        let conn_acts = cx.capture_actions(|cx| {
            root.handle_event(
                cx,
                &Event::MouseDown(MouseDownEvent {
                    abs: dvec2(src_metrics_pt.x, src_metrics_pt.y),
                    button: MouseButton::PRIMARY,
                    window_id: WindowId(0, 1),
                    modifiers: KeyModifiers::default(),
                    handled: Cell::new(Area::Empty),
                    time: 0.4,
                }),
                &mut Scope::empty(),
            );
            root.handle_event(
                cx,
                &Event::MouseMove(MouseMoveEvent {
                    abs: dvec2(norm_scale_pt.x, norm_scale_pt.y),
                    lock_delta: Vec2d::default(),
                    window_id: WindowId(0, 1),
                    modifiers: KeyModifiers::default(),
                    handled: Cell::new(Area::Empty),
                    time: 0.45,
                }),
                &mut Scope::empty(),
            );
            root.handle_event(
                cx,
                &Event::MouseUp(MouseUpEvent {
                    abs: dvec2(norm_scale_pt.x, norm_scale_pt.y),
                    button: MouseButton::PRIMARY,
                    window_id: WindowId(0, 1),
                    modifiers: KeyModifiers::default(),
                    time: 0.5,
                }),
                &mut Scope::empty(),
            );
        });
        let conn_commit = graph
            .connect_commit_requested(&conn_acts)
            .expect("valid connection commit");
        assert!(apply_connect_commit_to_document(
            &mut doc,
            GraphConnectRules::default(),
            &conn_commit,
            "e-metrics-scale"
        )
        .is_ok());
        let _ = graph.set_document(&mut cx, doc.clone());
        hw.draw(&mut cx, &mut root, 2.0);

        // 2. Hyperedge selection returns single business edge ID with 0 extra saved nodes:
        let hub_world = graph
            .borrow()
            .and_then(|g| g.state().cached_hyper_hub(0).map(|h| h.center))
            .expect("hyperedge hub");
        let hub_screen = graph
            .borrow()
            .expect("graph")
            .screen_at_world(&cx, hub_world);
        let node_count_before = doc.nodes.len();
        let edge_acts = cx.capture_actions(|cx| {
            root.handle_event(
                cx,
                &Event::MouseDown(MouseDownEvent {
                    abs: dvec2(hub_screen.x, hub_screen.y),
                    button: MouseButton::PRIMARY,
                    window_id: WindowId(0, 1),
                    modifiers: KeyModifiers::default(),
                    handled: Cell::new(Area::Empty),
                    time: 0.55,
                }),
                &mut Scope::empty(),
            );
            root.handle_event(
                cx,
                &Event::MouseUp(MouseUpEvent {
                    abs: dvec2(hub_screen.x, hub_screen.y),
                    button: MouseButton::PRIMARY,
                    window_id: WindowId(0, 1),
                    modifiers: KeyModifiers::default(),
                    time: 0.6,
                }),
                &mut Scope::empty(),
            );
        });
        assert_eq!(
            graph.edge_selected(&edge_acts).as_deref(),
            Some("he-events-fanout")
        );
        assert_eq!(graph.document().nodes.len(), node_count_before);

        // 3. Select 3 nodes + 100 pointer move events -> exactly 1 history entry (`MoveCommitRequested`),
        // and duplicate MouseUp / Escape / WindowLostFocus / RevisionConflict / Reject produce 0 history!
        graph.set_selected_nodes(
            &mut cx,
            [
                "n-source".to_owned(),
                "n-norm".to_owned(),
                "n-audit".to_owned(),
            ],
        );
        hw.draw(&mut cx, &mut root, 2.0);
        let n_norm_rect = graph.node_screen_rect(&cx, "n-norm").expect("n-norm rect");
        let drag_start = dvec2(
            n_norm_rect.x + n_norm_rect.w * 0.5,
            n_norm_rect.y + n_norm_rect.h * 0.25,
        );
        let mut history: Vec<NodeGraphDocument> = Vec::new();
        let drag_acts = cx.capture_actions(|cx| {
            root.handle_event(
                cx,
                &Event::MouseDown(MouseDownEvent {
                    abs: drag_start,
                    button: MouseButton::PRIMARY,
                    window_id: WindowId(0, 1),
                    modifiers: KeyModifiers::default(),
                    handled: Cell::new(Area::Empty),
                    time: 1.0,
                }),
                &mut Scope::empty(),
            );
            for step in 1..=100 {
                let frac = step as f64 / 100.0;
                root.handle_event(
                    cx,
                    &Event::MouseMove(MouseMoveEvent {
                        abs: dvec2(drag_start.x + 48.0 * frac, drag_start.y + 24.0 * frac),
                        lock_delta: Vec2d::default(),
                        window_id: WindowId(0, 1),
                        modifiers: KeyModifiers::default(),
                        handled: Cell::new(Area::Empty),
                        time: 1.0 + frac * 0.5,
                    }),
                    &mut Scope::empty(),
                );
            }
            let end_pt = dvec2(drag_start.x + 48.0, drag_start.y + 24.0);
            root.handle_event(
                cx,
                &Event::MouseUp(MouseUpEvent {
                    abs: end_pt,
                    button: MouseButton::PRIMARY,
                    window_id: WindowId(0, 1),
                    modifiers: KeyModifiers::default(),
                    time: 1.55,
                }),
                &mut Scope::empty(),
            );
            // Duplicate release produces 0 extra commits:
            root.handle_event(
                cx,
                &Event::MouseUp(MouseUpEvent {
                    abs: end_pt,
                    button: MouseButton::PRIMARY,
                    window_id: WindowId(0, 1),
                    modifiers: KeyModifiers::default(),
                    time: 1.56,
                }),
                &mut Scope::empty(),
            );
        });
        let move_commits: Vec<GraphMoveCommit> = drag_acts
            .filter_widget_actions(graph.widget_uid())
            .filter_map(|a| {
                if let KitNodeGraphAction::MoveCommitRequested(c) = a.cast() {
                    Some(c)
                } else {
                    None
                }
            })
            .collect();
        assert_eq!(
            move_commits.len(),
            1,
            "100 drag moves across 3 nodes must emit exactly 1 MoveCommitRequested"
        );
        assert_eq!(move_commits[0].targets.len(), 3);
        let prev_snapshot = doc.clone();
        assert!(apply_move_commit_to_document(&mut doc, &move_commits[0]).is_ok());
        history.push(prev_snapshot);
        assert!(graph.accept_move(&mut cx, move_commits[0].tx_id, doc.clone()));
        assert_eq!(history.len(), 1);
        hw.draw(&mut cx, &mut root, 2.0);

        // Escape mid-drag -> 0 history entries:
        let n_norm_rect2 = graph.node_screen_rect(&cx, "n-norm").expect("n-norm rect2");
        let start2 = dvec2(
            n_norm_rect2.x + n_norm_rect2.w * 0.5,
            n_norm_rect2.y + n_norm_rect2.h * 0.25,
        );
        let esc_acts = cx.capture_actions(|cx| {
            root.handle_event(
                cx,
                &Event::MouseDown(MouseDownEvent {
                    abs: start2,
                    button: MouseButton::PRIMARY,
                    window_id: WindowId(0, 1),
                    modifiers: KeyModifiers::default(),
                    handled: Cell::new(Area::Empty),
                    time: 2.0,
                }),
                &mut Scope::empty(),
            );
            root.handle_event(
                cx,
                &Event::MouseMove(MouseMoveEvent {
                    abs: dvec2(start2.x + 30.0, start2.y + 18.0),
                    lock_delta: Vec2d::default(),
                    window_id: WindowId(0, 1),
                    modifiers: KeyModifiers::default(),
                    handled: Cell::new(Area::Empty),
                    time: 2.1,
                }),
                &mut Scope::empty(),
            );
            root.handle_event(
                cx,
                &Event::KeyDown(KeyEvent {
                    key_code: KeyCode::Escape,
                    is_repeat: false,
                    modifiers: KeyModifiers::default(),
                    time: 2.2,
                }),
                &mut Scope::empty(),
            );
            root.handle_event(
                cx,
                &Event::MouseUp(MouseUpEvent {
                    abs: dvec2(start2.x + 30.0, start2.y + 18.0),
                    button: MouseButton::PRIMARY,
                    window_id: WindowId(0, 1),
                    modifiers: KeyModifiers::default(),
                    time: 2.25,
                }),
                &mut Scope::empty(),
            );
        });
        assert!(graph.move_commit_requested(&esc_acts).is_none());
        assert_eq!(
            graph.transaction_aborted(&esc_acts).map(|(_, r)| r),
            Some(GraphAbortReason::Escape)
        );
        assert_eq!(history.len(), 1);

        // WindowLostFocus mid-drag -> 0 history entries:
        let blur_acts = cx.capture_actions(|cx| {
            root.handle_event(
                cx,
                &Event::MouseDown(MouseDownEvent {
                    abs: start2,
                    button: MouseButton::PRIMARY,
                    window_id: WindowId(0, 1),
                    modifiers: KeyModifiers::default(),
                    handled: Cell::new(Area::Empty),
                    time: 3.0,
                }),
                &mut Scope::empty(),
            );
            root.handle_event(
                cx,
                &Event::MouseMove(MouseMoveEvent {
                    abs: dvec2(start2.x + 25.0, start2.y + 15.0),
                    lock_delta: Vec2d::default(),
                    window_id: WindowId(0, 1),
                    modifiers: KeyModifiers::default(),
                    handled: Cell::new(Area::Empty),
                    time: 3.1,
                }),
                &mut Scope::empty(),
            );
            root.handle_event(
                cx,
                &Event::WindowLostFocus(WindowId(0, 1)),
                &mut Scope::empty(),
            );
        });
        assert!(graph.move_commit_requested(&blur_acts).is_none());
        assert_eq!(
            graph.transaction_aborted(&blur_acts).map(|(_, r)| r),
            Some(GraphAbortReason::FocusLost)
        );
        assert_eq!(history.len(), 1);

        // RevisionConflict & TargetDeleted & HostRejected mid-drag -> 0 history entries:
        root.handle_event(&mut cx, &mouse_down(start2, 3.2), &mut Scope::empty());
        root.handle_event(
            &mut cx,
            &mouse_move(dvec2(start2.x + 22.0, start2.y + 12.0), 3.25),
            &mut Scope::empty(),
        );
        let mut conflict_doc = doc.clone();
        conflict_doc.revision += 1;
        assert_eq!(
            graph
                .set_document(&mut cx, conflict_doc.clone())
                .map(|(_, r)| r),
            Some(GraphAbortReason::RevisionConflict {
                expected: doc.revision,
                actual: conflict_doc.revision,
            })
        );
        root.handle_event(
            &mut cx,
            &mouse_up(dvec2(start2.x + 22.0, start2.y + 12.0), 3.3),
            &mut Scope::empty(),
        );
        assert_eq!(history.len(), 1);

        // TargetDeleted mid-drag:
        let _ = graph.set_document(&mut cx, doc.clone());
        cx.redraw_id += 1;
        hw.draw(&mut cx, &mut root, 2.0);
        root.handle_event(&mut cx, &mouse_down(start2, 3.4), &mut Scope::empty());
        root.handle_event(
            &mut cx,
            &mouse_move(dvec2(start2.x + 18.0, start2.y + 10.0), 3.45),
            &mut Scope::empty(),
        );
        let mut del_doc = doc.clone();
        del_doc.nodes.retain(|n| n.id != "n-audit");
        assert_eq!(
            graph.set_document(&mut cx, del_doc).map(|(_, r)| r),
            Some(GraphAbortReason::TargetDeleted)
        );
        root.handle_event(
            &mut cx,
            &mouse_up(dvec2(start2.x + 18.0, start2.y + 10.0), 3.5),
            &mut Scope::empty(),
        );
        let _ = graph.set_document(&mut cx, doc.clone());
        cx.redraw_id += 1;
        hw.draw(&mut cx, &mut root, 2.0);

        // HostRejected after commit request -> reverts preview, 0 history entries:
        let rej_acts = cx.capture_actions(|cx| {
            root.handle_event(cx, &mouse_down(start2, 3.6), &mut Scope::empty());
            root.handle_event(
                cx,
                &mouse_move(dvec2(start2.x + 20.0, start2.y + 14.0), 3.65),
                &mut Scope::empty(),
            );
            root.handle_event(
                cx,
                &mouse_up(dvec2(start2.x + 20.0, start2.y + 14.0), 3.7),
                &mut Scope::empty(),
            );
        });
        assert!(graph.move_commit_requested(&rej_acts).is_some());
        assert!(graph.reject_move(&mut cx, "Read-only workspace").is_some());
        assert_eq!(history.len(), 1);

        // 4. `KitMiniMap` one-way navigation (`0` recursive feedback loop):
        minimap.sync_from_node_graph(&mut cx, &graph);
        hw.draw(&mut cx, &mut root, 2.0);
        let (intents_before, syncs_before) = minimap.telemetry();
        let mm_rect = minimap.live_screen_rect(&cx);
        let mm_click = dvec2(mm_rect.x + mm_rect.w * 0.25, mm_rect.y + mm_rect.h * 0.30);
        let mm_acts = cx.capture_actions(|cx| {
            root.handle_event(
                cx,
                &Event::MouseDown(MouseDownEvent {
                    abs: mm_click,
                    button: MouseButton::PRIMARY,
                    window_id: WindowId(0, 1),
                    modifiers: KeyModifiers::default(),
                    handled: Cell::new(Area::Empty),
                    time: 4.0,
                }),
                &mut Scope::empty(),
            );
            root.handle_event(
                cx,
                &Event::MouseUp(MouseUpEvent {
                    abs: mm_click,
                    button: MouseButton::PRIMARY,
                    window_id: WindowId(0, 1),
                    modifiers: KeyModifiers::default(),
                    time: 4.05,
                }),
                &mut Scope::empty(),
            );
        });
        assert!(minimap.navigate_requested(&mm_acts).is_some());
        let follow_up_acts = cx.capture_actions(|cx| {
            assert!(minimap.sync_node_graph_actions(cx, &mm_acts, &graph));
        });
        assert!(
            follow_up_acts.is_empty(),
            "minimap -> graph camera update must emit 0 reverse actions (zero feedback loop)"
        );
        let (intents_after, syncs_after) = minimap.telemetry();
        assert_eq!(intents_after - intents_before, 1);
        assert_eq!(syncs_after - syncs_before, 1);

        // Far `±10^9` node jump and empty-graph shrink both stay finite & echo-free:
        let mut far_doc = doc.clone();
        far_doc.revision += 1;
        far_doc.nodes[0].x = 1_000_000_000.0;
        far_doc.nodes[0].y = -1_000_000_000.0;
        let far_acts = cx.capture_actions(|cx| {
            let _ = graph.set_document(cx, far_doc);
            minimap.sync_from_node_graph(cx, &graph);
        });
        assert!(far_acts.is_empty());
        hw.draw(&mut cx, &mut root, 2.0);
        assert!(minimap.live_transform(&cx).scale.is_finite());

        let empty_acts = cx.capture_actions(|cx| {
            let _ = graph.set_document(cx, NodeGraphDocument::default());
            minimap.sync_from_node_graph(cx, &graph);
        });
        assert!(empty_acts.is_empty());
        hw.draw(&mut cx, &mut root, 2.0);
        assert!(minimap.live_transform(&cx).is_empty_scene);
    }

    #[cfg(all(feature = "inspector", feature = "rich-text"))]
    #[test]
    fn c3_inline_rename_property_grid_inspector_and_markdown_view_contracts() {
        let mut cx = fresh_test_cx();
        let mut root = cx.with_vm(|vm| {
            let val = vm.eval(script! {
                use mod.prelude.widgets.*
                use mod.widgets.*
                use mod.kit.*

                View{
                    width: 1240.0
                    height: 1200.0
                    flow: Right
                    padding: 16.0
                    spacing: 16.0
                    clip_x: false
                    clip_y: false

                    View{
                        width: 560.0
                        height: Fit
                        flow: Down
                        spacing: 12.0
                        clip_x: false
                        clip_y: false
                        rename := KitInlineRename{
                            width: 280.0
                            target_id: "n-norm"
                            text: "特征归一化 Normalize"
                        }
                        grid := KitPropertyGrid{
                            width: 540.0
                        }
                        inspector := KitInspectorPanel{
                            width: 540.0
                        }
                    }
                    md := KitMarkdownView{
                        width: 580.0
                    }
                    host := KitHost{}
                }
            });
            WidgetRef::script_from_value(vm, val)
        });
        cx.widget_tree().set_root_widget(root.clone());
        let mut hw = HeadlessWindow::new(&mut cx, dvec2(1240.0, 1200.0));

        let rename = root.kit_inline_rename(&cx, ids!(rename));
        let grid = root.kit_property_grid(&cx, ids!(grid));
        let inspector = root.kit_inspector_panel(&cx, ids!(inspector));
        let md = root.kit_markdown_view(&cx, ids!(md));

        let descs = sample_c3_property_descriptors();
        let (target_a, target_b) = sample_c3_targets_mixed();
        let init_acts = cx.capture_actions(|cx| {
            grid.set_descriptors(cx, descs.clone());
            grid.set_targets(cx, vec![target_a.clone(), target_b.clone()]);
            inspector.set_descriptors(cx, descs);
            inspector.force_set_targets(cx, vec![target_a.clone()]);
            md.set_markdown(cx, sample_c3_markdown_primary());
        });
        assert!(init_acts.is_empty(), "programmatic init must be echo-free");
        cx.redraw_id += 1;
        hw.draw(&mut cx, &mut root, 2.0);

        // 1. K-045 KitInlineRename: IME Enter guard, server reject draft preservation,
        //    deleted-target cleanup, and Escape focus return!
        assert!(rename.start_edit(&mut cx));
        cx.redraw_id += 1;
        hw.draw(&mut cx, &mut root, 2.0);
        settle_focus(&mut cx, &root);

        let editor = root.kit_text_input(&cx, ids!(rename.editor_input));
        assert!(editor.sync_external_text(&mut cx, "特征归一化_v2").is_ok());

        // Simulate active IME composition (`replace_last: true`) -> 1st Enter finalizes IME without committing rename!
        let ime_pre = Event::TextInput(TextInputEvent {
            input: "_v2".to_owned(),
            replace_last: true,
            was_paste: false,
            composition: None,
            full_state_sync: None,
            replace_range: None,
        });
        let ime_acts = cx.capture_actions(|cx| {
            root.handle_event(cx, &ime_pre, &mut Scope::empty());
            root.handle_event(cx, &key_down(KeyCode::ReturnKey, 0.1), &mut Scope::empty());
        });
        assert!(rename.commit_requested(&ime_acts).is_none());
        assert!(rename.is_editing());

        // Next frame (`cx.redraw_id += 1`) with IME finalized -> Enter emits 1 rename commit ticket:
        cx.redraw_id += 1;
        let _ = editor.sync_external_text(&mut cx, "特征归一化_v2");
        let enter_acts = cx.capture_actions(|cx| {
            root.handle_event(cx, &key_down(KeyCode::ReturnKey, 0.2), &mut Scope::empty());
        });
        let ticket = rename
            .commit_requested(&enter_acts)
            .expect("rename commit ticket");
        assert_eq!(ticket.proposed_name, "特征归一化_v2");

        // Host rejects -> keeps edit mode, preserves draft, shows inline error:
        assert!(rename.reject_commit(&mut cx, &ticket, "Duplicate operator title"));
        assert!(rename.is_editing());
        assert_eq!(rename.draft().as_deref(), Some("特征归一化_v2"));
        assert_eq!(rename.error().as_deref(), Some("Duplicate operator title"));

        // Escape cancels edit and restores focus to `trigger_btn`:
        let esc_acts = cx.capture_actions(|cx| {
            root.handle_event(cx, &key_down(KeyCode::Escape, 0.3), &mut Scope::empty());
        });
        cx.redraw_id += 1;
        hw.draw(&mut cx, &mut root, 2.0);
        settle_focus(&mut cx, &root);
        assert!(rename.cancelled(&esc_acts).is_some());
        assert!(!rename.is_editing());
        assert_eq!(rename.committed_name(), "特征归一化 Normalize");
        assert_eq!(
            cx.key_focus(),
            root.widget(&cx, ids!(rename.trigger_btn)).area()
        );

        // Deleted target cleanup blocks stale callbacks from writing to a new node:
        assert!(rename.start_edit(&mut cx));
        cx.redraw_id += 1;
        hw.draw(&mut cx, &mut root, 2.0);
        settle_focus(&mut cx, &root);
        let _ = editor.sync_external_text(&mut cx, "过期改名");
        let stale_acts = cx.capture_actions(|cx| {
            root.handle_event(cx, &key_down(KeyCode::ReturnKey, 0.4), &mut Scope::empty());
        });
        let stale_ticket = rename.commit_requested(&stale_acts).expect("stale ticket");
        assert!(rename.notify_target_deleted(&mut cx, "n-norm"));
        rename.bind_target(&mut cx, "n-audit", "异常检测 AnomalyGate", 1);
        assert!(!rename.accept_commit(&mut cx, &stale_ticket, "过期改名", 2));
        assert_eq!(rename.committed_name(), "异常检测 AnomalyGate");

        // 2. K-046 KitPropertyGrid: `A=1, B=2` displays Mixed, open+close writes 0,
        //    batch edit to `3` emits 1 patch!
        assert_eq!(
            grid.resolve_value("parallelism"),
            ResolvedPropertyValue::Mixed
        );
        let batch_acts = cx.capture_actions(|cx| {
            let res = grid
                .commit_property_edit(cx, "parallelism", PropertyValue::Number(3.0))
                .expect("grid borrowed");
            assert!(res.is_ok());
        });
        let patches: Vec<PropertyBatchPatch> = batch_acts
            .filter_widget_actions(grid.widget_uid())
            .filter_map(|a| {
                if let KitPropertyGridAction::BatchEditRequested(p) = a.cast() {
                    Some(p)
                } else {
                    None
                }
            })
            .collect();
        assert_eq!(patches.len(), 1);
        assert_eq!(patches[0].key, "parallelism");
        assert_eq!(patches[0].value, PropertyValue::Number(3.0));

        // 3. K-047 KitInspectorPanel: dirty draft target-switch guard, hidden panel state preservation,
        //    and `(entity_id, revision)` stale async validation isolation!
        assert_eq!(
            inspector.stage_edit(&mut cx, "parallelism", PropertyValue::Number(8.0)),
            Some(Ok(true))
        );
        let ticket_a = inspector
            .begin_save_validation(&mut cx)
            .expect("inspector ticket_a");
        assert!(!inspector.request_select_targets(&mut cx, vec![target_b.clone()]));
        assert!(inspector.has_pending_target_switch());

        // Hide and re-show inspector -> pending confirmation state is preserved!
        root.widget(&cx, ids!(inspector))
            .set_visible(&mut cx, false);
        cx.redraw_id += 1;
        hw.draw(&mut cx, &mut root, 2.0);
        root.widget(&cx, ids!(inspector)).set_visible(&mut cx, true);
        cx.redraw_id += 1;
        hw.draw(&mut cx, &mut root, 2.0);
        assert!(inspector.has_pending_target_switch());

        // Discard A and switch to B; late async failure from `ticket_a` MUST NOT pollute B!
        let _ = inspector.resolve_pending_switch(&mut cx, InspectorSwitchChoice::DiscardAndSwitch);
        assert_eq!(inspector.target_ids(), vec!["n-audit".to_owned()]);
        assert_eq!(
            inspector.complete_validation(&mut cx, &ticket_a, Err("Late error on A".to_owned())),
            Some(InspectorAsyncOutcome::DiscardedStale)
        );
        assert_eq!(inspector.banner_error(), None);
        assert_eq!(
            inspector.effective_value("parallelism"),
            ResolvedPropertyValue::Uniform(PropertyValue::Number(2.0))
        );

        // 4. K-048 KitMarkdownView: code copy without line numbers, host link intent,
        //    blocked script/link degradation, and clean epoch bump on document switch!
        assert_eq!(md.doc_epoch(), 2);
        let copy_area = md.copy_button_area(0).expect("copy_btn area");
        let copy_rect =
            crate::components::host::resolved_area_rect(&cx, copy_area).expect("copy rect");
        let copy_pt = dvec2(
            copy_rect.pos.x + copy_rect.size.x * 0.5,
            copy_rect.pos.y + copy_rect.size.y * 0.5,
        );
        let md_acts = cx.capture_actions(|cx| {
            root.handle_event(cx, &mouse_down(copy_pt, 1.0), &mut Scope::empty());
            root.handle_event(cx, &mouse_up(copy_pt, 1.05), &mut Scope::empty());
        });
        let (_, lang, copied_code) = md.code_copied(&md_acts).expect("CodeCopied action");
        assert_eq!(lang, "rust");
        assert!(copied_code.starts_with("pub fn normalize_zscore"));
        assert!(!copied_code.contains(" 1\n"));

        md.set_markdown(&mut cx, sample_c3_markdown_secondary());
        cx.redraw_id += 1;
        hw.draw(&mut cx, &mut root, 2.0);
        assert_eq!(md.doc_epoch(), 3);
        assert_eq!(md.last_copied_code(), None);
    }

    #[cfg(feature = "adaptive")]
    #[test]
    fn d1_drawer_and_navigation_stack_preserve_live_draft_single_scrim_lock_r812_restore_and_layered_escape(
    ) {
        let mut cx = Cx::new(Box::new(|_, _| {}));
        let mut hw = HeadlessWindow::new(&mut cx, dvec2(1180.0, 760.0));
        let mut root = cx.with_vm(|vm| {
            register_kit(vm);
            let value = vm.eval(script! {
                use mod.prelude.widgets.*
                use mod.kit.*

                View{
                    width: Fill
                    height: Fill
                    flow: Right
                    spacing: 12.0
                    clip_x: false
                    clip_y: false

                    main_col := View{
                        width: Fill
                        height: Fill
                        flow: Down
                        spacing: 8.0
                        clip_x: false
                        clip_y: false

                        open_drawer_btn := KitButtonOutline{ text: "Open Drawer" }
                        nav_stack := KitNavigationStack{
                            width: Fill
                            height: 300.0
                            page_0_key: "list"
                            page_0_title: "Records"
                            page_1_key: "detail"
                            page_1_title: "Record Detail"
                            page_2_key: "edit"
                            page_2_title: "Edit Record"
                            page_1 +: {
                                detail_btn := KitButtonOutline{ text: "Edit R812" }
                            }
                            page_2 +: {
                                edit_note := KitTextInput{
                                    width: Fill
                                    a11y_name: "Record edit note"
                                    text: "Initial R812 note"
                                }
                            }
                        }
                    }

                    drawer := KitDrawerBottom{
                        title: "Inspector Drawer"
                        description: "Live draft survives narrow Modal <-> wide Docked transitions."
                        dock_breakpoint_px: 900.0
                        viewport_width_override: 390.0
                        confirm_text: "Save"
                        cancel_text: "Cancel"
                        sheet +: {
                            body +: {
                                draft_input := KitTextInput{
                                    width: Fill
                                    a11y_name: "Drawer live draft"
                                    text: "草稿 Draft R812 Alpha"
                                }
                                spacer_a := View{ width: Fill height: 220.0 }
                                spacer_b := View{ width: Fill height: 220.0 }
                            }
                        }
                    }

                    host := KitHost{}
                }
            });
            WidgetRef::script_from_value(vm, value)
        });
        cx.widget_tree().set_root_widget(root.clone());
        cx.redraw_id += 1;
        hw.draw(&mut cx, &mut root, 2.0);

        // 1. Seed 1,000 records (`R0..R999`), scroll to `R812` -> push `Detail` -> push `Edit`:
        let nav = root.kit_navigation_stack(&cx, ids!(nav_stack));
        let items: Vec<NavListItem> = (0..1_000)
            .map(|i| NavListItem::new(format!("R{i}"), format!("流式分片记录 Shard #{i}")))
            .collect();
        nav.set_list_items(&mut cx, items);
        assert!(nav.scroll_to_and_select(&mut cx, "R812"));
        cx.redraw_id += 1;
        hw.draw(&mut cx, &mut root, 2.0);
        let saved_r812_scroll = nav.list_scroll_y();
        assert!(saved_r812_scroll > 25_000.0);

        assert!(nav
            .push(
                &mut cx,
                NavRouteEntry::new("detail", "Detail R812").with_param("id", "R812")
            )
            .is_some());
        assert!(nav
            .push(
                &mut cx,
                NavRouteEntry::new("edit", "Edit R812").with_param("id", "R812")
            )
            .is_some());
        assert_eq!(nav.depth(), 3);
        cx.redraw_id += 1;
        hw.draw(&mut cx, &mut root, 2.0);

        // 2. Open `KitDrawerBottom` from `open_drawer_btn` on narrow viewport (`390px` -> `Modal`):
        let open_btn_area = root.button(&cx, ids!(open_drawer_btn)).area();
        cx.set_key_focus(open_btn_area);
        settle_focus(&mut cx, &root);

        let drawer = root.kit_drawer(&cx, ids!(drawer));
        drawer.open(&mut cx);
        cx.redraw_id += 1;
        hw.draw(&mut cx, &mut root, 2.0);
        assert!(drawer.is_open());
        assert_eq!(drawer.mode(), DrawerPresentationMode::Modal);
        assert!(drawer.holds_scrim_lock());
        assert!(cx.sweep_lock_area().is_some());

        // Focus `draft_input`, edit live text, set non-collapsed selection `(3, 8)`, and scroll `body` to `96.0`:
        let draft_inp = root.kit_text_input(&cx, ids!(draft_input));
        draft_inp.focus(&mut cx);
        settle_focus(&mut cx, &root);
        if let Some(mut inp) = root
            .widget(&cx, ids!(draft_input))
            .borrow_mut::<KitTextInput>()
        {
            inp.set_text(&mut cx, "草稿 Draft R812 Beta");
            inp.inner.set_selection(
                &mut cx,
                Selection {
                    anchor: Cursor {
                        index: 3,
                        prefer_next_row: false,
                    },
                    cursor: Cursor {
                        index: 8,
                        prefer_next_row: false,
                    },
                },
            );
        }
        drawer.set_body_scroll_y(&mut cx, 96.0);
        cx.redraw_id += 1;
        hw.draw(&mut cx, &mut root, 2.0);

        // 3. Resize across breakpoint (`390px -> 1280px` Docked -> `390px` Modal):
        //    Live text, selection `(3, 8)`, and scroll (`96.0`) MUST survive; scrim lock drops to 0 in Docked
        //    and returns to strictly 1 in Modal!
        drawer.set_viewport_width_override(&mut cx, 1280.0);
        cx.redraw_id += 1;
        hw.draw(&mut cx, &mut root, 2.0);
        assert_eq!(drawer.mode(), DrawerPresentationMode::Docked);
        assert!(!drawer.holds_scrim_lock());
        assert!(cx.sweep_lock_area().is_none());
        assert_eq!(draft_inp.text(), "草稿 Draft R812 Beta");

        drawer.set_viewport_width_override(&mut cx, 390.0);
        cx.redraw_id += 1;
        hw.draw(&mut cx, &mut root, 2.0);
        assert_eq!(drawer.mode(), DrawerPresentationMode::Modal);
        assert!(drawer.holds_scrim_lock());
        assert!(cx.sweep_lock_area().is_some());
        assert_eq!(draft_inp.text(), "草稿 Draft R812 Beta");
        let sel_pair = root
            .widget(&cx, ids!(draft_input))
            .borrow::<KitTextInput>()
            .map(|i| {
                let s = i.inner.selection();
                (s.anchor.index, s.cursor.index)
            });
        assert_eq!(sel_pair, Some((3, 8)));
        assert!((drawer.body_scroll_pos(&mut cx).y - 96.0).abs() < 1.0);

        // 4. Layered Escape unwinding:
        //    - First Escape closes the topmost modal `KitDrawer` (restoring `open_drawer_btn` focus)
        //      and MUST NOT pop `KitNavigationStack` (`depth` stays 3)!
        let esc1 = Event::KeyDown(KeyEvent {
            key_code: KeyCode::Escape,
            is_repeat: false,
            modifiers: KeyModifiers::default(),
            time: 2.0,
        });
        let _ = cx.capture_actions(|cx| {
            for hook in cx.event_hooks.clone() {
                hook(cx, &esc1);
            }
            root.handle_event(cx, &esc1, &mut Scope::empty());
        });
        settle_focus(&mut cx, &root);
        cx.redraw_id += 1;
        hw.draw(&mut cx, &mut root, 2.0);
        assert!(!drawer.is_open());
        assert!(cx.sweep_lock_area().is_none());
        assert!(cx.has_key_focus(root.button(&cx, ids!(open_drawer_btn)).area()));
        assert_eq!(nav.depth(), 3);

        //    - Second Escape pops `edit -> detail` (`depth == 2`), AND a duplicate Escape in the same
        //      `redraw_id` epoch is suppressed (zero double-pop!):
        let _ = cx.capture_actions(|cx| {
            for hook in cx.event_hooks.clone() {
                hook(cx, &esc1);
            }
            root.handle_event(cx, &esc1, &mut Scope::empty());
            root.handle_event(cx, &esc1, &mut Scope::empty());
        });
        assert_eq!(nav.depth(), 2);
        assert_eq!(nav.active_route_key(), "detail");

        //    - Third Escape (next frame) pops `detail -> list` (`depth == 1`) and restores exact `R812`!
        cx.redraw_id += 1;
        hw.draw(&mut cx, &mut root, 2.0);
        let _ = cx.capture_actions(|cx| {
            for hook in cx.event_hooks.clone() {
                hook(cx, &esc1);
            }
            root.handle_event(cx, &esc1, &mut Scope::empty());
        });
        cx.redraw_id += 1;
        hw.draw(&mut cx, &mut root, 2.0);
        assert_eq!(nav.depth(), 1);
        assert_eq!(nav.selected_list_id().as_deref(), Some("R812"));
        assert!((nav.list_scroll_y() - saved_r812_scroll).abs() < 1.0);

        // 5. Delete `R812` while inside `Detail`, then pop -> neighbor fallback selects `R813`!
        let _ = nav.push(
            &mut cx,
            NavRouteEntry::new("detail", "Detail R812").with_param("id", "R812"),
        );
        assert!(nav.delete_list_item(&mut cx, "R812"));
        cx.redraw_id += 1;
        let _ = nav.pop(&mut cx);
        assert_eq!(nav.selected_list_id().as_deref(), Some("R813"));
        assert!(nav.last_used_deleted_fallback());
    }

    #[cfg(feature = "pickers")]
    fn build_d2_pickers_script(vm: &mut ScriptVm) -> ScriptValue {
        register_kit(vm);
        vm.eval(script! {
            use mod.prelude.widgets.*
            use mod.kit.*

            View{
                width: Fill height: Fill flow: Down spacing: 10 padding: 12
                clip_x: false clip_y: false

                dp := KitDatePicker{
                    label: "Release date"
                    value_iso: "2024-02-29"
                    monday_first: true
                }
                tp := KitTimePicker{
                    label: "Cutoff time"
                    value_24h: "23:59"
                    step_minutes: 15
                    include_end_of_day: true
                }
                cp := KitColorPicker{
                    label: "Brand color"
                    value_hex: "#2563EB"
                }
                ti := KitTagInput{
                    label: "Tags"
                    max_tags: 4
                }
                host := KitHost{}
            }
        })
    }

    #[cfg(feature = "pickers")]
    #[test]
    fn d2_date_time_color_and_tag_pickers_enforce_leap_clamp_12h_24h_zero_alpha_rgb_and_ime_chip_guard(
    ) {
        let mut cx = fresh_test_cx();
        let mut hw = HeadlessWindow::new(&mut cx, dvec2(960.0, 760.0));
        let mut root = cx.with_vm(|vm| {
            let val = build_d2_pickers_script(vm);
            WidgetRef::script_from_value(vm, val)
        });
        hw.draw(&mut cx, &mut root, 2.0);

        // 1. K-051 DatePicker: 2024-02-29 valid, 2025-02-29 rejected without overwriting committed,
        //    popup PageDown +12 months clamps 2024-02-29 -> 2025-02-28, Escape cancels cleanly!
        let dp = root.kit_date_picker(&cx, ids!(dp));
        let leap24 = CalendarDate::try_new(2024, 2, 29).unwrap();
        assert_eq!(dp.committed(), Some(leap24));
        root.kit_text_input(&cx, ids!(dp.control_row.input))
            .set_text_reset(&mut cx, "2025-02-29");
        let dp_rej_acts = cx.capture_actions(|cx| {
            dp.submit_typed_draft(cx);
        });
        assert!(dp.rejected(&dp_rej_acts).is_some());
        assert_eq!(dp.committed(), Some(leap24));

        dp.open_popup(&mut cx);
        cx.redraw_id += 1;
        hw.draw(&mut cx, &mut root, 2.0);
        assert!(dp.is_popup_open());
        assert_eq!(
            dp.page_months(&mut cx, 12),
            Some(CalendarDate::try_new(2025, 2, 28).unwrap())
        );
        let esc = Event::KeyDown(KeyEvent {
            key_code: KeyCode::Escape,
            is_repeat: false,
            modifiers: KeyModifiers::default(),
            time: 1.0,
        });
        let dp_esc_acts = cx.capture_actions(|cx| {
            root.handle_event(cx, &esc, &mut Scope::empty());
        });
        assert!(dp.cancelled(&dp_esc_acts));
        assert!(!dp.is_popup_open());
        assert_eq!(dp.committed(), Some(leap24));
        assert_eq!(
            root.kit_text_input(&cx, ids!(dp.control_row.input)).text(),
            "2024-02-29"
        );

        // 2. K-052 TimePicker: 23:59 <-> 11:59 PM & 00:00 <-> 12:00 AM roundtrip + invalid draft reject:
        let tp = root.kit_time_picker(&cx, ids!(tp));
        assert_eq!(tp.committed(), Some(LocalTime::END_OF_DAY));
        tp.set_clock_format(&mut cx, TimeClockFormat::H12);
        assert_eq!(
            root.kit_text_input(&cx, ids!(tp.control_row.input)).text(),
            "11:59 PM"
        );
        tp.set_time(&mut cx, Some(LocalTime::MIDNIGHT));
        assert_eq!(
            root.kit_text_input(&cx, ids!(tp.control_row.input)).text(),
            "12:00 AM"
        );
        tp.set_clock_format(&mut cx, TimeClockFormat::H24);
        assert_eq!(
            root.kit_text_input(&cx, ids!(tp.control_row.input)).text(),
            "00:00"
        );
        root.kit_text_input(&cx, ids!(tp.control_row.input))
            .set_text_reset(&mut cx, "24:30");
        let tp_rej = cx.capture_actions(|cx| {
            tp.submit_typed_draft(cx);
        });
        assert!(tp.rejected(&tp_rej).is_some());
        assert_eq!(tp.committed(), Some(LocalTime::MIDNIGHT));

        // 3. K-053 ColorPicker: alpha = 0 preserves RGB (37, 99, 235), partial HEX rejected, Escape cancels preview!
        let cp = root.kit_color_picker(&cx, ids!(cp));
        let orig_col = cp.committed();
        assert_eq!((orig_col.r, orig_col.g, orig_col.b), (37, 99, 235));
        let zero_p = cp.set_preview_alpha_permille(&mut cx, 0).unwrap();
        assert_eq!(
            (zero_p.r, zero_p.g, zero_p.b, zero_p.alpha_permille),
            (37, 99, 235, 0)
        );
        let rest_p = cp.set_preview_alpha_permille(&mut cx, 1000).unwrap();
        assert_eq!(rest_p, orig_col);

        root.kit_text_input(&cx, ids!(cp.control_row.input))
            .set_text_reset(&mut cx, "#256");
        let cp_rej = cx.capture_actions(|cx| {
            cp.submit_typed_draft(cx);
        });
        assert!(cp.rejected(&cp_rej).is_some());
        assert_eq!(cp.committed(), orig_col);
        cp.set_preview_alpha_permille(&mut cx, 250);
        cp.cancel_preview(&mut cx);
        assert_eq!(cp.preview(), orig_col);
        assert_eq!(cp.committed(), orig_col);

        // 4. K-054 TagInput: IME preedit comma/backspace guard + paste dedup + max_tags cap + theme reload retention:
        let ti = root.kit_tag_input(&cx, ids!(ti));
        let _ = ti
            .add_explicit_tag(&mut cx, TagItem::new("seed-1", "Makepad"))
            .unwrap();
        // Composing comma must NOT split:
        let ime_rep = ti.paste_or_ingest(&mut cx, "拼音,预编辑", true);
        assert!(ime_rep.added.is_empty());
        assert_eq!(ti.tags().len(), 1);
        // Non-composing paste deduplicates & enforces max_tags = 4:
        let paste_rep =
            ti.paste_or_ingest(&mut cx, "Rust, makepad, WebGL2, Wasm, Overflow,", false);
        assert_eq!(paste_rep.added.len(), 3);
        assert_eq!(ti.tags().len(), 4);

        // Theme reload preserves runtime values:
        set_base_theme(&mut cx, BaseTheme::Dark);
        cx.with_vm(|vm| {
            vm.with_reload(|vm| {
                let reloaded_val = build_d2_pickers_script(vm);
                root.script_apply(vm, &Apply::Rebake, &mut Scope::empty(), reloaded_val);
            });
        });
        hw.draw(&mut cx, &mut root, 2.0);
        assert_eq!(dp.committed(), Some(leap24));
        assert_eq!(tp.committed(), Some(LocalTime::MIDNIGHT));
        assert_eq!(cp.committed(), orig_col);
        assert_eq!(ti.tags().len(), 4);
    }

    #[cfg(all(feature = "feedback", feature = "dropzone"))]
    fn build_d3_content_input_script(vm: &mut ScriptVm) -> ScriptValue {
        register_kit(vm);
        vm.eval(script! {
            use mod.prelude.widgets.*
            use mod.kit.*

            View{
                width: 720.0
                height: 540.0
                flow: Down
                spacing: 12.0
                clip_x: false
                clip_y: false

                region := KitSkeletonRegion{
                    width: 400.0
                    reserved_height: 116.0
                    anti_flash_delay_ms: 120
                    a11y_name: "Analytics card loading region"
                    skeleton_slot +: {
                        sk_avatar := KitSkeletonCircle{}
                        sk_line_a := KitSkeletonText{ width: 280.0 }
                        sk_line_b := KitSkeletonText{ width: 210.0 }
                    }
                    content_slot +: {
                        loaded_lbl := KitLabel{ text: "Loaded analytics card" }
                    }
                }

                outer_drop := KitFileDrop{
                    width: 460.0
                    zone_id: "outer-zone"
                    title: "Outer workspace drop zone"
                    drop_box +: {
                        nested_slot +: {
                            inner_drop := KitFileDrop{
                                width: 380.0
                                zone_id: "inner-zone"
                                title: "Nested attachment drop zone"
                            }
                        }
                    }
                }

                mirror_drop := KitFileDrop{
                    width: 460.0
                    zone_id: "mirror-zone"
                    title: "Button picker parity drop zone"
                }

                host := KitHost{}
            }
        })
    }

    #[cfg(all(feature = "feedback", feature = "dropzone"))]
    #[test]
    fn d3_skeleton_and_file_drop_enforce_zero_layout_shift_reduced_motion_halt_shared_intake_nested_once_and_cancel_keep(
    ) {
        let mut cx = fresh_test_cx();
        let mut hw = HeadlessWindow::new(&mut cx, dvec2(720.0, 540.0));
        let mut root = cx.with_vm(|vm| {
            let val = build_d3_content_input_script(vm);
            WidgetRef::script_from_value(vm, val)
        });
        cx.widget_tree().set_root_widget(root.clone());
        hw.draw(&mut cx, &mut root, 2.0);

        // 1. K-055 Skeleton: fast load (<120ms) suppresses flash, slow load shows skeleton with
        //    exact 0px layout shift across Pending -> ShowingSkeleton -> Loaded -> Empty -> Error,
        //    individual bars have 0 Tab stops and HIDDEN a11y, and reduced_motion halts redraws!
        let region = root.kit_skeleton_region(&cx, ids!(region));
        let sk_line = root.kit_skeleton(&cx, ids!(region.skeleton_slot.sk_line_a));
        let box_initial = root.widget(&cx, ids!(region)).area().rect(&cx).size;
        assert!((box_initial.y - 116.0).abs() < 0.01);

        let fast_ep = region.begin_request(&mut cx);
        let _ = region.advance_time_ms(&mut cx, 60);
        assert_eq!(region.phase(), AsyncContentPhase::PendingAntiFlash);
        assert!(region.resolve_loaded(&mut cx, fast_ep));
        assert_eq!(region.skeleton_flash_count(), 0);

        let slow_ep = region.begin_request(&mut cx);
        let _ = region.advance_time_ms(&mut cx, 150);
        assert_eq!(region.phase(), AsyncContentPhase::ShowingSkeleton);
        assert_eq!(region.skeleton_flash_count(), 1);
        hw.draw(&mut cx, &mut root, 2.0);
        let box_skel = root.widget(&cx, ids!(region)).area().rect(&cx).size;
        assert!((box_skel.x - box_initial.x).abs() < 0.01);
        assert!((box_skel.y - box_initial.y).abs() < 0.01);
        assert!(sk_line.should_animate());

        // Individual skeleton bars are decorative (`HIDDEN`) while parent owns `BUSY`:
        let reg_a11y = inspect_node::<KitSkeletonRegion>(&cx, &root.widget(&cx, ids!(region)));
        assert!(reg_a11y.states.contains(a11y_tree::States::BUSY));
        let bar_a11y = inspect_node::<KitSkeleton>(
            &cx,
            &root.widget(&cx, ids!(region.skeleton_slot.sk_line_a)),
        );
        assert!(bar_a11y.states.contains(a11y_tree::States::HIDDEN));

        // Active non-reduced-motion schedules NextFrame and triggers redraw on tick:
        let nf_set: std::collections::HashSet<NextFrame> = (0..64).map(NextFrame).collect();
        cx.new_draw_event = DrawEvent::default();
        root.handle_event(
            &mut cx,
            &Event::NextFrame(NextFrameEvent {
                frame: 1,
                time: 0.4,
                set: nf_set.clone(),
            }),
            &mut Scope::empty(),
        );
        assert!(cx.new_draw_event.will_redraw());

        // Reduced motion halts NextFrame scheduling (`will_redraw() == false`):
        region.set_reduced_motion(&mut cx, true);
        hw.draw(&mut cx, &mut root, 2.0);
        cx.new_draw_event = DrawEvent::default();
        root.handle_event(
            &mut cx,
            &Event::NextFrame(NextFrameEvent {
                frame: 2,
                time: 0.8,
                set: nf_set.clone(),
            }),
            &mut Scope::empty(),
        );
        assert!(!sk_line.should_animate());
        assert!(!cx.new_draw_event.will_redraw());

        // Resolve to Loaded / Empty / Error: 0px layout shift and BUSY cleared!
        region.set_reduced_motion(&mut cx, false);
        assert!(region.resolve_empty(&mut cx, slow_ep));
        hw.draw(&mut cx, &mut root, 2.0);
        cx.new_draw_event = DrawEvent::default();
        root.handle_event(
            &mut cx,
            &Event::NextFrame(NextFrameEvent {
                frame: 3,
                time: 1.2,
                set: nf_set,
            }),
            &mut Scope::empty(),
        );
        assert_eq!(
            root.widget(&cx, ids!(region)).area().rect(&cx).size,
            box_initial
        );
        assert!(!cx.new_draw_event.will_redraw());
        let reg_done = inspect_node::<KitSkeletonRegion>(&cx, &root.widget(&cx, ids!(region)));
        assert!(!reg_done.states.contains(a11y_tree::States::BUSY));

        // 2. K-056 FileDrop: identical intake across DragAndDrop vs KeyboardOrButtonPicker,
        //    nested drop single-consume (inner claims, outer ignores), and picker cancel preserves accepted!
        let inner = root.kit_file_drop(&cx, ids!(outer_drop.drop_box.nested_slot.inner_drop));
        let outer = root.kit_file_drop(&cx, ids!(outer_drop));
        let mirror = root.kit_file_drop(&cx, ids!(mirror_drop));

        let mixed = vec![
            FileDescriptor::new("f-ok-1", "events.csv", "text/csv", 240_000),
            FileDescriptor::new(
                "f-big",
                "raw_dump.parquet",
                "application/octet-stream",
                25 * 1024 * 1024,
            ),
            FileDescriptor::new(
                "f-bad-ext",
                "installer.exe",
                "application/x-msdownload",
                4_096,
            ),
            FileDescriptor::new("f-ok-2", "schema.json", "application/json", 8_192),
        ];

        // Nested drop seq 77: inner claims, outer ignores duplicate!
        let rep_inner = inner.receive_intake(
            &mut cx,
            FileIntakeSource::DragAndDrop,
            mixed.clone(),
            Some(77),
        );
        let rep_outer = outer.receive_intake(
            &mut cx,
            FileIntakeSource::DragAndDrop,
            mixed.clone(),
            Some(77),
        );
        assert!(!rep_inner.ignored_nested_duplicate);
        assert!(rep_outer.ignored_nested_duplicate);
        assert!(outer.accepted_files().is_empty());

        // Button picker produces the exact same accepted & rejected report as drag-and-drop:
        let rep_btn = mirror.receive_intake(
            &mut cx,
            FileIntakeSource::KeyboardOrButtonPicker,
            mixed,
            None,
        );
        assert_eq!(rep_inner.accepted, rep_btn.accepted);
        assert_eq!(rep_inner.rejected, rep_btn.rejected);
        assert_eq!(inner.accepted_files().len(), 2);
        assert_eq!(inner.last_rejections().len(), 2);

        // Cancelling the file picker preserves already-accepted files!
        inner.cancel_file_picker(&mut cx);
        assert_eq!(inner.picker_cancel_count(), 1);
        assert_eq!(inner.accepted_files().len(), 2);

        // Real Makepad `Event::Drop` over inner drop zone rect is also claimed strictly by `inner`!
        hw.draw(&mut cx, &mut root, 2.0);
        let inner_center = inner.zone_rect().pos + inner.zone_rect().size * 0.5;
        let drop_ev = Event::Drop(DropEvent {
            window_id: WindowId(0, 1),
            modifiers: KeyModifiers::default(),
            handled: std::sync::Arc::new(std::sync::Mutex::new(false)),
            abs: inner_center,
            items: std::sync::Arc::new(vec![DragItem::VirtualFile(
                makepad_platform::file_dialogs::VirtualFile {
                    name: "preview.png".to_owned(),
                    mime: "image/png".to_owned(),
                    bytes: std::sync::Arc::from(&b"png"[..]),
                    size: 4_096,
                },
            )]),
        });
        root.handle_event(&mut cx, &drop_ev, &mut Scope::empty());
        assert_eq!(inner.accepted_files().len(), 3);
        assert_eq!(outer.accepted_files().len(), 0);
    }

    #[cfg(feature = "pickers")]
    #[test]
    fn centered_scrolled_pickers_align_zero_offset_and_accept_pointer_clicks_without_click_through()
    {
        makepad_widgets::test_cx::on_test_cx(|| {
            let mut cx = makepad_widgets::test_cx::checkout_test_cx(register_kit);
            let mut root = cx.with_vm(|vm| {
                let value = script_eval!(vm, {
                    use mod.prelude.widgets.*
                    use mod.widgets.*
                    use mod.kit.*

                    View{
                        width: Fill
                        height: Fill
                        flow: Down
                        scroller := ScrollYView{
                            width: Fill
                            height: Fill
                            flow: Down
                            align: Align{ x: 0.5 }
                            padding: Inset{ top: 140.0 bottom: 320.0 left: 24.0 right: 24.0 }
                            col := View{
                                width: 520.0
                                height: Fit
                                flow: Down
                                spacing: 14.0
                                clip_x: false
                                clip_y: false

                                dp := KitDatePicker{
                                    label: "Release date"
                                    value_iso: "2026-03-15"
                                }
                                tp := KitTimePicker{
                                    label: "Cutoff time"
                                    value_24h: "09:30"
                                }
                                cp := KitColorPicker{
                                    label: "Accent color"
                                    value_hex: "#2563EB"
                                }
                                trap_btn := KitButton{
                                    width: Fill
                                    height: 220.0
                                    text: "Underlying trap button"
                                }
                                View{ width: Fill height: 480.0 }
                            }
                        }
                        host := KitHost{}
                    }
                });
                WidgetRef::script_from_value(vm, value)
            });

            let mut hw = HeadlessWindow::new(&mut cx, dvec2(1200.0, 800.0));
            hw.draw(&mut cx, &mut root, 2.0);

            // Scroll the centered `ScrollYView` down by 60px (mirroring `center_scroll` on Web):
            root.view(&cx, ids!(scroller))
                .set_scroll_pos(&mut cx, dvec2(0.0, 60.0));
            hw.draw(&mut cx, &mut root, 2.0);

            let expected_center_x = (1200.0 - 520.0) * 0.5;
            let trap_btn = root.button(&cx, ids!(trap_btn));

            // 1. KitDatePicker: real click on trigger button -> zero X offset -> real click on calendar cell!
            let dp = root.kit_date_picker(&cx, ids!(dp));
            let dp_trig_rect = crate::components::host::resolved_area_rect(
                &cx,
                root.widget(&cx, ids!(dp.control_row.trigger_btn)).area(),
            )
            .expect("resolved dp trigger rect");
            assert!(
                dp_trig_rect.pos.x > expected_center_x + 400.0,
                "trigger must be horizontally centered ({dp_trig_rect:?})"
            );
            let dp_trig_pt = dp_trig_rect.pos + dp_trig_rect.size * 0.5;
            let _ = cx.capture_actions(|cx| {
                root.handle_event(cx, &mouse_down(dp_trig_pt, 1.0), &mut Scope::empty());
                root.handle_event(cx, &mouse_up(dp_trig_pt, 1.05), &mut Scope::empty());
            });
            hw.draw(&mut cx, &mut root, 2.0);
            let nf = next_frame_event(&mut cx, 1, 1.25);
            root.handle_event(&mut cx, &nf, &mut Scope::empty());
            hw.draw(&mut cx, &mut root, 2.0);

            assert!(dp.is_popup_open());
            let dp_anchor = dp.anchor_rect().expect("dp anchor rect");
            let dp_popup = dp.popup_rect().expect("dp popup rect");
            assert!(
                (dp_anchor.pos.x - expected_center_x).abs() < 1.0,
                "dp anchor_rect must include Align{{x: 0.5}} shift, got {dp_anchor:?}"
            );
            assert!(
                (dp_popup.pos.x - dp_anchor.pos.x).abs() < 1.0,
                "dp popup_rect X must align with centered anchor_rect ({dp_popup:?} vs {dp_anchor:?})"
            );
            assert!(
                (dp_popup.pos.y - (dp_anchor.pos.y + dp_anchor.size.y + 4.0)).abs() < 1.5,
                "dp popup_rect Y must sit 4px below scrolled anchor_rect ({dp_popup:?} vs {dp_anchor:?})"
            );

            // Click a real calendar day cell near the middle of the 6x7 grid (overlapping `trap_btn`!):
            let cell_click = dvec2(dp_popup.pos.x + 120.0, dp_popup.pos.y + 145.0);
            let acts = cx.capture_actions(|cx| {
                root.handle_event(cx, &mouse_down(cell_click, 2.0), &mut Scope::empty());
                root.handle_event(cx, &mouse_up(cell_click, 2.05), &mut Scope::empty());
            });
            assert!(
                !dp.is_popup_open(),
                "clicking a date cell must commit and close"
            );
            assert_ne!(
                dp.committed(),
                Some(CalendarDate::try_new(2026, 3, 15).unwrap()),
                "clicking a different calendar cell must update committed date"
            );
            assert!(
                !trap_btn.clicked(&acts),
                "closing DatePicker on cell click must never leak MouseUp to underlying trap_btn"
            );
            hw.draw(&mut cx, &mut root, 2.0);

            // 2. KitTimePicker: real click on trigger -> zero X offset -> real click on time slot!
            let tp = root.kit_time_picker(&cx, ids!(tp));
            let tp_trig_rect = crate::components::host::resolved_area_rect(
                &cx,
                root.widget(&cx, ids!(tp.control_row.trigger_btn)).area(),
            )
            .expect("resolved tp trigger rect");
            let tp_trig_pt = tp_trig_rect.pos + tp_trig_rect.size * 0.5;
            let _ = cx.capture_actions(|cx| {
                root.handle_event(cx, &mouse_down(tp_trig_pt, 3.0), &mut Scope::empty());
                root.handle_event(cx, &mouse_up(tp_trig_pt, 3.05), &mut Scope::empty());
            });
            hw.draw(&mut cx, &mut root, 2.0);
            let nf = next_frame_event(&mut cx, 2, 3.25);
            root.handle_event(&mut cx, &nf, &mut Scope::empty());
            hw.draw(&mut cx, &mut root, 2.0);

            assert!(tp.is_popup_open());
            let tp_anchor = tp.anchor_rect().expect("tp anchor rect");
            let tp_popup = tp.popup_rect().expect("tp popup rect");
            assert!(
                (tp_popup.pos.x - tp_anchor.pos.x).abs() < 1.0,
                "tp popup_rect X must align with centered anchor_rect ({tp_popup:?} vs {tp_anchor:?})"
            );
            let slot_click = dvec2(tp_popup.pos.x + 60.0, tp_popup.pos.y + 52.0);
            let acts = cx.capture_actions(|cx| {
                root.handle_event(cx, &mouse_down(slot_click, 4.0), &mut Scope::empty());
                root.handle_event(cx, &mouse_up(slot_click, 4.05), &mut Scope::empty());
            });
            assert!(
                !tp.is_popup_open(),
                "clicking a time slot must commit and close"
            );
            assert_ne!(
                tp.committed(),
                Some(LocalTime::try_from_hm(9, 30).unwrap()),
                "clicking a different time row must update committed time"
            );
            assert!(
                !trap_btn.clicked(&acts),
                "closing TimePicker on row click must never leak MouseUp to underlying trap_btn"
            );
            hw.draw(&mut cx, &mut root, 2.0);

            // 3. KitColorPicker: real click on Swatch button -> zero X offset -> drag SV + click Apply!
            let cp = root.kit_color_picker(&cx, ids!(cp));
            let initial_color = cp.committed();
            let cp_open_rect = crate::components::host::resolved_area_rect(
                &cx,
                root.widget(&cx, ids!(cp.control_row.open_btn)).area(),
            )
            .expect("resolved cp open_btn rect");
            let cp_open_pt = cp_open_rect.pos + cp_open_rect.size * 0.5;
            let _ = cx.capture_actions(|cx| {
                root.handle_event(cx, &mouse_down(cp_open_pt, 5.0), &mut Scope::empty());
                root.handle_event(cx, &mouse_up(cp_open_pt, 5.05), &mut Scope::empty());
            });
            hw.draw(&mut cx, &mut root, 2.0);
            let nf = next_frame_event(&mut cx, 3, 5.25);
            root.handle_event(&mut cx, &nf, &mut Scope::empty());
            hw.draw(&mut cx, &mut root, 2.0);

            assert!(cp.is_popup_open());
            let cp_anchor = cp.anchor_rect().expect("cp anchor rect");
            let cp_popup = cp.popup_rect().expect("cp popup rect");
            assert!(
                (cp_popup.pos.x - cp_anchor.pos.x).abs() < 1.0,
                "cp popup_rect X must align with centered anchor_rect ({cp_popup:?} vs {cp_anchor:?})"
            );

            // Drag inside SV square and release, then click Apply button at bottom-right of popup:
            let sv_start = dvec2(cp_popup.pos.x + 40.0, cp_popup.pos.y + 40.0);
            let sv_end = dvec2(cp_popup.pos.x + 180.0, cp_popup.pos.y + 24.0);
            let _ = cx.capture_actions(|cx| {
                root.handle_event(cx, &mouse_down(sv_start, 6.0), &mut Scope::empty());
                root.handle_event(cx, &mouse_move(sv_end, 6.03), &mut Scope::empty());
                root.handle_event(cx, &mouse_up(sv_end, 6.06), &mut Scope::empty());
            });
            assert_ne!(
                cp.committed(),
                initial_color,
                "dragging SV square inside open ColorPicker popup must commit new color on release"
            );
            let apply_pt = dvec2(
                cp_popup.pos.x + cp_popup.size.x - 12.0 - 32.0,
                cp_popup.pos.y + 12.0 + 178.0 + 14.0,
            );
            let acts = cx.capture_actions(|cx| {
                root.handle_event(cx, &mouse_down(apply_pt, 7.0), &mut Scope::empty());
                root.handle_event(cx, &mouse_up(apply_pt, 7.05), &mut Scope::empty());
            });
            assert!(
                !cp.is_popup_open(),
                "clicking Apply button must close ColorPicker"
            );
            assert!(
                !trap_btn.clicked(&acts),
                "Apply button MouseUp must never click through onto underlying trap_btn"
            );

            // Programmatically opening a second picker in the same window pass must supersede
            // and auto-close the previously open picker so two popups never fight over sweep_lock:
            dp.open_popup(&mut cx);
            hw.draw(&mut cx, &mut root, 2.0);
            assert!(dp.is_popup_open());
            tp.open_popup(&mut cx);
            let nf_sup = next_frame_event(&mut cx, 2, 8.0);
            root.handle_event(&mut cx, &nf_sup, &mut Scope::empty());
            hw.draw(&mut cx, &mut root, 2.0);
            assert!(
                !dp.is_popup_open() && tp.is_popup_open(),
                "opening TimePicker in the same pass must auto-close DatePicker"
            );
            tp.close_popup(&mut cx);
        });
    }

    #[cfg(feature = "pickers")]
    #[test]
    fn tag_input_chips_and_inline_input_are_vertically_centered_with_symmetric_margins() {
        makepad_widgets::test_cx::on_test_cx(|| {
            let mut cx = makepad_widgets::test_cx::checkout_test_cx(register_kit);
            let mut root = cx.with_vm(|vm| {
                let value = script_eval!(vm, {
                    use mod.prelude.widgets.*
                    use mod.widgets.*
                    use mod.kit.*

                    View{
                        width: 520.0
                        height: Fit
                        padding: 20.0
                        tags := KitTagInput{
                            label: "Project topics & owners"
                        }
                    }
                });
                WidgetRef::script_from_value(vm, value)
            });

            let tags = root.kit_tag_input(&cx, ids!(tags));
            tags.set_tags(
                &mut cx,
                vec![
                    TagItem::new("t-makepad", "Makepad"),
                    TagItem::new("t-rust", "Rust"),
                ],
            );

            let mut hw = HeadlessWindow::new(&mut cx, dvec2(640.0, 240.0));
            hw.draw(&mut cx, &mut root, 2.0);

            let frame_r = root.widget(&cx, ids!(tags.frame)).area().rect(&cx);
            let chip0_r = root.widget(&cx, ids!(tags.frame.chip_0)).area().rect(&cx);
            let chip1_r = root.widget(&cx, ids!(tags.frame.chip_1)).area().rect(&cx);
            let rm0_r = root
                .widget(&cx, ids!(tags.frame.chip_0.chip_rm))
                .area()
                .rect(&cx);
            let inp_r = root.widget(&cx, ids!(tags.frame.input)).area().rect(&cx);

            assert!(
                (frame_r.size.y - 32.0).abs() < 0.05,
                "single-row KitTagInput frame height must match 32px h-8 standard, got {frame_r:?}"
            );
            let top_gap = chip0_r.pos.y - frame_r.pos.y;
            let bot_gap = (frame_r.pos.y + frame_r.size.y) - (chip0_r.pos.y + chip0_r.size.y);
            assert!(
                (top_gap - 4.0).abs() < 0.05 && (bot_gap - 4.0).abs() < 0.05,
                "chip top/bottom margins must be symmetric 4.0px/4.0px, got top={top_gap} bottom={bot_gap}"
            );
            let frame_mid_y = frame_r.pos.y + frame_r.size.y * 0.5;
            for (name, r) in [
                ("chip_0", chip0_r),
                ("chip_1", chip1_r),
                ("chip_rm", rm0_r),
                ("input", inp_r),
            ] {
                let mid_y = r.pos.y + r.size.y * 0.5;
                assert!(
                    (mid_y - frame_mid_y).abs() < 0.05,
                    "{name} vertical center ({mid_y}) must match frame center ({frame_mid_y})"
                );
            }
        });
    }

    #[test]
    fn web_ime_pinyin_preedit_displays_inline_guards_enter_and_commits_or_cancels_cleanly() {
        makepad_widgets::test_cx::on_test_cx(|| {
            let mut cx = makepad_widgets::test_cx::checkout_test_cx(register_kit);
            let mut root = cx.with_vm(|vm| {
                let value = script_eval!(vm, {
                    use mod.prelude.widgets.*
                    use mod.widgets.*
                    use mod.kit.*

                    View{
                        width: 480.0
                        height: 240.0
                        flow: Down
                        padding: 16.0
                        spacing: 12.0
                        inp := KitTextInputSm{
                            empty_text: "Filter tokens (28px)..."
                        }
                    }
                });
                WidgetRef::script_from_value(vm, value)
            });

            let mut hw = HeadlessWindow::new(&mut cx, dvec2(480.0, 240.0));
            hw.draw(&mut cx, &mut root, 2.0);

            let inp = root.kit_text_input(&cx, ids!(inp));
            inp.focus(&mut cx);
            settle_focus(&mut cx, &root);

            // 1. Live Web IME preedit stream (`ToWasmTextInput { replace_last: true }`):
            for pre in ["h", "ha", "ha'h", "ha'ha", "ha'ha'h", "ha'ha'ha"] {
                root.handle_event(
                    &mut cx,
                    &Event::TextInput(TextInputEvent {
                        input: pre.to_owned(),
                        replace_last: true,
                        was_paste: false,
                        ..Default::default()
                    }),
                    &mut Scope::empty(),
                );
                hw.draw(&mut cx, &mut root, 2.0);
                assert_eq!(inp.text(), pre);
                assert!(
                    inp.is_composing(),
                    "inline Pinyin preedit {pre:?} must mark input as actively composing"
                );
            }

            // 2. Pressing Enter while composing finalizes raw ASCII Pinyin in-place without Returned:
            //    First test normal IME candidate commit (`replace_last: false`, `"哈哈哈"`):
            root.handle_event(
                &mut cx,
                &Event::TextInput(TextInputEvent {
                    input: "哈哈哈".to_owned(),
                    replace_last: false,
                    was_paste: false,
                    ..Default::default()
                }),
                &mut Scope::empty(),
            );
            hw.draw(&mut cx, &mut root, 2.0);
            assert_eq!(inp.text(), "哈哈哈");
            assert!(
                !inp.is_composing(),
                "candidate commit must clear composition underline"
            );

            // 3. Mid-text IME composition followed by Escape cancellation (`replace_last: true, ""`):
            root.handle_event(
                &mut cx,
                &Event::TextInput(TextInputEvent {
                    input: "ni'hao".to_owned(),
                    replace_last: true,
                    was_paste: false,
                    ..Default::default()
                }),
                &mut Scope::empty(),
            );
            assert_eq!(inp.text(), "哈哈哈ni'hao");
            assert!(inp.is_composing());
            root.handle_event(
                &mut cx,
                &Event::TextInput(TextInputEvent {
                    input: String::new(),
                    replace_last: true,
                    was_paste: false,
                    ..Default::default()
                }),
                &mut Scope::empty(),
            );
            hw.draw(&mut cx, &mut root, 2.0);
            assert_eq!(
                inp.text(),
                "哈哈哈",
                "cancelling IME preedit must cleanly remove only the uncommitted Pinyin span"
            );
            assert!(!inp.is_composing());
        });
    }

    #[test]
    fn v06_shadcn_code_block_copies_pure_source_without_line_numbers_and_preserves_rebake() {
        let mut cx = fresh_test_cx();
        let mut hw = HeadlessWindow::new(&mut cx, dvec2(960.0, 720.0));
        let build = |vm: &mut ScriptVm| {
            script_eval!(vm, {
                use mod.prelude.widgets.*
                use mod.kit.*
                View{
                    width: Fill
                    height: Fill
                    flow: Down
                    cb := KitCodeBlock{
                        title: "src/main.rs"
                        language: "rust"
                        code: "fn main() {\n    println!(\"hello\");\n}"
                    }
                    dir := KitDirection{
                        rtl: false
                        KitKbd{ text: "⌘K" }
                    }
                    ar := KitAspectRatio{
                        width: 160.0
                        ratio: 2.0
                    }
                    host := KitHost{}
                }
            })
        };
        let mut root = cx.with_vm(|vm| {
            let v = build(vm);
            WidgetRef::script_from_value(vm, v)
        });
        cx.widget_tree().set_root_widget(root.clone());
        hw.draw(&mut cx, &mut root, 2.0);

        let cb = root.kit_code_block(&cx, ids!(cb));
        let extracted = cb.code();
        assert_eq!(extracted, "fn main() {\n    println!(\"hello\");\n}");
        let selectable_full = root
            .kit_code_container(&cx, ids!(cb.cb_container))
            .borrow()
            .expect("cb_container")
            .code_text();
        assert_eq!(selectable_full, "fn main() {\n    println!(\"hello\");\n}");
        assert!(
            !selectable_full.contains(" 1"),
            "copied code must never include left line-number gutter: {selectable_full:?}"
        );

        // Mutate runtime state on Direction & AspectRatio and verify preservation across Rebake:
        root.kit_direction(&cx, ids!(dir)).set_rtl(&mut cx, true);
        root.kit_aspect_ratio(&cx, ids!(ar)).set_ratio(&mut cx, 1.0);
        set_base_theme(&mut cx, BaseTheme::Dark);
        cx.with_vm(|vm| {
            let v = vm.with_reload(|vm| {
                register_kit(vm);
                build(vm)
            });
            root.script_apply(vm, &Apply::Rebake, &mut Scope::empty(), v);
        });
        assert!(root.kit_direction(&cx, ids!(dir)).is_rtl());
    }

    #[cfg(all(feature = "overlays", feature = "forms"))]
    #[test]
    fn v06_shadcn_alert_dialog_blocks_scrim_click_away_and_otp_strips_paste_separators() {
        makepad_widgets::test_cx::on_test_cx(|| {
            let mut cx = makepad_widgets::test_cx::checkout_test_cx(register_kit);
            let mut hw = HeadlessWindow::new(&mut cx, dvec2(960.0, 720.0));
            let mut root = cx.with_vm(|vm| {
                let v = script_eval!(vm, {
                    use mod.prelude.widgets.*
                    use mod.kit.*
                    View{
                        width: Fill
                        height: Fill
                        flow: Down
                        opener := KitButton{ text: "Open" }
                        otp := KitInputOtp{ slot_count: 6 }
                        adlg := KitAlertDialogDestructive{
                            title: "Delete?"
                            action_text: "Delete"
                            cancel_text: "Cancel"
                        }
                        host := KitHost{}
                    }
                });
                WidgetRef::script_from_value(vm, v)
            });
            cx.widget_tree().set_root_widget(root.clone());
            hw.draw(&mut cx, &mut root, 2.0);

            // 1. InputOTP: IME preedit must be ignored; pasted `"123-456"` must fill 6 digits & complete:
            let otp = root.kit_input_otp(&cx, ids!(otp));
            let otp_area = root.widget(&cx, ids!(otp)).area();
            cx.set_key_focus(otp_area);
            settle_focus(&mut cx, &root);
            let ime_actions = cx.capture_actions(|cx| {
                root.handle_event(
                    cx,
                    &Event::TextInput(TextInputEvent {
                        input: "123".to_owned(),
                        replace_last: true,
                        was_paste: false,
                        ..Default::default()
                    }),
                    &mut Scope::empty(),
                );
            });
            assert_eq!(otp.value(), "");
            assert!(otp.changed(&ime_actions).is_none());

            let paste_actions = cx.capture_actions(|cx| {
                root.handle_event(
                    cx,
                    &Event::TextInput(TextInputEvent {
                        input: "123-456".to_owned(),
                        replace_last: false,
                        was_paste: true,
                        ..Default::default()
                    }),
                    &mut Scope::empty(),
                );
            });
            assert_eq!(otp.value(), "123456");
            assert_eq!(otp.completed(&paste_actions).as_deref(), Some("123456"));

            // 2. AlertDialog: backdrop click at `(12, 12)` must NOT dismiss; Escape cancels & restores focus:
            let opener_area = root.widget(&cx, ids!(opener)).area();
            cx.set_key_focus(opener_area);
            settle_focus(&mut cx, &root);
            let adlg = root.kit_alert_dialog(&cx, ids!(adlg));
            adlg.open(&mut cx);
            hw.draw(&mut cx, &mut root, 2.0);
            assert!(adlg.is_open());

            root.handle_event(
                &mut cx,
                &Event::MouseDown(MouseDownEvent {
                    abs: dvec2(12.0, 12.0),
                    button: MouseButton::PRIMARY,
                    window_id: CxWindowPool::id_zero(),
                    modifiers: KeyModifiers::default(),
                    time: 1.0,
                    handled: Cell::new(Area::Empty),
                }),
                &mut Scope::empty(),
            );
            root.handle_event(
                &mut cx,
                &Event::MouseUp(MouseUpEvent {
                    abs: dvec2(12.0, 12.0),
                    button: MouseButton::PRIMARY,
                    window_id: CxWindowPool::id_zero(),
                    modifiers: KeyModifiers::default(),
                    time: 1.05,
                }),
                &mut Scope::empty(),
            );
            assert!(
                adlg.is_open(),
                "KitAlertDialog must block backdrop click-away dismissal"
            );

            let esc_actions = cx.capture_actions(|cx| {
                root.handle_event(
                    cx,
                    &Event::KeyDown(KeyEvent {
                        key_code: KeyCode::Escape,
                        is_repeat: false,
                        modifiers: KeyModifiers::default(),
                        time: 1.1,
                    }),
                    &mut Scope::empty(),
                );
            });
            assert!(!adlg.is_open());
            assert!(adlg.cancelled(&esc_actions));
        });
    }

    #[cfg(all(feature = "forms", feature = "pickers", feature = "workbench"))]
    #[test]
    fn v06_centered_widgets_hit_test_and_semantics_parts_align_after_parent_shift() {
        makepad_widgets::test_cx::on_test_cx(|| {
            let mut cx = makepad_widgets::test_cx::checkout_test_cx(register_kit);
            let mut hw = HeadlessWindow::new(&mut cx, dvec2(1440.0, 900.0));
            let mut root = cx.with_vm(|vm| {
                let v = script_eval!(vm, {
                    use mod.prelude.widgets.*
                    use mod.kit.*
                    View{
                        width: Fill
                        height: Fill
                        flow: Down
                        align: Align{ x: 0.5, y: 0.0 }
                        View{
                            width: 600.0
                            height: Fit
                            flow: Down
                            spacing: 12.0
                            mbar := KitMenubar{}
                            acc := KitAccordion{ width: Fill }
                            tg := KitToggleGroupOutline{}
                            cal := KitCalendar{}
                        }
                        host := KitHost{}
                    }
                });
                WidgetRef::script_from_value(vm, v)
            });
            cx.widget_tree().set_root_widget(root.clone());
            hw.draw(&mut cx, &mut root, 2.0);

            // 1. `semantics_part_area` resolves post-Align centered `x >= 400.0` for all 3 widgets:
            let mbar_w = root.widget(&cx, ids!(mbar));
            let mbar_tab0_area = mbar_w
                .borrow::<crate::components::workbench_ext::KitMenubar>()
                .expect("KitMenubar")
                .semantics_part_area(1);
            let mbar_tab0_rect = mbar_tab0_area.rect_union(&cx);
            assert!(
                mbar_tab0_rect.pos.x >= 400.0,
                "KitMenubar tab 0 must resolve post-Align x >= 400, got {:?}",
                mbar_tab0_rect
            );

            let tg_w = root.widget(&cx, ids!(tg));
            let tg_seg1_area = tg_w
                .borrow::<crate::components::forms_ext::KitToggleGroup>()
                .expect("KitToggleGroup")
                .semantics_part_area(2);
            let tg_seg1_rect = tg_seg1_area.rect_union(&cx);
            assert!(
                tg_seg1_rect.pos.x >= 400.0,
                "KitToggleGroup segment 1 must resolve post-Align x >= 400, got {:?}",
                tg_seg1_rect
            );

            let acc_w = root.widget(&cx, ids!(acc));
            let acc_row1_area = acc_w
                .borrow::<crate::components::forms_ext::KitAccordion>()
                .expect("KitAccordion")
                .semantics_part_area(2);
            let acc_row1_rect = acc_row1_area.rect_union(&cx);
            assert!(
                acc_row1_rect.pos.x >= 400.0,
                "KitAccordion row 1 must resolve post-Align x >= 400, got {:?}",
                acc_row1_rect
            );

            // 2. Pointer clicks at post-Align screen coordinates hit ToggleGroup & Accordion:
            let tg_pt = tg_seg1_rect.pos + tg_seg1_rect.size * 0.5;
            let tg_acts = cx.capture_actions(|cx| {
                root.handle_event(cx, &mouse_down(tg_pt, 0.1), &mut Scope::empty());
                root.handle_event(cx, &mouse_up(tg_pt, 0.12), &mut Scope::empty());
            });
            assert_eq!(
                root.kit_toggle_group(&cx, ids!(tg))
                    .changed(&tg_acts)
                    .as_deref(),
                Some(&["center".to_owned()][..])
            );

            let acc_pt = acc_row1_rect.pos + acc_row1_rect.size * 0.5;
            let acc_acts = cx.capture_actions(|cx| {
                root.handle_event(cx, &mouse_down(acc_pt, 0.2), &mut Scope::empty());
                root.handle_event(cx, &mouse_up(acc_pt, 0.22), &mut Scope::empty());
            });
            assert_eq!(
                root.kit_accordion(&cx, ids!(acc))
                    .changed(&acc_acts)
                    .as_deref(),
                Some(&["item-2".to_owned()][..])
            );

            // 3. Clicking Menubar tab 0 at post-Align screen coordinates opens popup & `close()` unlocks:
            let mbar_pt = mbar_tab0_rect.pos + mbar_tab0_rect.size * 0.5;
            root.handle_event(&mut cx, &mouse_down(mbar_pt, 0.3), &mut Scope::empty());
            root.handle_event(&mut cx, &mouse_up(mbar_pt, 0.32), &mut Scope::empty());
            hw.draw(&mut cx, &mut root, 2.0);
            assert!(
                cx.sweep_lock_area().is_some(),
                "KitMenubar popup must engage sweep_lock while open"
            );
            root.kit_menubar(&cx, ids!(mbar)).close(&mut cx);
            assert!(
                cx.sweep_lock_area().is_none(),
                "KitMenubar::close must release sweep_lock cleanly"
            );
        });
    }

    #[cfg(all(
        feature = "forms",
        feature = "feedback",
        feature = "dropzone",
        feature = "data"
    ))]
    #[test]
    fn v06_otp_native_select_file_drop_dialog_and_direct_tree_view_contracts() {
        use makepad_widgets::makepad_platform::file_dialogs::{FileDialogAction, VirtualFile};
        use std::sync::Arc;

        makepad_widgets::test_cx::on_test_cx(|| {
            let mut cx = makepad_widgets::test_cx::checkout_test_cx(register_kit);
            let mut hw = HeadlessWindow::new(&mut cx, dvec2(1280.0, 900.0));
            let mut root = cx.with_vm(|vm| {
                let v = script_eval!(vm, {
                    use mod.prelude.widgets.*
                    use mod.kit.*
                    View{
                        width: Fill
                        height: Fill
                        flow: Down
                        align: Align{ x: 0.5, y: 0.0 }
                        View{
                            width: 560.0
                            height: Fit
                            flow: Down
                            spacing: 12.0
                            av := KitAvatar{ name: "陈晨", status: "online" }
                            otp := KitInputOtp{ slot_count: 6, value: "482" }
                            nsel := KitNativeSelect{ width: 260.0 }
                            fdrop := KitFileDrop{
                                zone_id: "outer-dlg"
                                drop_box +: {
                                    nested_slot +: {
                                        fdrop_in := KitFileDrop{
                                            zone_id: "inner-dlg"
                                            multiple: false
                                        }
                                    }
                                }
                            }
                            tv := KitTreeView{ width: Fill, height: 180.0 }
                        }
                        host := KitHost{}
                    }
                });
                WidgetRef::script_from_value(vm, v)
            });
            cx.widget_tree().set_root_widget(root.clone());

            // Populate 600-node tree to verify bounded zero-WidgetRef mounting & post-Align semantics:
            let mut specs = Vec::with_capacity(610);
            for g in 0..10 {
                let gid = format!("grp-{g}");
                specs.push(crate::components::tree_view::TreeNodeSpec::folder(
                    &gid,
                    None,
                    format!("group-{g}"),
                ));
                for item in 0..59 {
                    specs.push(crate::components::tree_view::TreeNodeSpec::leaf(
                        format!("{gid}-leaf-{item}"),
                        Some(&gid),
                        format!("file_{item}.rs"),
                    ));
                }
            }
            let tv_ref = root.kit_tree_view(&cx, ids!(tv));
            tv_ref.try_set_nodes(&mut cx, specs).expect("valid tree");
            for g in 0..10 {
                let _ = tv_ref.expand_node(&mut cx, &format!("grp-{g}"));
            }
            hw.draw(&mut cx, &mut root, 2.0);

            assert_eq!(tv_ref.visible_row_count(), 600);
            assert!(
                tv_ref.mounted_row_count() <= 16,
                "600-row direct KitTreeView must mount <= 16 rows, got {}",
                tv_ref.mounted_row_count()
            );
            let mut child_count = 0usize;
            root.widget(&cx, ids!(tv))
                .children(&mut |_, _| child_count += 1);
            assert_eq!(
                child_count, 0,
                "Direct GPU KitTreeView must allocate zero child WidgetRefs"
            );
            let tv_row0_rect = root
                .widget(&cx, ids!(tv))
                .borrow::<crate::components::tree_view::KitTreeView>()
                .expect("KitTreeView")
                .semantics_part_area(1)
                .rect_union(&cx);
            assert!(
                tv_row0_rect.pos.x >= 350.0,
                "KitTreeView semantics_part_area must resolve post-Align x >= 350, got {:?}",
                tv_row0_rect
            );

            // 1. KitInputOtp DSL `value: "482"` seeds slots 0..3 and handles a11y REPLACE_TEXT:
            let otp_w = root.widget(&cx, ids!(otp));
            assert_eq!(root.kit_input_otp(&cx, ids!(otp)).value(), "482");
            let otp_uid = otp_w.widget_uid();
            let otp_acts = cx.capture_actions(|cx| {
                let mut inner = otp_w
                    .borrow_mut::<crate::components::forms_ext::KitInputOtp>()
                    .expect("KitInputOtp");
                let res = inner.handle_action(
                    cx,
                    &a11y_tree::ActionRequest {
                        req: 1,
                        node: a11y_tree::NodeId(otp_uid.0),
                        action: a11y_tree::Actions::REPLACE_TEXT,
                        arg: a11y_tree::ActionArg::Replace(3, 3, "905".to_owned()),
                    },
                    &mut Scope::empty(),
                );
                assert_eq!(res, a11y_tree::ActionResult::Handled);
            });
            assert_eq!(
                root.kit_input_otp(&cx, ids!(otp)).completed(&otp_acts),
                Some("482905".to_owned())
            );

            // 2. KitNativeSelect opens grouped popup on click, blocks disabled option, and commits enabled option:
            let nsel_rect = root.widget(&cx, ids!(nsel)).area().rect_union(&cx);
            let nsel_pt = nsel_rect.pos + nsel_rect.size * 0.5;
            root.handle_event(&mut cx, &mouse_down(nsel_pt, 0.2), &mut Scope::empty());
            root.handle_event(&mut cx, &mouse_up(nsel_pt, 0.22), &mut Scope::empty());
            hw.draw(&mut cx, &mut root, 2.0);
            assert!(
                cx.sweep_lock_area().is_some(),
                "KitNativeSelect grouped popup must engage sweep_lock"
            );
            let nsel_acts = cx.capture_actions(|cx| {
                root.handle_event(
                    cx,
                    &Event::KeyDown(KeyEvent {
                        key_code: KeyCode::ArrowDown,
                        is_repeat: false,
                        modifiers: KeyModifiers::default(),
                        time: 0.25,
                    }),
                    &mut Scope::empty(),
                );
                root.handle_event(
                    cx,
                    &Event::KeyDown(KeyEvent {
                        key_code: KeyCode::ReturnKey,
                        is_repeat: false,
                        modifiers: KeyModifiers::default(),
                        time: 0.28,
                    }),
                    &mut Scope::empty(),
                );
            });
            assert_eq!(
                root.kit_native_select(&cx, ids!(nsel)).changed(&nsel_acts),
                Some("done".to_owned())
            );
            assert!(
                cx.sweep_lock_area().is_none(),
                "KitNativeSelect commit must release sweep_lock"
            );

            // 3. KitFileDrop routes FileDialogAction strictly to matching dialog_id (outer vs nested inner):
            let inner_uid = root.widget(&cx, ids!(fdrop_in)).widget_uid();
            let inner_dlg_id = LiveId::from_num(live_id!(kit_file_drop_dlg).0, inner_uid.0);
            let loaded = cx.capture_actions(|cx| {
                cx.action(FileDialogAction::FileLoaded {
                    id: inner_dlg_id,
                    files: vec![VirtualFile {
                        name: "schema.json".to_owned(),
                        mime: "application/json".to_owned(),
                        bytes: Arc::from(&b"{}"[..]),
                        size: 2,
                    }],
                });
            });
            root.handle_event(&mut cx, &Event::Actions(loaded), &mut Scope::empty());
            assert_eq!(
                root.kit_file_drop(&cx, ids!(fdrop_in))
                    .accepted_files()
                    .len(),
                1
            );
            assert_eq!(
                root.kit_file_drop(&cx, ids!(fdrop)).accepted_files().len(),
                0,
                "Outer KitFileDrop must not consume nested inner FileDialogAction"
            );

            let cancelled = cx.capture_actions(|cx| {
                cx.action(FileDialogAction::FileCancelled { id: inner_dlg_id });
            });
            root.handle_event(&mut cx, &Event::Actions(cancelled), &mut Scope::empty());
            assert_eq!(
                root.kit_file_drop(&cx, ids!(fdrop_in))
                    .accepted_files()
                    .len(),
                1,
                "FileCancelled must preserve already-accepted files"
            );
            assert_eq!(
                root.kit_file_drop(&cx, ids!(fdrop_in))
                    .picker_cancel_count(),
                1
            );

            // 4. Compile-verify all custom GLSL shaders up front so zero `[E] draw shader` errors
            //    can occur at runtime on WebGL2 or Metal:
            cx.with_vm(|vm| {
                for (label, compiled) in [
                    (
                        "DrawKitAvatarDisc",
                        script_eval!(vm, {
                            mod.shader.test_compile_draw_source(
                                mod.kit.KitAvatar.draw_disc,
                                "glsl",
                                false
                            )
                        }),
                    ),
                    (
                        "DrawKitSpinnerArc",
                        script_eval!(vm, {
                            mod.shader.test_compile_draw_source(
                                mod.kit.KitSpinner.draw_arc,
                                "glsl",
                                false
                            )
                        }),
                    ),
                    (
                        "DrawKitFileDropZone",
                        script_eval!(vm, {
                            mod.shader.test_compile_draw_source(
                                mod.kit.KitFileDrop.draw_zone,
                                "glsl",
                                false
                            )
                        }),
                    ),
                    (
                        "DrawKitOtpSlot",
                        script_eval!(vm, {
                            mod.shader.test_compile_draw_source(
                                mod.kit.KitInputOtp.draw_slot,
                                "glsl",
                                false
                            )
                        }),
                    ),
                    (
                        "DrawKitNativeSelectPopup",
                        script_eval!(vm, {
                            mod.shader.test_compile_draw_source(
                                mod.kit.KitNativeSelect.draw_popup,
                                "glsl",
                                false
                            )
                        }),
                    ),
                    (
                        "DrawKitInputChrome",
                        script_eval!(vm, {
                            mod.shader.test_compile_draw_source(
                                mod.kit.KitNativeSelect.draw_chrome,
                                "glsl",
                                false
                            )
                        }),
                    ),
                    (
                        "DrawKitTreeSurface",
                        script_eval!(vm, {
                            mod.shader.test_compile_draw_source(
                                mod.kit.KitTreeView.draw_surface,
                                "glsl",
                                false
                            )
                        }),
                    ),
                    (
                        "DrawKitTreeRow",
                        script_eval!(vm, {
                            mod.shader.test_compile_draw_source(
                                mod.kit.KitTreeView.draw_row,
                                "glsl",
                                false
                            )
                        }),
                    ),
                ] {
                    let src = vm
                        .heap()
                        .string_with(compiled, |_heap, text| text.to_owned())
                        .expect("shader compiler returns string");
                    assert!(
                        !src.starts_with("ERRORS:") && !src.is_empty(),
                        "{label} GLSL compile failed: {src}"
                    );
                }
            });
        });
    }

    #[test]
    fn noto_sans_sc_three_tier_waterfall_covers_simplified_traditional_kana_and_rare_cjk_with_zero_baseline_shift(
    ) {
        assert_eq!(KIT_FONT_ASSETS.len(), 4);
        assert_eq!(KIT_CJK_FONT_ASSETS.len(), 3);
        makepad_widgets::test_cx::on_test_cx(|| {
            let mut cx = makepad_widgets::test_cx::checkout_test_cx(register_kit);
            let mut root = cx.with_vm(|vm| {
                let val = script_eval!(vm, {
                    use mod.prelude.widgets.*
                    use mod.widgets.*
                    use mod.kit.*
                    View{
                        width: 720 height: 220 flow: Down spacing: 8
                        row_reg := View{
                            width: Fill height: 32 flow: Right spacing: 12
                            en_reg := KitLabel{ text: "Geist UI 123" }
                            zh_reg := KitLabel{ text: "你好哈哈测试，繁體輸入臺灣，こんにちは、筱龘镕" }
                        }
                        row_mono := View{
                            width: Fill height: 32 flow: Right spacing: 12
                            en_mono := Label{
                                padding: 0
                                text: "let x = 42;"
                                draw_text +: { text_style: mod.kit.mono{ font_size: 10.25 line_spacing: 1.55 } }
                            }
                            zh_mono := Label{
                                padding: 0
                                text: "// 中文注释 繁體 筱龘镕"
                                draw_text +: { text_style: mod.kit.mono{ font_size: 10.25 line_spacing: 1.55 } }
                            }
                        }
                        inp := KitTextInput{
                            width: 320
                            text: "你好世界 · 繁體中文 · 筱龘镕"
                        }
                    }
                });
                WidgetRef::script_from_value(vm, val)
            });

            draw_headless(&mut cx, &mut root, 2.0);

            for (en_id, zh_id, label) in [
                (ids!(en_reg), ids!(zh_reg), "Geist + NotoSansSC"),
                (ids!(en_mono), ids!(zh_mono), "LiberationMono + NotoSansSC"),
            ] {
                let en_node = inspect_node::<Label>(&cx, &root.widget(&cx, en_id));
                let zh_node = inspect_node::<Label>(&cx, &root.widget(&cx, zh_id));
                let en_line = &en_node.text.as_ref().unwrap().lines[0];
                let zh_line = &zh_node.text.as_ref().unwrap().lines[0];
                assert!(
                    (en_line.baseline - zh_line.baseline).abs() <= 0.02,
                    "{label} baseline shifted: en={} vs zh={}",
                    en_line.baseline,
                    zh_line.baseline
                );
                assert!(
                    (en_line.rect.h - zh_line.rect.h).abs() <= 0.02,
                    "{label} line height shifted: en={} vs zh={}",
                    en_line.rect.h,
                    zh_line.rect.h
                );
            }

            let inp_w = root.widget(&cx, ids!(inp));
            let inp_node = inspect_node::<KitTextInput>(&cx, &inp_w);
            assert_eq!(inp_node.value, "你好世界 · 繁體中文 · 筱龘镕");
            // After initial lazy-tier load (`cjk_tier0`, `cjk_core`, `cjk_ext`), re-laying out
            // Simplified + Traditional + Kana + Rare CJK must produce zero new missing glyphs.
            let fonts_rc =
                cx.get_global::<std::rc::Rc<
                    std::cell::RefCell<makepad_widgets::makepad_draw::text::fonts::Fonts>,
                >>()
                .clone();
            let baseline_missing = fonts_rc.borrow().missing_glyphs();
            inp_w.borrow_mut::<KitTextInput>().unwrap().set_text(
                &mut cx,
                "你好哈哈测试 · 繁體臺灣香港 · こんにちはカタカナ · 筱龘镕",
            );
            draw_headless(&mut cx, &mut root, 2.0);
            assert_eq!(fonts_rc.borrow().missing_glyphs(), baseline_missing);
        });
    }
}
