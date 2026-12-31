//! Page metadata, copyable code snippets and `On This Page` outlines for the
//! `shadcn/ui`-faithful Makepad Kit Web documentation & component portal.
use makepad_kit::makepad_widgets::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TopSection {
    Docs,
    Components,
    Blocks,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PageId {
    Introduction,
    Installation,
    WorkspaceSettings,
    #[cfg(all(feature = "forms", feature = "overlays", feature = "feedback"))]
    CreateProject,
    #[cfg(all(
        feature = "forms",
        feature = "overlays",
        feature = "feedback",
        feature = "workbench",
        feature = "data",
        feature = "dock"
    ))]
    DataWorkbench,
    #[cfg(all(
        feature = "forms",
        feature = "feedback",
        feature = "workbench",
        feature = "graph",
        feature = "inspector",
        feature = "rich-text"
    ))]
    GraphStudio,
    #[cfg(all(
        feature = "forms",
        feature = "feedback",
        feature = "adaptive",
        feature = "pickers",
        feature = "dropzone"
    ))]
    AdaptiveWorkspace,
    #[cfg(feature = "feedback")]
    Alert,
    #[cfg(feature = "feedback")]
    Badge,
    #[cfg(feature = "workbench")]
    Breadcrumb,
    Button,
    #[cfg(feature = "graph")]
    CanvasViewport,
    Checkbox,
    #[cfg(feature = "pickers")]
    ColorPicker,
    #[cfg(feature = "forms")]
    Combobox,
    #[cfg(feature = "workbench")]
    CommandPalette,
    #[cfg(feature = "overlays")]
    ContextMenu,
    #[cfg(feature = "data")]
    DataGrid,
    #[cfg(feature = "pickers")]
    DatePicker,
    Dialog,
    Divider,
    #[cfg(feature = "dock")]
    DockLayout,
    #[cfg(feature = "adaptive")]
    Drawer,
    #[cfg(feature = "feedback")]
    EmptyState,
    Field,
    #[cfg(feature = "dropzone")]
    FileDrop,
    #[cfg(feature = "forms")]
    Form,
    #[cfg(feature = "graph")]
    GraphControls,
    Icon,
    IconButton,
    #[cfg(feature = "workbench")]
    InlineRename,
    Input,
    #[cfg(feature = "inspector")]
    InspectorPanel,
    #[cfg(feature = "rich-text")]
    MarkdownView,
    #[cfg(feature = "graph")]
    MiniMap,
    #[cfg(feature = "adaptive")]
    NavigationStack,
    #[cfg(feature = "graph")]
    NodeGraph,
    #[cfg(feature = "forms")]
    NumberInput,
    #[cfg(feature = "data")]
    Pagination,
    #[cfg(feature = "forms")]
    PasswordInput,
    #[cfg(feature = "forms")]
    RadioGroup,
    #[cfg(feature = "forms")]
    SearchInput,
    #[cfg(feature = "workbench")]
    ShortcutRecorder,
    #[cfg(feature = "workbench")]
    Sidebar,
    #[cfg(feature = "feedback")]
    Skeleton,
    #[cfg(feature = "forms")]
    Slider,
    #[cfg(feature = "workbench")]
    SplitPane,
    #[cfg(feature = "forms")]
    Textarea,
    Label,
    #[cfg(feature = "overlays")]
    Popover,
    #[cfg(feature = "feedback")]
    Progress,
    #[cfg(feature = "inspector")]
    PropertyGrid,
    Select,
    Switch,
    #[cfg(feature = "data")]
    Table,
    #[cfg(feature = "workbench")]
    Tabs,
    #[cfg(feature = "pickers")]
    TagInput,
    #[cfg(feature = "pickers")]
    TimePicker,
    #[cfg(feature = "feedback")]
    Toast,
    #[cfg(feature = "workbench")]
    Toolbar,
    Tooltip,
    #[cfg(feature = "data")]
    TreeView,
    #[cfg(feature = "data")]
    VirtualList,
    AspectRatio,
    ButtonGroup,
    Card,
    CodeBlock,
    Direction,
    Item,
    Kbd,
    ScrollArea,
    Typography,
    #[cfg(feature = "forms")]
    Accordion,
    #[cfg(feature = "forms")]
    Collapsible,
    #[cfg(feature = "forms")]
    InputGroup,
    #[cfg(feature = "forms")]
    InputOtp,
    #[cfg(feature = "forms")]
    NativeSelect,
    #[cfg(feature = "forms")]
    Questionnaire,
    #[cfg(feature = "forms")]
    Toggle,
    #[cfg(feature = "forms")]
    ToggleGroup,
    #[cfg(feature = "feedback")]
    Avatar,
    #[cfg(feature = "feedback")]
    Spinner,
    #[cfg(feature = "pickers")]
    Calendar,
    #[cfg(feature = "dropzone")]
    Attachment,
    #[cfg(feature = "overlays")]
    AlertDialog,
    #[cfg(feature = "overlays")]
    DropdownMenu,
    #[cfg(feature = "overlays")]
    HoverCard,
    #[cfg(feature = "workbench")]
    Menubar,
    #[cfg(feature = "workbench")]
    NavigationMenu,
    #[cfg(feature = "adaptive")]
    Carousel,
    #[cfg(feature = "adaptive")]
    Sheet,
    #[cfg(feature = "data")]
    Chart,
    #[cfg(feature = "rich-text")]
    Bubble,
    #[cfg(feature = "rich-text")]
    Marker,
    #[cfg(feature = "rich-text")]
    Message,
    #[cfg(feature = "rich-text")]
    MessageScroller,
    #[cfg(feature = "rich-text")]
    Trace,
}

pub struct PageMeta {
    pub id: PageId,
    pub slug: &'static str,
    pub default_case_id: &'static str,
    pub feature: Option<&'static str>,
    pub section: TopSection,
    pub sidebar_id: &'static [LiveId],
    pub container_id: &'static [LiveId],
    pub title: &'static str,
    pub lead: &'static str,
    pub toc: [(&'static str, f64); 5],
    pub keywords: &'static str,
    pub hero_code: &'static str,
    pub usage_code: &'static str,
}

impl PageId {
    pub const ALL: &'static [Self] = &[
        Self::Introduction,
        Self::Installation,
        Self::WorkspaceSettings,
        #[cfg(all(feature = "forms", feature = "overlays", feature = "feedback"))]
        Self::CreateProject,
        #[cfg(all(
            feature = "forms",
            feature = "overlays",
            feature = "feedback",
            feature = "workbench",
            feature = "data",
            feature = "dock"
        ))]
        Self::DataWorkbench,
        #[cfg(all(
            feature = "forms",
            feature = "feedback",
            feature = "workbench",
            feature = "graph",
            feature = "inspector",
            feature = "rich-text"
        ))]
        Self::GraphStudio,
        #[cfg(all(
            feature = "forms",
            feature = "feedback",
            feature = "adaptive",
            feature = "pickers",
            feature = "dropzone"
        ))]
        Self::AdaptiveWorkspace,
        #[cfg(feature = "feedback")]
        Self::Alert,
        #[cfg(feature = "feedback")]
        Self::Badge,
        #[cfg(feature = "workbench")]
        Self::Breadcrumb,
        Self::Button,
        #[cfg(feature = "graph")]
        Self::CanvasViewport,
        Self::Checkbox,
        #[cfg(feature = "pickers")]
        Self::ColorPicker,
        #[cfg(feature = "forms")]
        Self::Combobox,
        #[cfg(feature = "workbench")]
        Self::CommandPalette,
        #[cfg(feature = "overlays")]
        Self::ContextMenu,
        #[cfg(feature = "data")]
        Self::DataGrid,
        #[cfg(feature = "pickers")]
        Self::DatePicker,
        Self::Dialog,
        Self::Divider,
        #[cfg(feature = "dock")]
        Self::DockLayout,
        #[cfg(feature = "adaptive")]
        Self::Drawer,
        #[cfg(feature = "feedback")]
        Self::EmptyState,
        Self::Field,
        #[cfg(feature = "dropzone")]
        Self::FileDrop,
        #[cfg(feature = "forms")]
        Self::Form,
        #[cfg(feature = "graph")]
        Self::GraphControls,
        Self::Icon,
        Self::IconButton,
        #[cfg(feature = "workbench")]
        Self::InlineRename,
        Self::Input,
        #[cfg(feature = "inspector")]
        Self::InspectorPanel,
        #[cfg(feature = "rich-text")]
        Self::MarkdownView,
        #[cfg(feature = "graph")]
        Self::MiniMap,
        #[cfg(feature = "adaptive")]
        Self::NavigationStack,
        #[cfg(feature = "graph")]
        Self::NodeGraph,
        #[cfg(feature = "forms")]
        Self::NumberInput,
        #[cfg(feature = "data")]
        Self::Pagination,
        #[cfg(feature = "forms")]
        Self::PasswordInput,
        #[cfg(feature = "forms")]
        Self::RadioGroup,
        #[cfg(feature = "forms")]
        Self::SearchInput,
        #[cfg(feature = "workbench")]
        Self::ShortcutRecorder,
        #[cfg(feature = "workbench")]
        Self::Sidebar,
        #[cfg(feature = "feedback")]
        Self::Skeleton,
        #[cfg(feature = "forms")]
        Self::Slider,
        #[cfg(feature = "workbench")]
        Self::SplitPane,
        #[cfg(feature = "forms")]
        Self::Textarea,
        Self::Label,
        #[cfg(feature = "overlays")]
        Self::Popover,
        #[cfg(feature = "feedback")]
        Self::Progress,
        #[cfg(feature = "inspector")]
        Self::PropertyGrid,
        Self::Select,
        Self::Switch,
        #[cfg(feature = "data")]
        Self::Table,
        #[cfg(feature = "workbench")]
        Self::Tabs,
        #[cfg(feature = "pickers")]
        Self::TagInput,
        #[cfg(feature = "pickers")]
        Self::TimePicker,
        #[cfg(feature = "feedback")]
        Self::Toast,
        #[cfg(feature = "workbench")]
        Self::Toolbar,
        Self::Tooltip,
        #[cfg(feature = "data")]
        Self::TreeView,
        #[cfg(feature = "data")]
        Self::VirtualList,
        Self::AspectRatio,
        Self::ButtonGroup,
        Self::Card,
        Self::CodeBlock,
        Self::Direction,
        Self::Item,
        Self::Kbd,
        Self::ScrollArea,
        Self::Typography,
        #[cfg(feature = "forms")]
        Self::Accordion,
        #[cfg(feature = "forms")]
        Self::Collapsible,
        #[cfg(feature = "forms")]
        Self::InputGroup,
        #[cfg(feature = "forms")]
        Self::InputOtp,
        #[cfg(feature = "forms")]
        Self::NativeSelect,
        #[cfg(feature = "forms")]
        Self::Questionnaire,
        #[cfg(feature = "forms")]
        Self::Toggle,
        #[cfg(feature = "forms")]
        Self::ToggleGroup,
        #[cfg(feature = "feedback")]
        Self::Avatar,
        #[cfg(feature = "feedback")]
        Self::Spinner,
        #[cfg(feature = "pickers")]
        Self::Calendar,
        #[cfg(feature = "dropzone")]
        Self::Attachment,
        #[cfg(feature = "overlays")]
        Self::AlertDialog,
        #[cfg(feature = "overlays")]
        Self::DropdownMenu,
        #[cfg(feature = "overlays")]
        Self::HoverCard,
        #[cfg(feature = "workbench")]
        Self::Menubar,
        #[cfg(feature = "workbench")]
        Self::NavigationMenu,
        #[cfg(feature = "adaptive")]
        Self::Carousel,
        #[cfg(feature = "adaptive")]
        Self::Sheet,
        #[cfg(feature = "data")]
        Self::Chart,
        #[cfg(feature = "rich-text")]
        Self::Bubble,
        #[cfg(feature = "rich-text")]
        Self::Marker,
        #[cfg(feature = "rich-text")]
        Self::Message,
        #[cfg(feature = "rich-text")]
        Self::MessageScroller,
        #[cfg(feature = "rich-text")]
        Self::Trace,
    ];

    pub fn component_count() -> usize {
        PAGES
            .iter()
            .filter(|p| p.section == TopSection::Components)
            .count()
    }

    pub fn from_slug(raw: &str) -> Option<Self> {
        let cleaned = raw
            .trim()
            .trim_start_matches('#')
            .trim_start_matches('/')
            .split(['?', '&'])
            .next()
            .unwrap_or("")
            .trim_matches('/')
            .to_ascii_lowercase();
        if cleaned.is_empty() {
            return None;
        }
        if let Some(page) = PAGES.iter().find(|p| p.slug == cleaned) {
            return Some(page.id);
        }
        match cleaned.as_str() {
            "intro" | "docs" => Some(Self::Introduction),
            "install" => Some(Self::Installation),
            "settings" | "blocks" => Some(Self::WorkspaceSettings),
            #[cfg(all(feature = "forms", feature = "overlays", feature = "feedback"))]
            "createproject" | "new-project" | "project" => Some(Self::CreateProject),
            #[cfg(all(
                feature = "forms",
                feature = "overlays",
                feature = "feedback",
                feature = "workbench",
                feature = "data",
                feature = "dock"
            ))]
            "dataworkbench" | "workbench" | "sql-workbench" => Some(Self::DataWorkbench),
            #[cfg(all(
                feature = "forms",
                feature = "feedback",
                feature = "workbench",
                feature = "graph",
                feature = "inspector",
                feature = "rich-text"
            ))]
            "graphstudio" | "dag-studio" | "node-studio" => Some(Self::GraphStudio),
            #[cfg(all(
                feature = "forms",
                feature = "feedback",
                feature = "adaptive",
                feature = "pickers",
                feature = "dropzone"
            ))]
            "adaptiveworkspace" | "mobile-workspace" | "responsive-workspace" => {
                Some(Self::AdaptiveWorkspace)
            }
            "check-box" | "kitcheckbox" => Some(Self::Checkbox),
            #[cfg(feature = "forms")]
            "combo-box" | "kitcombobox" => Some(Self::Combobox),
            #[cfg(feature = "forms")]
            "kitform" => Some(Self::Form),
            "iconbutton" | "kiticonbutton" => Some(Self::IconButton),
            "text-input" | "textinput" | "kittextinput" => Some(Self::Input),
            #[cfg(feature = "forms")]
            "numberinput" | "kitnumberinput" | "number-field" => Some(Self::NumberInput),
            #[cfg(feature = "forms")]
            "passwordinput" | "kitpasswordinput" | "password" => Some(Self::PasswordInput),
            #[cfg(feature = "forms")]
            "radiogroup" | "kitradiogroup" | "radio" => Some(Self::RadioGroup),
            #[cfg(feature = "forms")]
            "searchinput" | "kitsearchinput" => Some(Self::SearchInput),
            #[cfg(feature = "forms")]
            "kitslider" => Some(Self::Slider),
            #[cfg(feature = "forms")]
            "text-area" | "kittextarea" => Some(Self::Textarea),
            #[cfg(feature = "overlays")]
            "contextmenu" | "kitcontextmenu" => Some(Self::ContextMenu),
            #[cfg(feature = "overlays")]
            "kitpopover" => Some(Self::Popover),
            #[cfg(feature = "feedback")]
            "kitalert" => Some(Self::Alert),
            #[cfg(feature = "feedback")]
            "kitbadge" => Some(Self::Badge),
            #[cfg(feature = "feedback")]
            "emptystate" | "kitemptystate" | "empty" => Some(Self::EmptyState),
            #[cfg(feature = "feedback")]
            "kitprogress" | "progress-bar" => Some(Self::Progress),
            #[cfg(feature = "feedback")]
            "kittoast" | "toaster" | "sonner" => Some(Self::Toast),
            #[cfg(feature = "feedback")]
            "kitskeleton" | "shimmer" | "placeholder" => Some(Self::Skeleton),
            #[cfg(feature = "dropzone")]
            "filedrop" | "kitfiledrop" | "dropzone" | "upload" => Some(Self::FileDrop),
            #[cfg(feature = "workbench")]
            "commandpalette" | "kitcommandpalette" | "command" | "cmdk" => {
                Some(Self::CommandPalette)
            }
            #[cfg(feature = "workbench")]
            "shortcutrecorder" | "kitshortcutrecorder" | "hotkey" | "keybinding" => {
                Some(Self::ShortcutRecorder)
            }
            #[cfg(feature = "workbench")]
            "kitbreadcrumb" | "breadcrumbs" => Some(Self::Breadcrumb),
            #[cfg(feature = "workbench")]
            "kitsidebar" | "navlist" => Some(Self::Sidebar),
            #[cfg(feature = "workbench")]
            "splitpane" | "kitsplitpane" | "resizable" | "splitter" => Some(Self::SplitPane),
            #[cfg(feature = "workbench")]
            "kittabs" | "tabbar" => Some(Self::Tabs),
            #[cfg(feature = "workbench")]
            "kittoolbar" | "actionbar" => Some(Self::Toolbar),
            #[cfg(feature = "data")]
            "datagrid" | "kitdatagrid" | "grid" | "data-table" | "datatable" => {
                Some(Self::DataGrid)
            }
            #[cfg(feature = "data")]
            "kitpagination" | "pager" => Some(Self::Pagination),
            #[cfg(feature = "data")]
            "kittable" => Some(Self::Table),
            #[cfg(feature = "data")]
            "treeview" | "kittreeview" | "filetree" | "tree" => Some(Self::TreeView),
            #[cfg(feature = "data")]
            "virtuallist" | "kitvirtuallist" | "portallist" => Some(Self::VirtualList),
            #[cfg(feature = "dock")]
            "docklayout" | "kitdocklayout" | "dock" => Some(Self::DockLayout),
            #[cfg(feature = "adaptive")]
            "kitdrawer" | "slide-panel" => Some(Self::Drawer),
            #[cfg(feature = "adaptive")]
            "navigationstack" | "kitnavigationstack" | "nav-stack" | "stack-navigation" => {
                Some(Self::NavigationStack)
            }
            #[cfg(feature = "pickers")]
            "datepicker" | "kitdatepicker" => Some(Self::DatePicker),
            #[cfg(feature = "pickers")]
            "timepicker" | "kittimepicker" | "clock" => Some(Self::TimePicker),
            #[cfg(feature = "pickers")]
            "colorpicker" | "kitcolorpicker" | "swatch" => Some(Self::ColorPicker),
            #[cfg(feature = "pickers")]
            "taginput" | "kittaginput" | "tags" | "chips" => Some(Self::TagInput),
            #[cfg(feature = "graph")]
            "canvasviewport" | "kitcanvasviewport" | "camera" | "viewport" => {
                Some(Self::CanvasViewport)
            }
            #[cfg(feature = "graph")]
            "graphcontrols" | "kitgraphcontrols" | "zoom-controls" => Some(Self::GraphControls),
            #[cfg(feature = "graph")]
            "minimap" | "kitminimap" | "overview-map" => Some(Self::MiniMap),
            #[cfg(feature = "graph")]
            "nodegraph" | "kitnodegraph" | "flowgraph" | "dag" => Some(Self::NodeGraph),
            #[cfg(feature = "workbench")]
            "inlinerename" | "kitinlinerename" | "rename" => Some(Self::InlineRename),
            #[cfg(feature = "inspector")]
            "propertygrid" | "kitpropertygrid" | "properties" => Some(Self::PropertyGrid),
            #[cfg(feature = "inspector")]
            "inspectorpanel" | "kitinspectorpanel" | "inspector" => Some(Self::InspectorPanel),
            #[cfg(feature = "rich-text")]
            "markdownview" | "kitmarkdownview" | "markdown" | "richtext" => {
                Some(Self::MarkdownView)
            }
            "separator" | "kitdivider" => Some(Self::Divider),
            "aspectratio" | "kitaspectratio" => Some(Self::AspectRatio),
            "buttongroup" | "kitbuttongroup" => Some(Self::ButtonGroup),
            "kitcard" => Some(Self::Card),
            "codeblock" | "kitcodeblock" => Some(Self::CodeBlock),
            "kitdirection" | "rtl" => Some(Self::Direction),
            "kititem" => Some(Self::Item),
            "kitkbd" | "keycap" => Some(Self::Kbd),
            "scrollarea" | "kitscrollarea" => Some(Self::ScrollArea),
            "kittypography" => Some(Self::Typography),
            #[cfg(feature = "forms")]
            "kitaccordion" => Some(Self::Accordion),
            #[cfg(feature = "forms")]
            "kitcollapsible" => Some(Self::Collapsible),
            #[cfg(feature = "forms")]
            "inputgroup" | "kitinputgroup" => Some(Self::InputGroup),
            #[cfg(feature = "forms")]
            "inputotp" | "kitinputotp" | "otp" => Some(Self::InputOtp),
            #[cfg(feature = "forms")]
            "nativeselect" | "kitnativeselect" => Some(Self::NativeSelect),
            #[cfg(feature = "forms")]
            "kitquestionnaire" => Some(Self::Questionnaire),
            #[cfg(feature = "forms")]
            "kittoggle" => Some(Self::Toggle),
            #[cfg(feature = "forms")]
            "togglegroup" | "kittogglegroup" => Some(Self::ToggleGroup),
            #[cfg(feature = "feedback")]
            "kitavatar" => Some(Self::Avatar),
            #[cfg(feature = "feedback")]
            "kitspinner" | "loading-spinner" => Some(Self::Spinner),
            #[cfg(feature = "pickers")]
            "kitcalendar" => Some(Self::Calendar),
            #[cfg(feature = "dropzone")]
            "kitattachment" => Some(Self::Attachment),
            #[cfg(feature = "overlays")]
            "alertdialog" | "kitalertdialog" => Some(Self::AlertDialog),
            #[cfg(feature = "overlays")]
            "dropdownmenu" | "kitdropdownmenu" => Some(Self::DropdownMenu),
            #[cfg(feature = "overlays")]
            "hovercard" | "kithovercard" => Some(Self::HoverCard),
            #[cfg(feature = "workbench")]
            "kitmenubar" => Some(Self::Menubar),
            #[cfg(feature = "workbench")]
            "navigationmenu" | "kitnavigationmenu" => Some(Self::NavigationMenu),
            #[cfg(feature = "adaptive")]
            "kitcarousel" => Some(Self::Carousel),
            #[cfg(feature = "adaptive")]
            "kitsheet" => Some(Self::Sheet),
            #[cfg(feature = "data")]
            "kitchart" | "data-chart" => Some(Self::Chart),
            #[cfg(feature = "rich-text")]
            "kitbubble" => Some(Self::Bubble),
            #[cfg(feature = "rich-text")]
            "kitmarker" => Some(Self::Marker),
            #[cfg(feature = "rich-text")]
            "kitmessage" => Some(Self::Message),
            #[cfg(feature = "rich-text")]
            "messagescroller" | "kitmessagescroller" => Some(Self::MessageScroller),
            #[cfg(feature = "rich-text")]
            "kittrace" => Some(Self::Trace),
            _ => None,
        }
    }

    pub fn index(self) -> usize {
        Self::ALL.iter().position(|&p| p == self).unwrap_or(0)
    }

    pub fn prev(self) -> Self {
        let i = self.index();
        if i == 0 {
            Self::ALL[Self::ALL.len() - 1]
        } else {
            Self::ALL[i - 1]
        }
    }

    pub fn next(self) -> Self {
        let i = self.index();
        Self::ALL[(i + 1) % Self::ALL.len()]
    }

    pub fn meta(self) -> &'static PageMeta {
        &PAGES[self.index()]
    }
}

