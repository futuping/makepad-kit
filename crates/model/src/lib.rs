//! Stable, GUI-independent values used by Makepad Kit and its consumers.
//! Hover, key focus, pointer capture and activation belong to Makepad.
#![forbid(unsafe_code)]

/// Typography presets for `KitLabel`, aligned with shadcn/ui Base.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LabelVariant {
    #[default]
    Default,
    Muted,
    Caption,
    Title,
}

/// Logical typography metrics before Makepad's 0.75 pt/px conversion.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LabelMetrics {
    pub font_px: f32,
    pub weight: u16,
}

impl LabelVariant {
    pub const ALL: [Self; 4] = [Self::Default, Self::Muted, Self::Caption, Self::Title];

    pub const fn template(self) -> &'static str {
        match self {
            Self::Default => "KitLabel",
            Self::Muted => "KitLabelMuted",
            Self::Caption => "KitLabelCaption",
            Self::Title => "KitLabelTitle",
        }
    }

    pub const fn metrics(self) -> LabelMetrics {
        let (font_px, weight) = match self {
            Self::Default => (14.0, 500),
            Self::Muted => (14.0, 400),
            Self::Caption => (12.0, 400),
            Self::Title => (16.0, 600),
        };
        LabelMetrics { font_px, weight }
    }
}

/// Square logical pixel presets for `KitIcon`, matching Lucide / shadcn scales.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum IconSize {
    ExtraSmall,
    Small,
    #[default]
    Default,
    Large,
}

impl IconSize {
    pub const ALL: [Self; 4] = [Self::ExtraSmall, Self::Small, Self::Default, Self::Large];

    pub const fn template(self) -> &'static str {
        match self {
            Self::ExtraSmall => "KitIconXs",
            Self::Small => "KitIconSm",
            Self::Default => "KitIcon",
            Self::Large => "KitIconLg",
        }
    }

    pub const fn px(self) -> u8 {
        match self {
            Self::ExtraSmall => 12,
            Self::Small => 14,
            Self::Default => 16,
            Self::Large => 20,
        }
    }
}

/// Orientation presets for `KitDivider` (`1px` logical hairline).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DividerOrientation {
    #[default]
    Horizontal,
    Vertical,
}

impl DividerOrientation {
    pub const THICKNESS_PX: u8 = 1;
    pub const ALL: [Self; 2] = [Self::Horizontal, Self::Vertical];

    pub const fn template(self) -> &'static str {
        match self {
            Self::Horizontal => "KitDivider",
            Self::Vertical => "KitDividerVertical",
        }
    }
}

/// The six text button recipes, in gallery order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ButtonVariant {
    #[default]
    Default,
    Secondary,
    Outline,
    Ghost,
    Destructive,
    Link,
}

impl ButtonVariant {
    pub const ALL: [Self; 6] = [
        Self::Default,
        Self::Secondary,
        Self::Outline,
        Self::Ghost,
        Self::Destructive,
        Self::Link,
    ];

    /// The public script template name, also used in snippets.
    pub const fn template(self) -> &'static str {
        match self {
            Self::Default => "KitButton",
            Self::Secondary => "KitButtonSecondary",
            Self::Outline => "KitButtonOutline",
            Self::Ghost => "KitButtonGhost",
            Self::Destructive => "KitButtonDestructive",
            Self::Link => "KitButtonLink",
        }
    }
}

/// CSS box dimensions in logical pixels, including the 1px border on both sides.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ButtonMetrics {
    pub height: u8,
    pub radius: u8,
    pub padding_x: u8,
    pub font_px: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum ButtonSize {
    ExtraSmall,
    Small,
    #[default]
    Default,
    Large,
}

impl ButtonSize {
    pub const ALL: [Self; 4] = [Self::ExtraSmall, Self::Small, Self::Default, Self::Large];

    pub const fn metrics(self) -> ButtonMetrics {
        let (height, radius, padding_x, font_px) = match self {
            Self::ExtraSmall => (24, 8, 8, 12.0),
            Self::Small => (28, 8, 10, 12.8),
            Self::Default => (32, 10, 10, 14.0),
            Self::Large => (36, 10, 10, 14.0),
        };
        ButtonMetrics {
            height,
            radius,
            padding_x,
            font_px,
        }
    }
}

/// Surface recipes for square icon-only buttons (`size="icon*"` in shadcn/ui Base).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum IconButtonVariant {
    #[default]
    Default,
    Secondary,
    Outline,
    Ghost,
    Destructive,
}

impl IconButtonVariant {
    pub const ALL: [Self; 5] = [
        Self::Default,
        Self::Secondary,
        Self::Outline,
        Self::Ghost,
        Self::Destructive,
    ];

    pub const fn template(self) -> &'static str {
        match self {
            Self::Default => "KitIconButton",
            Self::Secondary => "KitIconButtonSecondary",
            Self::Outline => "KitIconButtonOutline",
            Self::Ghost => "KitIconButtonGhost",
            Self::Destructive => "KitIconButtonDestructive",
        }
    }
}

