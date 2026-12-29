//! Pure metrics, placement enums, close reasons, and hierarchical context-menu
//! session state machine for `makepad-kit` `overlays` components (`K-021`, `K-022`).
//!
//! GUI-, timer-, and I/O-independent (`#![forbid(unsafe_code)]` at crate root).

/// Preferred anchor edge for floating anchored overlays (`KitPopover`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum OverlaySide {
    Top,
    #[default]
    Bottom,
    Left,
    Right,
}

impl OverlaySide {
    pub const fn opposite(self) -> Self {
        match self {
            Self::Top => Self::Bottom,
            Self::Bottom => Self::Top,
            Self::Left => Self::Right,
            Self::Right => Self::Left,
        }
    }
}

/// Cross-axis alignment of a floating overlay relative to its anchor.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum OverlayAlign {
    Start,
    #[default]
    Center,
    End,
}

/// Twelve canonical `(side, align)` placements aligned with `shadcn/ui` Base UI Positioner.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum OverlayPlacement {
    TopStart,
    TopCenter,
    TopEnd,
    BottomStart,
    #[default]
    BottomCenter,
    BottomEnd,
    LeftStart,
    LeftCenter,
    LeftEnd,
    RightStart,
    RightCenter,
    RightEnd,
}

impl OverlayPlacement {
    pub const ALL: [Self; 12] = [
        Self::TopStart,
        Self::TopCenter,
        Self::TopEnd,
        Self::BottomStart,
        Self::BottomCenter,
        Self::BottomEnd,
        Self::LeftStart,
        Self::LeftCenter,
        Self::LeftEnd,
        Self::RightStart,
        Self::RightCenter,
        Self::RightEnd,
    ];

    pub const fn split(self) -> (OverlaySide, OverlayAlign) {
        match self {
            Self::TopStart => (OverlaySide::Top, OverlayAlign::Start),
            Self::TopCenter => (OverlaySide::Top, OverlayAlign::Center),
            Self::TopEnd => (OverlaySide::Top, OverlayAlign::End),
            Self::BottomStart => (OverlaySide::Bottom, OverlayAlign::Start),
            Self::BottomCenter => (OverlaySide::Bottom, OverlayAlign::Center),
            Self::BottomEnd => (OverlaySide::Bottom, OverlayAlign::End),
            Self::LeftStart => (OverlaySide::Left, OverlayAlign::Start),
            Self::LeftCenter => (OverlaySide::Left, OverlayAlign::Center),
            Self::LeftEnd => (OverlaySide::Left, OverlayAlign::End),
            Self::RightStart => (OverlaySide::Right, OverlayAlign::Start),
            Self::RightCenter => (OverlaySide::Right, OverlayAlign::Center),
            Self::RightEnd => (OverlaySide::Right, OverlayAlign::End),
        }
    }
}

/// Why an anchored overlay (`KitPopover` / `KitContextMenu`) closed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OverlayCloseReason {
    /// Dismissed via keyboard `Escape` (restores focus to opener).
    Escape,
    /// Dismissed via keyboard `Tab` leaving a non-trapped overlay.
    TabOut,
    /// Dismissed by pressing outside the floating surface (swallows that press).
    OutsidePointer,
    /// Closed by activating the trigger control while already open.
    TriggerToggle,
    /// Closed because the anchor scrolled completely outside its clipped viewport.
    AnchorScrolledOut,
    /// Closed because the anchor or ancestor was hidden, unmounted, or dropped.
    AnchorUnmounted,
    /// Closed programmatically by host code or command execution.
    Programmatic,
}

impl OverlayCloseReason {
    /// Whether keyboard focus should return to the opener widget.
    pub const fn should_restore_focus(self) -> bool {
        matches!(self, Self::Escape | Self::TriggerToggle)
    }
}