pub const INSTALL_CARGO_SNIPPET: &str = r#"[dependencies]
makepad-kit = { git = "https://github.com/futuping/makepad-kit.git", default-features = false }"#;

pub fn install_cargo_snippet_for(feature: Option<&str>) -> String {
    match feature {
        Some(feat) if !feat.is_empty() => {
            let quoted = feat
                .split(',')
                .map(|s| format!("\"{}\"", s.trim()))
                .collect::<Vec<_>>()
                .join(", ");
            format!(
                "[dependencies]\nmakepad-kit = {{ git = \"https://github.com/futuping/makepad-kit.git\", default-features = false, features = [{quoted}] }}"
            )
        }
        _ => INSTALL_CARGO_SNIPPET.to_owned(),
    }
}

pub const INSTALL_NIX_SNIPPET: &str = r#"git clone https://github.com/futuping/makepad-kit.git
cd makepad-kit
nix develop --command ./scripts/build-web"#;

pub fn with_line_numbers(code: &str) -> (String, String) {
    let mut nums = String::new();
    let mut body = String::new();
    for (idx, line) in code.lines().enumerate() {
        if idx > 0 {
            nums.push('\n');
            body.push('\n');
        }
        nums.push_str(&format!("{:>2}", idx + 1));
        body.push_str(line);
    }
    (nums, body)
}

pub const PAGES: &[PageMeta] = &[
    PageMeta {
        id: PageId::Introduction,
        slug: "introduction",
        default_case_id: "docs/introduction",
        feature: None,
        section: TopSection::Docs,
        sidebar_id: ids!(nav_intro),
        container_id: ids!(page_intro),
        title: "Introduction",
        lead: "A Rust UI component kit for Makepad aligned to shadcn/ui Base, running natively on Desktop and WebGL2.",
        toc: [
            ("Overview", 0.0),
            ("Design Principles", 320.0),
            ("Component Catalog", 620.0),
            ("Architecture", 940.0),
            ("WebAssembly", 1180.0),
        ],
        keywords: "intro overview architecture rust makepad shadcn base tokens theme wasm webgl2",
        hero_code: r#"pub use makepad_kit::makepad_widgets;
use makepad_kit::prelude::*;

kit_app_main!(App);

script_mod! {
    use mod.prelude.widgets.*
    use mod.kit.*

    KitButton{ text: "Deploy workspace" }
}"#,
        usage_code: r#"fn script_mod(vm: &mut ScriptVm) -> ScriptValue {
    makepad_widgets::script_mod(vm);
    makepad_kit::script_mod(vm);
    self::script_mod(vm)
}"#,
    },
    PageMeta {
        id: PageId::Installation,
        slug: "installation",
        default_case_id: "docs/installation",
        feature: None,
        section: TopSection::Docs,
        sidebar_id: ids!(nav_install),
        container_id: ids!(page_install),
        title: "Installation",
        lead: "How to install Makepad Kit, register theme scripts, mount KitHost and package WebAssembly bundles.",
        toc: [
            ("Add Dependency", 0.0),
            ("Register Scripts", 280.0),
            ("Mount KitHost", 580.0),
            ("Theme Switching", 840.0),
            ("Build for Web", 1120.0),
        ],
        keywords: "install setup cargo nix flake kit_app_main script_mod kithost wasm web pages",
        hero_code: r#"pub use makepad_kit::makepad_widgets;
use makepad_kit::prelude::*;

kit_app_main!(App);

impl AppMain for App {
    fn script_mod(vm: &mut ScriptVm) -> ScriptValue {
        if !vm.is_reload() {
            set_base_theme(vm.cx_mut(), BaseTheme::Light);
        }
        makepad_widgets::script_mod(vm);
        makepad_kit::script_mod(vm);
        self::script_mod(vm)
    }
}"#,
        usage_code: r#"Window{
    pass.clear_color: mod.kit.palette.surface
    body +: {
        // Your application views...
        host := KitHost{}
    }
}"#,
    },
    PageMeta {
        id: PageId::WorkspaceSettings,
        slug: "workspace-settings",
        default_case_id: "blocks/workspace-settings",
        feature: None,
        section: TopSection::Blocks,
        sidebar_id: ids!(nav_settings),
        container_id: ids!(page_settings),
        title: "Workspace Settings",
        lead: "End-to-end interactive settings block combining all 12 v0.1 controls, validation, controlled switches and modal rollback.",
        toc: [
            ("Live Block", 0.0),
            ("Identity & Validation", 120.0),
            ("Regional & Release", 340.0),
            ("Security & Scopes", 520.0),
            ("Source Pattern", 780.0),
        ],
        keywords: "blocks settings form validation sso 2fa rollback modal dialog example demo",
        hero_code: r#"name_field := KitField{
    label: "Workspace name"
    required: true
    description: "Visible across member invites and audit exports."
}
region_select := KitSelect{
    option_ids: ["us-east", "eu-central", "ap-tokyo", "eu-legacy"]
    disabled_ids: ["eu-legacy"]
    selected_id: "eu-legacy"
}
two_fa_sw := KitSwitch{
    text: "Enforce hardware 2FA"
    controlled: true
}"#,
        usage_code: r#"// Cancel restores even grandfathered disabled IDs with zero echo actions:
