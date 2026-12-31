//! Stable, GUI-independent values used by Makepad Kit and its consumers.
//! Hover, key focus, pointer capture and activation belong to Makepad.
#![forbid(unsafe_code)]

pub mod adaptive;
pub mod adaptive_workspace;
#[cfg(feature = "candidates")]
pub mod candidates_x1;
#[cfg(feature = "candidates")]
pub mod candidates_x2;
#[cfg(feature = "candidates")]
pub mod candidates_x3;
pub mod content_input;
pub mod data;
pub mod data_grid;
pub mod dock;
pub mod feedback;
pub mod forms;
pub mod graph;
pub mod graph_studio;
pub mod inspector;
pub mod markdown;
pub mod node_graph;
pub mod overlays;
pub mod pickers;
pub mod shadcn_extra;
pub mod workbench;
pub mod workbench_nav;
pub use adaptive::*;
pub use adaptive_workspace::*;
#[cfg(feature = "candidates")]
pub use candidates_x1::*;
#[cfg(feature = "candidates")]
pub use candidates_x2::*;
#[cfg(feature = "candidates")]
pub use candidates_x3::*;
pub use content_input::*;
pub use data::*;
pub use data_grid::*;
pub use dock::*;
pub use feedback::*;
pub use forms::*;
pub use graph::*;
pub use graph_studio::*;
pub use inspector::*;
pub use markdown::*;
pub use node_graph::*;
pub use overlays::*;
pub use pickers::*;
pub use shadcn_extra::*;
pub use workbench::*;
pub use workbench_nav::*;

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

/// Stable option model for `KitSelect`. Selection follows `id`, never bare position.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SelectOption {
    pub id: String,
    pub label: String,
    pub enabled: bool,
}

impl SelectOption {
    pub fn new(id: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            enabled: true,
        }
    }

    pub fn disabled(id: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            enabled: false,
        }
    }
}

/// Resolves `selected_id` against `options` by stable `id` across reordering.
pub fn resolve_selected_option<'a>(
    options: &'a [SelectOption],
    selected_id: &str,
) -> Option<(usize, &'a SelectOption)> {
    if selected_id.is_empty() {
        return None;
    }
    options
        .iter()
        .enumerate()
        .find(|(_, opt)| opt.id == selected_id)
}

/// Returns `true` only when `candidate_id` matches an existing, enabled option.
pub fn can_commit_select_option(options: &[SelectOption], candidate_id: &str) -> bool {
    resolve_selected_option(options, candidate_id).is_some_and(|(_, opt)| opt.enabled)
}

/// Steps forward (`delta > 0`) or backward (`delta < 0`) across enabled options,
/// skipping disabled entries and wrapping around. When `delta == 0`, keeps `current`
/// if it names an enabled option or selects the first enabled option otherwise.
/// Returns `None` if no options are enabled.
pub fn step_enabled_option_index(
    options: &[SelectOption],
    current: Option<usize>,
    delta: isize,
) -> Option<usize> {
    let len = options.len();
    if len == 0 || !options.iter().any(|opt| opt.enabled) {
        return None;
    }
    if delta == 0 {
        return current
            .filter(|&i| options.get(i).is_some_and(|o| o.enabled))
            .or_else(|| options.iter().position(|opt| opt.enabled));
    }
    let forward = delta > 0;
    let mut steps = delta.unsigned_abs();
    let mut idx = match current.filter(|&i| i < len) {
        Some(cur) => cur,
        None => {
            let first = if forward {
                options.iter().position(|opt| opt.enabled)?
            } else {
                options.iter().rposition(|opt| opt.enabled)?
            };
            steps -= 1;
            if steps == 0 {
                return Some(first);
            }
            first
        }
    };
    for _ in 0..steps {
        for _ in 0..len {
            idx = if forward {
                (idx + 1) % len
            } else {
                (idx + len - 1) % len
            };
            if options[idx].enabled {
                break;
            }
        }
    }
    options[idx].enabled.then_some(idx)
}