/// Box dimensions for `KitPopover` (`K-021`), aligned with `shadcn/ui` Base (`base-nova`).
///
/// Reference: `w-72` (`288px`), `rounded-lg` (`10px`), `p-2.5` (`10px`),
/// `gap-2.5` (`10px`), `sideOffset = 4`, `ring-1 ring-foreground/10`, `shadow-md`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PopoverMetrics {
    pub default_width_px: u16,
    pub min_width_px: u16,
    pub radius_px: u8,
    pub padding_px: u8,
    pub content_gap_px: u8,
    pub header_gap_px: u8,
    pub side_offset_px: u8,
    pub viewport_margin_px: u8,
    pub title_font_px: f32,
    pub body_font_px: f32,
}

impl PopoverMetrics {
    pub const DEFAULT: Self = Self {
        default_width_px: 288,
        min_width_px: 160,
        radius_px: 10,
        padding_px: 10,
        content_gap_px: 10,
        header_gap_px: 2,
        side_offset_px: 4,
        viewport_margin_px: 6,
        title_font_px: 14.0,
        body_font_px: 14.0,
    };
}

/// Box dimensions for `KitContextMenu` (`K-022`), aligned with `shadcn/ui` Base (`base-nova`).
///
/// Reference: `min-w-36` (`144px`), `rounded-lg` (`10px`), `p-1` (`4px`),
/// `28px` item rows (`rounded-md` `8px`, `px-1.5` `6px`, `text-sm` `14px`),
/// `-mx-1 my-1 h-px bg-border` (`9px` separator slot), `text-xs` (`12px`) shortcut.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ContextMenuMetrics {
    pub min_width_px: u16,
    pub max_width_px: u16,
    pub radius_px: u8,
    pub popup_padding_px: u8,
    pub item_height_px: u8,
    pub item_radius_px: u8,
    pub item_pad_x_px: u8,
    pub item_gap_px: u8,
    pub label_height_px: u8,
    pub separator_height_px: u8,
    pub chevron_reserve_px: u8,
    pub viewport_margin_px: u8,
    pub item_font_px: f32,
    pub shortcut_font_px: f32,
}

impl ContextMenuMetrics {
    pub const DEFAULT: Self = Self {
        min_width_px: 144,
        max_width_px: 320,
        radius_px: 10,
        popup_padding_px: 4,
        item_height_px: 28,
        item_radius_px: 8,
        item_pad_x_px: 6,
        item_gap_px: 12,
        label_height_px: 24,
        separator_height_px: 9,
        chevron_reserve_px: 18,
        viewport_margin_px: 6,
        item_font_px: 14.0,
        shortcut_font_px: 12.0,
    };
}

/// Declarative item tree for `KitContextMenu` (`K-022`).
///
/// Emits stable string `command_id`s with zero dependency on `workbench`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ContextMenuEntry {
    Command {
        id: String,
        label: String,
        shortcut: String,
        enabled: bool,
        destructive: bool,
    },
    Separator,
    Label(String),
    Submenu {
        id: String,
        label: String,
        enabled: bool,
        children: Vec<ContextMenuEntry>,
    },
}

impl ContextMenuEntry {
    pub fn command(id: impl Into<String>, label: impl Into<String>) -> Self {
        Self::Command {
            id: id.into(),
            label: label.into(),
            shortcut: String::new(),
            enabled: true,
            destructive: false,
        }
    }

    pub fn separator() -> Self {
        Self::Separator
    }

    pub fn section_label(text: impl Into<String>) -> Self {
        Self::Label(text.into())
    }

    pub fn submenu(
        id: impl Into<String>,
        label: impl Into<String>,
        children: Vec<ContextMenuEntry>,
    ) -> Self {
        Self::Submenu {
            id: id.into(),
            label: label.into(),
            enabled: true,
            children,
        }
    }

    pub fn with_shortcut(mut self, shortcut: impl Into<String>) -> Self {
        if let Self::Command {
            shortcut: ref mut slot,
            ..
        } = self
        {
            *slot = shortcut.into();
        }
        self
    }

    pub fn with_enabled(mut self, enabled: bool) -> Self {
        match &mut self {
            Self::Command {
                enabled: ref mut slot,
                ..
            }
            | Self::Submenu {
                enabled: ref mut slot,
                ..
            } => *slot = enabled,
            Self::Separator | Self::Label(_) => {}
        }
        self
    }