self.ui
    .kit_select(cx, ids!(region_select))
    .restore_selected_id(cx, &self.committed.region_id);"#,
    },
    #[cfg(all(feature = "forms", feature = "overlays", feature = "feedback"))]
    PageMeta {
        id: PageId::CreateProject,
        slug: "create-project",
        default_case_id: "blocks/create-project",
        feature: Some("forms,overlays,feedback"),
        section: TopSection::Blocks,
        sidebar_id: ids!(nav_create_project),
        container_id: ids!(page_create_project),
        title: "Create Project",
        lead: "End-to-end v0.2 application block composing `forms`, `overlays`, and `feedback` over a deterministic local mock directory & provisioning service.",
        toc: [
            ("Live Block", 0.0),
            ("End-to-End Composition Contract", 640.0),
            ("Async Owner Race & Retry", 780.0),
            ("Single In-Flight & Alert/Toast", 920.0),
            ("Modal Rollback & Secret Hygiene", 1040.0),
        ],
        keywords: "blocks create project v0.2 form combobox textarea password number radio slider popover context-menu progress alert badge toast",
        hero_code: r#"// Cargo.toml: makepad-kit = { ..., features = ["forms", "overlays", "feedback"] }
cp_form := KitForm{
    submit_text: "Create project"
    cancel_text: "Reset draft"
    body +: {
        cp_name := KitField{ label: "Project name" required: true }
        cp_owner := KitComboBox{ a11y_name: "Project owner" async_mode: true }
        cp_desc := KitTextArea{ min_rows: 3 a11y_name: "Project description" }
        cp_secret := KitPasswordInput{ a11y_name: "Optional webhook secret" }
        cp_quota := KitNumberInput{ has_min: true min: 10.0 has_max: true max: 500.0 step: 10.0 value: 100.0 }
        cp_perm := KitRadioGroupHorizontal{ option_ids: ["read", "write", "admin"] ... }
        cp_retention := KitSlider{ min: 7.0 max: 90.0 step: 1.0 value: 30.0 }
    }
}"#,
        usage_code: r#"// Single in-flight submit lock + draft-preserving server error + single Toast commit:
if let Some(ticket) = form.submitted(actions) {
    progress.set_indeterminate(cx, true);
}
// Never log or display password plaintext — use redacted summaries only:
let secret_summary = password_input.redacted_summary();"#,
    },
    #[cfg(all(
        feature = "forms",
        feature = "overlays",
        feature = "feedback",
        feature = "workbench",
        feature = "data",
        feature = "dock"
    ))]
    PageMeta {
        id: PageId::DataWorkbench,
        slug: "data-workbench",
        default_case_id: "blocks/data-workbench",
        feature: Some("forms, overlays, feedback, workbench, data, dock"),
        section: TopSection::Blocks,
        sidebar_id: ids!(nav_data_workbench),
        container_id: ids!(page_data_workbench),
        title: "Data Workbench",
        lead: "End-to-end v0.3 Data Workbench block composing `KitTreeView`, duplicate-named `KitTabs`, a `10,000 × 12` editable `KitDataGrid`, unified `CommandId` execution across `KitToolbar` / `KitContextMenu` / `KitCommandPalette` / hotkeys, `KitShortcutRecorder`, `10,000`-option virtualized `KitComboBox`, and `KitDockLayout` recovery.",
        toc: [
            ("Workbench Surface", 0.0),
            ("Unified Command Bus", 380.0),
            ("Detail & Hotkey Conflict", 680.0),
            ("Dock Persistence & Recovery", 960.0),
            ("10k Virtualization Pool", 1220.0),
        ],
        keywords: "blocks data workbench v0.3 treeview tabs datagrid 10000 toolbar context-menu command-palette shortcut-recorder dock-layout virtual-list combobox",
        hero_code: r#"// Cargo.toml: makepad-kit = { ..., features = ["forms", "overlays", "feedback", "workbench", "data", "dock"] }
dw_toolbar := KitToolbar{ window_id: "main-win" target_id: "R42" }
dw_tree := KitTreeView{ width: 180 height: 320 }
dw_tabs := KitTabs{ width: Fill }
dw_grid := KitDataGrid{ width: Fill height: 260 }
dw_dock := KitDockLayout{ width: Fill height: 220 window_id: "main-win" }"#,
        usage_code: r#"// Toolbar, ContextMenu, CommandPalette, and hotkeys all emit the exact same
// `CommandInvoke { command_id, target_id, window_id }` and halt when disabled:
if let Some(inv) = registry.resolve_shortcut(&shortcut, "main-win", false, false) {
    // Same `(inv.command_id, inv.target_id, inv.window_id)` across all 4 entry points!
}"#,
    },
    #[cfg(all(
        feature = "forms",
        feature = "feedback",
        feature = "workbench",
        feature = "graph",
        feature = "inspector",
        feature = "rich-text"
    ))]
    PageMeta {
        id: PageId::GraphStudio,
        slug: "graph-studio",
        default_case_id: "blocks/graph-studio",
        feature: Some("forms, feedback, workbench, graph, inspector, rich-text"),
        section: TopSection::Blocks,
        sidebar_id: ids!(nav_graph_studio),
        container_id: ids!(page_graph_studio),
        title: "Graph Studio",
        lead: "End-to-end v0.4 Graph Studio block (`graph` experimental) composing `KitNodeGraph`, `KitMiniMap`, `KitGraphControls`, searchable node list, `KitInlineRename`, `KitInspectorPanel` (`KitPropertyGrid`), `KitMarkdownView`, hyperedges, cycle rejection, and reversible step-by-step undo.",
        toc: [
            ("Studio Surface", 0.0),
            ("Hyperedges & Cycle Guard", 460.0),
            ("Installation", 920.0),
            ("Usage", 1180.0),
            ("Undo Parity", 1420.0),
        ],
        keywords: "blocks graph studio v0.4 dag nodegraph minimap graph-controls inline-rename property-grid inspector-panel markdown-view hyperedge undo",
        hero_code: r#"// Cargo.toml: makepad-kit = { ..., features = ["forms", "feedback", "workbench", "graph", "inspector", "rich-text"] }
gs_controls := KitGraphControls{}
gs_graph := KitNodeGraph{ width: Fill height: 340 }
gs_minimap := KitMiniMap{ width: 184 height: 96 }
gs_rename := KitInlineRename{ width: 320 }
gs_inspector := KitInspectorPanel{ width: 324 }
gs_markdown := KitMarkdownView{ width: Fill }"#,
        usage_code: r#"// Host-owned `GraphStudioWorkspace` records 1 undo entry per accepted move, connect,
// rename, or batch property edit (`0` on Esc/blur/CycleDetected/host reject):
if let Some(commit) = graph.move_commit_requested(actions) {
    if workspace.apply_move_commit(&commit).is_ok() {
        graph.accept_move(cx, commit.tx_id, workspace.document().clone());
    }
}"#,
    },
    #[cfg(all(
        feature = "forms",
        feature = "feedback",
        feature = "adaptive",
        feature = "pickers",
        feature = "dropzone"
    ))]
    PageMeta {
        id: PageId::AdaptiveWorkspace,
        slug: "adaptive-workspace",
        default_case_id: "blocks/adaptive-workspace",
        feature: Some("forms, feedback, adaptive, pickers, dropzone"),
        section: TopSection::Blocks,
        sidebar_id: ids!(nav_adaptive_workspace),
        container_id: ids!(page_adaptive_workspace),
        title: "Adaptive Workspace",
        lead: "End-to-end v0.5 Adaptive Workspace block walking one live record draft (`R812`) bidirectionally across wide desktop (`1380px`), dock-threshold edges (`900px` vs `899px`), tablet (`768px`), narrow mobile (`390px`, `320px`), and landscape + soft-keyboard occlusion (`667×375`) with `KitNavigationStack`, `KitDrawer`, `KitDatePicker`, `KitTimePicker`, `KitColorPicker`, `KitTagInput`, `KitSkeletonRegion`, and `KitFileDrop`.",
        toc: [
            ("Workspace Surface", 0.0),
            ("Bidirectional Breakpoint Continuity", 520.0),
            ("Layered Back & Focus Preservation", 840.0),
            ("Installation", 1120.0),
            ("Usage", 1380.0),
        ],
        keywords: "blocks adaptive workspace v0.5 drawer navigation-stack date-picker time-picker color-picker tag-input skeleton file-drop responsive mobile breakpoint",
        hero_code: r##"// Cargo.toml: makepad-kit = { ..., features = ["forms", "feedback", "adaptive", "pickers", "dropzone"] }
aw_nav := KitNavigationStack{ width: Fill height: 320.0 }
aw_drawer := KitDrawer{ dock_breakpoint_px: 900.0 open: true }
aw_date := KitDatePicker{ value_iso: "2024-02-29" }
aw_time := KitTimePicker{ value_24h: "23:59" step_minutes: 15 }
aw_color := KitColorPicker{ value_hex: "#2563EB" }
aw_tags := KitTagInput{ max_tags: 6 }
aw_drop := KitFileDrop{ zone_id: "r812-drop" }"##,
        usage_code: r#"// Host-owned `AdaptiveWorkspaceModel` preserves R812 draft, scroll anchor, selection,
// cancelled color previews, and single Modal scrim lock across 1380px <-> 320px:
workspace.resize_viewport(390.0, 844.0, 0.0);
assert_eq!(workspace.expected_scrim_locks(), 1);"#,
    },
    #[cfg(feature = "feedback")]
    PageMeta {
        id: PageId::Alert,
        slug: "alert",
        default_case_id: "alert/default",
        feature: Some("feedback"),
        section: TopSection::Components,
        sidebar_id: ids!(nav_alert),
        container_id: ids!(page_alert),
        title: "Alert",
        lead: "Displays a callout for user attention (`features = [\"feedback\"]`) across `Default`, `Info`, `Success`, `Warning`, and `Destructive` tones with non-color-only icons, polite vs assertive live semantics, and narrow/200% action wrapping.",
        toc: [
            ("Overview", 0.0),
            ("Narrow Viewport & 200% Font Wrap", 460.0),
            ("Installation", 940.0),
            ("Usage", 1220.0),
            ("Accessibility", 1480.0),
        ],
        keywords: "alert callout banner status info success warning error destructive wrap feedback",
        hero_code: r#"// Cargo.toml: makepad-kit = { ..., features = ["feedback"] }
use mod.kit.*

KitAlertSuccess{
    title: "Project workspace provisioned"
    description: "All regional TLS certificates and audit sinks are active."
    action_text: "View audit log"
    dismissable: true
}"#,
        usage_code: r#"let alert = self.ui.kit_alert(cx, ids!(deploy_alert));
if alert.action_clicked(actions) {
    // Handle inline or wrapped alert action
}
if alert.dismissed(actions) {
    // Alert dismissed cleanly
}"#,
    },
    #[cfg(feature = "feedback")]
    PageMeta {
        id: PageId::Badge,
        slug: "badge",
        default_case_id: "badge/default",
        feature: Some("feedback"),
        section: TopSection::Components,
        sidebar_id: ids!(nav_badge),
        container_id: ids!(page_badge),
        title: "Badge",
        lead: "Displays a 20px status or numeric count pill (`features = [\"feedback\"]`) with zero-value display policies, `99+` overflow formatting preserving exact accessible counts, and optional button semantics.",
        toc: [
            ("Overview", 0.0),
            ("Zero Policy, Overflow Cap & Ellipsis", 420.0),
            ("Installation", 900.0),
            ("Usage", 1180.0),
            ("Accessibility", 1440.0),
        ],
        keywords: "badge pill tag chip count status overflow zero unread feedback",
        hero_code: r#"// Cargo.toml: makepad-kit = { ..., features = ["feedback"] }
use mod.kit.*

View{
    flow: Right spacing: 8
    KitBadge{ text: "Default" }
    KitBadgeSecondary{ text: "Secondary" }
    KitBadgeOutline{ text: "Outline" }
    KitBadgeDestructive{ has_count: true count: 100 max_count: 99 a11y_prefix: "Unread" }
}"#,
        usage_code: r#"let badge = self.ui.kit_badge(cx, ids!(unread_badge));
badge.set_zero_policy(cx, BadgeZeroPolicy::HideZero);
badge.set_count(cx, 128); // Visual: "99+", accessible name: "Unread: 128""#,
    },
    #[cfg(feature = "workbench")]
    PageMeta {
        id: PageId::Breadcrumb,
        slug: "breadcrumb",
        default_case_id: "breadcrumb/default",
        feature: Some("workbench"),
        section: TopSection::Components,
        sidebar_id: ids!(nav_breadcrumb),
        container_id: ids!(page_breadcrumb),
        title: "Breadcrumb",
        lead: "Displays the path to the current resource (`features = [\"workbench\"]`) keyed by stable segment IDs, collapsing deep middle ancestors into `KitHost`'s popup menu while keeping root and non-reopenable current leaf visible.",
        toc: [
            ("Overview", 0.0),
            ("20-Level Middle Collapse", 420.0),
            ("Installation", 900.0),
            ("Usage", 1180.0),
            ("Accessibility", 1440.0),
        ],
        keywords: "breadcrumb path hierarchy trail ancestor ellipsis overflow navigation workbench",
        hero_code: r#"// Cargo.toml: makepad-kit = { ..., features = ["workbench"] }
use mod.kit.*

breadcrumb := KitBreadcrumb{ width: Fill }"#,
        usage_code: r#"let bc = self.ui.kit_breadcrumb(cx, ids!(breadcrumb));
bc.set_segments(cx, vec![
    BreadcrumbSegment::new("root", "Workspace"),
    BreadcrumbSegment::new("leaf", "orders.parquet"),
]);
if let Some(ancestor_id) = bc.navigated(actions) {
    // Current leaf is non-reopenable; duplicate folder names resolve by stable ID
}"#,
    },
    PageMeta {
        id: PageId::Button,
        slug: "button",
        default_case_id: "button/default",
        feature: None,
        section: TopSection::Components,
        sidebar_id: ids!(nav_button),
        container_id: ids!(page_button),
        title: "Button",
        lead: "Displays a button or a component that looks like a button.",
        toc: [
            ("Overview", 0.0),
            ("Variants", 480.0),
            ("Size", 890.0),
            ("Disabled", 1250.0),
            ("Installation", 1580.0),
        ],
        keywords: "button primary secondary outline ghost destructive link xs sm md lg action click",
        hero_code: r#"use mod.kit.*

View{
    flow: Right spacing: 8 align: Center
    KitButtonOutline{ text: "Button" }
    KitIconButtonOutline{
        a11y_name: "Submit"
        draw_icon.svg: mod.kit.icons.chevron_right
    }
}"#,
        usage_code: r#"save_btn := KitButton{ text: "Save changes" }

// In MatchEvent::handle_actions:
if self.ui.button(cx, ids!(save_btn)).clicked(actions) {
    // Handle click, Space or Enter activation
}"#,
    },
    #[cfg(feature = "graph")]
    PageMeta {
        id: PageId::CanvasViewport,
        slug: "canvas-viewport",
        default_case_id: "canvas-viewport/default",
        feature: Some("graph"),
        section: TopSection::Components,
        sidebar_id: ids!(nav_canvas_viewport),
        container_id: ids!(page_canvas_viewport),
        title: "Canvas Viewport",
        lead: "Experimental read-only 2D camera viewport (`features = [\"graph\"]`) with power-of-two coordinate rebasing (`<= 1/16 px` `f32` precision out to `±10^9`), cursor-anchored zoom, wheel vs pinch disambiguation, and 1:1 nested hit-testing.",
        toc: [
            ("Overview", 0.0),
            ("Local Rebasing vs Fixed Origin", 460.0),
            ("Installation", 940.0),
            ("Usage", 1220.0),
            ("Accessibility", 1480.0),
        ],
        keywords: "canvas viewport camera zoom pan rebase world coordinates fit selection graph experimental",
        hero_code: r#"// Cargo.toml: makepad-kit = { ..., features = ["graph"] } // Experimental
use mod.kit.*

viewport := KitCanvasViewport{
    width: Fill
    height: 320.0
    a11y_name: "Pipeline canvas"
}"#,
        usage_code: r#"let viewport = self.ui.kit_canvas_viewport(cx, ids!(viewport));
viewport.set_scene(cx, sample_c1_comparison_scene(WorldPoint::ZERO));
let _ = viewport.execute_command(cx, ViewportCommand::FitAll);
if let Some(change) = viewport.viewport_changed(actions) {
    // `change.camera` carries `f64` pan & zoom; `matrix_f32` stays finite on 0x0 views
}"#,
    },
    PageMeta {
        id: PageId::Checkbox,
        slug: "checkbox",
        default_case_id: "check-box/default",
        feature: None,
        section: TopSection::Components,
        sidebar_id: ids!(nav_checkbox),
        container_id: ids!(page_checkbox),
        title: "Checkbox",
        lead: "A control that allows the user to toggle between checked, unchecked and indeterminate states.",
        toc: [
            ("Overview", 0.0),
            ("Indeterminate", 480.0),
            ("Controlled", 860.0),
            ("Disabled", 1200.0),
            ("Installation", 1520.0),
        ],
        keywords: "checkbox check tri-state mixed indeterminate controlled form toggle",
        hero_code: r#"use mod.kit.*

View{
    flow: Down spacing: 12
    KitCheckBox{ text: "Accept terms and conditions" }
    KitCheckBox{
        text: "Send release digest"
        checked: true
    }
}"#,
        usage_code: r#"if let Some(checked) = self.ui.kit_check_box(cx, ids!(terms)).changed(actions) {
    // Programmatic set_state / set_checked never emits echo actions
}"#,
    },
    #[cfg(feature = "pickers")]
    PageMeta {
        id: PageId::ColorPicker,
        slug: "color-picker",
        default_case_id: "color-picker/default",
        feature: Some("pickers"),
        section: TopSection::Components,
        sidebar_id: ids!(nav_color_picker),
        container_id: ids!(page_color_picker),
        title: "Color Picker",
        lead: "Un-premultiplied color & alpha picker (`features = [\"pickers\"]`) preserving underlying RGB at `alpha = 0%`, emitting live drag previews with single-commit release, and rejecting partial HEX without polluting committed state.",
        toc: [
            ("Overview", 0.0),
            ("Zero-Alpha RGB & Cancel", 440.0),
            ("Installation", 920.0),
            ("Usage", 1200.0),
            ("Accessibility", 1460.0),
        ],
        keywords: "color picker color-picker swatch hex rgba hsv alpha transparent preview cancel pickers",
        hero_code: r##"// Cargo.toml: makepad-kit = { ..., features = ["pickers"] }
use mod.kit.*

accent := KitColorPicker{
    width: 360.0
    label: "Accent brand color"
    value_hex: "#2563EB"
}"##,
        usage_code: r#"let accent = self.ui.kit_color_picker(cx, ids!(accent));
if let Some(preview) = accent.preview_changed(actions) {
    // Continuous drag preview (`alpha = 0` keeps `preview.r/g/b` intact!)
    let _ = preview;
}
if let Some(committed) = accent.color_committed(actions) {
    // Fired strictly once on drag release or validated HEX/RGBA Enter!
    let _ = committed;
}"#,
    },
    #[cfg(feature = "forms")]
    PageMeta {
        id: PageId::Combobox,
        slug: "combobox",
        default_case_id: "combo-box/default",
        feature: Some("forms"),
        section: TopSection::Components,
        sidebar_id: ids!(nav_combobox),
        container_id: ids!(page_combobox),
        title: "Combobox",
        lead: "Editable single-selection combobox (`features = [\"forms\"]`) hosted by resident `KitHost`, separating `selected_id`, `highlighted_id`, live query text, and `(instance_epoch, query_seq)` async generations.",
        toc: [
            ("Overview", 0.0),
            ("Async Race & Error Retry", 440.0),
            ("Invalid & Disabled", 900.0),
            ("Installation", 1220.0),
            ("Usage", 1500.0),
        ],
        keywords: "combobox combo-box autocomplete typeahead async search select stable-id epoch retry ime forms",
        hero_code: r#"// Cargo.toml: makepad-kit = { ..., features = ["forms"] }
use mod.kit.*

owner := KitComboBox{
    width: 280
    a11y_name: "Project owner"
    placeholder: "Search members..."
    option_ids: ["u7", "u9", "u12"]
    options: ["Lee", "Lee", "陈默 (Chen Mo)"]
    selected_id: "u7"
}"#,
        usage_code: r#"let owner = self.ui.kit_combo_box(cx, ids!(owner));
if let Some(ticket) = owner.queried(actions) {
    // Async responses validate `(ticket.instance_epoch, ticket.query_seq)`
    let _ = owner.apply_async_results(cx, &ticket, vec![
        SelectOption::new("u7", "Lee"),
        SelectOption::new("u9", "Lee"),
    ]);
}
if let Some(id) = owner.changed(actions) {
    // Commits by stable option `id` (distinguishing duplicate "Lee" labels)
    let _ = id;
}"#,
    },
    #[cfg(feature = "workbench")]
    PageMeta {
        id: PageId::CommandPalette,
        slug: "command-palette",
        default_case_id: "command-palette/default",
        feature: Some("workbench"),
        section: TopSection::Components,
        sidebar_id: ids!(nav_command_palette),
        container_id: ids!(page_command_palette),
        title: "Command Palette",
        lead: "Modal command launcher (`features = [\"workbench\"]`) aligned to shadcn/ui Base CommandDialog with CJK/Latin search, grouped commands, per-window shortcut scope isolation, IME guard, and opener focus restoration.",
        toc: [
            ("Overview", 0.0),
            ("Scope & Priority Guard", 440.0),
            ("Installation", 940.0),
            ("Usage", 1220.0),
            ("Accessibility", 1480.0),
        ],
        keywords: "command palette cmdk search launcher actions hotkeys shortcuts workbench",
        hero_code: r#"// Cargo.toml: makepad-kit = { ..., features = ["workbench"] }
use mod.kit.*

palette := KitCommandPalette{
    placeholder: "Type a command or search…"
}"#,
        usage_code: r#"let palette = self.ui.kit_command_palette(cx, ids!(palette));
palette.open(cx, "win-a", "table-orders");
if let Some(inv) = palette.invoked(actions) {
    // Unified CommandInvoke { command_id, target_id, window_id }
}"#,
    },
    #[cfg(feature = "overlays")]
    PageMeta {
        id: PageId::ContextMenu,
        slug: "context-menu",
        default_case_id: "context-menu/default",
        feature: Some("overlays"),
        section: TopSection::Components,
        sidebar_id: ids!(nav_context_menu),
        container_id: ids!(page_context_menu),
        title: "Context Menu",
        lead: "Displays a hierarchical command menu (`features = [\"overlays\"]`) at the pointer or keyboard focus with nested submenus and one-level-per-Escape unwinding.",
        toc: [
            ("Overview", 0.0),
            ("Submenu Escape & Target Switching", 420.0),
            ("Installation", 880.0),
            ("Usage", 1160.0),
            ("Keyboard & Touch", 1360.0),
        ],
        keywords: "context-menu context menu right-click secondary submenu flyout shortcut command overlays shift+f10",
        hero_code: r#"// Cargo.toml: makepad-kit = { ..., features = ["overlays"] }
use mod.kit.*

row_menu := KitContextMenu{
    target_id: "project-alpha"
    focusable_trigger: true
    a11y_name: "Project Alpha actions"
    RoundedView{
        width: 260 height: 56 align: Center
        KitLabel{ text: "Right-click or press Shift+F10" }
    }
}"#,
        usage_code: r#"let menu = self.ui.kit_context_menu(cx, ids!(row_menu));
menu.set_entries(cx, vec![
    ContextMenuEntry::command("inspect", "Inspect quota").with_shortcut("⌘I"),
    ContextMenuEntry::separator(),
    ContextMenuEntry::submenu("share", "Share", vec![
        ContextMenuEntry::command("copy-link", "Copy invite link"),
    ]),
]);
if let Some((target_id, command_id)) = menu.invoked(actions) {
    // Single command invocation bound to `target_id`
    let _ = (target_id, command_id);
}"#,
    },
    #[cfg(feature = "data")]
    PageMeta {
        id: PageId::DataGrid,
        slug: "data-grid",
        default_case_id: "data-grid/default",
        feature: Some("data"),
        section: TopSection::Components,
        sidebar_id: ids!(nav_data_grid),
        container_id: ids!(page_data_grid),
        title: "Data Grid",
        lead: "Virtualized 10,000 × 12 editable data grid (`features = [\"data\"]`) binding selection, sorting, column resizing, and inline `KitTextInputSm` cell edits strictly to `(RowId, ColumnId)` + `revision`.",
        toc: [
            ("Overview", 0.0),
            ("Sort-Mid-Edit & Conflict Guard", 440.0),
            ("Installation", 920.0),
            ("Usage", 1200.0),
            ("Accessibility", 1460.0),
        ],
        keywords: "data grid datagrid spreadsheet virtualized 10000 sort resize edit rowid columnid revision data",
        hero_code: r#"// Cargo.toml: makepad-kit = { ..., features = ["data"] }
use mod.kit.*

grid := KitDataGrid{ width: Fill height: 312.0 }"#,
        usage_code: r#"let grid = self.ui.kit_data_grid(cx, ids!(grid));
// Editing R42/C3 then sorting to another screen mutates ONLY R42 on confirm:
if let Some(commit) = grid.cell_committed(actions) {
    // `commit.key` carries stable `(row_id, col_id)` + `new_revision`
}"#,
    },
    #[cfg(feature = "pickers")]
    PageMeta {
        id: PageId::DatePicker,
        slug: "date-picker",
        default_case_id: "date-picker/default",
        feature: Some("pickers"),
        section: TopSection::Components,
        sidebar_id: ids!(nav_date_picker),
        container_id: ids!(page_date_picker),
        title: "Date Picker",
        lead: "Proleptic Gregorian calendar date & range picker (`features = [\"pickers\"]`) with exact leap-day validation (`2024-02-29` vs `2025-02-29`), month-end clamping, host week-start & range rules, 6×7 keyboard grid, and zero timezone day shift.",
        toc: [
            ("Overview", 0.0),
            ("Leap Days & Range Rules", 440.0),
            ("Installation", 920.0),
            ("Usage", 1200.0),
            ("Accessibility", 1460.0),
        ],
        keywords: "date picker date-picker calendar range leap-year clamp week-start iso pickers",
        hero_code: r#"// Cargo.toml: makepad-kit = { ..., features = ["pickers"] }
use mod.kit.*

release_date := KitDatePicker{
    width: 320.0
    label: "Release cutoff date"
    value_iso: "2024-02-29"
}"#,
        usage_code: r#"let dp = self.ui.kit_date_picker(cx, ids!(release_date));
if let Some(date) = dp.date_committed(actions) {
    // Pure civil CalendarDate { year, month, day } — zero timezone drift!
    let _ = date;
}"#,
    },
    PageMeta {
        id: PageId::Dialog,
        slug: "dialog",
        default_case_id: "dialog/default",
        feature: None,
        section: TopSection::Components,
        sidebar_id: ids!(nav_dialog),
        container_id: ids!(page_dialog),
        title: "Dialog",
        lead: "A modal window overlaid on the primary window, trapping keyboard focus and blocking background interaction.",
        toc: [
            ("Overview", 0.0),
            ("Nested Select & Escape", 480.0),
            ("Destructive Action", 860.0),
            ("Focus Restoration", 1200.0),
            ("Installation", 1520.0),
        ],
        keywords: "dialog modal alert confirm focus trap escape backdrop scrim overlay",
        hero_code: r#"rollout_dialog := KitDialog{
    title: "Configure rollout"
    description: "Choose target region before applying workspace changes."
    confirm_text: "Save rollout"
    cancel_text: "Cancel"
    card +: {
        body +: {
            KitSelect{ a11y_name: "Target region" ... }
        }
    }
}"#,
        usage_code: r#"if self.ui.button(cx, ids!(open_btn)).clicked(actions) {
    self.ui.kit_dialog(cx, ids!(rollout_dialog)).open(cx);
}"#,
    },
    PageMeta {
        id: PageId::Divider,
        slug: "divider",
        default_case_id: "divider/default",
        feature: None,
        section: TopSection::Components,
        sidebar_id: ids!(nav_divider),
        container_id: ids!(page_divider),
        title: "Divider",
        lead: "Visually or semantically separates content with device-pixel-snapped 1px hairlines.",
        toc: [
            ("Overview", 0.0),
            ("With Label", 480.0),
            ("Vertical", 840.0),
            ("Subpixel Snapping", 1160.0),
            ("Installation", 1480.0),
        ],
        keywords: "divider separator hairline horizontal vertical rule 1px border",
        hero_code: r#"View{
    width: 360 flow: Down spacing: 12
    KitLabelTitle{ text: "Makepad Kit" }
    KitLabelMuted{ text: "An open-source Rust UI component library." }
    KitDivider{}
    View{
        height: 20 flow: Right spacing: 14 align: Align{ y: 0.5 }
        KitLabel{ text: "Docs" }
        KitDividerVertical{}
        KitLabel{ text: "Components" }
        KitDividerVertical{}
        KitLabel{ text: "Source" }
    }
}"#,
        usage_code: r#"KitDivider{}
