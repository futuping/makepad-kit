//! Metadata shared by the live example, event log and snippet inspector.
use makepad_kit::prelude::*;

pub struct Story {
    pub widget: &'static [LiveId],
    pub id: &'static str,
    pub label: &'static str,
    pub variant: ButtonVariant,
    pub size: ButtonSize,
}

impl Story {
    const fn standard(
        widget: &'static [LiveId],
        id: &'static str,
        label: &'static str,
        variant: ButtonVariant,
    ) -> Self {
        Self {
            widget,
            id,
            label,
            variant,
            size: ButtonSize::Default,
        }
    }
    const fn sized(
        widget: &'static [LiveId],
        id: &'static str,
        label: &'static str,
        size: ButtonSize,
    ) -> Self {
        Self {
            widget,
            id,
            label,
            variant: ButtonVariant::Default,
            size,
        }
    }
    pub fn snippet(&self) -> String {
        let template = match self.size {
            ButtonSize::ExtraSmall => "KitButtonXs",
            ButtonSize::Small => "KitButtonSm",
            ButtonSize::Default => self.variant.template(),
            ButtonSize::Large => "KitButtonLg",
        };
        format!(r#"{}{{ text: "{}" }}"#, template, self.label)
    }
}

pub const STORIES: &[Story] = &[
    Story::standard(
        ids!(default_btn),
        "button/default",
        "Default",
        ButtonVariant::Default,
    ),
    Story::standard(
        ids!(secondary_btn),
        "button/secondary",
        "Secondary",
        ButtonVariant::Secondary,
    ),
    Story::standard(
        ids!(outline_btn),
        "button/outline",
        "Outline",
        ButtonVariant::Outline,
    ),
    Story::standard(
        ids!(ghost_btn),
        "button/ghost",
        "Ghost",
        ButtonVariant::Ghost,
    ),
    Story::standard(
        ids!(destructive_btn),
        "button/destructive",
        "Destructive",
        ButtonVariant::Destructive,
    ),
    Story::standard(ids!(link_btn), "button/link", "Link", ButtonVariant::Link),
    Story::sized(
        ids!(xs_btn),
        "button/xs",
        "Extra Small",
        ButtonSize::ExtraSmall,
    ),
    Story::sized(ids!(sm_btn), "button/sm", "Small", ButtonSize::Small),
    Story::sized(ids!(md_btn), "button/md", "Medium", ButtonSize::Default),
    Story::sized(ids!(lg_btn), "button/lg", "Large", ButtonSize::Large),
];

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn unique_story_ids_and_complete_variant_coverage() {
        let mut ids = std::collections::HashSet::new();
        for story in STORIES {
            assert!(ids.insert(story.id));
            assert!(story.snippet().contains(story.label));
        }
        for v in ButtonVariant::ALL {
            assert!(STORIES.iter().any(|s| s.variant == v));
        }
        for s in ButtonSize::ALL {
            assert!(STORIES.iter().any(|story| story.size == s));
        }
    }
}