    pub fn disabled(self) -> Self {
        self.with_enabled(false)
    }

    pub fn destructive(mut self) -> Self {
        if let Self::Command {
            destructive: ref mut slot,
            ..
        } = self
        {
            *slot = true;
        }
        self
    }

    /// Whether keyboard navigation and pointer hover may highlight this row.
    pub fn is_focusable(&self) -> bool {
        match self {
            Self::Command { enabled, .. } => *enabled,
            Self::Submenu {
                enabled, children, ..
            } => *enabled && !children.is_empty(),
            Self::Separator | Self::Label(_) => false,
        }
    }

    pub fn row_height_px(&self, metrics: ContextMenuMetrics) -> f64 {
        match self {
            Self::Command { .. } | Self::Submenu { .. } => metrics.item_height_px as f64,
            Self::Separator => metrics.separator_height_px as f64,
            Self::Label(_) => metrics.label_height_px as f64,
        }
    }
}

/// One open level inside a [`ContextMenuSession`] submenu stack (`0` = root).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ContextMenuLevel {
    /// Index in the parent level whose `Submenu` opened this level (`None` for root).
    pub parent_index: Option<usize>,
    /// Currently highlighted focusable entry index in this level, if any.
    pub highlighted: Option<usize>,
}

/// Outcome of pressing `Escape` while a [`ContextMenuSession`] is active.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ContextMenuEscapeOutcome {
    NotOpen,
    /// Unwound strictly the deepest submenu (`remaining_depth >= 1`).
    PoppedSubmenu {
        remaining_depth: usize,
    },
    /// Closed the root context menu.
    ClosedRoot,
}

/// Outcome of activating a row via keyboard (`Enter`/`Space`) or pointer release.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ContextMenuActivateOutcome {
    Ignored,
    OpenedSubmenu {
        depth: usize,
    },
    Invoked {
        session_epoch: u64,
        target_id: String,
        command_id: String,
    },
}

/// Pure hierarchical state machine for `KitContextMenu` (`K-022`).
///
/// Guarantees:
/// - Opening on a new target increments `session_epoch`, replaces `target_id`,
///   clears stale submenus, and resets the single-commit guard.
/// - `ArrowUp` / `ArrowDown` / `Home` / `End` cycle strictly across enabled
///   focusable rows, skipping disabled items, separators, and section labels.
/// - `ArrowRight` enters an enabled submenu; `ArrowLeft` pops one submenu level
///   without closing the root menu.
/// - `Escape` unwinds strictly **one** level per press (`Submenu -> Parent -> Close`).
/// - At most **one** command can be invoked per open session (`committed` guard),
///   so `MouseUp` + `Enter` or duplicate release events never double-fire.
#[derive(Clone, Debug, Default)]
pub struct ContextMenuSession {
    session_epoch: u64,
    open: bool,
    committed: bool,
    target_id: String,
    root_entries: Vec<ContextMenuEntry>,
    levels: Vec<ContextMenuLevel>,
}

impl ContextMenuSession {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn is_open(&self) -> bool {
        self.open && !self.levels.is_empty()
    }

    pub fn session_epoch(&self) -> u64 {
        self.session_epoch
    }

    pub fn target_id(&self) -> &str {
        &self.target_id
    }

    pub fn depth(&self) -> usize {
        if self.open {
            self.levels.len()
        } else {
            0
        }
    }

    pub fn levels(&self) -> &[ContextMenuLevel] {
        if self.open {
            &self.levels
        } else {
            &[]
        }
    }

    pub fn root_entries(&self) -> &[ContextMenuEntry] {
        &self.root_entries
    }