KitDivider{ text: "OR" }
KitDividerVertical{}"#,
    },
    #[cfg(feature = "dock")]
    PageMeta {
        id: PageId::DockLayout,
        slug: "dock-layout",
        default_case_id: "dock-layout/default",
        feature: Some("dock"),
        section: TopSection::Components,
        sidebar_id: ids!(nav_dock_layout),
        container_id: ids!(page_dock_layout),
        title: "Dock Layout",
        lead: "Versioned `schema: 1` split-tree & tab-group docking workspace (`features = [\"dock\"]`) with pointer drag-to-dock, keyboard `Dock ▾` menu, 6-stage missing-plugin & bad-ratio degraded recovery, and multi-window isolation.",
        toc: [
            ("Overview", 0.0),
            ("6-Stage Migration & Recovery", 440.0),
            ("Installation", 920.0),
            ("Usage", 1200.0),
            ("Accessibility", 1460.0),
        ],
        keywords: "dock layout docklayout workspace split tabs persistence json schema migration plugin recovery dock",
        hero_code: r#"// Cargo.toml: makepad-kit = { ..., features = ["dock"] }
use mod.kit.*

dock := KitDockLayout{ width: Fill height: 360.0 }"#,
        usage_code: r#"let dock = self.ui.kit_dock_layout(cx, ids!(dock));
let report = dock.restore_from_json(cx, &saved_json);
if report.degraded {
    // Primary workspace stays visible; `report.unrecovered_raw_snapshot` preserved for host!
}"#,
    },
    #[cfg(feature = "adaptive")]
    PageMeta {
        id: PageId::Drawer,
        slug: "drawer",
        default_case_id: "drawer/default",
        feature: Some("adaptive"),
        section: TopSection::Components,
        sidebar_id: ids!(nav_drawer),
        container_id: ids!(page_drawer),
        title: "Drawer",
        lead: "Adaptive side/bottom modal sheet & wide-screen docked panel (`features = [\"adaptive\"]`) preserving live input drafts, selection ranges, and inner scroll positions across breakpoints with strictly one modal scrim lock.",
        toc: [
            ("Overview", 0.0),
            ("Modal <-> Docked & Swipe", 440.0),
            ("Installation", 920.0),
            ("Usage", 1200.0),
            ("Accessibility", 1460.0),
        ],
        keywords: "drawer sheet slide panel bottom modal docked adaptive breakpoint safe-area swipe escape",
        hero_code: r#"// Cargo.toml: makepad-kit = { ..., features = ["adaptive"] }
use mod.kit.*

inspector_drawer := KitDrawer{
    title: "Record R812 Inspector"
    dock_breakpoint_px: 900.0
    confirm_text: "Save"
    cancel_text: "Cancel"
}"#,
        usage_code: r#"let drawer = self.ui.kit_drawer(cx, ids!(inspector_drawer));
drawer.open(cx); // Narrow (< 900px): Modal + 1 scrim lock; Wide (>= 900px): Docked + 0 scrim locks"#,
    },
    #[cfg(feature = "feedback")]
    PageMeta {
        id: PageId::EmptyState,
        slug: "empty-state",
        default_case_id: "empty-state/default",
        feature: Some("feedback"),
        section: TopSection::Components,
        sidebar_id: ids!(nav_empty_state),
        container_id: ids!(page_empty_state),
        title: "Empty State",
        lead: "Four-mode empty state card (`features = [\"feedback\"]`) aligned to shadcn/ui Empty, distinguishing initial empty, filtered zero-match, no-permission (zero unauthorized CTA), and error retry with loading anti-flash.",
        toc: [
            ("Overview", 0.0),
            ("Permission Gate & Focus Return", 440.0),
            ("Installation", 920.0),
            ("Usage", 1200.0),
            ("Accessibility", 1460.0),
        ],
        keywords: "empty state emptystate zero results filter no permission retry loading anti-flash feedback",
        hero_code: r#"// Cargo.toml: makepad-kit = { ..., features = ["feedback"] }
use mod.kit.*

empty := KitEmptyState{
    title: "No tables configured"
    description: "Create your first SQL table or import a Parquet dataset."
    action_text: "Create table"
}"#,
        usage_code: r#"let empty = self.ui.kit_empty_state(cx, ids!(empty));
empty.set_focus_return_target(&self.ui.widget(cx, ids!(filter_input)));
empty.set_kind(cx, EmptyStateKind::FilteredEmpty);
if let Some(EmptyStateActionIntent::ClearFilter) = empty.action_triggered(actions) {
    // Clear filter query; keyboard focus automatically returns to `filter_input`
}"#,
    },
    PageMeta {
        id: PageId::Field,
        slug: "field",
        default_case_id: "field/default",
        feature: None,
        section: TopSection::Components,
        sidebar_id: ids!(nav_field),
        container_id: ids!(page_field),
        title: "Field",
        lead: "Combines an accessible label, required indicator, text input, helper copy and wrapping validation message.",
        toc: [
            ("Overview", 0.0),
            ("Required & Controlled", 480.0),
            ("Validation Error", 860.0),
            ("Disabled", 1220.0),
            ("Installation", 1540.0),
        ],
        keywords: "field form label description error validation required aria labelledby",
        hero_code: r#"slug_field := KitField{
    label: "Workspace slug"
    placeholder: "acme-design"
    required: true
    description: "Spaces normalize to hyphens while preserving selection and undo."
}"#,
        usage_code: r#"let field = self.ui.kit_field(cx, ids!(slug_field));
if let Some(val) = field.changed(actions) {
    let normalized = val.trim_start().replace(' ', "-").to_ascii_lowercase();
    let _ = field.input().sync_external_text(cx, &normalized);
}"#,
    },
    #[cfg(feature = "dropzone")]
    PageMeta {
        id: PageId::FileDrop,
        slug: "file-drop",
        default_case_id: "file-drop/default",
        feature: Some("dropzone"),
        section: TopSection::Components,
        sidebar_id: ids!(nav_file_drop),
        container_id: ids!(page_file_drop),
        title: "File Drop",
        lead: "Unified drag-and-drop and keyboard file intake zone (`features = [\"dropzone\"]`) sharing one `FileIntakeIntent` pipeline with per-file host validation, nested drop single-consume, non-destructive picker cancel, and 100% keyboard fallback.",
        toc: [
            ("Overview", 0.0),
            ("Shared Intake & Per-File Reject", 440.0),
            ("Nested Zones & Keyboard Fallback", 760.0),
            ("Installation", 1060.0),
            ("Usage", 1340.0),
        ],
        keywords: "file drop file-drop dropzone upload drag picker reject nested keyboard dropzone",
        hero_code: r#"// Cargo.toml: makepad-kit = { ..., features = ["dropzone"] }
use mod.kit.*

upload := KitFileDrop{
    zone_id: "dataset-drop"
    title: "Drop files here, or use Choose files"
    button_text: "Choose files..."
}"#,
        usage_code: r#"let upload = self.ui.kit_file_drop(cx, ids!(upload));
if upload.picker_requested(actions) {
    // Open system file dialog or pass FileDescriptor batch via `upload.receive_intake(...)`
}
if let Some((source, report)) = upload.intake_processed(actions) {
    // Identical `report.accepted` & `report.rejected` across drag-drop and button picker
    let _ = (source, report);
}"#,
    },
    #[cfg(feature = "forms")]
    PageMeta {
        id: PageId::Form,
        slug: "form",
        default_case_id: "form/default",
        feature: Some("forms"),
        section: TopSection::Components,
        sidebar_id: ids!(nav_form),
        container_id: ids!(page_form),
        title: "Form",
        lead: "Coordinates field registration, `dirty`/`touched` state, focus-order first-invalid scroll/focus targeting, single in-flight submit locking, server failure draft preservation, and zero-echo rollback (`features = [\"forms\"]`).",
        toc: [
            ("Overview", 0.0),
            ("In-Flight Lock & Server Reject", 480.0),
            ("Disabled", 960.0),
            ("Installation", 1260.0),
            ("Usage", 1540.0),
        ],
        keywords: "form validation submit dirty touched first-invalid scroll focus inflight rollback cancel forms",
        hero_code: r#"// Cargo.toml: makepad-kit = { ..., features = ["forms"] }
use mod.kit.*

project_form := KitForm{
    width: 440
    a11y_name: "Project configuration"
    submit_text: "Save project"
    submitting_text: "Saving..."
    cancel_text: "Cancel"
    body +: {
        name_field := KitField{ label: "Project name" required: true text: "Acme Cloud" }
        slug_field := KitField{ label: "Project handle" required: true text: "acme-cloud" }
    }
}"#,
        usage_code: r#"let form = self.ui.kit_form(cx, ids!(project_form));
form.register_field(cx, "name", ids!(name_field), Some(name_validator));
if let Some(ticket) = form.submitted(actions) {
    // Rapid Enter / double-click emits strictly ONE ticket while in flight.
    // On error: form.complete_submit_failure(cx, &ticket, Some(msg), &field_errs);
}"#,
    },
    #[cfg(feature = "graph")]
    PageMeta {
        id: PageId::GraphControls,
        slug: "graph-controls",
        default_case_id: "graph-controls/default",
        feature: Some("graph"),
        section: TopSection::Components,
        sidebar_id: ids!(nav_graph_controls),
        container_id: ids!(page_graph_controls),
        title: "Graph Controls",
        lead: "Experimental viewport command toolbar (`features = [\"graph\"]`) composing `KitIconButton` with Zoom In/Out, Fit All, Fit Selection, Reset, live zoom readout, shared mouse/keyboard dispatch, and text-input shortcut isolation.",
        toc: [
            ("Overview", 0.0),
            ("Shared Dispatch & Input Guard", 440.0),
            ("Installation", 920.0),
            ("Usage", 1200.0),
            ("Accessibility", 1460.0),
        ],
        keywords: "graph controls zoom fit selection reset toolbar shortcuts camera icon-button experimental",
        hero_code: r#"// Cargo.toml: makepad-kit = { ..., features = ["graph"] } // Experimental
use mod.kit.*

controls := KitGraphControls{}
viewport := KitCanvasViewport{ width: Fill height: 320.0 }"#,
        usage_code: r#"let controls = self.ui.kit_graph_controls(cx, ids!(controls));
let viewport = self.ui.kit_canvas_viewport(cx, ids!(viewport));
// Synchronizes button disabled states, zoom readout, and shared mouse/keyboard commands:
controls.sync_actions(cx, actions, &viewport);"#,
    },
    PageMeta {
        id: PageId::Icon,
        slug: "icon",
        default_case_id: "icon/default",
        feature: None,
        section: TopSection::Components,
        sidebar_id: ids!(nav_icon),
        container_id: ids!(page_icon),
        title: "Icon",
        lead: "24×24 Lucide stroke icons that hide when decorative, expose Role::Image when named, and render a fallback slot when missing.",
        toc: [
            ("Overview", 0.0),
            ("Sizes & Muted", 480.0),
            ("Accessible Name", 840.0),
            ("Missing SVG Fallback", 1180.0),
            ("Installation", 1500.0),
        ],
        keywords: "icon svg lucide xs sm md lg muted decorative a11y placeholder",
        hero_code: r#"View{
    flow: Right spacing: 18 align: Center
    KitIconXs{ draw_icon.svg: mod.kit.icons.search }
    KitIconSm{ draw_icon.svg: mod.kit.icons.settings }
    KitIcon{ draw_icon.svg: mod.kit.icons.copy }
    KitIconLg{ draw_icon.svg: mod.kit.icons.check }
    KitIconMuted{ draw_icon.svg: mod.kit.icons.info }
}"#,
        usage_code: r#"// Decorative (hidden from screen readers):
KitIcon{ draw_icon.svg: mod.kit.icons.settings }
// Semantic status icon (Role::Image):
KitIcon{ a11y_name: "Sync verified" draw_icon.svg: mod.kit.icons.check }"#,
    },
    PageMeta {
        id: PageId::IconButton,
        slug: "icon-button",
        default_case_id: "icon-button/default",
        feature: None,
        section: TopSection::Components,
        sidebar_id: ids!(nav_icon_button),
        container_id: ids!(page_icon_button),
        title: "Icon Button",
        lead: "Square icon-only action triggers across five surface variants and four sizes with non-overwriting tooltips.",
        toc: [
            ("Overview", 0.0),
            ("Surface Variants", 480.0),
            ("Sizes", 860.0),
            ("With Tooltip", 1200.0),
            ("Installation", 1520.0),
        ],
        keywords: "icon button square toolbar action tooltip plus copy settings trash",
        hero_code: r#"View{
    flow: Right spacing: 10 align: Center
    KitIconButton{ a11y_name: "Create item" draw_icon.svg: mod.kit.icons.plus }
    KitIconButtonSecondary{ a11y_name: "Copy item" draw_icon.svg: mod.kit.icons.copy }
    KitIconButtonOutline{ a11y_name: "Settings" draw_icon.svg: mod.kit.icons.settings }
    KitIconButtonGhost{ a11y_name: "Close" draw_icon.svg: mod.kit.icons.close }
    KitIconButtonDestructive{ a11y_name: "Delete" draw_icon.svg: mod.kit.icons.trash }
}"#,
        usage_code: r#"KitTooltip{
    text: "Shortcut: Cmd+K"
    search_btn := KitIconButtonOutline{
        a11y_name: "Search workspace"
        draw_icon.svg: mod.kit.icons.search
    }
}"#,
    },
    #[cfg(feature = "workbench")]
    PageMeta {
        id: PageId::InlineRename,
        slug: "inline-rename",
        default_case_id: "inline-rename/default",
        feature: Some("workbench"),
        section: TopSection::Components,
        sidebar_id: ids!(nav_inline_rename),
        container_id: ids!(page_inline_rename),
        title: "Inline Rename",
        lead: "In-place title & tree-node editor (`features = [\"workbench\"]`) with CJK IME Enter protection, host-rejection draft retention, deleted-target cleanup, configurable blur policy, and Escape focus restore.",
        toc: [
            ("Overview", 0.0),
            ("IME Guard, Reject & Deleted Target", 440.0),
            ("Installation", 920.0),
            ("Usage", 1200.0),
            ("Accessibility", 1460.0),
        ],
        keywords: "inline rename title edit tree tab ime reject blur escape workbench",
        hero_code: r#"// Cargo.toml: makepad-kit = { ..., features = ["workbench"] }
use mod.kit.*

rename := KitInlineRename{
    target_id: "n-norm"
    text: "特征归一化 Normalize"
}"#,
        usage_code: r#"let rename = self.ui.kit_inline_rename(cx, ids!(rename));
if let Some(ticket) = rename.commit_requested(actions) {
    // Rejections preserve 100% of draft & show inline error without closing edit mode!
    rename.accept_commit(cx, &ticket, &ticket.proposed_name, ticket.expected_revision + 1);
}"#,
    },
    PageMeta {
        id: PageId::Input,
        slug: "input",
        default_case_id: "text-input/default",
        feature: None,
        section: TopSection::Components,
        sidebar_id: ids!(nav_input),
        container_id: ids!(page_input),
        title: "Input",
        lead: "Displays a form text input field with IME-safe Enter handling and selection/undo-preserving external updates.",
        toc: [
            ("Overview", 0.0),
            ("Size", 480.0),
            ("Invalid", 860.0),
            ("Read-only & Disabled", 1220.0),
            ("Installation", 1540.0),
        ],
        keywords: "input textinput textfield email ime undo selection readonly invalid disabled",
        hero_code: r#"email := KitTextInput{
    width: 320
    a11y_name: "Email"
    empty_text: "Email"
}"#,
        usage_code: r#"let email = self.ui.kit_text_input(cx, ids!(email));
