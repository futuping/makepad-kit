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
    Button,
    Checkbox,
    Dialog,
    Divider,
    Field,
    Icon,
    IconButton,
    Input,
    Label,
    Select,
    Switch,
    Tooltip,
}

pub struct PageMeta {
    pub id: PageId,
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
    pub const ALL: [Self; 15] = [
        Self::Introduction,
        Self::Installation,
        Self::WorkspaceSettings,
        Self::Button,
        Self::Checkbox,
        Self::Dialog,
        Self::Divider,
        Self::Field,
        Self::Icon,
        Self::IconButton,
        Self::Input,
        Self::Label,
        Self::Select,
        Self::Switch,
        Self::Tooltip,
    ];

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

pub const PAGES: [PageMeta; 15] = [
    PageMeta {
        id: PageId::Introduction,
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
    PageMeta {
        id: PageId::Button,
        section: TopSection::Components,
        sidebar_id: ids!(nav_button),
        container_id: ids!(page_button),
        title: "Button",
        lead: "Displays a button or a component that looks like a button.",
        toc: [
            ("Overview", 0.0),
            ("Installation", 360.0),
            ("Variants", 640.0),
            ("Size", 1040.0),
            ("Disabled", 1420.0),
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
    PageMeta {
        id: PageId::Checkbox,
        section: TopSection::Components,
        sidebar_id: ids!(nav_checkbox),
        container_id: ids!(page_checkbox),
        title: "Checkbox",
        lead: "A control that allows the user to toggle between checked, unchecked and indeterminate states.",
        toc: [
            ("Overview", 0.0),
            ("Installation", 360.0),
            ("Indeterminate", 640.0),
            ("Controlled", 1000.0),
            ("Disabled", 1340.0),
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
    PageMeta {
        id: PageId::Dialog,
        section: TopSection::Components,
        sidebar_id: ids!(nav_dialog),
        container_id: ids!(page_dialog),
        title: "Dialog",
        lead: "A modal window overlaid on the primary window, trapping keyboard focus and blocking background interaction.",
        toc: [
            ("Overview", 0.0),
            ("Installation", 360.0),
            ("Nested Select & Escape", 640.0),
            ("Destructive Action", 1020.0),
            ("Focus Restoration", 1340.0),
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
        section: TopSection::Components,
        sidebar_id: ids!(nav_divider),
        container_id: ids!(page_divider),
        title: "Divider",
        lead: "Visually or semantically separates content with device-pixel-snapped 1px hairlines.",
        toc: [
            ("Overview", 0.0),
            ("Installation", 360.0),
            ("With Label", 640.0),
            ("Vertical", 980.0),
            ("Subpixel Snapping", 1260.0),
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
    PageMeta {
        id: PageId::Field,
        section: TopSection::Components,
        sidebar_id: ids!(nav_field),
        container_id: ids!(page_field),
        title: "Field",
        lead: "Combines an accessible label, required indicator, text input, helper copy and wrapping validation message.",
        toc: [
            ("Overview", 0.0),
            ("Installation", 360.0),
            ("Required & Controlled", 640.0),
            ("Validation Error", 1020.0),
            ("Disabled", 1360.0),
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
    PageMeta {
        id: PageId::Icon,
        section: TopSection::Components,
        sidebar_id: ids!(nav_icon),
        container_id: ids!(page_icon),
        title: "Icon",
        lead: "24×24 Lucide stroke icons that hide when decorative, expose Role::Image when named, and render a fallback slot when missing.",
        toc: [
            ("Overview", 0.0),
            ("Installation", 360.0),
            ("Sizes & Muted", 640.0),
            ("Accessible Name", 980.0),
            ("Missing SVG Fallback", 1280.0),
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
        section: TopSection::Components,
        sidebar_id: ids!(nav_icon_button),
        container_id: ids!(page_icon_button),
        title: "Icon Button",
        lead: "Square icon-only action triggers across five surface variants and four sizes with non-overwriting tooltips.",
        toc: [
            ("Overview", 0.0),
            ("Installation", 360.0),
            ("Surface Variants", 640.0),
            ("Sizes", 1000.0),
            ("With Tooltip", 1340.0),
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
    PageMeta {
        id: PageId::Input,
        section: TopSection::Components,
        sidebar_id: ids!(nav_input),
        container_id: ids!(page_input),
        title: "Input",
        lead: "Displays a form text input field with IME-safe Enter handling and selection/undo-preserving external updates.",
        toc: [
            ("Overview", 0.0),
            ("Installation", 360.0),
            ("Size", 640.0),
            ("Invalid", 1020.0),
            ("Read-only & Disabled", 1360.0),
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
    PageMeta {
        id: PageId::Label,
        section: TopSection::Components,
        sidebar_id: ids!(nav_label),
        container_id: ids!(page_label),
        title: "Label",
        lead: "Renders accessible Geist typography presets sharing a consistent baseline across Latin, CJK fallback and empty text.",
        toc: [
            ("Overview", 0.0),
            ("Installation", 360.0),
            ("Typography Scale", 640.0),
            ("Cross-Script Baseline", 1000.0),
            ("Single-Line Ellipsis", 1320.0),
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
    PageMeta {
        id: PageId::Select,
        section: TopSection::Components,
        sidebar_id: ids!(nav_select),
        container_id: ids!(page_select),
        title: "Select",
        lead: "Displays a popup list of options keyed by stable string IDs with disabled-option guards and viewport scrolling.",
        toc: [
            ("Overview", 0.0),
            ("Installation", 360.0),
            ("Stable ID & Reorder", 640.0),
            ("Compact & Disabled Items", 1020.0),
            ("Invalid & Disabled", 1360.0),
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
        section: TopSection::Components,
        sidebar_id: ids!(nav_switch),
        container_id: ids!(page_switch),
        title: "Switch",
        lead: "A pill control that allows the user to toggle between checked and not checked via click, drag, Space or Enter.",
        toc: [
            ("Overview", 0.0),
            ("Installation", 360.0),
            ("Size & Label Alignment", 640.0),
            ("Controlled Gate", 1000.0),
            ("Disabled", 1340.0),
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
    PageMeta {
        id: PageId::Tooltip,
        section: TopSection::Components,
        sidebar_id: ids!(nav_tooltip),
        container_id: ids!(page_tooltip),
        title: "Tooltip",
        lead: "A popup bubble that displays information related to an element on keyboard focus or pointer hover.",
        toc: [
            ("Overview", 0.0),
            ("Installation", 360.0),
            ("Side Placements", 640.0),
            ("Edge Flipping", 980.0),
            ("Accessible Description", 1280.0),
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
];