    /// Resolves the slice of entries displayed at `depth` (`0` = root).
    pub fn entries_at_depth(&self, depth: usize) -> Option<&[ContextMenuEntry]> {
        if !self.open || depth >= self.levels.len() {
            return None;
        }
        let mut cur: &[ContextMenuEntry] = &self.root_entries;
        for level in self.levels.iter().take(depth + 1).skip(1) {
            let parent_idx = level.parent_index?;
            match cur.get(parent_idx)? {
                ContextMenuEntry::Submenu {
                    enabled: true,
                    children,
                    ..
                } if !children.is_empty() => {
                    cur = children.as_slice();
                }
                _ => return None,
            }
        }
        Some(cur)
    }

    pub fn highlighted_at_depth(&self, depth: usize) -> Option<usize> {
        if !self.open {
            return None;
        }
        self.levels.get(depth).and_then(|l| l.highlighted)
    }

    pub fn open(
        &mut self,
        target_id: impl Into<String>,
        entries: Vec<ContextMenuEntry>,
        highlight_first: bool,
    ) -> bool {
        self.session_epoch = self.session_epoch.wrapping_add(1).max(1);
        self.target_id = target_id.into();
        self.committed = false;
        self.root_entries = entries;
        self.levels.clear();
        if self.root_entries.is_empty() {
            self.open = false;
            return false;
        }
        let initial = if highlight_first {
            first_focusable_index(&self.root_entries)
        } else {
            None
        };
        self.levels.push(ContextMenuLevel {
            parent_index: None,
            highlighted: initial,
        });
        self.open = true;
        true
    }

    pub fn close(&mut self) -> bool {
        let was_open = self.is_open();
        self.open = false;
        self.levels.clear();
        was_open
    }

    /// Moves highlight vertically (`delta = 1` for `ArrowDown`, `-1` for `ArrowUp`)
    /// in the deepest open menu level, skipping disabled entries and separators.
    pub fn step_vertical(&mut self, delta: isize) -> bool {
        if !self.is_open() || delta == 0 {
            return false;
        }
        let deepest = self.levels.len() - 1;
        let Some(entries) = self.entries_at_depth(deepest) else {
            return false;
        };
        let current = self.levels[deepest].highlighted;
        let next = step_focusable_entry(entries, current, delta);
        if next != current {
            self.levels[deepest].highlighted = next;
            true
        } else {
            false
        }
    }

    pub fn jump_home(&mut self) -> bool {
        if !self.is_open() {
            return false;
        }
        let deepest = self.levels.len() - 1;
        let Some(entries) = self.entries_at_depth(deepest) else {
            return false;
        };
        let next = first_focusable_index(entries);
        let changed = self.levels[deepest].highlighted != next;
        self.levels[deepest].highlighted = next;
        changed
    }

    pub fn jump_end(&mut self) -> bool {
        if !self.is_open() {
            return false;
        }
        let deepest = self.levels.len() - 1;
        let Some(entries) = self.entries_at_depth(deepest) else {
            return false;
        };
        let next = last_focusable_index(entries);
        let changed = self.levels[deepest].highlighted != next;
        self.levels[deepest].highlighted = next;
        changed
    }

    /// Opens the highlighted `Submenu` in the deepest level (`ArrowRight`).
    pub fn enter_submenu(&mut self) -> bool {
        if !self.is_open() {
            return false;
        }
        let deepest = self.levels.len() - 1;
        let Some(hi) = self.levels[deepest].highlighted else {
            return false;
        };
        let first_child = {
            let Some(entries) = self.entries_at_depth(deepest) else {
                return false;
            };
            match entries.get(hi) {
                Some(ContextMenuEntry::Submenu {
                    enabled: true,
                    children,
                    ..
                }) if !children.is_empty() => first_focusable_index(children),
                _ => return false,
            }
        };
        self.levels.push(ContextMenuLevel {
            parent_index: Some(hi),
            highlighted: first_child,
        });
        true
    }

    /// Pops strictly the deepest submenu (`ArrowLeft`), keeping root open.
    pub fn leave_submenu(&mut self) -> bool {
        if !self.is_open() || self.levels.len() <= 1 {
            return false;
        }
        self.levels.pop();
        true
    }

