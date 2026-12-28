//! Metadata shared by the live Gallery groups, event log and snippet inspector.
use makepad_kit::prelude::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StoryGroup {
    FoundationAndActions,
    LayoutAndContainers,
    InputsAndForms,
    OverlaysAndMenus,
}

impl StoryGroup {
    #[cfg(test)]
    pub const ALL: [Self; 4] = [
        Self::FoundationAndActions,
        Self::LayoutAndContainers,
        Self::InputsAndForms,
        Self::OverlaysAndMenus,
    ];

    pub const fn title(self) -> &'static str {
        match self {
            Self::FoundationAndActions => "Foundation & Actions",
            Self::LayoutAndContainers => "Layout & Containers",
            Self::InputsAndForms => "Inputs & Forms",
            Self::OverlaysAndMenus => "Overlays & Menus",
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub enum StoryKind {
    Button {
        variant: ButtonVariant,
        size: ButtonSize,
        enabled: bool,
    },
    IconButton {
        variant: IconButtonVariant,
        size: IconButtonSize,
        icon: &'static str,
        tipped: Option<&'static str>,
        enabled: bool,
    },
    Label {
        variant: LabelVariant,
        extra: &'static str,
    },
    Icon {
        size: IconSize,
        muted: bool,
        icon: Option<&'static str>,
        a11y_name: Option<&'static str>,
    },
    Divider {
        orientation: DividerOrientation,
        caption: &'static str,
    },
    TextInput {
        size: TextInputSize,
        placeholder: &'static str,
        value: &'static str,
        invalid: bool,
        read_only: bool,
        enabled: bool,
    },
    Field {
        placeholder: &'static str,
        value: &'static str,
        description: &'static str,
        error: &'static str,
        required: bool,
        enabled: bool,
    },
    CheckBox {
        state: CheckBoxState,
        controlled: bool,
        enabled: bool,
    },
    Switch {
        size: SwitchSize,
        checked: bool,
        label_before: bool,
        controlled: bool,
        enabled: bool,
    },
    Select {
        size: SelectSize,
        placeholder: &'static str,
        selected_id: &'static str,
        invalid: bool,
        enabled: bool,
    },
    Tooltip {
        text: &'static str,
        placement: TooltipPlacement,
    },
    Dialog {
        destructive: bool,
    },
}

pub struct Story {
    pub widget: Option<&'static [LiveId]>,
    pub group: StoryGroup,
    pub id: &'static str,
    pub label: &'static str,
    pub kind: StoryKind,
}

impl Story {
    const fn button(
        widget: &'static [LiveId],
        id: &'static str,
        label: &'static str,
        variant: ButtonVariant,
    ) -> Self {
        Self {
            widget: Some(widget),
            group: StoryGroup::FoundationAndActions,
            id,
            label,
            kind: StoryKind::Button {
                variant,
                size: ButtonSize::Default,
                enabled: true,
            },
        }
    }

    const fn button_sized(
        widget: &'static [LiveId],
        id: &'static str,
        label: &'static str,
        size: ButtonSize,
    ) -> Self {
        Self {
            widget: Some(widget),
            group: StoryGroup::FoundationAndActions,
            id,
            label,
            kind: StoryKind::Button {
                variant: ButtonVariant::Default,
                size,
                enabled: true,
            },
        }
    }

    const fn icon_button(
        widget: &'static [LiveId],
        id: &'static str,
        label: &'static str,
        variant: IconButtonVariant,
        icon: &'static str,
    ) -> Self {
        Self {
            widget: Some(widget),
            group: StoryGroup::FoundationAndActions,
            id,
            label,
            kind: StoryKind::IconButton {
                variant,
                size: IconButtonSize::Default,
                icon,
                tipped: None,
                enabled: true,
            },
        }
    }

    const fn icon_button_sized(
        widget: &'static [LiveId],
        id: &'static str,
        label: &'static str,
        size: IconButtonSize,
        icon: &'static str,
    ) -> Self {
        Self {
            widget: Some(widget),
            group: StoryGroup::FoundationAndActions,
            id,
            label,
            kind: StoryKind::IconButton {
                variant: IconButtonVariant::Default,
                size,
                icon,
                tipped: None,
                enabled: true,
            },
        }
    }

    #[cfg(test)]
    pub const fn enabled(&self) -> bool {
        match self.kind {
            StoryKind::Button { enabled, .. }
            | StoryKind::IconButton { enabled, .. }
            | StoryKind::TextInput { enabled, .. }
            | StoryKind::Field { enabled, .. }
            | StoryKind::CheckBox { enabled, .. }
            | StoryKind::Switch { enabled, .. }
            | StoryKind::Select { enabled, .. } => enabled,
            StoryKind::Label { .. }
            | StoryKind::Icon { .. }
            | StoryKind::Divider { .. }
            | StoryKind::Tooltip { .. }
            | StoryKind::Dialog { .. } => true,
        }
    }

    pub fn snippet(&self) -> String {
        match self.kind {
            StoryKind::Button {
                variant,
                size,
                enabled,
            } => {
                let template = match size {
                    ButtonSize::ExtraSmall => "KitButtonXs",
                    ButtonSize::Small => "KitButtonSm",
                    ButtonSize::Default => variant.template(),
                    ButtonSize::Large => "KitButtonLg",
                };
                let state = if enabled { "" } else { " enabled: false" };
                format!(r#"{}{{ text: "{}"{} }}"#, template, self.label, state)
            }
            StoryKind::IconButton {
                variant,
                size,
                icon,
                tipped,
                enabled,
            } => {
                let template = match size {
                    IconButtonSize::Default => variant.template(),
                    other => other.template(),
                };
                let state = if enabled { "" } else { " enabled: false" };
                let inner = format!(
                    r#"{}{{ a11y_name: "{}" draw_icon.svg: mod.kit.icons.{}{} }}"#,
                    template, self.label, icon, state
                );
                if let Some(tip) = tipped {
                    format!(r#"KitTooltip{{ text: "{tip}" {inner} }}"#)
                } else {
                    inner
                }
            }
            StoryKind::Label { variant, extra } => {
                let suffix = if extra.is_empty() {
                    String::new()
                } else {
                    format!(" {extra}")
                };
                format!(
                    r#"{}{{ text: "{}"{} }}"#,
                    variant.template(),
                    self.label,
                    suffix
                )
            }
            StoryKind::Icon {
                size,
                muted,
                icon,
                a11y_name,
            } => {
                let template = if muted {
                    "KitIconMuted"
                } else {
                    size.template()
                };
                let mut fields = Vec::new();
                if let Some(name) = a11y_name {
                    fields.push(format!(r#"a11y_name: "{name}""#));
                }
                if let Some(icon) = icon {
                    fields.push(format!("draw_icon.svg: mod.kit.icons.{icon}"));
                }
                if fields.is_empty() {
                    format!("{template}{{}}")
                } else {
                    format!("{template}{{ {} }}", fields.join(" "))
                }
            }
            StoryKind::Divider {
                orientation,
                caption,
            } => {
                let template = orientation.template();
                if caption.is_empty() {
                    format!("{template}{{}}")
                } else {
                    format!(r#"{template}{{ text: "{caption}" }}"#)
                }
            }
            StoryKind::TextInput {
                size,
                placeholder,
                value,
                invalid,
                read_only,
                enabled,
            } => {
                let template = size.template();
                let mut fields = vec![format!(r#"a11y_name: "{}""#, self.label)];
                if !placeholder.is_empty() {
                    fields.push(format!(r#"empty_text: "{placeholder}""#));
                }
                if !value.is_empty() {
                    fields.push(format!(r#"text: "{value}""#));
                }
                if invalid {
                    fields.push("invalid: true".to_owned());
                }
                if read_only {
                    fields.push("is_read_only: true".to_owned());
                }
                if !enabled {
                    fields.push("enabled: false".to_owned());
                }
                format!("{template}{{ {} }}", fields.join(" "))
            }
            StoryKind::Field {
                placeholder,
                value,
                description,
                error,
                required,
                enabled,
            } => {
                let mut fields = vec![format!(r#"label: "{}""#, self.label)];
                if !placeholder.is_empty() {
                    fields.push(format!(r#"placeholder: "{placeholder}""#));
                }
                if !value.is_empty() {
                    fields.push(format!(r#"text: "{value}""#));
                }
                if !description.is_empty() {
                    fields.push(format!(r#"description: "{description}""#));
                }
                if required {
                    fields.push("required: true".to_owned());
                }
                if !error.is_empty() {
                    fields.push(format!(r#"error: "{error}""#));
                }
                if !enabled {
                    fields.push("enabled: false".to_owned());
                }
                format!("KitField{{ {} }}", fields.join(" "))
            }
            StoryKind::CheckBox {
                state,
                controlled,
                enabled,
            } => {
                let mut fields = vec![format!(r#"text: "{}""#, self.label)];
                match state {
                    CheckBoxState::Unchecked => {}
                    CheckBoxState::Checked => fields.push("checked: true".to_owned()),
                    CheckBoxState::Mixed => fields.push("indeterminate: true".to_owned()),
                }
                if controlled {
                    fields.push("controlled: true".to_owned());
                }
                if !enabled {
                    fields.push("enabled: false".to_owned());
                }
                format!("{} {{ {} }}", CheckBoxMetrics::TEMPLATE, fields.join(" "))
            }
            StoryKind::Switch {
                size,
                checked,
                label_before,
                controlled,
                enabled,
            } => {
                let mut fields = vec![format!(r#"text: "{}""#, self.label)];
                if checked {
                    fields.push("checked: true".to_owned());
                }
                if label_before {
                    fields.push("label_before: true".to_owned());
                }
                if controlled {
                    fields.push("controlled: true".to_owned());
                }
                if !enabled {
                    fields.push("enabled: false".to_owned());
                }
                format!("{}{{ {} }}", size.template(), fields.join(" "))
            }
            StoryKind::Select {
                size,
                placeholder,
                selected_id,
                invalid,
                enabled,
            } => {
                let mut fields = vec![format!(r#"a11y_name: "{}""#, self.label)];
                if !placeholder.is_empty() {
                    fields.push(format!(r#"placeholder: "{placeholder}""#));
                }
                if !selected_id.is_empty() {
                    fields.push(format!(r#"selected_id: "{selected_id}""#));
                }
                if invalid {
                    fields.push("invalid: true".to_owned());
                }
                if !enabled {
                    fields.push("enabled: false".to_owned());
                }
                format!("{}{{ {} }}", size.template(), fields.join(" "))
            }
            StoryKind::Tooltip { text, placement } => {
                let side = match placement {
                    TooltipPlacement::Top => "Top",
                    TooltipPlacement::Bottom => "Bottom",
                    TooltipPlacement::Left => "Left",
                    TooltipPlacement::Right => "Right",
                };
                format!(
                    r#"{}{{ text: "{text}" placement: KitTooltipSide.{side} KitButtonOutline{{ text: "{}" }} }}"#,
                    TooltipMetrics::TEMPLATE,
                    self.label
                )
            }
            StoryKind::Dialog { destructive } => {
                let danger = if destructive {
                    " destructive: true"
                } else {
                    ""
                };
                format!(
                    r#"{}{{ title: "{}"{danger} }}"#,
                    DialogMetrics::TEMPLATE,
                    self.label
                )
            }
        }
    }
}

pub const STORIES: &[Story] = &[
    // K-004 Button (Foundation & Actions)
    Story::button(
        ids!(default_btn),
        "button/default",
        "Default",
        ButtonVariant::Default,
    ),
    Story::button(
        ids!(secondary_btn),
        "button/secondary",
        "Secondary",
        ButtonVariant::Secondary,
    ),
    Story::button(
        ids!(outline_btn),
        "button/outline",
        "Outline",
        ButtonVariant::Outline,
    ),
    Story::button(
        ids!(ghost_btn),
        "button/ghost",
        "Ghost",
        ButtonVariant::Ghost,
    ),
    Story::button(
        ids!(destructive_btn),
        "button/destructive",
        "Destructive",
        ButtonVariant::Destructive,
    ),
    Story::button(ids!(link_btn), "button/link", "Link", ButtonVariant::Link),
    Story::button_sized(
        ids!(xs_btn),
        "button/xs",
        "Extra Small",
        ButtonSize::ExtraSmall,
    ),
    Story::button_sized(ids!(sm_btn), "button/sm", "Small", ButtonSize::Small),
    Story::button_sized(ids!(md_btn), "button/md", "Medium", ButtonSize::Default),
    Story::button_sized(ids!(lg_btn), "button/lg", "Large", ButtonSize::Large),
    // Listen to disabled controls too, so an accidental activation fails UI checks.
    Story {
        widget: Some(ids!(disabled_btn)),
        group: StoryGroup::FoundationAndActions,
        id: "button/disabled",
        label: "Disabled",
        kind: StoryKind::Button {
            variant: ButtonVariant::Default,
            size: ButtonSize::Default,
            enabled: false,
        },
    },
    // K-005 IconButton (Foundation & Actions)
    Story::icon_button(
        ids!(icon_default_btn),
        "icon-button/default",
        "Create item",
        IconButtonVariant::Default,
        "plus",
    ),
    Story::icon_button(
        ids!(icon_secondary_btn),
        "icon-button/secondary",
        "Copy item",
        IconButtonVariant::Secondary,
        "copy",
    ),
    Story::icon_button(
        ids!(icon_outline_btn),
        "icon-button/outline",
        "Open settings",
        IconButtonVariant::Outline,
        "settings",
    ),
    Story::icon_button(
        ids!(icon_ghost_btn),
        "icon-button/ghost",
        "Close panel",
        IconButtonVariant::Ghost,
        "close",
    ),
    Story::icon_button(
        ids!(icon_destructive_btn),
        "icon-button/destructive",
        "Delete item",
        IconButtonVariant::Destructive,
        "trash",
    ),
    Story::icon_button_sized(
        ids!(icon_xs_btn),
        "icon-button/xs",
        "Add tag",
        IconButtonSize::ExtraSmall,
        "plus",
    ),
    Story::icon_button_sized(
        ids!(icon_sm_btn),
        "icon-button/sm",
        "Confirm edit",
        IconButtonSize::Small,
        "check",
    ),
    Story::icon_button_sized(
        ids!(icon_md_btn),
        "icon-button/md",
        "Next item",
        IconButtonSize::Default,
        "chevron_right",
    ),
    Story::icon_button_sized(
        ids!(icon_lg_btn),
        "icon-button/lg",
        "More info",
        IconButtonSize::Large,
        "info",
    ),
    Story {
        widget: Some(ids!(icon_tipped_btn)),
        group: StoryGroup::FoundationAndActions,
        id: "icon-button/tipped",
        label: "Search workspace",
        kind: StoryKind::IconButton {
            variant: IconButtonVariant::Outline,
            size: IconButtonSize::Default,
            icon: "search",
            tipped: Some("Shortcut: Cmd+K"),
            enabled: true,
        },
    },
    Story {
        widget: Some(ids!(icon_disabled_btn)),
        group: StoryGroup::FoundationAndActions,
        id: "icon-button/disabled",
        label: "Locked action",
        kind: StoryKind::IconButton {
            variant: IconButtonVariant::Default,
            size: IconButtonSize::Default,
            icon: "plus",
            tipped: None,
            enabled: false,
        },
    },
    // K-001 Label (Foundation & Actions)
    Story {
        widget: None,
        group: StoryGroup::FoundationAndActions,
        id: "label/default",
        label: "Email address",
        kind: StoryKind::Label {
            variant: LabelVariant::Default,
            extra: "",
        },
    },
    Story {
        widget: None,
        group: StoryGroup::FoundationAndActions,
        id: "label/muted",
        label: "Used for workspace alerts.",
        kind: StoryKind::Label {
            variant: LabelVariant::Muted,
            extra: "",
        },
    },
    Story {
        widget: None,
        group: StoryGroup::FoundationAndActions,
        id: "label/caption",
        label: "Updated 2m ago",
        kind: StoryKind::Label {
            variant: LabelVariant::Caption,
            extra: "",
        },
    },
    Story {
        widget: None,
        group: StoryGroup::FoundationAndActions,
        id: "label/title",
        label: "Notifications",
        kind: StoryKind::Label {
            variant: LabelVariant::Title,
            extra: "",
        },
    },
    Story {
        widget: None,
        group: StoryGroup::FoundationAndActions,
        id: "label/baseline",
        label: "中文排版基线一致",
        kind: StoryKind::Label {
            variant: LabelVariant::Default,
            extra: "",
        },
    },
    Story {
        widget: None,
        group: StoryGroup::FoundationAndActions,
        id: "label/ellipsis",
        label: "中文长标题在受限宽度容器内单行省略但无障碍语义树仍保留完整原文说明",
        kind: StoryKind::Label {
            variant: LabelVariant::Default,
            extra: "width: 210 max_lines: 1 text_overflow: TextOverflow.Ellipsis",
        },
    },
    // K-002 Icon (Foundation & Actions)
    Story {
        widget: None,
        group: StoryGroup::FoundationAndActions,
        id: "icon/default",
        label: "Decorative search icon",
        kind: StoryKind::Icon {
            size: IconSize::Default,
            muted: false,
            icon: Some("search"),
            a11y_name: None,
        },
    },
    Story {
        widget: None,
        group: StoryGroup::FoundationAndActions,
        id: "icon/muted",
        label: "Muted settings icon",
        kind: StoryKind::Icon {
            size: IconSize::Default,
            muted: true,
            icon: Some("settings"),
            a11y_name: None,
        },
    },
    Story {
        widget: None,
        group: StoryGroup::FoundationAndActions,
        id: "icon/xs",
        label: "12px icon",
        kind: StoryKind::Icon {
            size: IconSize::ExtraSmall,
            muted: false,
            icon: Some("search"),
            a11y_name: None,
        },
    },
    Story {
        widget: None,
        group: StoryGroup::FoundationAndActions,
        id: "icon/sm",
        label: "14px icon",
        kind: StoryKind::Icon {
            size: IconSize::Small,
            muted: false,
            icon: Some("search"),
            a11y_name: None,
        },
    },
    Story {
        widget: None,
        group: StoryGroup::FoundationAndActions,
        id: "icon/lg",
        label: "20px icon",
        kind: StoryKind::Icon {
            size: IconSize::Large,
            muted: false,
            icon: Some("search"),
            a11y_name: None,
        },
    },
    Story {
        widget: None,
        group: StoryGroup::FoundationAndActions,
        id: "icon/named",
        label: "Sync complete",
        kind: StoryKind::Icon {
            size: IconSize::Default,
            muted: false,
            icon: Some("check"),
            a11y_name: Some("Sync complete"),
        },
    },
    Story {
        widget: None,
        group: StoryGroup::FoundationAndActions,
        id: "icon/missing",
        label: "Missing glyph",
        kind: StoryKind::Icon {
            size: IconSize::Large,
            muted: false,
            icon: None,
            a11y_name: Some("Missing glyph"),
        },
    },
    // K-003 Divider (Layout & Containers)
    Story {
        widget: None,
        group: StoryGroup::LayoutAndContainers,
        id: "divider/default",
        label: "Horizontal separator",
        kind: StoryKind::Divider {
            orientation: DividerOrientation::Horizontal,
            caption: "",
        },
    },
    Story {
        widget: None,
        group: StoryGroup::LayoutAndContainers,
        id: "divider/labelled",
        label: "Labelled separator",
        kind: StoryKind::Divider {
            orientation: DividerOrientation::Horizontal,
            caption: "OR · 或",
        },
    },
    Story {
        widget: None,
        group: StoryGroup::LayoutAndContainers,
        id: "divider/vertical",
        label: "Vertical separator",
        kind: StoryKind::Divider {
            orientation: DividerOrientation::Vertical,
            caption: "",
        },
    },
    // K-006 TextInput (Inputs & Forms)
    Story {
        widget: Some(ids!(input_default)),
        group: StoryGroup::InputsAndForms,
        id: "text-input/default",
        label: "Primary email",
        kind: StoryKind::TextInput {
            size: TextInputSize::Default,
            placeholder: "name@example.com",
            value: "",
            invalid: false,
            read_only: false,
            enabled: true,
        },
    },
    Story {
        widget: Some(ids!(input_sm)),
        group: StoryGroup::InputsAndForms,
        id: "text-input/sm",
        label: "Filter tokens",
        kind: StoryKind::TextInput {
            size: TextInputSize::Small,
            placeholder: "Filter tokens...",
            value: "",
            invalid: false,
            read_only: false,
            enabled: true,
        },
    },
    Story {
        widget: Some(ids!(input_lg)),
        group: StoryGroup::InputsAndForms,
        id: "text-input/lg",
        label: "Project title",
        kind: StoryKind::TextInput {
            size: TextInputSize::Large,
            placeholder: "Project title",
            value: "",
            invalid: false,
            read_only: false,
            enabled: true,
        },
    },
    Story {
        widget: Some(ids!(input_invalid)),
        group: StoryGroup::InputsAndForms,
        id: "text-input/invalid",
        label: "Invalid address",
        kind: StoryKind::TextInput {
            size: TextInputSize::Default,
            placeholder: "",
            value: "bad..address",
            invalid: true,
            read_only: false,
            enabled: true,
        },
    },
    Story {
        widget: Some(ids!(input_readonly)),
        group: StoryGroup::InputsAndForms,
        id: "text-input/read-only",
        label: "API key",
        kind: StoryKind::TextInput {
            size: TextInputSize::Default,
            placeholder: "",
            value: "pk_live_01J9KIT",
            invalid: false,
            read_only: true,
            enabled: true,
        },
    },
    Story {
        widget: Some(ids!(input_disabled)),
        group: StoryGroup::InputsAndForms,
        id: "text-input/disabled",
        label: "Archived email",
        kind: StoryKind::TextInput {
            size: TextInputSize::Default,
            placeholder: "",
            value: "readonly@acme.dev",
            invalid: false,
            read_only: false,
            enabled: false,
        },
    },
    // K-009 Field (Inputs & Forms)
    Story {
        widget: Some(ids!(field_default)),
        group: StoryGroup::InputsAndForms,
        id: "field/default",
        label: "Display name",
        kind: StoryKind::Field {
            placeholder: "Ada Lovelace",
            value: "",
            description: "Shown on commits and workspace activity.",
            error: "",
            required: false,
            enabled: true,
        },
    },
    Story {
        widget: Some(ids!(field_required)),
        group: StoryGroup::InputsAndForms,
        id: "field/required",
        label: "Workspace slug",
        kind: StoryKind::Field {
            placeholder: "acme-design",
            value: "",
            description: "Spaces normalize to hyphens while keeping selection and undo.",
            error: "",
            required: true,
            enabled: true,
        },
    },
    Story {
        widget: Some(ids!(field_error)),
        group: StoryGroup::InputsAndForms,
        id: "field/error",
        label: "Webhook endpoint",
        kind: StoryKind::Field {
            placeholder: "https://hooks.acme.dev",
            value: "http://internal",
            description: "",
            error: "必须使用 HTTPS 协议并提供公网域名，长错误文案向下换行而不挤压 32px 输入框。",
            required: true,
            enabled: true,
        },
    },
    Story {
        widget: Some(ids!(field_disabled)),
        group: StoryGroup::InputsAndForms,
        id: "field/disabled",
        label: "Organization ID",
        kind: StoryKind::Field {
            placeholder: "",
            value: "org_01J9MAKEPAD",
            description: "Managed by your enterprise identity provider.",
            error: "",
            required: false,
            enabled: false,
        },
    },
    // K-007 CheckBox (Inputs & Forms)
    Story {
        widget: Some(ids!(cb_default)),
        group: StoryGroup::InputsAndForms,
        id: "check-box/default",
        label: "Accept terms and conditions",
        kind: StoryKind::CheckBox {
            state: CheckBoxState::Unchecked,
            controlled: false,
            enabled: true,
        },
    },
    Story {
        widget: Some(ids!(cb_checked)),
        group: StoryGroup::InputsAndForms,
        id: "check-box/checked",
        label: "Send release digest",
        kind: StoryKind::CheckBox {
            state: CheckBoxState::Checked,
            controlled: false,
            enabled: true,
        },
    },
    Story {
        widget: Some(ids!(cb_mixed)),
        group: StoryGroup::InputsAndForms,
        id: "check-box/mixed",
        label: "Select all workspace scopes",
        kind: StoryKind::CheckBox {
            state: CheckBoxState::Mixed,
            controlled: false,
            enabled: true,
        },
    },
    Story {
        widget: Some(ids!(cb_controlled)),
        group: StoryGroup::InputsAndForms,
        id: "check-box/controlled",
        label: "Locked audit retention",
        kind: StoryKind::CheckBox {
            state: CheckBoxState::Checked,
            controlled: true,
            enabled: true,
        },
    },
    Story {
        widget: Some(ids!(cb_disabled)),
        group: StoryGroup::InputsAndForms,
        id: "check-box/disabled",
        label: "Enterprise compliance",
        kind: StoryKind::CheckBox {
            state: CheckBoxState::Checked,
            controlled: false,
            enabled: false,
        },
    },
    // K-008 Switch (Inputs & Forms)
    Story {
        widget: Some(ids!(sw_default)),
        group: StoryGroup::InputsAndForms,
        id: "switch/default",
        label: "Airplane mode",
        kind: StoryKind::Switch {
            size: SwitchSize::Default,
            checked: false,
            label_before: false,
            controlled: false,
            enabled: true,
        },
    },
    Story {
        widget: Some(ids!(sw_checked)),
        group: StoryGroup::InputsAndForms,
        id: "switch/checked",
        label: "Automatic backups",
        kind: StoryKind::Switch {
            size: SwitchSize::Default,
            checked: true,
            label_before: true,
            controlled: false,
            enabled: true,
        },
    },
    Story {
        widget: Some(ids!(sw_sm)),
        group: StoryGroup::InputsAndForms,
        id: "switch/sm",
        label: "Compact telemetry",
        kind: StoryKind::Switch {
            size: SwitchSize::Small,
            checked: true,
            label_before: false,
            controlled: false,
            enabled: true,
        },
    },
    Story {
        widget: Some(ids!(sw_controlled)),
        group: StoryGroup::InputsAndForms,
        id: "switch/controlled",
        label: "Hardware 2FA required",
        kind: StoryKind::Switch {
            size: SwitchSize::Default,
            checked: false,
            label_before: false,
            controlled: true,
            enabled: true,
        },
    },
    Story {
        widget: Some(ids!(sw_disabled)),
        group: StoryGroup::InputsAndForms,
        id: "switch/disabled",
        label: "Enforced SSO",
        kind: StoryKind::Switch {
            size: SwitchSize::Default,
            checked: true,
            label_before: false,
            controlled: false,
            enabled: false,
        },
    },
    // K-010 Select (Inputs & Forms)
    Story {
        widget: Some(ids!(select_default)),
        group: StoryGroup::InputsAndForms,
        id: "select/default",
        label: "Deployment region",
        kind: StoryKind::Select {
            size: SelectSize::Default,
            placeholder: "Select region",
            selected_id: "us-east",
            invalid: false,
            enabled: true,
        },
    },
    Story {
        widget: Some(ids!(select_reorder_btn)),
        group: StoryGroup::InputsAndForms,
        id: "select/reorder",
        label: "Reorder regions",
        kind: StoryKind::Button {
            variant: ButtonVariant::Outline,
            size: ButtonSize::Small,
            enabled: true,
        },
    },
    Story {
        widget: Some(ids!(select_sm)),
        group: StoryGroup::InputsAndForms,
        id: "select/sm",
        label: "Release channel",
        kind: StoryKind::Select {
            size: SelectSize::Small,
            placeholder: "Select channel",
            selected_id: "stable",
            invalid: false,
            enabled: true,
        },
    },
    Story {
        widget: Some(ids!(select_invalid)),
        group: StoryGroup::InputsAndForms,
        id: "select/invalid",
        label: "Missing runtime",
        kind: StoryKind::Select {
            size: SelectSize::Default,
            placeholder: "Choose runtime...",
            selected_id: "",
            invalid: true,
            enabled: true,
        },
    },
    Story {
        widget: Some(ids!(select_disabled)),
        group: StoryGroup::InputsAndForms,
        id: "select/disabled",
        label: "Locked tier",
        kind: StoryKind::Select {
            size: SelectSize::Default,
            placeholder: "Enterprise",
            selected_id: "enterprise",
            invalid: false,
            enabled: false,
        },
    },
    // K-011 Tooltip (Overlays & Menus)
    Story {
        widget: Some(ids!(tooltip_default_btn)),
        group: StoryGroup::OverlaysAndMenus,
        id: "tooltip/default",
        label: "Hover or focus",
        kind: StoryKind::Tooltip {
            text: "Revealed on hover or keyboard focus",
            placement: TooltipPlacement::Top,
        },
    },
    Story {
        widget: Some(ids!(tooltip_bottom_btn)),
        group: StoryGroup::OverlaysAndMenus,
        id: "tooltip/bottom",
        label: "Bottom flip",
        kind: StoryKind::Tooltip {
            text: "Flips upward near viewport bottom",
            placement: TooltipPlacement::Bottom,
        },
    },
    Story {
        widget: Some(ids!(tooltip_side_btn)),
        group: StoryGroup::OverlaysAndMenus,
        id: "tooltip/side",
        label: "Right edge",
        kind: StoryKind::Tooltip {
            text: "Clamps inboard near window edge",
            placement: TooltipPlacement::Right,
        },
    },
    // K-012 Dialog (Overlays & Menus)
    Story {
        widget: Some(ids!(dialog_open_btn)),
        group: StoryGroup::OverlaysAndMenus,
        id: "dialog/default",
        label: "Open rollout dialog",
        kind: StoryKind::Dialog { destructive: false },
    },
    Story {
        widget: Some(ids!(dialog_danger_btn)),
        group: StoryGroup::OverlaysAndMenus,
        id: "dialog/destructive",
        label: "Delete environment",
        kind: StoryKind::Dialog { destructive: true },
    },
];

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn unique_story_ids_and_complete_variant_coverage() {
        let mut ids = HashSet::new();
        let mut widgets = HashSet::new();
        for story in STORIES {
            assert!(ids.insert(story.id), "duplicate story id: {}", story.id);
            assert!(story.id.contains('/'), "invalid story id: {}", story.id);
            if let Some(widget) = story.widget {
                assert!(
                    widgets.insert(widget),
                    "duplicate widget binding: {}",
                    story.id
                );
            }
            assert_eq!(
                story.snippet().contains("enabled: false"),
                !story.enabled(),
                "disabled snippet mismatch for {}",
                story.id
            );
        }
        for prefix in [
            "label",
            "icon",
            "divider",
            "button",
            "icon-button",
            "text-input",
            "field",
            "check-box",
            "switch",
            "select",
            "tooltip",
            "dialog",
        ] {
            let default_id = format!("{prefix}/default");
            assert!(
                ids.contains(default_id.as_str()),
                "missing default story {default_id}"
            );
            let boundary_count = STORIES
                .iter()
                .filter(|s| s.id.starts_with(&format!("{prefix}/")) && s.id != default_id.as_str())
                .count();
            assert!(
                boundary_count >= 1,
                "component {prefix} must define at least one boundary story alongside {default_id}"
            );
        }
        for group in StoryGroup::ALL {
            assert!(STORIES.iter().any(|s| s.group == group));
        }
        for v in ButtonVariant::ALL {
            assert!(STORIES.iter().any(|s| matches!(
                s.kind,
                StoryKind::Button { variant, .. } if variant == v
            )));
        }
        for sz in ButtonSize::ALL {
            assert!(STORIES.iter().any(|s| matches!(
                s.kind,
                StoryKind::Button { size, .. } if size == sz
            )));
        }
        for v in IconButtonVariant::ALL {
            assert!(STORIES.iter().any(|s| matches!(
                s.kind,
                StoryKind::IconButton { variant, .. } if variant == v
            )));
        }
        for sz in IconButtonSize::ALL {
            assert!(STORIES.iter().any(|s| matches!(
                s.kind,
                StoryKind::IconButton { size, .. } if size == sz
            )));
        }
        for v in LabelVariant::ALL {
            assert!(STORIES.iter().any(|s| matches!(
                s.kind,
                StoryKind::Label { variant, .. } if variant == v
            )));
        }
        for sz in IconSize::ALL {
            assert!(STORIES.iter().any(|s| matches!(
                s.kind,
                StoryKind::Icon { size, muted: false, .. } if size == sz
            )));
        }
        for o in DividerOrientation::ALL {
            assert!(STORIES.iter().any(|s| matches!(
                s.kind,
                StoryKind::Divider { orientation, .. } if orientation == o
            )));
        }
        for sz in TextInputSize::ALL {
            assert!(STORIES.iter().any(|s| matches!(
                s.kind,
                StoryKind::TextInput { size, .. } if size == sz
            )));
        }
        assert!(STORIES
            .iter()
            .any(|s| matches!(s.kind, StoryKind::Field { required: true, .. })));
        for st in CheckBoxState::ALL {
            assert!(STORIES.iter().any(|s| matches!(
                s.kind,
                StoryKind::CheckBox { state, .. } if state == st
            )));
        }
        for sz in SwitchSize::ALL {
            assert!(STORIES.iter().any(|s| matches!(
                s.kind,
                StoryKind::Switch { size, .. } if size == sz
            )));
        }
        for sz in SelectSize::ALL {
            assert!(STORIES.iter().any(|s| matches!(
                s.kind,
                StoryKind::Select { size, .. } if size == sz
            )));
        }
        assert!(STORIES
            .iter()
            .any(|s| matches!(s.kind, StoryKind::Dialog { destructive: true })));
    }
}
