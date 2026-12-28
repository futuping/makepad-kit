//! Metadata shared by the live example, event log and snippet inspector.
use makepad_kit::prelude::{ButtonSize, ButtonVariant};

pub struct Story {
    pub id: &'static str,
    pub label: &'static str,
    pub variant: ButtonVariant,
    pub size: ButtonSize,
}

impl Story {
    const fn standard(id: &'static str, label: &'static str, variant: ButtonVariant) -> Self {
        Self {
            id,
            label,
            variant,
            size: ButtonSize::Default,
        }
    }
    const fn sized(id: &'static str, label: &'static str, size: ButtonSize) -> Self {
        Self {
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
    Story::standard("button/default", "Default", ButtonVariant::Default),
    Story::standard("button/secondary", "Secondary", ButtonVariant::Secondary),
    Story::standard("button/outline", "Outline", ButtonVariant::Outline),
    Story::standard("button/ghost", "Ghost", ButtonVariant::Ghost),
    Story::standard(
        "button/destructive",
        "Destructive",
        ButtonVariant::Destructive,
    ),
    Story::standard("button/link", "Link", ButtonVariant::Link),
    Story::sized("button/xs", "Extra Small", ButtonSize::ExtraSmall),
    Story::sized("button/sm", "Small", ButtonSize::Small),
    Story::sized("button/md", "Medium", ButtonSize::Default),
    Story::sized("button/lg", "Large", ButtonSize::Large),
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