if let Some(value) = email.changed(actions) {
    // Minimal UTF-8 diff write-back preserves caret & undo stack
}"#,
    },
    #[cfg(feature = "inspector")]
    PageMeta {
        id: PageId::InspectorPanel,
        slug: "inspector-panel",
        default_case_id: "inspector-panel/default",
        feature: Some("inspector"),
        section: TopSection::Components,
        sidebar_id: ids!(nav_inspector_panel),
        container_id: ids!(page_inspector_panel),
        title: "Inspector Panel",
        lead: "Grouped property inspector container (`features = [\"inspector\"]`) coordinating collapsible groups, empty selection, dirty-draft target switch prompts (`Save` / `Discard` / `Keep editing`), and `(entity_id, revision)` stale async validation guards.",
        toc: [
            ("Overview", 0.0),
            ("Dirty Switch Guard & Stale Token", 460.0),
            ("Installation", 940.0),
            ("Usage", 1220.0),
            ("Accessibility", 1480.0),
        ],
        keywords: "inspector panel details sidebar dirty switch async token groups inspector",
        hero_code: r#"// Cargo.toml: makepad-kit = { ..., features = ["inspector"] }
use mod.kit.*

inspector := KitInspectorPanel{ width: Fill }"#,
        usage_code: r#"let inspector = self.ui.kit_inspector_panel(cx, ids!(inspector));
// Blocks silent draft loss when switching entities while dirty:
let switched = inspector.request_select_targets(cx, vec![next_target]);"#,
    },
    #[cfg(feature = "rich-text")]
    PageMeta {
        id: PageId::MarkdownView,
        slug: "markdown-view",
        default_case_id: "markdown-view/default",
        feature: Some("rich-text"),
        section: TopSection::Components,
        sidebar_id: ids!(nav_markdown_view),
        container_id: ids!(page_markdown_view),
        title: "Markdown View",
        lead: "Host-gated Markdown & code block viewer (`features = [\"rich-text\"]`) with CJK/Latin wrapping, line-number-free code copy, keyboard link/resource intents, `<script>`/`javascript:`/`file://` local degradation, and zero stale flash on document switch.",
        toc: [
            ("Overview", 0.0),
            ("Host Link Intents & Local Degradation", 460.0),
            ("Installation", 940.0),
            ("Usage", 1220.0),
            ("Accessibility", 1480.0),
        ],
        keywords: "markdown view rich-text code copy links resources sanitize cjk",
        hero_code: r#"// Cargo.toml: makepad-kit = { ..., features = ["rich-text"] }
use mod.kit.*

doc_view := KitMarkdownView{ width: Fill }"#,
        usage_code: r#"let doc_view = self.ui.kit_markdown_view(cx, ids!(doc_view));
doc_view.set_markdown(cx, source_md);
if let Some((_, url, _)) = doc_view.link_activated(actions) {
    // Host decides how to open `url`
}"#,
    },
    #[cfg(feature = "graph")]
    PageMeta {
        id: PageId::MiniMap,
        slug: "mini-map",
        default_case_id: "mini-map/default",
        feature: Some("graph"),
        section: TopSection::Components,
        sidebar_id: ids!(nav_mini_map),
        container_id: ids!(page_mini_map),
        title: "Mini Map",
        lead: "Experimental world-bounds overview & one-way viewport navigator (`features = [\"graph\"]`) projecting node/group envelopes with a draggable main-viewport lens and zero recursive camera feedback.",
        toc: [
            ("Overview", 0.0),
            ("One-Way Navigation & Zero Feedback", 440.0),
            ("Installation", 920.0),
            ("Usage", 1200.0),
            ("Accessibility", 1460.0),
        ],
        keywords: "mini map minimap overview navigator lens viewport graph experimental",
        hero_code: r#"// Cargo.toml: makepad-kit = { ..., features = ["graph"] } // Experimental
use mod.kit.*

graph := KitNodeGraph{ width: Fill height: 320.0 }
minimap := KitMiniMap{ width: 176.0 height: 118.0 }"#,
        usage_code: r#"let graph = self.ui.kit_node_graph(cx, ids!(graph));
let minimap = self.ui.kit_mini_map(cx, ids!(minimap));
// One-way intent (`minimap -> graph`) + echo-free projection (`graph -> minimap`):
minimap.sync_node_graph_actions(cx, actions, &graph);"#,
    },
    #[cfg(feature = "adaptive")]
    PageMeta {
        id: PageId::NavigationStack,
        slug: "navigation-stack",
        default_case_id: "navigation-stack/default",
        feature: Some("adaptive"),
        section: TopSection::Components,
        sidebar_id: ids!(nav_navigation_stack),
        container_id: ids!(page_navigation_stack),
        title: "Navigation Stack",
        lead: "Identity-preserving route stack (`features = [\"adaptive\"]`) restoring exact list scroll & selection across `List (R812) -> Detail -> Edit -> Back × 2`, falling back to surviving neighbors on delete, and recovering missing deep-link parents.",
        toc: [
            ("Overview", 0.0),
            ("Identity & Fallback", 460.0),
            ("Installation", 940.0),
            ("Usage", 1220.0),
            ("Accessibility", 1480.0),
        ],
        keywords: "navigation stack navigation-stack route push pop back scroll restore deep-link adaptive",
        hero_code: r#"// Cargo.toml: makepad-kit = { ..., features = ["adaptive"] }
use mod.kit.*

nav := KitNavigationStack{
    width: Fill height: 308.0
    page_0_key: "list"   page_0_title: "Records"
    page_1_key: "detail" page_1_title: "Detail"
    page_2_key: "edit"   page_2_title: "Edit"
}"#,
        usage_code: r#"let nav = self.ui.kit_navigation_stack(cx, ids!(nav));
nav.push(cx, NavRouteEntry::new("detail", "Detail R812").with_param("id", "R812"));
// Popping restores R812 by identity (or neighbor R813 if R812 was deleted)!"#,
    },
    #[cfg(feature = "graph")]
    PageMeta {
        id: PageId::NodeGraph,
        slug: "node-graph",
        default_case_id: "node-graph/default",
        feature: Some("graph"),
        section: TopSection::Components,
        sidebar_id: ids!(nav_node_graph),
        container_id: ids!(page_node_graph),
        title: "Node Graph",
        lead: "Experimental self-drawn read-only DAG & hyperedge projection (`features = [\"graph\"]`) with `Port > Node > Edge > Background` hit priority, 100-move single-commit drag transactions, explicit connection rejection reasons, and keyboard alternatives.",
        toc: [
            ("Overview", 0.0),
            ("Transactions, Hit Priority & Hyperedges", 460.0),
            ("Installation", 940.0),
            ("Usage", 1220.0),
            ("Accessibility", 1480.0),
        ],
        keywords: "node graph nodegraph dag canvas ports edges hyperedge marquee connect drag undo experimental",
        hero_code: r#"// Cargo.toml: makepad-kit = { ..., features = ["graph"] } // Experimental
use mod.kit.*

controls := KitGraphControls{}
graph := KitNodeGraph{ width: Fill height: 340.0 }"#,
        usage_code: r#"let graph = self.ui.kit_node_graph(cx, ids!(graph));
if let Some(commit) = graph.move_commit_requested(actions) {
    // 100 pointer moves across 3 selected nodes emit strictly 1 atomic commit!
    if apply_move_commit_to_document(&mut doc, &commit).is_ok() {
        graph.accept_move(cx, commit.tx_id, doc.clone());
    }
}"#,
    },
    #[cfg(feature = "forms")]
    PageMeta {
        id: PageId::NumberInput,
        slug: "number-input",
        default_case_id: "number-input/default",
        feature: Some("forms"),
        section: TopSection::Components,
        sidebar_id: ids!(nav_number_input),
        container_id: ids!(page_number_input),
        title: "Number Input",
        lead: "Fixed-point decimal number input (`features = [\"forms\"]`) separating live draft editing (`\"-\"`, `\"0.\"`) from committed numeric values with `0.1` × 10 = exact `1` stepping and scroll-wheel immunity.",
        toc: [
            ("Overview", 0.0),
            ("Decimal & Partial Drafts", 420.0),
            ("Controlled & Bounds", 860.0),
            ("Installation", 1200.0),
            ("Usage", 1480.0),
        ],
        keywords: "number number-input spinbutton decimal step min max draft validation controlled forms",
        hero_code: r#"// Cargo.toml: makepad-kit = { ..., features = ["forms"] }
use mod.kit.*

quota := KitNumberInput{
    width: 280
    a11y_name: "Storage quota (GiB)"
    has_min: true
    min: 0.0
    has_max: true
    max: 100.0
    step: 0.1
    value: 0.0
}"#,
        usage_code: r#"let quota = self.ui.kit_number_input(cx, ids!(quota));
if let Some(val) = quota.committed(actions) {
    // Steppers (`0.1` x 10 = `1.0`), ArrowUp/Down, Enter or blur commit once
    let _ = val;
}
if let Some(err) = quota.rejected(actions) {
    // Partial `-` or out-of-range input preserves committed value
    let _ = err;
}"#,
    },
    #[cfg(feature = "data")]
    PageMeta {
        id: PageId::Pagination,
        slug: "pagination",
        default_case_id: "pagination/default",
        feature: Some("data"),
        section: TopSection::Components,
        sidebar_id: ids!(nav_pagination),
        container_id: ids!(page_pagination),
        title: "Pagination",
        lead: "Host-controlled 1-indexed pagination bar (`features = [\"data\"]`) with loading lock, single fallback request when deleting a last-page sole item, stale-epoch rejection, and unknown-total `has_next` mode.",
        toc: [
            ("Overview", 0.0),
            ("Last-Page Delete & Unknown Total", 440.0),
            ("Installation", 920.0),
            ("Usage", 1200.0),
            ("Accessibility", 1460.0),
        ],
        keywords: "pagination pager page next previous 1-indexed ellipsis unknown total epoch data",
        hero_code: r#"// Cargo.toml: makepad-kit = { ..., features = ["data"] }
use mod.kit.*

pager := KitPagination{ page: 1 page_size: 10 total_items: 42 }"#,
        usage_code: r#"let pager = self.ui.kit_pagination(cx, ids!(pager));
if let Some(req) = pager.page_requested(actions) {
    // Fetch 1-indexed `req.page` (`req.page_size`) and confirm matching `req.epoch`:
    pager.complete_request(cx, req.epoch, req.page, req.page_size, Some(42), false);
}"#,
    },
    #[cfg(feature = "forms")]
    PageMeta {
        id: PageId::PasswordInput,
        slug: "password-input",
        default_case_id: "password-input/default",
        feature: Some("forms"),
        section: TopSection::Components,
        sidebar_id: ids!(nav_password_input),
        container_id: ids!(page_password_input),
        title: "Password Input",
        lead: "Masked secret field (`features = [\"forms\"]`) with an accessible reveal/hide toggle that preserves selection and focus, re-masks on blur, and never leaks plaintext.",
        toc: [
            ("Overview", 0.0),
            ("Reveal & Selection", 420.0),
            ("Invalid & Read-only", 840.0),
            ("Installation", 1180.0),
            ("Usage", 1460.0),
        ],
        keywords: "password password-input secret token masked reveal eye hide blur selection emoji forms",
        hero_code: r#"// Cargo.toml: makepad-kit = { ..., features = ["forms"] }
use mod.kit.*

api_key := KitPasswordInput{
    width: 320
    a11y_name: "API token"
    empty_text: "Enter synthetic token..."
}"#,
        usage_code: r#"let api_key = self.ui.kit_password_input(cx, ids!(api_key));
if let Some(revealed) = api_key.visibility_changed(actions) {
    // Selection and input focus stay intact; never log plaintext:
    let _summary = api_key.redacted_summary();
    let _ = revealed;
}"#,
    },
    #[cfg(feature = "forms")]
    PageMeta {
        id: PageId::RadioGroup,
        slug: "radio-group",
        default_case_id: "radio-group/default",
        feature: Some("forms"),
        section: TopSection::Components,
        sidebar_id: ids!(nav_radio_group),
        container_id: ids!(page_radio_group),
        title: "Radio Group",
        lead: "A set of checkable circular radio buttons (`features = [\"forms\"]`) keyed by stable IDs with a single roving Tab stop and wrap-around arrow navigation that skips disabled items.",
        toc: [
            ("Overview", 0.0),
            ("Disabled Skip & Duplicate Labels", 420.0),
            ("Horizontal & Disabled", 840.0),
            ("Installation", 1180.0),
            ("Usage", 1460.0),
        ],
        keywords: "radio radio-group option roving tab arrow wrap disabled stable-id forms",
        hero_code: r#"// Cargo.toml: makepad-kit = { ..., features = ["forms"] }
use mod.kit.*

plan := KitRadioGroup{
    a11y_name: "Compute plan"
    option_ids: ["starter", "legacy-locked", "enterprise"]
    options: ["Starter (Shared)", "Legacy v1 (Unsupported)", "Enterprise (Dedicated)"]
    disabled_ids: ["legacy-locked"]
    selected_id: "starter"
}"#,
        usage_code: r#"let plan = self.ui.kit_radio_group(cx, ids!(plan));
if let Some(id) = plan.changed(actions) {
    // Single Tab stop; Arrow keys wrap across enabled items by stable `id`
    let _ = id;
}"#,
    },
    #[cfg(feature = "forms")]
    PageMeta {
        id: PageId::SearchInput,
        slug: "search-input",
        default_case_id: "search-input/default",
        feature: Some("forms"),
        section: TopSection::Components,
        sidebar_id: ids!(nav_search_input),
        container_id: ids!(page_search_input),
        title: "Search Input",
        lead: "IME-safe search field (`features = [\"forms\"]`) with Role::SearchField semantics, clear button, and monotonic query epochs that invalidate stale async results.",
        toc: [
            ("Overview", 0.0),
            ("IME & Epoch Invalidation", 440.0),
            ("Invalid & Disabled", 860.0),
            ("Installation", 1200.0),
            ("Usage", 1480.0),
        ],
        keywords: "search search-input filter query clear ime composition epoch debounce forms",
        hero_code: r#"// Cargo.toml: makepad-kit = { ..., features = ["forms"] }
use mod.kit.*

member_search := KitSearchInput{
    width: 320
    a11y_name: "Search workspace members"
    empty_text: "Search members..."
}"#,
        usage_code: r#"let search = self.ui.kit_search_input(cx, ids!(member_search));
if let Some((epoch, query)) = search.queried(actions) {
    // Fired only after committed edits / finalized IME composition
    let _ = (epoch, query);
}
if let Some(cleared_epoch) = search.cleared(actions) {
    // Invalidates any in-flight responses with epoch < cleared_epoch
    let _ = cleared_epoch;
}"#,
    },
    #[cfg(feature = "workbench")]
    PageMeta {
        id: PageId::ShortcutRecorder,
        slug: "shortcut-recorder",
        default_case_id: "shortcut-recorder/default",
        feature: Some("workbench"),
        section: TopSection::Components,
        sidebar_id: ids!(nav_shortcut_recorder),
        container_id: ids!(page_shortcut_recorder),
        title: "Shortcut Recorder",
        lead: "Interactive keybinding recorder (`features = [\"workbench\"]`) that captures modifier chords without firing bound commands, normalizes Apple (`⌃⌥⇧⌘`) vs Standard (`Ctrl+Alt+Shift`) labels, and gates conflicts.",
        toc: [
            ("Overview", 0.0),
            ("Conflict & Cancel Gate", 440.0),
            ("Installation", 940.0),
            ("Usage", 1220.0),
            ("Accessibility", 1480.0),
        ],
        keywords: "shortcut recorder hotkey keybinding chord modifier conflict workbench",
        hero_code: r#"// Cargo.toml: makepad-kit = { ..., features = ["workbench"] }
use mod.kit.*

recorder := KitShortcutRecorder{
    command_id: "workbench.palette"
    label: "Open Command Palette"
}"#,
        usage_code: r#"let recorder = self.ui.kit_shortcut_recorder(cx, ids!(recorder));
recorder.set_registry(Some(palette.registry()));
if let Some(new_chord) = recorder.changed(actions) {
    // Some(ShortcutChord) or None when cleared to Unassigned
}"#,
    },
    #[cfg(feature = "workbench")]
    PageMeta {
        id: PageId::Sidebar,
        slug: "sidebar",
        default_case_id: "sidebar/default",
        feature: Some("workbench"),
        section: TopSection::Components,
        sidebar_id: ids!(nav_sidebar),
        container_id: ids!(page_sidebar),
        title: "Sidebar",
        lead: "Collapsible navigation panel (`features = [\"workbench\"]`) supporting `224px` grouped sections and `48px` icon rail mode with full accessible names, `KitHost` tooltips, theme-reload selection persistence, and deletion fallback.",
        toc: [
            ("Overview", 0.0),
            ("Rail Collapse & Fallback", 440.0),
            ("Installation", 920.0),
            ("Usage", 1200.0),
            ("Accessibility", 1460.0),
        ],
        keywords: "sidebar nav navigation rail collapse groups icons badges workbench",
        hero_code: r#"// Cargo.toml: makepad-kit = { ..., features = ["workbench"] }
use mod.kit.*

sidebar := KitSidebar{ header_title: "Data Studio" }"#,
        usage_code: r#"let sb = self.ui.kit_sidebar(cx, ids!(sidebar));
sb.set_collapsed(cx, true); // 48px icon rail keeps selected_id + tooltips
if let Some(id) = sb.selected(actions) {
    // Stable navigation item `id`
}"#,
    },
    #[cfg(feature = "feedback")]
    PageMeta {
        id: PageId::Skeleton,
        slug: "skeleton",
        default_case_id: "skeleton/default",
        feature: Some("feedback"),
        section: TopSection::Components,
        sidebar_id: ids!(nav_skeleton),
        container_id: ids!(page_skeleton),
        title: "Skeleton",
        lead: "Geometry-preserving loading placeholder (`features = [\"feedback\"]`) that reserves exact target height (`0px` layout shift), suppresses short-request flashes, hides individual bars from screen readers (`States::BUSY` on parent), and halts `NextFrame` redraws on `reduced_motion` or completion.",
        toc: [
            ("Overview", 0.0),
            ("Layout Stability & Anti-Flash", 420.0),
            ("Reduced Motion & Busy Semantics", 720.0),
            ("Installation", 1020.0),
            ("Usage", 1300.0),
        ],
        keywords: "skeleton shimmer placeholder loading busy anti-flash layout-shift reduced-motion feedback",
        hero_code: r#"// Cargo.toml: makepad-kit = { ..., features = ["feedback"] }
use mod.kit.*

region := KitSkeletonRegion{
    reserved_height: 108.0
    anti_flash_delay_ms: 120
    skeleton_slot +: {
        KitSkeletonCircle{}
        KitSkeletonText{ width: 240.0 }
    }
}"#,
        usage_code: r#"let region = self.ui.kit_skeleton_region(cx, ids!(region));
let epoch = region.begin_request(cx);
// Fast completion (< 120ms) suppresses skeleton flash; slow load reserves exact 108px height:
region.resolve_loaded(cx, epoch);"#,
    },
    #[cfg(feature = "forms")]
    PageMeta {
        id: PageId::Slider,
        slug: "slider",
        default_case_id: "slider/default",
        feature: Some("forms"),
        section: TopSection::Components,
        sidebar_id: ids!(nav_slider),
        container_id: ids!(page_slider),
        title: "Slider",
        lead: "An input (`features = [\"forms\"]`) where the user selects a quantized value from within a given range, emitting live drag previews, a single commit on release, and Escape rollback.",
        toc: [
            ("Overview", 0.0),
            ("Single-Commit Drag & Escape", 420.0),
            ("Controlled & Degenerate Bounds", 840.0),
            ("Installation", 1180.0),
            ("Usage", 1460.0),
        ],
        keywords: "slider range track thumb quantize drag preview commit escape forms",
        hero_code: r#"// Cargo.toml: makepad-kit = { ..., features = ["forms"] }
use mod.kit.*

retention := KitSlider{
    width: 320
    a11y_name: "Audit log retention (days)"
    min: 0.0
    max: 90.0
    step: 5.0
    value: 30.0
}"#,
        usage_code: r#"let retention = self.ui.kit_slider(cx, ids!(retention));
if let Some(preview) = retention.preview(actions) {
    // Fired during drag without committing to history
    let _ = preview;
}
if let Some(committed) = retention.committed(actions) {
    // Fired at most once on pointer release or keyboard step
    let _ = committed;
}"#,
    },
    #[cfg(feature = "workbench")]
    PageMeta {
        id: PageId::SplitPane,
        slug: "split-pane",
        default_case_id: "split-pane/default",
        feature: Some("workbench"),
        section: TopSection::Components,
        sidebar_id: ids!(nav_split_pane),
        container_id: ids!(page_split_pane),
        title: "Split Pane",
        lead: "Resizable horizontal and vertical two-pane layout (`features = [\"workbench\"]`) aligned to shadcn/ui Resizable with primary-first min-size clamping, double-click reset, keyboard resize, and zero cross-DPI ratio drift.",
        toc: [
            ("Overview", 0.0),
            ("Min Clamping & Zero Drift", 440.0),
            ("Installation", 920.0),
            ("Usage", 1200.0),
            ("Accessibility", 1460.0),
        ],
        keywords: "split-pane splitter resizable panels divider drag ratio min-width workbench",
        hero_code: r#"// Cargo.toml: makepad-kit = { ..., features = ["workbench"] }
use mod.kit.*

split := KitSplitPane{
    ratio: 0.38 default_ratio: 0.38
    min_first_px: 130.0 min_second_px: 140.0
    first: View{ ... }
    second: View{ ... }
}"#,
        usage_code: r#"let split = self.ui.kit_split_pane(cx, ids!(split));
if let Some(ratio) = split.committed(actions) {
    // Single commit on drag release, arrow key step, or double-click reset
}"#,
    },
    #[cfg(feature = "forms")]
    PageMeta {
        id: PageId::Textarea,
        slug: "textarea",
        default_case_id: "text-area/default",
        feature: Some("forms"),
        section: TopSection::Components,
        sidebar_id: ids!(nav_textarea),
        container_id: ids!(page_textarea),
        title: "Textarea",
        lead: "Displays a multi-line form textarea (`features = [\"forms\"]`) with soft wrapping, IME-safe Enter handling, and explicit Cmd/Ctrl+Enter submission.",
        toc: [
            ("Overview", 0.0),
            ("IME & Shortcut Submit", 420.0),
            ("Invalid & Read-only", 820.0),
            ("Installation", 1180.0),
            ("Usage", 1460.0),
        ],
        keywords: "textarea text-area multiline editor notes description forms ime cmd+enter ctrl+enter wrap scroll readonly invalid",
        hero_code: r#"// Cargo.toml: makepad-kit = { ..., features = ["forms"] }
use mod.kit.*

notes := KitTextArea{
    width: 380
    min_rows: 3
    a11y_name: "Release summary"
    empty_text: "Describe rollout scope (Cmd/Ctrl+Enter submits)..."
}"#,
        usage_code: r#"let notes = self.ui.kit_text_area(cx, ids!(notes));
if let Some(draft) = notes.changed(actions) {
    // Plain Enter inserts '\n'; IME candidate Enter never submits
}
if let Some((submitted, _mods)) = notes.submitted(actions) {
    // Fires once on Cmd+Enter (macOS) / Ctrl+Enter (Linux/Windows/Web)
    let _ = submitted;
}"#,
    },
    PageMeta {
        id: PageId::Label,
        slug: "label",
        default_case_id: "label/default",
        feature: None,
        section: TopSection::Components,
        sidebar_id: ids!(nav_label),
        container_id: ids!(page_label),
        title: "Label",
        lead: "Renders accessible Geist typography presets sharing a consistent baseline across Latin, CJK fallback and empty text.",
        toc: [
            ("Overview", 0.0),
            ("Typography Scale", 480.0),
            ("Cross-Script Baseline", 860.0),
            ("Single-Line Ellipsis", 1200.0),
            ("Installation", 1520.0),
        ],
        keywords: "label text typography title muted caption baseline cjk ellipsis",
        hero_code: r#"View{
    flow: Down spacing: 8
    KitLabelTitle{ text: "Notifications" }
    KitLabel{ text: "Email address" }
    KitLabelMuted{ text: "Used for workspace security alerts." }
    KitLabelCaption{ text: "Updated 2 minutes ago" }
}"#,
        usage_code: r#"KitLabel{
    width: 220
    max_lines: 1
    text_overflow: TextOverflow.Ellipsis
    text: "Long workspace heading truncated visually while keeping full a11y text"
}"#,
    },
    #[cfg(feature = "overlays")]
    PageMeta {
        id: PageId::Popover,
        slug: "popover",
        default_case_id: "popover/default",
        feature: Some("overlays"),
        section: TopSection::Components,
        sidebar_id: ids!(nav_popover),
        container_id: ids!(page_popover),
        title: "Popover",
        lead: "Displays rich interactive content in an anchored floating portal (`features = [\"overlays\"]`) with 4-corner viewport flipping, scroll tracking, and zero click-through.",
        toc: [
            ("Overview", 0.0),
            ("4-Corner Flip & Scroll Tracking", 440.0),
            ("Anchor Unmount & Focus Return", 920.0),
            ("Installation", 1240.0),
            ("Usage", 1500.0),
        ],
        keywords: "popover floating anchored panel flyout positioner flip scroll light-dismiss focus overlays",
        hero_code: r#"// Cargo.toml: makepad-kit = { ..., features = ["overlays"] }
use mod.kit.*

dimensions := KitPopover{
    title: "Dimensions"
    description: "Set the dimensions for the layer."
    placement: KitPopoverPlacement.BottomStart
    KitButtonOutline{ text: "Open Popover" }
    panel +: {
        body +: {
            w_field := KitField{ label: "Width" text: "100%" }
            apply_btn := KitButtonSm{ text: "Apply" }
        }
    }
}"#,
        usage_code: r#"let pop = self.ui.kit_popover(cx, ids!(dimensions));
if self.ui.button(cx, ids!(apply_btn)).clicked(actions) {
    pop.close(cx);
}
if let Some(reason) = pop.closed(actions) {
    // Escape restores opener focus; OutsidePointer swallows dismissing click
    let _ = reason;
}"#,
    },
    #[cfg(feature = "feedback")]
    PageMeta {
        id: PageId::Progress,
        slug: "progress",
        default_case_id: "progress/default",
        feature: Some("feedback"),
        section: TopSection::Components,
        sidebar_id: ids!(nav_progress),
        container_id: ids!(page_progress),
        title: "Progress",
        lead: "Displays determinate or indeterminate task progress (`features = [\"feedback\"]`) on a 4px rounded track with zero-span `NaN` guards and reduced-motion redraw halting.",
        toc: [
            ("Overview", 0.0),
            ("Reduced Motion & Zero-Span Guard", 420.0),
            ("Installation", 880.0),
            ("Usage", 1160.0),
            ("Accessibility", 1420.0),
        ],
        keywords: "progress bar loading indicator determinate indeterminate reduced-motion feedback",
        hero_code: r#"// Cargo.toml: makepad-kit = { ..., features = ["feedback"] }
use mod.kit.*

KitProgress{
    width: Fill
    label: "Provisioning cluster"
    show_value: true
    value: 40.0
}"#,
        usage_code: r#"let prog = self.ui.kit_progress(cx, ids!(deploy_progress));
prog.set_indeterminate(cx, true);
// When reduced_motion is enabled or value reaches 100%, continuous redraws stop:
prog.set_reduced_motion(cx, true);
prog.set_value(cx, 100.0);"#,
    },
    #[cfg(feature = "inspector")]
    PageMeta {
        id: PageId::PropertyGrid,
        slug: "property-grid",
        default_case_id: "property-grid/default",
        feature: Some("inspector"),
        section: TopSection::Components,
        sidebar_id: ids!(nav_property_grid),
        container_id: ids!(page_property_grid),
        title: "Property Grid",
        lead: "Descriptor-driven multi-target property editor (`features = [\"inspector\"]`) reusing `KitField`, `KitNumberInput`, `KitSwitchSm`, and `KitSelectSm` with `Mixed` value protection, single-intent batch edits, and partial read-only policies.",
        toc: [
            ("Overview", 0.0),
            ("Mixed Values & Batch Commits", 460.0),
            ("Installation", 940.0),
            ("Usage", 1220.0),
            ("Accessibility", 1480.0),
        ],
        keywords: "property grid properties mixed batch edit descriptor read-only inspector",
        hero_code: r#"// Cargo.toml: makepad-kit = { ..., features = ["inspector"] }
use mod.kit.*

grid := KitPropertyGrid{ width: Fill }"#,
        usage_code: r#"let grid = self.ui.kit_property_grid(cx, ids!(grid));
if let Some(patch) = grid.batch_edit_requested(actions) {
    apply_property_patch_to_targets(&mut targets, &patch);
}"#,
    },
    PageMeta {
        id: PageId::Select,
        slug: "select",
        default_case_id: "select/default",
        feature: None,
        section: TopSection::Components,
        sidebar_id: ids!(nav_select),
        container_id: ids!(page_select),
        title: "Select",
        lead: "Displays a popup list of options keyed by stable string IDs with disabled-option guards and viewport scrolling.",
        toc: [
            ("Overview", 0.0),
            ("Stable ID & Reorder", 480.0),
            ("Compact & Disabled Items", 860.0),
            ("Invalid & Disabled", 1220.0),
            ("Installation", 1540.0),
        ],
        keywords: "select dropdown combobox menu listbox option reorder disabled escape",
        hero_code: r#"region := KitSelect{
    width: 220
    a11y_name: "Deployment region"
    placeholder: "Select a region"
    option_ids: ["us-east", "gov-restricted", "eu-central", "ap-tokyo"]
    options: ["US East (Virginia)", "GovCloud (Unsupported)", "EU Central (Frankfurt)", "AP Northeast (Tokyo)"]
    disabled_ids: ["gov-restricted"]
    selected_id: "us-east"
}"#,
        usage_code: r#"if let Some(id) = self.ui.kit_select(cx, ids!(region)).changed(actions) {
    // `id` stays stable even when options are reordered dynamically
}"#,
    },
    PageMeta {
        id: PageId::Switch,
        slug: "switch",
        default_case_id: "switch/default",
        feature: None,
        section: TopSection::Components,
        sidebar_id: ids!(nav_switch),
        container_id: ids!(page_switch),
        title: "Switch",
        lead: "A pill control that allows the user to toggle between checked and not checked via click, drag, Space or Enter.",
        toc: [
            ("Overview", 0.0),
            ("Size & Label Alignment", 480.0),
            ("Controlled Gate", 860.0),
            ("Disabled", 1200.0),
            ("Installation", 1520.0),
        ],
        keywords: "switch toggle pill boolean sm controlled drag keyboard",
        hero_code: r#"View{
    flow: Down spacing: 14
    KitSwitch{ text: "Airplane Mode" }
    KitSwitchSm{ text: "Compact telemetry" checked: true }
}"#,
        usage_code: r#"if let Some(on) = self.ui.kit_switch(cx, ids!(two_fa)).changed(actions) {
    // With `controlled: true`, visual state waits for set_checked(cx, on)
}"#,
    },
    #[cfg(feature = "data")]
    PageMeta {
        id: PageId::Table,
        slug: "table",
        default_case_id: "table/default",
        feature: Some("data"),
        section: TopSection::Components,
        sidebar_id: ids!(nav_table),
        container_id: ids!(page_table),
        title: "Table",
        lead: "Small static semantic table (`features = [\"data\"]`) aligned to shadcn/ui Table, preserving column headers when empty and isolating long text from keyboard-focusable row actions.",
        toc: [
            ("Overview", 0.0),
            ("Table vs DataGrid Selection Guide", 440.0),
            ("Installation", 920.0),
            ("Usage", 1200.0),
            ("Accessibility", 1460.0),
        ],
        keywords: "table rows columns header footer caption empty ellipsis action data",
        hero_code: r#"// Cargo.toml: makepad-kit = { ..., features = ["data"] }
use mod.kit.*

tbl := KitTable{ width: Fill caption: "Regional query shards" }"#,
        usage_code: r#"let tbl = self.ui.kit_table(cx, ids!(tbl));
tbl.set_columns(cx, vec![
    TableColumnSpec::new("shard", "Shard"),
    TableColumnSpec::new("qps", "QPS").with_align(TableAlign::Right),
]);
if let Some((row_id, action_id)) = tbl.row_action(actions) {
    // Trailing action column stays keyboard-focusable and isolated from long cells
}"#,
    },
    #[cfg(feature = "workbench")]
    PageMeta {
        id: PageId::Tabs,
        slug: "tabs",
        default_case_id: "tabs/default",
        feature: Some("workbench"),
        section: TopSection::Components,
        sidebar_id: ids!(nav_tabs),
        container_id: ids!(page_tabs),
        title: "Tabs",
        lead: "Segmented pill (`KitTabs`) and underline (`KitTabsLine`) tab bars (`features = [\"workbench\"]`) keyed by stable `TabId` with dirty indicators, host-gated close requests, right-then-left neighbor fallback, and roving arrow focus.",
        toc: [
            ("Overview", 0.0),
            ("Close Fallback & Duplicate Titles", 440.0),
            ("Installation", 920.0),
            ("Usage", 1200.0),
            ("Accessibility", 1460.0),
        ],
        keywords: "tabs tablist tabbar dirty close reorder duplicate neighbor workbench",
        hero_code: r#"// Cargo.toml: makepad-kit = { ..., features = ["workbench"] }
use mod.kit.*

tabs := KitTabs{ controlled_close: true empty_action_text: "+ New Tab" }"#,
        usage_code: r#"let tabs = self.ui.kit_tabs(cx, ids!(tabs));
if let Some(id) = tabs.close_requested(actions) {
    // Validate unsaved dirty state before calling `tabs.confirm_close(cx, &id)`
}"#,
    },
    #[cfg(feature = "pickers")]
    PageMeta {
        id: PageId::TagInput,
        slug: "tag-input",
        default_case_id: "tag-input/default",
        feature: Some("pickers"),
        section: TopSection::Components,
        sidebar_id: ids!(nav_tag_input),
        container_id: ids!(page_tag_input),
        title: "Tag Input",
        lead: "Multi-chip tag editor (`features = [\"pickers\"]`) separating stable chip `id`s from display `label`s, guarding CJK IME preedit commas & Backspace from splitting or deleting chips, and enforcing host dedup & max-count policies.",
        toc: [
            ("Overview", 0.0),
            ("IME Guard & Stable IDs", 440.0),
            ("Installation", 920.0),
            ("Usage", 1200.0),
            ("Accessibility", 1460.0),
        ],
        keywords: "tag input tag-input chips tokens badges ime backspace dedup paste pickers",
        hero_code: r#"// Cargo.toml: makepad-kit = { ..., features = ["pickers"] }
use mod.kit.*

topics := KitTagInput{
    width: Fill
    label: "Project topics"
    max_tags: 5
}"#,
        usage_code: r#"let topics = self.ui.kit_tag_input(cx, ids!(topics));
if let Some(added) = topics.added(actions) {
    // Stable `TagItem { id, label, removable }` — IME preedit never misfires!
    let _ = added;
}"#,
    },
    #[cfg(feature = "pickers")]
    PageMeta {
        id: PageId::TimePicker,
        slug: "time-picker",
        default_case_id: "time-picker/default",
        feature: Some("pickers"),
        section: TopSection::Components,
        sidebar_id: ids!(nav_time_picker),
        container_id: ids!(page_time_picker),
        title: "Time Picker",
        lead: "Local wall-clock time picker (`features = [\"pickers\"]`) storing `minutes_of_day` (`0..1440`) with lossless 12h/24h roundtrips across `00:00`, `12:00`, and `23:59`, explicit `15m` end-of-day policy, and Escape draft rollback.",
        toc: [
            ("Overview", 0.0),
            ("12h/24h & 23:59 Step", 440.0),
            ("Installation", 920.0),
            ("Usage", 1200.0),
            ("Accessibility", 1460.0),
        ],
        keywords: "time picker time-picker clock 12h 24h midnight 23:59 am pm minutes pickers",
        hero_code: r#"// Cargo.toml: makepad-kit = { ..., features = ["pickers"] }
use mod.kit.*

cutoff := KitTimePicker{
    width: 320.0
    label: "Maintenance cutoff"
    value_24h: "23:59"
    step_minutes: 15
}"#,
        usage_code: r#"let cutoff = self.ui.kit_time_picker(cx, ids!(cutoff));
if let Some(t) = cutoff.time_committed(actions) {
    // `00:00` <-> `12:00 AM`, `12:00` <-> `12:00 PM`, `23:59` <-> `11:59 PM`
    let _ = t;
}"#,
    },
    #[cfg(feature = "feedback")]
    PageMeta {
        id: PageId::Toast,
        slug: "toast",
        default_case_id: "toast/default",
        feature: Some("feedback"),
        section: TopSection::Components,
        sidebar_id: ids!(nav_toast),
        container_id: ids!(page_toast),
        title: "Toast",
        lead: "Non-modal per-window notification queue (`features = [\"feedback\"]`) with stable-ID deduplication, FIFO overflow queueing, hover/focus timer pause & resume, zero focus theft, and clean timer teardown.",
        toc: [
            ("Overview", 0.0),
            ("Overflow Queue, Hover Pause & Clear", 440.0),
            ("Installation", 900.0),
            ("Usage", 1180.0),
            ("Accessibility", 1440.0),
        ],
        keywords: "toast toaster sonner notification snackbar queue pause undo feedback",
        hero_code: r#"// Cargo.toml: makepad-kit = { ..., features = ["feedback"] }
use mod.kit.*

toaster := KitToast{ max_visible: 3 }"#,
        usage_code: r#"let toaster = self.ui.kit_toast(cx, ids!(toaster));
toaster.show(
    cx,
    ToastSpec::new("project-created", "Project created")
        .with_tone(ToastTone::Success)
        .with_action("Undo"),
);
if let Some(id) = toaster.action_clicked(actions) {
    // Handle Undo for toast `id`
}"#,
    },
    #[cfg(feature = "workbench")]
    PageMeta {
        id: PageId::Toolbar,
        slug: "toolbar",
        default_case_id: "toolbar/default",
        feature: Some("workbench"),
        section: TopSection::Components,
        sidebar_id: ids!(nav_toolbar),
        container_id: ids!(page_toolbar),
        title: "Toolbar",
        lead: "Command-driven action bar (`features = [\"workbench\"]`) that collapses secondary actions by priority into `KitHost`'s `…` overflow menu, migrates visible focus on resize, and emits unified `CommandInvoke` intents.",
        toc: [
            ("Overview", 0.0),
            ("Priority Overflow & Focus", 420.0),
            ("Installation", 900.0),
            ("Usage", 1180.0),
            ("Accessibility", 1440.0),
        ],
        keywords: "toolbar actionbar commands overflow priority ellipsis menu workbench",
        hero_code: r#"// Cargo.toml: makepad-kit = { ..., features = ["workbench"] }
use mod.kit.*

toolbar := KitToolbar{ window_id: "win-a" target_id: "table-orders" }"#,
        usage_code: r#"let toolbar = self.ui.kit_toolbar(cx, ids!(toolbar));
if let Some(inv) = toolbar.invoked(actions) {
    // Identical CommandInvoke from inline buttons and `…` overflow menu
}"#,
    },
    PageMeta {
        id: PageId::Tooltip,
        slug: "tooltip",
        default_case_id: "tooltip/default",
        feature: None,
        section: TopSection::Components,
        sidebar_id: ids!(nav_tooltip),
        container_id: ids!(page_tooltip),
        title: "Tooltip",
        lead: "A popup bubble that displays information related to an element on keyboard focus or pointer hover.",
        toc: [
            ("Overview", 0.0),
            ("Side Placements", 480.0),
            ("Edge Flipping", 840.0),
            ("Accessible Description", 1180.0),
            ("Installation", 1500.0),
        ],
        keywords: "tooltip hover focus popover hint placement top bottom left right flip",
        hero_code: r#"KitTooltip{
    text: "Add to library"
    placement: KitTooltipSide.Top
    KitButtonOutline{ text: "Hover or focus" }
}"#,
        usage_code: r#"// Mount `KitHost{}` once at the end of Window.body to render