/// Square CSS border-box dimensions and inner icon side in logical pixels.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct IconButtonMetrics {
    pub side: u8,
    pub radius: u8,
    pub icon_px: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum IconButtonSize {
    ExtraSmall,
    Small,
    #[default]
    Default,
    Large,
}

impl IconButtonSize {
    pub const ALL: [Self; 4] = [Self::ExtraSmall, Self::Small, Self::Default, Self::Large];

    pub const fn template(self) -> &'static str {
        match self {
            Self::ExtraSmall => "KitIconButtonXs",
            Self::Small => "KitIconButtonSm",
            Self::Default => "KitIconButton",
            Self::Large => "KitIconButtonLg",
        }
    }

    pub const fn metrics(self) -> IconButtonMetrics {
        let (side, radius, icon_px) = match self {
            Self::ExtraSmall => (24, 8, 12),
            Self::Small => (28, 8, 16),
            Self::Default => (32, 10, 16),
            Self::Large => (36, 10, 16),
        };
        IconButtonMetrics {
            side,
            radius,
            icon_px,
        }
    }
}

/// Single-line CSS border-box dimensions for `KitTextInput`, aligned with shadcn/ui Base Input.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TextInputMetrics {
    pub height: u8,
    pub radius: u8,
    pub padding_x: u8,
    pub font_px: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum TextInputSize {
    Small,
    #[default]
    Default,
    Large,
}

impl TextInputSize {
    pub const ALL: [Self; 3] = [Self::Small, Self::Default, Self::Large];

    pub const fn template(self) -> &'static str {
        match self {
            Self::Small => "KitTextInputSm",
            Self::Default => "KitTextInput",
            Self::Large => "KitTextInputLg",
        }
    }

    pub const fn metrics(self) -> TextInputMetrics {
        let (height, radius, padding_x, font_px) = match self {
            Self::Small => (28, 8, 10, 12.8),
            Self::Default => (32, 10, 10, 14.0),
            Self::Large => (36, 10, 10, 14.0),
        };
        TextInputMetrics {
            height,
            radius,
            padding_x,
            font_px,
        }
    }
}

/// Vertical stack spacing for `KitField` (`FieldLabel` + control + `FieldDescription` + `FieldError`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FieldMetrics {
    pub spacing_px: u8,
    pub label_gap_px: u8,
    pub helper_font_px: u8,
}

impl FieldMetrics {
    pub const TEMPLATE: &'static str = "KitField";
    pub const DEFAULT: Self = Self {
        spacing_px: 6,
        label_gap_px: 4,
        helper_font_px: 14,
    };
}

/// Tri-state value for `KitCheckBox` (`Off`, `On`, and `Mixed` / indeterminate).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum CheckBoxState {
    #[default]
    Unchecked,
    Checked,
    Mixed,
}

impl CheckBoxState {
    pub const ALL: [Self; 3] = [Self::Unchecked, Self::Checked, Self::Mixed];

    pub const fn from_bool(checked: bool) -> Self {
        if checked {
            Self::Checked
        } else {
            Self::Unchecked
        }
    }

    pub const fn is_checked(self) -> bool {
        matches!(self, Self::Checked)
    }

    pub const fn is_mixed(self) -> bool {
        matches!(self, Self::Mixed)
    }

    /// WAI-ARIA tri-state checkbox transition on user toggle:
    /// `Unchecked -> true`, `Mixed -> true`, `Checked -> false`.
    pub const fn next_bool(self) -> bool {
        match self {
            Self::Unchecked | Self::Mixed => true,
            Self::Checked => false,
        }
    }
}

/// CSS box dimensions for `KitCheckBox`, aligned with shadcn/ui Base Checkbox (`16×16`, `r=4`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CheckBoxMetrics {
    pub box_px: u8,
    pub indicator_px: u8,
    pub radius_px: u8,
    pub label_gap_px: u8,
    pub font_px: f32,
}

impl CheckBoxMetrics {
    pub const TEMPLATE: &'static str = "KitCheckBox";
    pub const DEFAULT: Self = Self {
        box_px: 16,
        indicator_px: 14,
        radius_px: 4,
        label_gap_px: 8,
        font_px: 14.0,
    };
}

/// Pill track and circular thumb dimensions for `KitSwitch`, aligned with shadcn/ui Base Switch.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SwitchMetrics {
    pub track_width: u8,
    pub track_height: u8,
    pub thumb_px: u8,
    pub inset_px: u8,
    pub label_gap_px: u8,
    pub font_px: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum SwitchSize {
    Small,
    #[default]
    Default,
}

impl SwitchSize {
    pub const ALL: [Self; 2] = [Self::Small, Self::Default];