    /// Unwinds strictly one level per `Escape` press (`Submenu -> Parent -> Close`).
    pub fn handle_escape(&mut self) -> ContextMenuEscapeOutcome {
        if !self.is_open() {
            return ContextMenuEscapeOutcome::NotOpen;
        }
        if self.levels.len() > 1 {
            self.levels.pop();
            ContextMenuEscapeOutcome::PoppedSubmenu {
                remaining_depth: self.levels.len(),
            }
        } else {
            self.close();
            ContextMenuEscapeOutcome::ClosedRoot
        }
    }

    /// Updates pointer hover at `(depth, row_index)`, opening enabled submenus on
    /// hover and collapsing stale deeper submenus when moving onto another row.
    pub fn hover_at(&mut self, depth: usize, row_index: Option<usize>) -> bool {
        if !self.is_open() || depth >= self.levels.len() {
            return false;
        }
        let Some(idx) = row_index else {
            return false;
        };
        let (focusable, submenu_initial) = {
            let Some(entries) = self.entries_at_depth(depth) else {
                return false;
            };
            let Some(entry) = entries.get(idx) else {
                return false;
            };
            let focusable = entry.is_focusable();
            let sub = match entry {
                ContextMenuEntry::Submenu {
                    enabled: true,
                    children,
                    ..
                } if !children.is_empty() => Some(first_focusable_index(children)),
                _ => None,
            };
            (focusable, sub)
        };
        if !focusable {
            // Hovering a disabled row or separator clears highlight in this level
            // and closes any child submenu hung off a previous sibling row.
            let mut changed = false;
            if self.levels.len() > depth + 1 {
                self.levels.truncate(depth + 1);
                changed = true;
            }
            if self.levels[depth].highlighted.is_some() {
                self.levels[depth].highlighted = None;
                changed = true;
            }
            return changed;
        }

        let mut changed = false;
        if self.levels[depth].highlighted != Some(idx) {
            self.levels[depth].highlighted = Some(idx);
            changed = true;
        }
        if let Some(_initial_child) = submenu_initial {
            let already_open_for_row = self
                .levels
                .get(depth + 1)
                .is_some_and(|child| child.parent_index == Some(idx));
            if !already_open_for_row {
                self.levels.truncate(depth + 1);
                // Pointer hover opens the flyout without pre-highlighting a child row until hovered or arrowed.
                self.levels.push(ContextMenuLevel {
                    parent_index: Some(idx),
                    highlighted: None,
                });
                changed = true;
            }
        } else if self.levels.len() > depth + 1 {
            self.levels.truncate(depth + 1);
            changed = true;
        }
        changed
    }

    /// Activates the currently highlighted entry in the deepest level (`Enter` / `Space`).
    pub fn activate_highlighted(&mut self) -> ContextMenuActivateOutcome {
        if !self.is_open() || self.committed {
            return ContextMenuActivateOutcome::Ignored;
        }
        let deepest = self.levels.len() - 1;
        let Some(hi) = self.levels[deepest].highlighted else {
            return ContextMenuActivateOutcome::Ignored;
        };
        self.activate_at(deepest, hi, true)
    }

    /// Activates a specific `(depth, row_index)` entry.
    pub fn activate_at(
        &mut self,
        depth: usize,
        row_index: usize,
        highlight_submenu_first: bool,
    ) -> ContextMenuActivateOutcome {
        if !self.is_open() || self.committed || depth >= self.levels.len() {
            return ContextMenuActivateOutcome::Ignored;
        }
        let action = {
            let Some(entries) = self.entries_at_depth(depth) else {
                return ContextMenuActivateOutcome::Ignored;
            };
            match entries.get(row_index) {
                Some(ContextMenuEntry::Command {
                    id, enabled: true, ..
                }) => Ok(id.clone()),
                Some(ContextMenuEntry::Submenu {
                    enabled: true,
                    children,
                    ..
                }) if !children.is_empty() => Err(if highlight_submenu_first {
                    first_focusable_index(children)
                } else {
                    None
                }),
                _ => return ContextMenuActivateOutcome::Ignored,
            }
        };
        match action {
            Ok(command_id) => {
                self.committed = true;
                let epoch = self.session_epoch;
                let target_id = self.target_id.clone();
                self.close();
                ContextMenuActivateOutcome::Invoked {
                    session_epoch: epoch,
                    target_id,
                    command_id,
                }
            }
            Err(initial_child) => {
                self.levels[depth].highlighted = Some(row_index);
                let already = self
                    .levels
                    .get(depth + 1)
                    .is_some_and(|l| l.parent_index == Some(row_index));
                if !already {
                    self.levels.truncate(depth + 1);
                    self.levels.push(ContextMenuLevel {
                        parent_index: Some(row_index),
                        highlighted: initial_child,
                    });
                } else if highlight_submenu_first
                    && self.levels[depth + 1].highlighted.is_none()
                    && initial_child.is_some()
                {
                    self.levels[depth + 1].highlighted = initial_child;
                }
                ContextMenuActivateOutcome::OpenedSubmenu { depth: depth + 1 }
            }
        }
    }
}