// the single per-window tooltip and select menu overlay layers.
host := KitHost{}"#,
    },
    #[cfg(feature = "data")]
    PageMeta {
        id: PageId::TreeView,
        slug: "tree-view",
        default_case_id: "tree-view/default",
        feature: Some("data"),
        section: TopSection::Components,
        sidebar_id: ids!(nav_tree_view),
        container_id: ids!(page_tree_view),
        title: "Tree View",
        lead: "Hierarchical file/node explorer (`features = [\"data\"]`) separating `expanded_ids` from `selected_id` with cycle protection, lazy async epoch guards, focus retreat on collapse, and stable-ID reorder across duplicate names.",
        toc: [
            ("Overview", 0.0),
            ("Duplicate Reorder & Epoch Guard", 440.0),
            ("Installation", 920.0),
            ("Usage", 1200.0),
            ("Accessibility", 1460.0),
        ],
        keywords: "tree view treeview filetree hierarchy folder expand collapse lazy reorder data",
        hero_code: r#"// Cargo.toml: makepad-kit = { ..., features = ["data"] }
use mod.kit.*

tree := KitTreeView{ width: 280 height: 300 }"#,
        usage_code: r#"let tree = self.ui.kit_tree_view(cx, ids!(tree));
if let Some((node_id, epoch)) = tree.load_children_requested(actions) {
    // Resolve async children keyed by `(node_id, epoch)` (stale responses auto-discarded)
}"#,
    },
    #[cfg(feature = "data")]
    PageMeta {
        id: PageId::VirtualList,
        slug: "virtual-list",
        default_case_id: "virtual-list/default",
        feature: Some("data"),
        section: TopSection::Components,
        sidebar_id: ids!(nav_virtual_list),
        container_id: ids!(page_virtual_list),
        title: "Virtual List",
        lead: "10,000+ variable-height row virtualizer (`features = [\"data\"]`) mounting only the visible viewport + bounded overscan window, backed by an O(log N) Fenwick prefix tree and stationary `(RowId, px)` scroll anchors.",
        toc: [
            ("Overview", 0.0),
            ("Prefix Correction & Recycle Isolation", 440.0),
            ("Installation", 920.0),
            ("Usage", 1200.0),
            ("Accessibility", 1460.0),
        ],
        keywords: "virtual list virtuallist portallist 10000 fenwick variable height recycle scroll anchor data",
        hero_code: r#"// Cargo.toml: makepad-kit = { ..., features = ["data"] }
use mod.kit.*

vlist := KitVirtualList{ width: Fill height: 288.0 }"#,
        usage_code: r#"let vlist = self.ui.kit_virtual_list(cx, ids!(vlist));
assert!(vlist.mounted_row_count() <= 18); // Bounded pool even for 10,000+ rows!"#,
    },
    PageMeta {
        id: PageId::AspectRatio,
        slug: "aspect-ratio",
        default_case_id: "aspect-ratio/default",
        feature: None,
        section: TopSection::Components,
        sidebar_id: ids!(nav_aspect_ratio),
        container_id: ids!(page_aspect_ratio),
        title: "Aspect Ratio",
        lead: "Displays content within a desired width-to-height ratio (`16:9`, `4:3`, `1:1`) with crisp device-pixel-snapped Euclidean corners.",
        toc: [
            ("Overview", 0.0),
            ("Proportional Geometry", 420.0),
            ("Installation", 760.0),
            ("Usage", 1020.0),
            ("Accessibility", 1260.0),
        ],
        keywords: "aspect ratio aspect-ratio kitaspectratio 16:9 4:3 square frame layout",
        hero_code: "use mod.kit.*\n\nKitAspectRatio{\n    width: Fill\n    ratio: 16.0 / 9.0\n}",
        usage_code: "self.ui.kit_aspect_ratio(cx, ids!(frame)).set_ratio(cx, 4.0 / 3.0);",
    },
    PageMeta {
        id: PageId::ButtonGroup,
        slug: "button-group",
        default_case_id: "button-group/default",
        feature: None,
        section: TopSection::Components,
        sidebar_id: ids!(nav_button_group),
        container_id: ids!(page_button_group),
        title: "Button Group",
        lead: "Groups related action buttons inside a shared `1px` Euclidean perimeter (`horizontal` or `vertical`) without double-thick interior borders.",
        toc: [
            ("Overview", 0.0),
            ("Horizontal & Vertical", 420.0),
            ("Installation", 760.0),
            ("Usage", 1020.0),
            ("Accessibility", 1260.0),
        ],
        keywords: "button group button-group kitbuttongroup segmented cluster actions",
        hero_code: "use mod.kit.*\n\nKitButtonGroup{\n    KitButtonGhost{ text: \"Archive\" }\n    KitButtonGhost{ text: \"Snooze\" }\n}",
        usage_code: "if self.ui.button(cx, ids!(archive_btn)).clicked(actions) {\n    // Handle grouped button click\n}",
    },
    PageMeta {
        id: PageId::Card,
        slug: "card",
        default_case_id: "card/default",
        feature: None,
        section: TopSection::Components,
        sidebar_id: ids!(nav_card),
        container_id: ids!(page_card),
        title: "Card",
        lead: "Displays a symmetric `14px` Euclidean rounded card with composable `KitCardHeader`, `KitCardTitle`, `KitCardDescription`, `KitCardContent`, and `KitCardFooter` slots.",
        toc: [
            ("Overview", 0.0),
            ("Euclidean Corner Curvature", 440.0),
            ("Installation", 780.0),
            ("Usage", 1040.0),
            ("Accessibility", 1280.0),
        ],
        keywords: "card kitcard header title description content footer surface container",
        hero_code: "use mod.kit.*\n\nKitCard{\n    KitCardHeader{\n        KitCardTitle{ text: \"Deploy WebGL2 Bundle\" }\n        KitCardDescription{ text: \"Ready for GitHub Pages.\" }\n    }\n    KitCardContent{}\n    KitCardFooter{ KitButton{ text: \"Deploy\" } }\n}",
        usage_code: "// `KitCard` and `KitCardSm` use single-pass `DrawKitEuclideanBox`\n// so top and bottom corners share identical circular-arc curvature.",
    },
    PageMeta {
        id: PageId::CodeBlock,
        slug: "code-block",
        default_case_id: "code-block/default",
        feature: None,
        section: TopSection::Components,
        sidebar_id: ids!(nav_code_block),
        container_id: ids!(page_code_block),
        title: "Code Block",
        lead: "Selectable monospace source viewer with non-selectable line-number gutter, subpixel mouse-drag & word/line selection, `Cmd/Ctrl+C` clipboard export, and 1-click `[Copy] -> [✓]` action.",
        toc: [
            ("Overview", 0.0),
            ("Selection & Pure-Source Copy", 440.0),
            ("Installation", 780.0),
            ("Usage", 1040.0),
            ("Accessibility", 1280.0),
        ],
        keywords: "code block code-block kitcodeblock snippet copy clipboard monospace selection",
        hero_code: "use mod.kit.*\n\nKitCodeBlock{\n    title: \"src/main.rs\"\n    language: \"rust\"\n    code: \"kit_app_main!(App);\"\n}",
        usage_code: "let cb = self.ui.kit_code_block(cx, ids!(snippet));\ncb.set_code(cx, \"fn main() {}\");\nif let Some(copied) = cb.copied(actions) {\n    let _ = copied;\n}",
    },
    PageMeta {
        id: PageId::Direction,
        slug: "direction",
        default_case_id: "direction/default",
        feature: None,
        section: TopSection::Components,
        sidebar_id: ids!(nav_direction),
        container_id: ids!(page_direction),
        title: "Direction",
        lead: "Bidirectional layout container switching horizontal flow and alignment cleanly between Left-to-Right (`LTR`) and Right-to-Left (`RTL`).",
        toc: [
            ("Overview", 0.0),
            ("Bidirectional RTL Mirroring", 420.0),
            ("Installation", 760.0),
            ("Usage", 1020.0),
            ("Accessibility", 1260.0),
        ],
        keywords: "direction kitdirection ltr rtl bidi mirror layout",
        hero_code: "use mod.kit.*\n\nKitDirection{\n    rtl: true\n    KitButton{ text: \"Primary\" }\n    KitButtonOutline{ text: \"Trailing\" }\n}",
        usage_code: "self.ui.kit_direction(cx, ids!(row)).set_rtl(cx, true);",
    },
    PageMeta {
        id: PageId::Item,
        slug: "item",
        default_case_id: "item/default",
        feature: None,
        section: TopSection::Components,
        sidebar_id: ids!(nav_item),
        container_id: ids!(page_item),
        title: "Item",
        lead: "Structured list row (`Default`, `Outline`, `Muted`, `Sm`) aligning leading media, title/description copy, metadata, and trailing action triggers.",
        toc: [
            ("Overview", 0.0),
            ("Media, Content & Action Slots", 420.0),
            ("Installation", 760.0),
            ("Usage", 1020.0),
            ("Accessibility", 1260.0),
        ],
        keywords: "item kititem row list media action card-row",
        hero_code: "use mod.kit.*\n\nKitItemOutline{\n    title: \"Two-factor hardware key\"\n    description: \"FIDO2 / WebAuthn passkey enrolled.\"\n    action_text: \"Configure\"\n}",
        usage_code: "if self.ui.kit_item(cx, ids!(row)).clicked(actions) {\n    // Handle item action button\n}",
    },
    PageMeta {
        id: PageId::Kbd,
        slug: "kbd",
        default_case_id: "kbd/default",
        feature: None,
        section: TopSection::Components,
        sidebar_id: ids!(nav_kbd),
        container_id: ids!(page_kbd),
        title: "Kbd",
        lead: "Displays keyboard input or shortcut keycaps (`⌘`, `⇧`, `Ctrl`, `Esc`) in monospace typography with a `1px` keycap border.",
        toc: [
            ("Overview", 0.0),
            ("Keyboard Shortcut Keycaps", 400.0),
            ("Installation", 740.0),
            ("Usage", 1000.0),
            ("Accessibility", 1240.0),
        ],
        keywords: "kbd kitkbd keycap shortcut hotkey keystroke",
        hero_code: "use mod.kit.*\n\nKitKbdGroup{\n    KitKbd{ text: \"⌘\" }\n    KitKbd{ text: \"K\" }\n}",
        usage_code: "self.ui.kit_kbd(cx, ids!(key)).set_text(cx, \"⌘P\");",
    },
    PageMeta {
        id: PageId::ScrollArea,
        slug: "scroll-area",
        default_case_id: "scroll-area/default",
        feature: None,
        section: TopSection::Components,
        sidebar_id: ids!(nav_scroll_area),
        container_id: ids!(page_scroll_area),
        title: "Scroll Area",
        lead: "Augments native GPU-clipped scroll containers (`vertical`, `horizontal`, or `both`) with custom `6px` pill overlay scrollbars and smooth momentum.",
        toc: [
            ("Overview", 0.0),
            ("Bidirectional Scrollbars", 440.0),
            ("Installation", 780.0),
            ("Usage", 1040.0),
            ("Accessibility", 1280.0),
        ],
        keywords: "scroll area scroll-area kitscrollarea scrollbar viewport overflow",
        hero_code: "use mod.kit.*\n\nKitScrollArea{\n    width: 320.0\n    height: 180.0\n}",
        usage_code: "// Variants: `KitScrollArea`, `KitScrollAreaHorizontal`, `KitScrollAreaBoth`",
    },
    PageMeta {
        id: PageId::Typography,
        slug: "typography",
        default_case_id: "typography/default",
        feature: None,
        section: TopSection::Components,
        sidebar_id: ids!(nav_typography),
        container_id: ids!(page_typography),
        title: "Typography",
        lead: "Styles for headings (`H1`–`H4`), paragraphs, lead copy, blockquotes, inline code pills, and muted captions across Geist Sans, KitText CJK, and LiberationMono.",
        toc: [
            ("Overview", 0.0),
            ("Semantic Prose Scale", 460.0),
            ("Installation", 800.0),
            ("Usage", 1060.0),
            ("Accessibility", 1300.0),
        ],
        keywords: "typography kittypography h1 h2 h3 h4 blockquote inline code prose text",
        hero_code: "use mod.kit.*\n\nKitTypography{\n    KitTypoH1{ text: \"Heading 1\" }\n    KitTypoLead{ text: \"Lead summary.\" }\n    KitTypoBlockquote{ text: \"Quoted callout.\" }\n}",
        usage_code: "// Presets: `KitTypoH1`..`KitTypoH4`, `KitTypoLead`, `KitTypoP`,\n// `KitTypoBlockquote`, `KitTypoInlineCode`, `KitTypoSmall`, `KitTypoMuted`",
    },
    #[cfg(feature = "forms")]
    PageMeta {
        id: PageId::Accordion,
        slug: "accordion",
        default_case_id: "accordion/default",
        feature: Some("forms"),
        section: TopSection::Components,
        sidebar_id: ids!(nav_accordion),
        container_id: ids!(page_accordion),
        title: "Accordion",
        lead: "A vertically stacked set of interactive headings (`features = [\"forms\"]`) that each reveal an associated section of content in `Single` or `Multiple` mode.",
        toc: [
            ("Overview", 0.0),
            ("Single & Multiple Disclosure", 420.0),
            ("Installation", 760.0),
            ("Usage", 1020.0),
            ("Accessibility", 1260.0),
        ],
        keywords: "accordion kitaccordion disclosure faq expand collapse forms",
        hero_code: "// Cargo.toml: makepad-kit = { ..., features = [\"forms\"] }\nuse mod.kit.*\n\nKitAccordion{ width: Fill, multiple: false }",
        usage_code: "let acc = self.ui.kit_accordion(cx, ids!(faq));\nacc.set_open_ids(cx, [\"item-1\"]); // Zero-echo programmatic setter",
    },
    #[cfg(feature = "forms")]
    PageMeta {
        id: PageId::Collapsible,
        slug: "collapsible",
        default_case_id: "collapsible/default",
        feature: Some("forms"),
        section: TopSection::Components,
        sidebar_id: ids!(nav_collapsible),
        container_id: ids!(page_collapsible),
        title: "Collapsible",
        lead: "An interactive disclosure panel (`features = [\"forms\"]`) that expands and collapses child widgets while preserving live inner state.",
        toc: [
            ("Overview", 0.0),
            ("Zero-Echo Programmatic Control", 420.0),
            ("Installation", 760.0),
            ("Usage", 1020.0),
            ("Accessibility", 1260.0),
        ],
        keywords: "collapsible kitcollapsible expand collapse disclosure panel forms",
        hero_code: "// Cargo.toml: makepad-kit = { ..., features = [\"forms\"] }\nuse mod.kit.*\n\nKitCollapsible{\n    title: \"@peduarte starred 3 repositories\"\n}",
        usage_code: "let col = self.ui.kit_collapsible(cx, ids!(panel));\ncol.set_open(cx, true); // Zero-echo setter",
    },
    #[cfg(feature = "forms")]
    PageMeta {
        id: PageId::InputGroup,
        slug: "input-group",
        default_case_id: "input-group/default",
        feature: Some("forms"),
        section: TopSection::Components,
        sidebar_id: ids!(nav_input_group),
        container_id: ids!(page_input_group),
        title: "Input Group",
        lead: "Combines prefix/suffix text addons and inline action buttons with `KitTextInput` (`features = [\"forms\"]`) inside a unified `3px` focus halo.",
        toc: [
            ("Overview", 0.0),
            ("Composite Focus & Addons", 420.0),
            ("Installation", 760.0),
            ("Usage", 1020.0),
            ("Accessibility", 1260.0),
        ],
        keywords: "input group input-group kitinputgroup addon prefix suffix forms",
        hero_code: "// Cargo.toml: makepad-kit = { ..., features = [\"forms\"] }\nuse mod.kit.*\n\nKitInputGroup{\n    prefix: \"https://\"\n    suffix: \".makepad.dev\"\n}",
        usage_code: "if let Some(val) = self.ui.kit_input_group(cx, ids!(ig)).addon_clicked(actions) {\n    let _ = val;\n}",
    },
    #[cfg(feature = "forms")]
    PageMeta {
        id: PageId::InputOtp,
        slug: "input-otp",
        default_case_id: "input-otp/default",
        feature: Some("forms"),
        section: TopSection::Components,
        sidebar_id: ids!(nav_input_otp),
        container_id: ids!(page_input_otp),
        title: "Input OTP",
        lead: "Accessible one-time password component (`features = [\"forms\"]`) with separator-stripping multi-digit paste, CJK IME guard, and backspace slot rewind.",
        toc: [
            ("Overview", 0.0),
            ("Paste & CJK IME Guard", 420.0),
            ("Installation", 760.0),
            ("Usage", 1020.0),
            ("Accessibility", 1260.0),
        ],
        keywords: "input otp input-otp kitinputotp one-time password verification 2fa pin forms",
        hero_code: "// Cargo.toml: makepad-kit = { ..., features = [\"forms\"] }\nuse mod.kit.*\n\nKitInputOtp{ slot_count: 6 }",
        usage_code: "if let Some(code) = self.ui.kit_input_otp(cx, ids!(otp)).completed(actions) {\n    let _ = code;\n}",
    },
    #[cfg(feature = "forms")]
    PageMeta {
        id: PageId::NativeSelect,
        slug: "native-select",
        default_case_id: "native-select/default",
        feature: Some("forms"),
        section: TopSection::Components,
        sidebar_id: ids!(nav_native_select),
        container_id: ids!(page_native_select),
        title: "Native Select",
        lead: "Lightweight zero-overlay single-field option selector (`features = [\"forms\"]`) with grouped options, disabled-ID guard, and keyboard arrow stepping.",
        toc: [
            ("Overview", 0.0),
            ("Zero-Overlay Option Field", 420.0),
            ("Installation", 760.0),
            ("Usage", 1020.0),
            ("Accessibility", 1260.0),
        ],
        keywords: "native select native-select kitnativeselect html-select forms",
        hero_code: "// Cargo.toml: makepad-kit = { ..., features = [\"forms\"] }\nuse mod.kit.*\n\nKitNativeSelect{ width: 260.0 }",
        usage_code: "let ok = self.ui.kit_native_select(cx, ids!(ns)).set_selected_id(cx, \"done\");\nlet _ = ok;",
    },
    #[cfg(feature = "forms")]
    PageMeta {
        id: PageId::Questionnaire,
        slug: "questionnaire",
        default_case_id: "questionnaire/default",
        feature: Some("forms"),
        section: TopSection::Components,
        sidebar_id: ids!(nav_questionnaire),
        container_id: ids!(page_questionnaire),
        title: "Questionnaire",
        lead: "Guided multi-step single-choice, multi-choice, and freeform prompt card (`features = [\"forms\"]`) with step validation, answer preservation, and summary rollup.",
        toc: [
            ("Overview", 0.0),
            ("Step Validation & Rollup", 440.0),
            ("Installation", 780.0),
            ("Usage", 1040.0),
            ("Accessibility", 1280.0),
        ],
        keywords: "questionnaire kitquestionnaire wizard survey steps prompts forms",
        hero_code: "// Cargo.toml: makepad-kit = { ..., features = [\"forms\"] }\nuse mod.kit.*\n\nKitQuestionnaire{ width: Fill }",
        usage_code: "if let Some(summary) = self.ui.kit_questionnaire(cx, ids!(q)).completed(actions) {\n    let _ = summary;\n}",
    },
    #[cfg(feature = "forms")]
    PageMeta {
        id: PageId::Toggle,
        slug: "toggle",
        default_case_id: "toggle/default",
        feature: Some("forms"),
        section: TopSection::Components,
        sidebar_id: ids!(nav_toggle),
        container_id: ids!(page_toggle),
        title: "Toggle",
        lead: "A two-state button (`features = [\"forms\"]`, `Role::ToggleButton`) that can be either on (`pressed: true`) or off across `Default` and `Outline` styles.",
        toc: [
            ("Overview", 0.0),
            ("Two-State Pressed Semantics", 420.0),
            ("Installation", 760.0),
            ("Usage", 1020.0),
            ("Accessibility", 1260.0),
        ],
        keywords: "toggle kittoggle pressed button bold italic forms",
        hero_code: "// Cargo.toml: makepad-kit = { ..., features = [\"forms\"] }\nuse mod.kit.*\n\nKitToggle{ text: \"Bold\", pressed: true }\nKitToggleOutline{ text: \"Italic\" }",
        usage_code: "self.ui.kit_toggle(cx, ids!(bold)).set_pressed(cx, true); // Zero-echo",
    },
    #[cfg(feature = "forms")]
    PageMeta {
        id: PageId::ToggleGroup,
        slug: "toggle-group",
        default_case_id: "toggle-group/default",
        feature: Some("forms"),
        section: TopSection::Components,
        sidebar_id: ids!(nav_toggle_group),
        container_id: ids!(page_toggle_group),
        title: "Toggle Group",
        lead: "A set of two-state toggle buttons (`features = [\"forms\"]`) that can be toggled together in `Single` or `Multiple` mode with roving arrow navigation.",
        toc: [
            ("Overview", 0.0),
            ("Single & Multiple Toggles", 420.0),
            ("Installation", 760.0),
            ("Usage", 1020.0),
            ("Accessibility", 1260.0),
        ],
        keywords: "toggle group toggle-group kittogglegroup segmented multi-toggle forms",
        hero_code: "// Cargo.toml: makepad-kit = { ..., features = [\"forms\"] }\nuse mod.kit.*\n\nKitToggleGroupOutline{}\nKitToggleGroup{ multiple: true }",
        usage_code: "self.ui.kit_toggle_group(cx, ids!(tg)).set_selected_ids(cx, [\"center\"]);",
    },
    #[cfg(feature = "feedback")]
    PageMeta {
        id: PageId::Avatar,
        slug: "avatar",
        default_case_id: "avatar/default",
        feature: Some("feedback"),
        section: TopSection::Components,
        sidebar_id: ids!(nav_avatar),
        container_id: ids!(page_avatar),
        title: "Avatar",
        lead: "An image/user identity disc (`features = [\"feedback\"]`) with CJK & Latin initials fallback, cutout presence status dots, and `KitAvatarGroup` ring stacking.",
        toc: [
            ("Overview", 0.0),
            ("Initials & Presence Dots", 420.0),
            ("Installation", 760.0),
            ("Usage", 1020.0),
            ("Accessibility", 1260.0),
        ],
        keywords: "avatar kitavatar initials user profile status group feedback",
        hero_code: "// Cargo.toml: makepad-kit = { ..., features = [\"feedback\"] }\nuse mod.kit.*\n\nKitAvatar{ name: \"Claire Lee\", status: \"online\" }\nKitAvatarLg{ name: \"陈晨\", status: \"busy\" }",
        usage_code: "self.ui.kit_avatar(cx, ids!(user)).set_status(cx, \"online\");",
    },
    #[cfg(feature = "feedback")]
    PageMeta {
        id: PageId::Spinner,
        slug: "spinner",
        default_case_id: "spinner/default",
        feature: Some("feedback"),
        section: TopSection::Components,
        sidebar_id: ids!(nav_spinner),
        container_id: ids!(page_spinner),
        title: "Spinner",
        lead: "Indeterminate circular loading arc (`features = [\"feedback\"]`, `Sm`/`Default`/`Lg`) that halts `NextFrame` scheduling completely when `reduced_motion: true`.",
        toc: [
            ("Overview", 0.0),
            ("Reduced-Motion Idle Guarantee", 420.0),
            ("Installation", 760.0),
            ("Usage", 1020.0),
            ("Accessibility", 1260.0),
        ],
        keywords: "spinner kitspinner loading busy progress arc reduced-motion feedback",
        hero_code: "// Cargo.toml: makepad-kit = { ..., features = [\"feedback\"] }\nuse mod.kit.*\n\nKitSpinnerSm{}\nKitSpinner{}\nKitSpinnerLg{}",
        usage_code: "self.ui.kit_spinner(cx, ids!(busy)).set_reduced_motion(cx, true);",
    },
    #[cfg(feature = "pickers")]
    PageMeta {
        id: PageId::Calendar,
        slug: "calendar",
        default_case_id: "calendar/default",
        feature: Some("pickers"),
        section: TopSection::Components,
        sidebar_id: ids!(nav_calendar),
        container_id: ids!(page_calendar),
        title: "Calendar",
        lead: "A standalone inline `6×7` date grid (`features = [\"pickers\"]`) supporting single dates and ascending date ranges with leap-year civil math and keyboard arrow navigation.",
        toc: [
            ("Overview", 0.0),
            ("Civil Math & Date Ranges", 440.0),
            ("Installation", 780.0),
            ("Usage", 1040.0),
            ("Accessibility", 1280.0),
        ],
        keywords: "calendar kitcalendar month grid range date civil pickers",
        hero_code: "// Cargo.toml: makepad-kit = { ..., features = [\"pickers\"] }\nuse mod.kit.*\n\nKitCalendar{}\nKitCalendarRange{ monday_first: true }",
        usage_code: "if let Some(date) = self.ui.kit_calendar(cx, ids!(cal)).selected(actions) {\n    let _ = date;\n}",
    },
    #[cfg(feature = "dropzone")]
    PageMeta {
        id: PageId::Attachment,
        slug: "attachment",
        default_case_id: "attachment/default",
        feature: Some("dropzone"),
        section: TopSection::Components,
        sidebar_id: ids!(nav_attachment),
        container_id: ids!(page_attachment),
        title: "Attachment",
        lead: "File and media attachment card/chip (`features = [\"dropzone\"]`) displaying extension badges, formatted byte sizes, upload progress bars, failed retry, and remove actions.",
        toc: [
            ("Overview", 0.0),
            ("Progress, Retry & Remove", 440.0),
            ("Installation", 780.0),
            ("Usage", 1040.0),
            ("Accessibility", 1280.0),
        ],
        keywords: "attachment kitattachment file chip upload progress retry dropzone",
        hero_code: "// Cargo.toml: makepad-kit = { ..., features = [\"dropzone\"] }\nuse mod.kit.*\n\nKitAttachment{\n    filename: \"shadcn-base-tokens.json\"\n    ext_badge: \"JSON\"\n    byte_size: 48290\n}",
        usage_code: "self.ui.kit_attachment(cx, ids!(att)).set_phase(cx, AttachmentPhase::Ready);",
    },
    #[cfg(feature = "overlays")]
    PageMeta {
        id: PageId::AlertDialog,
        slug: "alert-dialog",
        default_case_id: "alert-dialog/default",
        feature: Some("overlays"),
        section: TopSection::Components,
        sidebar_id: ids!(nav_alert_dialog),
        container_id: ids!(page_alert_dialog),
        title: "Alert Dialog",
        lead: "A modal dialog (`features = [\"overlays\"]`) that interrupts the user with important confirmation content, blocks backdrop click-away, and focuses `Cancel` first.",
        toc: [
            ("Overview", 0.0),
            ("Safe Cancel & Scrim Guard", 420.0),
            ("Installation", 760.0),
            ("Usage", 1020.0),
            ("Accessibility", 1260.0),
        ],
        keywords: "alert dialog alert-dialog kitalertdialog confirm destructive modal overlays",
        hero_code: "// Cargo.toml: makepad-kit = { ..., features = [\"overlays\"] }\nuse mod.kit.*\n\nKitAlertDialogDestructive{\n    title: \"Revoke production API token?\"\n    action_text: \"Revoke token\"\n}",
        usage_code: "self.ui.kit_alert_dialog(cx, ids!(confirm_dlg)).open(cx);",
    },
    #[cfg(feature = "overlays")]
    PageMeta {
        id: PageId::DropdownMenu,
        slug: "dropdown-menu",
        default_case_id: "dropdown-menu/default",
        feature: Some("overlays"),
        section: TopSection::Components,
        sidebar_id: ids!(nav_dropdown_menu),
        container_id: ids!(page_dropdown_menu),
        title: "Dropdown Menu",
        lead: "Displays a button-anchored menu (`features = [\"overlays\"]`) of actions, keyboard shortcuts, checkable items, and radio groups in `OverlayTier::Popup`.",
        toc: [
            ("Overview", 0.0),
            ("Checkboxes & Radio Groups", 420.0),
            ("Installation", 760.0),
            ("Usage", 1020.0),
            ("Accessibility", 1260.0),
        ],
        keywords: "dropdown menu dropdown-menu kitdropdownmenu actions checkbox radio overlays",
        hero_code: "// Cargo.toml: makepad-kit = { ..., features = [\"overlays\"] }\nuse mod.kit.*\n\nKitDropdownMenu{ text: \"Workspace Actions\" }",
        usage_code: "if let Some(act) = self.ui.kit_dropdown_menu(cx, ids!(ddm)).action(actions) {\n    let _ = act;\n}",
    },
    #[cfg(feature = "overlays")]
    PageMeta {
        id: PageId::HoverCard,
        slug: "hover-card",
        default_case_id: "hover-card/default",
        feature: Some("overlays"),
        section: TopSection::Components,
        sidebar_id: ids!(nav_hover_card),
        container_id: ids!(page_hover_card),
        title: "Hover Card",
        lead: "For sighted users to preview rich profile or link metadata behind a trigger (`features = [\"overlays\"]`) with hover-intent open and pointer-crossing grace timers.",
        toc: [
            ("Overview", 0.0),
            ("Hover-Intent & Grace Timer", 420.0),
            ("Installation", 760.0),
            ("Usage", 1020.0),
            ("Accessibility", 1260.0),
        ],
        keywords: "hover card hover-card kithovercard preview profile mention overlays",
        hero_code: "// Cargo.toml: makepad-kit = { ..., features = [\"overlays\"] }\nuse mod.kit.*\n\nKitHoverCard{ trigger_text: \"@makepad-kit\" }",
        usage_code: "self.ui.kit_hover_card(cx, ids!(hc)).set_open(cx, true);",
    },
    #[cfg(feature = "workbench")]
    PageMeta {
        id: PageId::Menubar,
        slug: "menubar",
        default_case_id: "menubar/default",
        feature: Some("workbench"),
        section: TopSection::Components,
        sidebar_id: ids!(nav_menubar),
        container_id: ids!(page_menubar),
        title: "Menubar",
        lead: "A visually persistent horizontal desktop menu bar (`File`, `Edit`, `View`, `Profiles`, `features = [\"workbench\"]`) with cross-menu hover and arrow switching.",
        toc: [
            ("Overview", 0.0),
            ("Cross-Menu Hover & Keys", 420.0),
            ("Installation", 760.0),
            ("Usage", 1020.0),
            ("Accessibility", 1260.0),
        ],
        keywords: "menubar kitmenubar file edit view desktop application menu workbench",
        hero_code: "// Cargo.toml: makepad-kit = { ..., features = [\"workbench\"] }\nuse mod.kit.*\n\nKitMenubar{}",
        usage_code: "if let Some(act) = self.ui.kit_menubar(cx, ids!(mbar)).action(actions) {\n    let _ = act;\n}",
    },
    #[cfg(feature = "workbench")]
    PageMeta {
        id: PageId::NavigationMenu,
        slug: "navigation-menu",
        default_case_id: "navigation-menu/default",
        feature: Some("workbench"),
        section: TopSection::Components,
        sidebar_id: ids!(nav_navigation_menu),
        container_id: ids!(page_navigation_menu),
        title: "Navigation Menu",
        lead: "A collection of header navigation triggers (`features = [\"workbench\"]`) revealing multi-column rich link preview cards and direct site destinations.",
        toc: [
            ("Overview", 0.0),
            ("Multi-Column Link Preview Cards", 420.0),
            ("Installation", 760.0),
            ("Usage", 1020.0),
            ("Accessibility", 1260.0),
        ],
        keywords: "navigation menu navigation-menu kitnavigationmenu header links cards workbench",
        hero_code: "// Cargo.toml: makepad-kit = { ..., features = [\"workbench\"] }\nuse mod.kit.*\n\nKitNavigationMenu{}",
        usage_code: "if let Some((sec, link)) = self.ui.kit_navigation_menu(cx, ids!(nav)).navigated(actions) {\n    let _ = (sec, link);\n}",
    },
    #[cfg(feature = "adaptive")]
    PageMeta {
        id: PageId::Carousel,
        slug: "carousel",
        default_case_id: "carousel/default",
        feature: Some("adaptive"),
        section: TopSection::Components,
        sidebar_id: ids!(nav_carousel),
        container_id: ids!(page_carousel),
        title: "Carousel",
        lead: "A horizontal slide deck (`features = [\"adaptive\"]`) with swipe drag thresholds, circular `‹`/`›` controls, pill indicators, and keyboard arrow stepping.",
        toc: [
            ("Overview", 0.0),
            ("Swipe, Pills & Arrow Keys", 440.0),
            ("Installation", 780.0),
            ("Usage", 1040.0),
            ("Accessibility", 1280.0),
        ],
        keywords: "carousel kitcarousel slider deck swipe slides adaptive",
        hero_code: "// Cargo.toml: makepad-kit = { ..., features = [\"adaptive\"] }\nuse mod.kit.*\n\nKitCarousel{ width: Fill, loop_slides: true }",
        usage_code: "self.ui.kit_carousel(cx, ids!(deck)).set_active(cx, 2);",
    },
    #[cfg(feature = "adaptive")]
    PageMeta {
        id: PageId::Sheet,
        slug: "sheet",
        default_case_id: "sheet/default",
        feature: Some("adaptive"),
        section: TopSection::Components,
        sidebar_id: ids!(nav_sheet),
        container_id: ids!(page_sheet),
        title: "Sheet",
        lead: "Extends the Dialog component (`features = [\"adaptive\"]`) to display supplementary content anchored flush to the `Top`, `Right`, `Bottom`, or `Left` edge of the screen.",
        toc: [
            ("Overview", 0.0),
            ("Four-Side Edge Alignment", 420.0),
            ("Installation", 760.0),
            ("Usage", 1020.0),
            ("Accessibility", 1260.0),
        ],
        keywords: "sheet kitsheet slide-over side-panel top right bottom left adaptive",
        hero_code: "// Cargo.toml: makepad-kit = { ..., features = [\"adaptive\"] }\nuse mod.kit.*\n\nKitSheet{ side: mod.kit.KitSheetSide.Right, title: \"Edit profile\" }",
        usage_code: "self.ui.kit_sheet(cx, ids!(profile_sheet)).open_on_side(cx, KitSheetSide::Right);",
    },
    #[cfg(feature = "data")]
    PageMeta {
        id: PageId::Chart,
        slug: "chart",
        default_case_id: "data-chart/default",
        feature: Some("data"),
        section: TopSection::Components,
        sidebar_id: ids!(nav_chart),
        container_id: ids!(page_chart),
        title: "Chart",
        lead: "GPU-rendered `Bar`, `Line`, and gradient `Area` charts (`features = [\"data\"]`) using `mod.kit.palette.chart_1..5` with interactive hover crosshair readouts and clickable series legends.",
        toc: [
            ("Overview", 0.0),
            ("Chart Palette & Crosshair", 460.0),
            ("Installation", 800.0),
            ("Usage", 1060.0),
            ("Accessibility", 1300.0),
        ],
        keywords: "chart kitchart bar line area plot analytics legend crosshair data",
        hero_code: "// Cargo.toml: makepad-kit = { ..., features = [\"data\"] }\nuse mod.kit.*\n\nKitChart{ width: Fill }\nKitChartLine{ width: Fill }\nKitChartArea{ width: Fill }",
        usage_code: "self.ui.kit_chart(cx, ids!(analytics)).set_kind(cx, ChartKind::Area);",
    },
    #[cfg(feature = "rich-text")]
    PageMeta {
        id: PageId::Bubble,
        slug: "bubble",
        default_case_id: "bubble/default",
        feature: Some("rich-text"),
        section: TopSection::Components,
        sidebar_id: ids!(nav_bubble),
        container_id: ids!(page_bubble),
        title: "Bubble",
        lead: "Conversational `Assistant` and `User` speech bubble (`features = [\"rich-text\"]`) with directional alignment and interactive reaction counter pills.",
        toc: [
            ("Overview", 0.0),
            ("Alignment & Reactions", 420.0),
            ("Installation", 760.0),
            ("Usage", 1020.0),
            ("Accessibility", 1260.0),
        ],
        keywords: "bubble kitbubble chat speech reaction assistant user rich-text",
        hero_code: "// Cargo.toml: makepad-kit = { ..., features = [\"rich-text\"] }\nuse mod.kit.*\n\nKitBubbleUser{ text: \"Question\" }\nKitBubble{ text: \"Reply\" }",
        usage_code: "// `KitBubble` (assistant surface) and `KitBubbleUser` (primary accent)",
    },
    #[cfg(feature = "rich-text")]
    PageMeta {
        id: PageId::Marker,
        slug: "marker",
        default_case_id: "marker/default",
        feature: Some("rich-text"),
        section: TopSection::Components,
        sidebar_id: ids!(nav_marker),
        container_id: ids!(page_marker),
        title: "Marker",
        lead: "Inline conversation timeline divider and status checkpoint (`features = [\"rich-text\"]`) across `Default`, `Info`, `Success`, `Warning`, and `Destructive` tones.",
        toc: [
            ("Overview", 0.0),
            ("Timeline & Checkpoint Dividers", 420.0),
            ("Installation", 760.0),
            ("Usage", 1020.0),
            ("Accessibility", 1260.0),
        ],
        keywords: "marker kitmarker checkpoint timestamp divider status rich-text",
        hero_code: "// Cargo.toml: makepad-kit = { ..., features = [\"rich-text\"] }\nuse mod.kit.*\n\nKitMarker{ text: \"Today · 03:30 AM\" }\nKitMarkerSuccess{ text: \"All 66 Base components verified\" }",
        usage_code: "// Variants: `KitMarker`, `KitMarkerInfo`, `KitMarkerSuccess`, `KitMarkerWarning`, `KitMarkerDestructive`",
    },
    #[cfg(feature = "rich-text")]
    PageMeta {
        id: PageId::Message,
        slug: "message",
        default_case_id: "message/default",
        feature: Some("rich-text"),
        section: TopSection::Components,
        sidebar_id: ids!(nav_message),
        container_id: ids!(page_message),
        title: "Message",
        lead: "Complete conversational turn row (`features = [\"rich-text\"]`) combining avatar initials, author & timestamp metadata, message surface, and `Copy` / `Retry` actions.",
        toc: [
            ("Overview", 0.0),
            ("Complete Turn Chrome", 420.0),
            ("Installation", 760.0),
            ("Usage", 1020.0),
            ("Accessibility", 1260.0),
        ],
        keywords: "message kitmessage turn chat avatar copy retry rich-text",
        hero_code: "// Cargo.toml: makepad-kit = { ..., features = [\"rich-text\"] }\nuse mod.kit.*\n\nKitMessage{\n    author: \"Makepad Agent\"\n    timestamp: \"03:32 AM\"\n    text: \"Turn body.\"\n}",
        usage_code: "// Emits `KitMessageAction::Copied(String)` and `KitMessageAction::Retried`",
    },
    #[cfg(feature = "rich-text")]
    PageMeta {
        id: PageId::MessageScroller,
        slug: "message-scroller",
        default_case_id: "message-scroller/default",
        feature: Some("rich-text"),
        section: TopSection::Components,
        sidebar_id: ids!(nav_message_scroller),
        container_id: ids!(page_message_scroller),
        title: "Message Scroller",
        lead: "Streaming conversation scroll feed (`features = [\"rich-text\"]`) with stick-to-bottom auto-follow, scroll-up detach protection, history prepend, and `↓ Jump to latest` pill.",
        toc: [
            ("Overview", 0.0),
            ("Streaming Auto-Follow", 460.0),
            ("Installation", 800.0),
            ("Usage", 1060.0),
            ("Accessibility", 1300.0),
        ],
        keywords: "message scroller message-scroller kitmessagescroller stream stick-to-bottom chat rich-text",
        hero_code: "// Cargo.toml: makepad-kit = { ..., features = [\"rich-text\"] }\nuse mod.kit.*\n\nKitMessageScroller{ width: Fill }",
        usage_code: "if let Some(act) = self.ui.kit_message_scroller(cx, ids!(feed)).action(actions) {\n    let _ = act;\n}",
    },
    #[cfg(feature = "rich-text")]
    PageMeta {
        id: PageId::Trace,
        slug: "trace",
        default_case_id: "trace/default",
        feature: Some("rich-text"),
        section: TopSection::Components,
        sidebar_id: ids!(nav_trace),
        container_id: ids!(page_trace),
        title: "Trace",
        lead: "Expandable agent reasoning and tool-execution trace tree (`features = [\"rich-text\"]`) with vertical rail connectors, status indicators, and `ms` latency rollup.",
        toc: [
            ("Overview", 0.0),
            ("Reasoning & Latency Tree", 440.0),
            ("Installation", 780.0),
            ("Usage", 1040.0),
            ("Accessibility", 1280.0),
        ],
        keywords: "trace kittrace reasoning steps tool-calls latency timeline rich-text",
        hero_code: "// Cargo.toml: makepad-kit = { ..., features = [\"rich-text\"] }\nuse mod.kit.*\n\nKitTrace{ width: Fill }",
        usage_code: "if let Some(step_id) = self.ui.kit_trace(cx, ids!(trace)).toggled(actions) {\n    let _ = step_id;\n}",
    },
];