    pub const fn template(self) -> &'static str {
        match self {
            Self::Small => "KitSwitchSm",
            Self::Default => "KitSwitch",
        }
    }

    pub const fn metrics(self) -> SwitchMetrics {
        let (track_width, track_height, thumb_px) = match self {
            Self::Small => (24, 14, 12),
            Self::Default => (32, 18, 16),
        };
        SwitchMetrics {
            track_width,
            track_height,
            thumb_px,
            inset_px: 1,
            label_gap_px: 8,
            font_px: 14.0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn templates_are_unique_and_namespaced() {
        let button = ButtonVariant::ALL.map(ButtonVariant::template);
        assert!(button.iter().all(|n| n.starts_with("KitButton")));
        assert_eq!(button.into_iter().collect::<HashSet<_>>().len(), 6);

        let label = LabelVariant::ALL.map(LabelVariant::template);
        assert!(label.iter().all(|n| n.starts_with("KitLabel")));
        assert_eq!(label.into_iter().collect::<HashSet<_>>().len(), 4);

        let icon = IconSize::ALL.map(IconSize::template);
        assert!(icon.iter().all(|n| n.starts_with("KitIcon")));
        assert_eq!(icon.into_iter().collect::<HashSet<_>>().len(), 4);

        let divider = DividerOrientation::ALL.map(DividerOrientation::template);
        assert!(divider.iter().all(|n| n.starts_with("KitDivider")));
        assert_eq!(divider.into_iter().collect::<HashSet<_>>().len(), 2);

        let icon_button = IconButtonVariant::ALL.map(IconButtonVariant::template);
        assert!(icon_button.iter().all(|n| n.starts_with("KitIconButton")));
        assert_eq!(icon_button.into_iter().collect::<HashSet<_>>().len(), 5);

        let text_input = TextInputSize::ALL.map(TextInputSize::template);
        assert!(text_input.iter().all(|n| n.starts_with("KitTextInput")));
        assert_eq!(text_input.into_iter().collect::<HashSet<_>>().len(), 3);
        assert!(FieldMetrics::TEMPLATE.starts_with("KitField"));
        assert!(CheckBoxMetrics::TEMPLATE.starts_with("KitCheckBox"));

        let switches = SwitchSize::ALL.map(SwitchSize::template);
        assert!(switches.iter().all(|n| n.starts_with("KitSwitch")));
        assert_eq!(switches.into_iter().collect::<HashSet<_>>().len(), 2);
    }

    #[test]
    fn metrics_are_ordered_and_preserve_the_default_box() {
        let sizes = ButtonSize::ALL.map(ButtonSize::metrics);
        assert!(sizes.windows(2).all(|w| w[0].height < w[1].height));
        assert_eq!(ButtonSize::default().metrics().height, 32);
        assert!(sizes.iter().all(|s| 2 * s.radius <= s.height));

        let icon_sizes = IconSize::ALL.map(IconSize::px);
        assert!(icon_sizes.windows(2).all(|w| w[0] < w[1]));
        assert_eq!(IconSize::default().px(), 16);

        let icon_buttons = IconButtonSize::ALL.map(IconButtonSize::metrics);
        assert!(icon_buttons.windows(2).all(|w| w[0].side < w[1].side));
        for (btn, icon_btn) in sizes.iter().zip(icon_buttons.iter()) {
            assert_eq!(btn.height, icon_btn.side);
            assert_eq!(btn.radius, icon_btn.radius);
            assert!(icon_btn.icon_px < icon_btn.side);
        }

        let inputs = TextInputSize::ALL.map(TextInputSize::metrics);
        assert!(inputs.windows(2).all(|w| w[0].height < w[1].height));
        assert_eq!(
            TextInputSize::default().metrics().height,
            ButtonSize::default().metrics().height
        );
        assert_eq!(
            TextInputSize::default().metrics().radius,
            ButtonSize::default().metrics().radius
        );

        assert_eq!(LabelVariant::default().metrics().font_px, 14.0);
        assert_eq!(DividerOrientation::THICKNESS_PX, 1);
        assert_eq!(FieldMetrics::DEFAULT.spacing_px, 6);

        let cb = std::hint::black_box(CheckBoxMetrics::DEFAULT);
        assert_eq!(cb.box_px, 16);
        assert!(cb.indicator_px < cb.box_px);
        assert!(CheckBoxState::Unchecked.next_bool());
        assert!(CheckBoxState::Mixed.next_bool());
        assert!(!CheckBoxState::Checked.next_bool());

        let switch_metrics = SwitchSize::ALL.map(SwitchSize::metrics);
        assert!(switch_metrics
            .windows(2)
            .all(|w| w[0].track_width < w[1].track_width && w[0].track_height < w[1].track_height));
        for sw in switch_metrics {
            assert_eq!(sw.thumb_px + 2 * sw.inset_px, sw.track_height);
            assert!(sw.thumb_px + 2 * sw.inset_px < sw.track_width);
        }
    }
}