pub fn first_focusable_index(entries: &[ContextMenuEntry]) -> Option<usize> {
    entries.iter().position(ContextMenuEntry::is_focusable)
}

pub fn last_focusable_index(entries: &[ContextMenuEntry]) -> Option<usize> {
    entries.iter().rposition(ContextMenuEntry::is_focusable)
}

pub fn step_focusable_entry(
    entries: &[ContextMenuEntry],
    current: Option<usize>,
    delta: isize,
) -> Option<usize> {
    if entries.is_empty() || delta == 0 || !entries.iter().any(ContextMenuEntry::is_focusable) {
        return None;
    }
    let len = entries.len();
    let forward = delta > 0;
    let steps = delta.unsigned_abs();
    let mut cursor = match current {
        Some(idx) if idx < len => idx,
        _ => {
            return if forward {
                first_focusable_index(entries)
            } else {
                last_focusable_index(entries)
            };
        }
    };
    for _ in 0..steps {
        for offset in 1..=len {
            let candidate = if forward {
                (cursor + offset) % len
            } else {
                (cursor + len - (offset % len)) % len
            };
            if entries[candidate].is_focusable() {
                cursor = candidate;
                break;
            }
        }
    }
    entries[cursor].is_focusable().then_some(cursor)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_entries() -> Vec<ContextMenuEntry> {
        vec![
            ContextMenuEntry::section_label("Project actions"),
            ContextMenuEntry::command("inspect", "Inspect quota").with_shortcut("⌘I"),
            ContextMenuEntry::command("archive-locked", "Archive (locked)").disabled(),
            ContextMenuEntry::separator(),
            ContextMenuEntry::submenu(
                "share",
                "Share with team",
                vec![
                    ContextMenuEntry::command("copy-link", "Copy invite link"),
                    ContextMenuEntry::separator(),
                    ContextMenuEntry::command("sso-disabled", "SCIM sync (Enterprise)").disabled(),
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

    #[test]
    fn vertical_navigation_skips_labels_disabled_and_separators() {
        let mut session = ContextMenuSession::new();
        assert!(session.open("proj-alpha", sample_entries(), true));
        // Index 0 is a section label -> first focusable is index 1 ("inspect").
        assert_eq!(session.highlighted_at_depth(0), Some(1));

        // Step down skips disabled index 2 and separator index 3 -> lands on submenu index 4 ("share").
        assert!(session.step_vertical(1));
        assert_eq!(session.highlighted_at_depth(0), Some(4));

        // Step down skips separator index 5 -> lands on destructive index 6 ("delete").
        assert!(session.step_vertical(1));
        assert_eq!(session.highlighted_at_depth(0), Some(6));

        // Wrap around skips label 0 -> back to index 1 ("inspect").
        assert!(session.step_vertical(1));
        assert_eq!(session.highlighted_at_depth(0), Some(1));

        // Wrap backward from index 1 -> index 6 ("delete").
        assert!(session.step_vertical(-1));
        assert_eq!(session.highlighted_at_depth(0), Some(6));
    }

    #[test]
    fn submenu_arrows_and_escape_unwind_strictly_one_level_per_press() {
        let mut session = ContextMenuSession::new();
        session.open("proj-alpha", sample_entries(), true);
        // ArrowLeft at root must NOT close root.
        assert!(!session.leave_submenu());
        assert_eq!(session.depth(), 1);

        // Move to "share" submenu (index 4) and enter with ArrowRight.
        session.step_vertical(1);
        assert_eq!(session.highlighted_at_depth(0), Some(4));
        assert!(session.enter_submenu());
        assert_eq!(session.depth(), 2);
        assert_eq!(session.highlighted_at_depth(1), Some(0)); // "copy-link"

        // Step down in submenu skips separator (1) and disabled (2) -> lands on nested submenu "export" (3).
        assert!(session.step_vertical(1));
        assert_eq!(session.highlighted_at_depth(1), Some(3));

        // Enter nested 3rd level submenu ("export").
        assert!(session.enter_submenu());
        assert_eq!(session.depth(), 3);
        assert_eq!(session.highlighted_at_depth(2), Some(0)); // "export-json"

        // ArrowLeft pops level 3 -> level 2, keeping highlight on parent row 3.
        assert!(session.leave_submenu());
        assert_eq!(session.depth(), 2);
        assert_eq!(session.highlighted_at_depth(1), Some(3));

        // Re-enter level 3, then unwind with Escape one level at a time!
        assert!(session.enter_submenu());
        assert_eq!(session.depth(), 3);
        assert_eq!(
            session.handle_escape(),
            ContextMenuEscapeOutcome::PoppedSubmenu { remaining_depth: 2 }
        );
        assert!(session.is_open());
        assert_eq!(
            session.handle_escape(),
            ContextMenuEscapeOutcome::PoppedSubmenu { remaining_depth: 1 }
        );
        assert!(session.is_open());
        assert_eq!(
            session.handle_escape(),
            ContextMenuEscapeOutcome::ClosedRoot
        );
        assert!(!session.is_open());
    }

    #[test]
    fn switching_targets_never_reuses_previous_target_and_blocks_double_fire() {
        let mut session = ContextMenuSession::new();
        session.open("row-1", sample_entries(), true);
        let epoch_1 = session.session_epoch();
        session.step_vertical(1);
        session.enter_submenu();
        assert_eq!(session.depth(), 2);

        // Immediately opening on "row-2" resets submenu stack, bumps epoch, and binds "row-2".
        session.open("row-2", sample_entries(), true);
        assert!(session.session_epoch() > epoch_1);
        assert_eq!(session.depth(), 1);
        assert_eq!(session.target_id(), "row-2");

        // First activation (e.g. MouseUp) fires exactly once for "row-2".
        let first = session.activate_at(0, 1, false);
        assert_eq!(
            first,
            ContextMenuActivateOutcome::Invoked {
                session_epoch: session.session_epoch(),
                target_id: "row-2".to_owned(),
                command_id: "inspect".to_owned(),
            }
        );
        assert!(!session.is_open());

        // Same-frame Enter or duplicate MouseUp cannot fire a second time.
        assert_eq!(
            session.activate_highlighted(),
            ContextMenuActivateOutcome::Ignored
        );
        assert_eq!(
            session.activate_at(0, 1, false),
            ContextMenuActivateOutcome::Ignored
        );
    }

    #[test]
    fn all_disabled_menu_never_loops_or_commits() {
        let mut session = ContextMenuSession::new();
        session.open(
            "row-locked",
            vec![
                ContextMenuEntry::separator(),
                ContextMenuEntry::command("a", "A").disabled(),
                ContextMenuEntry::command("b", "B").disabled(),
            ],
            true,
        );
        assert_eq!(session.highlighted_at_depth(0), None);
        assert!(!session.step_vertical(1));
        assert!(!session.step_vertical(-1));
        assert_eq!(
            session.activate_highlighted(),
            ContextMenuActivateOutcome::Ignored
        );
        assert_eq!(
            session.activate_at(0, 1, false),
            ContextMenuActivateOutcome::Ignored
        );
    }
}