/// Trigger and popup CSS dimensions for `KitSelect`, aligned with shadcn/ui Base Select.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SelectMetrics {
    pub height: u8,
    pub radius: u8,
    pub padding_left: u8,
    pub padding_right: u8,
    pub gap_px: u8,
    pub chevron_px: u8,
    pub font_px: f32,
    pub popup_radius_px: u8,
    pub popup_padding_px: u8,
    pub popup_gap_px: u8,
    pub popup_min_width_px: u16,
    pub item_height_px: u8,
    pub item_radius_px: u8,
    pub item_pad_left_px: u8,
    pub item_pad_right_px: u8,
    pub item_font_px: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum SelectSize {
    Small,
    #[default]
    Default,
}

impl SelectSize {
    pub const ALL: [Self; 2] = [Self::Small, Self::Default];

    pub const fn template(self) -> &'static str {
        match self {
            Self::Small => "KitSelectSm",
            Self::Default => "KitSelect",
        }
    }

    pub const fn metrics(self) -> SelectMetrics {
        let (height, radius, font_px) = match self {
            Self::Small => (28, 8, 12.8),
            Self::Default => (32, 10, 14.0),
        };
        SelectMetrics {
            height,
            radius,
            padding_left: 10,
            padding_right: 8,
            gap_px: 6,
            chevron_px: 16,
            font_px,
            popup_radius_px: 10,
            popup_padding_px: 4,
            popup_gap_px: 4,
            popup_min_width_px: 144,
            item_height_px: 28,
            item_radius_px: 8,
            item_pad_left_px: 8,
            item_pad_right_px: 28,
            item_font_px: 14.0,
        }
    }
}

/// Preferred side for `KitTooltip`, flipping to `opposite()` near viewport edges.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum TooltipPlacement {
    #[default]
    Top,
    Bottom,
    Left,
    Right,
}

impl TooltipPlacement {
    pub const ALL: [Self; 4] = [Self::Top, Self::Bottom, Self::Left, Self::Right];

    pub const fn opposite(self) -> Self {
        match self {
            Self::Top => Self::Bottom,
            Self::Bottom => Self::Top,
            Self::Left => Self::Right,
            Self::Right => Self::Left,
        }
    }
}

/// Bubble dimensions for `KitTooltip`, aligned with shadcn/ui Base Tooltip.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TooltipMetrics {
    pub radius_px: u8,
    pub pad_x_px: u8,
    pub pad_y_px: u8,
    pub gap_px: u8,
    pub viewport_margin_px: u8,
    pub max_width_px: u16,
    pub font_px: f32,
}

impl TooltipMetrics {
    pub const TEMPLATE: &'static str = "KitTooltip";
    pub const DEFAULT: Self = Self {
        radius_px: 8,
        pad_x_px: 12,
        pad_y_px: 6,
        gap_px: 6,
        viewport_margin_px: 4,
        max_width_px: 260,
        font_px: 12.0,
    };
}

/// Modal card dimensions for `KitDialog` and per-window `KitHost`, aligned with shadcn/ui Base Dialog.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DialogMetrics {
    pub width_px: u16,
    pub viewport_margin_px: u8,
    pub radius_px: u8,
    pub padding_px: u8,
    pub gap_px: u8,
    pub footer_gap_px: u8,
    pub title_font_px: f32,
    pub description_font_px: f32,
}

impl DialogMetrics {
    pub const TEMPLATE: &'static str = "KitDialog";
    pub const HOST_TEMPLATE: &'static str = "KitHost";
    pub const DEFAULT: Self = Self {
        width_px: 420,
        viewport_margin_px: 16,
        radius_px: 14,
        padding_px: 20,
        gap_px: 16,
        footer_gap_px: 8,
        title_font_px: 16.0,
        description_font_px: 14.0,
    };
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

