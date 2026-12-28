//! Stable, GUI-independent values used by Makepad Kit and its consumers.
//! Hover, key focus, pointer capture and activation belong to Makepad.
#![forbid(unsafe_code)]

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

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn templates_are_unique_and_namespaced() {
        let names = ButtonVariant::ALL.map(ButtonVariant::template);
        assert!(names.iter().all(|n| n.starts_with("KitButton")));
        assert_eq!(
            names
                .into_iter()
                .collect::<std::collections::HashSet<_>>()
                .len(),
            names.len()
        );
    }

    #[test]
    fn metrics_are_ordered_and_preserve_the_default_box() {
        let sizes = ButtonSize::ALL.map(ButtonSize::metrics);
        assert!(sizes.windows(2).all(|w| w[0].height < w[1].height));
        assert_eq!(ButtonSize::default().metrics().height, 32);
        assert!(sizes.iter().all(|s| 2 * s.radius <= s.height));
    }
}