        let selects = SelectSize::ALL.map(SelectSize::template);
        assert!(selects.iter().all(|n| n.starts_with("KitSelect")));
        assert_eq!(selects.into_iter().collect::<HashSet<_>>().len(), 2);

        assert!(TooltipMetrics::TEMPLATE.starts_with("KitTooltip"));
        assert!(DialogMetrics::TEMPLATE.starts_with("KitDialog"));
        assert!(DialogMetrics::HOST_TEMPLATE.starts_with("KitHost"));
        assert_eq!(FormMetrics::TEMPLATE, "KitForm");
        assert_eq!(ToastMetrics::TEMPLATE, "KitToast");
        assert_eq!(AlertMetrics::TEMPLATE, "KitAlert");
        assert_eq!(ProgressMetrics::TEMPLATE, "KitProgress");
        assert_eq!(GraphControlsMetrics::VIEWPORT_TEMPLATE, "KitCanvasViewport");
        assert_eq!(GraphControlsMetrics::CONTROLS_TEMPLATE, "KitGraphControls");
        let badges = BadgeVariant::ALL.map(BadgeVariant::template);
        assert!(badges.iter().all(|n| n.starts_with("KitBadge")));
        assert_eq!(badges.into_iter().collect::<HashSet<_>>().len(), 4);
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

        let select_metrics = SelectSize::ALL.map(SelectSize::metrics);
        assert!(select_metrics
            .windows(2)
            .all(|w| w[0].height < w[1].height && w[0].radius <= w[1].radius));
        assert_eq!(
            SelectSize::default().metrics().height,
            ButtonSize::default().metrics().height
        );

        let tip = std::hint::black_box(TooltipMetrics::DEFAULT);
        assert_eq!(tip.radius_px, 8);
        assert!(tip.max_width_px >= 160);
        for side in TooltipPlacement::ALL {
            assert_eq!(side.opposite().opposite(), side);
        }

        let dlg = std::hint::black_box(DialogMetrics::DEFAULT);
        assert_eq!(dlg.width_px, 420);
        assert_eq!(dlg.radius_px, 14);
    }

    #[test]
    fn select_options_preserve_id_across_reorder_and_skip_disabled_commits() {
        let mut options = vec![
            SelectOption::new("us-east", "US East"),
            SelectOption::disabled("gov-west", "GovCloud (Unsupported)"),
            SelectOption::new("eu-central", "EU Central"),
            SelectOption::new("ap-tokyo", "AP Tokyo"),
        ];
        let selected_id = "eu-central";
        assert_eq!(
            resolve_selected_option(&options, selected_id).map(|(i, o)| (i, o.label.as_str())),
            Some((2, "EU Central"))
        );

        // Reorder options (reverse + insert a new leading item): selected_id still resolves to EU Central.
        options.reverse();
        options.insert(0, SelectOption::new("sa-east", "South America"));
        assert_eq!(
            resolve_selected_option(&options, selected_id).map(|(i, o)| (i, o.label.as_str())),
            Some((2, "EU Central"))
        );

        // Disabled option cannot be committed and is skipped during keyboard stepping.
        assert!(!can_commit_select_option(&options, "gov-west"));
        assert!(!can_commit_select_option(&options, "nonexistent"));
        assert!(can_commit_select_option(&options, "ap-tokyo"));

        // options order is now: [0: sa-east, 1: ap-tokyo, 2: eu-central, 3: gov-west (disabled), 4: us-east]
        assert_eq!(step_enabled_option_index(&options, Some(2), 1), Some(4));
        assert_eq!(step_enabled_option_index(&options, Some(4), -1), Some(2));
        assert_eq!(step_enabled_option_index(&options, Some(2), 0), Some(2));
        assert_eq!(step_enabled_option_index(&options, Some(3), 0), Some(0));
        assert_eq!(step_enabled_option_index(&options, Some(2), 2), Some(0));
        assert_eq!(step_enabled_option_index(&options, Some(0), -2), Some(2));
    }
}
